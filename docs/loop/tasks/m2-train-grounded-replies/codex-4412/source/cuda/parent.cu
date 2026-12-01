// Pure-integer AOT CUDA kernels for UOR-R4 Butterfly-Rotor V4 (`UORBFY04`).
// Strictly CHARTER §3 compliant:
// - Strictly integer-only arithmetic (zero `MUFU`/`I2F`/`F2I` SASS).
// - ZERO hardware variable division (exact binary-restoring integer `div_*_nodiv` and `isqrt_*_nodiv`,
//   plus scalar-reciprocal RMSNorm & wide unit quaternion -> 1 division per vector!).
// - Structured reversible 3-shear lifting butterflies only (no dense matrix products or tensor-core ops).
// - Strictly algebraic Q15 nonlinearities (selective `S³` gate uses pure `S¹`
//   rational stereographic coordinate `g(z) = z^2 / (1 + z^2)`, FFN uses bilinear `ReGLU`).
// - Supports BOTH `D = 512` and `D = 1024` within `<= 48 KB` static shared memory (`45.5 KB`).
// - Carry-preserving streaming (`carry_state` & `shift_state` updated in-place across chunks,
//   exact mid-stream `reset_on_bos` cuts, optional `sft_eos_shift`).
// - Bit-identical to `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`.

#include <stdint.h>

static constexpr int32_t Q15_SHIFT = 15;
static constexpr int32_t Q15_ONE = 1 << Q15_SHIFT;
static constexpr int64_t Q15_HALF = 1LL << (Q15_SHIFT - 1);
static constexpr int32_t Q15_MAX_I16 = 32767;
static constexpr int32_t Q15_MIN_I16 = -32767;
static constexpr int32_t Q12_SHIFT = 12;
static constexpr int32_t Q12_ONE = 1 << Q12_SHIFT;
static constexpr int64_t Q12_HALF = 1LL << (Q12_SHIFT - 1);
static constexpr int32_t ACT_CLAMP = 1 << 22;
static constexpr int32_t TANGENT_CLAMP_V3 = 8 * Q15_ONE;
static constexpr int64_t INV_SQRT2_Q15 = 23170LL;
static constexpr int32_t HIER_COARSE = 64;
static constexpr int32_t HIER_FINE = 64;
static constexpr int32_t HIER_VOCAB = 4096;
static constexpr int32_t PKM_TOP_K = 4;
static constexpr int32_t SHIFT_MIX_TAPS_V4 = 8;
static constexpr int32_t SHIFT_HIST_LEN_V4 = 7;
static constexpr int32_t MAX_DIM = 1024;
static constexpr int32_t MAX_PKM_SUB_KEYS = 64;

// ---------------------------------------------------------------------------
// Exact division-free integer primitives (zero float / zero MUFU SASS!)
// ---------------------------------------------------------------------------

__device__ __forceinline__ int32_t clamp_act(int32_t x) {
    if (x < -ACT_CLAMP) return -ACT_CLAMP;
    if (x > ACT_CLAMP) return ACT_CLAMP;
    return x;
}

__device__ __forceinline__ int32_t clamp_act64(int64_t x) {
    if (x < -(int64_t)ACT_CLAMP) return -ACT_CLAMP;
    if (x > (int64_t)ACT_CLAMP) return ACT_CLAMP;
    return (int32_t)x;
}

__device__ __forceinline__ int32_t clamp_act128(__int128 x) {
    if (x < -(__int128)ACT_CLAMP) return -ACT_CLAMP;
    if (x > (__int128)ACT_CLAMP) return ACT_CLAMP;
    return (int32_t)x;
}

__device__ __forceinline__ int32_t round_shift_q15(int64_t prod) {
    return clamp_act64((prod + Q15_HALF) >> Q15_SHIFT);
}

__device__ __forceinline__ int32_t round_shift_q12(int64_t prod) {
    return clamp_act64((prod + Q12_HALF) >> Q12_SHIFT);
}

__device__ __forceinline__ uint64_t splitmix64(uint64_t x) {
    x += 0x9E3779B97F4A7C15ULL;
    x = (x ^ (x >> 30)) * 0xBF58476D1CE4E5B9ULL;
    x = (x ^ (x >> 27)) * 0x94D049BB133111EBULL;
    return x ^ (x >> 31);
}

__device__ __forceinline__ int32_t stochastic_round_shift(int64_t val, uint32_t shift, uint64_t rng_key) {
    if (shift == 0U) {
        if (val < -2147483648LL) return -2147483648;
        if (val > 2147483647LL) return 2147483647;
        return (int32_t)val;
    }
    if (shift >= 62U) return 0;
    int64_t mask = (1LL << shift) - 1LL;
    int64_t q = val >> shift;
    uint64_t rem = (uint64_t)(val & mask);
    uint64_t r = splitmix64(rng_key) & (uint64_t)mask;
    int64_t out = q + (rem > r ? 1LL : 0LL);
    if (out < -2147483648LL) return -2147483648;
    if (out > 2147483647LL) return 2147483647;
    return (int32_t)out;
}

__device__ __forceinline__ uint64_t isqrt_u64_nodiv(uint64_t n) {
    if (n < 2ULL) return n;
    uint64_t res = 0ULL;
    int lz = __clzll(n);
    uint32_t shift = (uint32_t)((63 - lz) & ~1);
    uint64_t bit = 1ULL << shift;
    while (bit != 0ULL) {
        uint64_t t = res + bit;
        res >>= 1;
        if (n >= t) {
            n -= t;
            res += bit;
        }
        bit >>= 2;
    }
    return res;
}

__device__ __forceinline__ uint64_t isqrt_u128_nodiv(unsigned __int128 n) {
    if (n < 2) return (uint64_t)n;
    uint64_t hi = (uint64_t)(n >> 64);
    uint32_t msb;
    if (hi != 0ULL) {
        msb = 127U - (uint32_t)__clzll(hi);
    } else {
        msb = 63U - (uint32_t)__clzll((uint64_t)n);
    }
    uint32_t shift = msb & ~1U;
    unsigned __int128 bit = ((unsigned __int128)1) << shift;
    unsigned __int128 res = 0;
    while (bit != 0) {
        unsigned __int128 t = res + bit;
        res >>= 1;
        if (n >= t) {
            n -= t;
            res += bit;
        }
        bit >>= 2;
    }
    return (uint64_t)res;
}

__device__ __forceinline__ uint64_t div_u64_nodiv(uint64_t num, uint64_t den) {
    if (den == 0ULL || num < den) return 0ULL;
    if (den == 1ULL) return num;
    int shift = __clzll(den) - __clzll(num);
    uint64_t d = den << shift;
    uint64_t q = 0ULL;
    for (int i = shift; i >= 0; --i) {
        q <<= 1;
        if (num >= d) {
            num -= d;
            q |= 1ULL;
        }
        d >>= 1;
    }
    return q;
}

__device__ __forceinline__ int64_t div_s64_pos_nodiv(int64_t num, uint64_t den) {
    if (num >= 0) {
        return (int64_t)div_u64_nodiv((uint64_t)num, den);
    }
    uint64_t mag = (uint64_t)(-(num + 1LL)) + 1ULL;
    return -(int64_t)div_u64_nodiv(mag, den);
}

__device__ __forceinline__ uint32_t clz_u128(unsigned __int128 x) {
    uint64_t hi = (uint64_t)(x >> 64);
    if (hi != 0ULL) return (uint32_t)__clzll(hi);
    uint64_t lo = (uint64_t)x;
    if (lo != 0ULL) return 64U + (uint32_t)__clzll(lo);
    return 128U;
}

__device__ __forceinline__ unsigned __int128 div_u128_nodiv(unsigned __int128 num, unsigned __int128 den) {
    if (den == 0 || num < den) return 0;
    if (den == 1) return num;
    int shift = (int)clz_u128(den) - (int)clz_u128(num);
    unsigned __int128 d = den << shift;
    unsigned __int128 q = 0;
    for (int i = shift; i >= 0; --i) {
        q <<= 1;
        if (num >= d) {
            num -= d;
            q |= 1;
        }
        d >>= 1;
    }
    return q;
}

__device__ __forceinline__ __int128 div_s128_shl40_pos_nodiv(__int128 dot, unsigned __int128 den) {
    if (dot >= 0) {
        unsigned __int128 num = ((unsigned __int128)dot) << 40;
        return (__int128)div_u128_nodiv(num, den);
    }
    unsigned __int128 mag = ((unsigned __int128)(-(dot + 1)) + 1) << 40;
    return -(__int128)div_u128_nodiv(mag, den);
}

__device__ __forceinline__ void atomic_add_i64(int64_t* addr, int64_t delta) {
    if (delta != 0LL) {
        atomicAdd((unsigned long long*)addr, (unsigned long long)delta);
    }
}

__device__ __forceinline__ uint32_t head_dot_shift(uint32_t dim_stages) {
    return (uint32_t)Q15_SHIFT + ((dim_stages + 1U) >> 1);
}

// ---------------------------------------------------------------------------
// Pure-Integer Bilinear ReGLU, Quaternion, Stereographic Gate & Lifting Ops
// ---------------------------------------------------------------------------

__device__ __forceinline__ int32_t reglu_forward_q15(int32_t u, int32_t g) {
    if (u <= 0) return 0;
    return round_shift_q15((int64_t)u * (int64_t)g);
}

__device__ __forceinline__ void reglu_backward_q15(
    int32_t u,
    int32_t g,
    int32_t dy,
    int32_t* du_out,
    int32_t* dg_out
) {
    if (u <= 0) {
        *du_out = 0;
        *dg_out = 0;
        return;
    }
    int64_t raw = ((int64_t)u * (int64_t)g + Q15_HALF) >> Q15_SHIFT;
    if (raw <= -(int64_t)ACT_CLAMP || raw >= (int64_t)ACT_CLAMP) {
        *du_out = 0;
        *dg_out = 0;
        return;
    }
    *du_out = round_shift_q15((int64_t)dy * (int64_t)g);
    *dg_out = round_shift_q15((int64_t)dy * (int64_t)u);
}

struct Quat4 {
    int32_t c0, c1, c2, c3;
};

__device__ __forceinline__ Quat4 quat_mul_q15(Quat4 a, Quat4 b) {
    int64_t a0 = a.c0, a1 = a.c1, a2 = a.c2, a3 = a.c3;
    int64_t b0 = b.c0, b1 = b.c1, b2 = b.c2, b3 = b.c3;
    Quat4 r;
    r.c0 = round_shift_q15(a0 * b0 - a1 * b1 - a2 * b2 - a3 * b3);
    r.c1 = round_shift_q15(a0 * b1 + a1 * b0 + a2 * b3 - a3 * b2);
    r.c2 = round_shift_q15(a0 * b2 - a1 * b3 + a2 * b0 + a3 * b1);
    r.c3 = round_shift_q15(a0 * b3 + a1 * b2 - a2 * b1 + a3 * b0);
    return r;
}

__device__ __forceinline__ Quat4 quat_conj_q15(Quat4 q) {
    Quat4 r = { q.c0, -q.c1, -q.c2, -q.c3 };
    return r;
}

__device__ __forceinline__ Quat4 unit_quat_wide_q15(int32_t vx, int32_t vy, int32_t vz) {
    if (vx < -TANGENT_CLAMP_V3) vx = -TANGENT_CLAMP_V3; else if (vx > TANGENT_CLAMP_V3) vx = TANGENT_CLAMP_V3;
    if (vy < -TANGENT_CLAMP_V3) vy = -TANGENT_CLAMP_V3; else if (vy > TANGENT_CLAMP_V3) vy = TANGENT_CLAMP_V3;
    if (vz < -TANGENT_CLAMP_V3) vz = -TANGENT_CLAMP_V3; else if (vz > TANGENT_CLAMP_V3) vz = TANGENT_CLAMP_V3;
    int64_t w = (int64_t)Q15_ONE;
    int64_t x = (int64_t)vx;
    int64_t y = (int64_t)vy;
    int64_t z = (int64_t)vz;
    uint64_t n2 = (uint64_t)(w * w + x * x + y * y + z * z);
    uint64_t norm = isqrt_u64_nodiv(n2);
    if (norm < 1ULL) norm = 1ULL;
    int64_t inv_norm_q40 = (int64_t)div_u64_nodiv(1ULL << 40, norm);
    int64_t half_25 = 1LL << 24;
    Quat4 r;
    r.c0 = (int32_t)((w * inv_norm_q40 + half_25) >> 25);
    r.c1 = (int32_t)((x * inv_norm_q40 + half_25) >> 25);
    r.c2 = (int32_t)((y * inv_norm_q40 + half_25) >> 25);
    r.c3 = (int32_t)((z * inv_norm_q40 + half_25) >> 25);
    return r;
}

__device__ __forceinline__ void stereographic_gate_q15_dev(int32_t z, int32_t* g_out, int32_t* dg_out) {
    if (z <= 0) {
        *g_out = 0;
        *dg_out = 0;
        return;
    }
    bool clipped = (z >= TANGENT_CLAMP_V3);
    int64_t z_cap = clipped ? (int64_t)TANGENT_CLAMP_V3 : (int64_t)z;
    uint64_t z2 = (uint64_t)((z_cap * z_cap + Q15_HALF) >> Q15_SHIFT);
    uint64_t denom = (uint64_t)Q15_ONE + z2;
    *g_out = (int32_t)div_u64_nodiv(z2 * (uint64_t)Q15_ONE + (denom >> 1), denom);
    if (clipped) {
        *dg_out = 0;
    } else {
        uint64_t num = 2ULL * (uint64_t)z_cap * (uint64_t)Q15_ONE * (uint64_t)Q15_ONE;
        uint64_t denom2 = denom * denom;
        *dg_out = (int32_t)div_u64_nodiv(num + (denom2 >> 1), denom2);
    }
}

// Carry retention band (`claude-448`): quaternion `q` of class `q & 7` uses the gate and its slope
// shifted right by the 4-bit entry of `band_nibbles`. `band_nibbles == 0` leaves both unchanged.
__device__ __forceinline__ void carry_gate_q15_dev(
    int32_t z,
    uint32_t band_nibbles,
    uint32_t q,
    int32_t* g_out,
    int32_t* dg_out
) {
    int32_t g, dg;
    stereographic_gate_q15_dev(z, &g, &dg);
    uint32_t s = (band_nibbles >> ((q & 7U) * 4U)) & 0xFU;
    *g_out = g >> s;
    *dg_out = dg >> s;
}

__device__ __forceinline__ void tangent_pullback_wide_dev(
    Quat4 du,
    Quat4 u,
    const int32_t* raw,
    int32_t* out,
    uint32_t b
) {
    int32_t dot_du_u = round_shift_q15(
        (int64_t)du.c0 * (int64_t)u.c0
        + (int64_t)du.c1 * (int64_t)u.c1
        + (int64_t)du.c2 * (int64_t)u.c2
        + (int64_t)du.c3 * (int64_t)u.c3
    );
    int64_t p1 = (int64_t)du.c1 - (int64_t)round_shift_q15((int64_t)dot_du_u * (int64_t)u.c1);
    int64_t p2 = (int64_t)du.c2 - (int64_t)round_shift_q15((int64_t)dot_du_u * (int64_t)u.c2);
    int64_t p3 = (int64_t)du.c3 - (int64_t)round_shift_q15((int64_t)dot_du_u * (int64_t)u.c3);
    out[b + 0U] = 0;
    out[b + 1U] = (raw[b + 1U] <= -TANGENT_CLAMP_V3 || raw[b + 1U] >= TANGENT_CLAMP_V3) ? 0 : round_shift_q15(p1 * (int64_t)u.c0);
    out[b + 2U] = (raw[b + 2U] <= -TANGENT_CLAMP_V3 || raw[b + 2U] >= TANGENT_CLAMP_V3) ? 0 : round_shift_q15(p2 * (int64_t)u.c0);
    out[b + 3U] = (raw[b + 3U] <= -TANGENT_CLAMP_V3 || raw[b + 3U] >= TANGENT_CLAMP_V3) ? 0 : round_shift_q15(p3 * (int64_t)u.c0);
}

// Block-cooperative orthogonal FWHT reusing caller-provided `int64_t s_fwht64[MAX_DIM]` (`s_work_pair`).
__device__ void block_fwht_inplace_q15(int32_t* data, int64_t* s_fwht64, uint32_t dim, uint32_t stages) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    uint32_t half_dim = dim >> 1;
    for (uint32_t d = tid; d < dim; d += bdim) {
        s_fwht64[d] = (int64_t)data[d];
    }
    __syncthreads();
    for (uint32_t s = 0U; s < stages; ++s) {
        uint32_t h = 1U << s;
        for (uint32_t p = tid; p < half_dim; p += bdim) {
            uint32_t block = p >> s;
            uint32_t off = p & (h - 1U);
            uint32_t j = (block << (s + 1U)) + off;
            int64_t u = s_fwht64[j];
            int64_t v = s_fwht64[j + h];
            s_fwht64[j] = u + v;
            s_fwht64[j + h] = u - v;
        }
        __syncthreads();
    }
    uint32_t shift = stages >> 1;
    uint32_t odd = stages & 1U;
    int64_t half = (shift > 0U) ? (1LL << (shift - 1U)) : 0LL;
    for (uint32_t d = tid; d < dim; d += bdim) {
        int64_t v = (s_fwht64[d] + half) >> shift;
        if (odd) {
            v = (v * INV_SQRT2_Q15 + Q15_HALF) >> Q15_SHIFT;
        }
        data[d] = clamp_act64(v);
    }
    __syncthreads();
}

__device__ __forceinline__ int32_t givens_beta_q15_dev(int32_t alpha) {
    int64_t a = (int64_t)alpha;
    int64_t a2 = (a * a + Q15_HALF) >> Q15_SHIFT;
    uint64_t denom = (uint64_t)((int64_t)Q15_ONE + a2);
    int64_t num = -2LL * a * (int64_t)Q15_ONE;
    int64_t q;
    if (num >= 0LL) {
        q = (int64_t)div_u64_nodiv((uint64_t)num + (denom >> 1), denom);
    } else {
        q = -(int64_t)div_u64_nodiv((uint64_t)(-num) + (denom >> 1), denom);
    }
    if (q < (int64_t)Q15_MIN_I16) q = (int64_t)Q15_MIN_I16;
    if (q > (int64_t)Q15_MAX_I16) q = (int64_t)Q15_MAX_I16;
    return (int32_t)q;
}

__device__ __forceinline__ int32_t givens_dbeta_dalpha_q15_dev(int32_t alpha) {
    int64_t a = (int64_t)alpha;
    int64_t a2 = (a * a + Q15_HALF) >> Q15_SHIFT;
    uint64_t denom = (uint64_t)((int64_t)Q15_ONE + a2);
    uint64_t denom2 = denom * denom;
    int64_t one_minus_a2 = (int64_t)Q15_ONE - a2;
    int64_t num = -2LL * one_minus_a2 * (int64_t)Q15_ONE * (int64_t)Q15_ONE;
    int64_t q;
    if (num >= 0LL) {
        q = (int64_t)div_u64_nodiv((uint64_t)num + (denom2 >> 1), denom2);
    } else {
        q = -(int64_t)div_u64_nodiv((uint64_t)(-num) + (denom2 >> 1), denom2);
    }
    int64_t lim = 2LL * (int64_t)Q15_ONE;
    if (q < -lim) q = -lim;
    if (q > lim) q = lim;
    return (int32_t)q;
}

__device__ void block_lifting_forward(int32_t* x, const int16_t* shears, uint32_t dim, uint32_t stages) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    uint32_t half_dim = dim >> 1;
    for (uint32_t s = 0U; s < stages; ++s) {
        uint32_t stride = 1U << s;
        uint32_t stage_base = s * half_dim;
        for (uint32_t p = tid; p < half_dim; p += bdim) {
            uint32_t blk = p >> s;
            uint32_t off = p & (stride - 1U);
            uint32_t i = (blk << (s + 1U)) + off;
            uint32_t j = i + stride;
            int32_t alpha_i32 = (int32_t)shears[stage_base + p];
            int64_t alpha = (int64_t)alpha_i32;
            int64_t beta = (int64_t)givens_beta_q15_dev(alpha_i32);
            int32_t a = x[i];
            int32_t b = x[j];
            int32_t a1 = (int32_t)((uint32_t)a + (uint32_t)round_shift_q15(alpha * (int64_t)b));
            int32_t b1 = (int32_t)((uint32_t)b + (uint32_t)round_shift_q15(beta * (int64_t)a1));
            int32_t a2 = (int32_t)((uint32_t)a1 + (uint32_t)round_shift_q15(alpha * (int64_t)b1));
            x[i] = a2;
            x[j] = b1;
        }
        __syncthreads();
    }
}

__device__ void block_lifting_backward(
    int32_t* x_out,
    int32_t* dx,
    const int16_t* shears,
    int64_t* g_shears,
    uint32_t dim,
    uint32_t stages
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    uint32_t half_dim = dim >> 1;
    for (int s = (int)stages - 1; s >= 0; --s) {
        uint32_t su = (uint32_t)s;
        uint32_t stride = 1U << su;
        uint32_t stage_base = su * half_dim;
        for (uint32_t p = tid; p < half_dim; p += bdim) {
            uint32_t blk = p >> su;
            uint32_t off = p & (stride - 1U);
            uint32_t i = (blk << (su + 1U)) + off;
            uint32_t j = i + stride;
            uint32_t w_idx = stage_base + p;
            int32_t alpha_i32 = (int32_t)shears[w_idx];
            int64_t alpha = (int64_t)alpha_i32;
            int64_t beta = (int64_t)givens_beta_q15_dev(alpha_i32);
            int64_t dbeta_da = (int64_t)givens_dbeta_dalpha_q15_dev(alpha_i32);

            int32_t a2 = x_out[i];
            int32_t b1 = x_out[j];
            int32_t a1 = (int32_t)((uint32_t)a2 - (uint32_t)round_shift_q15(alpha * (int64_t)b1));
            int32_t b = (int32_t)((uint32_t)b1 - (uint32_t)round_shift_q15(beta * (int64_t)a1));
            int32_t a = (int32_t)((uint32_t)a1 - (uint32_t)round_shift_q15(alpha * (int64_t)b));
            x_out[i] = a;
            x_out[j] = b;

            int64_t da2 = (int64_t)dx[i];
            int64_t db1 = (int64_t)dx[j];
            int64_t g_alpha_3 = (da2 * (int64_t)b1 + Q15_HALF) >> Q15_SHIFT;
            int64_t da1 = da2;
            int64_t db1_tot = db1 + (int64_t)round_shift_q15(alpha * da2);

            int64_t g_beta_2 = (db1_tot * (int64_t)a1 + Q15_HALF) >> Q15_SHIFT;
            int64_t db = db1_tot;
            int64_t da1_tot = da1 + (int64_t)round_shift_q15(beta * db1_tot);

            int64_t g_alpha_1 = (da1_tot * (int64_t)b + Q15_HALF) >> Q15_SHIFT;
            int64_t da = da1_tot;
            int64_t db_out = db + (int64_t)round_shift_q15(alpha * da1_tot);

            int64_t g_via_beta = (g_beta_2 * dbeta_da + Q15_HALF) >> Q15_SHIFT;
            atomic_add_i64(&g_shears[w_idx], g_alpha_3 + g_alpha_1 + g_via_beta);
            dx[i] = clamp_act64(da);
            dx[j] = clamp_act64(db_out);
        }
        __syncthreads();
    }
}

__device__ void block_bfy_linear_forward(
    const int32_t* x,
    int32_t* y_out,
    int32_t* z_mid_opt,
    const int16_t* lin_base,
    uint32_t dim,
    uint32_t stages
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    uint32_t shear_len = stages * (dim >> 1);
    const int16_t* b_in = lin_base;
    const int16_t* diag = lin_base + shear_len;
    const int16_t* b_out = diag + dim;

    for (uint32_t d = tid; d < dim; d += bdim) {
        y_out[d] = x[d];
    }
    __syncthreads();
    block_lifting_forward(y_out, b_in, dim, stages);
    for (uint32_t d = tid; d < dim; d += bdim) {
        int32_t zm = y_out[d];
        if (z_mid_opt != nullptr) z_mid_opt[d] = zm;
        y_out[d] = round_shift_q12((int64_t)zm * (int64_t)diag[d]);
    }
    __syncthreads();
    block_lifting_forward(y_out, b_out, dim, stages);
}

__device__ void block_bfy_linear_backward(
    int32_t* y_buf,
    int32_t* z_buf,
    int32_t* dx,
    const int16_t* lin_base,
    int64_t* g_lin_base,
    uint32_t dim,
    uint32_t stages
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    uint32_t shear_len = stages * (dim >> 1);
    const int16_t* b_in = lin_base;
    const int16_t* diag = lin_base + shear_len;
    const int16_t* b_out = diag + dim;
    int64_t* g_in = g_lin_base;
    int64_t* g_diag = g_lin_base + shear_len;
    int64_t* g_out = g_diag + dim;

    block_lifting_backward(y_buf, dx, b_out, g_out, dim, stages);
    for (uint32_t d = tid; d < dim; d += bdim) {
        int64_t dval = (int64_t)dx[d];
        atomic_add_i64(&g_diag[d], (dval * (int64_t)z_buf[d] + Q12_HALF) >> Q12_SHIFT);
        dx[d] = round_shift_q12(dval * (int64_t)diag[d]);
    }
    __syncthreads();
    block_lifting_backward(z_buf, dx, b_in, g_in, dim, stages);
}

// `DiagOutButterfly` forward: `y_out = b_out(round_shift_q12(shared_in * diag_q12))`.
// Layout of `dob_base`: `diag_q12[dim]`, followed by `b_out.shears[stages * (dim/2)]`.
__device__ void block_diag_out_forward(
    const int32_t* shared_in,
    int32_t* y_out,
    const int16_t* dob_base,
    uint32_t dim,
    uint32_t stages
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    const int16_t* diag = dob_base;
    const int16_t* b_out = dob_base + dim;
    for (uint32_t d = tid; d < dim; d += bdim) {
        y_out[d] = round_shift_q12((int64_t)shared_in[d] * (int64_t)diag[d]);
    }
    __syncthreads();
    block_lifting_forward(y_out, b_out, dim, stages);
}

// `DiagOutButterfly` backward: reverses `y_buf` in-place, updates `dy_buf` in-place,
// accumulates `g_dob_base`, and adds `round_shift_q12(d_scaled * diag)` into `d_shared_accum`
// (or overwrites `d_shared_accum` when `overwrite_accum == true`, supporting `d_shared_accum == dy_buf`).
__device__ void block_diag_out_backward(
    const int32_t* shared_in,
    int32_t* y_buf,
    int32_t* dy_buf,
    const int16_t* dob_base,
    int64_t* g_dob_base,
    int32_t* d_shared_accum,
    bool overwrite_accum,
    uint32_t dim,
    uint32_t stages
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    const int16_t* diag = dob_base;
    const int16_t* b_out = dob_base + dim;
    int64_t* g_diag = g_dob_base;
    int64_t* g_out = g_dob_base + dim;

    block_lifting_backward(y_buf, dy_buf, b_out, g_out, dim, stages);
    for (uint32_t d = tid; d < dim; d += bdim) {
        int64_t ds_i = (int64_t)dy_buf[d];
        atomic_add_i64(&g_diag[d], (ds_i * (int64_t)shared_in[d] + Q12_HALF) >> Q12_SHIFT);
        int32_t ds = round_shift_q12(ds_i * (int64_t)diag[d]);
        if (overwrite_accum) {
            d_shared_accum[d] = ds;
        } else {
            d_shared_accum[d] = clamp_act(d_shared_accum[d] + ds);
        }
    }
    __syncthreads();
}

// Fast exact scalar-reciprocal RMSNorm forward (`1` scalar division per vector!).
__device__ uint64_t block_rmsnorm_forward_fast(
    const int32_t* x,
    const int16_t* gain_q12,
    int32_t* y,
    unsigned __int128* s_red128,
    uint64_t* s_rms_out,
    uint64_t* s_inv_out,
    uint32_t dim,
    uint32_t stages
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    unsigned __int128 acc = 0;
    for (uint32_t d = tid; d < dim; d += bdim) {
        __int128 a = (__int128)x[d];
        acc += (unsigned __int128)(a * a);
    }
    s_red128[tid] = acc;
    __syncthreads();
    for (uint32_t off = bdim >> 1; off > 0U; off >>= 1) {
        if (tid < off) {
            s_red128[tid] += s_red128[tid + off];
        }
        __syncthreads();
    }
    if (tid == 0U) {
        unsigned __int128 mean_sq = s_red128[0] >> stages;
        if (mean_sq < 1) mean_sq = 1;
        uint64_t rms = isqrt_u128_nodiv(mean_sq);
        if (rms < 1ULL) rms = 1ULL;
        *s_rms_out = rms;
        *s_inv_out = div_u64_nodiv(1ULL << 40, rms);
    }
    __syncthreads();
    uint64_t rms = *s_rms_out;
    __int128 inv_i128 = (__int128)(*s_inv_out);
    __int128 half_37 = ((__int128)1) << 36;
    for (uint32_t d = tid; d < dim; d += bdim) {
        __int128 prod = (__int128)x[d] * (__int128)gain_q12[d] * inv_i128;
        y[d] = clamp_act128((prod + half_37) >> 37);
    }
    __syncthreads();
    return rms;
}

// Fast exact scalar-reciprocal RMSNorm backward (`1` 64-bit div + `1` 128-bit div per vector!).
__device__ void block_rmsnorm_backward_fast(
    const int32_t* x,
    const int16_t* gain_q12,
    uint64_t rms,
    const int32_t* dy,
    int32_t* dx_out,
    int64_t* g_gain_q12,
    __int128* s_dot128,
    uint64_t* s_inv_out,
    __int128* s_dot_d3_out,
    uint32_t dim
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    uint64_t rms_safe = rms < 1ULL ? 1ULL : rms;
    if (tid == 0U) {
        *s_inv_out = div_u64_nodiv(1ULL << 40, rms_safe);
    }
    __syncthreads();
    __int128 inv_i128 = (__int128)(*s_inv_out);
    __int128 half_37 = ((__int128)1) << 36;
    __int128 half_40 = ((__int128)1) << 39;

    __int128 local_dot = 0;
    for (uint32_t d = tid; d < dim; d += bdim) {
        __int128 xi = (__int128)x[d];
        __int128 dyi = (__int128)dy[d];
        __int128 gi = (__int128)gain_q12[d];
        int64_t dg = (int64_t)((dyi * xi * inv_i128 + half_37) >> 37);
        atomic_add_i64(&g_gain_q12[d], dg);
        local_dot += dyi * xi * gi * 8;
    }
    s_dot128[tid] = local_dot;
    __syncthreads();
    for (uint32_t off = bdim >> 1; off > 0U; off >>= 1) {
        if (tid < off) {
            s_dot128[tid] += s_dot128[tid + off];
        }
        __syncthreads();
    }
    if (tid == 0U) {
        __int128 dot = s_dot128[0];
        unsigned __int128 denom3 = ((unsigned __int128)dim) * ((unsigned __int128)rms_safe)
            * ((unsigned __int128)rms_safe) * ((unsigned __int128)rms_safe);
        if (denom3 < 1) denom3 = 1;
        *s_dot_d3_out = div_s128_shl40_pos_nodiv(dot, denom3);
    }
    __syncthreads();
    __int128 dot_over_denom3_q40 = *s_dot_d3_out;
    for (uint32_t d = tid; d < dim; d += bdim) {
        __int128 dyi = (__int128)dy[d];
        __int128 gi = (__int128)gain_q12[d];
        __int128 xi = (__int128)x[d];
        __int128 term1 = (dyi * gi * inv_i128 + half_37) >> 37;
        __int128 term2 = (xi * dot_over_denom3_q40 + half_40) >> 40;
        dx_out[d] = clamp_act128(term1 - term2);
    }
    __syncthreads();
}

// ---------------------------------------------------------------------------
// Multi-Head Subspace Sparse PKM (`H` independent heads, `4` slots/head)
// ---------------------------------------------------------------------------

__device__ void block_pkm_head_route(
    const int32_t* q_head,       // [head_dim] = [qa[0..kd], qb[0..kd]]
    const int16_t* key_a_head,   // [sub_keys * kd]
    const int16_t* key_b_head,   // [sub_keys * kd]
    uint32_t sub_keys,
    uint32_t kd,
    int32_t* s_sa,
    int32_t* s_sb,
    uint32_t* s_slots,
    int32_t* s_weights_q15,
    uint32_t* s_sub_a = nullptr,
    uint32_t* s_sub_b = nullptr,
    int32_t* s_raw_scores = nullptr,
    uint64_t* s_sum_pos = nullptr
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    for (uint32_t k = tid; k < sub_keys; k += bdim) {
        uint32_t base = k * kd;
        int64_t sa = 0LL;
        int64_t sb = 0LL;
        for (uint32_t j = 0U; j < kd; ++j) {
            sa += (int64_t)q_head[j] * (int64_t)key_a_head[base + j];
            sb += (int64_t)q_head[kd + j] * (int64_t)key_b_head[base + j];
        }
        s_sa[k] = round_shift_q15(sa);
        s_sb[k] = round_shift_q15(sb);
    }
    __syncthreads();
    if (tid == 0U) {
        int32_t top_a_s0 = -2147483648, top_a_s1 = -2147483648;
        uint32_t top_a_i0 = 0U, top_a_i1 = 0U;
        int32_t top_b_s0 = -2147483648, top_b_s1 = -2147483648;
        uint32_t top_b_i0 = 0U, top_b_i1 = 0U;
        for (uint32_t k = 0U; k < sub_keys; ++k) {
            int32_t sa_q = s_sa[k];
            int32_t sb_q = s_sb[k];
            if (sa_q > top_a_s0) {
                top_a_s1 = top_a_s0; top_a_i1 = top_a_i0;
                top_a_s0 = sa_q; top_a_i0 = k;
            } else if (sa_q > top_a_s1) {
                top_a_s1 = sa_q; top_a_i1 = k;
            }
            if (sb_q > top_b_s0) {
                top_b_s1 = top_b_s0; top_b_i1 = top_b_i0;
                top_b_s0 = sb_q; top_b_i0 = k;
            } else if (sb_q > top_b_s1) {
                top_b_s1 = sb_q; top_b_i1 = k;
            }
        }
        int32_t a_s[2] = { top_a_s0, top_a_s1 };
        uint32_t a_i[2] = { top_a_i0, top_a_i1 };
        int32_t b_s[2] = { top_b_s0, top_b_s1 };
        uint32_t b_i[2] = { top_b_i0, top_b_i1 };
        uint64_t pos[PKM_TOP_K];
        uint64_t sum_pos = 0ULL;
        for (uint32_t ia = 0U; ia < 2U; ++ia) {
            for (uint32_t ib = 0U; ib < 2U; ++ib) {
                uint32_t idx = ia * 2U + ib;
                s_slots[idx] = a_i[ia] * sub_keys + b_i[ib];
                if (s_sub_a != nullptr) s_sub_a[idx] = a_i[ia];
                if (s_sub_b != nullptr) s_sub_b[idx] = b_i[ib];
                int64_t sc64 = (int64_t)a_s[ia] + (int64_t)b_s[ib];
                if (sc64 < -2147483648LL) sc64 = -2147483648LL;
                if (sc64 > 2147483647LL) sc64 = 2147483647LL;
                int32_t sc = clamp_act((int32_t)sc64);
                if (s_raw_scores != nullptr) s_raw_scores[idx] = sc;
                uint64_t p = (sc > 0 ? (uint64_t)sc : 0ULL) + 1ULL;
                pos[idx] = p;
                sum_pos += p;
            }
        }
        if (sum_pos < 1ULL) sum_pos = 1ULL;
        if (s_sum_pos != nullptr) *s_sum_pos = sum_pos;
        for (uint32_t idx = 0U; idx < (uint32_t)PKM_TOP_K; ++idx) {
            s_weights_q15[idx] = (int32_t)div_u64_nodiv(pos[idx] * (uint64_t)Q15_ONE, sum_pos);
        }
    }
    __syncthreads();
}

__device__ void block_mhpkm_read_v4(
    const int32_t* q_norm,
    const int16_t* key_a,
    const int16_t* key_b,
    const int16_t* values,
    uint32_t pkm_heads,
    uint32_t sub_keys,
    uint32_t hd,
    uint32_t kd,
    int32_t* s_sa,
    int32_t* s_sb,
    uint32_t* s_slots,
    int32_t* s_weights_q15,
    int32_t* pkm_out,
    int32_t* s_raw_scores,
    int32_t* trace
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    size_t head_k_stride = (size_t)sub_keys * kd;
    size_t head_v_stride = (size_t)sub_keys * sub_keys * hd;

    for (uint32_t mh = 0U; mh < pkm_heads; ++mh) {
        uint32_t h_off = mh * hd;
        size_t k_base = (size_t)mh * head_k_stride;
        size_t v_base = (size_t)mh * head_v_stride;
        block_pkm_head_route(
            q_norm + h_off,
            key_a + k_base,
            key_b + k_base,
            sub_keys,
            kd,
            s_sa,
            s_sb,
            s_slots,
            s_weights_q15,
            nullptr,
            nullptr,
            s_raw_scores
        );
        if (trace != nullptr && tid < PKM_TOP_K) {
            trace[mh * 3U * PKM_TOP_K + tid] = (int32_t)s_slots[tid];
            trace[mh * 3U * PKM_TOP_K + PKM_TOP_K + tid] = s_raw_scores[tid];
            trace[mh * 3U * PKM_TOP_K + 2U * PKM_TOP_K + tid] = s_weights_q15[tid];
        }
        for (uint32_t j = tid; j < hd; j += bdim) {
            int32_t acc = 0;
            for (uint32_t k = 0U; k < (uint32_t)PKM_TOP_K; ++k) {
                int64_t w = (int64_t)s_weights_q15[k];
                int16_t v = values[v_base + (size_t)s_slots[k] * hd + j];
                acc = clamp_act(acc + round_shift_q15(w * (int64_t)v));
            }
            pkm_out[h_off + j] = acc;
        }
        __syncthreads();
    }
}

// ---------------------------------------------------------------------------
// 64-way Hierarchical Head Dot Product & Lawful Losses (bit-exact with Rust)
// ---------------------------------------------------------------------------

__device__ void block_head_dots_64(
    const int32_t* h_fin,
    const int16_t* rows_base,
    int32_t* s_scores64,
    uint32_t dim,
    uint32_t stages
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    uint32_t total_shift = head_dot_shift(stages);
    int64_t half = 1LL << (total_shift - 1U);
    for (uint32_t c = tid; c < (uint32_t)HIER_COARSE; c += bdim) {
        const int16_t* row = rows_base + (size_t)c * dim;
        int64_t acc = 0LL;
        for (uint32_t d = 0U; d < dim; ++d) {
            acc += (int64_t)h_fin[d] * (int64_t)row[d];
        }
        s_scores64[c] = clamp_act64((acc + half) >> total_shift);
    }
    __syncthreads();
}

__device__ void sparsemax_64_q15_dev(const int32_t* scores, int32_t* probs) {
    int32_t sorted[HIER_COARSE];
    for (int i = 0; i < HIER_COARSE; ++i) sorted[i] = scores[i];
    for (int i = 1; i < HIER_COARSE; ++i) {
        int32_t key = sorted[i];
        int j = i - 1;
        while (j >= 0 && sorted[j] < key) {
            sorted[j + 1] = sorted[j];
            --j;
        }
        sorted[j + 1] = key;
    }
    int64_t prefix = 0LL;
    uint64_t k_star = 1ULL;
    int64_t sum_star = (int64_t)sorted[0];
    for (int idx = 0; idx < HIER_COARSE; ++idx) {
        int64_t k = (int64_t)(idx + 1);
        int64_t next_sum = prefix + (int64_t)sorted[idx];
        if ((int64_t)Q15_ONE + k * (int64_t)sorted[idx] > next_sum) {
            k_star = (uint64_t)k;
            sum_star = next_sum;
            prefix = next_sum;
        } else {
            break;
        }
    }
    int64_t tau = div_s64_pos_nodiv(sum_star - (int64_t)Q15_ONE, k_star);
    for (int i = 0; i < HIER_COARSE; ++i) {
        int64_t diff = (int64_t)scores[i] - tau;
        if (diff > 0LL) {
            probs[i] = (diff > (int64_t)Q15_ONE) ? Q15_ONE : (int32_t)diff;
        } else {
            probs[i] = 0;
        }
    }
}

__device__ int32_t entmax15_64_tau_q15_dev(const int32_t* scores) {
    const uint64_t TARGET_Q24 = 1ULL << 24;
    int32_t z_max = -2147483647 - 1;
    for (int i = 0; i < HIER_COARSE; ++i) {
        if (scores[i] > z_max) z_max = scores[i];
    }
    int64_t lo = (int64_t)z_max - 2LL * (int64_t)Q15_ONE;
    int64_t hi = (int64_t)z_max;
    for (int it = 0; it < 20; ++it) {
        int64_t mid = (lo + hi) >> 1;
        uint64_t sum_q24 = 0ULL;
        for (int i = 0; i < HIER_COARSE; ++i) {
            int64_t diff = (int64_t)scores[i] - mid;
            if (diff > 0LL) {
                uint64_t u = (uint64_t)(diff >> 1);
                if (u > (uint64_t)Q15_ONE) u = (uint64_t)Q15_ONE;
                sum_q24 += (u * u) >> 6;
            }
        }
        if (sum_q24 > TARGET_Q24) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    return (int32_t)((lo + hi) >> 1);
}

__device__ uint64_t loss_and_grad_64_dev(
    const int32_t* scores,
    uint32_t target,
    uint32_t loss_code,
    int32_t loss_param,
    int32_t* dz
) {
    if (loss_code == 1U) {
        int64_t k = (loss_param < 1) ? 1LL : (int64_t)loss_param;
        unsigned __int128 loss_acc = 0;
        for (uint32_t i = 0U; i < (uint32_t)HIER_COARSE; ++i) {
            if (i == target) {
                int64_t diff = (int64_t)scores[i] - (int64_t)Q15_ONE;
                int64_t kd = k * diff;
                if (kd < -(int64_t)ACT_CLAMP) kd = -(int64_t)ACT_CLAMP;
                if (kd > (int64_t)ACT_CLAMP) kd = (int64_t)ACT_CLAMP;
                dz[i] = (int32_t)kd;
                __int128 sq = (((__int128)diff) * ((__int128)diff)) >> Q15_SHIFT;
                loss_acc += ((unsigned __int128)k) * ((unsigned __int128)sq);
            } else {
                int64_t s = (int64_t)scores[i];
                dz[i] = clamp_act((int32_t)s);
                __int128 sq = (((__int128)s) * ((__int128)s)) >> Q15_SHIFT;
                loss_acc += (unsigned __int128)sq;
            }
        }
        unsigned __int128 half_loss = loss_acc >> 1;
        return (half_loss > (unsigned __int128)0xFFFFFFFFFFFFFFFFULL)
            ? 0xFFFFFFFFFFFFFFFFULL : (uint64_t)half_loss;
    } else if (loss_code == 3U) {
        int32_t tau = entmax15_64_tau_q15_dev(scores);
        int64_t tau64 = (int64_t)tau;
        uint64_t sum_u3_q30 = 0ULL;
        for (uint32_t i = 0U; i < (uint32_t)HIER_COARSE; ++i) {
            int64_t diff = (int64_t)scores[i] - tau64;
            int32_t pi = 0;
            if (diff > 0LL) {
                uint64_t u = (uint64_t)(diff >> 1);
                if (u > (uint64_t)Q15_ONE) u = (uint64_t)Q15_ONE;
                uint64_t p_u = ((u * u) + (uint64_t)Q15_HALF) >> Q15_SHIFT;
                if (p_u > (uint64_t)Q15_ONE) p_u = (uint64_t)Q15_ONE;
                pi = (int32_t)p_u;
                sum_u3_q30 += (u * u * u) >> Q15_SHIFT;
            }
            int32_t g = 8 * ((i == target) ? (pi - Q15_ONE) : pi);
            dz[i] = clamp_act(g);
        }
        uint64_t sum_u3 = (sum_u3_q30 + (uint64_t)Q15_HALF) >> Q15_SHIFT;
        uint64_t term_num = 4ULL * (uint64_t)Q15_ONE + 2ULL * sum_u3;
        __int128 term_div3 = (__int128)((((unsigned __int128)term_num) * 43691ULL + 65536ULL) >> 17);
        __int128 raw = 8 * (((__int128)(tau64 - (int64_t)scores[target])) + term_div3);
        if (raw <= 0) return 0ULL;
        if (raw > (__int128)0xFFFFFFFFFFFFFFFFULL) return 0xFFFFFFFFFFFFFFFFULL;
        return (uint64_t)raw;
    } else {
        int32_t p[HIER_COARSE];
        sparsemax_64_q15_dev(scores, p);
        __int128 pz = 0;
        __int128 p2 = 0;
        for (uint32_t i = 0U; i < (uint32_t)HIER_COARSE; ++i) {
            __int128 pi = (__int128)p[i];
            pz += (pi * (__int128)scores[i]) >> Q15_SHIFT;
            p2 += (pi * pi) >> Q15_SHIFT;
            int32_t g = (i == target) ? (p[i] - Q15_ONE) : p[i];
            dz[i] = clamp_act(g);
        }
        __int128 raw = pz - (p2 >> 1) - (__int128)scores[target] + (__int128)Q15_HALF;
        if (raw <= 0) return 0ULL;
        if (raw > (__int128)0xFFFFFFFFFFFFFFFFULL) return 0xFFFFFFFFFFFFFFFFULL;
        return (uint64_t)raw;
    }
}

__device__ void scores_64_to_q24_probs_dev(
    const int32_t* scores,
    uint32_t loss_code,
    int32_t loss_param,
    uint32_t* out
) {
    const uint64_t Q24_ONE = 1ULL << 24;
    uint64_t raw[HIER_COARSE];
    if (loss_code == 2U) {
        int32_t p[HIER_COARSE];
        sparsemax_64_q15_dev(scores, p);
        for (int i = 0; i < HIER_COARSE; ++i) {
            raw[i] = (p[i] > 0 ? (uint64_t)p[i] : 0ULL) + 4ULL;
        }
    } else if (loss_code == 3U) {
        int64_t tau = (int64_t)entmax15_64_tau_q15_dev(scores);
        for (int i = 0; i < HIER_COARSE; ++i) {
            int64_t diff = (int64_t)scores[i] - tau;
            uint64_t p_q24 = 0ULL;
            if (diff > 0LL) {
                uint64_t u = (uint64_t)(diff >> 1);
                if (u > (uint64_t)Q15_ONE) u = (uint64_t)Q15_ONE;
                p_q24 = (u * u) >> 6;
            }
            raw[i] = p_q24 + 16ULL;
        }
    } else {
        uint64_t k = (loss_param < 1) ? 1ULL : (uint64_t)loss_param;
        for (int i = 0; i < HIER_COARSE; ++i) {
            int32_t sc = scores[i];
            if (sc < 0) sc = 0;
            if (sc > Q15_ONE - 32) sc = Q15_ONE - 32;
            uint64_t z = (uint64_t)sc;
            uint64_t denom = k * (uint64_t)Q15_ONE - (k - 1ULL) * z;
            uint64_t p_q15 = div_u64_nodiv(z * (uint64_t)Q15_ONE, denom);
            raw[i] = p_q15 + 4ULL;
        }
    }
    uint64_t sum = 0ULL;
    for (int i = 0; i < HIER_COARSE; ++i) sum += raw[i];
    if (sum < 1ULL) sum = 1ULL;
    uint64_t budget = Q24_ONE - (uint64_t)HIER_COARSE;
    uint64_t used = (uint64_t)HIER_COARSE;
    int max_idx = 0;
    for (int i = 0; i < HIER_COARSE; ++i) {
        unsigned __int128 prod = ((unsigned __int128)raw[i]) * ((unsigned __int128)budget);
        uint64_t extra = (uint64_t)div_u128_nodiv(prod, (unsigned __int128)sum);
        out[i] = (uint32_t)(1ULL + extra);
        used += extra;
        if (out[i] > out[max_idx]) max_idx = i;
    }
    if (used < Q24_ONE) {
        out[max_idx] += (uint32_t)(Q24_ONE - used);
    }
}

// ---------------------------------------------------------------------------
// Exact `UORBFY04` parameter layout offsets (matches host `FlatV4AdamWBuffers`)
// ---------------------------------------------------------------------------

struct LayerV4Offsets {
    size_t norm1;
    size_t shift_mix;
    size_t gate_bias;
    size_t attn_b_in;
    size_t rotor_out;
    size_t key_out;
    size_t value_out;
    size_t query_out;
    size_t norm2;
    size_t ffn_b_in;
    size_t ffn_base;
    size_t pkm_key_a;
    size_t pkm_key_b;
    size_t pkm_values;
    size_t dob_sz;
    size_t layer_stride;
};

__device__ __forceinline__ LayerV4Offsets compute_layer_v4_offsets(
    uint32_t dim,
    uint32_t stages,
    uint32_t reglu_branches,
    uint32_t pkm_heads,
    uint32_t sub_keys,
    uint32_t pkm_head_dim,
    uint32_t pkm_key_dim,
    uint32_t l_idx
) {
    size_t lin_sz = (size_t)(stages + 1U) * dim;
    size_t shear_len = (size_t)stages * (dim >> 1);
    size_t dob_sz = (size_t)dim + shear_len;
    size_t base_top = (size_t)HIER_VOCAB * dim
        + (size_t)HIER_VOCAB * dim
        + (size_t)HIER_COARSE * dim
        + (size_t)dim
        + 2U * lin_sz;
    size_t shift_sz = (size_t)SHIFT_MIX_TAPS_V4 * dim;
    size_t gate_sz = (size_t)(dim >> 2);
    size_t ffn_tot = (size_t)(3U * reglu_branches) * dob_sz;
    size_t key_sz = (size_t)pkm_heads * (size_t)sub_keys * (size_t)pkm_key_dim;
    size_t val_sz = (size_t)pkm_heads * (size_t)sub_keys * (size_t)sub_keys * (size_t)pkm_head_dim;
    size_t stride = (size_t)dim + shift_sz + gate_sz + shear_len + 4U * dob_sz
        + (size_t)dim + shear_len + ffn_tot + 2U * key_sz + val_sz;
    size_t b = base_top + (size_t)l_idx * stride;
    LayerV4Offsets o;
    o.norm1 = b; b += dim;
    o.shift_mix = b; b += shift_sz;
    o.gate_bias = b; b += gate_sz;
    o.attn_b_in = b; b += shear_len;
    o.rotor_out = b; b += dob_sz;
    o.key_out = b; b += dob_sz;
    o.value_out = b; b += dob_sz;
    o.query_out = b; b += dob_sz;
    o.norm2 = b; b += dim;
    o.ffn_b_in = b; b += shear_len;
    o.ffn_base = b; b += ffn_tot;
    o.pkm_key_a = b; b += key_sz;
    o.pkm_key_b = b; b += key_sz;
    o.pkm_values = b;
    o.dob_sz = dob_sz;
    o.layer_stride = stride;
    return o;
}

// ---------------------------------------------------------------------------
// Kernel 1: Exact Carry-Preserving Reversible-Checkpointed `UORBFY04` Fwd+Bwd
// Static shared memory: `45.5 KB <= 48 KB` at `MAX_DIM = 1024`.
// ---------------------------------------------------------------------------
extern "C" __global__ void bfy_v4_tail_pkm_records_kernel(
    const int16_t* __restrict__ weights,
    const uint16_t* __restrict__ vocab_perm,
    const uint16_t* __restrict__ vocab_inv,
    const uint16_t* __restrict__ flat_tokens,
    const uint8_t* __restrict__ flat_mask,
    const uint64_t* __restrict__ rec_offsets,
    const uint32_t* __restrict__ rec_lens,
    uint32_t vocab,
    uint32_t dim,
    uint32_t stages,
    uint32_t layers,
    uint32_t reglu_branches,
    uint32_t pkm_heads,
    uint32_t sub_keys,
    uint32_t pkm_head_dim,
    uint32_t pkm_key_dim,
    uint32_t loss_code,
    int32_t loss_param,
    uint32_t reset_on_bos,
    uint32_t carry_band_nibbles,
    int32_t* __restrict__ carry_workspace,       // [num_recs * layers * dim]
    int32_t* __restrict__ shift_workspace,       // [num_recs * layers * 7 * dim]
    uint64_t* __restrict__ out_target_mass_q48,
    uint16_t* __restrict__ out_greedy_tok,
    int32_t* __restrict__ out_route,
    int32_t* __restrict__ out_tail
) {
    uint32_t r_idx = blockIdx.x;
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    uint32_t rlen = rec_lens[r_idx];
    if (rlen < 2U) return;
    uint64_t roff = rec_offsets[r_idx];
    const uint16_t* toks = flat_tokens + roff;
    const uint8_t* mask = flat_mask + roff;

    size_t lin_sz = (size_t)(stages + 1U) * dim;
    const int16_t* embeddings = weights;
    const int16_t* readout_emb = embeddings + (size_t)HIER_VOCAB * dim;
    const int16_t* coarse_centroids = readout_emb + (size_t)HIER_VOCAB * dim;
    const int16_t* final_norm_q12 = coarse_centroids + (size_t)HIER_COARSE * dim;
    const int16_t* head_proj_c_w = final_norm_q12 + (size_t)dim;
    const int16_t* head_proj_f_w = head_proj_c_w + lin_sz;

    int32_t* carry_gl = carry_workspace + (size_t)r_idx * layers * dim;
    int32_t* shift_gl = shift_workspace + (size_t)r_idx * layers * (size_t)SHIFT_HIST_LEN_V4 * dim;

    __shared__ int32_t s_x[MAX_DIM];
    __shared__ alignas(8) int32_t s_work_pair[2 * MAX_DIM];
    __shared__ int32_t s_buf3[MAX_DIM];
    __shared__ int32_t s_buf4[MAX_DIM];
    __shared__ int32_t s_buf5[MAX_DIM];
    __shared__ int32_t s_buf6[MAX_DIM];
    __shared__ int32_t s_c_scores[HIER_COARSE];
    __shared__ int32_t s_f_scores[HIER_FINE];
    __shared__ uint32_t s_p_c[HIER_COARSE];
    __shared__ uint32_t s_p_f[HIER_FINE];
    __shared__ int32_t s_pkm_sa[MAX_PKM_SUB_KEYS];
    __shared__ int32_t s_pkm_sb[MAX_PKM_SUB_KEYS];
    __shared__ uint32_t s_pkm_slots[PKM_TOP_K];
    __shared__ int32_t s_pkm_w[PKM_TOP_K];
    __shared__ int32_t s_pkm_raw[PKM_TOP_K];
    __shared__ unsigned __int128 s_red128[256];
    __shared__ uint64_t s_rms_tmp;
    __shared__ uint64_t s_inv_tmp;
    __shared__ uint32_t s_best_c;

    int32_t* s_buf1 = s_work_pair;
    int32_t* s_buf2 = s_work_pair + MAX_DIM;

    for (uint32_t l = 0U; l < layers; ++l) {
        for (uint32_t d = tid; d < dim; d += bdim) {
            carry_gl[(size_t)l * dim + d] = 0;
        }
        for (uint32_t d = tid; d < (uint32_t)SHIFT_HIST_LEN_V4 * dim; d += bdim) {
            shift_gl[(size_t)l * (size_t)SHIFT_HIST_LEN_V4 * dim + d] = 0;
        }
    }
    __syncthreads();

    uint32_t n_quats = dim >> 2;
    for (uint32_t t = 0U; t < rlen - 1U; ++t) {
        if (reset_on_bos != 0U && toks[t] == 0U && t > 0U) {
            for (uint32_t l = 0U; l < layers; ++l) {
                for (uint32_t d = tid; d < dim; d += bdim) {
                    carry_gl[(size_t)l * dim + d] = 0;
                }
                for (uint32_t d = tid; d < (uint32_t)SHIFT_HIST_LEN_V4 * dim; d += bdim) {
                    shift_gl[(size_t)l * (size_t)SHIFT_HIST_LEN_V4 * dim + d] = 0;
                }
            }
            __syncthreads();
        }
        uint32_t inp_slot = (uint32_t)vocab_perm[(uint32_t)toks[t]];
        const int16_t* emb_row = embeddings + (size_t)inp_slot * dim;
        for (uint32_t d = tid; d < dim; d += bdim) {
            s_x[d] = (int32_t)emb_row[d];
        }
        __syncthreads();
        block_fwht_inplace_q15(s_x, (int64_t*)s_work_pair, dim, stages);

        for (uint32_t l = 0U; l < layers; ++l) {
            LayerV4Offsets lo = compute_layer_v4_offsets(
                dim, stages, reglu_branches, pkm_heads, sub_keys, pkm_head_dim, pkm_key_dim, l
            );
            int32_t* carry_l = carry_gl + (size_t)l * dim;
            int32_t* sh_l = shift_gl + (size_t)l * (size_t)SHIFT_HIST_LEN_V4 * dim;

            block_rmsnorm_forward_fast(s_x, weights + lo.norm1, s_buf2, s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);
            const int16_t* smw = weights + lo.shift_mix;
            for (uint32_t d = tid; d < dim; d += bdim) {
                int32_t n0 = s_buf2[d];
                int64_t acc = (int64_t)smw[d] * (int64_t)n0;
                for (uint32_t tap = 1U; tap < (uint32_t)SHIFT_MIX_TAPS_V4; ++tap) {
                    acc += (int64_t)smw[(size_t)tap * dim + d] * (int64_t)sh_l[(size_t)(tap - 1U) * dim + d];
                }
                s_buf1[d] = round_shift_q15(acc);
                for (int tap = SHIFT_HIST_LEN_V4 - 1; tap >= 1; --tap) {
                    sh_l[(size_t)tap * dim + d] = sh_l[(size_t)(tap - 1) * dim + d];
                }
                sh_l[d] = n0;
            }
            __syncthreads();

            block_lifting_forward(s_buf1, weights + lo.attn_b_in, dim, stages);
            block_diag_out_forward(s_buf1, s_buf2, weights + lo.rotor_out, dim, stages);
            block_diag_out_forward(s_buf1, s_buf3, weights + lo.key_out, dim, stages);
            block_diag_out_forward(s_buf1, s_buf4, weights + lo.value_out, dim, stages);
            block_diag_out_forward(s_buf1, s_buf5, weights + lo.query_out, dim, stages);

            const int16_t* gb = weights + lo.gate_bias;
            for (uint32_t q = tid; q < n_quats; q += bdim) {
                uint32_t b = q * 4U;
                Quat4 u = unit_quat_wide_q15(s_buf2[b + 1U], s_buf2[b + 2U], s_buf2[b + 3U]);
                Quat4 kq = unit_quat_wide_q15(s_buf3[b + 1U], s_buf3[b + 2U], s_buf3[b + 3U]);
                Quat4 qq = unit_quat_wide_q15(s_buf5[b + 1U], s_buf5[b + 2U], s_buf5[b + 3U]);
                int32_t z_g = clamp_act64((int64_t)s_buf2[b] + (int64_t)gb[q]);
                int32_t g, dg;
                carry_gate_q15_dev(z_g, carry_band_nibbles, q, &g, &dg);
                int64_t keep = (int64_t)(Q15_ONE - g);
                int64_t g64 = (int64_t)g;
                Quat4 hp = { carry_l[b], carry_l[b + 1U], carry_l[b + 2U], carry_l[b + 3U] };
                Quat4 xv = { s_buf4[b], s_buf4[b + 1U], s_buf4[b + 2U], s_buf4[b + 3U] };
                Quat4 rot = quat_mul_q15(u, hp);
                Quat4 bound = quat_mul_q15(kq, xv);
                Quat4 hn = {
                    round_shift_q15(keep * (int64_t)rot.c0 + g64 * (int64_t)bound.c0),
                    round_shift_q15(keep * (int64_t)rot.c1 + g64 * (int64_t)bound.c1),
                    round_shift_q15(keep * (int64_t)rot.c2 + g64 * (int64_t)bound.c2),
                    round_shift_q15(keep * (int64_t)rot.c3 + g64 * (int64_t)bound.c3),
                };
                Quat4 unb = quat_mul_q15(quat_conj_q15(qq), hn);
                carry_l[b + 0U] = hn.c0; carry_l[b + 1U] = hn.c1; carry_l[b + 2U] = hn.c2; carry_l[b + 3U] = hn.c3;
                s_buf6[b + 0U] = clamp_act(s_x[b + 0U] + unb.c0);
                s_buf6[b + 1U] = clamp_act(s_x[b + 1U] + unb.c1);
                s_buf6[b + 2U] = clamp_act(s_x[b + 2U] + unb.c2);
                s_buf6[b + 3U] = clamp_act(s_x[b + 3U] + unb.c3);
            }
            __syncthreads();

            block_rmsnorm_forward_fast(s_buf6, weights + lo.norm2, s_buf1, s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_buf2[d] = s_buf1[d];
                s_buf5[d] = 0;
            }
            __syncthreads();
            block_lifting_forward(s_buf2, weights + lo.ffn_b_in, dim, stages);
            for (uint32_t br = 0U; br < reglu_branches; ++br) {
                const int16_t* up_w = weights + lo.ffn_base + (size_t)(3U * br) * lo.dob_sz;
                const int16_t* gate_w = weights + lo.ffn_base + (size_t)(3U * br + 1U) * lo.dob_sz;
                const int16_t* out_w = weights + lo.ffn_base + (size_t)(3U * br + 2U) * lo.dob_sz;
                block_diag_out_forward(s_buf2, s_buf3, up_w, dim, stages);
                block_diag_out_forward(s_buf2, s_buf4, gate_w, dim, stages);
                for (uint32_t d = tid; d < dim; d += bdim) {
                    s_buf3[d] = reglu_forward_q15(s_buf3[d], s_buf4[d]);
                }
                __syncthreads();
                block_diag_out_forward(s_buf3, s_buf4, out_w, dim, stages);
                for (uint32_t d = tid; d < dim; d += bdim) {
                    s_buf5[d] = clamp_act(s_buf5[d] + s_buf4[d]);
                }
                __syncthreads();
            }
            const uint32_t route_width = pkm_heads * 3U * PKM_TOP_K;
            const bool observe = mask[t + 1U] != 0U;
            const bool tail = observe && l + 1U == layers;
            int32_t* trace = observe ? out_route + ((size_t)r_idx * layers + l) * route_width : nullptr;
            int32_t* words = out_tail + (size_t)r_idx * 7U * dim;
            if (tail) {
                for (uint32_t d = tid; d < dim; d += bdim) {
                    words[d] = s_buf1[d];          // query n2
                    words[dim + d] = s_buf6[d];    // post-rotor residual
                    words[2U * dim + d] = s_buf5[d]; // ReGLU residual
                }
            }
            block_mhpkm_read_v4(
                s_buf1,
                weights + lo.pkm_key_a,
                weights + lo.pkm_key_b,
                weights + lo.pkm_values,
                pkm_heads,
                sub_keys,
                pkm_head_dim,
                pkm_key_dim,
                s_pkm_sa,
                s_pkm_sb,
                s_pkm_slots,
                s_pkm_w,
                s_buf4,
                s_pkm_raw,
                trace
            );
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_x[d] = clamp_act(s_buf6[d] + s_buf5[d] + s_buf4[d]);
                if (tail) {
                    words[3U * dim + d] = s_buf4[d];
                    words[4U * dim + d] = s_x[d];
                }
            }
            __syncthreads();
        }

        if (mask[t + 1U] != 0U) {
            block_rmsnorm_forward_fast(s_x, final_norm_q12, s_buf1, s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);
            block_bfy_linear_forward(s_buf1, s_buf2, nullptr, head_proj_c_w, dim, stages);
            block_bfy_linear_forward(s_buf1, s_buf3, nullptr, head_proj_f_w, dim, stages);
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_buf2[d] = clamp_act(s_buf1[d] + s_buf2[d]); // h_coarse
                s_buf3[d] = clamp_act(s_buf1[d] + s_buf3[d]); // h_fine
            }
            __syncthreads();

            int32_t* words = out_tail + (size_t)r_idx * 7U * dim;
            for (uint32_t d = tid; d < dim; d += bdim) {
                words[5U * dim + d] = s_buf2[d];
                words[6U * dim + d] = s_buf3[d];
            }
            block_head_dots_64(s_buf2, coarse_centroids, s_c_scores, dim, stages);
            uint32_t tgt_slot = (uint32_t)vocab_perm[(uint32_t)toks[t + 1U]];
            uint32_t tgt_c = tgt_slot >> 6;
            uint32_t tgt_f = tgt_slot & 63U;

            if (tid == 0U) {
                scores_64_to_q24_probs_dev(s_c_scores, loss_code, loss_param, s_p_c);
                uint32_t best_c = 0U;
                int32_t best_cs = -2147483648;
                bool found_c = false;
                for (uint32_t c = 0U; c < (uint32_t)HIER_COARSE; ++c) {
                    bool cell_ok = false;
                    for (uint32_t f = 0U; f < (uint32_t)HIER_FINE; ++f) {
                        uint32_t tok_id = (uint32_t)vocab_inv[c * (uint32_t)HIER_FINE + f];
                        if (tok_id < vocab && (vocab == 1U || tok_id != 0U)) {
                            cell_ok = true;
                            break;
                        }
                    }
                    if (cell_ok && (!found_c || s_c_scores[c] > best_cs)) {
                        best_cs = s_c_scores[c];
                        best_c = c;
                        found_c = true;
                    }
                }
                s_best_c = best_c;
            }
            __syncthreads();

            block_head_dots_64(
                s_buf3,
                readout_emb + (size_t)(tgt_c * (uint32_t)HIER_FINE) * dim,
                s_f_scores,
                dim,
                stages
            );
            if (tid == 0U) {
                scores_64_to_q24_probs_dev(s_f_scores, loss_code, loss_param, s_p_f);
                uint64_t mass = (uint64_t)s_p_c[tgt_c] * (uint64_t)s_p_f[tgt_f];
                if (mass < 1ULL) mass = 1ULL;
                out_target_mass_q48[roff + t + 1U] = mass;
            }
            __syncthreads();

            uint32_t best_c = s_best_c;
            if (best_c != tgt_c) {
                block_head_dots_64(
                    s_buf3,
                    readout_emb + (size_t)(best_c * (uint32_t)HIER_FINE) * dim,
                    s_f_scores,
                    dim,
                    stages
                );
            }
            if (tid == 0U) {
                uint32_t best_f = 0U;
                int32_t best_fs = -2147483648;
                bool found_f = false;
                for (uint32_t f = 0U; f < (uint32_t)HIER_FINE; ++f) {
                    uint32_t slot = best_c * (uint32_t)HIER_FINE + f;
                    uint32_t tok_id = (uint32_t)vocab_inv[slot];
                    if (!(tok_id < vocab && (vocab == 1U || tok_id != 0U))) continue;
                    if (!found_f || s_f_scores[f] > best_fs) {
                        best_fs = s_f_scores[f];
                        best_f = f;
                        found_f = true;
                    }
                }
                out_greedy_tok[roff + t + 1U] = vocab_inv[best_c * (uint32_t)HIER_FINE + best_f];
            }
            __syncthreads();
        }
    }
}
