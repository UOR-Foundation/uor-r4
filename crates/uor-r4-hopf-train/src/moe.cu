// Grouped MoE dispatch for training, included by kernels.cu.
//
// The n*K routing slots (f = token*K + slot) are laid out expert-major in a padded buffer of P = E*cap
// rows: row p holds slot slot_of[p] (or the sentinel n*K for padding), and pos[f] is the row of slot f.
// tok_of[p] = slot_of[p] / K, or n for padding. Every kernel is a gather with a fixed summation order,
// so the dispatch is deterministic (no atomics), unlike the index_add it replaces.

// xs[p] = x[tok_of[p]] (zeros for padding). One block per padded row.
extern "C" __global__ void moe_gather(
    const float* __restrict__ x, const u32* __restrict__ tok_of, float* __restrict__ xs, u32 n, u32 C
) {
    const u32 p = blockIdx.x;
    const u32 t = tok_of[p];
    for (u32 c = threadIdx.x; c < C; c += blockDim.x)
        xs[(unsigned long long)p * C + c] = t < n ? x[(unsigned long long)t * C + c] : 0.0f;
}

// gx[t] = sum over the token's K slots, in slot order, of g[pos[t*K + s]]. One block per token.
extern "C" __global__ void moe_gather_bwd(
    const float* __restrict__ g, const u32* __restrict__ pos, float* __restrict__ gx, u32 K, u32 C
) {
    const u32 t = blockIdx.x;
    for (u32 c = threadIdx.x; c < C; c += blockDim.x) {
        float acc = 0.0f;
        for (u32 s = 0; s < K; ++s)
            acc = __fadd_rn(acc, g[(unsigned long long)pos[t * K + s] * C + c]);
        gx[(unsigned long long)t * C + c] = acc;
    }
}

// out[t] = sum_s w[f] * y[pos[f]], f = t*K + s, in slot order. One block per token.
extern "C" __global__ void moe_combine(
    const float* __restrict__ y, const float* __restrict__ w, const u32* __restrict__ pos,
    float* __restrict__ out, u32 K, u32 C
) {
    const u32 t = blockIdx.x;
    for (u32 c = threadIdx.x; c < C; c += blockDim.x) {
        float acc = 0.0f;
        for (u32 s = 0; s < K; ++s) {
            const u32 f = t * K + s;
            acc = __fadd_rn(acc, __fmul_rn(y[(unsigned long long)pos[f] * C + c], w[f]));
        }
        out[(unsigned long long)t * C + c] = acc;
    }
}

// dy[p] = w[f] * dout[f / K] for the slot f in row p, zeros for padding. One block per padded row.
extern "C" __global__ void moe_combine_bwd_y(
    const float* __restrict__ dout, const float* __restrict__ w, const u32* __restrict__ slot_of,
    float* __restrict__ dy, u32 nk, u32 K, u32 C
) {
    const u32 p = blockIdx.x;
    const u32 f = slot_of[p];
    for (u32 c = threadIdx.x; c < C; c += blockDim.x)
        dy[(unsigned long long)p * C + c] =
            f < nk ? __fmul_rn(dout[(unsigned long long)(f / K) * C + c], w[f]) : 0.0f;
}

// dw[f] = dot(y[pos[f]], dout[f / K]). One 256-thread block per slot.
extern "C" __global__ void moe_combine_bwd_w(
    const float* __restrict__ dout, const float* __restrict__ y, const u32* __restrict__ pos,
    float* __restrict__ dw, u32 K, u32 C
) {
    __shared__ float red[256];
    const u32 f = blockIdx.x;
    const float* yr = y + (unsigned long long)pos[f] * C;
    const float* dr = dout + (unsigned long long)(f / K) * C;
    float acc = 0.0f;
    for (u32 c = threadIdx.x; c < C; c += blockDim.x) acc = __fadd_rn(acc, __fmul_rn(yr[c], dr[c]));
    acc = block_reduce(acc, red, false);
    if (threadIdx.x == 0) dw[f] = acc;
}
