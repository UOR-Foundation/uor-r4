// Pure-integer AOT sm_89 CUDA kernels for Phase P5 mixed-mass Brier S1 training & evaluation.
// Zero non-integer types, zero matrix multiply / MMA, zero squashing ops, zero hardware variable division.

#include <cuda_runtime.h>
#include "kn_score_division.cuh"

using U8 = unsigned char;
using I8 = signed char;
using U16 = unsigned short;
using U32 = unsigned int;
using U64 = unsigned long long;
using I64 = long long;
using Wide = unsigned __int128;

constexpr U32 P4_VOCAB = 4096u;
constexpr U32 P4_MAX_CTX = 2048u;
constexpr U32 P4_MAX_PICK_POS = 2046u; // P4_MAX_CTX - 2
constexpr U32 P4_ORDERS = 11u;
constexpr U32 P4_EXPERTS = 22u;
constexpr U32 P4_BASE_BUCKETS = 880u;
constexpr U64 P4_Q16_ONE = 1ULL << 16;
constexpr U64 P4_Q48_ONE = 1ULL << 48;
constexpr U64 P4_KN_BASE = 1ULL << 36;
constexpr U64 P4_NORM_BUDGET = P4_Q48_ONE - (U64)P4_VOCAB;
constexpr U64 P4_UNIFORM_MASS = P4_Q48_ONE / (U64)P4_VOCAB;
constexpr U32 H4_ROOTS = 120u;
constexpr U32 TRI_CAP = 16384u;
constexpr U32 TRI_MASK = TRI_CAP - 1u;
constexpr U32 LCP_CAP = 16384u;
constexpr U32 LCP_MASK = LCP_CAP - 1u;
constexpr U32 NODE_CAP = 2048u;
constexpr U32 P5_S1_COORDS = P4_VOCAB * 4u;
constexpr U32 P5_MAX_ARMS = 5u;

struct OrderV3 {
    U64 parent_sb, parent_deg, parent_deg_esc, child_toks;
    U64 fol_sb, fol_deg, fol_deg_esc, fol_words, esc_sb, esc16, esc32;
    U32 contexts, followers, parent_contexts;
    U32 parent_deg_esc_len, fol_deg_esc_len, esc16_len, esc32_len;
    U32 _pad;
    U64 discounts[3];
};
static_assert(sizeof(OrderV3) == 144, "OrderV3 size");

struct S3DeviceView {
    const U8* token_h4;
    const U8* h4_shell;
    const U8* p_idx;
    const U8* p_blob;
    const U8* b_idx;
    const U8* b_blob;
    U32 p_ctx_len;
    U32 b_ctx_len;
};

struct S2DeviceView {
    const U8* idx[3];
    const U8* blob[3];
    U32 ctx_len[3];
    U32 _pad;
};

struct SlotStepCmd {
    U32 out_row;
    U16 tok;
    U16 target;
    U32 reset_record;
    U32 _pad;
};
static_assert(sizeof(SlotStepCmd) == 16, "SlotStepCmd ABI size");

struct EvalArmRecordOut {
    U64 all_brier_lo;
    U64 all_brier_hi;
    U64 all_bits_q12;
    U64 novel_brier_lo;
    U64 novel_brier_hi;
    U64 novel_bits_q12;
    U64 targets;
    U64 novel_targets;
};
static_assert(sizeof(EvalArmRecordOut) == 64, "EvalArmRecordOut ABI size");

struct EvalSpotOut {
    U32 rec_idx;
    U32 pos;
    U32 arm;
    U32 target;
    U64 brier_q32;
    U64 bits_q12;
    U32 pick_has;
    U32 pick_pos;
    U32 pick_dist;
    U32 pick_class;
    U32 pick_succ;
    U32 _pad;
};
static_assert(sizeof(EvalSpotOut) == 56, "EvalSpotOut ABI size");

// Per-block persistent causal session cache + 4-class non-Pick Q80 working arrays (~580 KB / block).
struct P5SlotScratch {
    U32 uni_w[P4_VOCAB];
    U16 uni_touched[P4_VOCAB];
    U8 uni_seen[P4_VOCAB];
    U32 uni_touched_len;
    U32 rec_len;
    U64 uni_total;
    U16 rec_tokens[P4_MAX_CTX];

    U32 bi_head[P4_VOCAB];
    U16 bi_touched[P4_VOCAB];
    U32 bi_touched_len;
    U32 bi_node_used;
    U16 bi_tok[NODE_CAP];
    U16 bi_cnt[NODE_CAP];
    U32 bi_next[NODE_CAP];

    U32 tri_keys[TRI_CAP];
    U32 tri_head[TRI_CAP];
    U32 tri_touched[NODE_CAP];
    U32 tri_touched_len;
    U32 tri_node_used;
    U16 tri_tok[NODE_CAP];
    U16 tri_cnt[NODE_CAP];
    U32 tri_next[NODE_CAP];

    U64 lcp_keys[LCP_CAP];
    U32 lcp_slots[LCP_CAP];
    U32 lcp_touched[NODE_CAP];
    U32 lcp_touched_len;
    U32 lcp_list_used;
    U16 lcp_lists[NODE_CAP * 9u];

    U16 history[P4_MAX_CTX];
    U32 history_len;
    U32 _pad0;

    U64 kn_mass[P4_VOCAB];
    U64 acc_lo[4][P4_VOCAB];
    U32 acc_hi[4][P4_VOCAB];
};
static_assert(sizeof(P5SlotScratch) <= 786432, "P5SlotScratch exceeds host P5_SLOT_SCRATCH_BYTES");

__device__ __forceinline__ U16 rd16(const U8* p) {
    return (U16)p[0] | ((U16)p[1] << 8);
}

__device__ __forceinline__ U32 rd24(const U8* p) {
    return (U32)p[0] | ((U32)p[1] << 8) | ((U32)p[2] << 16);
}

__device__ __forceinline__ U32 rd32(const U8* p) {
    return (U32)p[0] | ((U32)p[1] << 8) | ((U32)p[2] << 16) | ((U32)p[3] << 24);
}

__device__ __forceinline__ U64 mul_div_u64(U64 a, U64 b, U64 denom) {
    if (a == 0ULL || b == 0ULL || denom == 0ULL) return 0ULL;
    return (U64)kn_score_division::divide((Wide)a * (Wide)b, denom);
}

__device__ __forceinline__ void add_u96(U64& lo, U32& hi, Wide val) {
    U64 v_lo = (U64)val;
    U32 v_hi = (U32)(val >> 64);
    U64 n_lo = lo + v_lo;
    U32 carry = (n_lo < lo) ? 1u : 0u;
    lo = n_lo;
    hi = hi + v_hi + carry;
}

__device__ __forceinline__ void add_u128_u64(U64& lo, U64& hi, U64 v) {
    U64 n_lo = lo + v;
    if (n_lo < lo) hi += 1ULL;
    lo = n_lo;
}

__device__ __forceinline__ U64 clamp_q48_from_acc(U64 lo, U32 hi) {
    Wide full = (((Wide)hi) << 64) | (Wide)lo;
    Wide shifted = full >> 32;
    if (shifted > (Wide)P4_Q48_ONE) return P4_Q48_ONE;
    U64 q48 = (U64)shifted;
    return (q48 < 1ULL) ? 1ULL : q48;
}

__device__ __forceinline__ U64 brier_term_from_q48(U64 q48, bool is_target) {
    U64 p_q16 = q48 >> 32;
    if (p_q16 > P4_Q16_ONE) p_q16 = P4_Q16_ONE;
    if (is_target) {
        U64 err = P4_Q16_ONE - p_q16;
        return err * err;
    }
    return p_q16 * p_q16;
}

__device__ __forceinline__ U64 bits_q12_dev(U64 mass) {
    if (mass == 0ULL) return 48ULL * 4096ULL;
    if (mass > P4_Q48_ONE) mass = P4_Q48_ONE;
    U32 exponent = 63u - (U32)__clzll((long long)mass);
    U64 normalized = mass << (63u - exponent);
    U64 fraction = 0ULL;
    for (int r = 0; r < 12; ++r) {
        Wide sq = (Wide)normalized * (Wide)normalized;
        Wide doubled = sq >> 63;
        fraction <<= 1;
        if (doubled >= ((Wide)1 << 64)) {
            fraction |= 1ULL;
            normalized = (U64)(doubled >> 1);
        } else {
            normalized = (U64)doubled;
        }
    }
    U64 integer = (U64)(48u - exponent);
    U64 capped = (fraction > 4095ULL) ? 4095ULL : fraction;
    return integer * 4096ULL - capped;
}

// ---------- UORKNC03 helpers (verbatim p4_kernels.cu) ----------

__device__ __forceinline__ bool find_esc_deg(const U8* esc, U32 count, U32 idx, U32& out_deg) {
    U32 left = 0u, right = count;
    while (left < right) {
        const U32 mid = left + ((right - left) >> 1);
        const U32 k = rd32(esc + (U64)mid * 6u);
        if (k < idx) left = mid + 1u;
        else right = mid;
    }
    if (left < count) {
        const U8* p = esc + (U64)left * 6u;
        if (rd32(p) == idx) {
            out_deg = (U32)rd16(p + 4);
            return true;
        }
    }
    return false;
}

__device__ __forceinline__ bool span_from_sb(
    const U8* sb, const U8* deg, const U8* esc, U32 esc_len,
    U32 idx, U32 total_items, U32 bias, U32& out_start, U32& out_end
) {
    if (idx >= total_items) return false;
    const U32 block = idx >> 6;
    U32 off = rd32(sb + (U64)block * 4u);
    const U32 base_idx = block << 6;
    for (U32 j = base_idx; j < idx; ++j) {
        const U32 d = (U32)deg[j];
        if (d < 255u) off += d + bias;
        else {
            U32 v = 0u;
            if (!find_esc_deg(esc, esc_len, j, v)) return false;
            off += v;
        }
    }
    U32 self_deg = (U32)deg[idx];
    if (self_deg < 255u) self_deg += bias;
    else {
        if (!find_esc_deg(esc, esc_len, idx, self_deg)) return false;
    }
    out_start = off;
    out_end = off + self_deg;
    return true;
}

__device__ __forceinline__ U16 child_tok_at(const U8* child_toks, U32 idx) {
    const U64 base_off = (U64)(idx >> 1) * 3u;
    if ((idx & 1u) == 0u) {
        return (U16)child_toks[base_off] | ((U16)(child_toks[base_off + 1] & 0x0fu) << 8);
    }
    return ((U16)child_toks[base_off + 1] >> 4) | ((U16)child_toks[base_off + 2] << 4);
}

__device__ __forceinline__ bool find_child(
    const U8* artifact, const OrderV3& d, U32 parent_idx, U16 tok, U32& out_ctx
) {
    U32 start = 0u, end = 0u;
    if (!span_from_sb(
            artifact + d.parent_sb,
            artifact + d.parent_deg,
            artifact + d.parent_deg_esc,
            d.parent_deg_esc_len,
            parent_idx,
            d.parent_contexts,
            0u,
            start,
            end)) {
        return false;
    }
    const U8* ctoks = artifact + d.child_toks;
    U32 left = start, right = end;
    while (left < right) {
        const U32 mid = left + ((right - left) >> 1);
        if (child_tok_at(ctoks, mid) < tok) left = mid + 1u;
        else right = mid;
    }
    if (left < end && child_tok_at(ctoks, left) == tok) {
        out_ctx = left;
        return true;
    }
    return false;
}

__device__ __forceinline__ void decode_inline(bool shared, U32 code, U32& raw, U32& kn) {
    if (shared) {
        raw = code + 1u;
        kn = raw;
        return;
    }
    switch (code) {
        case 0:  raw = 1; kn = 1; break;
        case 1:  raw = 2; kn = 1; break;
        case 2:  raw = 2; kn = 2; break;
        case 3:  raw = 3; kn = 1; break;
        case 4:  raw = 3; kn = 2; break;
        case 5:  raw = 3; kn = 3; break;
        case 6:  raw = 4; kn = 1; break;
        case 7:  raw = 4; kn = 2; break;
        case 8:  raw = 4; kn = 3; break;
        case 9:  raw = 4; kn = 4; break;
        case 10: raw = 5; kn = 1; break;
        case 11: raw = 5; kn = 2; break;
        case 12: raw = 5; kn = 3; break;
        case 13: raw = 6; kn = 1; break;
        default: raw = 6; kn = 2; break;
    }
}

__device__ __forceinline__ bool find_esc32(
    const U8* esc32, U32 esc32_len, bool shared, U32 follower_idx, U32& raw, U32& kn
) {
    const U32 stride = shared ? 8u : 12u;
    U32 left = 0u, right = esc32_len;
    while (left < right) {
        const U32 mid = left + ((right - left) >> 1);
        const U32 k = rd32(esc32 + (U64)mid * stride);
        if (k < follower_idx) left = mid + 1u;
        else right = mid;
    }
    if (left < esc32_len) {
        const U8* p = esc32 + (U64)left * stride;
        if (rd32(p) == follower_idx) {
            raw = rd32(p + 4);
            kn = shared ? raw : rd32(p + 8);
            return true;
        }
    }
    return false;
}

__device__ __forceinline__ bool decode_v3_follower(
    const U8* artifact, const OrderV3& d, bool shared, U32 f, U32& esc_rank,
    U16& out_tok, U32& out_raw, U32& out_kn
) {
    const U16 w = rd16(artifact + d.fol_words + (U64)f * 2u);
    out_tok = w >> 4;
    const U32 code = (U32)(w & 0x0fu);
    if (code < 15u) {
        decode_inline(shared, code, out_raw, out_kn);
        return true;
    }
    if (esc_rank >= d.esc16_len) return false;
    const U8* e16 = artifact + d.esc16;
    const U8* e32 = artifact + d.esc32;
    if (shared) {
        const U16 r16 = rd16(e16 + (U64)esc_rank * 2u);
        if (r16 != 0u) {
            out_raw = (U32)r16;
            out_kn = out_raw;
        } else if (!find_esc32(e32, d.esc32_len, true, f, out_raw, out_kn)) {
            return false;
        }
    } else {
        const U16 r16 = rd16(e16 + (U64)esc_rank * 4u);
        const U16 k16 = rd16(e16 + (U64)esc_rank * 4u + 2u);
        if (r16 != 0u) {
            if (k16 == 0u) return false;
            out_raw = (U32)r16;
            out_kn = (U32)k16;
        } else if (k16 != 0u || !find_esc32(e32, d.esc32_len, false, f, out_raw, out_kn)) {
            return false;
        }
    }
    ++esc_rank;
    return true;
}

// ---------- Compact UORS3C01 & UORS2C01 helpers ----------

__device__ __forceinline__ bool bsearch_compact_slice(
    const U8* idx_bytes, U32 ctx_len, U32 key_bytes, U32 target_key,
    U32& out_start, U32& out_end
) {
    if (ctx_len == 0u) return false;
    const U32 stride = key_bytes + 4u;
    U32 lo = 0u, hi = ctx_len;
    while (lo < hi) {
        const U32 mid = lo + ((hi - lo) >> 1);
        const U64 off = (U64)mid * (U64)stride;
        U32 mk = 0u;
        if (key_bytes == 2u) mk = (U32)rd16(idx_bytes + off);
        else if (key_bytes == 3u) mk = rd24(idx_bytes + off);
        else mk = rd32(idx_bytes + off);
        if (mk == target_key) {
            out_start = rd32(idx_bytes + off + key_bytes);
            if (mid + 1u < ctx_len) {
                out_end = rd32(idx_bytes + (U64)(mid + 1u) * (U64)stride + key_bytes);
            } else {
                out_end = rd32(idx_bytes + (U64)ctx_len * (U64)stride);
            }
            return true;
        } else if (mk < target_key) {
            lo = mid + 1u;
        } else {
            hi = mid;
        }
    }
    return false;
}

__device__ __forceinline__ void decode_compact_row_dev(
    const U8* blob, U32& pos, U16& out_tok, U64& out_weight
) {
    const U16 hdr = rd16(blob + pos);
    pos += 2u;
    out_tok = hdr & 0x0FFFu;
    const U16 tag = hdr >> 12;
    U32 count = 0u;
    if (tag <= 12u) {
        count = (U32)tag + 1u;
    } else if (tag == 13u) {
        count = (U32)blob[pos];
        pos += 1u;
    } else if (tag == 14u) {
        count = (U32)rd16(blob + pos);
        pos += 2u;
    } else {
        count = rd32(blob + pos);
        pos += 4u;
    }
    const I8 err_i8 = (I8)blob[pos];
    pos += 1u;
    I64 scale = 128LL + (I64)err_i8;
    if (scale < 1LL) scale = 1LL;
    out_weight = (U64)count * (U64)scale;
}

__device__ __forceinline__ U32 golden_shell_pkey_dev(
    const U8* token_h4, const U8* h4_shell, const U16* prefix, U32 len
) {
    if (len == 0u) return 0u;
    const U16 last_tok = prefix[len - 1u];
    const U32 clast = (last_tok < P4_VOCAB) ? (U32)token_h4[last_tok] : 0u;
    if (clast >= H4_ROOTS) return (U32)last_tok;
    U32 s[4] = {0u, 0u, 0u, 0u};
    for (U32 idx = 0u; idx < 4u; ++idx) {
        const U32 lag = idx + 1u;
        if (len > lag) {
            const U16 prev = prefix[len - 1u - lag];
            const U32 cp = (prev < P4_VOCAB) ? (U32)token_h4[prev] : 0u;
            if (cp < H4_ROOTS) {
                s[idx] = (U32)h4_shell[cp * H4_ROOTS + clast];
            }
        }
    }
    const U32 pk = ((s[0] * 9u + s[1]) * 9u + s[2]) * 9u + s[3];
    return (pk << 16) | (U32)last_tok;
}

__device__ __forceinline__ U64 pack_skip_key_dev(U8 fam, U16 p1, U16 p2, U16 p3, U16 p4) {
    const U64 f = (U64)fam << 48;
    if (fam == 0u) return f | (U64)(p2 & 0x0FFFu);
    if (fam == 1u) return f | ((U64)(p3 & 0x0FFFu) << 12) | (U64)(p1 & 0x0FFFu);
    if (fam == 2u) return f | ((U64)(p4 & 0x0FFFu) << 12) | (U64)(p1 & 0x0FFFu);
    return f;
}

// ---------- CausalSessionCache device state (exact match to p4_serving.rs) ----------

__device__ __forceinline__ U32 hash_u32_dev(U32 k) {
    return k * 0x9E3779B1u;
}

__device__ __forceinline__ U32 hash_u64_dev(U64 k) {
    return (U32)((k * 0x9E3779B97F4A7C15ULL) >> 48);
}

__device__ void cache_init_full_parallel(P5SlotScratch* st) {
    for (U32 i = threadIdx.x; i < P4_VOCAB; i += blockDim.x) {
        st->uni_w[i] = 0u;
        st->uni_seen[i] = 0u;
        st->bi_head[i] = 0xFFFFFFFFu;
    }
    for (U32 i = threadIdx.x; i < TRI_CAP; i += blockDim.x) {
        st->tri_keys[i] = 0xFFFFFFFFu;
        st->tri_head[i] = 0xFFFFFFFFu;
    }
    for (U32 i = threadIdx.x; i < LCP_CAP; i += blockDim.x) {
        st->lcp_keys[i] = 0xFFFFFFFFFFFFFFFFULL;
        st->lcp_slots[i] = 0xFFFFFFFFu;
    }
    if (threadIdx.x == 0u) {
        st->uni_touched_len = 0u;
        st->rec_len = 0u;
        st->uni_total = 0ULL;
        st->bi_touched_len = 0u;
        st->bi_node_used = 0u;
        st->tri_touched_len = 0u;
        st->tri_node_used = 0u;
        st->lcp_touched_len = 0u;
        st->lcp_list_used = 0u;
        st->history_len = 0u;
    }
}

__device__ void cache_reset_record_t0(P5SlotScratch* st) {
    for (U32 i = 0u; i < st->uni_touched_len; ++i) {
        U16 t = st->uni_touched[i];
        st->uni_w[t] = 0u;
        st->uni_seen[t] = 0u;
    }
    st->uni_touched_len = 0u;
    st->uni_total = 0ULL;
    st->rec_len = 0u;

    for (U32 i = 0u; i < st->bi_touched_len; ++i) {
        st->bi_head[st->bi_touched[i]] = 0xFFFFFFFFu;
    }
    st->bi_touched_len = 0u;
    st->bi_node_used = 0u;

    for (U32 i = 0u; i < st->tri_touched_len; ++i) {
        U32 idx = st->tri_touched[i];
        st->tri_keys[idx] = 0xFFFFFFFFu;
        st->tri_head[idx] = 0xFFFFFFFFu;
    }
    st->tri_touched_len = 0u;
    st->tri_node_used = 0u;

    for (U32 i = 0u; i < st->lcp_touched_len; ++i) {
        U32 idx = st->lcp_touched[i];
        st->lcp_keys[idx] = 0xFFFFFFFFFFFFFFFFULL;
        st->lcp_slots[idx] = 0xFFFFFFFFu;
    }
    st->lcp_touched_len = 0u;
    st->lcp_list_used = 0u;
}

__device__ U32 cache_find_tri_idx(const P5SlotScratch* st, U32 key) {
    U32 idx = hash_u32_dev(key) & TRI_MASK;
    for (;;) {
        U32 k = st->tri_keys[idx];
        if (k == key) return idx;
        if (k == 0xFFFFFFFFu) return 0xFFFFFFFFu;
        idx = (idx + 1u) & TRI_MASK;
    }
}

__device__ U32 cache_find_lcp_slot(const P5SlotScratch* st, U64 key) {
    U32 idx = hash_u64_dev(key) & LCP_MASK;
    for (;;) {
        U64 k = st->lcp_keys[idx];
        if (k == key) return st->lcp_slots[idx];
        if (k == 0xFFFFFFFFFFFFFFFFULL) return 0xFFFFFFFFu;
        idx = (idx + 1u) & LCP_MASK;
    }
}

__device__ void cache_observe_token_t0(P5SlotScratch* st, U16 tok) {
    if (tok == 0u) {
        cache_reset_record_t0(st);
        return;
    }
    if (tok >= P4_VOCAB) return;
    const U32 pos = st->rec_len;
    if (pos > 0u && ((pos & 63u) == 0u)) {
        U64 new_tot = 0ULL;
        for (U32 i = 0u; i < st->uni_touched_len; ++i) {
            U16 t = st->uni_touched[i];
            U32 nv = st->uni_w[t] >> 1;
            st->uni_w[t] = nv;
            new_tot += (U64)nv;
        }
        st->uni_total = new_tot;
    }
    if (st->uni_seen[tok] == 0u) {
        st->uni_seen[tok] = 1u;
        if (st->uni_touched_len < P4_VOCAB) {
            st->uni_touched[st->uni_touched_len++] = tok;
        }
    }
    U32 cur_w = st->uni_w[tok];
    st->uni_w[tok] = (cur_w > 0xFFFFFFFFu - 64u) ? 0xFFFFFFFFu : (cur_w + 64u);
    st->uni_total += 64ULL;

    if (pos >= 1u) {
        U16 p1 = st->rec_tokens[pos - 1u];
        U32 h = st->bi_head[p1];
        if (h == 0xFFFFFFFFu) {
            st->bi_touched[st->bi_touched_len++] = p1;
        }
        bool found = false;
        for (U32 cur = h; cur != 0xFFFFFFFFu; cur = st->bi_next[cur]) {
            if (st->bi_tok[cur] == tok) {
                if (st->bi_cnt[cur] < 0xFFFFu) st->bi_cnt[cur] += 1u;
                found = true;
                break;
            }
        }
        if (!found && st->bi_node_used < NODE_CAP) {
            U32 nid = st->bi_node_used++;
            st->bi_tok[nid] = tok;
            st->bi_cnt[nid] = 1u;
            st->bi_next[nid] = h;
            st->bi_head[p1] = nid;
        }
    }

    if (pos >= 2u && st->tri_touched_len * 4u < TRI_CAP * 3u) {
        U16 p2 = st->rec_tokens[pos - 2u];
        U16 p1 = st->rec_tokens[pos - 1u];
        U32 tkey = ((U32)p2 << 12) | (U32)p1;
        U32 idx = hash_u32_dev(tkey) & TRI_MASK;
        for (;;) {
            U32 k = st->tri_keys[idx];
            if (k == tkey) break;
            if (k == 0xFFFFFFFFu) {
                st->tri_keys[idx] = tkey;
                st->tri_head[idx] = 0xFFFFFFFFu;
                st->tri_touched[st->tri_touched_len++] = idx;
                break;
            }
            idx = (idx + 1u) & TRI_MASK;
        }
        U32 h = st->tri_head[idx];
        bool found = false;
        for (U32 cur = h; cur != 0xFFFFFFFFu; cur = st->tri_next[cur]) {
            if (st->tri_tok[cur] == tok) {
                if (st->tri_cnt[cur] < 0xFFFFu) st->tri_cnt[cur] += 1u;
                found = true;
                break;
            }
        }
        if (!found && st->tri_node_used < NODE_CAP) {
            U32 nid = st->tri_node_used++;
            st->tri_tok[nid] = tok;
            st->tri_cnt[nid] = 1u;
            st->tri_next[nid] = h;
            st->tri_head[idx] = nid;
        }
    }

    if (pos >= 3u && st->lcp_touched_len * 4u < LCP_CAP * 3u) {
        U16 p3 = st->rec_tokens[pos - 3u];
        U16 p2 = st->rec_tokens[pos - 2u];
        U16 p1 = st->rec_tokens[pos - 1u];
        U64 lkey = ((U64)p3 << 24) | ((U64)p2 << 12) | (U64)p1;
        U32 idx = hash_u64_dev(lkey) & LCP_MASK;
        U32 slot = 0xFFFFFFFFu;
        for (;;) {
            U64 k = st->lcp_keys[idx];
            if (k == lkey) {
                slot = st->lcp_slots[idx];
                break;
            }
            if (k == 0xFFFFFFFFFFFFFFFFULL) {
                slot = st->lcp_list_used++;
                st->lcp_keys[idx] = lkey;
                st->lcp_slots[idx] = slot;
                st->lcp_touched[st->lcp_touched_len++] = idx;
                st->lcp_lists[slot * 9u] = 0u;
                break;
            }
            idx = (idx + 1u) & LCP_MASK;
        }
        if (slot < NODE_CAP) {
            U16* arr = st->lcp_lists + slot * 9u;
            U16 cnt = arr[0];
            if (cnt < 8u) {
                arr[0] = cnt + 1u;
                arr[1u + cnt] = (U16)pos;
            } else {
                for (U32 k = 1u; k < 8u; ++k) arr[k] = arr[k + 1u];
                arr[8] = (U16)pos;
            }
        }
    }

    if (pos < P4_MAX_CTX) {
        st->rec_tokens[pos] = tok;
        st->rec_len = pos + 1u;
    }
}

__device__ void history_observe_t0(P5SlotScratch* st, U16 tok) {
    if (tok == 0u) {
        st->history[0] = 0u;
        st->history_len = 1u;
        cache_reset_record_t0(st);
        return;
    }
    if (st->history_len == P4_MAX_CTX) {
        for (U32 i = 1u; i < P4_MAX_CTX; ++i) {
            st->history[i - 1u] = st->history[i];
        }
        st->history[P4_MAX_CTX - 1u] = tok;
        cache_reset_record_t0(st);
        for (U32 i = 0u; i < P4_MAX_CTX; ++i) {
            cache_observe_token_t0(st, st->history[i]);
        }
        return;
    }
    st->history[st->history_len++] = tok;
    cache_observe_token_t0(st, tok);
}

// ---------- Shared memory layout for 4-class non-Pick P4 evaluation ----------

struct P5StepShared {
    U32 active_orders;
    U32 f_start[P4_ORDERS];
    U32 f_end[P4_ORDERS];
    U64 raw_tot[P4_ORDERS];
    U64 adj_tot[P4_ORDERS];
    U64 gamma[P4_ORDERS];
    U32 highest_order;
    U32 plain_b;
    U32 cache_hs;
    U32 n_pc;     // 1 when len < 3 (slot 0 = pc 0), 4 when len >= 3 (slots 0..4 = pc 1..5)
    U32 pc_base;  // 0 when len < 3, 1 when len >= 3
    U32 err_flag;
    U64 w[4][P4_EXPERTS];
    U64 base_brier[4];

    U32 s3_pkey;
    U16 s3_bk;
    U8 s3_hit_kind;
    U8 s2_hit_mask;
    U64 s3_def;
    U32 s3_slice_start;
    U32 s3_slice_end;
    U64 s2_def[3];
    U32 s2_start[3];
    U32 s2_end[3];
    U64 cache_def[4];
    U32 tri_idx;
    U32 lcp_slot;
    U64 eff_total_tmp;

    U64 red_u64_a[256];
    U64 red_u64_b[256];
    U32 red_u32_a[256];
    U32 red_u32_b[256];
    U32 red_u32_c[256];
};

// Compute exact non-Pick Q80 accumulators across all relevant pick classes
// (`pc = 0` when len < 3; `pc = 1, 2, 3, 4` when len >= 3) and exact `base_brier[s]`
// wrt `target`, in ONE single sweep over UORKNC03, S3, S2-skip, and CausalSessionCache.
__device__ void p5_eval_nonpick_dev(
    P5SlotScratch* st,
    P5StepShared& sh,
    U16 target,
    const U8* knc_artifact,
    const OrderV3* orders,
    U32 order_count,
    const S3DeviceView& s3,
    const S2DeviceView& s2,
    const U64* s6_weights
) {
    const U32 tid = threadIdx.x;
    const U32 len = st->history_len;
    const U16* prefix = st->history;

    if (tid == 0u) {
        sh.err_flag = 0u;
        sh.n_pc = (len < 3u) ? 1u : 4u;
        sh.pc_base = (len < 3u) ? 0u : 1u;

        U32 max_k = (len + 1u < order_count) ? (len + 1u) : order_count;
        U32 ctx_idx = 0u;
        U32 active = 0u;
        for (U32 k = 0u; k < max_k; ++k) {
            const OrderV3& d = orders[k];
            if (k == 0u) {
                if (d.contexts == 0u) break;
                ctx_idx = 0u;
            } else {
                U16 ctok = prefix[len - k];
                U32 next_ctx = 0u;
                if (!find_child(knc_artifact, d, ctx_idx, ctok, next_ctx)) break;
                ctx_idx = next_ctx;
            }
            U32 fs = 0u, fe = 0u;
            if (!span_from_sb(
                    knc_artifact + d.fol_sb,
                    knc_artifact + d.fol_deg,
                    knc_artifact + d.fol_deg_esc,
                    d.fol_deg_esc_len,
                    ctx_idx,
                    d.contexts,
                    1u,
                    fs,
                    fe) ||
                fe <= fs || fe > d.followers) {
                sh.err_flag = 1u;
                break;
            }
            sh.f_start[k] = fs;
            sh.f_end[k] = fe;
            active = k + 1u;
        }
        sh.active_orders = active;

        U32 pkey = golden_shell_pkey_dev(s3.token_h4, s3.h4_shell, prefix, len);
        U16 bk = (U16)(pkey >> 16);
        sh.s3_pkey = pkey;
        sh.s3_bk = bk;
        U32 sl_s = 0u, sl_e = 0u;
        if (bsearch_compact_slice(s3.p_idx, s3.p_ctx_len, 4u, pkey, sl_s, sl_e)) {
            sh.s3_hit_kind = 0u;
            sh.s3_def = 1ULL;
            sh.s3_slice_start = sl_s;
            sh.s3_slice_end = sl_e;
        } else if (bsearch_compact_slice(s3.b_idx, s3.b_ctx_len, 2u, (U32)bk, sl_s, sl_e)) {
            sh.s3_hit_kind = 1u;
            sh.s3_def = 1ULL;
            sh.s3_slice_start = sl_s;
            sh.s3_slice_end = sl_e;
        } else {
            U16 pk_mod = bk % 6561u;
            int coords[4];
            coords[3] = (int)(pk_mod % 9u);
            U16 rem = pk_mod / 9u;
            coords[2] = (int)(rem % 9u);
            rem /= 9u;
            coords[1] = (int)(rem % 9u);
            coords[0] = (int)(rem / 9u);
            bool any_nbr = false;
            U32 ncnt = 0u;
            for (int dim = 0; dim < 4 && ncnt < 7u; ++dim) {
                for (int dc = -1; dc <= 1 && ncnt < 7u; dc += 2) {
                    int nv = coords[dim] + dc;
                    if (nv >= 0 && nv <= 8) {
                        ++ncnt;
                        int t0 = (dim == 0) ? nv : coords[0];
                        int t1 = (dim == 1) ? nv : coords[1];
                        int t2 = (dim == 2) ? nv : coords[2];
                        int t3 = (dim == 3) ? nv : coords[3];
                        U32 nbk = (U32)(((t0 * 9 + t1) * 9 + t2) * 9 + t3);
                        U32 ns = 0u, ne = 0u;
                        if (bsearch_compact_slice(s3.b_idx, s3.b_ctx_len, 2u, nbk, ns, ne)) {
                            any_nbr = true;
                        }
                    }
                }
            }
            if (any_nbr) {
                sh.s3_hit_kind = 2u;
                sh.s3_def = 1ULL;
            } else {
                sh.s3_hit_kind = 3u;
                sh.s3_def = P4_UNIFORM_MASS;
            }
            sh.s3_slice_start = 0u;
            sh.s3_slice_end = 0u;
        }

        U16 p1 = (len >= 1u) ? prefix[len - 1u] : 0u;
        U16 p2 = (len >= 2u) ? prefix[len - 2u] : 0u;
        U16 p3 = (len >= 3u) ? prefix[len - 3u] : 0u;
        U16 p4 = (len >= 4u) ? prefix[len - 4u] : 0u;
        U8 s2_mask = 0u;
        for (U32 fam = 0u; fam < 3u; ++fam) {
            U64 sk = pack_skip_key_dev((U8)fam, p1, p2, p3, p4);
            U32 lo24 = (U32)(sk & 0xFFFFFFULL);
            U32 ss = 0u, se = 0u;
            if (bsearch_compact_slice(s2.idx[fam], s2.ctx_len[fam], 3u, lo24, ss, se)) {
                s2_mask |= (U8)(1u << fam);
                sh.s2_def[fam] = 1ULL;
                sh.s2_start[fam] = ss;
                sh.s2_end[fam] = se;
            } else {
                sh.s2_def[fam] = P4_UNIFORM_MASS;
                sh.s2_start[fam] = 0u;
                sh.s2_end[fam] = 0u;
            }
        }
        sh.s2_hit_mask = s2_mask;

        const U32 rlen = st->rec_len;
        sh.cache_def[0] = (st->uni_total == 0ULL) ? P4_UNIFORM_MASS : 1ULL;
        bool hit_bi = (rlen >= 1u && st->bi_head[st->rec_tokens[rlen - 1u]] != 0xFFFFFFFFu);
        sh.cache_def[1] = hit_bi ? 1ULL : P4_UNIFORM_MASS;

        U32 tri_idx = 0xFFFFFFFFu;
        if (rlen >= 2u) {
            U32 tkey = ((U32)st->rec_tokens[rlen - 2u] << 12) | (U32)st->rec_tokens[rlen - 1u];
            tri_idx = cache_find_tri_idx(st, tkey);
        }
        bool hit_tri = (tri_idx != 0xFFFFFFFFu);
        sh.tri_idx = tri_idx;
        sh.cache_def[2] = hit_tri ? 1ULL : P4_UNIFORM_MASS;

        U32 lcp_slot = 0xFFFFFFFFu;
        bool hit_lcp = false;
        if (rlen >= 3u) {
            U64 lkey = ((U64)st->rec_tokens[rlen - 3u] << 24)
                     | ((U64)st->rec_tokens[rlen - 2u] << 12)
                     | (U64)st->rec_tokens[rlen - 1u];
            lcp_slot = cache_find_lcp_slot(st, lkey);
            if (lcp_slot != 0xFFFFFFFFu && st->lcp_lists[lcp_slot * 9u] > 0u) {
                hit_lcp = true;
            }
        }
        sh.lcp_slot = hit_lcp ? lcp_slot : 0xFFFFFFFFu;
        sh.cache_def[3] = hit_lcp ? 1ULL : P4_UNIFORM_MASS;
        sh.cache_hs = (hit_tri || hit_lcp) ? 2u : (hit_bi ? 1u : 0u);
    }
    __syncthreads();
    if (sh.err_flag != 0u) return;

    // Pass 1 over active UORKNC03 orders
    for (U32 k = 0u; k < sh.active_orders; ++k) {
        const OrderV3& d = orders[k];
        const bool shared = (k == (order_count - 1u));
        const U32 fs = sh.f_start[k];
        const U32 fe = sh.f_end[k];
        const U32 b_first = fs >> 6;
        const U32 b_last = (fe - 1u) >> 6;
        const U32 n_blocks = b_last - b_first + 1u;
        const U8* fwords = knc_artifact + d.fol_words;
        const U8* esc_sb = knc_artifact + d.esc_sb;

        U64 l_raw = 0ULL;
        U64 l_adj = 0ULL;
        U32 l_n1 = 0u;
        U32 l_n2 = 0u;
        U32 l_n3 = 0u;
        for (U32 bi = tid; bi < n_blocks; bi += blockDim.x) {
            const U32 blk = b_first + bi;
            const U32 blk_base = blk << 6;
            U32 esc_rank = rd32(esc_sb + (U64)blk * 4u);
            const U32 lo = (bi == 0u) ? fs : blk_base;
            const U32 hi = (blk_base + 64u < fe) ? (blk_base + 64u) : fe;
            if (bi == 0u) {
                for (U32 j = blk_base; j < fs; ++j) {
                    if ((rd16(fwords + (U64)j * 2u) & 0x0fu) == 15u) ++esc_rank;
                }
            }
            for (U32 f = lo; f < hi; ++f) {
                U16 tok = 0u;
                U32 raw = 0u, kn = 0u;
                if (!decode_v3_follower(knc_artifact, d, shared, f, esc_rank, tok, raw, kn)) {
                    sh.err_flag = 2u;
                    break;
                }
                l_raw += (U64)raw;
                l_adj += (U64)kn;
                if (kn == 1u) ++l_n1;
                else if (kn == 2u) ++l_n2;
                else ++l_n3;
            }
        }
        sh.red_u64_a[tid] = l_raw;
        sh.red_u64_b[tid] = l_adj;
        sh.red_u32_a[tid] = l_n1;
        sh.red_u32_b[tid] = l_n2;
        sh.red_u32_c[tid] = l_n3;
        __syncthreads();
        for (U32 s = 128u; s > 0u; s >>= 1) {
            if (tid < s) {
                sh.red_u64_a[tid] += sh.red_u64_a[tid + s];
                sh.red_u64_b[tid] += sh.red_u64_b[tid + s];
                sh.red_u32_a[tid] += sh.red_u32_a[tid + s];
                sh.red_u32_b[tid] += sh.red_u32_b[tid + s];
                sh.red_u32_c[tid] += sh.red_u32_c[tid + s];
            }
            __syncthreads();
        }
        if (tid == 0u) {
            U64 rt = sh.red_u64_a[0];
            U64 at = sh.red_u64_b[0];
            sh.raw_tot[k] = rt;
            sh.adj_tot[k] = at;
            Wide num = (Wide)d.discounts[0] * (Wide)sh.red_u32_a[0]
                     + (Wide)d.discounts[1] * (Wide)sh.red_u32_b[0]
                     + (Wide)d.discounts[2] * (Wide)sh.red_u32_c[0];
            sh.gamma[k] = (U64)kn_score_division::divide(num, at);
        }
        __syncthreads();
        if (sh.err_flag != 0u) return;
    }

    // Load weights w[0..n_pc][0..22]
    if (tid == 0u) {
        U32 h = 0u;
        bool any_h = false;
        for (U32 k = 0u; k < sh.active_orders; ++k) {
            if (sh.raw_tot[k] > 0ULL) {
                h = k;
                any_h = true;
            }
        }
        if (!any_h) {
            sh.err_flag = 3u;
        } else {
            sh.highest_order = h;
            U32 log2_h = 63u - (U32)__clzll((long long)sh.raw_tot[h]);
            if (log2_h > 15u) log2_h = 15u;
            U32 plain_b = h * 16u + log2_h;
            sh.plain_b = plain_b;
            for (U32 s = 0u; s < sh.n_pc; ++s) {
                U32 pc = sh.pc_base + s;
                U32 b2640 = sh.cache_hs * P4_BASE_BUCKETS + pc * 176u + plain_b;
                const U64* w_row = s6_weights + (U64)b2640 * (U64)P4_EXPERTS;
                for (U32 e = 0u; e < P4_EXPERTS; ++e) {
                    sh.w[s][e] = w_row[e];
                }
            }
        }
    }
    __syncthreads();
    if (sh.err_flag != 0u) return;

    const U32 n_pc = sh.n_pc;

    // Initialize acc[0..n_pc][1..4095] and kn_mass[1..4095]
    {
        U64 b_lo[4];
        U32 b_hi[4];
        for (U32 s = 0u; s < n_pc; ++s) {
            Wide base_acc = (Wide)sh.w[s][12] * (Wide)P4_KN_BASE
                          + (Wide)sh.w[s][14] * (Wide)sh.s3_def
                          + (Wide)sh.w[s][15] * (Wide)sh.s2_def[0]
                          + (Wide)sh.w[s][16] * (Wide)sh.s2_def[1]
                          + (Wide)sh.w[s][17] * (Wide)sh.s2_def[2]
                          + (Wide)sh.w[s][18] * (Wide)sh.cache_def[0]
                          + (Wide)sh.w[s][19] * (Wide)sh.cache_def[1]
                          + (Wide)sh.w[s][20] * (Wide)sh.cache_def[2]
                          + (Wide)sh.w[s][21] * (Wide)sh.cache_def[3];
            b_lo[s] = (U64)base_acc;
            b_hi[s] = (U32)(base_acc >> 64);
        }
        for (U32 v = tid; v < P4_VOCAB; v += blockDim.x) {
            st->kn_mass[v] = P4_KN_BASE;
            for (U32 s = 0u; s < n_pc; ++s) {
                st->acc_lo[s][v] = b_lo[s];
                st->acc_hi[s][v] = b_hi[s];
            }
        }
    }
    __syncthreads();

    // Pass 2 over active UORKNC03 orders: KN interpolation + ML_0..10
    for (U32 k = 0u; k < sh.active_orders; ++k) {
        const OrderV3& d = orders[k];
        const bool shared = (k == (order_count - 1u));
        const U64 g = sh.gamma[k];
        for (U32 v = tid; v < P4_VOCAB; v += blockDim.x) {
            if (v > 0u) {
                st->kn_mass[v] = (U64)(((Wide)g * (Wide)st->kn_mass[v]) >> 48);
            }
        }
        __syncthreads();

        const U32 fs = sh.f_start[k];
        const U32 fe = sh.f_end[k];
        const U32 b_first = fs >> 6;
        const U32 b_last = (fe - 1u) >> 6;
        const U32 n_blocks = b_last - b_first + 1u;
        const U8* fwords = knc_artifact + d.fol_words;
        const U8* esc_sb = knc_artifact + d.esc_sb;
        const U64 at = sh.adj_tot[k];
        const U64 rt = sh.raw_tot[k];
        bool any_wk = false;
        for (U32 s = 0u; s < n_pc; ++s) {
            if (sh.w[s][1u + k] > 0ULL) any_wk = true;
        }

        for (U32 bi = tid; bi < n_blocks; bi += blockDim.x) {
            const U32 blk = b_first + bi;
            const U32 blk_base = blk << 6;
            U32 esc_rank = rd32(esc_sb + (U64)blk * 4u);
            const U32 lo = (bi == 0u) ? fs : blk_base;
            const U32 hi = (blk_base + 64u < fe) ? (blk_base + 64u) : fe;
            if (bi == 0u) {
                for (U32 j = blk_base; j < fs; ++j) {
                    if ((rd16(fwords + (U64)j * 2u) & 0x0fu) == 15u) ++esc_rank;
                }
            }
            for (U32 f = lo; f < hi; ++f) {
                U16 tok = 0u;
                U32 raw = 0u, kn = 0u;
                decode_v3_follower(knc_artifact, d, shared, f, esc_rank, tok, raw, kn);
                Wide removed = (kn == 1u) ? (Wide)d.discounts[0]
                             : ((kn == 2u) ? (Wide)d.discounts[1] : (Wide)d.discounts[2]);
                Wide term = kn_score_division::divide((Wide)kn * (Wide)P4_Q48_ONE - removed, at);
                st->kn_mass[tok] += (U64)term;
                if (any_wk && raw > 0u) {
                    U64 ml_m = (U64)kn_score_division::divide(((Wide)raw) << 48, rt);
                    for (U32 s = 0u; s < n_pc; ++s) {
                        U64 wk = sh.w[s][1u + k];
                        if (wk > 0ULL) {
                            add_u96(st->acc_lo[s][tok], st->acc_hi[s][tok], (Wide)wk * (Wide)ml_m);
                        }
                    }
                }
            }
        }
        __syncthreads();
    }

    // Add w[s][0] * max(kn_mass[v], 1)
    for (U32 v = tid; v < P4_VOCAB; v += blockDim.x) {
        if (v > 0u) {
            U64 km = st->kn_mass[v];
            if (km == 0ULL) km = 1ULL;
            for (U32 s = 0u; s < n_pc; ++s) {
                U64 w0 = sh.w[s][0];
                if (w0 > 0ULL) {
                    add_u96(st->acc_lo[s][v], st->acc_hi[s][v], (Wide)w0 * (Wide)km);
                }
            }
        }
    }
    __syncthreads();

    // S3 Golden-Shell sparse delta (reuses st->kn_mass as per-token weight buffer)
    if (sh.s3_hit_kind != 3u) {
        bool any_w14 = false;
        for (U32 s = 0u; s < n_pc; ++s) {
            if (sh.w[s][14] > 0ULL) any_w14 = true;
        }
        if (any_w14) {
            for (U32 v = tid; v < P4_VOCAB; v += blockDim.x) {
                st->kn_mass[v] = 0ULL;
            }
            __syncthreads();
            if (tid == 0u) {
                U64 tot = 0ULL;
                if (sh.s3_hit_kind == 0u || sh.s3_hit_kind == 1u) {
                    const U8* blob = (sh.s3_hit_kind == 0u) ? s3.p_blob : s3.b_blob;
                    U32 pos = sh.s3_slice_start;
                    const U32 end = sh.s3_slice_end;
                    while (pos < end) {
                        U16 tok = 0u;
                        U64 wv = 0ULL;
                        decode_compact_row_dev(blob, pos, tok, wv);
                        st->kn_mass[tok] += wv;
                        tot += wv;
                    }
                } else {
                    U16 pk_mod = sh.s3_bk % 6561u;
                    int coords[4];
                    coords[3] = (int)(pk_mod % 9u);
                    U16 rem = pk_mod / 9u;
                    coords[2] = (int)(rem % 9u);
                    rem /= 9u;
                    coords[1] = (int)(rem % 9u);
                    coords[0] = (int)(rem / 9u);
                    U32 ncnt = 0u;
                    for (int dim = 0; dim < 4 && ncnt < 7u; ++dim) {
                        for (int dc = -1; dc <= 1 && ncnt < 7u; dc += 2) {
                            int nv = coords[dim] + dc;
                            if (nv >= 0 && nv <= 8) {
                                ++ncnt;
                                int t0 = (dim == 0) ? nv : coords[0];
                                int t1 = (dim == 1) ? nv : coords[1];
                                int t2 = (dim == 2) ? nv : coords[2];
                                int t3 = (dim == 3) ? nv : coords[3];
                                U32 nbk = (U32)(((t0 * 9 + t1) * 9 + t2) * 9 + t3);
                                U32 ns = 0u, ne = 0u;
                                if (bsearch_compact_slice(s3.b_idx, s3.b_ctx_len, 2u, nbk, ns, ne)) {
                                    U32 pos = ns;
                                    while (pos < ne) {
                                        U16 tok = 0u;
                                        U64 wv = 0ULL;
                                        decode_compact_row_dev(s3.b_blob, pos, tok, wv);
                                        st->kn_mass[tok] += wv;
                                        tot += wv;
                                    }
                                }
                            }
                        }
                    }
                }
                sh.eff_total_tmp = (tot > 0ULL) ? tot : 1ULL;
            }
            __syncthreads();
            const U64 denom = sh.eff_total_tmp;
            for (U32 v = tid; v < P4_VOCAB; v += blockDim.x) {
                U64 wv = st->kn_mass[v];
                if (v > 0u && wv > 0ULL) {
                    U64 delta = mul_div_u64(wv, P4_NORM_BUDGET, denom);
                    for (U32 s = 0u; s < n_pc; ++s) {
                        U64 w14 = sh.w[s][14];
                        if (w14 > 0ULL) {
                            add_u96(st->acc_lo[s][v], st->acc_hi[s][v], (Wide)w14 * (Wide)delta);
                        }
                    }
                }
            }
            __syncthreads();
        }
    }

    // S2-skip sparse deltas (families 0, 1, 2)
    for (U32 fam = 0u; fam < 3u; ++fam) {
        if ((sh.s2_hit_mask & (1u << fam)) == 0u) continue;
        bool any_wf = false;
        for (U32 s = 0u; s < n_pc; ++s) {
            if (sh.w[s][15u + fam] > 0ULL) any_wf = true;
        }
        if (!any_wf) continue;
        for (U32 v = tid; v < P4_VOCAB; v += blockDim.x) {
            st->kn_mass[v] = 0ULL;
        }
        __syncthreads();
        if (tid == 0u) {
            U64 tot = 0ULL;
            U32 pos = sh.s2_start[fam];
            const U32 end = sh.s2_end[fam];
            const U8* blob = s2.blob[fam];
            while (pos < end) {
                U16 tok = 0u;
                U64 wv = 0ULL;
                decode_compact_row_dev(blob, pos, tok, wv);
                st->kn_mass[tok] = wv;
                tot += wv;
            }
            sh.eff_total_tmp = (tot > 0ULL) ? tot : 1ULL;
        }
        __syncthreads();
        const U64 denom = sh.eff_total_tmp;
        for (U32 v = tid; v < P4_VOCAB; v += blockDim.x) {
            U64 wv = st->kn_mass[v];
            if (v > 0u && wv > 0ULL) {
                U64 delta = mul_div_u64(wv, P4_NORM_BUDGET, denom);
                for (U32 s = 0u; s < n_pc; ++s) {
                    U64 wf = sh.w[s][15u + fam];
                    if (wf > 0ULL) {
                        add_u96(st->acc_lo[s][v], st->acc_hi[s][v], (Wide)wf * (Wide)delta);
                    }
                }
            }
        }
        __syncthreads();
    }

    // CausalSessionCache sparse deltas (uni, bi, tri, lcp)
    if (sh.cache_def[0] == 1ULL) {
        const U64 utot = st->uni_total;
        for (U32 v = tid; v < P4_VOCAB; v += blockDim.x) {
            if (v > 0u) {
                U32 hw = st->uni_w[v];
                if (hw > 0u) {
                    U64 delta = mul_div_u64((U64)hw, P4_NORM_BUDGET, utot);
                    for (U32 s = 0u; s < n_pc; ++s) {
                        U64 w18 = sh.w[s][18];
                        if (w18 > 0ULL) {
                            add_u96(st->acc_lo[s][v], st->acc_hi[s][v], (Wide)w18 * (Wide)delta);
                        }
                    }
                }
            }
        }
        __syncthreads();
    }
    if (tid == 0u) {
        const U32 rlen = st->rec_len;
        if (sh.cache_def[1] == 1ULL && rlen >= 1u) {
            U32 h = st->bi_head[st->rec_tokens[rlen - 1u]];
            U64 tot = 0ULL;
            for (U32 cur = h; cur != 0xFFFFFFFFu; cur = st->bi_next[cur]) {
                tot += (U64)st->bi_cnt[cur];
            }
            for (U32 cur = h; cur != 0xFFFFFFFFu; cur = st->bi_next[cur]) {
                U16 nt = st->bi_tok[cur];
                U64 delta = mul_div_u64((U64)st->bi_cnt[cur], P4_NORM_BUDGET, tot);
                for (U32 s = 0u; s < n_pc; ++s) {
                    U64 w19 = sh.w[s][19];
                    if (w19 > 0ULL) {
                        add_u96(st->acc_lo[s][nt], st->acc_hi[s][nt], (Wide)w19 * (Wide)delta);
                    }
                }
            }
        }
        if (sh.cache_def[2] == 1ULL && sh.tri_idx != 0xFFFFFFFFu) {
            U32 h = st->tri_head[sh.tri_idx];
            U64 tot = 0ULL;
            for (U32 cur = h; cur != 0xFFFFFFFFu; cur = st->tri_next[cur]) {
                tot += (U64)st->tri_cnt[cur];
            }
            for (U32 cur = h; cur != 0xFFFFFFFFu; cur = st->tri_next[cur]) {
                U16 nt = st->tri_tok[cur];
                U64 delta = mul_div_u64((U64)st->tri_cnt[cur], P4_NORM_BUDGET, tot);
                for (U32 s = 0u; s < n_pc; ++s) {
                    U64 w20 = sh.w[s][20];
                    if (w20 > 0ULL) {
                        add_u96(st->acc_lo[s][nt], st->acc_hi[s][nt], (Wide)w20 * (Wide)delta);
                    }
                }
            }
        }
        if (sh.cache_def[3] == 1ULL && sh.lcp_slot != 0xFFFFFFFFu) {
            const U16* arr = st->lcp_lists + sh.lcp_slot * 9u;
            const U32 cnt = (U32)arr[0];
            U64 tot_w = 0ULL;
            U16 u_tok[8];
            U64 u_w[8];
            U32 uniq = 0u;
            for (U32 ci = 1u; ci <= cnt; ++ci) {
                U32 pfp = (U32)arr[ci];
                U32 max_l = 16u;
                if (pfp < max_l) max_l = pfp;
                if (rlen < max_l) max_l = rlen;
                U32 ml = 3u;
                while (ml < max_l) {
                    if (st->rec_tokens[pfp - 1u - ml] != st->rec_tokens[rlen - 1u - ml]) break;
                    ++ml;
                }
                U64 wv = (U64)(ml * ml);
                tot_w += wv;
                U16 nt = st->rec_tokens[pfp];
                bool found = false;
                for (U32 ui = 0u; ui < uniq; ++ui) {
                    if (u_tok[ui] == nt) {
                        u_w[ui] += wv;
                        found = true;
                        break;
                    }
                }
                if (!found) {
                    u_tok[uniq] = nt;
                    u_w[uniq] = wv;
                    ++uniq;
                }
            }
            for (U32 ui = 0u; ui < uniq; ++ui) {
                U16 nt = u_tok[ui];
                U64 delta = mul_div_u64(u_w[ui], P4_NORM_BUDGET, tot_w);
                for (U32 s = 0u; s < n_pc; ++s) {
                    U64 w21 = sh.w[s][21];
                    if (w21 > 0ULL) {
                        add_u96(st->acc_lo[s][nt], st->acc_hi[s][nt], (Wide)w21 * (Wide)delta);
                    }
                }
            }
        }
    }
    __syncthreads();

    // Compute exact base_brier[s] across all legal tokens v in 1..4095
    for (U32 s = 0u; s < n_pc; ++s) {
        U64 local_sq = 0ULL;
        for (U32 v = tid; v < P4_VOCAB; v += blockDim.x) {
            if (v > 0u) {
                U64 q48 = clamp_q48_from_acc(st->acc_lo[s][v], st->acc_hi[s][v]);
                local_sq += brier_term_from_q48(q48, v == (U32)target);
            }
        }
        sh.red_u64_a[tid] = local_sq;
        __syncthreads();
        for (U32 stride = 128u; stride > 0u; stride >>= 1) {
            if (tid < stride) {
                sh.red_u64_a[tid] += sh.red_u64_a[tid + stride];
            }
            __syncthreads();
        }
        if (tid == 0u) {
            sh.base_brier[s] = sh.red_u64_a[0];
        }
        __syncthreads();
    }
}

__device__ __forceinline__ U64 brier_for_pick_succ_dev(
    const P5SlotScratch* st,
    const P5StepShared& sh,
    U32 slot_pc, // 0..4 for pc = 1..5
    U16 succ,
    U16 target
) {
    U64 base = sh.base_brier[slot_pc];
    if (succ == 0u || succ >= P4_VOCAB) return base;
    U64 lo0 = st->acc_lo[slot_pc][succ];
    U32 hi0 = st->acc_hi[slot_pc][succ];
    U64 q48_0 = clamp_q48_from_acc(lo0, hi0);
    U64 lo1 = lo0;
    U32 hi1 = hi0;
    add_u96(lo1, hi1, (Wide)sh.w[slot_pc][13] * (Wide)P4_Q48_ONE);
    U64 q48_1 = clamp_q48_from_acc(lo1, hi1);
    bool is_t = (succ == target);
    U64 old_term = brier_term_from_q48(q48_0, is_t);
    U64 new_term = brier_term_from_q48(q48_1, is_t);
    return base - old_term + new_term;
}

// ---------- Kernel 1: Advance causal slots & materialize exact P5RowBrier batch ----------

extern "C" __global__ void p5_slot_step_brier_kernel(
    U32 num_slots,
    const U32* slot_cmd_offsets,
    const U32* slot_cmd_counts,
    const SlotStepCmd* cmds,
    const U8* knc_artifact,
    const OrderV3* orders,
    U32 order_count,
    const U8* s3_token_h4,
    const U8* s3_h4_shell,
    const U8* s3_p_idx,
    const U8* s3_p_blob,
    const U8* s3_b_idx,
    const U8* s3_b_blob,
    U32 s3_p_ctx_len,
    U32 s3_b_ctx_len,
    const U8* s2_idx0, const U8* s2_blob0, U32 s2_ctx0,
    const U8* s2_idx1, const U8* s2_blob1, U32 s2_ctx1,
    const U8* s2_idx2, const U8* s2_blob2, U32 s2_ctx2,
    const U64* s6_weights,
    P5SlotScratch* slots,
    U16* out_row_windows,      // [num_rows * P4_MAX_CTX]
    U32* out_row_lens,         // [num_rows]
    U16* out_row_targets,      // [num_rows]
    U64* out_no_pick_brier,    // [num_rows]
    U64* out_pick_brier,       // [num_rows * 4 * P4_MAX_PICK_POS]
    U32* out_slot_status       // [num_slots]
) {
    const U32 sid = blockIdx.x;
    if (sid >= num_slots) return;
    const U32 tid = threadIdx.x;
    S3DeviceView s3 = {s3_token_h4, s3_h4_shell, s3_p_idx, s3_p_blob, s3_b_idx, s3_b_blob, s3_p_ctx_len, s3_b_ctx_len};
    S2DeviceView s2 = {{s2_idx0, s2_idx1, s2_idx2}, {s2_blob0, s2_blob1, s2_blob2}, {s2_ctx0, s2_ctx1, s2_ctx2}, 0u};
    __shared__ P5StepShared sh;
    P5SlotScratch* st = slots + sid;

    const U32 c_off = slot_cmd_offsets[sid];
    const U32 c_cnt = slot_cmd_counts[sid];
    if (tid == 0u) out_slot_status[sid] = 0u;
    __syncthreads();

    for (U32 ci = 0u; ci < c_cnt; ++ci) {
        const SlotStepCmd cmd = cmds[c_off + ci];
        if (cmd.reset_record != 0u) {
            cache_init_full_parallel(st);
            __syncthreads();
        }
        if (tid == 0u) {
            history_observe_t0(st, cmd.tok);
        }
        __syncthreads();

        p5_eval_nonpick_dev(st, sh, cmd.target, knc_artifact, orders, order_count, s3, s2, s6_weights);
        if (sh.err_flag != 0u) {
            if (tid == 0u) out_slot_status[sid] = sh.err_flag;
            return;
        }

        const U32 row = cmd.out_row;
        const U32 len = st->history_len;
        U16* dst_win = out_row_windows + (U64)row * (U64)P4_MAX_CTX;
        for (U32 i = tid; i < len; i += blockDim.x) {
            dst_win[i] = st->history[i];
        }
        if (tid == 0u) {
            out_row_lens[row] = len;
            out_row_targets[row] = cmd.target;
            out_no_pick_brier[row] = (len < 3u) ? sh.base_brier[0] : 0ULL;
        }
        if (len >= 3u) {
            const U32 pos_len = len - 2u;
            U64* row_tbl = out_pick_brier + (U64)row * 4ULL * (U64)P4_MAX_PICK_POS;
            for (U32 s = 0u; s < 4u; ++s) {
                U64* pc_tbl = row_tbl + (U64)s * (U64)P4_MAX_PICK_POS;
                for (U32 p = 1u + tid; p <= pos_len; p += blockDim.x) {
                    U16 succ = st->history[p + 1u];
                    pc_tbl[p - 1u] = brier_for_pick_succ_dev(st, sh, s, succ, cmd.target);
                }
            }
        }
        __syncthreads();
    }
}

// ---------- Kernel 2: Exact per-row Brier evaluation for one S1 root table ----------

extern "C" __global__ void p5_batch_eval_roots_kernel(
    U32 num_rows,
    const U8* d_roots,        // [16384]
    const U16* d_root_codes,  // [16]
    const U16* row_windows,   // [num_rows * P4_MAX_CTX]
    const U32* row_lens,      // [num_rows]
    const U64* row_no_pick,   // [num_rows]
    const U64* row_pick,      // [num_rows * 4 * P4_MAX_PICK_POS]
    U64* out_row_brier        // [num_rows]
) {
    const U32 r = blockIdx.x;
    if (r >= num_rows) return;
    const U32 tid = threadIdx.x;
    const U32 len = row_lens[r];
    if (len < 3u) {
        if (tid == 0u) out_row_brier[r] = row_no_pick[r];
        return;
    }

    __shared__ U64 red[256];
    const U16* win = row_windows + (U64)r * (U64)P4_MAX_CTX;
    const U32 t = len - 1u;
    const U32 w_tm1 = (U32)win[t - 1u];
    const U32 w_t = (U32)win[t];

    const U32 q1_0 = (U32)d_root_codes[d_roots[w_tm1 * 4u + 0u]];
    const U32 q1_1 = (U32)d_root_codes[d_roots[w_tm1 * 4u + 1u]];
    const U32 q1_2 = (U32)d_root_codes[d_roots[w_tm1 * 4u + 2u]];
    const U32 q1_3 = (U32)d_root_codes[d_roots[w_tm1 * 4u + 3u]];

    const U32 q0_0 = (U32)d_root_codes[d_roots[w_t * 4u + 0u]];
    const U32 q0_1 = (U32)d_root_codes[d_roots[w_t * 4u + 1u]];
    const U32 q0_2 = (U32)d_root_codes[d_roots[w_t * 4u + 2u]];
    const U32 q0_3 = (U32)d_root_codes[d_roots[w_t * 4u + 3u]];

    U64 best_key = 0xFFFFFFFFFFFFFFFFULL;
    for (U32 p = 1u + tid; p < t; p += blockDim.x) {
        const U32 wm1 = (U32)win[p - 1u];
        const U32 wp = (U32)win[p];
        U32 d = (U32)__popc((U32)d_root_codes[d_roots[wm1 * 4u + 0u]] ^ q1_0)
              + (U32)__popc((U32)d_root_codes[d_roots[wm1 * 4u + 1u]] ^ q1_1)
              + (U32)__popc((U32)d_root_codes[d_roots[wm1 * 4u + 2u]] ^ q1_2)
              + (U32)__popc((U32)d_root_codes[d_roots[wm1 * 4u + 3u]] ^ q1_3)
              + (U32)__popc((U32)d_root_codes[d_roots[wp * 4u + 0u]] ^ q0_0)
              + (U32)__popc((U32)d_root_codes[d_roots[wp * 4u + 1u]] ^ q0_1)
              + (U32)__popc((U32)d_root_codes[d_roots[wp * 4u + 2u]] ^ q0_2)
              + (U32)__popc((U32)d_root_codes[d_roots[wp * 4u + 3u]] ^ q0_3);
        U64 key = ((U64)d << 32) | (0xFFFFFFFFULL - (U64)p);
        if (key < best_key) best_key = key;
    }
    red[tid] = best_key;
    __syncthreads();
    for (U32 s = 128u; s > 0u; s >>= 1) {
        if (tid < s && red[tid + s] < red[tid]) {
            red[tid] = red[tid + s];
        }
        __syncthreads();
    }
    if (tid == 0u) {
        U64 bk = red[0];
        U32 best_d = (U32)(bk >> 32);
        U32 best_p = (U32)(0xFFFFFFFFULL - (bk & 0xFFFFFFFFULL));
        U32 pc_slot = (best_d == 0u) ? 0u : ((best_d == 1u) ? 1u : ((best_d == 2u) ? 2u : 3u));
        out_row_brier[r] = row_pick[((U64)r * 4ULL + (U64)pc_slot) * (U64)P4_MAX_PICK_POS + (U64)(best_p - 1u)];
    }
}

// ---------- Kernel 3: Exact rows-K 16-lane scoring over (num_rows <= 4096, K <= 64) ----------

extern "C" __global__ void p5_rowsk_score_kernel(
    U32 num_rows,
    U32 k_coords,
    const U32* d_coords,       // [k_coords]
    const U8* d_roots,         // [16384]
    const U8* d_move_root,     // [256] = 16 * 16
    const U16* d_root_codes,   // [16]
    const U16* row_windows,    // [num_rows * P4_MAX_CTX]
    const U32* row_lens,       // [num_rows]
    const U64* row_no_pick,    // [num_rows]
    const U64* row_pick,       // [num_rows * 4 * P4_MAX_PICK_POS]
    const U64* row_base_brier, // [num_rows]
    U64* out_row_losses        // [k_coords * 16 * num_rows]
) {
    const U32 r = blockIdx.x;
    const U32 c = blockIdx.y;
    if (r >= num_rows || c >= k_coords) return;
    const U32 tid = threadIdx.x;
    const U32 len = row_lens[r];
    if (len < 3u) {
        if (tid < 16u) {
            out_row_losses[((U64)(c * 16u + tid) * (U64)num_rows) + (U64)r] = row_no_pick[r];
        }
        return;
    }

    const U32 coord = d_coords[c];
    const U16 tok = (U16)(coord >> 2);
    const U32 blk = coord & 3u;
    const U16* win = row_windows + (U64)r * (U64)P4_MAX_CTX;

    __shared__ U32 has_tok;
    if (tid == 0u) has_tok = 0u;
    __syncthreads();
    for (U32 i = tid; i < len; i += blockDim.x) {
        if (win[i] == tok) {
            has_tok = 1u;
        }
    }
    __syncthreads();
    if (has_tok == 0u) {
        if (tid < 16u) {
            out_row_losses[((U64)(c * 16u + tid) * (U64)num_rows) + (U64)r] = row_base_brier[r];
        }
        return;
    }

    __shared__ U32 cand_code[16];
    __shared__ U64 red[256];
    if (tid < 16u) {
        U8 cur_r = d_roots[coord];
        U8 dst_r = d_move_root[(U32)cur_r * 16u + tid];
        cand_code[tid] = (U32)d_root_codes[dst_r];
    }
    __syncthreads();

    const U32 t = len - 1u;
    const U16 w_tm1 = win[t - 1u];
    const U16 w_t = win[t];
    const bool m_q1 = (w_tm1 == tok);
    const bool m_q0 = (w_t == tok);

    U32 q1_c[4];
    U32 q0_c[4];
    for (U32 b = 0u; b < 4u; ++b) {
        q1_c[b] = (U32)d_root_codes[d_roots[(U32)w_tm1 * 4u + b]];
        q0_c[b] = (U32)d_root_codes[d_roots[(U32)w_t * 4u + b]];
    }

    U64 best_key[16];
    #pragma unroll
    for (U32 lane = 0u; lane < 16u; ++lane) {
        best_key[lane] = 0xFFFFFFFFFFFFFFFFULL;
    }

    for (U32 p = 1u + tid; p < t; p += blockDim.x) {
        const U16 w_pm1 = win[p - 1u];
        const U16 w_p = win[p];
        U32 d_other = 0u;
        #pragma unroll
        for (U32 b = 0u; b < 4u; ++b) {
            if (b != blk) {
                U32 c1 = (U32)d_root_codes[d_roots[(U32)w_pm1 * 4u + b]];
                U32 c0 = (U32)d_root_codes[d_roots[(U32)w_p * 4u + b]];
                d_other += (U32)__popc(c1 ^ q1_c[b]) + (U32)__popc(c0 ^ q0_c[b]);
            }
        }
        const U32 orig_pm1 = (U32)d_root_codes[d_roots[(U32)w_pm1 * 4u + blk]];
        const U32 orig_p = (U32)d_root_codes[d_roots[(U32)w_p * 4u + blk]];
        const U32 orig_q1 = q1_c[blk];
        const U32 orig_q0 = q0_c[blk];
        const bool m_pm1 = (w_pm1 == tok);
        const bool m_p = (w_p == tok);
        const U64 pos_inv = 0xFFFFFFFFULL - (U64)p;

        #pragma unroll
        for (U32 lane = 0u; lane < 16u; ++lane) {
            const U32 cc = cand_code[lane];
            const U32 c1 = m_pm1 ? cc : orig_pm1;
            const U32 c0 = m_p ? cc : orig_p;
            const U32 qq1 = m_q1 ? cc : orig_q1;
            const U32 qq0 = m_q0 ? cc : orig_q0;
            const U32 d = d_other + (U32)__popc(c1 ^ qq1) + (U32)__popc(c0 ^ qq0);
            const U64 key = ((U64)d << 32) | pos_inv;
            if (key < best_key[lane]) best_key[lane] = key;
        }
    }

    const U64 row_tbl_base = (U64)r * 4ULL * (U64)P4_MAX_PICK_POS;
    for (U32 lane = 0u; lane < 16u; ++lane) {
        red[tid] = best_key[lane];
        __syncthreads();
        for (U32 s = 128u; s > 0u; s >>= 1) {
            if (tid < s && red[tid + s] < red[tid]) {
                red[tid] = red[tid + s];
            }
            __syncthreads();
        }
        if (tid == 0u) {
            U64 bk = red[0];
            U32 best_d = (U32)(bk >> 32);
            U32 best_p = (U32)(0xFFFFFFFFULL - (bk & 0xFFFFFFFFULL));
            U32 pc_slot = (best_d == 0u) ? 0u : ((best_d == 1u) ? 1u : ((best_d == 2u) ? 2u : 3u));
            out_row_losses[((U64)(c * 16u + lane) * (U64)num_rows) + (U64)r] =
                row_pick[row_tbl_base + (U64)pc_slot * (U64)P4_MAX_PICK_POS + (U64)(best_p - 1u)];
        }
        __syncthreads();
    }
}

// ---------- Kernel 4: Checked u64 reduction over rows-K columns ----------

extern "C" __global__ void p5_rowsk_reduce_kernel(
    U32 num_rows,
    U32 k_coords,
    const U64* row_losses, // [k_coords * 16 * num_rows]
    U64* out_losses,       // [k_coords * 16]
    U32* out_status        // [k_coords] (zeroed by host before launch)
) {
    const U32 col = blockIdx.x;
    if (col >= k_coords * 16u) return;
    const U32 c = col >> 4;
    const U32 tid = threadIdx.x;
    const U64* src = row_losses + (U64)col * (U64)num_rows;

    U64 sum = 0ULL;
    U32 ovf = 0u;
    for (U32 r = tid; r < num_rows; r += blockDim.x) {
        U64 v = src[r];
        if (v > 0xFFFFFFFFFFFFFFFFULL - sum) {
            ovf = 1u;
        } else {
            sum += v;
        }
    }

    __shared__ U64 red_sum[256];
    __shared__ U32 red_ovf[256];
    red_sum[tid] = sum;
    red_ovf[tid] = ovf;
    __syncthreads();
    for (U32 s = 128u; s > 0u; s >>= 1) {
        if (tid < s) {
            U64 a = red_sum[tid];
            U64 b = red_sum[tid + s];
            U32 o = red_ovf[tid] | red_ovf[tid + s];
            if (b > 0xFFFFFFFFFFFFFFFFULL - a) {
                o = 1u;
            } else {
                a += b;
            }
            red_sum[tid] = a;
            red_ovf[tid] = o;
        }
        __syncthreads();
    }
    if (tid == 0u) {
        if (red_ovf[0] != 0u) {
            out_losses[col] = 0xFFFFFFFFFFFFFFFFULL;
            atomicMax(&out_status[c], 12u);
        } else {
            out_losses[col] = red_sum[0];
        }
    }
}

// ---------- Kernel 5: Single-pass multi-arm full-vocab Brier + Q12 BPB record scorer ----------

extern "C" __global__ void p5_eval_records_multi_arm_kernel(
    U32 num_recs,
    U32 num_arms,
    const U32* rec_offsets,
    const U32* rec_lens,
    const U32* rec_global_ids,
    const U16* flat_tokens,
    const U8* flat_novel,        // optional: null -> treat all as non-novel
    const U8* d_arm_roots,       // [num_arms * 16384]
    const U16* d_root_codes,     // [16]
    const U8* knc_artifact,
    const OrderV3* orders,
    U32 order_count,
    const U8* s3_token_h4,
    const U8* s3_h4_shell,
    const U8* s3_p_idx,
    const U8* s3_p_blob,
    const U8* s3_b_idx,
    const U8* s3_b_blob,
    U32 s3_p_ctx_len,
    U32 s3_b_ctx_len,
    const U8* s2_idx0, const U8* s2_blob0, U32 s2_ctx0,
    const U8* s2_idx1, const U8* s2_blob1, U32 s2_ctx1,
    const U8* s2_idx2, const U8* s2_blob2, U32 s2_ctx2,
    const U64* s6_weights,
    P5SlotScratch* slots,
    EvalArmRecordOut* out_rec_arms, // [num_recs * num_arms]
    U32* out_rec_status,            // [num_recs]
    U32 spot_stride,                // 0 = disabled; else capture 1 spot per spot_stride targets on rec_idx < spot_rec_limit
    U32 spot_rec_limit,
    U32 max_spots,
    U32* out_spot_count,            // [1] atomic counter
    EvalSpotOut* out_spots          // [max_spots]
) {
    const U32 r = blockIdx.x;
    if (r >= num_recs || num_arms == 0u || num_arms > P5_MAX_ARMS) return;
    const U32 tid = threadIdx.x;

    S3DeviceView s3 = {s3_token_h4, s3_h4_shell, s3_p_idx, s3_p_blob, s3_b_idx, s3_b_blob, s3_p_ctx_len, s3_b_ctx_len};
    S2DeviceView s2 = {{s2_idx0, s2_idx1, s2_idx2}, {s2_blob0, s2_blob1, s2_blob2}, {s2_ctx0, s2_ctx1, s2_ctx2}, 0u};
    __shared__ P5StepShared sh;
    __shared__ EvalArmRecordOut acc[P5_MAX_ARMS];
    P5SlotScratch* st = slots + r;

    cache_init_full_parallel(st);
    if (tid < num_arms) {
        acc[tid].all_brier_lo = 0ULL;
        acc[tid].all_brier_hi = 0ULL;
        acc[tid].all_bits_q12 = 0ULL;
        acc[tid].novel_brier_lo = 0ULL;
        acc[tid].novel_brier_hi = 0ULL;
        acc[tid].novel_bits_q12 = 0ULL;
        acc[tid].targets = 0ULL;
        acc[tid].novel_targets = 0ULL;
    }
    if (tid == 0u) out_rec_status[r] = 0u;
    __syncthreads();

    const U32 r_off = rec_offsets[r];
    const U32 r_len = rec_lens[r];
    const U32 g_id = rec_global_ids[r];
    if (r_len < 2u) {
        if (tid < num_arms) out_rec_arms[r * num_arms + tid] = acc[tid];
        return;
    }

    U32 next_spot_pos = spot_stride;
    for (U32 pos = 1u; pos < r_len; ++pos) {
        const U16 prev_tok = flat_tokens[r_off + pos - 1u];
        const U16 target = flat_tokens[r_off + pos];
        const bool hit_spot_pos = (spot_stride > 0u) && (pos == next_spot_pos);
        if (hit_spot_pos) {
            next_spot_pos += spot_stride;
        }
        if (tid == 0u) {
            history_observe_t0(st, prev_tok);
        }
        __syncthreads();
        if (target == 0u) continue; // BOS is never a scored target

        p5_eval_nonpick_dev(st, sh, target, knc_artifact, orders, order_count, s3, s2, s6_weights);
        if (sh.err_flag != 0u) {
            if (tid == 0u) out_rec_status[r] = sh.err_flag;
            return;
        }

        const U32 len = st->history_len;
        const bool is_novel = (flat_novel != nullptr) && (flat_novel[r_off + pos] == 1u);
        const bool capture_spot = hit_spot_pos && (g_id < spot_rec_limit);

        for (U32 a = 0u; a < num_arms; ++a) {
            U32 p_has = 0u, p_pos = 0u, p_dist = 0u, p_class = 0u, p_succ = 0u;
            U64 brier_q32 = 0ULL;
            U64 bits_q12 = 0ULL;

            if (len < 3u) {
                if (tid == 0u) {
                    brier_q32 = sh.base_brier[0];
                    U64 q48_t = clamp_q48_from_acc(st->acc_lo[0][target], st->acc_hi[0][target]);
                    bits_q12 = bits_q12_dev(q48_t);
                }
            } else {
                const U8* arm_roots = d_arm_roots + (U64)a * (U64)P5_S1_COORDS;
                const U32 t = len - 1u;
                const U32 w_tm1 = (U32)st->history[t - 1u];
                const U32 w_t = (U32)st->history[t];
                const U32 q1_0 = (U32)d_root_codes[arm_roots[w_tm1 * 4u + 0u]];
                const U32 q1_1 = (U32)d_root_codes[arm_roots[w_tm1 * 4u + 1u]];
                const U32 q1_2 = (U32)d_root_codes[arm_roots[w_tm1 * 4u + 2u]];
                const U32 q1_3 = (U32)d_root_codes[arm_roots[w_tm1 * 4u + 3u]];
                const U32 q0_0 = (U32)d_root_codes[arm_roots[w_t * 4u + 0u]];
                const U32 q0_1 = (U32)d_root_codes[arm_roots[w_t * 4u + 1u]];
                const U32 q0_2 = (U32)d_root_codes[arm_roots[w_t * 4u + 2u]];
                const U32 q0_3 = (U32)d_root_codes[arm_roots[w_t * 4u + 3u]];

                U64 best_key = 0xFFFFFFFFFFFFFFFFULL;
                for (U32 p = 1u + tid; p < t; p += blockDim.x) {
                    const U32 wm1 = (U32)st->history[p - 1u];
                    const U32 wp = (U32)st->history[p];
                    U32 d = (U32)__popc((U32)d_root_codes[arm_roots[wm1 * 4u + 0u]] ^ q1_0)
                          + (U32)__popc((U32)d_root_codes[arm_roots[wm1 * 4u + 1u]] ^ q1_1)
                          + (U32)__popc((U32)d_root_codes[arm_roots[wm1 * 4u + 2u]] ^ q1_2)
                          + (U32)__popc((U32)d_root_codes[arm_roots[wm1 * 4u + 3u]] ^ q1_3)
                          + (U32)__popc((U32)d_root_codes[arm_roots[wp * 4u + 0u]] ^ q0_0)
                          + (U32)__popc((U32)d_root_codes[arm_roots[wp * 4u + 1u]] ^ q0_1)
                          + (U32)__popc((U32)d_root_codes[arm_roots[wp * 4u + 2u]] ^ q0_2)
                          + (U32)__popc((U32)d_root_codes[arm_roots[wp * 4u + 3u]] ^ q0_3);
                    U64 key = ((U64)d << 32) | (0xFFFFFFFFULL - (U64)p);
                    if (key < best_key) best_key = key;
                }
                sh.red_u64_a[tid] = best_key;
                __syncthreads();
                for (U32 stride = 128u; stride > 0u; stride >>= 1) {
                    if (tid < stride && sh.red_u64_a[tid + stride] < sh.red_u64_a[tid]) {
                        sh.red_u64_a[tid] = sh.red_u64_a[tid + stride];
                    }
                    __syncthreads();
                }
                if (tid == 0u) {
                    U64 bk = sh.red_u64_a[0];
                    p_has = 1u;
                    p_dist = (U32)(bk >> 32);
                    p_pos = (U32)(0xFFFFFFFFULL - (bk & 0xFFFFFFFFULL));
                    U32 pc_slot = (p_dist == 0u) ? 0u : ((p_dist == 1u) ? 1u : ((p_dist == 2u) ? 2u : 3u));
                    p_class = pc_slot + 1u;
                    U16 succ = st->history[p_pos + 1u];
                    p_succ = (U32)succ;
                    brier_q32 = brier_for_pick_succ_dev(st, sh, pc_slot, succ, target);

                    U64 lo_t = st->acc_lo[pc_slot][target];
                    U32 hi_t = st->acc_hi[pc_slot][target];
                    if (succ == target) {
                        add_u96(lo_t, hi_t, (Wide)sh.w[pc_slot][13] * (Wide)P4_Q48_ONE);
                    }
                    U64 q48_t = clamp_q48_from_acc(lo_t, hi_t);
                    bits_q12 = bits_q12_dev(q48_t);
                }
            }

            if (tid == 0u) {
                add_u128_u64(acc[a].all_brier_lo, acc[a].all_brier_hi, brier_q32);
                acc[a].all_bits_q12 += bits_q12;
                acc[a].targets += 1ULL;
                if (is_novel) {
                    add_u128_u64(acc[a].novel_brier_lo, acc[a].novel_brier_hi, brier_q32);
                    acc[a].novel_bits_q12 += bits_q12;
                    acc[a].novel_targets += 1ULL;
                }
                if (capture_spot && out_spot_count != nullptr && out_spots != nullptr) {
                    U32 slot_i = atomicAdd(out_spot_count, 1u);
                    if (slot_i < max_spots) {
                        EvalSpotOut& sp = out_spots[slot_i];
                        sp.rec_idx = g_id;
                        sp.pos = pos;
                        sp.arm = a;
                        sp.target = (U32)target;
                        sp.brier_q32 = brier_q32;
                        sp.bits_q12 = bits_q12;
                        sp.pick_has = p_has;
                        sp.pick_pos = p_pos;
                        sp.pick_dist = p_dist;
                        sp.pick_class = p_class;
                        sp.pick_succ = p_succ;
                        sp._pad = 0u;
                    }
                }
            }
            __syncthreads();
        }
    }

    if (tid < num_arms) {
        out_rec_arms[r * num_arms + tid] = acc[tid];
    }
}
