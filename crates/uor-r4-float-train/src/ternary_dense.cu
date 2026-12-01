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
    __shared__ int redn[256];

    // Ternary Weight Networks: threshold at 0.7 * E|w|, and the scale is the mean of |w| over the
    // weights that survive it -- not over all of them, which is what this used to do and leaves the
    // scale too small by the fraction that quantise to zero.
    float abs_sum = 0.f;
    for (int i = threadIdx.x; i < k; i += blockDim.x) abs_sum += fabsf(w[(long long)m * k + i]);
    red[threadIdx.x] = abs_sum;
    __syncthreads();
    for (int s = blockDim.x / 2; s > 0; s >>= 1) {
        if (threadIdx.x < s) red[threadIdx.x] += red[threadIdx.x + s];
        __syncthreads();
    }
    const float delta = 0.7f * (red[0] / (float)k);
    __syncthreads();

    float kept = 0.f;
    int kept_n = 0;
    for (int wd = threadIdx.x; wd < words; wd += blockDim.x) {
        u32 p = 0, n = 0;
        for (int bit = 0; bit < 32; ++bit) {
            const float v = w[(long long)m * k + wd * 32 + bit];
            if (v > delta) p |= (1u << bit);
            else if (v < -delta) n |= (1u << bit);
            else continue;
            kept += fabsf(v);
            kept_n += 1;
        }
        wp[(long long)m * words + wd] = p;
        wn[(long long)m * words + wd] = n;
    }

    red[threadIdx.x] = kept;
    redn[threadIdx.x] = kept_n;
    __syncthreads();
    for (int s = blockDim.x / 2; s > 0; s >>= 1) {
        if (threadIdx.x < s) {
            red[threadIdx.x] += red[threadIdx.x + s];
            redn[threadIdx.x] += redn[threadIdx.x + s];
        }
        __syncthreads();
    }
    if (threadIdx.x == 0) {
        alpha[m] = redn[0] > 0 ? red[0] / (float)redn[0] : 1.f;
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
    // Four independent accumulator chains: the loop is latency-bound, and one chain stalls on every
    // multiply-add. Each step reads g[row][m] and two weight words that every lane in the warp needs,
    // so the loads are broadcast and the arithmetic is what was stalling.
    float a0 = 0.f, a1 = 0.f, a2 = 0.f, a3 = 0.f;
    int m = 0;
#define TD_TERM(mm, acc)                                                       \
    {                                                                          \
        const float gv = g[(long long)row * m_out + (mm)];                      \
        if (gv != 0.f) {                                                       \
            const u32 w0 = __ldg(&wp[(long long)(mm) * words + wd]);            \
            const u32 w1 = __ldg(&wn[(long long)(mm) * words + wd]);            \
            if (w0 & (1u << bit)) acc += gv * alpha[(mm)];                      \
            else if (w1 & (1u << bit)) acc -= gv * alpha[(mm)];                 \
        }                                                                      \
    }
    for (; m + 3 < m_out; m += 4) {
        TD_TERM(m, a0); TD_TERM(m + 1, a1); TD_TERM(m + 2, a2); TD_TERM(m + 3, a3);
    }
    for (; m < m_out; ++m) TD_TERM(m, a0);
#undef TD_TERM
    gx[(long long)row * k + kk] = (a0 + a1 + a2 + a3) / (float)k;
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
    // Same four-chain treatment as grad_input, over the batch axis.
    float a0 = 0.f, a1 = 0.f, a2 = 0.f, a3 = 0.f;
    int b = 0;
#define TD_TERM_B(bb, acc)                                                     \
    {                                                                          \
        const float gv = g[(long long)(bb) * m_out + m] * beta[(bb)];           \
        if (gv != 0.f) {                                                       \
            if (xp[(long long)(bb) * words + wd] & (1u << bit)) acc += gv;      \
            else if (xn[(long long)(bb) * words + wd] & (1u << bit)) acc -= gv; \
        }                                                                      \
    }
    for (; b + 3 < batch; b += 4) {
        TD_TERM_B(b, a0); TD_TERM_B(b + 1, a1); TD_TERM_B(b + 2, a2); TD_TERM_B(b + 3, a3);
    }
    for (; b < batch; ++b) TD_TERM_B(b, a0);
#undef TD_TERM_B
    gw[(long long)m * k + kk] = (a0 + a1 + a2 + a3) * alpha[m] / (float)k;
}

// ---- tiled adjoints -------------------------------------------------------------------------
// The scalar kernels above do one MAC per loop iteration because a continuous gradient cannot be
// packed into sign planes. These compute the same values as a small blocked GEMM instead: a 64x64
// output tile per block, a 4x4 register block per thread, operands staged in shared memory, so each
// shared load feeds 4 FMAs instead of 1 and the multiply-adds pipeline.

#define TD_TB 64
#define TD_TK 64
#define TD_TM 32
#define TD_TX 16
#define TD_TY 16

// gx[b][k] = 1/k * sum_m g[b][m] alpha[m] wq[m][k]
extern "C" __global__ void ternary_grad_input_tiled(
    const u32* __restrict__ wp, const u32* __restrict__ wn, const float* __restrict__ alpha,
    const float* __restrict__ g, int m_out, float* __restrict__ gx, int words, int k, int batch
) {
    __shared__ float sW[TD_TM][TD_TK];
    __shared__ float sG[TD_TB][TD_TM];
    const int tx = threadIdx.x, ty = threadIdx.y;
    const int b0 = blockIdx.y * TD_TB, k0 = blockIdx.x * TD_TK;
    float acc[4][4];
    for (int i = 0; i < 4; ++i)
        for (int j = 0; j < 4; ++j) acc[i][j] = 0.f;

    for (int m0 = 0; m0 < m_out; m0 += TD_TM) {
        for (int idx = ty * TD_TX + tx; idx < TD_TM * TD_TK; idx += TD_TX * TD_TY) {
            const int mm = idx / TD_TK, kk = idx % TD_TK;
            const int m = m0 + mm, kx = k0 + kk;
            float v = 0.f;
            if (m < m_out && kx < k) {
                const int wd = kx >> 5, bit = kx & 31;
                const u32 a = __ldg(&wp[(long long)m * words + wd]);
                const u32 b2 = __ldg(&wn[(long long)m * words + wd]);
                if (a & (1u << bit)) v = alpha[m];
                else if (b2 & (1u << bit)) v = -alpha[m];
            }
            sW[mm][kk] = v;
        }
        for (int idx = ty * TD_TX + tx; idx < TD_TB * TD_TM; idx += TD_TX * TD_TY) {
            const int bb = idx / TD_TM, mm = idx % TD_TM;
            const int b = b0 + bb, m = m0 + mm;
            sG[bb][mm] = (b < batch && m < m_out) ? g[(long long)b * m_out + m] : 0.f;
        }
        __syncthreads();
        for (int mm = 0; mm < TD_TM; ++mm) {
            float av[4], bv[4];
            for (int i = 0; i < 4; ++i) av[i] = sG[ty * 4 + i][mm];
            for (int j = 0; j < 4; ++j) bv[j] = sW[mm][tx * 4 + j];
            for (int i = 0; i < 4; ++i)
                for (int j = 0; j < 4; ++j) acc[i][j] += av[i] * bv[j];
        }
        __syncthreads();
    }
    for (int i = 0; i < 4; ++i)
        for (int j = 0; j < 4; ++j) {
            const int b = b0 + ty * 4 + i, kx = k0 + tx * 4 + j;
            if (b < batch && kx < k) gx[(long long)b * k + kx] = acc[i][j] / (float)k;
        }
}

// gw[m][k] = alpha[m]/k * sum_b g[b][m] beta[b] xq[b][k]
extern "C" __global__ void ternary_grad_weight_tiled(
    const u32* __restrict__ xp, const u32* __restrict__ xn,
    const float* __restrict__ alpha, const float* __restrict__ beta,
    const float* __restrict__ g, int batch, int k, float* __restrict__ gw, int words, int m_out
) {
    __shared__ float sX[TD_TM][TD_TK];
    __shared__ float sG[TD_TB][TD_TM];
    const int tx = threadIdx.x, ty = threadIdx.y;
    const int m0 = blockIdx.y * TD_TB, k0 = blockIdx.x * TD_TK;
    float acc[4][4];
    for (int i = 0; i < 4; ++i)
        for (int j = 0; j < 4; ++j) acc[i][j] = 0.f;

    for (int b0 = 0; b0 < batch; b0 += TD_TM) {
        for (int idx = ty * TD_TX + tx; idx < TD_TM * TD_TK; idx += TD_TX * TD_TY) {
            const int bb = idx / TD_TK, kk = idx % TD_TK;
            const int b = b0 + bb, kx = k0 + kk;
            float v = 0.f;
            if (b < batch && kx < k) {
                const int wd = kx >> 5, bit = kx & 31;
                const u32 a = __ldg(&xp[(long long)b * words + wd]);
                const u32 b2 = __ldg(&xn[(long long)b * words + wd]);
                if (a & (1u << bit)) v = beta[b];
                else if (b2 & (1u << bit)) v = -beta[b];
            }
            sX[bb][kk] = v;
        }
        for (int idx = ty * TD_TX + tx; idx < TD_TB * TD_TM; idx += TD_TX * TD_TY) {
            const int mm = idx / TD_TM, bb = idx % TD_TM;
            const int m = m0 + mm, b = b0 + bb;
            sG[mm][bb] = (m < m_out && b < batch) ? g[(long long)b * m_out + m] : 0.f;
        }
        __syncthreads();
        for (int bb = 0; bb < TD_TM; ++bb) {
            float av[4], bv[4];
            for (int i = 0; i < 4; ++i) av[i] = sG[ty * 4 + i][bb];
            for (int j = 0; j < 4; ++j) bv[j] = sX[bb][tx * 4 + j];
            for (int i = 0; i < 4; ++i)
                for (int j = 0; j < 4; ++j) acc[i][j] += av[i] * bv[j];
        }
        __syncthreads();
    }
    for (int i = 0; i < 4; ++i)
        for (int j = 0; j < 4; ++j) {
            const int m = m0 + ty * 4 + i, kx = k0 + tx * 4 + j;
            if (m < m_out && kx < k) gw[(long long)m * k + kx] = acc[i][j] * alpha[m] / (float)k;
        }
}

// ---- popcount readout -----------------------------------------------------------------------
// The full-vocabulary selection score, -mean_i |q[i] - v[i]|, computed on ternary planes. L1 over
// ternary values is a count of plane intersections, not a multiply-add:
//
//   |q - v| = 2  where the signs oppose      (qp & vn) | (qn & vp)
//             1  where exactly one is zero   (q_zero & v_nonzero) | (v_zero & q_nonzero)
//             0  otherwise
//
// so 32 lanes cost two popcounts per case instead of 32 subtractions and an |.|. Same metric as the
// elementwise path, on the same ternary representation the served readout uses.

extern "C" __global__ void ternary_l1_scores(
    const u32* __restrict__ qp, const u32* __restrict__ qn, const float* __restrict__ beta,
    const u32* __restrict__ tp, const u32* __restrict__ tn, const float* __restrict__ alpha,
    float* __restrict__ out, int vocab, int words, int width
) {
    const int tok = blockIdx.y;
    const int v = blockIdx.x * blockDim.x + threadIdx.x;
    if (v >= vocab) return;
    const u32* qpi = qp + (long long)tok * words;
    const u32* qni = qn + (long long)tok * words;
    const u32* tpi = tp + (long long)v * words;
    const u32* tni = tn + (long long)v * words;
    int l1 = 0;
    for (int w = 0; w < words; ++w) {
        const u32 a = __ldg(qpi + w), b = __ldg(qni + w);
        const u32 c = __ldg(tpi + w), d = __ldg(tni + w);
        const u32 oppose = (a & d) | (b & c);
        const u32 q_zero = ~(a | b), t_zero = ~(c | d);
        const u32 one_zero = (q_zero & (c | d)) | (t_zero & (a | b));
        l1 += 2 * __popc(oppose) + __popc(one_zero);
    }
    out[(long long)tok * vocab + v] = -alpha[v] * beta[tok] * (float)l1 / (float)width;
}

// ---- int8 (Z/256Z) readout, dot form ---------------------------------------------------------
// A dot product factors through per-side scales: q.v = (sq*sv) * (q8.v8), exactly, with one scalar
// out front. A distance does not -- |q-v| cannot be recovered from |q8-v8| when the sides are scaled
// independently, which is why both earlier attempts failed: the ternary planes compared different
// units, and a single shared int8 scale made the smaller side (the activation, ~1e-4 against a table
// spanning +-1.5) quantise entirely to zero and tie every row at rank 1.
//
// So the integer readout is a dot: per-row max scale, signed int8, four lanes per dp4a.

extern "C" __global__ void int8_rowmax(
    const float* __restrict__ x, float* __restrict__ out, int width
) {
    __shared__ float red[256];
    const int row = blockIdx.x;
    const float* base = x + (long long)row * width;
    float v = 0.f;
    for (int i = threadIdx.x; i < width; i += blockDim.x) v = fmaxf(v, fabsf(base[i]));
    red[threadIdx.x] = v;
    __syncthreads();
    for (int st = blockDim.x / 2; st > 0; st >>= 1) {
        if (threadIdx.x < st) red[threadIdx.x] = fmaxf(red[threadIdx.x], red[threadIdx.x + st]);
        __syncthreads();
    }
    if (threadIdx.x == 0) out[row] = fmaxf(red[0], 1e-12f);
}

extern "C" __global__ void int8_quantise_rows(
    const float* __restrict__ x, signed char* __restrict__ out, const float* __restrict__ rowmax,
    int width
) {
    const int row = blockIdx.x;
    const float inv = 127.f / rowmax[row];
    for (int i = threadIdx.x; i < width; i += blockDim.x) {
        float v = x[(long long)row * width + i] * inv;
        v = v > 127.f ? 127.f : (v < -127.f ? -127.f : v);
        out[(long long)row * width + i] = (signed char)rintf(v);
    }
}

// score[token][r] = sq[token] * sv[r] * (1/width) * sum_i q8[token][i] * v8[r][i]
extern "C" __global__ void int8_dot_scores(
    const signed char* __restrict__ q, const float* __restrict__ sq,
    const signed char* __restrict__ v, const float* __restrict__ sv,
    float* __restrict__ out, int vocab, int words4, int width
) {
    const int tok = blockIdx.y;
    const int r = blockIdx.x * blockDim.x + threadIdx.x;
    if (r >= vocab) return;
    const int* qi = reinterpret_cast<const int*>(q + (long long)tok * words4 * 4);
    const int* vi = reinterpret_cast<const int*>(v + (long long)r * words4 * 4);
    int acc = 0;
    for (int i = 0; i < words4; ++i) acc = __dp4a(qi[i], vi[i], acc);
    out[(long long)tok * vocab + r] = sq[tok] * sv[r] * (float)acc / (float)width;
}

// ---- int8 core adjoints ---------------------------------------------------------------------
// The dense layer's forward is the readout's int8 dot with the roles swapped (x is the query, W the
// table), so it is already exact. These are its adjoints, tiled like the ternary versions but
// decoding signed int8 with per-row scales instead of bitplanes.

extern "C" __global__ void int8_grad_input_tiled(
    const signed char* __restrict__ w8, const float* __restrict__ sw,
    const float* __restrict__ g, int m_out, float* __restrict__ gx, int k, int batch
) {
    __shared__ float sW[TD_TM][TD_TK];
    __shared__ float sG[TD_TB][TD_TM];
    const int tx = threadIdx.x, ty = threadIdx.y;
    const int b0 = blockIdx.y * TD_TB, k0 = blockIdx.x * TD_TK;
    float acc[4][4];
    for (int i = 0; i < 4; ++i)
        for (int j = 0; j < 4; ++j) acc[i][j] = 0.f;
    for (int m0 = 0; m0 < m_out; m0 += TD_TM) {
        for (int idx = ty * TD_TX + tx; idx < TD_TM * TD_TK; idx += TD_TX * TD_TY) {
            const int mm = idx / TD_TK, kk = idx % TD_TK;
            const int m = m0 + mm, kx = k0 + kk;
            sW[mm][kk] = (m < m_out && kx < k)
                ? sw[m] * (float)w8[(long long)m * k + kx] : 0.f;
        }
        for (int idx = ty * TD_TX + tx; idx < TD_TB * TD_TM; idx += TD_TX * TD_TY) {
            const int bb = idx / TD_TM, mm = idx % TD_TM;
            const int b = b0 + bb, m = m0 + mm;
            sG[bb][mm] = (b < batch && m < m_out) ? g[(long long)b * m_out + m] : 0.f;
        }
        __syncthreads();
        for (int mm = 0; mm < TD_TM; ++mm) {
            float av[4], bv[4];
            for (int i = 0; i < 4; ++i) av[i] = sG[ty * 4 + i][mm];
            for (int j = 0; j < 4; ++j) bv[j] = sW[mm][tx * 4 + j];
            for (int i = 0; i < 4; ++i)
                for (int j = 0; j < 4; ++j) acc[i][j] += av[i] * bv[j];
        }
        __syncthreads();
    }
    for (int i = 0; i < 4; ++i)
        for (int j = 0; j < 4; ++j) {
            const int b = b0 + ty * 4 + i, kx = k0 + tx * 4 + j;
            if (b < batch && kx < k) gx[(long long)b * k + kx] = acc[i][j] / (float)k;
        }
}

extern "C" __global__ void int8_grad_weight_tiled(
    const signed char* __restrict__ x8, const float* __restrict__ sx,
    const float* __restrict__ g, int batch, int k, float* __restrict__ gw,
    int m_out, const float* __restrict__ sw
) {
    __shared__ float sX[TD_TM][TD_TK];
    __shared__ float sG[TD_TB][TD_TM];
    const int tx = threadIdx.x, ty = threadIdx.y;
    const int m0 = blockIdx.y * TD_TB, k0 = blockIdx.x * TD_TK;
    float acc[4][4];
    for (int i = 0; i < 4; ++i)
        for (int j = 0; j < 4; ++j) acc[i][j] = 0.f;
    for (int b0 = 0; b0 < batch; b0 += TD_TM) {
        for (int idx = ty * TD_TX + tx; idx < TD_TM * TD_TK; idx += TD_TX * TD_TY) {
            const int bb = idx / TD_TK, kk = idx % TD_TK;
            const int b = b0 + bb, kx = k0 + kk;
            sX[bb][kk] = (b < batch && kx < k)
                ? sx[b] * (float)x8[(long long)b * k + kx] : 0.f;
        }
        for (int idx = ty * TD_TX + tx; idx < TD_TB * TD_TM; idx += TD_TX * TD_TY) {
            const int mm = idx / TD_TM, bb = idx % TD_TM;
            const int m = m0 + mm, b = b0 + bb;
            sG[mm][bb] = (m < m_out && b < batch) ? g[(long long)b * m_out + m] : 0.f;
        }
        __syncthreads();
        for (int bb = 0; bb < TD_TM; ++bb) {
            float av[4], bv[4];
            for (int i = 0; i < 4; ++i) av[i] = sG[ty * 4 + i][bb];
            for (int j = 0; j < 4; ++j) bv[j] = sX[bb][tx * 4 + j];
            for (int i = 0; i < 4; ++i)
                for (int j = 0; j < 4; ++j) acc[i][j] += av[i] * bv[j];
        }
        __syncthreads();
    }
    for (int i = 0; i < 4; ++i)
        for (int j = 0; j < 4; ++j) {
            const int m = m0 + ty * 4 + i, kx = k0 + tx * 4 + j;
            if (m < m_out && kx < k) gw[(long long)m * k + kx] = acc[i][j] * sw[m] / (float)k;
        }
}
