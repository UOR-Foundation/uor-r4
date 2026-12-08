// Causal Tsallis-16 attention for training, included by kernels.cu.
//
// The Python reference: s = (q·k)/sqrt(D), masked to j <= i, d = s - max, u = clamp(1 + d/16, 0, 1),
// w = u^16 (four squarings), p = w / sum(w), out = p·V. Q, K, V and the scores are FP32 (the Studio's
// attention is FP32 apart from its projections' inputs). GQA: head h reads kv head h / (H / KV).
// Layouts: q, out, dout [B, H, T, D]; k, v [B, KV, T, D]; stats [B, H, T, 2] = (max, Z) per row;
// rstats [B, H, T, 2] = (g, c) per row for the key-side backward. One block per query row (fwd,
// bwd_q) or per key (bwd_kv); dynamic shared memory holds a row's scores.
//
// Backward (exact for the reference's autograd): p = w/Z gives dw_j = (dp_j - g)/Z with
// dp_j = dout_i·v_j and g = sum_j dp_j p_j; the clamp passes gradient where 0 <= x <= 1 (torch's
// inclusive clamp), giving dd_j = dw_j·u^15; d = s - max gives ds_j = dd_j plus, for each argmax j,
// an equal share c = (-sum_j dd_j)/#argmax (torch's amax backward); s = q·k/denom.

__device__ __forceinline__ float dotD(const float* a, const float* b, u32 D) {
    float s = 0.0f;
    for (u32 d = 0; d < D; ++d) s = __fadd_rn(s, __fmul_rn(a[d], b[d]));
    return s;
}

__device__ float block_reduce(float v, float* red, bool is_max) {
    const u32 t = threadIdx.x;
    red[t] = v;
    __syncthreads();
    for (u32 s = blockDim.x / 2; s > 0; s >>= 1) {
        if (t < s) red[t] = is_max ? fmaxf(red[t], red[t + s]) : __fadd_rn(red[t], red[t + s]);
        __syncthreads();
    }
    const float r = red[0];
    __syncthreads();
    return r;
}

__device__ __forceinline__ float pow16(float u) {
    u = __fmul_rn(u, u);
    u = __fmul_rn(u, u);
    u = __fmul_rn(u, u);
    return __fmul_rn(u, u);
}

__device__ __forceinline__ float pre_clamp(float s, float m) {
    return __fadd_rn(1.0f, __fdiv_rn(__fsub_rn(s, m), 16.0f));
}

__device__ __forceinline__ float u15(float x) {
    const float u2 = __fmul_rn(x, x), u4 = __fmul_rn(u2, u2), u8 = __fmul_rn(u4, u4);
    return __fmul_rn(__fmul_rn(u8, u4), __fmul_rn(u2, x));
}

// ---- Row form: the scores come from a batched matmul, these kernels do only the Tsallis-16 step. ----
// raw, p, dp, ds: [R, T] row-major, row r is query i = r % T (causal: j <= i); the score is
// s = raw / denom (raw = q·k from the matmul), and the backward returns the gradient of raw. One
// 256-thread block per row, coalesced over j. Same formulas as attn_fwd / attn_bwd_q above; only the
// summation order of the row reductions differs.
#define ROW_THREADS 256

extern "C" __global__ void tsallis_rows_fwd(const float* __restrict__ raw, float* __restrict__ p, u32 T, float denom) {
    __shared__ float red[ROW_THREADS];
    const unsigned long long base = (unsigned long long)blockIdx.x * T;
    const u32 i = blockIdx.x % T;
    float m = -INFINITY;
    for (u32 j = threadIdx.x; j <= i; j += blockDim.x) m = fmaxf(m, __fdiv_rn(raw[base + j], denom));
    m = block_reduce(m, red, true);
    float z = 0.0f;
    for (u32 j = threadIdx.x; j <= i; j += blockDim.x)
        z = __fadd_rn(z, pow16(fminf(fmaxf(pre_clamp(__fdiv_rn(raw[base + j], denom), m), 0.0f), 1.0f)));
    z = block_reduce(z, red, false);
    for (u32 j = threadIdx.x; j < T; j += blockDim.x)
        p[base + j] = j <= i ? __fdiv_rn(pow16(fminf(fmaxf(pre_clamp(__fdiv_rn(raw[base + j], denom), m), 0.0f), 1.0f)), z) : 0.0f;
}

extern "C" __global__ void tsallis_rows_bwd(
    const float* __restrict__ raw, const float* __restrict__ p, const float* __restrict__ dp,
    float* __restrict__ ds, u32 T, float denom
) {
    __shared__ float red[ROW_THREADS];
    const unsigned long long base = (unsigned long long)blockIdx.x * T;
    const u32 i = blockIdx.x % T;
    float m = -INFINITY;
    for (u32 j = threadIdx.x; j <= i; j += blockDim.x) m = fmaxf(m, __fdiv_rn(raw[base + j], denom));
    m = block_reduce(m, red, true);
    float z = 0.0f, g = 0.0f;
    for (u32 j = threadIdx.x; j <= i; j += blockDim.x) {
        z = __fadd_rn(z, pow16(fminf(fmaxf(pre_clamp(__fdiv_rn(raw[base + j], denom), m), 0.0f), 1.0f)));
        g = __fadd_rn(g, __fmul_rn(dp[base + j], p[base + j]));
    }
    z = block_reduce(z, red, false);
    g = block_reduce(g, red, false);
    float dmax = 0.0f, cnt = 0.0f;
    for (u32 j = threadIdx.x; j <= i; j += blockDim.x) {
        const float sj = __fdiv_rn(raw[base + j], denom);
        const float x = pre_clamp(sj, m);
        const float dw = __fdiv_rn(__fsub_rn(dp[base + j], g), z);
        const float dd = (x >= 0.0f && x <= 1.0f) ? __fmul_rn(dw, u15(x)) : 0.0f;
        ds[base + j] = dd;
        dmax = __fsub_rn(dmax, dd);
        if (sj == m) cnt = __fadd_rn(cnt, 1.0f);
    }
    dmax = block_reduce(dmax, red, false);
    cnt = block_reduce(cnt, red, false);
    const float c = __fdiv_rn(dmax, cnt);
    // Each thread revisits only the j it wrote above, so no barrier is needed before the share.
    // The output is the gradient of raw: d(raw) = d(s) / denom.
    for (u32 j = threadIdx.x; j < T; j += blockDim.x) {
        if (j > i) {
            ds[base + j] = 0.0f;
        } else {
            const float d = __fdiv_rn(raw[base + j], denom) == m ? __fadd_rn(ds[base + j], c) : ds[base + j];
            ds[base + j] = __fdiv_rn(d, denom);
        }
    }
}

// shared: s[T] | red[blockDim] | qi[D]
extern "C" __global__ void attn_fwd(
    const float* __restrict__ q, const float* __restrict__ k, const float* __restrict__ v,
    float* __restrict__ out, float* __restrict__ stats,
    u32 B, u32 H, u32 KV, u32 T, u32 D, float denom
) {
    extern __shared__ float sh[];
    float* s = sh;
    float* red = sh + T;
    float* qi = red + blockDim.x;
    const u32 row = blockIdx.x;  // (b*H + h)*T + i
    const u32 i = row % T;
    const u32 bh = row / T;
    const u32 h = bh % H, b = bh / H;
    const u32 kvh = h / (H / KV);
    const float* kb = k + ((unsigned long long)(b * KV + kvh) * T) * D;
    const float* vb = v + ((unsigned long long)(b * KV + kvh) * T) * D;
    for (u32 d = threadIdx.x; d < D; d += blockDim.x) qi[d] = q[(unsigned long long)row * D + d];
    __syncthreads();
    float m = -INFINITY;
    for (u32 j = threadIdx.x; j <= i; j += blockDim.x) {
        const float sj = __fdiv_rn(dotD(qi, kb + (unsigned long long)j * D, D), denom);
        s[j] = sj;
        m = fmaxf(m, sj);
    }
    m = block_reduce(m, red, true);
    float z = 0.0f;
    for (u32 j = threadIdx.x; j <= i; j += blockDim.x) {
        const float w = pow16(fminf(fmaxf(pre_clamp(s[j], m), 0.0f), 1.0f));
        s[j] = w;
        z = __fadd_rn(z, w);
    }
    z = block_reduce(z, red, false);
    for (u32 j = threadIdx.x; j <= i; j += blockDim.x) s[j] = __fdiv_rn(s[j], z);
    __syncthreads();
    for (u32 d = threadIdx.x; d < D; d += blockDim.x) {
        float acc = 0.0f;
        for (u32 j = 0; j <= i; ++j) acc = __fadd_rn(acc, __fmul_rn(s[j], vb[(unsigned long long)j * D + d]));
        out[(unsigned long long)row * D + d] = acc;
    }
    if (threadIdx.x == 0) {
        stats[row * 2] = m;
        stats[row * 2 + 1] = z;
    }
}

// Per query row: dq and the row scalars (g, c). shared: ds[T] | red[blockDim] | qi[D] | di[D]
extern "C" __global__ void attn_bwd_q(
    const float* __restrict__ q, const float* __restrict__ k, const float* __restrict__ v,
    const float* __restrict__ dout, const float* __restrict__ stats,
    float* __restrict__ dq, float* __restrict__ rstats,
    u32 B, u32 H, u32 KV, u32 T, u32 D, float denom
) {
    extern __shared__ float sh[];
    float* ds = sh;
    float* red = sh + T;
    float* qi = red + blockDim.x;
    float* di = qi + D;
    const u32 row = blockIdx.x;
    const u32 i = row % T;
    const u32 bh = row / T;
    const u32 h = bh % H, b = bh / H;
    const u32 kvh = h / (H / KV);
    const float* kb = k + ((unsigned long long)(b * KV + kvh) * T) * D;
    const float* vb = v + ((unsigned long long)(b * KV + kvh) * T) * D;
    for (u32 d = threadIdx.x; d < D; d += blockDim.x) {
        qi[d] = q[(unsigned long long)row * D + d];
        di[d] = dout[(unsigned long long)row * D + d];
    }
    __syncthreads();
    const float m = stats[row * 2], z = stats[row * 2 + 1];
    // pass 1: dp_j into ds, g = sum_j dp_j p_j
    float g = 0.0f;
    for (u32 j = threadIdx.x; j <= i; j += blockDim.x) {
        const float sj = __fdiv_rn(dotD(qi, kb + (unsigned long long)j * D, D), denom);
        const float p = __fdiv_rn(pow16(fminf(fmaxf(pre_clamp(sj, m), 0.0f), 1.0f)), z);
        const float dp = dotD(di, vb + (unsigned long long)j * D, D);
        ds[j] = dp;
        g = __fadd_rn(g, __fmul_rn(dp, p));
    }
    g = block_reduce(g, red, false);
    // pass 2: dd_j, the max's total and the argmax count
    float dmax = 0.0f, cnt = 0.0f;
    for (u32 j = threadIdx.x; j <= i; j += blockDim.x) {
        const float sj = __fdiv_rn(dotD(qi, kb + (unsigned long long)j * D, D), denom);
        const float x = pre_clamp(sj, m);
        const float dw = __fdiv_rn(__fsub_rn(ds[j], g), z);
        const float dd = (x >= 0.0f && x <= 1.0f) ? __fmul_rn(dw, u15(x)) : 0.0f;
        ds[j] = dd;
        dmax = __fsub_rn(dmax, dd);
        if (sj == m) cnt = __fadd_rn(cnt, 1.0f);
    }
    dmax = block_reduce(dmax, red, false);
    cnt = block_reduce(cnt, red, false);
    const float c = __fdiv_rn(dmax, cnt);
    // pass 3: the argmax share
    for (u32 j = threadIdx.x; j <= i; j += blockDim.x) {
        const float sj = __fdiv_rn(dotD(qi, kb + (unsigned long long)j * D, D), denom);
        if (sj == m) ds[j] = __fadd_rn(ds[j], c);
    }
    __syncthreads();
    for (u32 d = threadIdx.x; d < D; d += blockDim.x) {
        float acc = 0.0f;
        for (u32 j = 0; j <= i; ++j) acc = __fadd_rn(acc, __fmul_rn(ds[j], kb[(unsigned long long)j * D + d]));
        dq[(unsigned long long)row * D + d] = __fdiv_rn(acc, denom);
    }
    if (threadIdx.x == 0) {
        rstats[row * 2] = g;
        rstats[row * 2 + 1] = c;
    }
}

// Per key j of kv head kvh: dk_j and dv_j summed over the group's query heads and rows i >= j.
// shared: ds[T] | pp[T] | kj[D] | vj[D]. Needs D <= 4 * blockDim.
extern "C" __global__ void attn_bwd_kv(
    const float* __restrict__ q, const float* __restrict__ k, const float* __restrict__ v,
    const float* __restrict__ dout, const float* __restrict__ stats, const float* __restrict__ rstats,
    float* __restrict__ dk, float* __restrict__ dv,
    u32 B, u32 H, u32 KV, u32 T, u32 D, float denom
) {
    extern __shared__ float sh[];
    float* ds = sh;
    float* pp = sh + T;
    float* kj = pp + T;
    float* vj = kj + D;
    const u32 key = blockIdx.x;  // (b*KV + kvh)*T + j
    const u32 j = key % T;
    const u32 bk = key / T;
    const u32 kvh = bk % KV, b = bk / KV;
    const u32 rep = H / KV;
    for (u32 d = threadIdx.x; d < D; d += blockDim.x) {
        kj[d] = k[(unsigned long long)key * D + d];
        vj[d] = v[(unsigned long long)key * D + d];
    }
    __syncthreads();
    float acck[4] = {0, 0, 0, 0}, accv[4] = {0, 0, 0, 0};
    for (u32 r = 0; r < rep; ++r) {
        const u32 h = kvh * rep + r;
        const unsigned long long rbase = (unsigned long long)(b * H + h) * T;
        for (u32 i = j + threadIdx.x; i < T; i += blockDim.x) {
            const unsigned long long ri = rbase + i;
            const float m = stats[ri * 2], z = stats[ri * 2 + 1];
            const float g = rstats[ri * 2], c = rstats[ri * 2 + 1];
            const float sj = __fdiv_rn(dotD(q + ri * D, kj, D), denom);
            const float x = pre_clamp(sj, m);
            const float p = __fdiv_rn(pow16(fminf(fmaxf(x, 0.0f), 1.0f)), z);
            const float dw = __fdiv_rn(__fsub_rn(dotD(dout + ri * D, vj, D), g), z);
            const float dd = (x >= 0.0f && x <= 1.0f) ? __fmul_rn(dw, u15(x)) : 0.0f;
            ds[i] = sj == m ? __fadd_rn(dd, c) : dd;
            pp[i] = p;
        }
        __syncthreads();
        for (u32 t = 0; t < 4; ++t) {
            const u32 d = threadIdx.x + t * blockDim.x;
            if (d >= D) break;
            for (u32 i = j; i < T; ++i) {
                acck[t] = __fadd_rn(acck[t], __fmul_rn(ds[i], q[(rbase + i) * D + d]));
                accv[t] = __fadd_rn(accv[t], __fmul_rn(pp[i], dout[(rbase + i) * D + d]));
            }
        }
        __syncthreads();
    }
    for (u32 t = 0; t < 4; ++t) {
        const u32 d = threadIdx.x + t * blockDim.x;
        if (d >= D) break;
        dk[(unsigned long long)key * D + d] = __fdiv_rn(acck[t], denom);
        dv[(unsigned long long)key * D + d] = accv[t];
    }
}
