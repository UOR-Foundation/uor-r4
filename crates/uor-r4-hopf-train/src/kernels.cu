// UOR-R4 Hopf-MoE trainer kernels: the Studio's Z/256Z bit-plane arithmetic, bit for bit.
//
// Weights: 1-plane ternary per 32-weight block, two u32 words per block [sign, mag], one f32 scale.
//   scale = max(mean|w_block|, 1e-6), mean summed in numpy's pairwise order (8 accumulators, then
//   ((r0+r1)+(r2+r3))+((r4+r5)+(r6+r7)), then / 32) so the trained bits equal the exported bits.
//   q = clamp(rint(w / scale), -1, 1)                          (B4: one quantizer, ties to even)
// Activations (Studio WebGPU): 6-bit sign-magnitude per 32-element block, seven u32 words per block
//   [sign, m0..m5], scale = maxAbs / 63, q = min(63, rint(|v| / scale))     (WGSL round = ties-even)
// Product (MOE_TERNARY_MATVEC_WGSL): per block, diffSign = wSign ^ xSign and for each plane j
//   p += (popc(wm & xm_j) - 2 popc(wm & xm_j & diffSign)) << j;  acc += f32(p) * (wScale * xScale)
//
// Built with --fmad=false and IEEE division so every f32 operation rounds once, in this order.

typedef unsigned int u32;

#define BLOCK 32

// ---- weights --------------------------------------------------------------------------------

// One thread per (row, block). cols need not be a multiple of 32: the tail of the last block is 0,
// exactly as the reference pads.
extern "C" __global__ void w1_pack(
    const float* __restrict__ w, u32 rows, u32 cols, u32 blocks,
    u32* __restrict__ bits, float* __restrict__ scales, float* __restrict__ deq
) {
    const unsigned long long id = (unsigned long long)blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= (unsigned long long)rows * blocks) return;
    const u32 row = (u32)(id / blocks);
    const u32 b = (u32)(id % blocks);
    const float* src = w + (unsigned long long)row * cols;
    float v[BLOCK];
    for (int j = 0; j < BLOCK; ++j) {
        const u32 c = b * BLOCK + j;
        v[j] = c < cols ? src[c] : 0.0f;
    }
    float r[8];
    for (int j = 0; j < 8; ++j) r[j] = fabsf(v[j]);
    for (int i = 8; i < BLOCK; i += 8)
        for (int j = 0; j < 8; ++j) r[j] = __fadd_rn(r[j], fabsf(v[i + j]));
    const float sum = __fadd_rn(__fadd_rn(__fadd_rn(r[0], r[1]), __fadd_rn(r[2], r[3])),
                                __fadd_rn(__fadd_rn(r[4], r[5]), __fadd_rn(r[6], r[7])));
    float scale = __fdiv_rn(sum, 32.0f);
    scale = fmaxf(scale, 1e-6f);
    u32 sign = 0, mag = 0;
    for (int j = 0; j < BLOCK; ++j) {
        float q = rintf(__fdiv_rn(v[j], scale));
        q = fminf(fmaxf(q, -1.0f), 1.0f);
        if (q != 0.0f) {
            mag |= 1u << j;
            if (q < 0.0f) sign |= 1u << j;
        }
        const u32 c = b * BLOCK + j;
        if (deq && c < cols) deq[(unsigned long long)row * cols + c] = __fmul_rn(q, scale);
    }
    bits[id * 2] = sign;
    bits[id * 2 + 1] = mag;
    scales[id] = scale;
}

// ---- activations ----------------------------------------------------------------------------

// One thread per (row, block). deq (optional) receives sign * q * scale, the value the straight-
// through weight gradient multiplies by.
extern "C" __global__ void x6_quant(
    const float* __restrict__ x, u32 rows, u32 cols, u32 blocks,
    u32* __restrict__ planes, float* __restrict__ scales, float* __restrict__ deq
) {
    const unsigned long long id = (unsigned long long)blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= (unsigned long long)rows * blocks) return;
    const u32 row = (u32)(id / blocks);
    const u32 b = (u32)(id % blocks);
    const float* src = x + (unsigned long long)row * cols;
    float m = 0.0f;
    for (int j = 0; j < BLOCK; ++j) {
        const u32 c = b * BLOCK + j;
        if (c < cols) m = fmaxf(m, fabsf(src[c]));
    }
    const float scale = __fdiv_rn(m, 63.0f);
    u32 w[7] = {0, 0, 0, 0, 0, 0, 0};
    for (int j = 0; j < BLOCK; ++j) {
        const u32 c = b * BLOCK + j;
        if (c >= cols) continue;
        const float v = src[c];
        u32 q = 0;
        if (scale > 0.0f) q = (u32)fminf(63.0f, rintf(__fdiv_rn(fabsf(v), scale)));
        if (v < 0.0f) w[0] |= 1u << j;
        for (int p = 0; p < 6; ++p)
            if (q & (1u << p)) w[1 + p] |= 1u << j;
        if (deq) {
            const float d = __fmul_rn((float)q, scale);
            deq[(unsigned long long)row * cols + c] = v < 0.0f ? -d : d;
        }
    }
    for (int p = 0; p < 7; ++p) planes[id * 7 + p] = w[p];
    scales[id] = scale;
}

// ---- product --------------------------------------------------------------------------------

__device__ __forceinline__ int block_dot(const u32* wb, const u32* xp) {
    const u32 diff = wb[0] ^ xp[0];
    const u32 wm = wb[1];
    int p = 0;
    for (int j = 0; j < 6; ++j) {
        const u32 both = wm & xp[1 + j];
        p += ((int)__popc(both) - ((int)__popc(both & diff) << 1)) << j;
    }
    return p;
}

// out[t][m] = sum_b f32(p_b) * (wScale[m][b] * xScale[t][b]), blocks in order, as the WGSL.
// One thread per (token, output row).
extern "C" __global__ void w1x6_matmul(
    const u32* __restrict__ wbits, const float* __restrict__ wscales,
    const u32* __restrict__ xplanes, const float* __restrict__ xscales,
    float* __restrict__ out, u32 tokens, u32 m_out, u32 blocks
) {
    const u32 m = blockIdx.x * blockDim.x + threadIdx.x;
    const u32 t = blockIdx.y;
    if (m >= m_out || t >= tokens) return;
    const u32* wrow = wbits + (unsigned long long)m * blocks * 2;
    const float* ws = wscales + (unsigned long long)m * blocks;
    const u32* xrow = xplanes + (unsigned long long)t * blocks * 7;
    const float* xs = xscales + (unsigned long long)t * blocks;
    float acc = 0.0f;
    for (u32 b = 0; b < blocks; ++b) {
        const int p = block_dot(wrow + b * 2, xrow + b * 7);
        acc = __fadd_rn(acc, __fmul_rn((float)p, __fmul_rn(ws[b], xs[b])));
    }
    out[(unsigned long long)t * m_out + m] = acc;
}

#include "attn.cu"
#include "moe.cu"

// The integer block sums alone, for the exactness test: sums[t][m][b].
extern "C" __global__ void w1x6_block_sums(
    const u32* __restrict__ wbits, const u32* __restrict__ xplanes,
    int* __restrict__ sums, u32 tokens, u32 m_out, u32 blocks
) {
    const u32 m = blockIdx.x * blockDim.x + threadIdx.x;
    const u32 t = blockIdx.y;
    if (m >= m_out || t >= tokens) return;
    for (u32 b = 0; b < blocks; ++b) {
        sums[((unsigned long long)t * m_out + m) * blocks + b] =
            block_dot(wbits + ((unsigned long long)m * blocks + b) * 2,
                      xplanes + ((unsigned long long)t * blocks + b) * 7);
    }
}
