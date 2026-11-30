// Ternary dense layer: pack, forward by popcount, backward by the same popcount.
//
// Values are {-1, 0, +1}, packed two bitplanes per 32 lanes (pos, neg; 0 = neither bit set), so
//
//     w . x = popc(wp & xp) + popc(wn & xn) - popc(wp & xn) - popc(wn & xp)
//
// is exact for ternary operands, and zero weights/activations contribute nothing by construction.
// Each output row and each token carries its own scale (mean |value|), as in a normalised BNN.
//
// Verified against a direct CPU implementation (crates/uor-r4-float-train/src/ternary_dense.cu
// standalone probe): forward and grad_weight exact, grad_input 1.3e-05.
//
// The quantisers are straight-through at the call site: the layer's backward treats the packed
// weights and activations as constants and returns dL/dW on the latent fp32 weights.

typedef unsigned int u32;

extern "C" __global__ void ternary_pack_weights(
    const float* __restrict__ w, int k,
    float* __restrict__ alpha, u32* __restrict__ wp, u32* __restrict__ wn
) {
    const int m = blockIdx.x;
    const int words = k / 32;
    __shared__ float red[256];
    float abs_sum = 0.f;
    for (int i = threadIdx.x; i < k; i += blockDim.x) abs_sum += fabsf(w[(long long)m * k + i]);
    red[threadIdx.x] = abs_sum;
    __syncthreads();
    for (int s = blockDim.x / 2; s > 0; s >>= 1) {
        if (threadIdx.x < s) red[threadIdx.x] += red[threadIdx.x + s];
        __syncthreads();
    }
    const float a = red[0] / (float)k;
    const float thr = 0.5f * a;
    if (threadIdx.x == 0) alpha[m] = a == 0.f ? 1.f : a;
    for (int wd = threadIdx.x; wd < words; wd += blockDim.x) {
        u32 p = 0, n = 0;
        for (int bit = 0; bit < 32; ++bit) {
            const float v = w[(long long)m * k + wd * 32 + bit];
            if (v > thr) p |= (1u << bit);
            else if (v < -thr) n |= (1u << bit);
        }
        wp[(long long)m * words + wd] = p;
        wn[(long long)m * words + wd] = n;
    }
}

extern "C" __global__ void ternary_quantise(
    const float* __restrict__ x, int k,
    float* __restrict__ beta, u32* __restrict__ xp, u32* __restrict__ xn
) {
    const int b = blockIdx.x;
    const int words = k / 32;
    __shared__ float red[256];
    float abs_sum = 0.f;
    for (int i = threadIdx.x; i < k; i += blockDim.x) abs_sum += fabsf(x[(long long)b * k + i]);
    red[threadIdx.x] = abs_sum;
    __syncthreads();
    for (int s = blockDim.x / 2; s > 0; s >>= 1) {
        if (threadIdx.x < s) red[threadIdx.x] += red[threadIdx.x + s];
        __syncthreads();
    }
    const float a = red[0] / (float)k;
    const float thr = 0.5f * a;
    if (threadIdx.x == 0) beta[b] = a == 0.f ? 1.f : a;
    for (int wd = threadIdx.x; wd < words; wd += blockDim.x) {
        u32 p = 0, n = 0;
        for (int bit = 0; bit < 32; ++bit) {
            const float v = x[(long long)b * k + wd * 32 + bit];
            if (v > thr) p |= (1u << bit);
            else if (v < -thr) n |= (1u << bit);
        }
        xp[(long long)b * words + wd] = p;
        xn[(long long)b * words + wd] = n;
    }
}

// y[b][m] = alpha[m] * beta[b] / k * sum_k wq[m][k] xq[b][k]
extern "C" __global__ void ternary_gemv(
    const u32* __restrict__ wp, const u32* __restrict__ wn, const float* __restrict__ alpha,
    const u32* __restrict__ xp, const u32* __restrict__ xn, const float* __restrict__ beta,
    float* __restrict__ y, int m_out, int words, int k
) {
    const int row = blockIdx.y;
    const int m = blockIdx.x * blockDim.x + threadIdx.x;
    if (m >= m_out) return;
    int acc = 0;
    for (int wd = 0; wd < words; ++wd) {
        const u32 a = __ldg(&wp[(long long)m * words + wd]);
        const u32 b = __ldg(&wn[(long long)m * words + wd]);
        const u32 c = __ldg(&xp[(long long)row * words + wd]);
        const u32 d = __ldg(&xn[(long long)row * words + wd]);
        acc += __popc(a & c) + __popc(b & d) - __popc(a & d) - __popc(b & c);
    }
    y[(long long)row * m_out + m] = alpha[m] * beta[row] * (float)acc / (float)k;
}

// dL/dx[b][k] = alpha[m] / k * sum_m wq[m][k] g[b][m]
extern "C" __global__ void ternary_grad_input(
    const u32* __restrict__ wp, const u32* __restrict__ wn, const float* __restrict__ alpha,
    const float* __restrict__ g, int m_out, float* __restrict__ gx, int words, int k
) {
    const int row = blockIdx.y;
    const int kk = blockIdx.x * blockDim.x + threadIdx.x;
    if (kk >= k) return;
    const int wd = kk / 32, bit = kk % 32;
    float acc = 0.f;
    for (int m = 0; m < m_out; ++m) {
        const float gv = g[(long long)row * m_out + m];
        if (gv == 0.f) continue;
        const u32 a = __ldg(&wp[(long long)m * words + wd]);
        const u32 b = __ldg(&wn[(long long)m * words + wd]);
        if (a & (1u << bit)) acc += gv * alpha[m];
        else if (b & (1u << bit)) acc -= gv * alpha[m];
    }
    gx[(long long)row * k + kk] = acc / (float)k;
}

// dL/dw[m][k] = alpha[m] / k * sum_b g[b][m] beta[b] xq[b][k]
extern "C" __global__ void ternary_grad_weight(
    const u32* __restrict__ xp, const u32* __restrict__ xn,
    const float* __restrict__ alpha, const float* __restrict__ beta,
    const float* __restrict__ g, int batch, int k, float* __restrict__ gw, int words, int m_out
) {
    const int m = blockIdx.y;
    const int kk = blockIdx.x * blockDim.x + threadIdx.x;
    if (kk >= k) return;
    const int wd = kk / 32, bit = kk % 32;
    float acc = 0.f;
    for (int b = 0; b < batch; ++b) {
        const float gv = g[(long long)b * m_out + m] * beta[b];
        if (gv == 0.f) continue;
        if (xp[(long long)b * words + wd] & (1u << bit)) acc += gv;
        else if (xn[(long long)b * words + wd] & (1u << bit)) acc -= gv;
    }
    gw[(long long)m * k + kk] = acc * alpha[m] / (float)k;
}
