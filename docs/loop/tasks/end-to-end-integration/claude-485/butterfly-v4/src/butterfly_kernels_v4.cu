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

// Givens beta table (claude-504). `beta` and `dbeta/dalpha` depend only on the int16 shear, and
// the shears change only in `bfy_v4_adamw_update_kernel`. `bfy_v4_givens_table_kernel` therefore
// fills one entry per flat weight index from the same device functions, after the weight upload
// and after every AdamW step, on the one stream. Every shear pointer the lifting functions
// receive is derived from the kernel's `weights` argument, so `shears - w0` is its flat index.
struct GivensTab {
    const int16_t* w0;
    const int16_t* beta;
    const int32_t* dbeta;
    uint64_t n;
};
__device__ GivensTab g_givens_tab;

extern "C" __global__ void bfy_v4_givens_table_kernel(
    const int16_t* __restrict__ weights,
    uint64_t n,
    int16_t* __restrict__ beta_tab,
    int32_t* __restrict__ dbeta_tab
) {
    if (blockIdx.x == 0U && threadIdx.x == 0U) {
        GivensTab t;
        t.w0 = weights;
        t.beta = beta_tab;
        t.dbeta = dbeta_tab;
        t.n = n;
        g_givens_tab = t;
    }
    uint64_t step = (uint64_t)gridDim.x * (uint64_t)blockDim.x;
    for (uint64_t k = (uint64_t)blockIdx.x * (uint64_t)blockDim.x + (uint64_t)threadIdx.x; k < n; k += step) {
        int32_t a = (int32_t)weights[k];
        beta_tab[k] = (int16_t)givens_beta_q15_dev(a);
        dbeta_tab[k] = givens_dbeta_dalpha_q15_dev(a);
    }
}

// Staleness check: counts the indices whose table entry differs from a fresh computation.
extern "C" __global__ void bfy_v4_givens_table_check_kernel(
    const int16_t* __restrict__ weights,
    uint64_t n,
    const int16_t* __restrict__ beta_tab,
    const int32_t* __restrict__ dbeta_tab,
    unsigned long long* __restrict__ stale
) {
    uint64_t step = (uint64_t)gridDim.x * (uint64_t)blockDim.x;
    unsigned long long local = 0ULL;
    for (uint64_t k = (uint64_t)blockIdx.x * (uint64_t)blockDim.x + (uint64_t)threadIdx.x; k < n; k += step) {
        int32_t a = (int32_t)weights[k];
        if ((int32_t)beta_tab[k] != givens_beta_q15_dev(a) || dbeta_tab[k] != givens_dbeta_dalpha_q15_dev(a)) {
            local += 1ULL;
        }
    }
    if (local != 0ULL) atomicAdd(stale, local);
}

__device__ __forceinline__ uint64_t givens_tab_base(const int16_t* shears, uint32_t stages, uint32_t half_dim) {
    uint64_t base = (uint64_t)(shears - g_givens_tab.w0);
#ifdef BFY_GIVENS_TABLE_RANGE_CHECK
    if (shears < g_givens_tab.w0 || base + (uint64_t)stages * (uint64_t)half_dim > g_givens_tab.n) __trap();
#endif
    return base;
}

__device__ void block_lifting_forward(int32_t* x, const int16_t* shears, uint32_t dim, uint32_t stages) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    uint32_t half_dim = dim >> 1;
    const int16_t* beta_tab = g_givens_tab.beta + givens_tab_base(shears, stages, half_dim);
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
            int64_t beta = (int64_t)beta_tab[stage_base + p];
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
    uint64_t tab_base = givens_tab_base(shears, stages, half_dim);
    const int16_t* beta_tab = g_givens_tab.beta + tab_base;
    const int32_t* dbeta_tab = g_givens_tab.dbeta + tab_base;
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
            int64_t beta = (int64_t)beta_tab[w_idx];
            int64_t dbeta_da = (int64_t)dbeta_tab[w_idx];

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
    int32_t* pkm_out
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
            s_weights_q15
        );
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
// The in-context associative read (claude-457, D94). Mirrors `kv_forward` and
// `kv_backward_step` of `butterfly_kvread.rs` step for step. It uses no shared memory of
// its own: block-uniform counters live in registers (every thread computes the same
// values) and thread 0's selection reaches the block through global memory after a
// `__syncthreads()`. Every product is rounded on its own before it is summed, so integer
// sums do not depend on order.
// ---------------------------------------------------------------------------

#define KV_KEY_DIM 64
#define KV_TOP_K 8
#define KV_SCORE_SHIFT 18
#define KV_ONE_Q15 32768LL

__device__ __forceinline__ int64_t kv_round_shift(int64_t acc, uint32_t s) {
    return (acc + (1LL << (s - 1U))) >> s;
}

__device__ __forceinline__ int32_t kv_clamp_i64_act(int64_t v) {
    return clamp_act64(v);
}

// Floor division toward minus infinity by a small positive `d` (1..=8), divide-free.
__device__ __forceinline__ int64_t kv_floor_div_small(int64_t n, uint64_t d) {
    if (n >= 0) {
        return (int64_t)div_u64_nodiv((uint64_t)n, d);
    }
    // floor(n / d) = -ceil(-n / d) = -((-n + d - 1) / d)
    uint64_t mag = (uint64_t)(-(n + 1LL)) + 1ULL;
    return -(int64_t)div_u64_nodiv(mag + d - 1ULL, d);
}

// Per-sequence workspace pointers. `step_stride` is `dim` when every step keeps its cache
// (training) and `0` when one scratch slot is reused (evaluation).
struct KvSeqWs {
    int32_t* keys;        // [max_seq][64]
    int32_t* values;      // [max_seq][dim]
    int32_t* pending;     // [64]
    int32_t* scores;      // [max_seq]
    int32_t* entry_step;  // [max_seq]
    int32_t* x_trunk;     // [steps][dim]
    int32_t* n;
    int32_t* q_out;
    int32_t* q_zmid;
    int32_t* c_out;
    int32_t* c_zmid;
    int32_t* u_out;
    int32_t* u_zmid;
    int32_t* r;
    int32_t* picked;      // [max_seq][8]
    int32_t* p;           // [max_seq][8]
    int32_t* nsel;        // [max_seq]
    int32_t* support;     // [max_seq]
    int32_t* dr;          // [dim] scratch
    int32_t* dq_full;     // [dim] scratch
    int32_t* dc_full;     // [dim] scratch
    int32_t* du_full;     // [dim] scratch
    int32_t* dx_junk;     // [dim] the read's trunk gradient (added to `s_dx` when `kv_on & 8`)
    // The pointer (claude-459), appended so the offsets above do not move.
    int32_t* tok;         // [max_seq] token of each entry (the input token of its step)
    int32_t* g;           // [max_seq] copy gate of each step (Q15)
    int32_t* craw;        // [64] scratch: the head's own coarse scores
    int32_t* fraw;        // [64] scratch: the head's own fine scores
    int32_t* ccopy;       // [64] scratch: copy votes per coarse cell
    int32_t* fcopy;       // [64] scratch: copy votes per slot of one cell
    // The advancing copy (claude-464, mirrors claude-463), appended so the offsets above do
    // not move.
    int32_t* cur_e;       // [max_seq][8] cursor entries of each step
    int32_t* cur_w;       // [max_seq][8] cursor weights (Q15)
    int32_t* cur_n;       // [max_seq] cursor length; 0 = the step votes with its picks
    int32_t* prev_e;      // [8] the votes the last step kept (`KvMemory.prev_votes`)
    int32_t* prev_w;      // [8]
    int32_t* prev_n;      // [1]
    int64_t* g_pre;       // [max_seq] the gate before its clamp
    int64_t* dpc;         // [max_seq][8] the head loss's gradient at each pick's weight
    int64_t* dg;          // [max_seq] the head loss's gradient at the gate
    int64_t* dz;          // [8] scratch (i64: `dp` can pass the i32 range)
    int64_t* dc;          // [max_seq][64]
    int64_t* du;          // [max_seq][dim]
    int64_t* rms;         // [max_seq]
    size_t step_stride;
    // Read heads (claude-474): 1 or 4. Every per-head array below is indexed `[t * heads + h]`
    // (keys and `dc` by `[e][h * 64 + d]`), so one head keeps every offset of the one-head
    // layout: `keys`, `pending`, `picked`, `p`, `nsel`, `support`, `g`, `ccopy`, `fcopy`,
    // `cur_*`, `prev_*`, `g_pre`, `dpc`, `dg` and `dc` are `heads` times as long.
    uint32_t heads;
};

// Int32 elements per sequence for `max_seq`, `dim`, `keep` (1 = per-step caches).
__host__ __device__ __forceinline__ size_t kv_ws32_len(size_t max_seq, size_t dim, uint32_t keep, size_t heads) {
    size_t steps = keep != 0U ? max_seq : 1U;
    return max_seq * KV_KEY_DIM * heads + max_seq * dim + KV_KEY_DIM * heads + 2U * max_seq
        + 9U * steps * dim + 2U * max_seq * KV_TOP_K * heads + 2U * max_seq * heads + 5U * dim
        + max_seq + max_seq * heads + 2U * 64U + 2U * 64U * heads
        + 2U * max_seq * KV_TOP_K * heads + max_seq * heads + 2U * KV_TOP_K * heads + heads;
}

__host__ __device__ __forceinline__ size_t kv_ws64_len(size_t max_seq, size_t dim, uint32_t keep, size_t heads) {
    return (keep != 0U ? (max_seq * KV_KEY_DIM * heads + max_seq * dim + max_seq) : max_seq) + KV_TOP_K
        + max_seq * heads * (2U + KV_TOP_K);
}

__device__ KvSeqWs kv_seq_ws(int32_t* base32, int64_t* base64, size_t max_seq, size_t dim, uint32_t keep, uint32_t heads) {
    KvSeqWs w;
    size_t hn = heads;
    w.heads = heads;
    size_t steps = keep != 0U ? max_seq : 1U;
    int32_t* c = base32;
    w.keys = c; c += max_seq * KV_KEY_DIM * hn;
    w.values = c; c += max_seq * dim;
    w.pending = c; c += KV_KEY_DIM * hn;
    w.scores = c; c += max_seq;
    w.entry_step = c; c += max_seq;
    w.x_trunk = c; c += steps * dim;
    w.n = c; c += steps * dim;
    w.q_out = c; c += steps * dim;
    w.q_zmid = c; c += steps * dim;
    w.c_out = c; c += steps * dim;
    w.c_zmid = c; c += steps * dim;
    w.u_out = c; c += steps * dim;
    w.u_zmid = c; c += steps * dim;
    w.r = c; c += steps * dim;
    w.picked = c; c += max_seq * KV_TOP_K * hn;
    w.p = c; c += max_seq * KV_TOP_K * hn;
    w.nsel = c; c += max_seq * hn;
    w.support = c; c += max_seq * hn;
    w.dr = c; c += dim;
    w.dq_full = c; c += dim;
    w.dc_full = c; c += dim;
    w.du_full = c; c += dim;
    w.dx_junk = c; c += dim;
    w.tok = c; c += max_seq;
    w.g = c; c += max_seq * hn;
    w.craw = c; c += 64U;
    w.fraw = c; c += 64U;
    w.ccopy = c; c += 64U * hn;
    w.fcopy = c; c += 64U * hn;
    w.cur_e = c; c += max_seq * KV_TOP_K * hn;
    w.cur_w = c; c += max_seq * KV_TOP_K * hn;
    w.cur_n = c; c += max_seq * hn;
    w.prev_e = c; c += KV_TOP_K * hn;
    w.prev_w = c; c += KV_TOP_K * hn;
    w.prev_n = c; c += hn;
    int64_t* e = base64;
    if (keep != 0U) {
        w.dc = e; e += max_seq * KV_KEY_DIM * hn;
        w.du = e; e += max_seq * dim;
    } else {
        w.dc = nullptr;
        w.du = nullptr;
    }
    w.rms = e; e += max_seq;
    w.dz = e; e += KV_TOP_K;
    w.g_pre = e; e += max_seq * hn;
    w.dpc = e; e += max_seq * KV_TOP_K * hn;
    w.dg = e;
    w.step_stride = keep != 0U ? dim : 0U;
    return w;
}

// Read weights layout at `kvw`: norm_q12[dim], wq lin, wk lin, wv lin, o_gain_q12[dim];
// a lin is `b_in[stages*dim/2]`, `diag[dim]`, `b_out[stages*dim/2]`.
struct KvWeights {
    const int16_t* norm;
    const int16_t* wq;
    const int16_t* wk;
    const int16_t* wv;
    const int16_t* o_gain;
    // The copy gate (claude-459), present when `kv_on & 2`: `w[dim]` then `b_q14[1]`. With four
    // heads (`kv_on & 16`, claude-474) head `h`'s gate follows at `copy_w + h * (dim + 1)`.
    const int16_t* copy_w;
    const int16_t* copy_b;
};

__device__ __forceinline__ KvWeights kv_weights(const int16_t* kvw, uint32_t dim, uint32_t stages) {
    size_t lin_sz = (size_t)(stages + 1U) * dim;
    KvWeights k;
    k.norm = kvw;
    k.wq = kvw + dim;
    k.wk = k.wq + lin_sz;
    k.wv = k.wk + lin_sz;
    k.o_gain = k.wv + lin_sz;
    k.copy_w = k.o_gain + dim;
    k.copy_b = k.copy_w + dim;
    return k;
}

// ---------------------------------------------------------------------------
// The pointer (claude-459): the read's picks vote for their own token ids in the 64 x 64
// head, mixed with the head's scores by a learned integer gate. Thread 0 only; each mirrors
// the CPU function of the same name in `butterfly_kvread.rs`.
// ---------------------------------------------------------------------------
#define KV_GATE_SHIFT 24U

// The head slot of pick `i` of read head `h` at step `t` (claude-474: per-head rows `t * heads + h`).
__device__ __forceinline__ uint32_t kv_pick_slot(const KvSeqWs& w, uint32_t t, uint32_t h, uint32_t i, const uint16_t* vocab_perm) {
    uint32_t e = (uint32_t)w.picked[((size_t)t * w.heads + h) * KV_TOP_K + i];
    return (uint32_t)vocab_perm[(uint32_t)w.tok[e]];
}

// Copy votes of read head `h` per coarse cell (`cell == 0xFFFFFFFF`) or per slot of `cell`,
// into `out[64]`.
__device__ void kv_copy_votes_dev(const KvSeqWs& w, uint32_t t, uint32_t h, const uint16_t* vocab_perm, uint32_t cell, int32_t* out) {
    size_t th = (size_t)t * w.heads + h;
    for (uint32_t j = 0U; j < 64U; ++j) out[j] = 0;
    // A cursor step votes with its cursor entries instead (`kv_copy_slots`, claude-463).
    uint32_t cur = (uint32_t)w.cur_n[th];
    if (cur > 0U) {
        for (uint32_t i = 0U; i < cur; ++i) {
            uint32_t e = (uint32_t)w.cur_e[th * KV_TOP_K + i];
            uint32_t slot = (uint32_t)vocab_perm[(uint32_t)w.tok[e]];
            int32_t cw = w.cur_w[th * KV_TOP_K + i];
            if (cell == 0xFFFFFFFFU) {
                out[slot >> 6] += cw;
            } else if ((slot >> 6) == cell) {
                out[slot & 63U] += cw;
            }
        }
        return;
    }
    uint32_t cnt = (uint32_t)w.nsel[th];
    for (uint32_t i = 0U; i < cnt; ++i) {
        uint32_t slot = kv_pick_slot(w, t, h, i, vocab_perm);
        int32_t p = w.p[th * KV_TOP_K + i];
        if (cell == 0xFFFFFFFFU) {
            out[slot >> 6] += p;
        } else if ((slot >> 6) == cell) {
            out[slot & 63U] += p;
        }
    }
}

// The mixture of one level with every read head (`kv_mix_heads`, claude-474):
// `s' = rs((32768 - sum_h g_h) * s + sum_h g_h * copy_h, 15)`, clamped to the i32 range; one
// head is `kv_mix`. `copies` receives each head's votes (`[h * 64 + j]`) and `raw`, when not
// null, the head's own scores. Thread 0 only.
__device__ void kv_mix_level_dev(const KvSeqWs& w, uint32_t t, const uint16_t* vocab_perm, uint32_t cell,
                                 int32_t* scores, int32_t* raw, int32_t* copies) {
    int64_t gsum = 0LL;
    for (uint32_t h = 0U; h < w.heads; ++h) {
        kv_copy_votes_dev(w, t, h, vocab_perm, cell, copies + (size_t)h * 64U);
        gsum += (int64_t)w.g[(size_t)t * w.heads + h];
    }
    for (uint32_t j = 0U; j < 64U; ++j) {
        int32_t s = scores[j];
        if (raw != nullptr) raw[j] = s;
        int64_t acc = (KV_ONE_Q15 - gsum) * (int64_t)s;
        for (uint32_t h = 0U; h < w.heads; ++h) {
            acc += (int64_t)w.g[(size_t)t * w.heads + h] * (int64_t)copies[(size_t)h * 64U + j];
        }
        int64_t v = kv_round_shift(acc, 15U);
        if (v > 2147483647LL) v = 2147483647LL;
        if (v < -2147483648LL) v = -2147483648LL;
        scores[j] = (int32_t)v;
    }
}

// Backward of the mixture over one level (`KvCopyGrad::mix_backward_heads`): `ds` becomes the
// gradient at the head's own scores; each read head's share of its picks' `dp` is added to
// `w.dpc` and of its gate's `dg` to `dg[h]`. Thread 0 only.
__device__ void kv_mix_backward_dev(
    int32_t* ds, const int32_t* s, const int32_t* copies,
    const KvSeqWs& w, uint32_t t, const uint16_t* vocab_perm, uint32_t cell, int64_t* dg
) {
    int64_t gsum = 0LL;
    for (uint32_t h = 0U; h < w.heads; ++h) gsum += (int64_t)w.g[(size_t)t * w.heads + h];
    int64_t d_in[64];
    for (uint32_t j = 0U; j < 64U; ++j) {
        d_in[j] = (int64_t)ds[j];
        ds[j] = clamp_act64(kv_round_shift(d_in[j] * (KV_ONE_Q15 - gsum), 15U));
    }
    for (uint32_t h = 0U; h < w.heads; ++h) {
        size_t th = (size_t)t * w.heads + h;
        int64_t g64 = (int64_t)w.g[th];
        const int32_t* copy = copies + (size_t)h * 64U;
        int64_t d_copy[64];
        for (uint32_t j = 0U; j < 64U; ++j) {
            d_copy[j] = kv_round_shift(d_in[j] * g64, 15U);
            dg[h] += kv_round_shift(d_in[j] * ((int64_t)copy[j] - (int64_t)s[j]), 15U);
        }
        // A cursor step's picks get no copy gradient (`kv_backward_step`, claude-463).
        if (w.cur_n[th] > 0) continue;
        uint32_t cnt = (uint32_t)w.nsel[th];
        for (uint32_t i = 0U; i < cnt; ++i) {
            uint32_t slot = kv_pick_slot(w, t, h, i, vocab_perm);
            if (cell == 0xFFFFFFFFU) {
                w.dpc[th * KV_TOP_K + i] += d_copy[slot >> 6];
            } else if ((slot >> 6) == cell) {
                w.dpc[th * KV_TOP_K + i] += d_copy[slot & 63U];
            }
        }
    }
}

// Block-uniform memory state, held identically in every thread's registers.
struct KvMemState {
    uint32_t n_entries;
    uint32_t start;
    bool has_prev;
    bool advance;      // the advancing copy is on (`kv_on & 4`, claude-464)
    bool reset_votes;  // the carried votes are cleared at the next step (sequence start, BOS)
};

// One forward step. `s_x` holds the trunk output on entry and the residual after the
// read on return. `t` is this step's index in the call.
__device__ void block_kv_read_forward(
    int32_t* s_x,
    const KvWeights& kw,
    const int16_t* emb_row,
    const KvSeqWs& w,
    KvMemState& ms,
    uint32_t t,
    uint32_t tok,
    bool copy,
    unsigned __int128* s_red128,
    uint64_t* s_rms_tmp,
    uint64_t* s_inv_tmp,
    uint32_t dim,
    uint32_t stages
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    size_t so = (size_t)t * w.step_stride;
    int32_t* x_trunk = w.x_trunk + so;
    int32_t* n = w.n + so;
    int32_t* q_out = w.q_out + so;
    int32_t* q_zmid = w.q_zmid + so;
    int32_t* c_out = w.c_out + so;
    int32_t* c_zmid = w.c_zmid + so;
    int32_t* u_out = w.u_out + so;
    int32_t* u_zmid = w.u_zmid + so;
    int32_t* r = w.r + so;

    for (uint32_t d = tid; d < dim; d += bdim) {
        x_trunk[d] = s_x[d];
        u_out[d] = (int32_t)emb_row[d];
    }
    __syncthreads();
    uint64_t rms = block_rmsnorm_forward_fast(x_trunk, kw.norm, n, s_red128, s_rms_tmp, s_inv_tmp, dim, stages);
    if (tid == 0U) {
        w.rms[w.step_stride != 0U ? t : 0U] = (int64_t)rms;
    }
    __syncthreads();
    block_bfy_linear_forward(n, q_out, q_zmid, kw.wq, dim, stages);
    __syncthreads();
    block_bfy_linear_forward(n, c_out, c_zmid, kw.wk, dim, stages);
    __syncthreads();
    block_bfy_linear_forward(u_out, u_out, u_zmid, kw.wv, dim, stages);
    __syncthreads();

    // Append the entry (previous key of every head, this value).
    uint32_t H = w.heads;
    uint32_t kd = KV_KEY_DIM * H;
    if (ms.has_prev) {
        uint32_t e = ms.n_entries;
        for (uint32_t d = tid; d < kd; d += bdim) {
            w.keys[(size_t)e * kd + d] = w.pending[d];
        }
        for (uint32_t d = tid; d < dim; d += bdim) {
            w.values[(size_t)e * dim + d] = u_out[d];
        }
        if (tid == 0U) {
            w.entry_step[e] = (int32_t)t;
            w.tok[e] = (int32_t)tok;
        }
        ms.n_entries = e + 1U;
        ms.has_prev = false;
    }
    __syncthreads();

    // Each head in turn (claude-474): its scores over every visible entry with its own query
    // `q_out[64h ..]` and keys, then top-k, sparsemax, gate and cursor by thread 0.
    for (uint32_t h = 0U; h < H; ++h) {
        size_t th = (size_t)t * H + h;
        for (uint32_t e = ms.start + tid; e < ms.n_entries; e += bdim) {
            int64_t acc = 0LL;
            const int32_t* key = w.keys + (size_t)e * kd + (size_t)h * KV_KEY_DIM;
            const int32_t* q = q_out + (size_t)h * KV_KEY_DIM;
            for (uint32_t d = 0U; d < KV_KEY_DIM; ++d) {
                acc += (int64_t)q[d] * (int64_t)key[d];
            }
            int64_t s = kv_round_shift(acc, KV_SCORE_SHIFT);
            if (s > 2147483647LL) s = 2147483647LL;
            if (s < -2147483648LL) s = -2147483648LL;
            w.scores[e] = (int32_t)s;
        }
        __syncthreads();

        // Top-k (ties to the lower index) and exact integer sparsemax.
        int32_t* picked_t = w.picked + th * KV_TOP_K;
        int32_t* p_t = w.p + th * KV_TOP_K;
        if (tid == 0U) {
            int32_t sel_e[KV_TOP_K];
            int32_t sel_s[KV_TOP_K];
            uint32_t cnt = 0U;
            for (uint32_t e = ms.start; e < ms.n_entries; ++e) {
                int32_t s = w.scores[e];
                uint32_t pos = cnt;
                for (uint32_t i = 0U; i < cnt; ++i) {
                    if (sel_s[i] < s) {
                        pos = i;
                        break;
                    }
                }
                if (pos < (uint32_t)KV_TOP_K) {
                    uint32_t last = cnt < (uint32_t)KV_TOP_K ? cnt : (uint32_t)KV_TOP_K - 1U;
                    for (uint32_t i = last; i > pos; --i) {
                        sel_e[i] = sel_e[i - 1U];
                        sel_s[i] = sel_s[i - 1U];
                    }
                    sel_e[pos] = (int32_t)e;
                    sel_s[pos] = s;
                    if (cnt < (uint32_t)KV_TOP_K) cnt += 1U;
                }
            }
            uint32_t support = 0U;
            if (cnt > 0U) {
                support = 1U;
                int64_t support_sum = (int64_t)sel_s[0];
                int64_t running = 0LL;
                for (uint32_t i = 0U; i < cnt; ++i) {
                    int64_t k = (int64_t)(i + 1U);
                    running += (int64_t)sel_s[i];
                    if (KV_ONE_Q15 + k * (int64_t)sel_s[i] > running) {
                        support = i + 1U;
                        support_sum = running;
                    }
                }
                int64_t tau = kv_floor_div_small(support_sum - KV_ONE_Q15, (uint64_t)support);
                for (uint32_t i = 0U; i < cnt; ++i) {
                    int64_t pi = (int64_t)sel_s[i] - tau;
                    p_t[i] = pi > 0LL ? (int32_t)pi : 0;
                    picked_t[i] = sel_e[i];
                }
            }
            for (uint32_t i = cnt; i < (uint32_t)KV_TOP_K; ++i) {
                p_t[i] = 0;
                picked_t[i] = -1;
            }
            w.nsel[th] = (int32_t)cnt;
            w.support[th] = (int32_t)support;
            // The head's copy gate (claude-459, per head claude-474):
            // `g_h = clamp(2 b_h + rs(w_h . n, 24), 0, 32768 / heads)`; this step's pointer
            // gradients start at zero.
            if (copy) {
                const int16_t* gw = kw.copy_w + (size_t)h * (dim + 1U);
                int64_t gmax = H == 4U ? (KV_ONE_Q15 >> 2) : KV_ONE_Q15;
                int64_t acc = 0LL;
                for (uint32_t d = 0U; d < dim; ++d) {
                    acc += (int64_t)gw[d] * (int64_t)n[d];
                }
                int64_t pre = 2LL * (int64_t)gw[dim] + kv_round_shift(acc, KV_GATE_SHIFT);
                int64_t gc = pre < 0LL ? 0LL : (pre > gmax ? gmax : pre);
                w.g[th] = (int32_t)gc;
                w.g_pre[th] = pre;
                w.dg[th] = 0LL;
                for (uint32_t i = 0U; i < (uint32_t)KV_TOP_K; ++i) {
                    w.dpc[th * KV_TOP_K + i] = 0LL;
                }
                // The advancing copy (`kv_advance_cursor`, claude-463), one cursor per head:
                // step each kept vote `(e, w)` to `(e + 1, w)` when this step's token is entry
                // `e`'s token and entry `e + 1` is visible, the next step of the same passage
                // and older than this step's own entry; rescale to Q15 one by floor division.
                // Then keep this step's votes (the cursor if any survived, else the picks of
                // positive weight) for the next.
                int32_t* ce = w.cur_e + th * KV_TOP_K;
                int32_t* cw = w.cur_w + th * KV_TOP_K;
                int32_t* pe_h = w.prev_e + (size_t)h * KV_TOP_K;
                int32_t* pw_h = w.prev_w + (size_t)h * KV_TOP_K;
                uint32_t cn = 0U;
                if (ms.advance) {
                    if (ms.reset_votes) w.prev_n[h] = 0;
                    uint32_t pn = (uint32_t)w.prev_n[h];
                    int64_t sum = 0LL;
                    for (uint32_t i = 0U; i < pn; ++i) {
                        uint32_t pe = (uint32_t)pe_h[i];
                        int32_t pw = pw_h[i];
                        uint32_t nx = pe + 1U;
                        if (pw > 0 && w.tok[pe] == (int32_t)tok && nx < ms.n_entries && nx >= ms.start
                            && w.entry_step[nx] == w.entry_step[pe] + 1 && w.entry_step[nx] < (int32_t)t) {
                            ce[cn] = (int32_t)nx;
                            cw[cn] = pw;
                            sum += (int64_t)pw;
                            cn += 1U;
                        }
                    }
                    if (sum > 0LL) {
                        for (uint32_t i = 0U; i < cn; ++i) {
                            // Both are positive: the exact floor, divide-free (claude-474 audit).
                            cw[i] = (int32_t)div_u64_nodiv((uint64_t)cw[i] * (uint64_t)KV_ONE_Q15, (uint64_t)sum);
                        }
                    }
                    uint32_t kn = 0U;
                    if (cn > 0U) {
                        for (uint32_t i = 0U; i < cn; ++i) {
                            pe_h[kn] = ce[i];
                            pw_h[kn] = cw[i];
                            kn += 1U;
                        }
                    } else {
                        for (uint32_t i = 0U; i < cnt; ++i) {
                            if (p_t[i] > 0) {
                                pe_h[kn] = picked_t[i];
                                pw_h[kn] = p_t[i];
                                kn += 1U;
                            }
                        }
                    }
                    w.prev_n[h] = (int32_t)kn;
                }
                w.cur_n[th] = (int32_t)cn;
            }
        }
        __syncthreads();
    }

    // Combine and add: `r_h = clamp(rs(sum_i p_hi v_i, 15))` and `r = r_0`, then
    // `r = clamp(r + r_h)` head by head, as `kv_forward` does. Every head sees the same visible
    // entries, so they have the same pick count.
    uint32_t cnt = (uint32_t)w.nsel[(size_t)t * H];
    for (uint32_t d = tid; d < dim; d += bdim) {
        int32_t sum = 0;
        for (uint32_t h = 0U; h < H; ++h) {
            const int32_t* picked_t = w.picked + ((size_t)t * H + h) * KV_TOP_K;
            const int32_t* p_t = w.p + ((size_t)t * H + h) * KV_TOP_K;
            int64_t acc = 0LL;
            for (uint32_t i = 0U; i < cnt; ++i) {
                acc += (int64_t)p_t[i] * (int64_t)w.values[(size_t)picked_t[i] * dim + d];
            }
            int32_t rh = kv_clamp_i64_act(kv_round_shift(acc, 15U));
            sum = h == 0U ? rh : kv_clamp_i64_act((int64_t)sum + (int64_t)rh);
        }
        int32_t rv = cnt > 0U ? sum : 0;
        r[d] = rv;
        if (cnt > 0U) {
            int64_t add = kv_round_shift((int64_t)kw.o_gain[d] * (int64_t)rv, 12U);
            s_x[d] = kv_clamp_i64_act((int64_t)s_x[d] + add);
        }
    }
    __syncthreads();

    // Remember every head's key for the next step.
    for (uint32_t d = tid; d < kd; d += bdim) {
        w.pending[d] = c_out[d];
    }
    ms.has_prev = true;
    ms.reset_votes = false;
    __syncthreads();
}

// One backward step, in reverse step order. `s_dx` is the gradient at the residual after
// the read. When `trunk` is set (`kv_on & 8`, claude-467) the query and key gradient is added
// to it through the read's RMSNorm, so on return it is the gradient at the trunk output
// (`kv_backward_step` with `grad.trunk`); otherwise it is read, never changed.
__device__ void block_kv_read_backward(
    int32_t* s_dx,
    bool trunk,
    const KvWeights& kw,
    int64_t* g_kv,
    const KvSeqWs& w,
    uint32_t t,
    bool copy,
    __int128* s_dot128,
    uint64_t* s_inv_tmp,
    __int128* s_dot_d3_tmp,
    uint32_t dim,
    uint32_t stages
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    size_t lin_sz = (size_t)(stages + 1U) * dim;
    int64_t* g_norm = g_kv;
    int64_t* g_wq = g_kv + dim;
    int64_t* g_wk = g_wq + lin_sz;
    int64_t* g_wv = g_wk + lin_sz;
    int64_t* g_o = g_wv + lin_sz;
    // Head `h`'s gate gradient is `g_copy_w + h * (dim + 1)`: `w[dim]` then `b[1]` (claude-474).
    int64_t* g_copy_w = g_o + dim;

    size_t so = (size_t)t * w.step_stride;
    int32_t* x_trunk = w.x_trunk + so;
    int32_t* q_out = w.q_out + so;
    const int32_t* n = w.n + so;
    int32_t* q_zmid = w.q_zmid + so;
    int32_t* c_out = w.c_out + so;
    int32_t* c_zmid = w.c_zmid + so;
    int32_t* u_out = w.u_out + so;
    int32_t* u_zmid = w.u_zmid + so;
    const int32_t* r = w.r + so;
    uint32_t H = w.heads;
    uint32_t kd = KV_KEY_DIM * H;
    uint32_t cnt = (uint32_t)w.nsel[(size_t)t * H];

    // Query gradient accumulates in `dq_full` (head `h` in coordinates `64h .. 64h + 64`).
    for (uint32_t d = tid; d < dim; d += bdim) {
        w.dq_full[d] = 0;
    }
    __syncthreads();

    if (cnt > 0U) {
        for (uint32_t d = tid; d < dim; d += bdim) {
            int64_t dxv = (int64_t)s_dx[d];
            atomic_add_i64(&g_o[d], kv_round_shift(dxv * (int64_t)r[d], 12U));
            w.dr[d] = kv_clamp_i64_act(kv_round_shift(dxv * (int64_t)kw.o_gain[d], 12U));
        }
        __syncthreads();
        // `r` is the clamped sum of the heads' reads, so every head gets the same `dr`
        // (`kv_backward_step`, claude-474).
        for (uint32_t h = 0U; h < H; ++h) {
            size_t th = (size_t)t * H + h;
            const int32_t* picked_t = w.picked + th * KV_TOP_K;
            const int32_t* p_t = w.p + th * KV_TOP_K;
            uint32_t support = (uint32_t)w.support[th];
            if (tid == 0U) {
                int64_t dp[KV_TOP_K];
                int64_t sum = 0LL;
                // A cursor step votes with its cursor, so its picks get no copy gradient.
                bool copy_dp = copy && w.cur_n[th] == 0;
                for (uint32_t i = 0U; i < support; ++i) {
                    const int32_t* u = w.values + (size_t)picked_t[i] * dim;
                    int64_t acc = 0LL;
                    for (uint32_t d = 0U; d < dim; ++d) {
                        acc += (int64_t)w.dr[d] * (int64_t)u[d];
                    }
                    dp[i] = kv_round_shift(acc, 15U) + (copy_dp ? w.dpc[th * KV_TOP_K + i] : 0LL);
                    sum += dp[i];
                }
                int64_t mean = kv_floor_div_small(sum, (uint64_t)support);
                for (uint32_t i = 0U; i < (uint32_t)KV_TOP_K; ++i) {
                    w.dz[i] = i < support ? (dp[i] - mean) : 0LL;
                }
            }
            __syncthreads();
            const int32_t* q_h = q_out + (size_t)h * KV_KEY_DIM;
            for (uint32_t d = tid; d < KV_KEY_DIM; d += bdim) {
                int64_t dq = 0LL;
                for (uint32_t i = 0U; i < support; ++i) {
                    int64_t dz = w.dz[i];
                    uint32_t e = (uint32_t)picked_t[i];
                    int64_t key_d = (int64_t)w.keys[(size_t)e * kd + (size_t)h * KV_KEY_DIM + d];
                    uint32_t key_step = (uint32_t)w.entry_step[e] - 1U;
                    dq += kv_round_shift(dz * key_d, KV_SCORE_SHIFT);
                    w.dc[(size_t)key_step * kd + (size_t)h * KV_KEY_DIM + d] += kv_round_shift(dz * (int64_t)q_h[d], KV_SCORE_SHIFT);
                }
                w.dq_full[h * KV_KEY_DIM + d] = kv_clamp_i64_act(dq);
            }
            for (uint32_t d = tid; d < dim; d += bdim) {
                int64_t drv = (int64_t)w.dr[d];
                for (uint32_t i = 0U; i < cnt; ++i) {
                    int64_t pi = (int64_t)p_t[i];
                    if (pi == 0LL) continue;
                    uint32_t val_step = (uint32_t)w.entry_step[(uint32_t)picked_t[i]];
                    w.du[(size_t)val_step * dim + d] += kv_round_shift(pi * drv, 15U);
                }
            }
            __syncthreads();
        }
    }

    // Each head's copy gate (claude-459, per head claude-474): passed through where its clamp
    // is linear (`0 <= pre <= 32768 / heads`); like the read's other parameters it stops at `n`.
    if (copy) {
        int64_t gmax = H == 4U ? (KV_ONE_Q15 >> 2) : KV_ONE_Q15;
        for (uint32_t h = 0U; h < H; ++h) {
            size_t th = (size_t)t * H + h;
            int64_t dg = w.dg[th];
            int64_t pre = w.g_pre[th];
            int64_t* gw = g_copy_w + (size_t)h * (dim + 1U);
            if (dg != 0LL && pre >= 0LL && pre <= gmax) {
                for (uint32_t d = tid; d < dim; d += bdim) {
                    atomic_add_i64(&gw[d], kv_round_shift(dg * (int64_t)n[d], KV_GATE_SHIFT));
                }
                if (tid == 0U) {
                    atomic_add_i64(&gw[dim], 2LL * dg);
                }
            }
        }
        __syncthreads();
    }

    // This step's projections are complete: every read that used them came later.
    for (uint32_t d = tid; d < dim; d += bdim) {
        w.dc_full[d] = d < kd ? kv_clamp_i64_act(w.dc[(size_t)t * kd + d]) : 0;
        w.du_full[d] = kv_clamp_i64_act(w.du[(size_t)t * dim + d]);
    }
    __syncthreads();
    block_bfy_linear_backward(q_out, q_zmid, w.dq_full, kw.wq, g_wq, dim, stages);
    __syncthreads();
    block_bfy_linear_backward(c_out, c_zmid, w.dc_full, kw.wk, g_wk, dim, stages);
    __syncthreads();
    block_bfy_linear_backward(u_out, u_zmid, w.du_full, kw.wv, g_wv, dim, stages);
    __syncthreads();
    for (uint32_t d = tid; d < dim; d += bdim) {
        w.dq_full[d] = kv_clamp_i64_act((int64_t)w.dq_full[d] + (int64_t)w.dc_full[d]);
    }
    __syncthreads();
    uint64_t rms = (uint64_t)w.rms[t];
    block_rmsnorm_backward_fast(x_trunk, kw.norm, rms, w.dq_full, w.dx_junk, g_norm, s_dot128, s_inv_tmp, s_dot_d3_tmp, dim);
    __syncthreads();
    if (trunk) {
        for (uint32_t d = tid; d < dim; d += bdim) {
            s_dx[d] = kv_clamp_i64_act((int64_t)s_dx[d] + (int64_t)w.dx_junk[d]);
        }
        __syncthreads();
    }
}


// ---------------------------------------------------------------------------
// Kernel 1: Exact Carry-Preserving Reversible-Checkpointed `UORBFY04` Fwd+Bwd
// Static shared memory: `45.5 KB <= 48 KB` at `MAX_DIM = 1024`.
// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// In-trunk causal integer sparsemax attention (claude-485), mirroring `butterfly_attn.rs`.
//
// Per stream, every attention block keeps a ring of entries (`k_hat[256]` then `v[256]`)
// addressed by absolute step `s & ring_mask`. The training ring holds at least
// `ATTN_WINDOW + max_seq` entries, so the backward still finds every pick of every step of
// the window. Per step and head the forward stores its picks (absolute steps, scores, weights,
// count); the backward recomputes everything else from the step's pre-attention input.
// ---------------------------------------------------------------------------
#define ATTN_HEADS 4U
#define ATTN_HD 64U
#define ATTN_WIDTH 256U
#define ATTN_WINDOW 512U
#define ATTN_ENTRY 512U
#define ATTN_PICK_HEAD 25U
#define ATTN_PICK_STEP (ATTN_HEADS * ATTN_PICK_HEAD)
#define ATTN_SCR64 80U

__host__ __device__ __forceinline__ size_t attn_block_len(size_t dim, size_t stages) {
    return 2 * dim + 4 * (stages + 1) * dim + 2 * (size_t)ATTN_WIDTH;
}

__host__ __device__ __forceinline__ size_t attn_scr32_len(size_t dim) {
    return 18 * dim + 4 * (size_t)ATTN_WIDTH + (size_t)ATTN_HEADS * ATTN_WINDOW + ATTN_PICK_STEP;
}

// Persistent per-stream state: `[next_step, bos_step]`, then each block's ring of `2^ring_bits` entries.
__host__ __device__ __forceinline__ size_t attn_state_len(size_t n_blocks, uint32_t ring_bits) {
    return 2 + (n_blocks << ring_bits) * (size_t)ATTN_ENTRY;
}

// Per-call training workspace: the scratch, then `picks[block][step][ATTN_PICK_STEP]`.
__host__ __device__ __forceinline__ size_t attn_ws32_len(size_t dim, size_t n_blocks, size_t max_seq) {
    return attn_scr32_len(dim) + n_blocks * max_seq * (size_t)ATTN_PICK_STEP;
}

// Per-call training workspace: the scratch, then `dk[block][step][256]`, then `dv` alike.
__host__ __device__ __forceinline__ size_t attn_ws64_len(size_t n_blocks, size_t max_seq) {
    return (size_t)ATTN_SCR64 + 2 * n_blocks * max_seq * (size_t)ATTN_WIDTH;
}

struct AttnW {
    const int16_t* norm; const int16_t* wq; const int16_t* wk; const int16_t* wv; const int16_t* wo;
    const int16_t* gq; const int16_t* gk; const int16_t* g;
};

struct AttnG {
    int64_t* norm; int64_t* wq; int64_t* wk; int64_t* wv; int64_t* wo;
    int64_t* gq; int64_t* gk; int64_t* g;
};

// Block `i` of the stack: `norm[dim]`, `wq`, `wk`, `wv`, `wo` (each `b_in`, `diag`, `b_out`),
// `gq[256]`, `gk[256]`, `g[dim]` — the order of `pack`, `pack_grad` and the CPU AdamW step.
__device__ __forceinline__ AttnW attn_weights(const int16_t* base, uint32_t dim, uint32_t stages) {
    size_t lin = (size_t)(stages + 1U) * dim;
    AttnW w;
    w.norm = base;
    w.wq = base + dim;
    w.wk = w.wq + lin;
    w.wv = w.wk + lin;
    w.wo = w.wv + lin;
    w.gq = w.wo + lin;
    w.gk = w.gq + ATTN_WIDTH;
    w.g = w.gk + ATTN_WIDTH;
    return w;
}

__device__ __forceinline__ AttnG attn_grads(int64_t* base, uint32_t dim, uint32_t stages) {
    size_t lin = (size_t)(stages + 1U) * dim;
    AttnG g;
    g.norm = base;
    g.wq = base + dim;
    g.wk = g.wq + lin;
    g.wv = g.wk + lin;
    g.wo = g.wv + lin;
    g.gq = g.wo + lin;
    g.gk = g.gq + ATTN_WIDTH;
    g.g = g.gk + ATTN_WIDTH;
    return g;
}

// Per-stream scratch (global): one step's caches, shared by every block of the stack.
struct AttnScr {
    int32_t* xin; int32_t* n; int32_t* qo; int32_t* qz; int32_t* ko; int32_t* kz; int32_t* vo; int32_t* vz;
    int32_t* o; int32_t* ro; int32_t* rz; int32_t* dy; int32_t* dr; int32_t* dkf; int32_t* dvf; int32_t* dqf;
    int32_t* dn; int32_t* dxa; int32_t* qhat; int32_t* khat; int32_t* dkh; int32_t* dqh; int32_t* scores;
    int32_t* picks;
    int64_t* s64; // [0] rms, [1..5) q_rms, [5..9) k_rms, [16..48) dp, [48..80) dz
};

__device__ __forceinline__ AttnScr attn_scr(int32_t* b32, int64_t* b64, uint32_t dim) {
    AttnScr s;
    int32_t* p = b32;
    s.xin = p; p += dim; s.n = p; p += dim; s.qo = p; p += dim; s.qz = p; p += dim;
    s.ko = p; p += dim; s.kz = p; p += dim; s.vo = p; p += dim; s.vz = p; p += dim;
    s.o = p; p += dim; s.ro = p; p += dim; s.rz = p; p += dim; s.dy = p; p += dim;
    s.dr = p; p += dim; s.dkf = p; p += dim; s.dvf = p; p += dim; s.dqf = p; p += dim;
    s.dn = p; p += dim; s.dxa = p; p += dim;
    s.qhat = p; p += ATTN_WIDTH; s.khat = p; p += ATTN_WIDTH; s.dkh = p; p += ATTN_WIDTH; s.dqh = p; p += ATTN_WIDTH;
    s.scores = p; p += ATTN_HEADS * ATTN_WINDOW;
    s.picks = p;
    s.s64 = b64;
    return s;
}

// `kv_sparsemax` over `cnt <= 8` scores sorted descending.
__device__ __forceinline__ void attn_sparsemax_dev(const int32_t* z, uint32_t cnt, int32_t* p) {
    if (cnt == 0U) return;
    uint32_t support = 1U;
    int64_t support_sum = (int64_t)z[0];
    int64_t running = 0LL;
    for (uint32_t i = 0U; i < cnt; ++i) {
        int64_t k = (int64_t)(i + 1U);
        running += (int64_t)z[i];
        if (KV_ONE_Q15 + k * (int64_t)z[i] > running) {
            support = i + 1U;
            support_sum = running;
        }
    }
    int64_t tau = kv_floor_div_small(support_sum - KV_ONE_Q15, (uint64_t)support);
    for (uint32_t i = 0U; i < cnt; ++i) {
        int64_t v = (int64_t)z[i] - tau;
        p[i] = v > 0LL ? (int32_t)v : 0;
    }
}

// Forward of one step at absolute step `cur` on the shared trunk state `x` (in place).
// `picks_in == nullptr`: the training/serving forward — write the ring entry of `cur`, score
// the entries `lo_step ..= cur`, keep the top 8 per head (ties to the older entry) and store
// the picks at `picks_out`. Otherwise the backward's recompute: the picks are read, the ring
// is left alone. Either way the step's caches stay in `sc` for `block_attn_backward`.
__device__ void block_attn_forward(
    int32_t* x,
    AttnW w,
    int32_t* ring,
    uint32_t ring_mask,
    uint32_t cur,
    uint32_t lo_step,
    const int32_t* picks_in,
    int32_t* picks_out,
    AttnScr sc,
    unsigned __int128* s_red128,
    uint64_t* s_rms_tmp,
    uint64_t* s_inv_tmp,
    uint32_t dim,
    uint32_t stages
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    for (uint32_t d = tid; d < dim; d += bdim) {
        sc.xin[d] = x[d];
    }
    __syncthreads();
    uint64_t rms = block_rmsnorm_forward_fast(sc.xin, w.norm, sc.n, s_red128, s_rms_tmp, s_inv_tmp, dim, stages);
    block_bfy_linear_forward(sc.n, sc.qo, sc.qz, w.wq, dim, stages);
    block_bfy_linear_forward(sc.n, sc.ko, sc.kz, w.wk, dim, stages);
    block_bfy_linear_forward(sc.n, sc.vo, sc.vz, w.wv, dim, stages);
    uint64_t qr[ATTN_HEADS];
    uint64_t kr[ATTN_HEADS];
    for (uint32_t h = 0U; h < ATTN_HEADS; ++h) {
        size_t o = (size_t)h * ATTN_HD;
        qr[h] = block_rmsnorm_forward_fast(sc.qo + o, w.gq + o, sc.qhat + o, s_red128, s_rms_tmp, s_inv_tmp, ATTN_HD, 6U);
        kr[h] = block_rmsnorm_forward_fast(sc.ko + o, w.gk + o, sc.khat + o, s_red128, s_rms_tmp, s_inv_tmp, ATTN_HD, 6U);
    }
    if (tid == 0U) {
        sc.s64[0] = (int64_t)rms;
        for (uint32_t h = 0U; h < ATTN_HEADS; ++h) {
            sc.s64[1U + h] = (int64_t)qr[h];
            sc.s64[5U + h] = (int64_t)kr[h];
        }
    }
    const int32_t* picks = picks_in;
    if (picks_in == nullptr) {
        // The entry goes in before the query scores, so step `cur` can read itself.
        int32_t* ent = ring + (size_t)(cur & ring_mask) * ATTN_ENTRY;
        for (uint32_t d = tid; d < ATTN_WIDTH; d += bdim) {
            ent[d] = sc.khat[d];
            ent[ATTN_WIDTH + d] = sc.vo[d];
        }
        __syncthreads();
        uint32_t n = cur - lo_step + 1U;
        for (uint32_t idx = tid; idx < ATTN_HEADS * ATTN_WINDOW; idx += bdim) {
            uint32_t h = idx >> 9;
            uint32_t e = idx & (ATTN_WINDOW - 1U);
            if (e < n) {
                const int32_t* k = ring + (size_t)((lo_step + e) & ring_mask) * ATTN_ENTRY + (size_t)h * ATTN_HD;
                const int32_t* q = sc.qhat + (size_t)h * ATTN_HD;
                int64_t acc = 0LL;
                for (uint32_t d = 0U; d < ATTN_HD; ++d) {
                    acc += (int64_t)q[d] * (int64_t)k[d];
                }
                int64_t s = kv_round_shift(acc, KV_SCORE_SHIFT);
                if (s > 2147483647LL) s = 2147483647LL;
                if (s < (-2147483647LL - 1LL)) s = (-2147483647LL - 1LL);
                sc.scores[idx] = (int32_t)s;
            }
        }
        __syncthreads();
        if (tid < ATTN_HEADS) {
            uint32_t h = tid;
            int32_t ti[KV_TOP_K];
            int32_t ts[KV_TOP_K];
            uint32_t cnt = 0U;
            for (uint32_t e = 0U; e < n; ++e) {
                int32_t s = sc.scores[h * ATTN_WINDOW + e];
                // Insert after every pick with score >= s (the older entry wins a tie).
                uint32_t pos = cnt;
                for (uint32_t i = 0U; i < cnt; ++i) {
                    if (ts[i] < s) {
                        pos = i;
                        break;
                    }
                }
                if (pos < (uint32_t)KV_TOP_K) {
                    uint32_t last = cnt < (uint32_t)KV_TOP_K ? cnt : (uint32_t)KV_TOP_K - 1U;
                    for (uint32_t i = last; i > pos; --i) {
                        ti[i] = ti[i - 1U];
                        ts[i] = ts[i - 1U];
                    }
                    ti[pos] = (int32_t)e;
                    ts[pos] = s;
                    if (cnt < (uint32_t)KV_TOP_K) ++cnt;
                }
            }
            int32_t* ph = picks_out + (size_t)h * ATTN_PICK_HEAD;
            int32_t pw[KV_TOP_K];
            attn_sparsemax_dev(ts, cnt, pw);
            for (uint32_t i = 0U; i < (uint32_t)KV_TOP_K; ++i) {
                bool live = i < cnt;
                ph[i] = live ? (int32_t)(lo_step + (uint32_t)ti[i]) : -1;
                ph[KV_TOP_K + i] = live ? ts[i] : 0;
                ph[2 * KV_TOP_K + i] = live ? pw[i] : 0;
            }
            ph[3 * KV_TOP_K] = (int32_t)cnt;
        }
        __syncthreads();
        picks = picks_out;
    }
    for (uint32_t d = tid; d < dim; d += bdim) {
        if (d >= ATTN_WIDTH) {
            sc.o[d] = 0;
            continue;
        }
        uint32_t h = d >> 6;
        const int32_t* ph = picks + (size_t)h * ATTN_PICK_HEAD;
        uint32_t cnt = (uint32_t)ph[3 * KV_TOP_K];
        int64_t acc = 0LL;
        for (uint32_t i = 0U; i < cnt; ++i) {
            const int32_t* ent = ring + (size_t)((uint32_t)ph[i] & ring_mask) * ATTN_ENTRY;
            acc += (int64_t)ph[2 * KV_TOP_K + i] * (int64_t)ent[ATTN_WIDTH + d];
        }
        sc.o[d] = clamp_act64(kv_round_shift(acc, 15U));
    }
    __syncthreads();
    block_bfy_linear_forward(sc.o, sc.ro, sc.rz, w.wo, dim, stages);
    for (uint32_t d = tid; d < dim; d += bdim) {
        int64_t add = kv_round_shift((int64_t)w.g[d] * (int64_t)sc.ro[d], 12U);
        x[d] = clamp_act64((int64_t)x[d] + add);
    }
    __syncthreads();
}

// Backward of one step, right after `block_attn_forward(.., picks_in = this step's picks)`
// recomputed the caches. `dx` is the gradient at the sublayer's output and becomes the
// gradient at its input. `dk_acc`/`dv_acc` are `[window step][256]` i64 accumulators of this
// block: picks of earlier windows (`step < ws_start`) are constants.
__device__ void block_attn_backward(
    int32_t* dx,
    AttnW w,
    AttnG gw,
    const int32_t* ring,
    uint32_t ring_mask,
    uint32_t cur,
    uint32_t ws_start,
    const int32_t* picks,
    int64_t* dk_acc,
    int64_t* dv_acc,
    AttnScr sc,
    __int128* s_dot128,
    uint64_t* s_inv_tmp,
    __int128* s_dot_d3,
    uint32_t dim,
    uint32_t stages
) {
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    for (uint32_t d = tid; d < dim; d += bdim) {
        int32_t dy = dx[d];
        sc.dy[d] = dy;
        atomic_add_i64(&gw.g[d], kv_round_shift((int64_t)dy * (int64_t)sc.ro[d], 12U));
        sc.dr[d] = round_shift_q12((int64_t)dy * (int64_t)w.g[d]);
    }
    __syncthreads();
    // `sc.dr` becomes `d_o`.
    block_bfy_linear_backward(sc.ro, sc.rz, sc.dr, w.wo, gw.wo, dim, stages);
    __syncthreads();

    for (uint32_t idx = tid; idx < ATTN_HEADS * KV_TOP_K; idx += bdim) {
        uint32_t h = idx >> 3;
        uint32_t i = idx & 7U;
        const int32_t* ph = picks + (size_t)h * ATTN_PICK_HEAD;
        int64_t r = 0LL;
        if (i < (uint32_t)ph[3 * KV_TOP_K]) {
            const int32_t* v = ring + (size_t)((uint32_t)ph[i] & ring_mask) * ATTN_ENTRY + ATTN_WIDTH + (size_t)h * ATTN_HD;
            const int32_t* doh = sc.dr + (size_t)h * ATTN_HD;
            int64_t acc = 0LL;
            for (uint32_t d = 0U; d < ATTN_HD; ++d) {
                acc += (int64_t)doh[d] * (int64_t)v[d];
            }
            r = kv_round_shift(acc, 15U);
        }
        sc.s64[16U + idx] = r;
    }
    for (uint32_t idx = tid; idx < ATTN_WIDTH; idx += bdim) {
        const int32_t* ph = picks + (size_t)(idx >> 6) * ATTN_PICK_HEAD;
        uint32_t cnt = (uint32_t)ph[3 * KV_TOP_K];
        int64_t dov = (int64_t)sc.dr[idx];
        for (uint32_t i = 0U; i < cnt; ++i) {
            int32_t pi = ph[2 * KV_TOP_K + i];
            uint32_t st = (uint32_t)ph[i];
            if (pi == 0 || st < ws_start) continue;
            dv_acc[(size_t)(st - ws_start) * ATTN_WIDTH + idx] += kv_round_shift((int64_t)pi * dov, 15U);
        }
    }
    __syncthreads();

    // Exact sparsemax backward: `dz_i = dp_i - floor(sum_S dp / |S|)` on the support.
    if (tid < ATTN_HEADS) {
        uint32_t h = tid;
        const int32_t* ph = picks + (size_t)h * ATTN_PICK_HEAD;
        uint32_t cnt = (uint32_t)ph[3 * KV_TOP_K];
        int64_t sum = 0LL;
        uint32_t ns = 0U;
        for (uint32_t i = 0U; i < cnt; ++i) {
            if (ph[2 * KV_TOP_K + i] > 0) {
                sum += sc.s64[16U + h * 8U + i];
                ++ns;
            }
        }
        int64_t mean = ns > 0U ? kv_floor_div_small(sum, (uint64_t)ns) : 0LL;
        for (uint32_t i = 0U; i < (uint32_t)KV_TOP_K; ++i) {
            int64_t dz = 0LL;
            if (i < cnt && ph[2 * KV_TOP_K + i] > 0) {
                dz = sc.s64[16U + h * 8U + i] - mean;
            }
            sc.s64[48U + h * 8U + i] = dz;
        }
    }
    __syncthreads();

    for (uint32_t idx = tid; idx < ATTN_WIDTH; idx += bdim) {
        uint32_t h = idx >> 6;
        const int32_t* ph = picks + (size_t)h * ATTN_PICK_HEAD;
        uint32_t cnt = (uint32_t)ph[3 * KV_TOP_K];
        int64_t qh = (int64_t)sc.qhat[idx];
        int64_t aq = 0LL;
        for (uint32_t i = 0U; i < cnt; ++i) {
            int64_t dz = sc.s64[48U + h * 8U + i];
            if (dz == 0LL) continue;
            uint32_t st = (uint32_t)ph[i];
            int64_t k = (int64_t)ring[(size_t)(st & ring_mask) * ATTN_ENTRY + idx];
            aq += kv_round_shift(dz * k, KV_SCORE_SHIFT);
            if (st >= ws_start) {
                dk_acc[(size_t)(st - ws_start) * ATTN_WIDTH + idx] += kv_round_shift(dz * qh, KV_SCORE_SHIFT);
            }
        }
        sc.dqh[idx] = clamp_act64(aq);
    }
    __syncthreads();

    // This step's own entry is complete: every query that read it came at this step or later.
    size_t own = (size_t)(cur - ws_start) * ATTN_WIDTH;
    for (uint32_t d = tid; d < dim; d += bdim) {
        if (d < ATTN_WIDTH) {
            sc.dkh[d] = clamp_act64(dk_acc[own + d]);
            sc.dvf[d] = clamp_act64(dv_acc[own + d]);
        } else {
            sc.dkf[d] = 0;
            sc.dvf[d] = 0;
            sc.dqf[d] = 0;
        }
    }
    __syncthreads();
    for (uint32_t h = 0U; h < ATTN_HEADS; ++h) {
        size_t o = (size_t)h * ATTN_HD;
        block_rmsnorm_backward_fast(sc.ko + o, w.gk + o, (uint64_t)sc.s64[5U + h], sc.dkh + o, sc.dkf + o, gw.gk + o,
                                    s_dot128, s_inv_tmp, s_dot_d3, ATTN_HD);
        block_rmsnorm_backward_fast(sc.qo + o, w.gq + o, (uint64_t)sc.s64[1U + h], sc.dqh + o, sc.dqf + o, gw.gq + o,
                                    s_dot128, s_inv_tmp, s_dot_d3, ATTN_HD);
    }
    __syncthreads();
    block_bfy_linear_backward(sc.ko, sc.kz, sc.dkf, w.wk, gw.wk, dim, stages);
    __syncthreads();
    block_bfy_linear_backward(sc.vo, sc.vz, sc.dvf, w.wv, gw.wv, dim, stages);
    __syncthreads();
    block_bfy_linear_backward(sc.qo, sc.qz, sc.dqf, w.wq, gw.wq, dim, stages);
    __syncthreads();
    for (uint32_t d = tid; d < dim; d += bdim) {
        sc.dn[d] = clamp_act64((int64_t)sc.dqf[d] + (int64_t)sc.dkf[d] + (int64_t)sc.dvf[d]);
    }
    __syncthreads();
    block_rmsnorm_backward_fast(sc.xin, w.norm, (uint64_t)sc.s64[0], sc.dn, sc.dxa, gw.norm, s_dot128, s_inv_tmp, s_dot_d3, dim);
    for (uint32_t d = tid; d < dim; d += bdim) {
        dx[d] = clamp_act64((int64_t)sc.dy[d] + (int64_t)sc.dxa[d]);
    }
    __syncthreads();
}

// ---------------------------------------------------------------------------
// E14 (claude-513): the layer-pipelined block pair. With `pair_on`, sequence `s` runs on blocks
// `2s` (role A: embedding and layers [0, layers/2)) and `2s+1` (role B: layers [layers/2, layers),
// the read, the heads and the loss). The only value that crosses the split inside a position is
// the trunk vector (`s_x` forward, `s_dx` backward); it travels through one global slot per
// position and direction, published by a monotone counter. Every reduction stays an integer
// atomic and every layer runs the same instructions on the same inputs as in the one-block
// kernel, so the weights, the gradients and the loss are bit-identical to it.
// ---------------------------------------------------------------------------
#define PAIR_CTL_WORDS 32U          // per pair: [0] forward count, [16] backward count
#define PAIR_TIMEOUT_NS 120000000000ULL   // a wait longer than this is a deadlock (not co-resident)

__device__ __forceinline__ uint32_t pair_ld_acquire(const uint32_t* p) {
    uint32_t v;
    asm volatile("ld.acquire.gpu.global.u32 %0, [%1];" : "=r"(v) : "l"(p) : "memory");
    return v;
}

__device__ __forceinline__ void pair_st_release(uint32_t* p, uint32_t v) {
    asm volatile("st.release.gpu.global.u32 [%0], %1;" : : "l"(p), "r"(v) : "memory");
}

__device__ __forceinline__ uint64_t pair_globaltimer() {
    uint64_t t;
    asm volatile("mov.u64 %0, %%globaltimer;" : "=l"(t));
    return t;
}

// Block-wide: thread 0 spins until `*flag >= need`; every thread returns whether the pair is
// still healthy (false once any wait in the launch has timed out, `err` word 0 of `pair_ctl`).
__device__ __forceinline__ bool pair_wait_ge(const uint32_t* flag, uint32_t need, uint32_t* err, uint32_t tid) {
    __shared__ uint32_t s_pair_ok;
    if (tid == 0U) {
        uint64_t t0 = 0ULL;
        uint32_t ok = 1U;
        while (pair_ld_acquire(flag) < need) {
            if (pair_ld_acquire(err) != 0U) {
                ok = 0U;
                break;
            }
            uint64_t now = pair_globaltimer();
            if (t0 == 0ULL) {
                t0 = now;
            } else if (now - t0 > PAIR_TIMEOUT_NS) {
                atomicCAS(err, 0U, 1U);
                ok = 0U;
                break;
            }
            __nanosleep(64);
        }
        s_pair_ok = ok;
    }
    __syncthreads();
    return s_pair_ok != 0U;
}

// Block-wide: publishes `count` on `flag` once every thread's stores before the call are visible.
__device__ __forceinline__ void pair_publish(uint32_t* flag, uint32_t count, uint32_t tid) {
    __threadfence();
    __syncthreads();
    if (tid == 0U) {
        pair_st_release(flag, count);
    }
}

extern "C" __global__ void bfy_v4_batch_fwd_bwd_kernel(
    const int16_t* __restrict__ weights,
    const uint16_t* __restrict__ vocab_perm,
    const uint16_t* __restrict__ batch_tokens,   // [batch_size * stride_tok]
    const uint8_t* __restrict__ batch_mask,      // [batch_size * stride_tok]
    const uint32_t* __restrict__ batch_lens,     // [batch_size]
    uint32_t stride_tok,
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
    uint32_t sft_eos_shift,
    uint32_t carry_band_nibbles,
    int32_t* __restrict__ act_workspace,         // [batch_size * (3*layers + 3) * max_seq_len * dim]
    int32_t* __restrict__ carry_state,           // [batch_size * layers * dim] (in/out persistent!)
    int32_t* __restrict__ shift_state,           // [batch_size * layers * 7 * dim] (in/out persistent!)
    int32_t* __restrict__ dh_carry_ws,           // [batch_size * layers * dim] (backward scratch)
    int32_t* __restrict__ dshift_ws,             // [batch_size * layers * 7 * dim] (backward scratch)
    uint32_t max_seq_len,
    int64_t* __restrict__ grads,                 // same flat length as `weights`
    uint64_t* __restrict__ out_seq_loss,         // [batch_size]
    uint64_t* __restrict__ out_seq_sup,          // [batch_size]
    uint32_t kv_on,                              // 1 = the read (claude-457); bits 2, 4, 8, 16: copy, advance, trunk, 4 heads
    uint64_t kv_off,                             // offset of the read in `weights` and `grads`
    int32_t* __restrict__ kv_ws32,               // [batch_size * kv_ws32_len(max_seq_len, dim, 1)]
    int64_t* __restrict__ kv_ws64,               // [batch_size * kv_ws64_len(max_seq_len, dim, 1)]
    uint32_t attn_mask,                          // bit l: trunk layer l carries attention (claude-485)
    uint64_t attn_off,                           // offset of the attention stack in `weights` and `grads`
    uint32_t attn_ring_bits,                     // log2 of each ring, >= log2(ATTN_WINDOW + max_seq_len)
    int32_t* __restrict__ attn_state,            // [batch_size * attn_state_len] (in/out persistent!)
    int32_t* __restrict__ attn_ws32,             // [batch_size * attn_ws32_len]; 2x with `pair_on`
    int64_t* __restrict__ attn_ws64,             // [batch_size * attn_ws64_len]; 2x with `pair_on`
    uint32_t pair_on,                            // 1 = E14: a block pair per sequence (grid = 2 * batch_size)
    int32_t* __restrict__ pair_hand,             // [batch_size * 2 * max_seq_len * dim]: forward, then backward slots
    uint32_t* __restrict__ pair_ctl              // [PAIR_CTL_WORDS * (1 + batch_size)]: word 0 = error, then per pair
) {
    const bool paired = pair_on != 0U;
    const uint32_t b_idx = paired ? (blockIdx.x >> 1) : blockIdx.x;
    // Role A (0): the embedding and layers [0, split). Role B (1): layers [split, layers), the read,
    // the heads and the loss. The one-block kernel is both roles with split = 0 and layers = layers.
    const uint32_t pair_role = paired ? (blockIdx.x & 1U) : 0U;
    const uint32_t l_split = layers >> 1;
    const uint32_t l_lo = (paired && pair_role == 1U) ? l_split : 0U;
    const uint32_t l_hi = (paired && pair_role == 0U) ? l_split : layers;
    const bool run_embed = !paired || pair_role == 0U;
    const bool run_head = !paired || pair_role == 1U;
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    uint32_t tok_len = batch_lens[b_idx];
    if (tok_len < 2U) {
        if (tid == 0U && run_head) {
            out_seq_loss[b_idx] = 0ULL;
            out_seq_sup[b_idx] = 0ULL;
        }
        return;
    }
    uint32_t seq_len = tok_len - 1U;
    const uint16_t* toks = batch_tokens + (size_t)b_idx * stride_tok;
    const uint8_t* mask = batch_mask + (size_t)b_idx * stride_tok;

    size_t lin_sz = (size_t)(stages + 1U) * dim;
    const int16_t* embeddings = weights;
    const int16_t* readout_emb = embeddings + (size_t)HIER_VOCAB * dim;
    const int16_t* coarse_centroids = readout_emb + (size_t)HIER_VOCAB * dim;
    const int16_t* final_norm_q12 = coarse_centroids + (size_t)HIER_COARSE * dim;
    const int16_t* head_proj_c_w = final_norm_q12 + (size_t)dim;
    const int16_t* head_proj_f_w = head_proj_c_w + lin_sz;

    int64_t* g_embeddings = grads;
    int64_t* g_readout_emb = g_embeddings + (size_t)HIER_VOCAB * dim;
    int64_t* g_coarse = g_readout_emb + (size_t)HIER_VOCAB * dim;
    int64_t* g_final_norm = g_coarse + (size_t)HIER_COARSE * dim;
    int64_t* g_head_proj_c = g_final_norm + (size_t)dim;
    int64_t* g_head_proj_f = g_head_proj_c + lin_sz;

    size_t seq_act_stride = (size_t)(3U * layers + 3U) * max_seq_len * dim;
    int32_t* base_act = act_workspace + (size_t)b_idx * seq_act_stride;
    int32_t* saved_x_in = base_act;
    int32_t* saved_n1 = saved_x_in + (size_t)layers * max_seq_len * dim;
    int32_t* saved_h_prev = saved_n1 + (size_t)layers * max_seq_len * dim;
    int32_t* saved_x_pre = saved_h_prev + (size_t)layers * max_seq_len * dim;
    int32_t* saved_dh_coarse = saved_x_pre + (size_t)max_seq_len * dim;
    int32_t* saved_dh_fine = saved_dh_coarse + (size_t)max_seq_len * dim;

    int32_t* carry_gl = carry_state + (size_t)b_idx * layers * dim;
    int32_t* init_shift_gl = shift_state + (size_t)b_idx * layers * (size_t)SHIFT_HIST_LEN_V4 * dim;
    int32_t* dh_carry_gl = dh_carry_ws + (size_t)b_idx * layers * dim;
    int32_t* dshift_gl = dshift_ws + (size_t)b_idx * layers * (size_t)SHIFT_HIST_LEN_V4 * dim;

    // The in-context read (claude-457): per-sequence workspace, weights and grads. `kv_on & 16`
    // is the four-head read (claude-474).
    uint32_t kv_heads = (kv_on & 16U) != 0U ? 4U : 1U;
    KvSeqWs kvw_seq = kv_seq_ws(
        kv_ws32 + (size_t)b_idx * kv_ws32_len(max_seq_len, dim, 1U, kv_heads),
        kv_ws64 + (size_t)b_idx * kv_ws64_len(max_seq_len, dim, 1U, kv_heads),
        max_seq_len, dim, 1U, kv_heads);
    KvWeights kv_wt = kv_weights(weights + kv_off, dim, stages);
    int64_t* g_kv = grads + kv_off;
    bool kv_copy = (kv_on & 2U) != 0U;
    KvMemState kv_ms;
    kv_ms.n_entries = 0U;
    kv_ms.start = 0U;
    kv_ms.has_prev = false;
    kv_ms.advance = (kv_on & 4U) != 0U;
    kv_ms.reset_votes = true;
    if (kv_on != 0U && run_head) {
        size_t n64 = kv_ws64_len(max_seq_len, dim, 1U, kv_heads);
        for (size_t i = tid; i < n64; i += bdim) {
            kvw_seq.dc[i] = 0LL;
        }
        __syncthreads();
    }

    // Static shared memory: 10 * 4 KB (`40 KB`) + 4 KB `s_red128` + ~1.5 KB = `45.5 KB <= 48 KB`!
    __shared__ int32_t s_x[MAX_DIM];
    __shared__ int32_t s_dx[MAX_DIM];
    __shared__ alignas(8) int32_t s_work_pair[2 * MAX_DIM]; // doubles as `(s_buf1, s_buf2)` and `int64_t[1024]` for FWHT!
    __shared__ int32_t s_buf3[MAX_DIM];
    __shared__ int32_t s_buf4[MAX_DIM];
    __shared__ int32_t s_buf5[MAX_DIM];
    __shared__ int32_t s_buf6[MAX_DIM];
    __shared__ int32_t s_buf7[MAX_DIM];
    __shared__ int32_t s_buf8[MAX_DIM];
    __shared__ unsigned __int128 s_red128[256];             // 4 KB; also reused as `int32_t s_tmp_dy[MAX_DIM]` when idle!
    __shared__ int32_t s_scores64[HIER_COARSE];
    __shared__ int32_t s_dc[HIER_COARSE];
    __shared__ int32_t s_df[HIER_FINE];
    __shared__ int32_t s_pkm_sa[MAX_PKM_SUB_KEYS];
    __shared__ int32_t s_pkm_sb[MAX_PKM_SUB_KEYS];
    __shared__ uint32_t s_pkm_slots[PKM_TOP_K];
    __shared__ uint32_t s_pkm_sub_a[PKM_TOP_K];
    __shared__ uint32_t s_pkm_sub_b[PKM_TOP_K];
    __shared__ int32_t s_pkm_raw[PKM_TOP_K];
    __shared__ int32_t s_pkm_w[PKM_TOP_K];
    __shared__ uint64_t s_pkm_sum_pos;
    __shared__ int64_t s_pkm_dw[PKM_TOP_K];
    __shared__ int64_t s_pkm_dsc[PKM_TOP_K];
    __shared__ uint64_t s_rms_tmp;
    __shared__ uint64_t s_inv_tmp;
    __shared__ __int128 s_dot_d3_tmp;
    __shared__ uint64_t s_loss_c;
    __shared__ uint64_t s_loss_f;

    int32_t* s_buf1 = s_work_pair;
    int32_t* s_buf2 = s_work_pair + MAX_DIM;
    int32_t* s_tmp_dy = (int32_t*)s_red128;

    // The in-trunk attention (claude-485): persistent rings and `[next_step, bos_step]`, the
    // per-call scratch, picks and `dk`/`dv` accumulators of this stream. The window's first step
    // is `attn_ws_start`; the header is written back once the backward is done.
    uint32_t attn_nb = (uint32_t)__popc(attn_mask);
    uint32_t attn_ring_mask = (1U << attn_ring_bits) - 1U;
    size_t attn_blk = attn_block_len(dim, stages);
    int32_t* attn_hdr = attn_state + (size_t)b_idx * attn_state_len(attn_nb, attn_ring_bits);
    int32_t* attn_rings = attn_hdr + 2;
    size_t attn_ring_stride = ((size_t)1 << attn_ring_bits) * ATTN_ENTRY;
    // Each role of a pair has its own scratch, picks and `dk`/`dv` (index `2 * pair + role`); the
    // rings and the header stay per sequence, and a layer's ring belongs to the role that owns it.
    const size_t attn_ws_idx = paired ? ((size_t)b_idx * 2U + pair_role) : (size_t)b_idx;
    int32_t* attn_w32 = attn_ws32 + attn_ws_idx * attn_ws32_len(dim, attn_nb, max_seq_len);
    int64_t* attn_w64 = attn_ws64 + attn_ws_idx * attn_ws64_len(attn_nb, max_seq_len);
    AttnScr attn_sc = attn_scr(attn_w32, attn_w64, dim);
    int32_t* attn_picks = attn_w32 + attn_scr32_len(dim);
    int64_t* attn_dk = attn_w64 + ATTN_SCR64;
    int64_t* attn_dv = attn_dk + (size_t)attn_nb * max_seq_len * ATTN_WIDTH;
    uint32_t attn_ws_start = 0U;
    uint32_t attn_bos = 0U;
    if (attn_mask != 0U) {
        attn_ws_start = (uint32_t)attn_hdr[0];
        attn_bos = (uint32_t)attn_hdr[1];
        for (uint32_t ai = 0U; ai < attn_nb; ++ai) {
            int64_t* dk_b = attn_dk + (size_t)ai * max_seq_len * ATTN_WIDTH;
            int64_t* dv_b = attn_dv + (size_t)ai * max_seq_len * ATTN_WIDTH;
            for (size_t i = tid; i < (size_t)seq_len * ATTN_WIDTH; i += bdim) {
                dk_b[i] = 0LL;
                dv_b[i] = 0LL;
            }
        }
        __syncthreads();
    }

    uint64_t total_loss = 0ULL;
    uint64_t sup_count = 0ULL;
    uint32_t n_quats = dim >> 2;
    uint32_t total_head_shift = head_dot_shift(stages);
    int64_t half_head_i64 = 1LL << (total_head_shift - 1U);
    uint32_t eos_shift = (sft_eos_shift > 4U) ? 4U : sft_eos_shift;

    // The pair's handoff slots (one per position and direction, never reused within a launch) and
    // its two monotone counters; both are zero at launch (the host clears them).
    int32_t* hand_f = pair_hand + (size_t)b_idx * 2U * (size_t)max_seq_len * dim;
    int32_t* hand_b = hand_f + (size_t)max_seq_len * dim;
    uint32_t* pair_err = pair_ctl;
    uint32_t* flag_f = pair_ctl + (size_t)PAIR_CTL_WORDS * (1U + b_idx);
    uint32_t* flag_b = flag_f + 16;

    // -------------------- FORWARD PASS --------------------
    // Note: `init_shift_gl` is preserved untouched during forward & backward, and updated
    // to the exiting 7-tap `shift_state` at the very end of this kernel.
    bool cur_has_reset = false;
    uint32_t cur_last_reset = 0U;
    for (uint32_t t = 0U; t < seq_len; ++t) {
        if (reset_on_bos != 0U && toks[t] == 0U) {
            cur_has_reset = true;
            cur_last_reset = t;
            attn_bos = attn_ws_start + t;
            kv_ms.start = kv_ms.n_entries;
            kv_ms.has_prev = false;
            kv_ms.reset_votes = true;
            for (uint32_t l = l_lo; l < l_hi; ++l) {
                int32_t* carry_l = carry_gl + (size_t)l * dim;
                for (uint32_t d = tid; d < dim; d += bdim) {
                    carry_l[d] = 0;
                }
            }
            __syncthreads();
        }

        if (run_embed) {
            uint32_t inp_slot = (uint32_t)vocab_perm[(uint32_t)toks[t]];
            const int16_t* emb_row = embeddings + (size_t)inp_slot * dim;
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_x[d] = (int32_t)emb_row[d];
            }
            __syncthreads();
            block_fwht_inplace_q15(s_x, (int64_t*)s_work_pair, dim, stages);
        } else {
            // Role B: position `t` of the trunk vector after layer `l_split - 1`, from role A.
            if (!pair_wait_ge(flag_f, t + 1U, pair_err, tid)) return;
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_x[d] = __ldcg(&hand_f[(size_t)t * dim + d]);
            }
            __syncthreads();
        }

        for (uint32_t l = l_lo; l < l_hi; ++l) {
            LayerV4Offsets lo = compute_layer_v4_offsets(
                dim, stages, reglu_branches, pkm_heads, sub_keys, pkm_head_dim, pkm_key_dim, l
            );
            int32_t* x_in_slot = saved_x_in + ((size_t)l * max_seq_len + t) * dim;
            int32_t* n1_slot = saved_n1 + ((size_t)l * max_seq_len + t) * dim;
            int32_t* h_prev_slot = saved_h_prev + ((size_t)l * max_seq_len + t) * dim;
            int32_t* carry_l = carry_gl + (size_t)l * dim;
            const int32_t* init_sh_l = init_shift_gl + (size_t)l * (size_t)SHIFT_HIST_LEN_V4 * dim;
            for (uint32_t d = tid; d < dim; d += bdim) {
                x_in_slot[d] = s_x[d];
                h_prev_slot[d] = carry_l[d];
            }
            __syncthreads();

            // RMSNorm 1 -> `s_buf2` (`n1`), save into `saved_n1[l][t]`, then 8-tap shift-mix -> `s_buf1`.
            block_rmsnorm_forward_fast(s_x, weights + lo.norm1, s_buf2, s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);
            const int16_t* smw = weights + lo.shift_mix;
            for (uint32_t d = tid; d < dim; d += bdim) {
                int32_t n0 = s_buf2[d];
                n1_slot[d] = n0;
                int64_t acc = (int64_t)smw[d] * (int64_t)n0;
                for (uint32_t tap = 1U; tap < (uint32_t)SHIFT_MIX_TAPS_V4; ++tap) {
                    int32_t h_val = 0;
                    if (cur_has_reset) {
                        if (t >= cur_last_reset + tap) {
                            h_val = saved_n1[((size_t)l * max_seq_len + (t - tap)) * dim + d];
                        }
                    } else {
                        if (t >= tap) {
                            h_val = saved_n1[((size_t)l * max_seq_len + (t - tap)) * dim + d];
                        } else {
                            h_val = init_sh_l[(size_t)(tap - 1U - t) * dim + d];
                        }
                    }
                    acc += (int64_t)smw[(size_t)tap * dim + d] * (int64_t)h_val;
                }
                s_buf1[d] = round_shift_q15(acc);
            }
            __syncthreads();

            // Shared `attn_b_in` in-place on `s_buf1`, then 4 `DiagOutButterfly` projections.
            block_lifting_forward(s_buf1, weights + lo.attn_b_in, dim, stages);
            block_diag_out_forward(s_buf1, s_buf2, weights + lo.rotor_out, dim, stages);
            block_diag_out_forward(s_buf1, s_buf3, weights + lo.key_out, dim, stages);
            block_diag_out_forward(s_buf1, s_buf4, weights + lo.value_out, dim, stages);
            block_diag_out_forward(s_buf1, s_buf5, weights + lo.query_out, dim, stages);

            // Stereographically gated non-abelian `S³` quaternion update -> `s_buf6` (`x_after_rotor`).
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

            // In-trunk attention (claude-485) on `x_after_rotor`, before RMSNorm 2.
            if (((attn_mask >> l) & 1U) != 0U) {
                uint32_t ai = (uint32_t)__popc(attn_mask & ((1U << l) - 1U));
                uint32_t cur = attn_ws_start + t;
                uint32_t lo_step = (cur - attn_bos >= ATTN_WINDOW) ? cur - (ATTN_WINDOW - 1U) : attn_bos;
                block_attn_forward(s_buf6, attn_weights(weights + attn_off + (size_t)ai * attn_blk, dim, stages),
                                   attn_rings + (size_t)ai * attn_ring_stride, attn_ring_mask, cur, lo_step, nullptr,
                                   attn_picks + ((size_t)ai * max_seq_len + t) * ATTN_PICK_STEP, attn_sc,
                                   s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);
            }

            // RMSNorm 2 -> `s_buf1` (`n2`), shared `ffn_b_in` -> `s_buf2` (`ffn_shared`).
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

            // Multi-head subspace sparse PKM from `s_buf1` (`n2`) -> `s_buf4`.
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
                s_buf4
            );
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_x[d] = clamp_act(s_buf6[d] + s_buf5[d] + s_buf4[d]);
            }
            __syncthreads();
        }

        if (!run_head) {
            // Role A: hand position `t` to role B and go on to the next position.
            for (uint32_t d = tid; d < dim; d += bdim) {
                hand_f[(size_t)t * dim + d] = s_x[d];
            }
            pair_publish(flag_f, t + 1U, tid);
            continue;
        }

        if (kv_on != 0U) {
            uint32_t kv_slot = (uint32_t)vocab_perm[(uint32_t)toks[t]];
            block_kv_read_forward(s_x, kv_wt, embeddings + (size_t)kv_slot * dim, kvw_seq, kv_ms, t, (uint32_t)toks[t], kv_copy,
                                  s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);
        }

        int32_t* x_pre_slot = saved_x_pre + (size_t)t * dim;
        int32_t* dhc_slot = saved_dh_coarse + (size_t)t * dim;
        int32_t* dhf_slot = saved_dh_fine + (size_t)t * dim;
        for (uint32_t d = tid; d < dim; d += bdim) {
            x_pre_slot[d] = s_x[d];
            dhc_slot[d] = 0;
            dhf_slot[d] = 0;
        }
        __syncthreads();

        if (mask[t + 1U] != 0U) {
            block_rmsnorm_forward_fast(s_x, final_norm_q12, s_buf1, s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);
            block_bfy_linear_forward(s_buf1, s_buf2, nullptr, head_proj_c_w, dim, stages);
            block_bfy_linear_forward(s_buf1, s_buf3, nullptr, head_proj_f_w, dim, stages);
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_buf2[d] = clamp_act(s_buf1[d] + s_buf2[d]); // h_coarse
                s_buf3[d] = clamp_act(s_buf1[d] + s_buf3[d]); // h_fine
            }
            __syncthreads();

            uint32_t tgt_tok = (uint32_t)toks[t + 1U];
            uint32_t t_slot = (uint32_t)vocab_perm[tgt_tok];
            uint32_t t_coarse = t_slot >> 6;
            uint32_t t_fine = t_slot & 63U;

            block_head_dots_64(s_buf2, coarse_centroids, s_scores64, dim, stages);
            if (tid == 0U) {
                // The pointer (claude-459): the loss sees the mixed scores.
                if (kv_copy) {
                    kv_mix_level_dev(kvw_seq, t, vocab_perm, 0xFFFFFFFFU, s_scores64, kvw_seq.craw, kvw_seq.ccopy);
                }
                s_loss_c = loss_and_grad_64_dev(s_scores64, t_coarse, loss_code, loss_param, s_dc);
            }
            __syncthreads();

            const int16_t* fine_base = readout_emb + (size_t)(t_coarse * (uint32_t)HIER_FINE) * dim;
            block_head_dots_64(s_buf3, fine_base, s_scores64, dim, stages);
            if (tid == 0U) {
                if (kv_copy) {
                    kv_mix_level_dev(kvw_seq, t, vocab_perm, t_coarse, s_scores64, kvw_seq.fraw, kvw_seq.fcopy);
                }
                s_loss_f = loss_and_grad_64_dev(s_scores64, t_fine, loss_code, loss_param, s_df);
                if (eos_shift > 0U && tgt_tok == 1U) {
                    int32_t mul_i = 1 << eos_shift;
                    for (int i = 0; i < HIER_COARSE; ++i) {
                        s_dc[i] = clamp_act64((int64_t)s_dc[i] * (int64_t)mul_i);
                        s_df[i] = clamp_act64((int64_t)s_df[i] * (int64_t)mul_i);
                    }
                    uint64_t max_pre = 0xFFFFFFFFFFFFFFFFULL >> eos_shift;
                    uint64_t lc_s = (s_loss_c > max_pre) ? 0xFFFFFFFFFFFFFFFFULL : (s_loss_c << eos_shift);
                    uint64_t lf_s = (s_loss_f > max_pre) ? 0xFFFFFFFFFFFFFFFFULL : (s_loss_f << eos_shift);
                    if (total_loss > 0xFFFFFFFFFFFFFFFFULL - lc_s) total_loss = 0xFFFFFFFFFFFFFFFFULL;
                    else total_loss += lc_s;
                    if (total_loss > 0xFFFFFFFFFFFFFFFFULL - lf_s) total_loss = 0xFFFFFFFFFFFFFFFFULL;
                    else total_loss += lf_s;
                } else {
                    if (total_loss > 0xFFFFFFFFFFFFFFFFULL - s_loss_c) total_loss = 0xFFFFFFFFFFFFFFFFULL;
                    else total_loss += s_loss_c;
                    if (total_loss > 0xFFFFFFFFFFFFFFFFULL - s_loss_f) total_loss = 0xFFFFFFFFFFFFFFFFULL;
                    else total_loss += s_loss_f;
                }
                sup_count += 1ULL;
                // Backward of the mixture: `s_dc`/`s_df` become the gradients at the head's
                // own scores; the picks' `dp` and the gate's `dg` wait for the read's backward.
                if (kv_copy) {
                    // `dg[t * heads + h]` was zeroed by this step's forward.
                    int64_t* dg = kvw_seq.dg + (size_t)t * kvw_seq.heads;
                    kv_mix_backward_dev(s_dc, kvw_seq.craw, kvw_seq.ccopy, kvw_seq, t, vocab_perm, 0xFFFFFFFFU, dg);
                    kv_mix_backward_dev(s_df, kvw_seq.fraw, kvw_seq.fcopy, kvw_seq, t, vocab_perm, t_coarse, dg);
                }
            }
            __syncthreads();

            for (uint32_t d = tid; d < dim; d += bdim) {
                int64_t hc = (int64_t)s_buf2[d];
                int64_t hf = (int64_t)s_buf3[d];
                int64_t dhc_acc = 0LL;
                for (uint32_t c = 0U; c < (uint32_t)HIER_COARSE; ++c) {
                    int64_t g = (int64_t)s_dc[c];
                    if (g == 0LL) continue;
                    size_t idx = (size_t)c * dim + d;
                    atomic_add_i64(&g_coarse[idx], (g * hc + half_head_i64) >> total_head_shift);
                    dhc_acc += g * (int64_t)coarse_centroids[idx];
                }
                dhc_slot[d] = clamp_act64((dhc_acc + half_head_i64) >> total_head_shift);

                int64_t dhf_acc = 0LL;
                for (uint32_t f = 0U; f < (uint32_t)HIER_FINE; ++f) {
                    int64_t g = (int64_t)s_df[f];
                    if (g == 0LL) continue;
                    size_t idx = (size_t)(t_coarse * (uint32_t)HIER_FINE + f) * dim + d;
                    atomic_add_i64(&g_readout_emb[idx], (g * hf + half_head_i64) >> total_head_shift);
                    dhf_acc += g * (int64_t)readout_emb[idx];
                }
                dhf_slot[d] = clamp_act64((dhf_acc + half_head_i64) >> total_head_shift);
            }
            __syncthreads();
        }
    }

    if (tid == 0U && run_head) {
        out_seq_loss[b_idx] = total_loss;
        out_seq_sup[b_idx] = sup_count;
    }

    // -------------------- BACKWARD BPTT PASS --------------------
    for (uint32_t l = l_lo; l < l_hi; ++l) {
        for (uint32_t d = tid; d < dim; d += bdim) {
            dh_carry_gl[(size_t)l * dim + d] = 0;
        }
        for (uint32_t d = tid; d < (uint32_t)SHIFT_HIST_LEN_V4 * dim; d += bdim) {
            dshift_gl[(size_t)l * (size_t)SHIFT_HIST_LEN_V4 * dim + d] = 0;
        }
    }
    __syncthreads();

    for (int ti = (int)seq_len - 1; ti >= 0; --ti) {
        uint32_t t = (uint32_t)ti;
        bool is_reset_t = (reset_on_bos != 0U && toks[t] == 0U);
        bool has_reset = false;
        uint32_t last_reset = 0U;
        if (reset_on_bos != 0U) {
            for (int rt = ti; rt >= 0; --rt) {
                if (toks[(uint32_t)rt] == 0U) {
                    has_reset = true;
                    last_reset = (uint32_t)rt;
                    break;
                }
            }
        }

        if (!run_head) {
            // Role A: the gradient on the trunk vector after layer `l_split - 1` is role B's `s_dx`
            // for this position; B publishes `seq_len - ti` once it has written slot `ti`.
            if (!pair_wait_ge(flag_b, seq_len - (uint32_t)ti, pair_err, tid)) return;
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_dx[d] = __ldcg(&hand_b[(size_t)t * dim + d]);
            }
            __syncthreads();
        }
        // The heads and the read run on role B alone (the one block of the unpaired kernel too).
        const int32_t* x_pre_slot = saved_x_pre + (size_t)t * dim;
        const int32_t* dhc_slot = saved_dh_coarse + (size_t)t * dim;
        const int32_t* dhf_slot = saved_dh_fine + (size_t)t * dim;
        if (run_head) {
        for (uint32_t d = tid; d < dim; d += bdim) {
            s_x[d] = x_pre_slot[d];
        }
        __syncthreads();
        uint64_t rms_fin = block_rmsnorm_forward_fast(s_x, final_norm_q12, s_buf1, s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);

        // Dual residual head projections backward -> `s_buf5` (`dh_norm`).
        block_bfy_linear_forward(s_buf1, s_buf2, s_buf3, head_proj_c_w, dim, stages);
        for (uint32_t d = tid; d < dim; d += bdim) {
            int32_t dc_v = dhc_slot[d];
            s_buf4[d] = dc_v;
            s_buf5[d] = dc_v;
        }
        __syncthreads();
        block_bfy_linear_backward(s_buf2, s_buf3, s_buf4, head_proj_c_w, g_head_proj_c, dim, stages);
        for (uint32_t d = tid; d < dim; d += bdim) {
            s_buf5[d] = s_buf5[d] + s_buf4[d];
        }
        __syncthreads();

        block_bfy_linear_forward(s_buf1, s_buf2, s_buf3, head_proj_f_w, dim, stages);
        for (uint32_t d = tid; d < dim; d += bdim) {
            int32_t df_v = dhf_slot[d];
            s_buf4[d] = df_v;
            s_buf5[d] = s_buf5[d] + df_v;
        }
        __syncthreads();
        block_bfy_linear_backward(s_buf2, s_buf3, s_buf4, head_proj_f_w, g_head_proj_f, dim, stages);
        for (uint32_t d = tid; d < dim; d += bdim) {
            s_buf5[d] = clamp_act(s_buf5[d] + s_buf4[d]);
        }
        __syncthreads();

        block_rmsnorm_backward_fast(s_x, final_norm_q12, rms_fin, s_buf5, s_dx, g_final_norm, (__int128*)s_red128, &s_inv_tmp, &s_dot_d3_tmp, dim);
        if (kv_on != 0U) {
            __syncthreads();
            block_kv_read_backward(s_dx, (kv_on & 8U) != 0U, kv_wt, g_kv, kvw_seq, t, kv_copy, (__int128*)s_red128, &s_inv_tmp, &s_dot_d3_tmp, dim, stages);
        }
        }

        for (int li = (int)l_hi - 1; li >= (int)l_lo; --li) {
            uint32_t l = (uint32_t)li;
            LayerV4Offsets lo = compute_layer_v4_offsets(
                dim, stages, reglu_branches, pkm_heads, sub_keys, pkm_head_dim, pkm_key_dim, l
            );
            const int32_t* x_in_slot = saved_x_in + ((size_t)l * max_seq_len + t) * dim;
            const int32_t* n1_t0 = saved_n1 + ((size_t)l * max_seq_len + t) * dim;
            const int32_t* h_prev_slot = saved_h_prev + ((size_t)l * max_seq_len + t) * dim;
            const int32_t* init_sh_l = init_shift_gl + (size_t)l * (size_t)SHIFT_HIST_LEN_V4 * dim;
            int32_t* dh_carry_l = dh_carry_gl + (size_t)l * dim;
            int32_t* sh_carry_l = dshift_gl + (size_t)l * (size_t)SHIFT_HIST_LEN_V4 * dim;

            for (uint32_t d = tid; d < dim; d += bdim) {
                s_x[d] = x_in_slot[d];
            }
            __syncthreads();
            uint64_t rms1 = block_rmsnorm_forward_fast(s_x, weights + lo.norm1, s_buf2, s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);

            // Recompute 8-tap `n1_mix` -> `s_buf1`, `attn_shared`, `rot/key/val/qry`, `h_new` (`s_buf7`), `x_after_rotor` (`s_buf6`).
            const int16_t* smw = weights + lo.shift_mix;
            for (uint32_t d = tid; d < dim; d += bdim) {
                int64_t acc = (int64_t)smw[d] * (int64_t)n1_t0[d];
                for (uint32_t tap = 1U; tap < (uint32_t)SHIFT_MIX_TAPS_V4; ++tap) {
                    int32_t h_val = 0;
                    if (has_reset) {
                        if (t >= last_reset + tap) {
                            h_val = saved_n1[((size_t)l * max_seq_len + (t - tap)) * dim + d];
                        }
                    } else {
                        if (t >= tap) {
                            h_val = saved_n1[((size_t)l * max_seq_len + (t - tap)) * dim + d];
                        } else {
                            h_val = init_sh_l[(size_t)(tap - 1U - t) * dim + d];
                        }
                    }
                    acc += (int64_t)smw[(size_t)tap * dim + d] * (int64_t)h_val;
                }
                s_buf1[d] = round_shift_q15(acc);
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
                Quat4 hp = { h_prev_slot[b], h_prev_slot[b + 1U], h_prev_slot[b + 2U], h_prev_slot[b + 3U] };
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
                s_buf7[b + 0U] = hn.c0; s_buf7[b + 1U] = hn.c1; s_buf7[b + 2U] = hn.c2; s_buf7[b + 3U] = hn.c3;
                s_buf6[b + 0U] = clamp_act(s_x[b + 0U] + unb.c0);
                s_buf6[b + 1U] = clamp_act(s_x[b + 1U] + unb.c1);
                s_buf6[b + 2U] = clamp_act(s_x[b + 2U] + unb.c2);
                s_buf6[b + 3U] = clamp_act(s_x[b + 3U] + unb.c3);
            }
            __syncthreads();

            // Recompute the attention (claude-485) from its stored picks: `s_buf6` becomes the
            // post-attention state RMSNorm 2 saw, and the step's caches stay in `attn_sc`.
            if (((attn_mask >> l) & 1U) != 0U) {
                uint32_t ai = (uint32_t)__popc(attn_mask & ((1U << l) - 1U));
                block_attn_forward(s_buf6, attn_weights(weights + attn_off + (size_t)ai * attn_blk, dim, stages),
                                   attn_rings + (size_t)ai * attn_ring_stride, attn_ring_mask, attn_ws_start + t, 0U,
                                   attn_picks + ((size_t)ai * max_seq_len + t) * ATTN_PICK_STEP, nullptr, attn_sc,
                                   s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);
            }

            // Recompute `n2` -> `s_buf1` and zero `dn2` -> `s_buf2`.
            uint64_t rms2 = block_rmsnorm_forward_fast(s_buf6, weights + lo.norm2, s_buf1, s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_buf2[d] = 0;
            }
            __syncthreads();

            // 1. Multi-head subspace sparse PKM backward (`n2` in `s_buf1`, `dx` in `s_dx`, `dn2` in `s_buf2`).
            {
                size_t head_k_stride = (size_t)sub_keys * pkm_key_dim;
                size_t head_v_stride = (size_t)sub_keys * sub_keys * pkm_head_dim;
                int64_t* red64 = (int64_t*)s_red128;
                for (uint32_t mh = 0U; mh < pkm_heads; ++mh) {
                    uint32_t h_off = mh * pkm_head_dim;
                    size_t k_base = (size_t)mh * head_k_stride;
                    size_t v_base = (size_t)mh * head_v_stride;
                    block_pkm_head_route(
                        s_buf1 + h_off,
                        weights + lo.pkm_key_a + k_base,
                        weights + lo.pkm_key_b + k_base,
                        sub_keys,
                        pkm_key_dim,
                        s_pkm_sa,
                        s_pkm_sb,
                        s_pkm_slots,
                        s_pkm_w,
                        s_pkm_sub_a,
                        s_pkm_sub_b,
                        s_pkm_raw,
                        &s_pkm_sum_pos
                    );
                    for (uint32_t idx = 0U; idx < (uint32_t)PKM_TOP_K; ++idx) {
                        size_t row_base = lo.pkm_values + v_base + (size_t)s_pkm_slots[idx] * pkm_head_dim;
                        int64_t w = (int64_t)s_pkm_w[idx];
                        int64_t local_dot = 0LL;
                        for (uint32_t j = tid; j < pkm_head_dim; j += bdim) {
                            int64_t dx_j = (int64_t)s_dx[h_off + j];
                            atomic_add_i64(&grads[row_base + j], (dx_j * w + Q15_HALF) >> Q15_SHIFT);
                            local_dot += dx_j * (int64_t)weights[row_base + j];
                        }
                        red64[tid] = local_dot;
                        __syncthreads();
                        for (uint32_t step = bdim >> 1; step > 0U; step >>= 1) {
                            if (tid < step) red64[tid] += red64[tid + step];
                            __syncthreads();
                        }
                        if (tid == 0U) {
                            int64_t val = (red64[0] + Q15_HALF) >> Q15_SHIFT;
                            if (val < -(int64_t)ACT_CLAMP) val = -(int64_t)ACT_CLAMP;
                            if (val > (int64_t)ACT_CLAMP) val = (int64_t)ACT_CLAMP;
                            s_pkm_dw[idx] = val;
                        }
                        __syncthreads();
                    }
                    // claude-518 (E15 stage 2): the key-gradient update, formerly run by thread 0 alone, runs on all
                    // threads with the same arithmetic. Step 1: one thread per top-k entry computes its `d_sc`.
                    if (tid < (uint32_t)PKM_TOP_K) {
                        int64_t avg_dw_acc = 0LL;
                        for (uint32_t idx = 0U; idx < (uint32_t)PKM_TOP_K; ++idx) {
                            avg_dw_acc += s_pkm_dw[idx] * (int64_t)s_pkm_w[idx];
                        }
                        int64_t sum_w_dw = (avg_dw_acc + Q15_HALF) >> Q15_SHIFT;
                        uint64_t denom = (s_pkm_sum_pos < 1ULL) ? 1ULL : s_pkm_sum_pos;
                        int64_t num = (s_pkm_dw[tid] - sum_w_dw) * (int64_t)Q15_ONE;
                        int64_t d_sc = div_s64_pos_nodiv(num, denom);
                        if (d_sc < -(int64_t)ACT_CLAMP) d_sc = -(int64_t)ACT_CLAMP;
                        if (d_sc > (int64_t)ACT_CLAMP) d_sc = (int64_t)ACT_CLAMP;
                        s_pkm_dsc[tid] = d_sc;
                    }
                    __syncthreads();
                    {
                        const uint32_t kd2 = 2U * pkm_key_dim;
                        // Step 2: the gradient atomics (exact integer adds, so their order is free), flattened over
                        // (entry, half, j).
                        for (uint32_t u = tid; u < (uint32_t)PKM_TOP_K * kd2; u += bdim) {
                            uint32_t idx = u / kd2;
                            if (s_pkm_raw[idx] <= 0) continue;
                            uint32_t r = u - idx * kd2;
                            int64_t d_sc = s_pkm_dsc[idx];
                            if (r < pkm_key_dim) {
                                size_t ka_base = lo.pkm_key_a + k_base + (size_t)s_pkm_sub_a[idx] * pkm_key_dim;
                                atomic_add_i64(&grads[ka_base + r], (d_sc * (int64_t)s_buf1[h_off + r] + Q15_HALF) >> Q15_SHIFT);
                            } else {
                                uint32_t j = r - pkm_key_dim;
                                size_t kb_base = lo.pkm_key_b + k_base + (size_t)s_pkm_sub_b[idx] * pkm_key_dim;
                                atomic_add_i64(&grads[kb_base + j], (d_sc * (int64_t)s_buf1[h_off + pkm_key_dim + j] + Q15_HALF) >> Q15_SHIFT);
                            }
                        }
                        // Step 3: `s_buf2` is a clamped chain per element, so each element is owned by one thread that
                        // applies the entries in order 0..3 exactly as the serial loop did.
                        for (uint32_t r = tid; r < kd2; r += bdim) {
                            const bool kb_half = r >= pkm_key_dim;
                            const uint32_t j = kb_half ? r - pkm_key_dim : r;
                            int32_t acc = s_buf2[h_off + r];
                            for (uint32_t idx = 0U; idx < (uint32_t)PKM_TOP_K; ++idx) {
                                if (s_pkm_raw[idx] <= 0) continue;
                                size_t base = kb_half
                                    ? lo.pkm_key_b + k_base + (size_t)s_pkm_sub_b[idx] * pkm_key_dim
                                    : lo.pkm_key_a + k_base + (size_t)s_pkm_sub_a[idx] * pkm_key_dim;
                                acc = clamp_act(acc + round_shift_q15(s_pkm_dsc[idx] * (int64_t)weights[base + j]));
                            }
                            s_buf2[h_off + r] = acc;
                        }
                    }
                    __syncthreads();
                }
            }

            // 2. Shared-`b_in` Bilinear ReGLU FFN backward (`s_buf1` becomes `ffn_shared`, `s_buf3` = `d_ffn_shared`).
            // `s_red128` is idle here and aliased as `s_tmp_dy[MAX_DIM]`!
            block_lifting_forward(s_buf1, weights + lo.ffn_b_in, dim, stages);
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_buf3[d] = 0;
            }
            __syncthreads();
            for (uint32_t br = 0U; br < reglu_branches; ++br) {
                size_t up_off = lo.ffn_base + (size_t)(3U * br) * lo.dob_sz;
                size_t gate_off = lo.ffn_base + (size_t)(3U * br + 1U) * lo.dob_sz;
                size_t out_off = lo.ffn_base + (size_t)(3U * br + 2U) * lo.dob_sz;
                block_diag_out_forward(s_buf1, s_buf4, weights + up_off, dim, stages);
                block_diag_out_forward(s_buf1, s_buf5, weights + gate_off, dim, stages);
                for (uint32_t d = tid; d < dim; d += bdim) {
                    s_tmp_dy[d] = reglu_forward_q15(s_buf4[d], s_buf5[d]); // act
                }
                __syncthreads();
                block_diag_out_forward(s_tmp_dy, s_buf8, weights + out_off, dim, stages); // o_y
                for (uint32_t d = tid; d < dim; d += bdim) {
                    s_tmp_dy[d] = s_dx[d];
                }
                __syncthreads();
                // Reverse `ffn_out[br]` -> `du` in `s_tmp_dy`, `dg` in `s_buf8`.
                const int16_t* out_diag = weights + out_off;
                const int16_t* out_bout = out_diag + dim;
                int64_t* g_out_diag = grads + out_off;
                int64_t* g_out_bout = g_out_diag + dim;
                block_lifting_backward(s_buf8, s_tmp_dy, out_bout, g_out_bout, dim, stages);
                for (uint32_t d = tid; d < dim; d += bdim) {
                    int32_t u_v = s_buf4[d];
                    int32_t g_v = s_buf5[d];
                    int32_t act_d = reglu_forward_q15(u_v, g_v);
                    int64_t ds_i = (int64_t)s_tmp_dy[d];
                    atomic_add_i64(&g_out_diag[d], (ds_i * (int64_t)act_d + Q12_HALF) >> Q12_SHIFT);
                    int32_t d_act_d = round_shift_q12(ds_i * (int64_t)out_diag[d]);
                    int32_t du_d, dg_d;
                    reglu_backward_q15(u_v, g_v, d_act_d, &du_d, &dg_d);
                    s_tmp_dy[d] = du_d;
                    s_buf8[d] = dg_d;
                }
                __syncthreads();
                block_diag_out_backward(s_buf1, s_buf4, s_tmp_dy, weights + up_off, grads + up_off, s_buf3, false, dim, stages);
                block_diag_out_backward(s_buf1, s_buf5, s_buf8, weights + gate_off, grads + gate_off, s_buf3, false, dim, stages);
            }
            block_lifting_backward(s_buf1, s_buf3, weights + lo.ffn_b_in, grads + lo.ffn_b_in, dim, stages);
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_buf2[d] = clamp_act(s_buf2[d] + s_buf3[d]);
            }
            __syncthreads();

            block_rmsnorm_backward_fast(s_buf6, weights + lo.norm2, rms2, s_buf2, s_buf3, grads + lo.norm2, (__int128*)s_red128, &s_inv_tmp, &s_dot_d3_tmp, dim);
            // `s_buf6` := `dx_ar` (`clamp_act(dx + dx_from_n2)`). `s_dx` is now free!
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_buf6[d] = clamp_act(s_dx[d] + s_buf3[d]);
            }
            __syncthreads();
            // Attention backward (claude-485): `dx_ar` at the sublayer's output becomes the gradient
            // at `x_after_rotor`; picks of this window add into their `dk`/`dv` accumulators.
            if (((attn_mask >> l) & 1U) != 0U) {
                uint32_t ai = (uint32_t)__popc(attn_mask & ((1U << l) - 1U));
                block_attn_backward(s_buf6, attn_weights(weights + attn_off + (size_t)ai * attn_blk, dim, stages),
                                    attn_grads(grads + attn_off + (size_t)ai * attn_blk, dim, stages),
                                    attn_rings + (size_t)ai * attn_ring_stride, attn_ring_mask, attn_ws_start + t, attn_ws_start,
                                    attn_picks + ((size_t)ai * max_seq_len + t) * ATTN_PICK_STEP,
                                    attn_dk + (size_t)ai * max_seq_len * ATTN_WIDTH, attn_dv + (size_t)ai * max_seq_len * ATTN_WIDTH,
                                    attn_sc, (__int128*)s_red128, &s_inv_tmp, &s_dot_d3_tmp, dim, stages);
            }

            // 3. Recompute `n1_mix` -> `attn_shared` (`s_buf1`) and `rot/key/val/qry` (`s_buf2..5`).
            for (uint32_t d = tid; d < dim; d += bdim) {
                int64_t acc = (int64_t)smw[d] * (int64_t)n1_t0[d];
                for (uint32_t tap = 1U; tap < (uint32_t)SHIFT_MIX_TAPS_V4; ++tap) {
                    int32_t h_val = 0;
                    if (has_reset) {
                        if (t >= last_reset + tap) {
                            h_val = saved_n1[((size_t)l * max_seq_len + (t - tap)) * dim + d];
                        }
                    } else {
                        if (t >= tap) {
                            h_val = saved_n1[((size_t)l * max_seq_len + (t - tap)) * dim + d];
                        } else {
                            h_val = init_sh_l[(size_t)(tap - 1U - t) * dim + d];
                        }
                    }
                    acc += (int64_t)smw[(size_t)tap * dim + d] * (int64_t)h_val;
                }
                s_buf1[d] = round_shift_q15(acc);
            }
            __syncthreads();
            block_lifting_forward(s_buf1, weights + lo.attn_b_in, dim, stages);
            block_diag_out_forward(s_buf1, s_buf2, weights + lo.rotor_out, dim, stages);
            block_diag_out_forward(s_buf1, s_buf3, weights + lo.key_out, dim, stages);
            block_diag_out_forward(s_buf1, s_buf4, weights + lo.value_out, dim, stages);
            block_diag_out_forward(s_buf1, s_buf5, weights + lo.query_out, dim, stages);

            // Stereographic `S³` quaternion backward:
            // Writes `d_rot_y` -> `s_buf8`, `d_key_y` -> `s_dx`, `d_val_y` -> `s_tmp_dy`, `d_qry_y` -> `s_buf7` (overwriting `h_new` per quat!).
            for (uint32_t q = tid; q < n_quats; q += bdim) {
                uint32_t b = q * 4U;
                Quat4 dout = { s_buf6[b], s_buf6[b + 1U], s_buf6[b + 2U], s_buf6[b + 3U] };
                Quat4 hn = { s_buf7[b], s_buf7[b + 1U], s_buf7[b + 2U], s_buf7[b + 3U] };
                Quat4 u = unit_quat_wide_q15(s_buf2[b + 1U], s_buf2[b + 2U], s_buf2[b + 3U]);
                Quat4 kq = unit_quat_wide_q15(s_buf3[b + 1U], s_buf3[b + 2U], s_buf3[b + 3U]);
                Quat4 qq = unit_quat_wide_q15(s_buf5[b + 1U], s_buf5[b + 2U], s_buf5[b + 3U]);
                Quat4 xv = { s_buf4[b], s_buf4[b + 1U], s_buf4[b + 2U], s_buf4[b + 3U] };
                Quat4 hp = { h_prev_slot[b], h_prev_slot[b + 1U], h_prev_slot[b + 2U], h_prev_slot[b + 3U] };
                int32_t z_g = clamp_act64((int64_t)s_buf2[b] + (int64_t)gb[q]);
                int32_t g, dg;
                carry_gate_q15_dev(z_g, carry_band_nibbles, q, &g, &dg);
                int64_t keep = (int64_t)(Q15_ONE - g);
                int64_t g64 = (int64_t)g;
                Quat4 rot = quat_mul_q15(u, hp);
                Quat4 bound = quat_mul_q15(kq, xv);

                Quat4 d_qconj = quat_mul_q15(dout, quat_conj_q15(hn));
                Quat4 d_qq = { d_qconj.c0, -d_qconj.c1, -d_qconj.c2, -d_qconj.c3 };
                tangent_pullback_wide_dev(d_qq, qq, s_buf5, s_buf7, b);

                Quat4 d_hn_out = quat_mul_q15(qq, dout);
                Quat4 d_hn = {
                    clamp_act(d_hn_out.c0 + dh_carry_l[b + 0U]),
                    clamp_act(d_hn_out.c1 + dh_carry_l[b + 1U]),
                    clamp_act(d_hn_out.c2 + dh_carry_l[b + 2U]),
                    clamp_act(d_hn_out.c3 + dh_carry_l[b + 3U]),
                };
                int64_t dg_acc = (int64_t)d_hn.c0 * (int64_t)(bound.c0 - rot.c0)
                    + (int64_t)d_hn.c1 * (int64_t)(bound.c1 - rot.c1)
                    + (int64_t)d_hn.c2 * (int64_t)(bound.c2 - rot.c2)
                    + (int64_t)d_hn.c3 * (int64_t)(bound.c3 - rot.c3);
                int32_t d_g = round_shift_q15(dg_acc);
                int32_t d_zg = round_shift_q15((int64_t)d_g * (int64_t)dg);
                atomic_add_i64(&grads[lo.gate_bias + q], (int64_t)d_zg);

                Quat4 d_rot = {
                    round_shift_q15(keep * (int64_t)d_hn.c0),
                    round_shift_q15(keep * (int64_t)d_hn.c1),
                    round_shift_q15(keep * (int64_t)d_hn.c2),
                    round_shift_q15(keep * (int64_t)d_hn.c3),
                };
                Quat4 d_bound = {
                    round_shift_q15(g64 * (int64_t)d_hn.c0),
                    round_shift_q15(g64 * (int64_t)d_hn.c1),
                    round_shift_q15(g64 * (int64_t)d_hn.c2),
                    round_shift_q15(g64 * (int64_t)d_hn.c3),
                };

                Quat4 d_u = quat_mul_q15(d_rot, quat_conj_q15(hp));
                Quat4 d_hp = quat_mul_q15(quat_conj_q15(u), d_rot);
                tangent_pullback_wide_dev(d_u, u, s_buf2, s_buf8, b);
                s_buf8[b + 0U] = d_zg;

                Quat4 d_kq = quat_mul_q15(d_bound, quat_conj_q15(xv));
                Quat4 d_xv = quat_mul_q15(quat_conj_q15(kq), d_bound);
                s_tmp_dy[b + 0U] = d_xv.c0; s_tmp_dy[b + 1U] = d_xv.c1;
                s_tmp_dy[b + 2U] = d_xv.c2; s_tmp_dy[b + 3U] = d_xv.c3;
                tangent_pullback_wide_dev(d_kq, kq, s_buf3, s_dx, b);

                if (is_reset_t) {
                    dh_carry_l[b + 0U] = 0; dh_carry_l[b + 1U] = 0;
                    dh_carry_l[b + 2U] = 0; dh_carry_l[b + 3U] = 0;
                } else {
                    dh_carry_l[b + 0U] = d_hp.c0; dh_carry_l[b + 1U] = d_hp.c1;
                    dh_carry_l[b + 2U] = d_hp.c2; dh_carry_l[b + 3U] = d_hp.c3;
                }
            }
            __syncthreads();

            // 4. Shared-`b_in` Rotor/K/V/Q backward (exact Rust order: rotor -> key -> value -> query -> attn_b_in!).
            block_diag_out_backward(s_buf1, s_buf2, s_buf8, weights + lo.rotor_out, grads + lo.rotor_out, s_buf8, true, dim, stages);
            block_diag_out_backward(s_buf1, s_buf3, s_dx, weights + lo.key_out, grads + lo.key_out, s_buf8, false, dim, stages);
            block_diag_out_backward(s_buf1, s_buf4, s_tmp_dy, weights + lo.value_out, grads + lo.value_out, s_buf8, false, dim, stages);
            block_diag_out_backward(s_buf1, s_buf5, s_buf7, weights + lo.query_out, grads + lo.query_out, s_buf8, false, dim, stages);
            block_lifting_backward(s_buf1, s_buf8, weights + lo.attn_b_in, grads + lo.attn_b_in, dim, stages);
            // `s_buf8` now holds `dn1_mix`!

            // 5. Exact 8-tap causal shift-mix backward -> `s_buf2` (`dn1`), respecting BOS reset & `init_shift_gl`!
            int64_t* g_smw = grads + lo.shift_mix;
            for (uint32_t d = tid; d < dim; d += bdim) {
                int64_t dm = (int64_t)s_buf8[d];
                atomic_add_i64(&g_smw[d], (dm * (int64_t)n1_t0[d] + Q15_HALF) >> Q15_SHIFT);
                s_buf2[d] = clamp_act(round_shift_q15(dm * (int64_t)smw[d]) + sh_carry_l[d]);
                for (uint32_t tap = 1U; tap < (uint32_t)SHIFT_MIX_TAPS_V4; ++tap) {
                    int32_t h_val = 0;
                    if (has_reset) {
                        if (t >= last_reset + tap) {
                            h_val = saved_n1[((size_t)l * max_seq_len + (t - tap)) * dim + d];
                        }
                    } else {
                        if (t >= tap) {
                            h_val = saved_n1[((size_t)l * max_seq_len + (t - tap)) * dim + d];
                        } else {
                            h_val = init_sh_l[(size_t)(tap - 1U - t) * dim + d];
                        }
                    }
                    atomic_add_i64(&g_smw[(size_t)tap * dim + d], (dm * (int64_t)h_val + Q15_HALF) >> Q15_SHIFT);
                }
                if (is_reset_t) {
                    for (uint32_t tap = 0U; tap < (uint32_t)SHIFT_HIST_LEN_V4; ++tap) {
                        sh_carry_l[(size_t)tap * dim + d] = 0;
                    }
                } else {
                    for (uint32_t tap = 0U; tap < (uint32_t)(SHIFT_HIST_LEN_V4 - 1); ++tap) {
                        sh_carry_l[(size_t)tap * dim + d] = clamp_act(
                            sh_carry_l[(size_t)(tap + 1U) * dim + d]
                                + round_shift_q15(dm * (int64_t)smw[(size_t)(tap + 1U) * dim + d])
                        );
                    }
                    sh_carry_l[(size_t)(SHIFT_HIST_LEN_V4 - 1) * dim + d] =
                        round_shift_q15(dm * (int64_t)smw[(size_t)(SHIFT_MIX_TAPS_V4 - 1) * dim + d]);
                }
            }
            __syncthreads();

            block_rmsnorm_backward_fast(s_x, weights + lo.norm1, rms1, s_buf2, s_buf3, grads + lo.norm1, (__int128*)s_red128, &s_inv_tmp, &s_dot_d3_tmp, dim);
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_dx[d] = clamp_act(s_buf6[d] + s_buf3[d]);
            }
            __syncthreads();
        }

        if (!run_embed) {
            // Role B: the gradient on the trunk vector after layer `l_split - 1`, for role A.
            for (uint32_t d = tid; d < dim; d += bdim) {
                hand_b[(size_t)t * dim + d] = s_dx[d];
            }
            pair_publish(flag_b, seq_len - (uint32_t)ti, tid);
            continue;
        }

        block_fwht_inplace_q15(s_dx, (int64_t*)s_work_pair, dim, stages);
        uint32_t inp_slot = (uint32_t)vocab_perm[(uint32_t)toks[t]];
        size_t base_emb = (size_t)inp_slot * dim;
        for (uint32_t d = tid; d < dim; d += bdim) {
            atomic_add_i64(&g_embeddings[base_emb + d], (int64_t)s_dx[d]);
        }
        __syncthreads();
    }

    // Update persistent exiting `shift_state` (7 taps, descending tap index so in-place shift is exact!).
    for (uint32_t l = l_lo; l < l_hi; ++l) {
        int32_t* sh_l = init_shift_gl + (size_t)l * (size_t)SHIFT_HIST_LEN_V4 * dim;
        for (int tap_idx = SHIFT_HIST_LEN_V4 - 1; tap_idx >= 0; --tap_idx) {
            int src_t = (int)seq_len - 1 - tap_idx;
            for (uint32_t d = tid; d < dim; d += bdim) {
                int32_t val = 0;
                if (cur_has_reset) {
                    if (src_t >= (int)cur_last_reset) {
                        val = saved_n1[((size_t)l * max_seq_len + (uint32_t)src_t) * dim + d];
                    }
                } else {
                    if (src_t >= 0) {
                        val = saved_n1[((size_t)l * max_seq_len + (uint32_t)src_t) * dim + d];
                    } else {
                        uint32_t old_idx = (uint32_t)(-1 - src_t);
                        val = sh_l[(size_t)old_idx * dim + d];
                    }
                }
                sh_l[(size_t)tap_idx * dim + d] = val;
            }
            __syncthreads();
        }
    }
    // The attention header moves past this window (claude-485): the next call's window starts
    // here, and a BOS inside this one is where its reads start.
    if (attn_mask != 0U && tid == 0U && run_embed) {
        attn_hdr[0] = (int32_t)(attn_ws_start + seq_len);
        attn_hdr[1] = (int32_t)attn_bos;
    }
}

// ---------------------------------------------------------------------------
// Kernel 2: Pure-Integer Lazy-Sparse AdamW + Q12 Anchor Decay + No-WD Flag
// ---------------------------------------------------------------------------
extern "C" __global__ void bfy_v4_adamw_update_kernel(
    int16_t* __restrict__ weights,
    const int64_t* __restrict__ grads,
    int32_t* __restrict__ adam_m,
    uint64_t* __restrict__ adam_v,
    const uint64_t* __restrict__ slice_offsets,
    const uint64_t* __restrict__ slice_lens,
    const uint64_t* __restrict__ slice_cursors,
    const int32_t* __restrict__ slice_lrs_q8,
    const int32_t* __restrict__ slice_clamps,
    const uint32_t* __restrict__ slice_flags,     // bit 0 = is_q12, bit 1 = is_sparse, bit 2 = no_wd
    uint32_t wd_shift,
    uint64_t eps,
    uint64_t step_seed
) {
    uint32_t s_idx = blockIdx.x;
    uint32_t tid = threadIdx.x;
    uint32_t bdim = blockDim.x;
    int32_t step_lr_q8 = slice_lrs_q8[s_idx];
    if (step_lr_q8 <= 0) return;

    uint64_t off = slice_offsets[s_idx];
    uint64_t len = slice_lens[s_idx];
    uint64_t cursor = slice_cursors[s_idx];
    int32_t clamp_hi = slice_clamps[s_idx];
    uint32_t flags = slice_flags[s_idx];
    bool is_q12 = (flags & 1U) != 0U;
    bool is_sparse = (flags & 2U) != 0U;
    bool no_wd = (flags & 4U) != 0U;
    uint32_t eff_wd = (wd_shift > 30U) ? 30U : wd_shift;
    uint64_t eps_safe = (eps < 1ULL) ? 1ULL : eps;
    int64_t max_step = 4LL * (int64_t)step_lr_q8;
    int64_t g_lim = 1LL << 28;

    for (uint64_t i = (uint64_t)tid; i < len; i += (uint64_t)bdim) {
        int64_t raw_g = grads[off + i];
        if (is_sparse && raw_g == 0LL) continue;
        int64_t gi = raw_g;
        if (gi < -g_lim) gi = -g_lim;
        if (gi > g_lim) gi = g_lim;
        uint64_t gi_sq = (uint64_t)(gi * gi);
        int64_t mi = (int64_t)adam_m[off + i];
        uint64_t vi = adam_v[off + i];
        int64_t m_num = 7LL * mi + gi;
        int64_t m_new = (m_num >= 0LL) ? (m_num >> 3) : -((-m_num) >> 3);
        uint64_t v_new = (63ULL * vi + gi_sq) >> 6;
        adam_m[off + i] = (int32_t)m_new;
        adam_v[off + i] = v_new;

        uint64_t denom = isqrt_u64_nodiv(v_new) + eps_safe;
        int64_t grad_step = div_s64_pos_nodiv(m_new * (int64_t)step_lr_q8, denom);
        if (grad_step < -max_step) grad_step = -max_step;
        if (grad_step > max_step) grad_step = max_step;

        int64_t wd_term = 0LL;
        if (eff_wd > 0U && !no_wd) {
            uint32_t wd_s = is_q12 ? ((eff_wd > 3U) ? (eff_wd - 3U) : 0U) : eff_wd;
            int64_t anchor = is_q12 ? (int64_t)Q12_ONE : 0LL;
            int64_t w_num = ((int64_t)weights[off + i] - anchor) * (int64_t)step_lr_q8;
            wd_term = (w_num >= 0LL) ? (w_num >> wd_s) : -((-w_num) >> wd_s);
        }
        int64_t delta_q8 = grad_step + wd_term;
        uint64_t key = step_seed ^ (cursor + i);
        int32_t step_i32 = stochastic_round_shift(delta_q8, 8U, key);
        int32_t next_w = (int32_t)weights[off + i] - step_i32;
        if (next_w < -clamp_hi) next_w = -clamp_hi;
        if (next_w > clamp_hi) next_w = clamp_hi;
        weights[off + i] = (int16_t)next_w;
    }
}

// ---------------------------------------------------------------------------
// Kernel 3: Exact Batched Forward Eval (`UORBFY04` Q48 mass + greedy token)
// Static shared memory: `~34 KB <= 48 KB` at `MAX_DIM = 1024`.
// ---------------------------------------------------------------------------
extern "C" __global__ void bfy_v4_eval_records_kernel(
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
    uint32_t kv_on,                              // 1 = the read (claude-457); bits 2, 4, 8, 16: copy, advance, trunk, 4 heads
    uint64_t kv_off,
    uint32_t kv_max_seq,                         // the longest record minus one
    int32_t* __restrict__ kv_ws32,               // [num_recs * kv_ws32_len(kv_max_seq, dim, 0)]
    int64_t* __restrict__ kv_ws64,               // [num_recs * kv_ws64_len(kv_max_seq, dim, 0)]
    uint32_t attn_mask,                          // bit l: trunk layer l carries attention (claude-485)
    uint64_t attn_off,
    uint32_t attn_ring_bits,                     // log2 of each ring, >= log2(min(ATTN_WINDOW, kv_max_seq))
    int32_t* __restrict__ attn_ws32,             // [num_recs * (attn_scr32_len(dim) + rings)]
    int64_t* __restrict__ attn_ws64              // [num_recs * ATTN_SCR64]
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
    uint32_t kv_heads = (kv_on & 16U) != 0U ? 4U : 1U;
    KvSeqWs kvw_rec = kv_seq_ws(
        kv_ws32 + (size_t)r_idx * kv_ws32_len(kv_max_seq, dim, 0U, kv_heads),
        kv_ws64 + (size_t)r_idx * kv_ws64_len(kv_max_seq, dim, 0U, kv_heads),
        kv_max_seq, dim, 0U, kv_heads);
    KvWeights kv_wt = kv_weights(weights + kv_off, dim, stages);
    bool kv_copy = (kv_on & 2U) != 0U;
    KvMemState kv_ms;
    kv_ms.n_entries = 0U;
    kv_ms.start = 0U;
    kv_ms.has_prev = false;
    kv_ms.advance = (kv_on & 4U) != 0U;
    kv_ms.reset_votes = true;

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
    __shared__ unsigned __int128 s_red128[256];
    __shared__ uint64_t s_rms_tmp;
    __shared__ uint64_t s_inv_tmp;
    __shared__ uint32_t s_best_c;

    int32_t* s_buf1 = s_work_pair;
    int32_t* s_buf2 = s_work_pair + MAX_DIM;

    // The in-trunk attention (claude-485): one record, fresh rings, steps counted from 0.
    uint32_t attn_nb = (uint32_t)__popc(attn_mask);
    uint32_t attn_ring_mask = (1U << attn_ring_bits) - 1U;
    size_t attn_blk = attn_block_len(dim, stages);
    size_t attn_ring_stride = ((size_t)1 << attn_ring_bits) * ATTN_ENTRY;
    int32_t* attn_w32 = attn_ws32 + (size_t)r_idx * (attn_scr32_len(dim) + (size_t)attn_nb * attn_ring_stride);
    AttnScr attn_sc = attn_scr(attn_w32, attn_ws64 + (size_t)r_idx * ATTN_SCR64, dim);
    int32_t* attn_rings = attn_w32 + attn_scr32_len(dim);
    uint32_t attn_bos = 0U;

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
            attn_bos = t;
            kv_ms.start = kv_ms.n_entries;
            kv_ms.has_prev = false;
            kv_ms.reset_votes = true;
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

            if (((attn_mask >> l) & 1U) != 0U) {
                uint32_t ai = (uint32_t)__popc(attn_mask & ((1U << l) - 1U));
                uint32_t lo_step = (t - attn_bos >= ATTN_WINDOW) ? t - (ATTN_WINDOW - 1U) : attn_bos;
                block_attn_forward(s_buf6, attn_weights(weights + attn_off + (size_t)ai * attn_blk, dim, stages),
                                   attn_rings + (size_t)ai * attn_ring_stride, attn_ring_mask, t, lo_step, nullptr,
                                   attn_sc.picks, attn_sc, s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);
            }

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
                s_buf4
            );
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_x[d] = clamp_act(s_buf6[d] + s_buf5[d] + s_buf4[d]);
            }
            __syncthreads();
        }

        if (kv_on != 0U) {
            block_kv_read_forward(s_x, kv_wt, emb_row, kvw_rec, kv_ms, t, (uint32_t)toks[t], kv_copy,
                                  s_red128, &s_rms_tmp, &s_inv_tmp, dim, stages);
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

            block_head_dots_64(s_buf2, coarse_centroids, s_c_scores, dim, stages);
            uint32_t tgt_slot = (uint32_t)vocab_perm[(uint32_t)toks[t + 1U]];
            uint32_t tgt_c = tgt_slot >> 6;
            uint32_t tgt_f = tgt_slot & 63U;

            if (tid == 0U) {
                // The pointer (claude-459): greedy and mass read the mixed scores.
                if (kv_copy) {
                    kv_mix_level_dev(kvw_rec, t, vocab_perm, 0xFFFFFFFFU, s_c_scores, nullptr, kvw_rec.ccopy);
                }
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
                if (kv_copy) {
                    kv_mix_level_dev(kvw_rec, t, vocab_perm, tgt_c, s_f_scores, nullptr, kvw_rec.fcopy);
                }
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
                // Scores of `tgt_c` were mixed above; another cell's are mixed here.
                if (kv_copy && best_c != tgt_c) {
                    kv_mix_level_dev(kvw_rec, t, vocab_perm, best_c, s_f_scores, nullptr, kvw_rec.fcopy);
                }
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
