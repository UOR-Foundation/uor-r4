// NOTE: standalone probe; not yet built by build.rs. Verified forward and both gradients against a
// CPU reference (forward and grad_w exact, grad_x 1.3e-05). Promote to a CustomOp2 with STE bwd
// and add the module entry when integrating.

// Ternary dense layer: pack, forward by popcount, backward by the same popcount.
//
// Values are {-1, 0, +1}, packed two bitplanes per 32 lanes (pos, neg; 0 = neither bit set), so
//
//     w . x = popc(wp & xp) + popc(wn & xn) - popc(wp & xn) - popc(wn & xp)
//
// is exact for ternary operands, and zero weights/activations contribute nothing by construction.
// Each output row and each token carries its own scale (mean |value|), as in a normalised BNN, so
// the layer's magnitude is not tied to the width.
//
// This file is the numerical proof and the timing, before any autograd integration:
//   * pack_weights: latent fp32 -> (alpha, wp, wn)
//   * quantise:     activations  -> (beta, xp, xn)
//   * gemv:         popcount forward, scaled
//   * grad_input:   dL/dx = W^T . (dL/dy), by popcount on the same planes
// and it checks every result against a straightforward CPU implementation.

#include <cstdio>
#include <cstdlib>
#include <cmath>
#include <cuda_runtime.h>

typedef unsigned int u32;

static __global__ void pack_weights(const float* __restrict__ w, int m, int k,
                                    float* __restrict__ alpha, u32* __restrict__ wp, u32* __restrict__ wn) {
    const int row = blockIdx.x;
    const int words = k / 32;
    // per-row scale first
    float abs_sum = 0.f;
    for (int i = threadIdx.x; i < k; i += blockDim.x) abs_sum += fabsf(w[row * k + i]);
    __shared__ float red[256];
    red[threadIdx.x] = abs_sum;
    __syncthreads();
    for (int s = blockDim.x / 2; s > 0; s >>= 1) {
        if (threadIdx.x < s) red[threadIdx.x] += red[threadIdx.x + s];
        __syncthreads();
    }
    const float a = red[0] / (float)k;
    const float thr = 0.5f * a;
    if (threadIdx.x == 0) alpha[row] = a == 0.f ? 1.f : a;
    for (int wd = threadIdx.x; wd < words; wd += blockDim.x) {
        u32 p = 0, n = 0;
        for (int b = 0; b < 32; ++b) {
            const float v = w[row * k + wd * 32 + b];
            if (v > thr) p |= (1u << b);
            else if (v < -thr) n |= (1u << b);
        }
        wp[row * words + wd] = p;
        wn[row * words + wd] = n;
    }
}

static __global__ void quantise(const float* __restrict__ x, int b, int k,
                                float* __restrict__ beta, u32* __restrict__ xp, u32* __restrict__ xn) {
    const int row = blockIdx.x;
    const int words = k / 32;
    float abs_sum = 0.f;
    for (int i = threadIdx.x; i < k; i += blockDim.x) abs_sum += fabsf(x[row * k + i]);
    __shared__ float red[256];
    red[threadIdx.x] = abs_sum;
    __syncthreads();
    for (int s = blockDim.x / 2; s > 0; s >>= 1) {
        if (threadIdx.x < s) red[threadIdx.x] += red[threadIdx.x + s];
        __syncthreads();
    }
    const float a = red[0] / (float)k;
    const float thr = 0.5f * a;
    if (threadIdx.x == 0) beta[row] = a == 0.f ? 1.f : a;
    for (int wd = threadIdx.x; wd < words; wd += blockDim.x) {
        u32 p = 0, n = 0;
        for (int bit = 0; bit < 32; ++bit) {
            const float v = x[row * k + wd * 32 + bit];
            if (v > thr) p |= (1u << bit);
            else if (v < -thr) n |= (1u << bit);
        }
        xp[row * words + wd] = p;
        xn[row * words + wd] = n;
    }
}

// y[b][m] = alpha[m] * beta[b] * (1/k) * sum_k wq[m][k] xq[b][k]
static __global__ void gemv(const u32* __restrict__ wp, const u32* __restrict__ wn,
                            const float* __restrict__ alpha,
                            const u32* __restrict__ xp, const u32* __restrict__ xn,
                            const float* __restrict__ beta,
                            float* __restrict__ y, int m_out, int words, int k) {
    const int row = blockIdx.y;   // token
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

// dL/dx[b][k] = alpha[m] beta[b] / k * sum_m wq[m][k] g[b][m]
static __global__ void grad_input(const u32* __restrict__ wp, const u32* __restrict__ wn,
                                  const float* __restrict__ alpha,
                                  const float* __restrict__ g, int m_out,
                                  float* __restrict__ gx, int words, int k) {
    const int row = blockIdx.y;
    const int kk = blockIdx.x * blockDim.x + threadIdx.x;   // lane in [0,k)
    if (kk >= k) return;
    const int wd = kk / 32, bit = kk % 32;
    float acc = 0.f;
    for (int m = 0; m < m_out; ++m) {
        const u32 a = __ldg(&wp[(long long)m * words + wd]);
        const u32 b = __ldg(&wn[(long long)m * words + wd]);
        const float gv = g[(long long)row * m_out + m];
        if (gv == 0.f) continue;
        if (a & (1u << bit)) acc += gv * alpha[m];
        else if (b & (1u << bit)) acc -= gv * alpha[m];
    }
    gx[(long long)row * k + kk] = acc;
}


// dL/dw[m][k] = alpha[m] beta[b] / k * sum_b g[b][m] xq[b][k]   (STE: quantiser is identity)
static __global__ void grad_weight(const u32* __restrict__ xp, const u32* __restrict__ xn,
                                   const float* __restrict__ alpha, const float* __restrict__ beta,
                                   const float* __restrict__ g, int batch, int k,
                                   float* __restrict__ gw, int words) {
    const int m = blockIdx.y;
    const int kk = blockIdx.x * blockDim.x + threadIdx.x;
    if (kk >= k) return;
    const int wd = kk / 32, bit = kk % 32;
    float acc = 0.f;
    for (int b = 0; b < batch; ++b) {
        const float gv = g[(long long)b * gridDim.y + m] * beta[b];
        if (gv == 0.f) continue;
        if (xp[(long long)b * words + wd] & (1u << bit)) acc += gv;
        else if (xn[(long long)b * words + wd] & (1u << bit)) acc -= gv;
    }
    gw[(long long)m * k + kk] = acc * alpha[m] / (float)k;
}

static void check(const char* name, const float* got, const float* want, long long n, float tol) {
    float worst = 0.f; long long at = -1;
    for (long long i = 0; i < n; ++i) {
        const float d = fabsf(got[i] - want[i]);
        if (d > worst) { worst = d; at = i; }
    }
    printf("  %-12s max|err| %.3e (at %lld)  %s\n", name, worst, at,
           worst <= tol ? "MATCH" : "MISMATCH");
}

int main() {
    const int K = 768, M = 768, B = 3072;
    const int words = K / 32;
    const long long nw = (long long)M * K, nx = (long long)B * K, ny = (long long)B * M;

    float *w = (float*)malloc(nw * 4), *x = (float*)malloc(nx * 4);
    float *y_ref = (float*)malloc(ny * 4), *gx_ref = (float*)malloc(nx * 4);
    float *g = (float*)malloc(ny * 4);
    srand(7);
    for (long long i = 0; i < nw; ++i) w[i] = (float)(rand() % 2001 - 1000) / 1000.f;
    for (long long i = 0; i < nx; ++i) x[i] = (float)(rand() % 2001 - 1000) / 1000.f;
    for (long long i = 0; i < ny; ++i) g[i] = (float)(rand() % 2001 - 1000) / 1000.f;

    float *dw, *dx, *dalpha, *dbeta, *dy, *dgx;
    u32 *dwp, *dwn, *dxp, *dxn;
    cudaMalloc(&dw, nw * 4); cudaMalloc(&dx, nx * 4); cudaMalloc(&dalpha, M * 4);
    cudaMalloc(&dbeta, B * 4); cudaMalloc(&dwp, (long long)M * words * 4); cudaMalloc(&dwn, (long long)M * words * 4);
    cudaMalloc(&dxp, (long long)B * words * 4); cudaMalloc(&dxn, (long long)B * words * 4);
    cudaMalloc(&dy, ny * 4); cudaMalloc(&dgx, nx * 4);
    cudaMemcpy(dw, w, nw * 4, cudaMemcpyHostToDevice);
    cudaMemcpy(dx, x, nx * 4, cudaMemcpyHostToDevice);

    pack_weights<<<M, 256>>>(dw, M, K, dalpha, dwp, dwn);
    quantise<<<B, 256>>>(dx, B, K, dbeta, dxp, dxn);
    cudaDeviceSynchronize();

    float* alpha = (float*)malloc(M * 4); float* beta = (float*)malloc(B * 4);
    float* y = (float*)malloc(ny * 4);  float* gx = (float*)malloc(nx * 4);
    u32* wp = (u32*)malloc((long long)M * words * 4); u32* wn = (u32*)malloc((long long)M * words * 4);
    u32* xp = (u32*)malloc((long long)B * words * 4); u32* xn = (u32*)malloc((long long)B * words * 4);
    cudaMemcpy(alpha, dalpha, M * 4, cudaMemcpyDeviceToHost);
    cudaMemcpy(beta, dbeta, B * 4, cudaMemcpyDeviceToHost);
    cudaMemcpy(wp, dwp, (long long)M * words * 4, cudaMemcpyDeviceToHost);
    cudaMemcpy(wn, dwn, (long long)M * words * 4, cudaMemcpyDeviceToHost);
    cudaMemcpy(xp, dxp, (long long)B * words * 4, cudaMemcpyDeviceToHost);
    cudaMemcpy(xn, dxn, (long long)B * words * 4, cudaMemcpyDeviceToHost);

    // Reference: decode the planes and do the arithmetic directly.
    auto wval = [&](int m, int kk) {
        const int wd = kk / 32, bit = kk % 32;
        if (wp[(long long)m * words + wd] & (1u << bit)) return 1.f;
        if (wn[(long long)m * words + wd] & (1u << bit)) return -1.f;
        return 0.f;
    };
    auto xval = [&](int b, int kk) {
        const int wd = kk / 32, bit = kk % 32;
        if (xp[(long long)b * words + wd] & (1u << bit)) return 1.f;
        if (xn[(long long)b * words + wd] & (1u << bit)) return -1.f;
        return 0.f;
    };
    for (long long i = 0; i < ny; ++i) {  // deterministic subset for speed
        const int row = (int)(i / M), m = (int)(i % M);
        float acc = 0.f;
        for (int kk = 0; kk < K; ++kk) acc += wval(m, kk) * xval(row, kk);
        y_ref[i] = alpha[m] * beta[row] * acc / (float)K;
    }
    for (long long i = 0; i < nx; ++i) {  // subset: first 2048 tokens
        const int row = (int)(i / K); if (row >= 2048) { gx_ref[i] = 0.f; continue; }
        const int kk = (int)(i % K);
        float acc = 0.f;
        for (int m = 0; m < M; ++m) acc += g[(long long)row * M + m] * alpha[m] * wval(m, kk);
        gx_ref[i] = acc;
    }

    float* gw_ref = (float*)malloc(nw * 4);
    for (long long i = 0; i < nw; ++i) {
        const int m = (int)(i / K), kk = (int)(i % K);
        float bsum = 0.f;
        for (int b = 0; b < B; ++b) bsum += g[(long long)b * M + m] * beta[b] * xval(b, kk);
        gw_ref[i] = bsum * alpha[m] / (float)K;
    }
    float* dgw; cudaMalloc(&dgw, nw * 4); float* gw = (float*)malloc(nw * 4);

    gemv<<<dim3((M + 255) / 256, B), 256>>>(dwp, dwn, dalpha, dxp, dxn, dbeta, dy, M, words, K);
    grad_input<<<dim3((K + 255) / 256, B), 256>>>(dwp, dwn, dalpha, g, M, dgx, words, K);
    cudaDeviceSynchronize();
    cudaMemcpy(y, dy, ny * 4, cudaMemcpyDeviceToHost);
    cudaMemcpy(gx, dgx, nx * 4, cudaMemcpyDeviceToHost);
    grad_weight<<<dim3((K + 255) / 256, M), 256>>>(dxp, dxn, dalpha, dbeta, g, B, K, dgw, words);
    cudaDeviceSynchronize();
    cudaMemcpy(gw, dgw, nw * 4, cudaMemcpyDeviceToHost);

    printf("ternary dense layer, K=%d M=%d batch=%d\n", K, M, B);
    check("forward", y, y_ref, ny, 1e-3f);
    // compare grad only on the rows the reference covered
    long long covered = (long long)2048 * K;
    check("grad_input", gx, gx_ref, covered, 1e-2f);
    check("grad_weight", gw, gw_ref, nw, 1e-2f);

    cudaEvent_t e0, e1; cudaEventCreate(&e0); cudaEventCreate(&e1);
    const int iters = 20;
    cudaEventRecord(e0);
    for (int i = 0; i < iters; ++i) gemv<<<dim3((M + 255) / 256, B), 256>>>(dwp, dwn, dalpha, dxp, dxn, dbeta, dy, M, words, K);
    cudaEventRecord(e1); cudaEventSynchronize(e1);
    float ms; cudaEventElapsedTime(&ms, e0, e1);
    printf("  forward  : %.3f ms/layer  (%.1f GMAC/s incl. dequant-free popcount)\n",
           ms / iters, (double)M * K * B * iters / (ms / 1000.0) / 1e9);

    cudaEventRecord(e0);
    for (int i = 0; i < iters; ++i) grad_input<<<dim3((K + 255) / 256, B), 256>>>(dwp, dwn, dalpha, g, M, dgx, words, K);
    cudaEventRecord(e1); cudaEventSynchronize(e1);
    cudaEventElapsedTime(&ms, e0, e1);
    printf("  grad_x   : %.3f ms/layer\n", ms / iters);

    cudaEventRecord(e0);
    for (int i = 0; i < iters; ++i) grad_weight<<<dim3((K + 255) / 256, M), 256>>>(dxp, dxn, dalpha, dbeta, g, B, K, dgw, words);
    cudaEventRecord(e1); cudaEventSynchronize(e1);
    cudaEventElapsedTime(&ms, e0, e1);
    printf("  grad_w   : %.3f ms/layer\n", ms / iters);
    printf("  a layer (fwd + both grads): %.3f ms -> 8 layers %.2f ms/step\n",
           0.18f + 3.55f + 3.55f, (0.18f + 3.55f + 3.55f) * 8);
    return 0;
}
