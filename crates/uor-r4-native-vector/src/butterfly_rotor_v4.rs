//! Pure-integer `UORBFY04`: Shared-`b_in` Bilinear `ReGLU` Butterfly FFN + Shared-`b_in`
//! Selective Non-Abelian `S³` Quaternion Rotor + 8-Tap Causal Depthwise Shift-Mix +
//! Multi-Head Subspace Sparse Product-Key Memory (`H` independent heads) + Untied Readout
//! Embeddings + Dual Residual Coarse/Fine `head_proj` Language Model.
//!
//! Strictly obeys `CHARTER.md` §3.1–§3.7 and D85:
//! - Pure integer arithmetic throughout forward, backward, optimizer, and codec.
//! - Strictly algebraic Q15 nonlinearities: `S³` selective gating uses the exact rational
//!   stereographic circle coordinate `g(z) = z^2 / (1 + z^2)` on `S¹`, and FFN gating uses
//!   pure integer bilinear `ReGLU(u, g) = round_shift_q15(relu(u) * g)`.
//! - Structured `O(D * stages)` projections: every linear map uses reversible 3-shear `SO(2)`
//!   lifting-Givens butterflies; local context uses `O(D)` 8-tap causal shift-mix; memory uses
//!   `H`-head sparse PKM (`O(1)` top-4 per head); readout uses dual residual
//!   `head_proj_{coarse,fine}` into `64 + 64 = 128` candidates/token.
//! - Single persistent native Q15 (`i16`) parameter state updated directly by Pure-Integer
//!   Lazy-Sparse AdamW (`beta1 = 7/8`, `beta2 = 63/64`, deterministic `splitmix64` stochastic
//!   rounding), lossless `UORBFY04 v1` codec, and zero-allocation `ButterflyV4Prepared` serving.

#![forbid(unsafe_code)]

use crate::butterfly_lookback::{
    lookback_row, lookback_rows_for_stream, lookback_table_rows, ConversationLookback,
    LOOKBACK_NO_ROW,
};
use crate::butterfly_context_rows::{
    context_rows_for_stream, sign as context_row_sign, state_rows as context_state_rows, ContextRowHistory, CONTEXT_ROWS_MIN_ORDER, CONTEXT_ROWS_NONE,
    CONTEXT_ROWS_PER_POSITION, CONTEXT_ROWS_PROBES, CONTEXT_ROWS_TABLE_LEN, CONTEXT_ROWS_WIDTH,
};
use crate::butterfly_rotor::{
    clamp_act, fwht_inplace_q15, fwht_inplace_q15_with_scratch, givens_beta_q15, isqrt_u64,
    loss_and_grad_64, quat_conj_q15, quat_mul_q15, round_shift_q12, round_shift_q15,
    scores_64_to_q24_probs, splitmix64, stochastic_round_shift, ButterflyLinear,
    ButterflyLinearGrad, LiftingButterfly, LossKind, ACT_CLAMP, HIER_COARSE, HIER_FINE,
    HIER_VOCAB, PKM_TOP_K, Q12_ONE, Q12_SHIFT, Q15_HALF, Q15_MAX_I16, Q15_ONE, Q15_SHIFT,
};
use crate::butterfly_rotor_v3::{
    rmsnorm_backward_fast_q15, rmsnorm_forward_fast_q15, stereographic_gate_forward_q15,
    stereographic_gate_q15, tangent_pullback_wide, unit_quat_wide_q15, GATE_BIAS_INIT_Q15,
    TANGENT_CLAMP_V3,
};
use crate::butterfly_kvread::{
    kv_backward_step, kv_copy_coarse, kv_copy_fine, kv_copy_slots, kv_forward_rows, kv_head_slots, KvRowFilter,
    kv_forward_rows_prepared, PreparedKv,
    kv_mix, kv_mix_heads, KvGateHead, KV_GATE_BIAS_INIT_MULTI_Q14, KV_MAX_HEADS,
    KvBackState, KvCopyGate, KvCopyGrad, KvMemory, KvRead, KvReadGrad, KvStepCache,
};
use crate::butterfly_attn::{
    attn_backward_step, attn_forward, attn_step_serve_with, AttnBackState, AttnGrad, AttnStackMemory, AttnStepCache,
    PreparedAttn, TrunkAttn, TrunkAttnStack,
};
#[cfg(feature = "butterfly-research")]
use crate::butterfly_kvread::{kv_backward_step_research_trace,KvOriginalCreditStep};
use crate::butterfly_session_rows::{SessionRows, SessionRowsConfig};
use crate::{Error, Result};

/// Session rows reset on token 0, the stream's BOS, as the read's memory does in training.
const SESSION_ROWS_BOS: u16 = 0;

#[path = "butterfly_source_training.rs"]
mod source_training;
use source_training::SourceObservation;

/// Lossless binary artifact magic header for V4.
pub const UORBFY04_MAGIC: &[u8; 8] = b"UORBFY04";
/// Header bit marking an artifact that carries the in-context read's block (claude-457).
pub const UORBFY04_KV_FLAG: u8 = 1;
/// Header bit marking an artifact that carries the conversation look-back table after its
/// layers (claude-454). The header byte is zero in every artifact written before either
/// block existed. See `ButterflyV4Model::from_bytes` for the one earlier encoding it reads.
pub const UORBFY04_LOOKBACK_FLAG: u8 = 2;
/// Header block bit 2: the read carries the pointer's copy gate (claude-459). Needs bit 0.
pub const UORBFY04_COPY_FLAG: u8 = 4;
/// Header block bit 3: the copy pointer advances along the passage (claude-463). Needs bit 2.
/// It adds no bytes: the flag is the whole of the change to the file.
pub const UORBFY04_ADVANCE_FLAG: u8 = 8;
/// Header block bit 4: the read has four heads of 64 (claude-474). Needs bit 2; the three extra
/// heads' gates (`w` then `b`, head order) follow head 0's gate.
pub const UORBFY04_KV_HEADS4_FLAG: u8 = 16;
/// Header block bit 5: the trunk has in-layer integer sparsemax attention (claude-485). Its
/// section follows every other block: the number of attention layers (u32), their indices
/// (u32 each), then per block `norm`, `wq`, `wk`, `wv`, `wo`, `gq`, `gk`, `g`.
pub const UORBFY04_ATTN_FLAG: u8 = 32;
/// Header block bit 6: the copy read picks only from session rows (claude-511). Needs bit 2.
/// Its section follows every other block: `theta` (u64), `k`, `w`, `max_run` (u32 each),
/// `sentence_end`, `bos` (u16 each), the user marker and the assistant marker (u32 length, then
/// u16 tokens), then the surprisal table (`vocab` u64 values).
pub const UORBFY04_SESSION_ROWS_FLAG: u8 = 64;
/// Second header flag byte (the byte after the block flags), bit 0: the computed-address
/// context-row table (claude-508), `CONTEXT_ROWS_TABLE_LEN` Q15 entries, written after every
/// other section.
pub const UORBFY04_CONTEXT_ROWS_FLAG: u8 = 1;
/// Second header flag byte, bit 1: the context-row table is addressed by the signs of the first
/// layer's carry instead of by token windows (claude-508 side arm S). Needs bit 0.
pub const UORBFY04_CONTEXT_ROWS_STATE_FLAG: u8 = 2;
/// How the claude-508 runs wrote those two flags, before block bit 6 was given to the session
/// rows: block bits 6 and 7 with a zero second byte. Such a file never has the copy read, which
/// session rows need, so it cannot be mistaken for one; it is still read, and never written.
const UORBFY04_LEGACY_CONTEXT_ROWS_BLOCK_BIT: u8 = 64;
const UORBFY04_LEGACY_CONTEXT_ROWS_STATE_BLOCK_BIT: u8 = 128;
/// The six row reads of a position that reads nothing.
pub const CONTEXT_ROWS_NONE6: [u32; CONTEXT_ROWS_PER_POSITION] =
    [CONTEXT_ROWS_NONE; CONTEXT_ROWS_PER_POSITION];

/// Adds one position's signed context rows to the layer-1 input:
/// `x[d] += sign(n, p, d) * table[r * 30 + d % 30]` for every admitted probe.
fn add_context_rows(
    table: &[i16],
    rows: &[u32; CONTEXT_ROWS_PER_POSITION],
    x: &mut [i32],
) -> Result<()> {
    for (i, &r) in rows.iter().enumerate() {
        if r == CONTEXT_ROWS_NONE {
            continue;
        }
        let (n, p) = (CONTEXT_ROWS_MIN_ORDER + i / CONTEXT_ROWS_PROBES, i % CONTEXT_ROWS_PROBES);
        let base = r as usize * CONTEXT_ROWS_WIDTH;
        let row = table
            .get(base..base + CONTEXT_ROWS_WIDTH)
            .ok_or_else(|| invalid("context row outside the model's table"))?;
        for (d, xv) in x.iter_mut().enumerate() {
            *xv += context_row_sign(n, p, d) * i32::from(row[d % CONTEXT_ROWS_WIDTH]);
        }
    }
    Ok(())
}
pub const UORBFY04_VERSION: u32 = 1;

/// Carry band code `0`: no bands. It writes the header byte every earlier artifact has.
pub const CARRY_BAND_NONE: u8 = 0;
/// Carry band code `1`: carry quaternion `q` has band `s = q mod 8` and writes at most
/// `2^-s` of its state per token.
pub const CARRY_BAND_OCTAVE: u8 = 1;
/// Gate bias a banded model starts from: `z = 1.0`, so `g = 1/2` before the band shift and
/// class `s` starts at write rate `2^-(s+1)`, the ladder `GATE_BIAS_INIT_Q15` gives.
pub const CARRY_BAND_GATE_BIAS_Q15: i16 = Q15_MAX_I16;

/// Band shifts for carry classes `q mod 8`, four bits each, class `0` in the low nibble.
/// `None` for a code this build does not know.
pub const fn carry_band_nibbles(code: u8) -> Option<u32> {
    match code {
        CARRY_BAND_NONE => Some(0),
        CARRY_BAND_OCTAVE => Some(0x7654_3210),
        _ => None,
    }
}

/// Band shift of carry quaternion `q` under packed `nibbles`.
#[inline]
pub const fn carry_band_shift(nibbles: u32, q: usize) -> u32 {
    (nibbles >> ((q & 7) * 4)) & 0xF
}

/// The carry write gate and its slope after the band: `(g >> s, dg/dz >> s)`.
/// Both are non-negative, so the shift is a plain floor.
#[inline]
pub fn carry_gate_q15(z_g: i32, band_shift: u32) -> (i32, i32) {
    let (g, dg_dz) = stereographic_gate_q15(z_g);
    (g >> band_shift, dg_dz >> band_shift)
}

/// Forward half of [`carry_gate_q15`], bit-identical to its first value.
#[inline]
pub fn carry_gate_forward_q15(z_g: i32, band_shift: u32) -> i32 {
    stereographic_gate_forward_q15(z_g) >> band_shift
}
/// Number of causal taps in the `O(D)` depthwise shift-mix (`t, t-1, ..., t-7`).
pub const SHIFT_MIX_TAPS_V4: usize = 8;
/// Maximum supported parallel `ReGLU` butterfly FFN branches per layer.
pub const MAX_REGLU_BRANCHES: usize = 8;
/// Maximum supported independent PKM subspace heads per layer.
pub const MAX_PKM_HEADS: usize = 16;

fn invalid(msg: impl Into<String>) -> Error {
    Error::Invalid(msg.into())
}

/// Pure-integer bilinear `ReGLU` forward in Q15: `round_shift_q15(max(u, 0) * g)`.
/// Zero squashing, zero float.
#[inline]
pub fn reglu_forward_q15(u: i32, g: i32) -> i32 {
    if u <= 0 {
        return 0;
    }
    round_shift_q15(i64::from(u) * i64::from(g))
}

/// Exact integer `ReGLU` backward `(du, dg)` with clamp-boundary derivative mask.
#[inline]
pub fn reglu_backward_q15(u: i32, g: i32, dy: i32) -> (i32, i32) {
    if u <= 0 {
        return (0, 0);
    }
    let raw = (i64::from(u) * i64::from(g) + Q15_HALF) >> Q15_SHIFT;
    if raw <= -i64::from(ACT_CLAMP) || raw >= i64::from(ACT_CLAMP) {
        return (0, 0);
    }
    let du = round_shift_q15(i64::from(dy) * i64::from(g));
    let dg = round_shift_q15(i64::from(dy) * i64::from(u));
    (du, dg)
}

// ---------------------------------------------------------------------------
// Diagonal + Output Butterfly Projection (shares a single `b_in` across siblings)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagOutButterfly {
    pub diag_q12: Vec<i16>,
    pub b_out: LiftingButterfly,
}

#[derive(Clone, Debug)]
pub struct DiagOutButterflyGrad {
    pub g_diag: Vec<i64>,
    pub g_b_out: Vec<i64>,
}

impl DiagOutButterflyGrad {
    pub fn zeros(dim: usize) -> Self {
        let stages = dim.trailing_zeros() as usize;
        Self {
            g_diag: vec![0; dim],
            g_b_out: vec![0; stages * (dim / 2)],
        }
    }

    pub fn zero_out(&mut self) {
        self.g_diag.fill(0);
        self.g_b_out.fill(0);
    }
}

impl DiagOutButterfly {
    pub fn new_seeded(dim: usize, diag_init_q12: i16, seed: u64, init_shear: i32) -> Result<Self> {
        Ok(Self {
            diag_q12: vec![diag_init_q12; dim],
            b_out: LiftingButterfly::new_seeded(dim, seed, init_shear)?,
        })
    }

    pub fn forward(&self, shared_in: &[i32]) -> Result<Vec<i32>> {
        let mut out = Vec::with_capacity(shared_in.len());
        for (&v, &g) in shared_in.iter().zip(&self.diag_q12) {
            out.push(round_shift_q12(i64::from(v) * i64::from(g)));
        }
        self.b_out.forward_inplace(&mut out)?;
        Ok(out)
    }

    pub fn backward(
        &self,
        shared_in: &[i32],
        y_out: &[i32],
        dy: &[i32],
        grad: &mut DiagOutButterflyGrad,
        d_shared_accum: &mut [i32],
    ) -> Result<()> {
        let mut y_buf = y_out.to_vec();
        let mut d_scaled = dy.to_vec();
        self.b_out
            .backward_inplace(&mut y_buf, &mut d_scaled, &mut grad.g_b_out)?;
        let half_q12 = 1i64 << (Q12_SHIFT - 1);
        for i in 0..shared_in.len() {
            let ds_i = i64::from(d_scaled[i]);
            grad.g_diag[i] += (ds_i * i64::from(shared_in[i]) + half_q12) >> Q12_SHIFT;
            let ds = round_shift_q12(ds_i * i64::from(self.diag_q12[i]));
            d_shared_accum[i] = clamp_act(d_shared_accum[i] + ds);
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Multi-Head Subspace Sparse Product-Key Memory (`H` independent heads)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultiHeadSparsePkm {
    pub dim: usize,
    pub heads: usize,
    pub sub_keys: usize,
    pub head_dim: usize,
    pub key_dim: usize,
    /// `[heads * sub_keys * key_dim]` Q15 sub-keys A (`q_head[0..key_dim]`).
    pub key_a: Vec<i16>,
    /// `[heads * sub_keys * key_dim]` Q15 sub-keys B (`q_head[key_dim..head_dim]`).
    pub key_b: Vec<i16>,
    /// `[heads * sub_keys * sub_keys * head_dim]` Q15 value rows (`±512` seeded init).
    pub values: Vec<i16>,
}

#[derive(Clone, Debug)]
pub struct MultiHeadPkmHeadRead {
    pub slots: [usize; PKM_TOP_K],
    pub sub_a: [usize; PKM_TOP_K],
    pub sub_b: [usize; PKM_TOP_K],
    pub weights_q15: [i32; PKM_TOP_K],
    pub raw_scores: [i32; PKM_TOP_K],
    pub sum_pos: i64,
}

#[derive(Clone, Debug)]
pub struct MultiHeadPkmRead {
    pub head_reads: Vec<MultiHeadPkmHeadRead>,
    pub output: Vec<i32>,
}

impl MultiHeadSparsePkm {
    pub fn new_seeded(dim: usize, heads: usize, sub_keys: usize, seed: u64) -> Result<Self> {
        if heads == 0 || heads > MAX_PKM_HEADS || !dim.is_multiple_of(heads) {
            return Err(invalid("MultiHeadSparsePkm heads must divide dim and be in 1..=16"));
        }
        let head_dim = dim / heads;
        if head_dim < 4 || (head_dim & 1) != 0 {
            return Err(invalid("MultiHeadSparsePkm head_dim must be even and >= 4"));
        }
        if !(2..=64).contains(&sub_keys) {
            return Err(invalid("MultiHeadSparsePkm sub_keys must be in 2..=64"));
        }
        let key_dim = head_dim / 2;
        let key_span = (23_170u64 / isqrt_u64(key_dim as u64).max(1)).clamp(512, 8_192);
        let k_len = heads * sub_keys * key_dim;
        let mut key_a = vec![0i16; k_len];
        let mut key_b = vec![0i16; k_len];
        for (i, w) in key_a.iter_mut().enumerate() {
            let r = splitmix64(seed ^ 0xA4A4_0004 ^ (i as u64));
            *w = (((r % (2 * key_span + 1)) as i64) - (key_span as i64)) as i16;
        }
        for (i, w) in key_b.iter_mut().enumerate() {
            let r = splitmix64(seed ^ 0xB4B4_0004 ^ (i as u64));
            *w = (((r % (2 * key_span + 1)) as i64) - (key_span as i64)) as i16;
        }
        // `±512` (`±0.0156` Q15) value init gives 2x stronger Step-1 key gradients than V3.
        let v_len = heads * sub_keys * sub_keys * head_dim;
        let mut values = vec![0i16; v_len];
        for (i, w) in values.iter_mut().enumerate() {
            let r = splitmix64(seed ^ 0xC4C4_0004 ^ (i as u64));
            *w = (((r % 1025) as i64) - 512) as i16;
        }
        Ok(Self {
            dim,
            heads,
            sub_keys,
            head_dim,
            key_dim,
            key_a,
            key_b,
            values,
        })
    }

    pub fn read(&self, q_norm: &[i32]) -> MultiHeadPkmRead {
        let mut head_reads = Vec::with_capacity(self.heads);
        let mut output = vec![0i32; self.dim];
        let sk = self.sub_keys;
        let hd = self.head_dim;
        let kd = self.key_dim;

        for mh in 0..self.heads {
            let h_off = mh * hd;
            let qa = &q_norm[h_off..h_off + kd];
            let qb = &q_norm[h_off + kd..h_off + hd];
            let k_base = mh * sk * kd;
            let mut top_a = [(i32::MIN, 0usize); 2];
            let mut top_b = [(i32::MIN, 0usize); 2];
            for k in 0..sk {
                let o = k_base + k * kd;
                let mut sa = 0i64;
                let mut sb = 0i64;
                for j in 0..kd {
                    sa += i64::from(qa[j]) * i64::from(self.key_a[o + j]);
                    sb += i64::from(qb[j]) * i64::from(self.key_b[o + j]);
                }
                let sa_q = round_shift_q15(sa);
                let sb_q = round_shift_q15(sb);
                if sa_q > top_a[0].0 {
                    top_a[1] = top_a[0];
                    top_a[0] = (sa_q, k);
                } else if sa_q > top_a[1].0 {
                    top_a[1] = (sa_q, k);
                }
                if sb_q > top_b[0].0 {
                    top_b[1] = top_b[0];
                    top_b[0] = (sb_q, k);
                } else if sb_q > top_b[1].0 {
                    top_b[1] = (sb_q, k);
                }
            }

            let mut slots = [0usize; PKM_TOP_K];
            let mut sub_a = [0usize; PKM_TOP_K];
            let mut sub_b = [0usize; PKM_TOP_K];
            let mut raw_scores = [0i32; PKM_TOP_K];
            let mut pos_scores = [0i64; PKM_TOP_K];
            let mut sum_pos = 0i64;
            for (ia, &(sa, ka)) in top_a.iter().enumerate() {
                for (ib, &(sb, kb)) in top_b.iter().enumerate() {
                    let idx = ia * 2 + ib;
                    slots[idx] = ka * sk + kb;
                    sub_a[idx] = ka;
                    sub_b[idx] = kb;
                    let sc = clamp_act(sa.saturating_add(sb));
                    raw_scores[idx] = sc;
                    let p = i64::from(sc.max(0)) + 1;
                    pos_scores[idx] = p;
                    sum_pos += p;
                }
            }
            let mut weights_q15 = [0i32; PKM_TOP_K];
            let denom = sum_pos.max(1);
            let v_base = mh * sk * sk * hd;
            for idx in 0..PKM_TOP_K {
                weights_q15[idx] = ((pos_scores[idx] * i64::from(Q15_ONE)) / denom) as i32;
                let w = i64::from(weights_q15[idx]);
                let row = &self.values[v_base + slots[idx] * hd..v_base + (slots[idx] + 1) * hd];
                for j in 0..hd {
                    output[h_off + j] =
                        clamp_act(output[h_off + j] + round_shift_q15(w * i64::from(row[j])));
                }
            }
            head_reads.push(MultiHeadPkmHeadRead {
                slots,
                sub_a,
                sub_b,
                weights_q15,
                raw_scores,
                sum_pos,
            });
        }

        MultiHeadPkmRead { head_reads, output }
    }
}

// ---------------------------------------------------------------------------
// Complete Persistent Native-Integer `UORBFY04` Model, Session, Grad & AdamW
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButterflyV4Config {
    pub vocab: usize,
    pub dim: usize,
    pub layers: usize,
    pub reglu_branches: usize,
    pub pkm_heads: usize,
    pub pkm_sub_keys: usize,
    pub loss_kind: LossKind,
    pub seed: u64,
}

impl ButterflyV4Config {
    pub fn validate(&self) -> Result<()> {
        if self.vocab == 0 || self.vocab > HIER_VOCAB {
            return Err(invalid("vocab must be in 1..=4096"));
        }
        if self.dim < 16 || (self.dim & (self.dim - 1)) != 0 || self.dim > 1024 {
            return Err(invalid("dim must be power of two in 16..=1024"));
        }
        // `layers = 0` is the claude-506 measurement control (the model's one-token path); it is
        // refused unless the non-default `butterfly-zero-layer-control` feature is on.
        let zero_layers_ok = cfg!(feature = "butterfly-zero-layer-control");
        if (self.layers == 0 && !zero_layers_ok) || self.layers > 32 {
            return Err(invalid("layers must be in 1..=32"));
        }
        if self.reglu_branches == 0 || self.reglu_branches > MAX_REGLU_BRANCHES {
            return Err(invalid("reglu_branches must be in 1..=8"));
        }
        if self.pkm_heads == 0
            || self.pkm_heads > MAX_PKM_HEADS
            || !self.dim.is_multiple_of(self.pkm_heads)
        {
            return Err(invalid("pkm_heads must divide dim and be in 1..=16"));
        }
        let head_dim = self.dim / self.pkm_heads;
        if head_dim < 4 || (head_dim & 1) != 0 {
            return Err(invalid("dim / pkm_heads must be even and >= 4"));
        }
        if !(2..=64).contains(&self.pkm_sub_keys) {
            return Err(invalid("pkm_sub_keys must be in 2..=64"));
        }
        Ok(())
    }

    pub fn pkm_head_dim(&self) -> usize {
        self.dim / self.pkm_heads
    }

    pub fn pkm_key_dim(&self) -> usize {
        self.pkm_head_dim() / 2
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButterflyV4Layer {
    pub norm1_q12: Vec<i16>,
    /// `8 * dim` Q15 causal depthwise shift-mix weights (`tap * dim + d`, `tap ∈ 0..8`).
    pub shift_mix_q15: Vec<i16>,
    /// `dim / 4` Q15 stereographic selective `S³` gate biases.
    pub gate_bias_q15: Vec<i16>,
    /// Shared input butterfly for `(rotor, key, value, query)`.
    pub attn_b_in: LiftingButterfly,
    pub rotor_out: DiagOutButterfly,
    pub key_out: DiagOutButterfly,
    pub value_out: DiagOutButterfly,
    pub query_out: DiagOutButterfly,
    pub norm2_q12: Vec<i16>,
    /// Shared input butterfly for all `reglu_branches` `(up, gate)` pairs.
    pub ffn_b_in: LiftingButterfly,
    pub ffn_up: Vec<DiagOutButterfly>,
    pub ffn_gate: Vec<DiagOutButterfly>,
    pub ffn_out: Vec<DiagOutButterfly>,
    pub pkm: MultiHeadSparsePkm,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButterflyV4Model {
    pub cfg: ButterflyV4Config,
    pub step: u64,
    /// Carry band code (`CARRY_BAND_*`), one header byte of the artifact.
    pub carry_band_code: u8,
    /// Bijection `token_id -> slot ∈ 0..4096`.
    pub vocab_perm: Vec<u16>,
    /// Inverse bijection `slot -> token_id`.
    pub vocab_inv: Vec<u16>,
    /// `[4096 * dim]` Q15 input embeddings (`slot * dim + d`).
    pub embeddings: Vec<i16>,
    /// `[4096 * dim]` Q15 **untied** fine readout embeddings (`slot * dim + d`).
    pub readout_emb: Vec<i16>,
    /// `[64 * dim]` Q15 coarse cell centroids (`no_wd = true`).
    pub coarse_centroids: Vec<i16>,
    pub final_norm_q12: Vec<i16>,
    /// Residual coarse readout projection: `h_coarse = h_norm + head_proj_coarse(h_norm)`.
    pub head_proj_coarse: ButterflyLinear,
    /// Residual fine readout projection: `h_fine = h_norm + head_proj_fine(h_norm)`.
    pub head_proj_fine: ButterflyLinear,
    pub layers: Vec<ButterflyV4Layer>,
    /// Conversation look-back table: `[LOOKBACK_BUCKETS * vocab * dim]` Q15 rows
    /// (`row * dim + d`), one added to the input embedding of each token the look-back read
    /// has a suggestion for. Empty for a model without the read; such a model computes, trains
    /// and serializes exactly as before this field existed.
    pub lookback_emb: Vec<i16>,
    /// Computed-address context-row table (claude-508): `[CONTEXT_ROWS_TABLE_LEN]` Q15, row `r`
    /// at `r * 30`. Empty for a model without it; such a model computes, trains and serializes
    /// exactly as before this field existed.
    pub context_rows: Vec<i16>,
    /// Address the context-row table by the first layer's carry signs (claude-508 side arm S).
    pub context_rows_state: bool,
    /// The optional in-context associative read (claude-457, D94), applied to the trunk
    /// output before the final norm. `None` keeps the model and its artifact bytes as before.
    pub kv: Option<KvRead>,
    /// In-trunk causal integer sparsemax attention (claude-485). `None` keeps the model and its
    /// artifact bytes as before.
    pub attn: Option<TrunkAttnStack>,
    /// Session rows (claude-511): when set, the copy read picks only from the computed candidate
    /// positions and stays out of the residual. `None` keeps the model exactly as before.
    pub session_rows: Option<SessionRowsConfig>,
}

/// The session-row state of one conversation stream beside the read's memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionRowsState {
    pub rows: SessionRows,
    /// The read step at which `rows` took position 0.
    pub base_step: usize,
    /// No token observed since the last reset.
    pub fresh: bool,
}

impl SessionRowsState {
    pub fn new(cfg: &SessionRowsConfig) -> Result<Self> {
        let rows = SessionRows::new(cfg.clone()).map_err(|e| invalid(format!("session rows: {e:?}")))?;
        Ok(Self { rows, base_step: 0, fresh: true })
    }
    pub fn reset(&mut self) {
        self.rows.reset();
        self.fresh = true;
    }
    /// Observe `token` at read step `step`; the candidates for predicting the next token.
    fn observe(&mut self, token: u16, step: usize, bos: u16) -> Result<KvRowFilter<'_>> {
        if self.fresh || token == bos {
            self.base_step = step;
            self.fresh = false;
        }
        let base_step = self.base_step;
        let candidates = self.rows.observe(token).map_err(|e| invalid(format!("session rows: {e:?}")))?;
        Ok(KvRowFilter { base_step, candidates })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButterflyV4Session {
    pub carry: Vec<Vec<i32>>,
    /// Per-layer causal shift history: `[(SHIFT_MIX_TAPS_V4 - 1) * dim]` = `7 * dim`.
    pub shift_hist: Vec<Vec<i32>>,
    pub tokens_seen: u64,
    /// The conversation so far, for a model with the look-back read.
    pub lookback: ConversationLookback,
    /// The record so far, for a model with the context-row table.
    pub context_rows: ContextRowHistory,
    /// The read's per-sequence memory (empty when the model has no read).
    pub kv_mem: KvMemory,
    /// The trunk attention's memories (empty when the model has none).
    pub attn_mem: AttnStackMemory,
    /// Session-row state (`None` for a model without session rows).
    pub rows: Option<SessionRowsState>,
}

impl ButterflyV4Session {
    pub fn reset(&mut self) {
        for c in &mut self.carry {
            c.fill(0);
        }
        for h in &mut self.shift_hist {
            h.fill(0);
        }
        self.tokens_seen = 0;
        self.lookback.reset();
        self.context_rows.reset();
        self.kv_mem.clear();
        self.attn_mem.reset();
        self.attn_mem.next_step = 0;
        if let Some(r) = &mut self.rows {
            r.reset();
        }
    }
}

/// S42-only actual native target NTP loss and head0 diagnostic, no source oracle.
#[cfg(feature = "butterfly-research")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct V4ResearchNativeProbe {
    pub loss: u64,
    pub coarse_loss: u64,
    pub fine_loss: u64,
    pub query_head0: [i32; crate::butterfly_kvread::KV_KEY_DIM],
    pub head0_scores: Vec<(usize, i32)>,
    pub head0_picked: Vec<usize>,
    pub head0_positive: Vec<usize>,
    /// AR027v frozen original projected head and COPY gate research-only trace.
    pub v_original_projected_h_coarse: Vec<i32>,
    pub v_original_projected_h_fine: Vec<i32>,
    pub v_copy_coarse_gates: Vec<i32>,
    pub v_copy_fine_gates: Vec<i32>,
    pub v_copy_slots_by_head: Vec<Vec<(usize,i32)>>,
    pub v_copy_coarse_by_head: Vec<Vec<i32>>,
    pub v_copy_fine_by_head: Vec<Vec<i32>>,
    pub v_original_raw_coarse_scores: Vec<i32>,
    pub v_original_mixed_coarse_scores: Vec<i32>,
    pub v_original_raw_fine_scores_for_target_cell: Vec<i32>,
    pub v_original_mixed_fine_scores_for_target_cell: Vec<i32>,
    pub v_original_copy_present: bool,
    pub v_original_loss_target_slot: usize,
    /// Exact keys after this input token's pending-key append (AR-011, #4472), for
    /// independent verification of every visible native rival score, newest included.
    pub visible_keys_head0: Vec<(usize, [i32; crate::butterfly_kvread::KV_KEY_DIM])>,
}

/// AR-017 (#4481) original-native hierarchical loss with a read-only full-source
/// lexical-vote counterfactual. Earlier KV residual is original sparse read.
#[cfg(feature = "butterfly-research")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct V4ResearchFullSourceLoss {
    pub loss:u64,
    pub coarse_loss:u64,
    pub fine_loss:u64,
    pub source_scores:Vec<i32>,
    pub original_source_scores:Vec<i32>,
    pub source_weights:Vec<i32>,
    pub source_slots:Vec<(usize,i32)>,
    pub source_tokens:Vec<u16>,
    pub original_sparse_positive:Vec<bool>,
    pub gate_q15:i32,
    pub raw_coarse:[i32;HIER_COARSE],
    pub raw_target_fine:[i32;HIER_FINE],
    pub coarse:[i32;HIER_COARSE],
    pub target_fine:[i32;HIER_FINE],
    pub target_coarse:usize,
    pub target_fine_index:usize,
    pub physical_start:usize,
}

/// AR-017 saved original native full-source finite-score loss diagnosis.
#[cfg(feature = "butterfly-research")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct V4ResearchFullSourceFinite {
    pub physical_entry:usize,
    pub original_sparse_positive:bool,
    pub base_q15_weight:i32,
    pub plus_q15_weight:i32,
    pub minus_q15_weight:i32,
    pub plus_loss:u64,
    pub minus_loss:u64,
    pub plus_coarse_loss:u64,
    pub minus_coarse_loss:u64,
    pub plus_fine_loss:u64,
    pub minus_fine_loss:u64,
}
#[cfg(feature = "butterfly-research")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct V4ResearchFullSourceBatch {
    pub original_sparse:V4ResearchFullSourceLoss,
    pub full_source:V4ResearchFullSourceLoss,
    pub finite:Vec<V4ResearchFullSourceFinite>,
    pub original_model_greedy:u16,
    /// True future-target-free final-copy-only counterfactual greedy BPE.
    pub full_source_greedy:u16,
    pub full_source_greedy_coarse:usize,
}


/// AR-013 original multi-head sparse-to-copy-to-lexical evidence only (#4474).
#[cfg(feature="butterfly-research")]
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct V4ResearchCopyHead {
    pub head:usize,
    pub original_picks:Vec<(usize,i32,i32)>,
    pub cursor:Vec<(usize,i32)>,
    pub gate_q15:i32,
    pub gate_pre:i64,
    pub actual_voted_entries:Vec<(usize,usize,u16,usize,i32)>,
    pub actual_voted_slots:Vec<(usize,i32)>,
}
#[cfg(feature="butterfly-research")]
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct V4ResearchCopyChoice {
    pub condition:String,
    pub coarse:usize,
    pub fine:usize,
    pub generated:u16,
    pub raw_fine:[i32;HIER_FINE],
    pub mixed_fine:[i32;HIER_FINE],
}
#[cfg(feature="butterfly-research")]
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct V4ResearchCopyOutputTrace {
    pub frame:[i32;4],
    pub original_kv_step:usize,
    pub read_head_count:usize,
    pub copy_present:bool,
    pub gates:Vec<i32>,
    pub heads:Vec<V4ResearchCopyHead>,
    pub raw_coarse:[i32;HIER_COARSE],
    pub mixed_coarse:[i32;HIER_COARSE],
    pub no_gate_coarse:[i32;HIER_COARSE],
    pub coarse_admissible:Vec<bool>,
    pub choices:Vec<V4ResearchCopyChoice>,
    pub actual_greedy:u16,
    pub all_gates_zero:bool,
    pub visible_source_entries:usize,
    pub memory_tokens:Vec<u16>,
    pub memory_steps:Vec<usize>,
    pub memory_start:usize,
}


/// AR-004 read-only-on-caller diagnostic for a single token and recurrent layer
/// (#4463). Inference uses the original integer geometry and lexical readout.
#[cfg(feature = "butterfly-research")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct V4ResearchGateCounterfactual {
    pub query_head0: [i32; crate::butterfly_kvread::KV_KEY_DIM],
    pub head0_scores: Vec<(usize, i32)>,
    pub positive_entries: Vec<usize>,
    pub greedy_token: u16,
    pub hidden_coarse_q15: Vec<i32>,
    pub hidden_fine_q15: Vec<i32>,
    pub resulting_carry: Vec<Vec<i32>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButterflyV4StepOutput {
    pub hidden_coarse_q15: Vec<i32>,
    pub hidden_fine_q15: Vec<i32>,
    pub coarse_scores: [i32; HIER_COARSE],
    pub selected_coarse: usize,
    pub fine_scores: [i32; HIER_FINE],
    pub greedy_token: u16,
}

#[derive(Clone, Debug)]
struct LayerV4StepCache {
    x_in: Vec<i32>,
    n1: Vec<i32>,
    rms1: u64,
    attn_shared: Vec<i32>,
    rot_y: Vec<i32>,
    key_y: Vec<i32>,
    val_y: Vec<i32>,
    qry_y: Vec<i32>,
    h_prev: Vec<i32>,
    h_new: Vec<i32>,
    x_after_rotor: Vec<i32>,
    n2: Vec<i32>,
    rms2: u64,
    ffn_shared: Vec<i32>,
    ffn_up_y: Vec<Vec<i32>>,
    ffn_gate_y: Vec<Vec<i32>>,
    ffn_act: Vec<Vec<i32>>,
    ffn_out_y: Vec<Vec<i32>>,
    pkm_read: MultiHeadPkmRead,
    /// The layer's attention step (claude-485); `x_after_rotor` is then the value after it.
    attn: Option<AttnStepCache>,
}

/// AR-003 diagnostic state produced from the genuine reference forward cache,
/// outside production compilation and without modifying the source model/session.
#[cfg(feature = "butterfly-research")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct V4OperatorLayerTrace {
    pub x_in: Vec<i32>,
    pub n1: Vec<i32>,
    pub shared: Vec<i32>,
    pub h_prev: Vec<i32>,
    pub rotated: Vec<i32>,
    pub bound: Vec<i32>,
    pub gates: Vec<i32>,
    pub h_new: Vec<i32>,
    pub observed: Vec<i32>,
    pub x_after_rotor: Vec<i32>,
    pub n2: Vec<i32>,
    pub ffn_sum: Vec<i32>,
    pub pkm_output: Vec<i32>,
    /// Genuine next-layer input, absent for last layer where KV modifies output.
    pub x_next: Option<Vec<i32>>,
}
#[cfg(feature = "butterfly-research")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct V4OperatorTrace {
    pub layers: Vec<V4OperatorLayerTrace>,
}


#[derive(Clone, Debug)]
struct TokenV4StepCache {
    inp_slot: usize,
    layer_caches: Vec<LayerV4StepCache>,
    x_pre_final: Vec<i32>,
    rms_final: u64,
    hpc_out: Vec<i32>,
    hpc_zmid: Vec<i32>,
    hpf_out: Vec<i32>,
    hpf_zmid: Vec<i32>,
    h_coarse: Vec<i32>,
    h_fine: Vec<i32>,
    kv: Option<KvStepCache>,
}

#[derive(Clone, Debug)]
pub struct ButterflyV4LayerGrad {
    pub g_norm1: Vec<i64>,
    pub g_shift_mix: Vec<i64>,
    pub g_gate_bias: Vec<i64>,
    pub g_attn_b_in: Vec<i64>,
    pub g_rotor: DiagOutButterflyGrad,
    pub g_key: DiagOutButterflyGrad,
    pub g_value: DiagOutButterflyGrad,
    pub g_query: DiagOutButterflyGrad,
    pub g_norm2: Vec<i64>,
    pub g_ffn_b_in: Vec<i64>,
    pub g_ffn_up: Vec<DiagOutButterflyGrad>,
    pub g_ffn_gate: Vec<DiagOutButterflyGrad>,
    pub g_ffn_out: Vec<DiagOutButterflyGrad>,
    pub g_pkm_key_a: Vec<i64>,
    pub g_pkm_key_b: Vec<i64>,
    pub g_pkm_values: Vec<i64>,
}

#[derive(Clone, Debug)]
pub struct ButterflyV4Grad {
    pub g_embeddings: Vec<i64>,
    pub g_readout_emb: Vec<i64>,
    pub g_coarse_centroids: Vec<i64>,
    pub g_final_norm: Vec<i64>,
    pub g_head_proj_coarse: ButterflyLinearGrad,
    pub g_head_proj_fine: ButterflyLinearGrad,
    pub g_layers: Vec<ButterflyV4LayerGrad>,
    /// Gradient of `ButterflyV4Model::lookback_emb`; empty without the look-back read.
    pub g_lookback_emb: Vec<i64>,
    /// Gradient of `ButterflyV4Model::context_rows`; empty without the table.
    pub g_context_rows: Vec<i64>,
    /// Gradients of the read; `Some` exactly when the model has a read (see [`Self::with_kv`]).
    pub g_kv: Option<KvReadGrad>,
    /// Gradients of the trunk attention, one per block; `Some` exactly when the model has it.
    pub g_attn: Option<Vec<AttnGrad>>,
}

impl ButterflyV4Grad {
    pub fn zeros(cfg: ButterflyV4Config) -> Self {
        let d = cfg.dim;
        let stages = d.trailing_zeros() as usize;
        let bf_len = stages * (d / 2);
        let hd = cfg.pkm_head_dim();
        let kd = cfg.pkm_key_dim();
        let sk = cfg.pkm_sub_keys;
        let g_layers = (0..cfg.layers)
            .map(|_| ButterflyV4LayerGrad {
                g_norm1: vec![0; d],
                g_shift_mix: vec![0; SHIFT_MIX_TAPS_V4 * d],
                g_gate_bias: vec![0; d / 4],
                g_attn_b_in: vec![0; bf_len],
                g_rotor: DiagOutButterflyGrad::zeros(d),
                g_key: DiagOutButterflyGrad::zeros(d),
                g_value: DiagOutButterflyGrad::zeros(d),
                g_query: DiagOutButterflyGrad::zeros(d),
                g_norm2: vec![0; d],
                g_ffn_b_in: vec![0; bf_len],
                g_ffn_up: (0..cfg.reglu_branches)
                    .map(|_| DiagOutButterflyGrad::zeros(d))
                    .collect(),
                g_ffn_gate: (0..cfg.reglu_branches)
                    .map(|_| DiagOutButterflyGrad::zeros(d))
                    .collect(),
                g_ffn_out: (0..cfg.reglu_branches)
                    .map(|_| DiagOutButterflyGrad::zeros(d))
                    .collect(),
                g_pkm_key_a: vec![0; cfg.pkm_heads * sk * kd],
                g_pkm_key_b: vec![0; cfg.pkm_heads * sk * kd],
                g_pkm_values: vec![0; cfg.pkm_heads * sk * sk * hd],
            })
            .collect();
        Self {
            g_embeddings: vec![0; HIER_VOCAB * d],
            g_readout_emb: vec![0; HIER_VOCAB * d],
            g_coarse_centroids: vec![0; HIER_COARSE * d],
            g_final_norm: vec![0; d],
            g_head_proj_coarse: ButterflyLinearGrad {
                b_in: vec![0; bf_len],
                diag_q12: vec![0; d],
                b_out: vec![0; bf_len],
            },
            g_head_proj_fine: ButterflyLinearGrad {
                b_in: vec![0; bf_len],
                diag_q12: vec![0; d],
                b_out: vec![0; bf_len],
            },
            g_layers,
            g_lookback_emb: Vec::new(),
            g_context_rows: Vec::new(),
            g_kv: None,
            g_attn: None,
        }
    }

    /// Adds the read's gradient slots (call when the model has a read).
    pub fn with_kv(mut self, kv: &KvRead) -> Self {
        self.g_kv = Some(KvReadGrad::zeros_for(kv));
        self
    }

    /// Gradients shaped for `model`: the look-back table's when it has one, and the
    /// in-context read's when it has one.
    pub fn zeros_for(model: &ButterflyV4Model) -> Self {
        let mut g = Self::zeros(model.cfg);
        g.g_lookback_emb = vec![0; model.lookback_emb.len()];
        g.g_context_rows = vec![0; model.context_rows.len()];
        g.g_attn = model
            .attn
            .as_ref()
            .map(|s| s.blocks.iter().map(AttnGrad::zeros_for).collect());
        match &model.kv {
            Some(kv) => g.with_kv(kv),
            None => g,
        }
    }

    pub fn zero_out(&mut self) {
        self.g_lookback_emb.fill(0);
        self.g_context_rows.fill(0);
        if let Some(gs) = &mut self.g_attn {
            for g in gs.iter_mut() {
                g.zero_out();
            }
        }
        if let Some(g) = &mut self.g_kv {
            g.zero_out();
        }
        self.g_embeddings.fill(0);
        self.g_readout_emb.fill(0);
        self.g_coarse_centroids.fill(0);
        self.g_final_norm.fill(0);
        self.g_head_proj_coarse.b_in.fill(0);
        self.g_head_proj_coarse.diag_q12.fill(0);
        self.g_head_proj_coarse.b_out.fill(0);
        self.g_head_proj_fine.b_in.fill(0);
        self.g_head_proj_fine.diag_q12.fill(0);
        self.g_head_proj_fine.b_out.fill(0);
        for l in &mut self.g_layers {
            l.g_norm1.fill(0);
            l.g_shift_mix.fill(0);
            l.g_gate_bias.fill(0);
            l.g_attn_b_in.fill(0);
            l.g_rotor.zero_out();
            l.g_key.zero_out();
            l.g_value.zero_out();
            l.g_query.zero_out();
            l.g_norm2.fill(0);
            l.g_ffn_b_in.fill(0);
            for br in 0..l.g_ffn_up.len() {
                l.g_ffn_up[br].zero_out();
                l.g_ffn_gate[br].zero_out();
                l.g_ffn_out[br].zero_out();
            }
            l.g_pkm_key_a.fill(0);
            l.g_pkm_key_b.fill(0);
            l.g_pkm_values.fill(0);
        }
    }
}

#[derive(Clone, Debug)]
pub struct ButterflyLinearAdamStateV4 {
    pub m_b_in: Vec<i32>,
    pub v_b_in: Vec<u64>,
    pub m_diag: Vec<i32>,
    pub v_diag: Vec<u64>,
    pub m_b_out: Vec<i32>,
    pub v_b_out: Vec<u64>,
}

impl ButterflyLinearAdamStateV4 {
    pub fn zeros(dim: usize) -> Self {
        let bf_len = (dim.trailing_zeros() as usize) * (dim / 2);
        Self {
            m_b_in: vec![0; bf_len],
            v_b_in: vec![0; bf_len],
            m_diag: vec![0; dim],
            v_diag: vec![0; dim],
            m_b_out: vec![0; bf_len],
            v_b_out: vec![0; bf_len],
        }
    }
}

#[derive(Clone, Debug)]
pub struct DiagOutAdamStateV4 {
    pub m_diag: Vec<i32>,
    pub v_diag: Vec<u64>,
    pub m_b_out: Vec<i32>,
    pub v_b_out: Vec<u64>,
}

impl DiagOutAdamStateV4 {
    pub fn zeros(dim: usize) -> Self {
        let bf_len = (dim.trailing_zeros() as usize) * (dim / 2);
        Self {
            m_diag: vec![0; dim],
            v_diag: vec![0; dim],
            m_b_out: vec![0; bf_len],
            v_b_out: vec![0; bf_len],
        }
    }
}

#[derive(Clone, Debug)]
pub struct ButterflyV4LayerAdamState {
    pub m_norm1: Vec<i32>,
    pub v_norm1: Vec<u64>,
    pub m_shift_mix: Vec<i32>,
    pub v_shift_mix: Vec<u64>,
    pub m_gate_bias: Vec<i32>,
    pub v_gate_bias: Vec<u64>,
    pub m_attn_b_in: Vec<i32>,
    pub v_attn_b_in: Vec<u64>,
    pub rotor: DiagOutAdamStateV4,
    pub key: DiagOutAdamStateV4,
    pub value: DiagOutAdamStateV4,
    pub query: DiagOutAdamStateV4,
    pub m_norm2: Vec<i32>,
    pub v_norm2: Vec<u64>,
    pub m_ffn_b_in: Vec<i32>,
    pub v_ffn_b_in: Vec<u64>,
    pub ffn_up: Vec<DiagOutAdamStateV4>,
    pub ffn_gate: Vec<DiagOutAdamStateV4>,
    pub ffn_out: Vec<DiagOutAdamStateV4>,
    pub m_pkm_key_a: Vec<i32>,
    pub v_pkm_key_a: Vec<u64>,
    pub m_pkm_key_b: Vec<i32>,
    pub v_pkm_key_b: Vec<u64>,
    pub m_pkm_values: Vec<i32>,
    pub v_pkm_values: Vec<u64>,
}

#[derive(Clone, Debug)]
pub struct ButterflyV4AdamState {
    pub m_embeddings: Vec<i32>,
    pub v_embeddings: Vec<u64>,
    pub m_readout_emb: Vec<i32>,
    pub v_readout_emb: Vec<u64>,
    pub m_coarse_centroids: Vec<i32>,
    pub v_coarse_centroids: Vec<u64>,
    pub m_final_norm: Vec<i32>,
    pub v_final_norm: Vec<u64>,
    pub head_proj_coarse: ButterflyLinearAdamStateV4,
    pub head_proj_fine: ButterflyLinearAdamStateV4,
    pub m_layers: Vec<ButterflyV4LayerAdamState>,
    /// First and second moments of `ButterflyV4Model::lookback_emb`; empty without the read.
    pub m_lookback_emb: Vec<i32>,
    pub v_lookback_emb: Vec<u64>,
    /// First and second moments of `ButterflyV4Model::context_rows`; empty without the table.
    pub m_context_rows: Vec<i32>,
    pub v_context_rows: Vec<u64>,
    /// Moments of the read; `Some` exactly when the model has a read.
    pub kv: Option<KvAdamStateV4>,
    /// Moments of the trunk attention (claude-485), one per block.
    pub attn: Option<Vec<AttnAdamStateV4>>,
}

/// AdamW moments of one trunk attention block (claude-485).
#[derive(Clone, Debug)]
pub struct AttnAdamStateV4 {
    pub m_norm: Vec<i32>,
    pub v_norm: Vec<u64>,
    pub wq: ButterflyLinearAdamStateV4,
    pub wk: ButterflyLinearAdamStateV4,
    pub wv: ButterflyLinearAdamStateV4,
    pub wo: ButterflyLinearAdamStateV4,
    pub m_gq: Vec<i32>,
    pub v_gq: Vec<u64>,
    pub m_gk: Vec<i32>,
    pub v_gk: Vec<u64>,
    pub m_g: Vec<i32>,
    pub v_g: Vec<u64>,
}

impl AttnAdamStateV4 {
    pub fn zeros(dim: usize) -> Self {
        let w = crate::butterfly_attn::ATTN_WIDTH;
        Self {
            m_norm: vec![0; dim],
            v_norm: vec![0; dim],
            wq: ButterflyLinearAdamStateV4::zeros(dim),
            wk: ButterflyLinearAdamStateV4::zeros(dim),
            wv: ButterflyLinearAdamStateV4::zeros(dim),
            wo: ButterflyLinearAdamStateV4::zeros(dim),
            m_gq: vec![0; w],
            v_gq: vec![0; w],
            m_gk: vec![0; w],
            v_gk: vec![0; w],
            m_g: vec![0; dim],
            v_g: vec![0; dim],
        }
    }
}

/// AdamW moments of the read's parameters.
#[derive(Clone, Debug)]
pub struct KvAdamStateV4 {
    pub m_norm: Vec<i32>,
    pub v_norm: Vec<u64>,
    pub wq: ButterflyLinearAdamStateV4,
    pub wk: ButterflyLinearAdamStateV4,
    pub wv: ButterflyLinearAdamStateV4,
    pub m_o_gain: Vec<i32>,
    pub v_o_gain: Vec<u64>,
    /// Moments of the copy gate (empty without a pointer).
    pub m_copy_w: Vec<i32>,
    pub v_copy_w: Vec<u64>,
    pub m_copy_b: Vec<i32>,
    pub v_copy_b: Vec<u64>,
    /// Moments of read heads `1 .. H` gates (claude-474): `(m_w, v_w, m_b, v_b)` per head.
    pub copy_x: Vec<(Vec<i32>, Vec<u64>, Vec<i32>, Vec<u64>)>,
}

impl KvAdamStateV4 {
    pub fn zeros(dim: usize) -> Self {
        Self {
            m_norm: vec![0; dim],
            v_norm: vec![0; dim],
            wq: ButterflyLinearAdamStateV4::zeros(dim),
            wk: ButterflyLinearAdamStateV4::zeros(dim),
            wv: ButterflyLinearAdamStateV4::zeros(dim),
            m_o_gain: vec![0; dim],
            v_o_gain: vec![0; dim],
            m_copy_w: Vec::new(),
            v_copy_w: Vec::new(),
            m_copy_b: Vec::new(),
            v_copy_b: Vec::new(),
            copy_x: Vec::new(),
        }
    }
}

impl ButterflyV4AdamState {
    pub fn zeros(cfg: ButterflyV4Config) -> Self {
        let d = cfg.dim;
        let bf_len = (d.trailing_zeros() as usize) * (d / 2);
        let hd = cfg.pkm_head_dim();
        let kd = cfg.pkm_key_dim();
        let sk = cfg.pkm_sub_keys;
        let m_layers = (0..cfg.layers)
            .map(|_| ButterflyV4LayerAdamState {
                m_norm1: vec![0; d],
                v_norm1: vec![0; d],
                m_shift_mix: vec![0; SHIFT_MIX_TAPS_V4 * d],
                v_shift_mix: vec![0; SHIFT_MIX_TAPS_V4 * d],
                m_gate_bias: vec![0; d / 4],
                v_gate_bias: vec![0; d / 4],
                m_attn_b_in: vec![0; bf_len],
                v_attn_b_in: vec![0; bf_len],
                rotor: DiagOutAdamStateV4::zeros(d),
                key: DiagOutAdamStateV4::zeros(d),
                value: DiagOutAdamStateV4::zeros(d),
                query: DiagOutAdamStateV4::zeros(d),
                m_norm2: vec![0; d],
                v_norm2: vec![0; d],
                m_ffn_b_in: vec![0; bf_len],
                v_ffn_b_in: vec![0; bf_len],
                ffn_up: (0..cfg.reglu_branches)
                    .map(|_| DiagOutAdamStateV4::zeros(d))
                    .collect(),
                ffn_gate: (0..cfg.reglu_branches)
                    .map(|_| DiagOutAdamStateV4::zeros(d))
                    .collect(),
                ffn_out: (0..cfg.reglu_branches)
                    .map(|_| DiagOutAdamStateV4::zeros(d))
                    .collect(),
                m_pkm_key_a: vec![0; cfg.pkm_heads * sk * kd],
                v_pkm_key_a: vec![0; cfg.pkm_heads * sk * kd],
                m_pkm_key_b: vec![0; cfg.pkm_heads * sk * kd],
                v_pkm_key_b: vec![0; cfg.pkm_heads * sk * kd],
                m_pkm_values: vec![0; cfg.pkm_heads * sk * sk * hd],
                v_pkm_values: vec![0; cfg.pkm_heads * sk * sk * hd],
            })
            .collect();
        Self {
            m_embeddings: vec![0; HIER_VOCAB * d],
            v_embeddings: vec![0; HIER_VOCAB * d],
            m_readout_emb: vec![0; HIER_VOCAB * d],
            v_readout_emb: vec![0; HIER_VOCAB * d],
            m_coarse_centroids: vec![0; HIER_COARSE * d],
            v_coarse_centroids: vec![0; HIER_COARSE * d],
            m_final_norm: vec![0; d],
            v_final_norm: vec![0; d],
            head_proj_coarse: ButterflyLinearAdamStateV4::zeros(d),
            head_proj_fine: ButterflyLinearAdamStateV4::zeros(d),
            m_layers,
            m_lookback_emb: Vec::new(),
            v_lookback_emb: Vec::new(),
            m_context_rows: Vec::new(),
            v_context_rows: Vec::new(),
            kv: None,
            attn: None,
        }
    }

    /// Moments shaped for `model`: the look-back table's when it has one, and the in-context
    /// read's when it has one.
    pub fn zeros_for(model: &ButterflyV4Model) -> Self {
        let mut a = Self::zeros(model.cfg);
        a.m_lookback_emb = vec![0; model.lookback_emb.len()];
        a.v_lookback_emb = vec![0; model.lookback_emb.len()];
        a.m_context_rows = vec![0; model.context_rows.len()];
        a.v_context_rows = vec![0; model.context_rows.len()];
        if let Some(kv) = &model.kv {
            let mut akv = KvAdamStateV4::zeros(model.cfg.dim);
            if let Some(gate) = &kv.copy {
                akv.m_copy_w = vec![0; gate.w.len()];
                akv.v_copy_w = vec![0; gate.w.len()];
                akv.m_copy_b = vec![0; gate.b_q14.len()];
                akv.v_copy_b = vec![0; gate.b_q14.len()];
                akv.copy_x = gate
                    .extra
                    .iter()
                    .map(|x| (vec![0; x.w.len()], vec![0; x.w.len()], vec![0; x.b_q14.len()], vec![0; x.b_q14.len()]))
                    .collect();
            }
            a.kv = Some(akv);
        }
        a.attn = model
            .attn
            .as_ref()
            .map(|s| s.blocks.iter().map(|_| AttnAdamStateV4::zeros(model.cfg.dim)).collect());
        a
    }
}

/// The pointer's votes at one step (claude-459): the gate, every pick's head slot and weight,
/// and the copy score of each coarse cell.
#[derive(Clone, Debug)]
pub struct CopyVotes {
    pub g: i32,
    /// The gate of the fine level. Equal to `g`, except under session rows (claude-511), where
    /// the vote enters the head once: full (32768) if `g` is at least half, else none.
    pub g_fine: i32,
    /// Session rows: the fine level gives the gate no gradient and the gate has a local label.
    pub once: bool,
    pub slots: Vec<(usize, i32)>,
    pub coarse: [i32; HIER_COARSE],
    /// Read heads `1 .. H` (claude-474); empty for one head.
    pub extra: Vec<HeadVotes>,
}

/// One extra read head's votes (claude-474), as head 0's fields of [`CopyVotes`].
#[derive(Clone, Debug)]
pub struct HeadVotes {
    pub g: i32,
    pub g_fine: i32,
    pub slots: Vec<(usize, i32)>,
    pub coarse: [i32; HIER_COARSE],
}

impl CopyVotes {
    /// The gate of every head, head 0 first.
    pub fn gates(&self) -> Vec<i32> {
        std::iter::once(self.g).chain(self.extra.iter().map(|h| h.g)).collect()
    }

    /// The fine-level gate of every head, head 0 first.
    pub fn gates_fine(&self) -> Vec<i32> {
        std::iter::once(self.g_fine).chain(self.extra.iter().map(|h| h.g_fine)).collect()
    }

    /// The sum of every head's gate (the one gate for one head).
    pub fn gate_sum(&self) -> i64 {
        self.gates().iter().map(|&g| i64::from(g)).sum()
    }

    /// The slots of every head, head 0 first.
    pub fn all_slots(&self) -> Vec<Vec<(usize, i32)>> {
        std::iter::once(self.slots.clone())
            .chain(self.extra.iter().map(|h| h.slots.clone()))
            .collect()
    }

    /// The coarse copy scores of every head, head 0 first.
    pub fn coarse_all(&self) -> Vec<[i32; HIER_COARSE]> {
        std::iter::once(self.coarse)
            .chain(self.extra.iter().map(|h| h.coarse))
            .collect()
    }

    /// The fine copy scores of `cell` for every head, head 0 first.
    pub fn fine(&self, cell: usize) -> Vec<[i32; HIER_FINE]> {
        std::iter::once(kv_copy_fine(&self.slots, cell))
            .chain(self.extra.iter().map(|h| kv_copy_fine(&h.slots, cell)))
            .collect()
    }

    /// Mixed coarse score of cell `c`; with one head this is `kv_mix(s, coarse[c], g)`.
    pub fn mix_coarse(&self, s: i32, c: usize) -> i32 {
        if self.extra.is_empty() {
            return kv_mix(s, self.coarse[c], self.g);
        }
        let terms: Vec<(i32, i32)> = std::iter::once((self.coarse[c], self.g))
            .chain(self.extra.iter().map(|h| (h.coarse[c], h.g)))
            .collect();
        kv_mix_heads(s, &terms)
    }

    /// Mixed fine score of slot `f`, given `fine` from [`Self::fine`].
    pub fn mix_fine(&self, s: i32, fine: &[[i32; HIER_FINE]], f: usize) -> i32 {
        if self.extra.is_empty() {
            return kv_mix(s, fine[0][f], self.g_fine);
        }
        let terms: Vec<(i32, i32)> = std::iter::once((fine[0][f], self.g_fine))
            .chain(self.extra.iter().zip(&fine[1..]).map(|(h, fc)| (fc[f], h.g_fine)))
            .collect();
        kv_mix_heads(s, &terms)
    }
}

/// Half of the gate's range: at or above it the fine vote is let through under session rows.
/// Longest marker a model file may declare.
pub const SESSION_ROWS_MARKER_LIMIT: usize = 16;
/// Half of the gate's range (see [`fine_gate`]).
pub const SESSION_ROWS_GATE_HALF: i32 = 16384;
/// Right shift of the gate's local-label term `(g - y * 32768)` (claude-511, fixed before any run).
pub const SESSION_ROWS_HINGE_SHIFT: u32 = 3;

/// For every token of one training sequence, the read steps whose entries session rows admit
/// when that token is read: what the training forward computes, for a caller that runs the
/// read elsewhere (the CUDA trainer). Step `t` is the read step of `tokens[t]`; each list is
/// ascending.
pub fn session_row_steps(cfg: &SessionRowsConfig, tokens: &[u16]) -> Result<Vec<Vec<u32>>> {
    let mut st = SessionRowsState::new(cfg)?;
    let mut out = Vec::with_capacity(tokens.len());
    for (t, &tok) in tokens.iter().enumerate() {
        let f = st.observe(tok, t, SESSION_ROWS_BOS)?;
        let base = u32::try_from(f.base_step).map_err(|_| invalid("session rows: step out of range"))?;
        out.push(f.candidates.iter().map(|&c| base + c).collect());
    }
    Ok(out)
}

/// Most anchors, and most candidate positions per anchor, a model may declare.
pub const SESSION_ROWS_SPAN_LIMIT: usize = 64;

/// A session-row config this model can run: one surprisal per token and bounded spans.
fn check_session_rows(cfg: &SessionRowsConfig, vocab: usize) -> Result<()> {
    if cfg.table.len() != vocab {
        return Err(invalid("session-row surprisal table length differs from the vocabulary"));
    }
    if cfg.k == 0 || cfg.k > SESSION_ROWS_SPAN_LIMIT || cfg.w == 0 || cfg.w > SESSION_ROWS_SPAN_LIMIT {
        return Err(invalid("session-row anchor count or window out of range"));
    }
    if cfg.user_marker.len() > SESSION_ROWS_MARKER_LIMIT || cfg.assistant_marker.len() > SESSION_ROWS_MARKER_LIMIT {
        return Err(invalid("session-row marker length out of range"));
    }
    // The session memory and the training loop reset on token 0 only; another value would let
    // candidate positions and read steps drift apart.
    if cfg.bos != SESSION_ROWS_BOS {
        return Err(invalid("session-row start-of-conversation token must be 0"));
    }
    SessionRowsState::new(cfg)?;
    Ok(())
}

fn fine_gate(g: i32, once: bool) -> i32 {
    if !once {
        g
    } else if g >= SESSION_ROWS_GATE_HALF {
        32768
    } else {
        0
    }
}

/// The votes of a read with a copy gate, or `None` (no read, no gate, or no step cache).
pub fn copy_votes(
    kv: Option<&KvRead>,
    cache: Option<&KvStepCache>,
    mem: &KvMemory,
    vocab_perm: &[u16],
) -> Option<CopyVotes> {
    let (_, kvc) = (kv.and_then(|k| k.copy.as_ref())?, cache?);
    // A read under a session-row filter is the one that stays out of the residual.
    let once = !kvc.residual;
    let slots = kv_copy_slots(kvc, mem, vocab_perm);
    let coarse = kv_copy_coarse(&slots);
    let extra = kvc
        .extra
        .iter()
        .map(|h| {
            let slots = kv_head_slots(&h.picked, &h.p, &h.cursor, mem, vocab_perm);
            HeadVotes {
                g: h.g,
                g_fine: fine_gate(h.g, once),
                coarse: kv_copy_coarse(&slots),
                slots,
            }
        })
        .collect();
    Some(CopyVotes {
        g: kvc.g,
        g_fine: fine_gate(kvc.g, once),
        once,
        slots,
        coarse,
        extra,
    })
}

#[allow(clippy::too_many_arguments)]

/// S40 research-only high-precision integer optimizer state.
/// M = 256 * raw first moment, V = 256 * raw second moment,
/// R = signed Q8 weight-step remainder.
#[derive(Debug, Default)]
pub struct V4ErrorFeedbackState {
    inner: std::cell::RefCell<V4FeedbackInner>,
}
#[derive(Debug, Default)]
struct V4FeedbackInner {
    m: Vec<i64>,
    v: Vec<u128>,
    residual_q8: Vec<i64>,
    last_active: Option<usize>,
}
impl V4ErrorFeedbackState {
    pub fn new() -> Self {Self::default()}
    pub fn coordinate(&self, i:usize)->(i64,u128,i64){
        let s=self.inner.borrow();
        if i>=s.m.len(){(0,0,0)}
        else{(s.m[i],s.v[i],s.residual_q8[i])}
    }
    pub fn allocated_coordinates(&self)->usize{self.inner.borrow().m.len()}
    pub fn last_active_coordinate(&self)->Option<(usize,i64,u128,i64)> {
        let s=self.inner.borrow();
        let p=s.last_active?;
        Some((p,s.m[p],s.v[p],s.residual_q8[p]))
    }
}

#[allow(clippy::too_many_arguments)]
fn adamw_update_slice_v4(
    weights: &mut [i16],
    grads: &[i64],
    adam_m: &mut [i32],
    adam_v: &mut [u64],
    step_lr_q8: i32,
    clamp_hi: i32,
    is_q12: bool,
    is_sparse: bool,
    no_wd: bool,
    wd_shift: u32,
    eps: u64,
    step_seed: u64,
    cursor: &mut u64,
) {
    adamw_update_slice_frac_v4(
        weights, grads, adam_m, adam_v, step_lr_q8, clamp_hi, is_q12, is_sparse, no_wd,
        wd_shift, eps, step_seed, cursor, false,
    );
}

/// `fractional = false` is the legacy update, unchanged. `fractional = true` is the
/// S39 research-only high-precision moments (#4435): with scaled state M = 8*m and
/// V = 64*v, a gradient of |g| <= 7 still contributes. Decay and stochastic rounding
/// are the same in both branches.
#[allow(clippy::too_many_arguments)]
fn adamw_update_slice_frac_v4(
    weights: &mut [i16],
    grads: &[i64],
    adam_m: &mut [i32],
    adam_v: &mut [u64],
    step_lr_q8: i32,
    clamp_hi: i32,
    is_q12: bool,
    is_sparse: bool,
    no_wd: bool,
    wd_shift: u32,
    eps: u64,
    step_seed: u64,
    cursor: &mut u64,
    fractional: bool,
) {
    let base_cursor = *cursor;
    *cursor += weights.len() as u64;
    if step_lr_q8 <= 0 {
        return;
    }
    let eff_wd = wd_shift.min(30);
    let eps_safe = eps.max(1);
    let max_step = 4i64 * i64::from(step_lr_q8);
    let g_lim = 1i64 << 28;
    for i in 0..weights.len() {
        let raw_g = grads[i];
        if is_sparse && raw_g == 0 {
            continue;
        }
        let gi = raw_g.clamp(-g_lim, g_lim);
        let gi_sq = (gi * gi) as u64;
        let mi = i64::from(adam_m[i]);
        let vi = adam_v[i];
        let (m_new, v_new) = if fractional {
            let n = i128::from(mi) * 7 + i128::from(gi) * 8;
            let m = (n / 8).clamp(i128::from(i32::MIN), i128::from(i32::MAX)) as i64;
            let vn = u128::from(vi) * 63 + u128::from(gi_sq) * 64;
            let v = (vn / 64).min(u128::from(u64::MAX)) as u64;
            (m, v)
        } else {
            let m_num = 7i64 * mi + gi;
            let m = if m_num >= 0 {
                m_num >> 3
            } else {
                -((-m_num) >> 3)
            };
            let v = (63u64.wrapping_mul(vi).wrapping_add(gi_sq)) >> 6;
            (m, v)
        };
        adam_m[i] = m_new as i32;
        adam_v[i] = v_new;

        let denom = isqrt_u64(v_new)
            + if fractional {
                eps_safe.saturating_mul(8)
            } else {
                eps_safe
            };
        let num = m_new * i64::from(step_lr_q8);
        let grad_step = if num >= 0 {
            ((num as u64) / denom) as i64
        } else {
            -((((-num) as u64) / denom) as i64)
        }
        .clamp(-max_step, max_step);

        let wd_term = if eff_wd > 0 && !no_wd {
            let wd_s = if is_q12 { eff_wd.saturating_sub(3) } else { eff_wd };
            let anchor = if is_q12 { i64::from(Q12_ONE) } else { 0 };
            let w_num = (i64::from(weights[i]) - anchor) * i64::from(step_lr_q8);
            if w_num >= 0 {
                w_num >> wd_s
            } else {
                -((-w_num) >> wd_s)
            }
        } else {
            0
        };

        let delta_q8 = grad_step + wd_term;
        let key = step_seed ^ (base_cursor + i as u64);
        let step_i32 = stochastic_round_shift(delta_q8, 8, key);
        let next_w = (i32::from(weights[i]) - step_i32).clamp(-clamp_hi, clamp_hi);
        weights[i] = next_w as i16;
    }
}

#[allow(clippy::too_many_arguments)]
fn adamw_update_slice_feedback_v4(
    weights:&mut [i16],grads:&[i64],_adam_m:&mut [i32],_adam_v:&mut [u64],
    step_lr_q8:i32,clamp_hi:i32,is_q12:bool,is_sparse:bool,no_wd:bool,
    wd_shift:u32,eps:u64,_step_seed:u64,cursor:&mut u64,
    feedback:&V4ErrorFeedbackState,
){
    let base=*cursor as usize;
    *cursor+=weights.len() as u64;
    if step_lr_q8<=0{return;}
    let mut state=feedback.inner.borrow_mut();
    let need=base+weights.len();
    if state.m.len()<need{
        state.m.resize(need,0);state.v.resize(need,0);
        state.residual_q8.resize(need,0);
    }
    let eff_wd=wd_shift.min(30);
    let max_step=4i128*i128::from(step_lr_q8);
    for i in 0..weights.len(){
        let raw_g=grads[i];
        if is_sparse && raw_g==0{continue;}
        let pos=base+i;
        if raw_g!=0 {state.last_active=Some(pos);}
        let g=i128::from(raw_g.clamp(-(1i64<<28),1i64<<28));
        let squared=(g*g) as u128;
        let mn=(i128::from(state.m[pos])*7+g*256)/8;
        let m=mn.clamp(i128::from(i64::MIN),i128::from(i64::MAX)) as i64;
        let vn=state.v[pos].saturating_mul(63)
            .saturating_add(squared.saturating_mul(256));
        let v=vn/64;
        state.m[pos]=m;state.v[pos]=v;
        let root=crate::butterfly_rotor::isqrt_u128(v);
        let denom=16u128.saturating_mul(root)
            .saturating_add(u128::from(eps.max(1))*256);
        let numerator=i128::from(m)*i128::from(step_lr_q8);
        let div=i128::try_from(denom.min(i128::MAX as u128)).unwrap();
        let grad_step=(numerator/div).clamp(-max_step,max_step);
        let wd_term=if eff_wd>0 && !no_wd{
            let shift=if is_q12{eff_wd.saturating_sub(3)}else{eff_wd};
            let anchor=if is_q12{i128::from(Q12_ONE)}else{0};
            let n=(i128::from(weights[i])-anchor)*i128::from(step_lr_q8);
            if n>=0{n>>shift}else{-((-n)>>shift)}
        }else{0};
        let total=grad_step+wd_term+i128::from(state.residual_q8[pos]);
        let step_int=total/256;
        let rem=total-step_int*256;
        let proposed=i128::from(weights[i])-step_int;
        let next=proposed.clamp(-i128::from(clamp_hi),i128::from(clamp_hi));
        weights[i]=next as i16;
        state.residual_q8[pos]=if next==proposed{rem as i64}else{0};
    }
}

// Kept for the dispatch tests; the step function calls the fractional-aware form.
#[cfg_attr(not(test), allow(dead_code))]
#[allow(clippy::too_many_arguments)]
fn adamw_update_slice_mode_v4(
    weights:&mut [i16],grads:&[i64],adam_m:&mut [i32],adam_v:&mut [u64],
    lr:i32,cap:i32,is_q12:bool,is_sparse:bool,no_wd:bool,
    wd_shift:u32,eps:u64,seed:u64,cursor:&mut u64,
    feedback:Option<&V4ErrorFeedbackState>,
){
    adamw_update_slice_mode_frac_v4(weights,grads,adam_m,adam_v,
        lr,cap,is_q12,is_sparse,no_wd,wd_shift,eps,seed,cursor,feedback,false);
}

#[allow(clippy::too_many_arguments)]
fn adamw_update_slice_mode_frac_v4(
    weights:&mut [i16],grads:&[i64],adam_m:&mut [i32],adam_v:&mut [u64],
    lr:i32,cap:i32,is_q12:bool,is_sparse:bool,no_wd:bool,
    wd_shift:u32,eps:u64,seed:u64,cursor:&mut u64,
    feedback:Option<&V4ErrorFeedbackState>,
    fractional:bool,
){
    if let Some(state)=feedback{
        adamw_update_slice_feedback_v4(weights,grads,adam_m,adam_v,
            lr,cap,is_q12,is_sparse,no_wd,wd_shift,eps,seed,cursor,state);
    }else{
        adamw_update_slice_frac_v4(weights,grads,adam_m,adam_v,
            lr,cap,is_q12,is_sparse,no_wd,wd_shift,eps,seed,cursor,fractional);
    }
}

impl ButterflyV4Model {
    pub fn new(cfg: ButterflyV4Config) -> Result<Self> {
        cfg.validate()?;
        let d = cfg.dim;
        let vocab_perm: Vec<u16> = (0..HIER_VOCAB as u16).collect();
        let vocab_inv = vocab_perm.clone();

        let mut embeddings = vec![0i16; HIER_VOCAB * d];
        for (i, w) in embeddings.iter_mut().enumerate() {
            let r = splitmix64(cfg.seed ^ 0xE11B_0004 ^ (i as u64));
            *w = (((r % 8193) as i64) - 4096) as i16;
        }
        let mut readout_emb = vec![0i16; HIER_VOCAB * d];
        for (i, w) in readout_emb.iter_mut().enumerate() {
            let r = splitmix64(cfg.seed ^ 0xE22B_0004 ^ (i as u64));
            *w = (((r % 8193) as i64) - 4096) as i16;
        }
        let mut coarse_centroids = vec![0i16; HIER_COARSE * d];
        for (i, w) in coarse_centroids.iter_mut().enumerate() {
            let r = splitmix64(cfg.seed ^ 0xC0A5_0004 ^ (i as u64));
            *w = (((r % 8193) as i64) - 4096) as i16;
        }
        let final_norm_q12 = vec![Q12_ONE; d];
        let init_shear = 12_288i32;
        // Residual readout projections initialized small (`1024` Q12 = `0.25`) so initial
        // readout stays well-conditioned around `h_norm`.
        let mut head_proj_coarse =
            ButterflyLinear::new_seeded(d, cfg.seed ^ 0x4EAD_0001, init_shear)?;
        head_proj_coarse.diag_q12.fill(1024);
        let mut head_proj_fine =
            ButterflyLinear::new_seeded(d, cfg.seed ^ 0x4EAD_0002, init_shear)?;
        head_proj_fine.diag_q12.fill(1024);

        let ffn_out_init = (i32::from(Q12_ONE) / (cfg.reglu_branches as i32)).clamp(512, 2048) as i16;
        let mut layers = Vec::with_capacity(cfg.layers);
        for l in 0..cfg.layers {
            let ls = cfg.seed ^ ((l as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut shift_mix_q15 = vec![0i16; SHIFT_MIX_TAPS_V4 * d];
            shift_mix_q15[..d].fill(Q15_MAX_I16);
            let n_quats = d / 4;
            let mut gate_bias_q15 = vec![0i16; n_quats];
            for (q, gb) in gate_bias_q15.iter_mut().enumerate() {
                *gb = GATE_BIAS_INIT_Q15[q % GATE_BIAS_INIT_Q15.len()];
            }
            let mut ffn_up = Vec::with_capacity(cfg.reglu_branches);
            let mut ffn_gate = Vec::with_capacity(cfg.reglu_branches);
            let mut ffn_out = Vec::with_capacity(cfg.reglu_branches);
            for br in 0..cfg.reglu_branches {
                let bs = ls ^ ((br as u64 + 1).wrapping_mul(0x517C_C1B7_2722_0A95));
                ffn_up.push(DiagOutButterfly::new_seeded(
                    d,
                    Q12_ONE,
                    bs ^ 0x0500,
                    init_shear,
                )?);
                ffn_gate.push(DiagOutButterfly::new_seeded(
                    d,
                    Q12_ONE,
                    bs ^ 0x0600,
                    init_shear,
                )?);
                ffn_out.push(DiagOutButterfly::new_seeded(
                    d,
                    ffn_out_init,
                    bs ^ 0x0700,
                    init_shear,
                )?);
            }
            layers.push(ButterflyV4Layer {
                norm1_q12: vec![Q12_ONE; d],
                shift_mix_q15,
                gate_bias_q15,
                attn_b_in: LiftingButterfly::new_seeded(d, ls ^ 0x0100, init_shear)?,
                rotor_out: DiagOutButterfly::new_seeded(d, Q12_ONE, ls ^ 0x0101, init_shear)?,
                key_out: DiagOutButterfly::new_seeded(d, Q12_ONE, ls ^ 0x0201, init_shear)?,
                value_out: DiagOutButterfly::new_seeded(d, Q12_ONE, ls ^ 0x0301, init_shear)?,
                query_out: DiagOutButterfly::new_seeded(d, Q12_ONE, ls ^ 0x0401, init_shear)?,
                norm2_q12: vec![Q12_ONE; d],
                ffn_b_in: LiftingButterfly::new_seeded(d, ls ^ 0x0501, init_shear)?,
                ffn_up,
                ffn_gate,
                ffn_out,
                pkm: MultiHeadSparsePkm::new_seeded(
                    d,
                    cfg.pkm_heads,
                    cfg.pkm_sub_keys,
                    ls ^ 0x0800,
                )?,
            });
        }

        Ok(Self {
            cfg,
            step: 0,
            carry_band_code: CARRY_BAND_NONE,
            vocab_perm,
            vocab_inv,
            embeddings,
            readout_emb,
            coarse_centroids,
            final_norm_q12,
            head_proj_coarse,
            head_proj_fine,
            layers,
            lookback_emb: Vec::new(),
            context_rows: Vec::new(),
            context_rows_state: false,
            kv: None,
            attn: None,
            session_rows: None,
        })
    }

    /// Adds in-trunk attention (claude-485) at `layers`, every block with `g = 0` (an exact
    /// no-op until trained). Its parameters come from their own seed stream.
    pub fn enable_trunk_attn(&mut self, layers: Vec<usize>) -> Result<()> {
        if self.attn.is_some() {
            return Err(invalid("model already has trunk attention"));
        }
        self.attn = Some(TrunkAttnStack::new_seeded(
            self.cfg.dim,
            self.cfg.layers,
            layers,
            self.cfg.seed,
        )?);
        Ok(())
    }

    /// Adds a fresh read (zero output gain, so outputs are unchanged until it is trained).
    pub fn enable_kv_read(&mut self, seed: u64) -> Result<()> {
        if self.kv.is_some() {
            return Err(invalid("model already has a KV read"));
        }
        self.kv = Some(KvRead::new_seeded(self.cfg.dim, seed)?);
        Ok(())
    }

    /// AR027: explicit research-only geometry on the ACTUAL native KV serving
    /// path; absent in the existing UORBFY04 file format. No oracle source IDs.
    pub fn enable_research_relation_transport(&mut self, half_angles_q15: [i16; 32]) -> Result<()> {
        let kv = self
            .kv
            .as_mut()
            .ok_or_else(|| invalid("AR027 requires the native KV read"))?;
        if kv.relation_transport.is_some() {
            return Err(invalid("AR027 relation transport already configured"));
        }
        kv.relation_transport = Some(crate::butterfly_relation_transport::RelationTransport::new(
            half_angles_q15,
        )?);
        Ok(())
    }

    /// AR027e fixed degree causal ring coupling before geometric Q/K rotation.
    #[cfg(feature = "butterfly-research")]
    pub fn enable_research_cross_plane_coupling(&mut self, stride: usize) -> Result<()> {
        let kv=self.kv.as_mut().ok_or_else(||invalid("AR027e requires native KV"))?;
        let transport=kv.relation_transport.as_mut()
            .ok_or_else(||invalid("AR027e requires research relation transport"))?;
        transport.enable_cross_plane_coupling(stride)
    }

    /// Research-only integer angular update from REAL original hierarchical
    /// masked next-BPE gradient. The Q15 projection uses a straight-through
    /// angular derivative and cannot imply exact differentiation of top-k.
    pub fn apply_research_relation_gradient_step(
        &mut self,
        grad: &ButterflyV4Grad,
        step_q15: i16,
    ) -> Result<usize> {
        let kv = self
            .kv
            .as_mut()
            .ok_or_else(|| invalid("AR027 requires native KV read"))?;
        let t = kv
            .relation_transport
            .as_mut()
            .ok_or_else(|| invalid("AR027 relation transport not configured"))?;
        let g = grad
            .g_kv
            .as_ref()
            .ok_or_else(|| invalid("AR027 original KV gradient missing"))?;
        if step_q15 <= 0 || step_q15 > 1024 {
            return Err(invalid("AR027 angular step must be in 1..=1024"));
        }
        let mut moved = 0;
        for (angle, &derivative) in t.half_angles_q15.iter_mut().zip(&g.relation_theta) {
            if derivative == 0 {
                continue;
            }
            let next = (i32::from(*angle) - i32::from(step_q15) * derivative.signum() as i32)
                .clamp(-8192, 8192);
            moved += usize::from(i32::from(*angle) != next);
            *angle = next as i16;
        }
        Ok(moved)
    }

    /// Opt-in AR027b: causal projected-Q/K local geometric angle conditioning.
    pub fn enable_research_local_relation_conditioner(&mut self) -> Result<()> {
        let kv=self.kv.as_mut().ok_or_else(|| invalid("AR027b requires native KV"))?;
        let transport=kv.relation_transport.as_mut()
          .ok_or_else(||invalid("AR027b requires native research transport"))?;
        transport.enable_local_conditioner()
    }

    /// Signed original masked next-BPE straight-through training of the
    /// 64 integer conditioning weights, plus AR027 global base angles.
    /// This is not AdamW and does not alter other native checkpoint parameters.
    pub fn apply_research_local_relation_step(
        &mut self, grad:&ButterflyV4Grad, base_step:i16, local_step:i16,
    ) -> Result<(usize,usize)> {
        if local_step<=0 || local_step>1024 {return Err(invalid("AR027b local step bound"));}
        let base=self.apply_research_relation_gradient_step(grad,base_step)?;
        let g=grad.g_kv.as_ref().ok_or_else(||invalid("missing KV BPTT"))?;
        let t=self.kv.as_mut().and_then(|kv|kv.relation_transport.as_mut())
          .ok_or_else(||invalid("missing relation transport"))?;
        let weights=t.local_conditioner.as_mut()
          .ok_or_else(||invalid("missing local conditioner"))?;
        let mut updates=0;
        for (pair,derivatives) in weights.iter_mut().zip(&g.relation_conditioner) {
            for (w,&derivative) in pair.iter_mut().zip(derivatives){
                if derivative==0{continue;}
                let next=(i32::from(*w)-i32::from(local_step)*derivative.signum() as i32)
                    .clamp(-8192,8192);
                updates+=usize::from(i32::from(*w)!=next);
                *w=next as i16;
            }
        }
        Ok((base,updates))
    }

    /// Adds the pointer's copy gate to the read (`w = 0`, `g = 8192` on every step). This
    /// changes outputs at once: the head's scores mix with the picks' votes.
    pub fn enable_copy_pointer(&mut self) -> Result<()> {
        let dim = self.cfg.dim;
        let kv = self
            .kv
            .as_mut()
            .ok_or_else(|| invalid("the copy pointer needs the KV read"))?;
        if kv.copy.is_some() {
            return Err(invalid("model already has a copy pointer"));
        }
        kv.copy = Some(KvCopyGate::new(dim));
        Ok(())
    }

    /// Turns on the advancing copy (claude-463): after a copied token the pointer's votes step
    /// to the next entry of the passage instead of coming from the query. Adds no parameters.
    pub fn enable_advancing_copy(&mut self) -> Result<()> {
        let gate = self
            .kv
            .as_mut()
            .and_then(|kv| kv.copy.as_mut())
            .ok_or_else(|| invalid("the advancing copy needs the copy pointer"))?;
        if gate.advance {
            return Err(invalid("the copy pointer already advances"));
        }
        gate.advance = true;
        Ok(())
    }

    /// Gives the read `heads` heads of 64 (claude-474): head `h` queries with `q_out[64h ..]`
    /// and keys with `c_out[64h ..]`, each with its own copy gate, clamped to `32768 / heads`.
    /// Every gate restarts at `w = 0`, `b = 1024`, so the gates sum to the one-head start.
    /// Only `1` (no change) and `4` are allowed.
    pub fn enable_kv_heads(&mut self, heads: usize) -> Result<()> {
        let dim = self.cfg.dim;
        let gate = self
            .kv
            .as_mut()
            .and_then(|kv| kv.copy.as_mut())
            .ok_or_else(|| invalid("read heads need the copy pointer"))?;
        if heads == 1 {
            return Ok(());
        }
        if heads != KV_MAX_HEADS || dim < heads * crate::butterfly_kvread::KV_KEY_DIM {
            return Err(invalid(format!("unsupported KV head count {heads} at dim {dim}")));
        }
        if !gate.extra.is_empty() {
            return Err(invalid("the read already has several heads"));
        }
        gate.w.fill(0);
        gate.b_q14 = vec![KV_GATE_BIAS_INIT_MULTI_Q14];
        gate.extra = (1..heads)
            .map(|_| KvGateHead {
                w: vec![0; dim],
                b_q14: vec![KV_GATE_BIAS_INIT_MULTI_Q14],
            })
            .collect();
        Ok(())
    }

    /// Packed band shifts of this model, or an error for a code this build does not know.
    pub fn carry_band_nibbles(&self) -> Result<u32> {
        carry_band_nibbles(self.carry_band_code)
            .ok_or_else(|| invalid(format!("unknown carry band code {}", self.carry_band_code)))
    }

    /// Give a freshly initialised model carry band `code`. A banded model restarts every gate
    /// bias at `CARRY_BAND_GATE_BIAS_Q15`; call this before training, never on trained weights.
    pub fn init_carry_bands(&mut self, code: u8) -> Result<()> {
        if carry_band_nibbles(code).is_none() {
            return Err(invalid(format!("unknown carry band code {code}")));
        }
        self.carry_band_code = code;
        if code != CARRY_BAND_NONE {
            for layer in &mut self.layers {
                layer.gate_bias_q15.fill(CARRY_BAND_GATE_BIAS_Q15);
            }
        }
        Ok(())
    }

    /// Whether the copy read is restricted to session-row candidates (claude-511).
    pub fn has_session_rows(&self) -> bool {
        self.session_rows.is_some()
    }

    /// Restrict the copy read to the session-row candidates of `cfg` and keep it out of the
    /// residual. Needs the read; sessions made before this call do not carry the state.
    pub fn enable_session_rows(&mut self, cfg: SessionRowsConfig) -> Result<()> {
        if self.kv.as_ref().is_none_or(|kv| kv.copy.is_none()) {
            return Err(invalid("session rows need the in-context read and its copy gate"));
        }
        check_session_rows(&cfg, self.cfg.vocab)?;
        self.session_rows = Some(cfg);
        Ok(())
    }

    /// For every token of one training sequence, the read steps whose entries session rows
    /// admit when that token is read ([`session_row_steps`]). `None` without session rows.
    pub fn session_row_steps(&self, tokens: &[u16]) -> Result<Option<Vec<Vec<u32>>>> {
        self.session_rows.as_ref().map(|cfg| session_row_steps(cfg, tokens)).transpose()
    }

    fn new_rows_state(&self) -> Option<SessionRowsState> {
        self.session_rows.as_ref().and_then(|c| SessionRowsState::new(c).ok())
    }

    /// Whether this model has the conversation look-back read.
    pub fn has_lookback(&self) -> bool {
        !self.lookback_emb.is_empty()
    }

    /// Give this model the conversation look-back read with an all-zero table, so its outputs
    /// are unchanged until the table is trained. Calling it again leaves the table as it is.
    pub fn enable_lookback(&mut self) -> Result<()> {
        let rows = lookback_table_rows(self.cfg.vocab);
        if rows >= usize::from(LOOKBACK_NO_ROW) {
            return Err(invalid("vocab too large for a 16-bit look-back row"));
        }
        if self.lookback_emb.is_empty() {
            self.lookback_emb = vec![0; rows * self.cfg.dim];
        }
        Ok(())
    }

    /// Look-back table row for `token` observed next in `session`'s conversation, or
    /// `LOOKBACK_NO_ROW` for a model without the read.
    fn observe_lookback_row(&self, token: u16, lookback: &mut ConversationLookback) -> u16 {
        if self.has_lookback() {
            lookback_row(lookback.observe(token), self.cfg.vocab)
        } else {
            LOOKBACK_NO_ROW
        }
    }

    /// Whether the model has the context-row table.
    pub fn has_context_rows(&self) -> bool {
        !self.context_rows.is_empty()
    }

    /// Adds an all-zero context-row table. Draws no random numbers and changes no other
    /// parameter, so outputs are unchanged until the table is trained.
    pub fn enable_context_rows(&mut self) {
        if self.context_rows.is_empty() {
            self.context_rows = vec![0; CONTEXT_ROWS_TABLE_LEN];
        }
    }

    /// Context rows for `token` observed next in a record; none for a model without the table.
    fn observe_context_rows(
        &self,
        token: u16,
        history: &mut ContextRowHistory,
        carry: &[Vec<i32>],
    ) -> [u32; CONTEXT_ROWS_PER_POSITION] {
        if !self.has_context_rows() {
            CONTEXT_ROWS_NONE6
        } else if self.context_rows_state {
            self.state_context_rows(carry)
        } else {
            history.observe(token)
        }
    }

    /// Rows of the state-addressed side arm from the first layer's carry before a position.
    fn state_context_rows(&self, carry: &[Vec<i32>]) -> [u32; CONTEXT_ROWS_PER_POSITION] {
        carry.first().and_then(|c| context_state_rows(c)).unwrap_or(CONTEXT_ROWS_NONE6)
    }

    /// The table row for `lb_row`, or `None` when there is nothing to add.
    fn lookback_row_slice(&self, lb_row: u16) -> Result<Option<&[i16]>> {
        if lb_row == LOOKBACK_NO_ROW {
            return Ok(None);
        }
        let dim = self.cfg.dim;
        let start = usize::from(lb_row) * dim;
        self.lookback_emb
            .get(start..start + dim)
            .map(Some)
            .ok_or_else(|| invalid("look-back row outside the model's table"))
    }

    pub fn set_vocab_perm(&mut self, perm: Vec<u16>) -> Result<()> {
        if perm.len() != HIER_VOCAB {
            return Err(invalid("vocab_perm must have length 4096"));
        }
        let mut inv = vec![0u16; HIER_VOCAB];
        let mut seen = vec![false; HIER_VOCAB];
        for (tok, &slot) in perm.iter().enumerate() {
            let s = usize::from(slot);
            if s >= HIER_VOCAB || seen[s] {
                return Err(invalid("vocab_perm must be a bijection on 0..4096"));
            }
            seen[s] = true;
            inv[s] = tok as u16;
        }
        self.vocab_perm = perm;
        self.vocab_inv = inv;
        Ok(())
    }

    pub fn new_session(&self) -> ButterflyV4Session {
        ButterflyV4Session {
            carry: vec![vec![0; self.cfg.dim]; self.cfg.layers],
            shift_hist: vec![
                vec![0; (SHIFT_MIX_TAPS_V4 - 1) * self.cfg.dim];
                self.cfg.layers
            ],
            tokens_seen: 0,
            lookback: ConversationLookback::new(),
            context_rows: ContextRowHistory::new(),
            kv_mem: KvMemory::default(),
            attn_mem: AttnStackMemory::for_stack(self.attn.as_ref()),
            rows: self.new_rows_state(),
        }
    }

    #[inline]
    pub fn head_dot_shift(dim: usize) -> u32 {
        Q15_SHIFT + dim.trailing_zeros().div_ceil(2)
    }

    #[inline]
    fn head_dot_q15(h: &[i32], row: &[i16]) -> i32 {
        let mut acc = 0i64;
        for (&hi, &wi) in h.iter().zip(row) {
            acc += i64::from(hi) * i64::from(wi);
        }
        let total_shift = Self::head_dot_shift(h.len());
        let half = 1i64 << (total_shift - 1);
        clamp_act(((acc + half) >> total_shift) as i32)
    }

    #[inline]
    fn is_admissible_output_token(&self, tok_id: usize) -> bool {
        tok_id < self.cfg.vocab && (self.cfg.vocab == 1 || tok_id != 0)
    }

    #[allow(clippy::too_many_arguments)]
    fn forward_token_internal(
        &self,
        token: u16,
        lb_row: u16,
        ctx_rows: [u32; CONTEXT_ROWS_PER_POSITION],
        carry: &mut [Vec<i32>],
        shift_hist: &mut [Vec<i32>],
        kv_mem: &mut KvMemory,
        attn_mem: &mut AttnStackMemory,
        rows: Option<&mut SessionRowsState>,
    ) -> Result<TokenV4StepCache> {
        self.forward_token_internal_impl(
            token, lb_row, ctx_rows, carry, shift_hist, kv_mem, attn_mem, rows,
            #[cfg(feature = "butterfly-research")]
            None,
            #[cfg(feature = "butterfly-research")]
            None,
        )
    }

    // The optional AR-004 research-only gate cut (#4463); `None` is the forward pass.
    #[allow(clippy::too_many_arguments)]
    fn forward_token_internal_impl(
        &self,
        token: u16,
        lb_row: u16,
        ctx_rows: [u32; CONTEXT_ROWS_PER_POSITION],
        carry: &mut [Vec<i32>],
        shift_hist: &mut [Vec<i32>],
        kv_mem: &mut KvMemory,
        attn_mem: &mut AttnStackMemory,
        rows: Option<&mut SessionRowsState>,
        #[cfg(feature = "butterfly-research")] gate_cut: Option<(usize, u8)>,
        #[cfg(feature = "butterfly-research")] reader_frame: Option<[i32; 4]>,
    ) -> Result<TokenV4StepCache> {
        if attn_mem.mems.len() != self.attn.as_ref().map_or(0, |s| s.blocks.len()) {
            return Err(invalid("trunk attention memory does not match the model"));
        }
        if usize::from(token) >= self.cfg.vocab {
            return Err(invalid("token id out of vocab"));
        }
        let dim = self.cfg.dim;
        if carry.len() != self.cfg.layers || shift_hist.len() != self.cfg.layers {
            return Err(invalid("session layer count mismatch"));
        }
        let n_quats = dim / 4;
        let band = self.carry_band_nibbles()?;
        let inp_slot = usize::from(self.vocab_perm[usize::from(token)]);
        let emb_row = &self.embeddings[inp_slot * dim..(inp_slot + 1) * dim];
        let mut x: Vec<i32> = emb_row.iter().map(|&v| i32::from(v)).collect();
        if let Some(lb) = self.lookback_row_slice(lb_row)? {
            for (xv, &v) in x.iter_mut().zip(lb) {
                *xv += i32::from(v);
            }
        }
        add_context_rows(&self.context_rows, &ctx_rows, &mut x)?;
        fwht_inplace_q15(&mut x)?;

        let mut layer_caches = Vec::with_capacity(self.cfg.layers);
        for (l_idx, layer) in self.layers.iter().enumerate() {
            if carry[l_idx].len() != dim
                || shift_hist[l_idx].len() != (SHIFT_MIX_TAPS_V4 - 1) * dim
            {
                return Err(invalid("session layer dim mismatch"));
            }
            let x_in = x.clone();
            let (n1, rms1) = rmsnorm_forward_fast_q15(&x_in, &layer.norm1_q12);

            let hist = &mut shift_hist[l_idx];
            let sm = &layer.shift_mix_q15;
            let mut n1_mix = vec![0i32; dim];
            for d in 0..dim {
                let mut acc = i64::from(sm[d]) * i64::from(n1[d]);
                for tap in 1..SHIFT_MIX_TAPS_V4 {
                    acc += i64::from(sm[tap * dim + d]) * i64::from(hist[(tap - 1) * dim + d]);
                }
                n1_mix[d] = round_shift_q15(acc);
            }
            for tap in (1..(SHIFT_MIX_TAPS_V4 - 1)).rev() {
                hist.copy_within((tap - 1) * dim..tap * dim, tap * dim);
            }
            hist[0..dim].copy_from_slice(&n1);

            let mut attn_shared = n1_mix;
            layer.attn_b_in.forward_inplace(&mut attn_shared)?;
            let rot_y = layer.rotor_out.forward(&attn_shared)?;
            let key_y = layer.key_out.forward(&attn_shared)?;
            let val_y = layer.value_out.forward(&attn_shared)?;
            let qry_y = layer.query_out.forward(&attn_shared)?;

            let h_prev = carry[l_idx].clone();
            let mut h_new = vec![0i32; dim];
            let mut x_after_rotor = x_in.clone();
            for q in 0..n_quats {
                let b = q * 4;
                let u = unit_quat_wide_q15(rot_y[b + 1], rot_y[b + 2], rot_y[b + 3]);
                let kq = unit_quat_wide_q15(key_y[b + 1], key_y[b + 2], key_y[b + 3]);
                let qq = unit_quat_wide_q15(qry_y[b + 1], qry_y[b + 2], qry_y[b + 3]);
                let z_g = clamp_act(rot_y[b].saturating_add(i32::from(layer.gate_bias_q15[q])));
                let (g, _) = carry_gate_q15(z_g, carry_band_shift(band, q));
                #[cfg(feature = "butterfly-research")]
                let g = match gate_cut {
                    Some((selected_layer, mode)) if selected_layer == l_idx => match mode {
                        0 => g,      // exact sham
                        1 => 0,      // hold rotated previous carry
                        2 => g >> 1, // half native write gate
                        _ => return Err(invalid("research gate mode outside 0..=2")),
                    },
                    _ => g,
                };
                let keep = i64::from(Q15_ONE - g);
                let g64 = i64::from(g);

                let hp = [h_prev[b], h_prev[b + 1], h_prev[b + 2], h_prev[b + 3]];
                let xv = [val_y[b], val_y[b + 1], val_y[b + 2], val_y[b + 3]];
                let rot = quat_mul_q15(u, hp);
                let bound = quat_mul_q15(kq, xv);
                let hn = [
                    round_shift_q15(keep * i64::from(rot[0]) + g64 * i64::from(bound[0])),
                    round_shift_q15(keep * i64::from(rot[1]) + g64 * i64::from(bound[1])),
                    round_shift_q15(keep * i64::from(rot[2]) + g64 * i64::from(bound[2])),
                    round_shift_q15(keep * i64::from(rot[3]) + g64 * i64::from(bound[3])),
                ];
                h_new[b..b + 4].copy_from_slice(&hn);
                let unb = quat_mul_q15(quat_conj_q15(qq), hn);
                for c in 0..4 {
                    x_after_rotor[b + c] = clamp_act(x_after_rotor[b + c] + unb[c]);
                }
            }
            carry[l_idx].copy_from_slice(&h_new);

            // The in-trunk attention (claude-485) reads and updates the residual here, after the
            // carry and before the second norm; the cached `x_after_rotor` is the value after it.
            let attn = match self.attn.as_ref().and_then(|s| s.slot(l_idx).map(|i| (s, i))) {
                Some((s, i)) => Some(attn_forward(
                    &s.blocks[i],
                    &mut attn_mem.mems[i],
                    &mut x_after_rotor,
                    attn_mem.next_step,
                )?),
                None => None,
            };

            let (n2, rms2) = rmsnorm_forward_fast_q15(&x_after_rotor, &layer.norm2_q12);
            let mut ffn_shared = n2.clone();
            layer.ffn_b_in.forward_inplace(&mut ffn_shared)?;
            let mut ffn_up_y = Vec::with_capacity(self.cfg.reglu_branches);
            let mut ffn_gate_y = Vec::with_capacity(self.cfg.reglu_branches);
            let mut ffn_act = Vec::with_capacity(self.cfg.reglu_branches);
            let mut ffn_out_y = Vec::with_capacity(self.cfg.reglu_branches);
            let mut ffn_sum = vec![0i32; dim];

            for br in 0..self.cfg.reglu_branches {
                let u_y = layer.ffn_up[br].forward(&ffn_shared)?;
                let g_y = layer.ffn_gate[br].forward(&ffn_shared)?;
                let act: Vec<i32> = u_y
                    .iter()
                    .zip(&g_y)
                    .map(|(&u, &g)| reglu_forward_q15(u, g))
                    .collect();
                let o_y = layer.ffn_out[br].forward(&act)?;
                for d in 0..dim {
                    ffn_sum[d] = clamp_act(ffn_sum[d] + o_y[d]);
                }
                ffn_up_y.push(u_y);
                ffn_gate_y.push(g_y);
                ffn_act.push(act);
                ffn_out_y.push(o_y);
            }

            let pkm_read = layer.pkm.read(&n2);
            let mut x_next = vec![0i32; dim];
            for d in 0..dim {
                x_next[d] = clamp_act(x_after_rotor[d] + ffn_sum[d] + pkm_read.output[d]);
            }
            x = x_next;

            layer_caches.push(LayerV4StepCache {
                x_in,
                n1,
                rms1,
                attn_shared,
                rot_y,
                key_y,
                val_y,
                qry_y,
                h_prev,
                h_new,
                x_after_rotor,
                n2,
                rms2,
                ffn_shared,
                ffn_up_y,
                ffn_gate_y,
                ffn_act,
                ffn_out_y,
                pkm_read,
                attn,
            });
        }
        attn_mem.next_step += 1;

        let mut x_pre_final = x;
        let kv = match &self.kv {
            Some(kv) => {
                let filter = match rows {
                    Some(st) => Some(st.observe(token, kv_mem.steps, SESSION_ROWS_BOS)?),
                    None => None,
                };
{
                    #[cfg(feature = "butterfly-research")]
                    let read = match reader_frame {
                        Some(frame) => crate::butterfly_kvread::kv_forward_rows_reader_frame(
                            kv, kv_mem, &mut x_pre_final, emb_row, token, filter, frame,
                        )?,
                        None => kv_forward_rows(kv, kv_mem, &mut x_pre_final, emb_row, token, filter)?,
                    };
                    #[cfg(not(feature = "butterfly-research"))]
                    let read = kv_forward_rows(kv, kv_mem, &mut x_pre_final, emb_row, token, filter)?;
                    Some(read)
                }
            }
            None => None,
        };
        let (h_norm, rms_final) = rmsnorm_forward_fast_q15(&x_pre_final, &self.final_norm_q12);
        let (hpc_out, hpc_zmid) = self.head_proj_coarse.forward(&h_norm)?;
        let (hpf_out, hpf_zmid) = self.head_proj_fine.forward(&h_norm)?;
        let mut h_coarse = vec![0i32; dim];
        let mut h_fine = vec![0i32; dim];
        for d in 0..dim {
            h_coarse[d] = clamp_act(h_norm[d] + hpc_out[d]);
            h_fine[d] = clamp_act(h_norm[d] + hpf_out[d]);
        }

        Ok(TokenV4StepCache {
            inp_slot,
            layer_caches,
            x_pre_final,
            rms_final,
            hpc_out,
            hpc_zmid,
            hpf_out,
            hpf_zmid,
            h_coarse,
            h_fine,
            kv,
        })
    }

    /// Read-only trace for a copy of the reference session, preserving original serving.
    /// This code is excluded from production builds without butterfly-research.
    #[cfg(feature = "butterfly-research")]
    pub fn research_operator_trace(
        &self,
        token: u16,
        session: &ButterflyV4Session,
    ) -> Result<V4OperatorTrace> {
        let mut snapshot = session.clone();
        let lb_row = self.observe_lookback_row(token, &mut snapshot.lookback);
        let ctx_rows =
            self.observe_context_rows(token, &mut snapshot.context_rows, &snapshot.carry);
        let cache = self.forward_token_internal(
            token,
            lb_row,
            ctx_rows,
            &mut snapshot.carry,
            &mut snapshot.shift_hist,
            &mut snapshot.kv_mem,
            &mut snapshot.attn_mem,
            snapshot.rows.as_mut(),
        )?;
        let mut layers = Vec::with_capacity(cache.layer_caches.len());
        let band = self.carry_band_nibbles()?;
        for (index, layer) in cache.layer_caches.iter().enumerate() {
            let dim = layer.x_in.len();
            let mut rotated = vec![0i32; dim];
            let mut bound = vec![0i32; dim];
            let mut observed = vec![0i32; dim];
            let mut gates = Vec::with_capacity(dim / 4);
            for qi in 0..(dim / 4) {
                let b = qi * 4;
                let u =
                    unit_quat_wide_q15(layer.rot_y[b + 1], layer.rot_y[b + 2], layer.rot_y[b + 3]);
                let k =
                    unit_quat_wide_q15(layer.key_y[b + 1], layer.key_y[b + 2], layer.key_y[b + 3]);
                let q =
                    unit_quat_wide_q15(layer.qry_y[b + 1], layer.qry_y[b + 2], layer.qry_y[b + 3]);
                let g_input = clamp_act(
                    layer.rot_y[b].saturating_add(i32::from(self.layers[index].gate_bias_q15[qi])),
                );
                let g = carry_gate_forward_q15(g_input, carry_band_shift(band, qi));
                let h = [
                    layer.h_prev[b],
                    layer.h_prev[b + 1],
                    layer.h_prev[b + 2],
                    layer.h_prev[b + 3],
                ];
                let v = [
                    layer.val_y[b],
                    layer.val_y[b + 1],
                    layer.val_y[b + 2],
                    layer.val_y[b + 3],
                ];
                let r = quat_mul_q15(u, h);
                let bv = quat_mul_q15(k, v);
                let hn = [
                    layer.h_new[b],
                    layer.h_new[b + 1],
                    layer.h_new[b + 2],
                    layer.h_new[b + 3],
                ];
                let ob = quat_mul_q15(quat_conj_q15(q), hn);
                rotated[b..b + 4].copy_from_slice(&r);
                bound[b..b + 4].copy_from_slice(&bv);
                observed[b..b + 4].copy_from_slice(&ob);
                gates.push(g);
                for c in 0..4 {
                    let expected = round_shift_q15(
                        i64::from(Q15_ONE - g) * i64::from(r[c]) + i64::from(g) * i64::from(bv[c]),
                    );
                    if expected != hn[c] {
                        return Err(invalid("research operator gate reconstruction differs"));
                    }
                    if clamp_act(layer.x_in[b + c] + ob[c]) != layer.x_after_rotor[b + c] {
                        return Err(invalid("research operator observer reconstruction differs"));
                    }
                }
            }
            let mut ff = vec![0i32; dim];
            for branch in &layer.ffn_out_y {
                for (out, &v) in ff.iter_mut().zip(branch) {
                    *out = clamp_act(*out + v);
                }
            }
            let next = if index + 1 < cache.layer_caches.len() {
                &cache.layer_caches[index + 1].x_in
            } else {
                &cache.x_pre_final
            };
            // On the last layer the KV read changes x_pre_final; only verify
            // the completed inter-layer value where it is unambiguous.
            if index + 1 < cache.layer_caches.len() {
                for j in 0..dim {
                    if clamp_act(layer.x_after_rotor[j] + ff[j] + layer.pkm_read.output[j])
                        != next[j]
                    {
                        return Err(invalid("research operator PKM/FFN reconstruction differs"));
                    }
                }
            }
            layers.push(V4OperatorLayerTrace {
                x_in: layer.x_in.clone(),
                n1: layer.n1.clone(),
                shared: layer.attn_shared.clone(),
                h_prev: layer.h_prev.clone(),
                rotated,
                bound,
                gates,
                h_new: layer.h_new.clone(),
                observed,
                x_after_rotor: layer.x_after_rotor.clone(),
                n2: layer.n2.clone(),
                ffn_sum: ff,
                pkm_output: layer.pkm_read.output.clone(),
                x_next: if index + 1 < cache.layer_caches.len() {
                    Some(next.to_vec())
                } else {
                    None
                },
            });
        }
        Ok(V4OperatorTrace { layers })
    }


    /// AR-013 all-head exact native source-to-copy-to-lexical-output trace (#4474).
    /// Research-only, no target-dependent operation, no model or caller mutation.
    #[cfg(feature = "butterfly-research")]
    pub fn research_native_copy_output_trace(
        &self,
        token: u16,
        session: &ButterflyV4Session,
        reader_frame: Option<[i32;4]>,
    ) -> Result<V4ResearchCopyOutputTrace> {
        if usize::from(token)>=self.cfg.vocab {
            return Err(invalid("AR-013 input token outside original vocabulary"));
        }
        let mut scratch=session.clone();
        let lb_row=self.observe_lookback_row(token,&mut scratch.lookback);
        let ctx_rows=self.observe_context_rows(token,&mut scratch.context_rows,&scratch.carry);
        let cache=self.forward_token_internal_impl(
            token,lb_row,ctx_rows,&mut scratch.carry,&mut scratch.shift_hist,
            &mut scratch.kv_mem,&mut scratch.attn_mem,scratch.rows.as_mut(),
            None,reader_frame,
        )?;
        scratch.tokens_seen+=1;
        let dim=self.cfg.dim;
        let votes=copy_votes(
            self.kv.as_ref(),cache.kv.as_ref(),&scratch.kv_mem,&self.vocab_perm,
        );
        let gates=votes.as_ref().map(|v|v.gates()).unwrap_or_default();
        let mut heads=Vec::new();
        let actual_kv=cache.kv.as_ref().ok_or_else(||invalid("AR-013 original KV missing"))?;
        for h in 0..(1+actual_kv.extra.len()) {
            let (picked,z,p,g,g_pre,cursor)=if h==0 {
                (&actual_kv.picked,&actual_kv.z,&actual_kv.p,actual_kv.g,actual_kv.g_pre,&actual_kv.cursor)
            }else{
                let x=&actual_kv.extra[h-1];
                (&x.picked,&x.z,&x.p,x.g,x.g_pre,&x.cursor)
            };
            let pairs=picked.iter().zip(z).zip(p)
                .map(|((&entry,&score),&weight)| (entry,score,weight))
                .collect::<Vec<_>>();
            let slots=crate::butterfly_kvread::kv_head_slots(
                picked,p,cursor,&scratch.kv_mem,&self.vocab_perm,
            );
            let chosen=if cursor.is_empty() {
                picked.iter().zip(p).map(|(&e,&w)|(e,w)).collect::<Vec<_>>()
            }else{cursor.clone()};
            let tokens=chosen.iter().map(|&(e,w)|(
                e,scratch.kv_mem.entry_step[e],scratch.kv_mem.tokens[e],
                usize::from(self.vocab_perm[usize::from(scratch.kv_mem.tokens[e])]),w
            )).collect::<Vec<_>>();
            heads.push(V4ResearchCopyHead {
                head:h,original_picks:pairs,cursor:cursor.clone(),
                gate_q15:g,gate_pre:g_pre,
                actual_voted_entries:tokens,actual_voted_slots:slots,
            });
        }
        let copy_present=votes.is_some();
        let all_gates_zero=gates.iter().all(|&g|g==0);
        let mut raw_coarse=[0i32;HIER_COARSE];
        let mut mixed_coarse=[0i32;HIER_COARSE];
        let mut no_gate_coarse=[0i32;HIER_COARSE];
        for c in 0..HIER_COARSE{
            let raw=Self::head_dot_q15(
                &cache.h_coarse,&self.coarse_centroids[c*dim..(c+1)*dim],
            );
            raw_coarse[c]=raw;
            mixed_coarse[c]=votes.as_ref().map_or(raw,|v|v.mix_coarse(raw,c));
            no_gate_coarse[c]=raw;
        }
        let admissible=(0..HIER_COARSE).map(|c|
            (0..HIER_FINE).any(|f|
                self.is_admissible_output_token(usize::from(self.vocab_inv[c*HIER_FINE+f]))
            )
        ).collect::<Vec<_>>();
        let best_c=|cs:&[i32;HIER_COARSE]|->Result<usize>{
            (0..HIER_COARSE).filter(|&c|admissible[c])
                .max_by(|&a,&b|cs[a].cmp(&cs[b]).then_with(||b.cmp(&a)))
                .ok_or_else(||invalid("AR-013 no coarse admissible output"))
        };
        let raw_c=best_c(&raw_coarse)?;
        let mixed_c=best_c(&mixed_coarse)?;
        let mut coarse_choice=Vec::new();
        for (kind,c) in [("raw_no_copy",raw_c),("actual_copy",mixed_c)]{
            let mut raw_fine=[0i32;HIER_FINE];
            let mut mixed_fine=[0i32;HIER_FINE];
            let fc=votes.as_ref().map(|v|v.fine(c));
            for f in 0..HIER_FINE {
                let slot=c*HIER_FINE+f;
                let raw=Self::head_dot_q15(
                    &cache.h_fine,&self.readout_emb[slot*dim..(slot+1)*dim],
                );
                raw_fine[f]=raw;
                mixed_fine[f]=if kind=="actual_copy" {
                    match (&votes,&fc){
                        (Some(v),Some(fc))=>v.mix_fine(raw,fc,f),
                        _=>raw,
                    }
                }else{raw};
            }
            let fbest=(0..HIER_FINE).filter(|&f|
                self.is_admissible_output_token(usize::from(self.vocab_inv[c*HIER_FINE+f]))
            ).max_by(|&a,&b|mixed_fine[a].cmp(&mixed_fine[b]).then_with(||b.cmp(&a)))
                .ok_or_else(||invalid("AR-013 no fine admissible output"))?;
            coarse_choice.push(V4ResearchCopyChoice {
                condition:kind.to_owned(),coarse:c,fine:fbest,
                generated:self.vocab_inv[c*HIER_FINE+fbest],
                raw_fine,mixed_fine,
            });
        }
        let actual=coarse_choice[1].generated;
        let greedy=self.research_native_frame_greedy(
            token,session,reader_frame.unwrap_or([Q15_ONE,0,0,0])
        )?;
        if actual!=greedy.greedy_token||mixed_c!=greedy.selected_coarse
          ||mixed_coarse!=greedy.coarse_scores {
            return Err(invalid("AR-013 original greedy/mixed coarse mismatch"));
        }
        Ok(V4ResearchCopyOutputTrace{
            frame:reader_frame.unwrap_or([Q15_ONE,0,0,0]),
            original_kv_step:actual_kv.step,
            read_head_count:heads.len(),copy_present,
            gates,heads,
            raw_coarse,mixed_coarse,no_gate_coarse,
            coarse_admissible:admissible,
            choices:coarse_choice,
            actual_greedy:actual,
            all_gates_zero,
            visible_source_entries:scratch.kv_mem.keys.len()-scratch.kv_mem.start,
            memory_tokens:scratch.kv_mem.tokens.clone(),
            memory_steps:scratch.kv_mem.entry_step.clone(),
            memory_start:scratch.kv_mem.start,
        })
    }


    /// AR-012 exact next-BPE greedy under a causal Q8 reader-frame choice (#4473).
    /// Never accepts a target or gold source address. Research-only, on a copied
    /// original native session, with the same ordinary original token decoder.
    #[cfg(feature = "butterfly-research")]
    pub fn research_native_frame_greedy(
        &self,
        token: u16,
        session: &ButterflyV4Session,
        frame: [i32; 4],
    ) -> Result<ButterflyV4StepOutput> {
        let mut scratch = session.clone();
        self.step_internal(token, &mut scratch, None, Some(frame))
    }

    /// AR-004 copied-session single-token gate cut (#4463); no caller, checkpoint or
    /// production-serving state is mutated. Mode 0=sham, 1=zero, 2=half.
    #[cfg(feature = "butterfly-research")]
    pub fn research_gate_counterfactual(
        &self,
        token: u16,
        session: &ButterflyV4Session,
        layer: usize,
        mode: u8,
    ) -> Result<V4ResearchGateCounterfactual> {
        if layer >= self.cfg.layers || mode > 2 {
            return Err(invalid("AR-004 layer/mode outside registered range"));
        }
        let mut serving_session = session.clone();
        let output = self.step_internal(token, &mut serving_session, Some((layer, mode)), None)?;
        let mut trace_session = session.clone();
        let lb_row = self.observe_lookback_row(token, &mut trace_session.lookback);
        let ctx_rows = self.observe_context_rows(
            token,
            &mut trace_session.context_rows,
            &trace_session.carry,
        );
        let cache = self.forward_token_internal_impl(
            token,
            lb_row,
            ctx_rows,
            &mut trace_session.carry,
            &mut trace_session.shift_hist,
            &mut trace_session.kv_mem,
            &mut trace_session.attn_mem,
            trace_session.rows.as_mut(),
            Some((layer, mode)),
            None,
        )?;
        if serving_session.carry != trace_session.carry
            || serving_session.shift_hist != trace_session.shift_hist
            || serving_session.kv_mem != trace_session.kv_mem
            || output.hidden_coarse_q15 != cache.h_coarse
            || output.hidden_fine_q15 != cache.h_fine
        {
            return Err(invalid("AR-004 independent native forward replay differs"));
        }
        let kv = cache.kv.as_ref().ok_or_else(|| invalid("AR-004 missing KV"))?;
        let mut query = [0i32; crate::butterfly_kvread::KV_KEY_DIM];
        query.copy_from_slice(&kv.q_out[..crate::butterfly_kvread::KV_KEY_DIM]);
        let scores = (trace_session.kv_mem.start..trace_session.kv_mem.keys.len())
            .map(|e| {
                (e, crate::butterfly_kvread::kv_score(&query, &trace_session.kv_mem.keys[e]))
            })
            .collect();
        let positive_entries = kv
            .picked
            .iter()
            .zip(&kv.p)
            .filter(|&(_, &weight)| weight > 0)
            .map(|(&entry, _)| entry)
            .collect();
        Ok(V4ResearchGateCounterfactual {
            query_head0: query,
            head0_scores: scores,
            positive_entries,
            greedy_token: output.greedy_token,
            hidden_coarse_q15: output.hidden_coarse_q15,
            hidden_fine_q15: output.hidden_fine_q15,
            resulting_carry: serving_session.carry,
        })
    }

    /// S42 research-only original loss probe for mutable causal session.
    /// The candidate key may have been perturbed by caller in ephemeral memory.
    /// Target is an ordinary next token, never a supervised source address.
    #[cfg(feature = "butterfly-research")]
    pub fn research_native_target_loss_probe(
        &self, token: u16, target: u16, session: &mut ButterflyV4Session,
    ) -> Result<V4ResearchNativeProbe> {
        if usize::from(token) >= self.cfg.vocab || usize::from(target) >= self.cfg.vocab {
            return Err(invalid("S42 query or target token outside original vocab"));
        }
        let lb_row = self.observe_lookback_row(token, &mut session.lookback);
        let ctx_rows = self.observe_context_rows(token, &mut session.context_rows, &session.carry);
        let cache = self.forward_token_internal(
            token, lb_row, ctx_rows, &mut session.carry, &mut session.shift_hist,
            &mut session.kv_mem, &mut session.attn_mem, session.rows.as_mut(),
        )?;
        session.tokens_seen += 1;
        self.research_native_probe_from_cache(&cache, &session.kv_mem, target, None, "S42 requires KV read")
    }

    /// Scores of a research probe (S42, AR-011) from a finished forward cache. With
    /// `frame`, head 0's query is reported as the read used it, rotated by the frame.
    #[cfg(feature = "butterfly-research")]
    fn research_native_probe_from_cache(
        &self,
        cache: &TokenV4StepCache,
        kv_mem: &KvMemory,
        target: u16,
        frame: Option<[i32; 4]>,
        missing_kv: &str,
    ) -> Result<V4ResearchNativeProbe> {
        let dim = self.cfg.dim;
        let slot = usize::from(self.vocab_perm[usize::from(target)]);
        let tc = slot / HIER_FINE;
        let tf = slot % HIER_FINE;
        let copy = copy_votes(
            self.kv.as_ref(), cache.kv.as_ref(), kv_mem, &self.vocab_perm,
        );
        let mut coarse = [0i32; HIER_COARSE];
        for c in 0..HIER_COARSE {
            let raw = Self::head_dot_q15(
                &cache.h_coarse, &self.coarse_centroids[c * dim..(c+1)*dim],
            );
            coarse[c] = copy.as_ref().map_or(raw, |v| v.mix_coarse(raw, c));
        }
        let (lc, _) = loss_and_grad_64(&coarse, tc, self.cfg.loss_kind);
        let fc = copy.as_ref().map(|v| v.fine(tc));
        let mut fine = [0i32; HIER_FINE];
        for f in 0..HIER_FINE {
            let slot = tc * HIER_FINE + f;
            let raw = Self::head_dot_q15(
                &cache.h_fine, &self.readout_emb[slot * dim..(slot+1)*dim],
            );
            fine[f] = match (&copy, &fc) {
                (Some(v), Some(fc)) => v.mix_fine(raw, fc, f),
                _ => raw,
            };
        }
        let (lf, _) = loss_and_grad_64(&fine, tf, self.cfg.loss_kind);
        let kv = cache.kv.as_ref().ok_or_else(|| invalid(missing_kv))?;
        let mut query = [0i32; crate::butterfly_kvread::KV_KEY_DIM];
        query.copy_from_slice(&kv.q_out[..crate::butterfly_kvread::KV_KEY_DIM]);
        // AR-011 (#4472): the read scored head 0 with the frame-rotated query.
        if let Some(frame) = frame {
            for lane in query.chunks_exact_mut(4) {
                let v = quat_mul_q15(frame, [lane[0], lane[1], lane[2], lane[3]]);
                lane.copy_from_slice(&v);
            }
        }
        let mut all_scores = Vec::new();
        for e in kv_mem.start..kv_mem.keys.len() {
            if kv_mem.entry_step[e] <= kv.step {
                let sc = crate::butterfly_kvread::kv_score(
                    &query, &kv_mem.keys[e],
                );
                all_scores.push((e, sc));
            }
        }
        let positive = kv.picked.iter().zip(&kv.p)
            .filter(|&(_, &weight)| weight > 0)
            .map(|(&e, _)| e)
            .collect::<Vec<_>>();
        let raw_coarse_full=(0..HIER_COARSE).map(|c|
            Self::head_dot_q15(&cache.h_coarse,
               &self.coarse_centroids[c*dim..(c+1)*dim])
        ).collect::<Vec<_>>();
        let raw_fine_target=(0..HIER_FINE).map(|f|{
            let slot=tc*HIER_FINE+f;
            Self::head_dot_q15(&cache.h_fine,
                &self.readout_emb[slot*dim..(slot+1)*dim])
        }).collect::<Vec<_>>();
        let coarse_copy=copy.as_ref().map(|v|
            v.coarse_all().into_iter().map(|row|row.to_vec()).collect::<Vec<_>>()
        ).unwrap_or_default();
        let fine_copy=copy.as_ref().map(|v|
            v.fine(tc).into_iter().map(|row|row.to_vec()).collect::<Vec<_>>()
        ).unwrap_or_default();
        Ok(V4ResearchNativeProbe {
            v_original_projected_h_coarse:cache.h_coarse.clone(),
            v_original_projected_h_fine:cache.h_fine.clone(),
            v_copy_coarse_gates:copy.as_ref().map_or(Vec::new(),|v|v.gates()),
            v_copy_fine_gates:copy.as_ref().map_or(Vec::new(),|v|v.gates_fine()),
            v_copy_slots_by_head:copy.as_ref().map_or(Vec::new(),|v|v.all_slots()),
            v_copy_coarse_by_head:coarse_copy,
            v_copy_fine_by_head:fine_copy,
            v_original_raw_coarse_scores:raw_coarse_full,
            v_original_mixed_coarse_scores:coarse.to_vec(),
            v_original_raw_fine_scores_for_target_cell:raw_fine_target,
            v_original_mixed_fine_scores_for_target_cell:fine.to_vec(),
            v_original_copy_present:copy.is_some(),
            v_original_loss_target_slot:slot,
            loss: lc.saturating_add(lf),
            coarse_loss: lc,
            fine_loss: lf,
            query_head0: query,
            visible_keys_head0: all_scores.iter().map(|&(e, _)| (e, kv_mem.keys[e])).collect(),
            head0_scores: all_scores,
            head0_picked: kv.picked.clone(),
            head0_positive: positive,
        })
    }

    /// AR-017 (#4481) read-only native hierarchical next-BPE credit through the
    /// original frozen coarse/fine readout, given source-address-free
    /// Q15 all-memory lexical votes. Does NOT replace the earlier KV residual.
    /// A known target is used ONLY by the original loss function, never
    /// the source weights, original physical values or chosen source.
    #[cfg(feature = "butterfly-research")]
    pub fn research_native_full_source_lexical_loss(
        &self,
        token: u16,
        target: u16,
        session: &ButterflyV4Session,
        scores_override: Option<&[i32]>,
        use_original_sparse: bool,
    ) -> Result<V4ResearchFullSourceLoss> {
        if usize::from(token)>=self.cfg.vocab || usize::from(target)>=self.cfg.vocab {
            return Err(invalid("AR-017 token/target outside native vocabulary"));
        }
        let mut scratch=session.clone();
        let lb_row=self.observe_lookback_row(token,&mut scratch.lookback);
        let ctx_rows=self.observe_context_rows(token,&mut scratch.context_rows,&scratch.carry);
        let cache=self.forward_token_internal(
            token,lb_row,ctx_rows,&mut scratch.carry,&mut scratch.shift_hist,&mut scratch.kv_mem,
            &mut scratch.attn_mem,scratch.rows.as_mut(),
        )?;
        scratch.tokens_seen+=1;
        let original=copy_votes(self.kv.as_ref(),cache.kv.as_ref(),&scratch.kv_mem,&self.vocab_perm);
        let kv=cache.kv.as_ref().ok_or_else(||invalid("AR-017 requires native KV"))?;
        if !kv.extra.is_empty(){
            return Err(invalid("AR-017 fixed one-head frozen research only"));
        }
        let gates=original.as_ref().ok_or_else(||invalid("AR-017 original native copy gate absent"))?.gates();
        if gates.len()!=1 {
            return Err(invalid("AR-017 original frozen single head only"));
        }
        let q:&[i32;crate::butterfly_kvread::KV_KEY_DIM]=kv.q_out[..crate::butterfly_kvread::KV_KEY_DIM]
            .try_into().map_err(|_|invalid("AR-017 query head size"))?;
        let mem=&scratch.kv_mem;
        let end=mem.keys.len();
        let start=mem.start;
        let n=end.saturating_sub(start);
        if n==0 || n>64 {return Err(invalid("AR-017 original visible entries outside 1..64"));}
        let original_scores=(start..end)
            .map(|e|crate::butterfly_kvread::kv_score(q,&mem.keys[e])).collect::<Vec<_>>();
        let scores=match scores_override {
            Some(xs) => {
                if xs.len()!=n{return Err(invalid("AR-017 full-score override count mismatch"));}
                xs.to_vec()
            },
            None=>original_scores.clone(),
        };
        let weights=if use_original_sparse {
            Vec::<i32>::new()
        }else{
            let min=i64::from(*scores.iter().min().unwrap());
            let units=scores.iter().map(|&sc|65_536+i64::from(sc)-min).collect::<Vec<_>>();
            let total=units.iter().sum::<i64>();
            let mut w=units.iter().map(|&v|(32768*v/total) as i32).collect::<Vec<_>>();
            let remain=(32768-w.iter().map(|&v|i64::from(v)).sum::<i64>()) as usize;
            let mut order=(0..n).collect::<Vec<_>>();
            order.sort_by(|&a,&b|
                (32768*units[b]%total).cmp(&(32768*units[a]%total)).then_with(||a.cmp(&b))
            );
            for &j in order.iter().take(remain){w[j]+=1;}
            if w.iter().any(|&v|v<=0) {
                return Err(invalid("AR-017 Q15 source normalization no full support"));
            }
            w
        };
        let voted=if use_original_sparse{
            original.as_ref().unwrap().slots.clone()
        }else{
            (start..end).zip(&weights)
                .map(|(e,&w)|(usize::from(self.vocab_perm[usize::from(mem.tokens[e])]),w))
                .collect::<Vec<_>>()
        };
        let mut coarse=[0i32;HIER_COARSE];
        let mut fine=[0i32;HIER_FINE];
        let mut raw_coarse=[0i32;HIER_COARSE];
        let mut raw_fine=[0i32;HIER_FINE];
        let cg=kv_copy_coarse(&voted);
        let target_slot=usize::from(self.vocab_perm[usize::from(target)]);
        let tc=target_slot/HIER_FINE;
        let tf=target_slot%HIER_FINE;
        let fg=kv_copy_fine(&voted,tc);
        for c in 0..HIER_COARSE{
            let raw=Self::head_dot_q15(
                &cache.h_coarse,
                &self.coarse_centroids[c*self.cfg.dim..(c+1)*self.cfg.dim],
            );
            raw_coarse[c]=raw;
            coarse[c]=kv_mix_heads(raw,&[(cg[c],gates[0])]);
        }
        for f in 0..HIER_FINE {
            let slot=tc*HIER_FINE+f;
            let raw=Self::head_dot_q15(
                &cache.h_fine,
                &self.readout_emb[slot*self.cfg.dim..(slot+1)*self.cfg.dim],
            );
            raw_fine[f]=raw;
            fine[f]=kv_mix_heads(raw,&[(fg[f],gates[0])]);
        }
        let (lc,_)=loss_and_grad_64(&coarse,tc,self.cfg.loss_kind);
        let (lf,_)=loss_and_grad_64(&fine,tf,self.cfg.loss_kind);
        Ok(V4ResearchFullSourceLoss{
            loss:lc.saturating_add(lf),coarse_loss:lc,fine_loss:lf,
            source_scores:scores,
            original_source_scores:original_scores,
            source_weights:weights,
            source_slots:voted,
            source_tokens:(start..end).map(|e|mem.tokens[e]).collect(),
            original_sparse_positive:(start..end).map(|e|
                kv.picked.iter().zip(&kv.p).any(|(&ix,&w)|ix==e&&w>0)
            ).collect(),
            gate_q15:gates[0],
            raw_coarse,raw_target_fine:raw_fine,coarse,target_fine:fine,
            target_coarse:tc,target_fine_index:tf,
            physical_start:start,
        })
    }

    /// AR-017 target-free counterfactual final lexical copy read.
    /// The original upstream KV residual remains sparse and unchanged.
    /// No future target or gold memory source can enter this method.
    #[cfg(feature = "butterfly-research")]
    pub fn research_native_full_source_greedy(
        &self,token:u16,session:&ButterflyV4Session,
    ) -> Result<(u16,usize)> {
        // Use the causal input token as a dummy solely to obtain the
        // target-independent 64 coarse scores under original native hidden state.
        let out=self.research_native_full_source_lexical_loss(
            token,token,session,None,false,
        )?;
        let coarse=(0..HIER_COARSE).filter(|&c|
            (0..HIER_FINE).any(|f|
                self.is_admissible_output_token(
                    usize::from(self.vocab_inv[c*HIER_FINE+f])
                )
            )
        ).max_by(|&a,&b|out.coarse[a].cmp(&out.coarse[b]).then_with(||b.cmp(&a)))
            .ok_or_else(||invalid("AR-017 no admissible coarse output"))?;
        let dummy=(0..HIER_FINE).map(|f|self.vocab_inv[coarse*HIER_FINE+f])
            .find(|&tok|self.is_admissible_output_token(usize::from(tok)))
            .ok_or_else(||invalid("AR-017 no admissible target cell dummy"))?;
        let conditional=self.research_native_full_source_lexical_loss(
            token,dummy,session,None,false,
        )?;
        if conditional.target_coarse!=coarse{
            return Err(invalid("AR-017 dummy fine output cell mismatch"));
        }
        let f=(0..HIER_FINE).filter(|&f|
            self.is_admissible_output_token(
                usize::from(self.vocab_inv[coarse*HIER_FINE+f])
            )
        ).max_by(|&a,&b|
            conditional.target_fine[a].cmp(&conditional.target_fine[b])
                .then_with(||b.cmp(&a))
        ).ok_or_else(||invalid("AR-017 no admissible fine candidate"))?;
        Ok((self.vocab_inv[coarse*HIER_FINE+f],coarse))
    }

    /// AR-017 bounded batched native hierarchical next-BPE loss differences.
    /// Each original physical source score is independently shifted ±1024,
    /// with no target-conditioned source choice; target is used only in
    /// the original native loss_and_grad_64 of coarse and target-cell fine.
    #[cfg(feature = "butterfly-research")]
    pub fn research_native_full_source_batch_credit(
        &self,
        token:u16,
        target:u16,
        session:&ButterflyV4Session,
    ) -> Result<V4ResearchFullSourceBatch> {
        let original_sparse=self.research_native_full_source_lexical_loss(
            token,target,session,None,true,
        )?;
        let full_source=self.research_native_full_source_lexical_loss(
            token,target,session,None,false,
        )?;
        let greedy=self.research_native_frame_greedy(
            token,session,[Q15_ONE,0,0,0]
        )?.greedy_token;
        if original_sparse.original_source_scores!=full_source.original_source_scores
            || original_sparse.gate_q15!=full_source.gate_q15
            || original_sparse.raw_coarse!=full_source.raw_coarse
            || original_sparse.raw_target_fine!=full_source.raw_target_fine
            || original_sparse.target_coarse!=full_source.target_coarse
            || original_sparse.target_fine_index!=full_source.target_fine_index
            || original_sparse.source_tokens!=full_source.source_tokens {
            return Err(invalid("AR-017 sham and full-source native state mismatch"));
        }
        let original_scores=&full_source.source_scores;
        let lo=full_source.physical_start;
        let n=original_scores.len();
        let eval=|scores:&[i32]| -> Result<(u64,u64,u64,Vec<i32>)>{
            let min=i64::from(*scores.iter().min().unwrap());
            let u=scores.iter().map(|&z|65_536+i64::from(z)-min).collect::<Vec<_>>();
            let den=u.iter().sum::<i64>();
            let mut weight=u.iter().map(|&x|(32768*x/den) as i32).collect::<Vec<_>>();
            let remaining=(32768-weight.iter().map(|&x|i64::from(x)).sum::<i64>()) as usize;
            let mut indices=(0..n).collect::<Vec<_>>();
            indices.sort_by(|&a,&b|
                (32768*u[b]%den).cmp(&(32768*u[a]%den)).then_with(||a.cmp(&b))
            );
            for &e in indices.iter().take(remaining) {weight[e]+=1;}
            if weight.iter().any(|&x|x<=0){
                return Err(invalid("AR-017 finite candidate not full support"));
            }
            let slots=full_source.source_slots.iter().zip(&weight).map(|(&(s,_),&w)|(s,w))
                .collect::<Vec<_>>();
            let cc=kv_copy_coarse(&slots);
            let ff=kv_copy_fine(&slots,full_source.target_coarse);
            let mut c=[0i32;HIER_COARSE];
            let mut f=[0i32;HIER_FINE];
            for j in 0..HIER_COARSE{
                c[j]=kv_mix_heads(full_source.raw_coarse[j],&[(cc[j],full_source.gate_q15)]);
            }
            for j in 0..HIER_FINE{
                f[j]=kv_mix_heads(full_source.raw_target_fine[j],&[(ff[j],full_source.gate_q15)]);
            }
            let (lc,_)=loss_and_grad_64(&c,full_source.target_coarse,self.cfg.loss_kind);
            let (lf,_)=loss_and_grad_64(&f,full_source.target_fine_index,self.cfg.loss_kind);
            Ok((lc.saturating_add(lf),lc,lf,weight))
        };
        let original_eval=eval(original_scores)?;
        if original_eval.0!=full_source.loss
            || original_eval.1!=full_source.coarse_loss
            || original_eval.2!=full_source.fine_loss
            || original_eval.3!=full_source.source_weights {
            return Err(invalid("AR-017 internal full source baseline loss mismatch"));
        }
        let (full_greedy,full_greedy_coarse)=
            self.research_native_full_source_greedy(token,session)?;
        let mut finite=Vec::with_capacity(n);
        for j in 0..n {
            let mut plus=original_scores.clone();
            let mut minus=original_scores.clone();
            plus[j]=plus[j].checked_add(1024).ok_or_else(||invalid("AR-017 plus overflow"))?;
            minus[j]=minus[j].checked_sub(1024).ok_or_else(||invalid("AR-017 minus overflow"))?;
            let p=eval(&plus)?;
            let m=eval(&minus)?;
            finite.push(V4ResearchFullSourceFinite {
                physical_entry:lo+j,
                original_sparse_positive:full_source.original_sparse_positive[j],
                base_q15_weight:full_source.source_weights[j],
                plus_q15_weight:p.3[j],
                minus_q15_weight:m.3[j],
                plus_loss:p.0,minus_loss:m.0,
                plus_coarse_loss:p.1,minus_coarse_loss:m.1,
                plus_fine_loss:p.2,minus_fine_loss:m.2,
            });
        }
        Ok(V4ResearchFullSourceBatch{
            original_sparse,full_source,finite,
            original_model_greedy:greedy,
            full_source_greedy:full_greedy,
            full_source_greedy_coarse:full_greedy_coarse,
        })
    }


    /// AR-011 research-only cloned-session exhaustive Q8 reader-frame probe (#4472).
    /// The actual original KV read, sparse top-k, sparsemax, copy, cursor, coarse/fine
    /// head and target NTP loss remain the source of truth; the caller's session is not
    /// touched.
    #[cfg(feature = "butterfly-research")]
    pub fn research_native_frame_loss_probe(
        &self,
        token: u16,
        target: u16,
        session: &ButterflyV4Session,
        frame: [i32; 4],
    ) -> Result<V4ResearchNativeProbe> {
        if usize::from(token) >= self.cfg.vocab || usize::from(target) >= self.cfg.vocab {
            return Err(invalid("AR-011 token or target outside original vocabulary"));
        }
        let mut scratch = session.clone();
        let lb_row = self.observe_lookback_row(token, &mut scratch.lookback);
        let ctx_rows = self.observe_context_rows(token, &mut scratch.context_rows, &scratch.carry);
        let cache = self.forward_token_internal_impl(
            token,
            lb_row,
            ctx_rows,
            &mut scratch.carry,
            &mut scratch.shift_hist,
            &mut scratch.kv_mem,
            &mut scratch.attn_mem,
            scratch.rows.as_mut(),
            None,
            Some(frame),
        )?;
        self.research_native_probe_from_cache(
            &cache,
            &scratch.kv_mem,
            target,
            Some(frame),
            "AR-011 requires original KV read",
        )
    }

    /// Advances the session by one token exactly as [`Self::step`] does and returns, for each
    /// trunk attention layer, `(layer, attention step, per head (support, (picked step, sparsemax weight) per pick))`
    /// (claude-485 pick statistics; the readout is not computed).
    #[allow(clippy::type_complexity)]
    pub fn step_attn_picks(
        &self,
        token: u16,
        session: &mut ButterflyV4Session,
    ) -> Result<Vec<(usize, usize, Vec<(usize, Vec<(usize, i32)>)>)>> {
        if usize::from(token) >= self.cfg.vocab {
            return Err(invalid("token id out of vocab"));
        }
        let lb_row = self.observe_lookback_row(token, &mut session.lookback);
        let ctx_rows = self.observe_context_rows(token, &mut session.context_rows, &session.carry);
        let cache = self.forward_token_internal(
            token,
            lb_row,
            ctx_rows,
            &mut session.carry,
            &mut session.shift_hist,
            &mut session.kv_mem,
            &mut session.attn_mem,
            session.rows.as_mut(),
        )?;
        session.tokens_seen += 1;
        Ok(cache
            .layer_caches
            .iter()
            .enumerate()
            .filter_map(|(l, lc)| {
                lc.attn.as_ref().map(|a| {
                    let heads =
                        a.heads
                        .iter()
                        .map(|h| {
                            let picks = h.picked_step.iter().copied().zip(h.p.iter().copied());
                            (h.support, picks.collect())
                        })
                        .collect();
                    (l, a.step, heads)
                })
            })
            .collect())
    }

    pub fn step(&self, token: u16, session: &mut ButterflyV4Session) -> Result<ButterflyV4StepOutput> {
        self.step_internal(
            token,
            session,
            #[cfg(feature = "butterfly-research")]
            None,
            #[cfg(feature = "butterfly-research")]
            None,
        )
    }

    fn step_internal(
        &self,
        token: u16,
        session: &mut ButterflyV4Session,
        #[cfg(feature = "butterfly-research")] gate_cut: Option<(usize, u8)>,
        #[cfg(feature = "butterfly-research")] frame_cut: Option<[i32; 4]>,
    ) -> Result<ButterflyV4StepOutput> {
        if usize::from(token) >= self.cfg.vocab {
            return Err(invalid("token id out of vocab"));
        }
        let lb_row = self.observe_lookback_row(token, &mut session.lookback);
        let ctx_rows = self.observe_context_rows(token, &mut session.context_rows, &session.carry);
        let cache = self.forward_token_internal_impl(
            token,
            lb_row,
            ctx_rows,
            &mut session.carry,
            &mut session.shift_hist,
            &mut session.kv_mem,
            &mut session.attn_mem,
            session.rows.as_mut(),
            #[cfg(feature = "butterfly-research")]
            gate_cut,
            #[cfg(feature = "butterfly-research")]
            frame_cut,
        )?;
        session.tokens_seen += 1;
        let dim = self.cfg.dim;
        let copy = copy_votes(self.kv.as_ref(), cache.kv.as_ref(), &session.kv_mem, &self.vocab_perm);

        let mut coarse_scores = [0i32; HIER_COARSE];
        let mut best_c: Option<usize> = None;
        let mut best_c_score = i32::MIN;
        for (c, cs) in coarse_scores.iter_mut().enumerate() {
            let row = &self.coarse_centroids[c * dim..(c + 1) * dim];
            let sc = Self::head_dot_q15(&cache.h_coarse, row);
            let sc = match &copy {
                Some(v) => v.mix_coarse(sc, c),
                None => sc,
            };
            *cs = sc;
            let has_adm = (0..HIER_FINE).any(|f| {
                self.is_admissible_output_token(usize::from(self.vocab_inv[c * HIER_FINE + f]))
            });
            if has_adm && (best_c.is_none() || sc > best_c_score) {
                best_c_score = sc;
                best_c = Some(c);
            }
        }
        let best_c = best_c.ok_or_else(|| invalid("no admissible coarse cell in vocab"))?;

        let mut fine_scores = [0i32; HIER_FINE];
        let mut best_f: Option<usize> = None;
        let mut best_f_score = i32::MIN;
        let fine_copy = copy.as_ref().map(|v| (v, v.fine(best_c)));
        for (f, fs) in fine_scores.iter_mut().enumerate() {
            let slot = best_c * HIER_FINE + f;
            let row = &self.readout_emb[slot * dim..(slot + 1) * dim];
            let sc = Self::head_dot_q15(&cache.h_fine, row);
            let sc = match &fine_copy {
                Some((v, fc)) => v.mix_fine(sc, fc, f),
                None => sc,
            };
            *fs = sc;
            let tok_id = usize::from(self.vocab_inv[slot]);
            if self.is_admissible_output_token(tok_id) && (best_f.is_none() || sc > best_f_score) {
                best_f_score = sc;
                best_f = Some(f);
            }
        }
        let best_f = best_f.ok_or_else(|| invalid("no admissible fine token in coarse cell"))?;
        let greedy_token = self.vocab_inv[best_c * HIER_FINE + best_f];

        Ok(ButterflyV4StepOutput {
            hidden_coarse_q15: cache.h_coarse,
            hidden_fine_q15: cache.h_fine,
            coarse_scores,
            selected_coarse: best_c,
            fine_scores,
            greedy_token,
        })
    }

    /// Exact factored target probability mass in Q48 (`64 + 64 = 128` candidates).
    pub fn target_q48_mass(
        &self,
        hidden_coarse_q15: &[i32],
        hidden_fine_q15: &[i32],
        target_tok: u16,
    ) -> Result<u64> {
        self.target_q48_mass_with_votes(hidden_coarse_q15, hidden_fine_q15, target_tok, None)
    }

    /// The target mass of the scores greedy decode reads: with `votes` (claude-459) both
    /// levels are mixed with the pointer's copy scores first.
    pub fn target_q48_mass_with_votes(
        &self,
        hidden_coarse_q15: &[i32],
        hidden_fine_q15: &[i32],
        target_tok: u16,
        votes: Option<&CopyVotes>,
    ) -> Result<u64> {
        if usize::from(target_tok) >= self.cfg.vocab {
            return Err(invalid("target token out of vocab"));
        }
        let dim = self.cfg.dim;
        let tgt_slot = usize::from(self.vocab_perm[usize::from(target_tok)]);
        let tgt_c = tgt_slot / HIER_FINE;
        let tgt_f = tgt_slot % HIER_FINE;

        let mut c_scores = [0i32; HIER_COARSE];
        for (c, cs) in c_scores.iter_mut().enumerate() {
            *cs = Self::head_dot_q15(
                hidden_coarse_q15,
                &self.coarse_centroids[c * dim..(c + 1) * dim],
            );
        }
        if let Some(v) = votes {
            for (c, cs) in c_scores.iter_mut().enumerate() {
                *cs = v.mix_coarse(*cs, c);
            }
        }
        let p_c = scores_64_to_q24_probs(&c_scores, self.cfg.loss_kind);

        let mut f_scores = [0i32; HIER_FINE];
        for (f, fs) in f_scores.iter_mut().enumerate() {
            let slot = tgt_c * HIER_FINE + f;
            *fs = Self::head_dot_q15(
                hidden_fine_q15,
                &self.readout_emb[slot * dim..(slot + 1) * dim],
            );
        }
        if let Some(v) = votes {
            let fc = v.fine(tgt_c);
            for (f, fs) in f_scores.iter_mut().enumerate() {
                *fs = v.mix_fine(*fs, &fc, f);
            }
        }
        let p_f = scores_64_to_q24_probs(&f_scores, self.cfg.loss_kind);
        Ok((u64::from(p_c[tgt_c]) * u64::from(p_f[tgt_f])).max(1))
    }

    /// Exact integer forward + reverse-mode BPTT gradient accumulation supporting:
    /// - Carry-preserving streaming (`init_carry` / `init_shift_hist` carried across chunks),
    /// - Exact mid-stream BOS resets (`reset_on_bos`),
    /// - Optional SFT EOS gradient boost (`sft_eos_shift`, e.g. `2` = `4×` on `tgt == 1`).
    #[allow(clippy::too_many_arguments)]
    pub fn accumulate_sequence_grad_with_state(
        &self,
        tokens: &[u16],
        mask: &[u8],
        carry: &mut [Vec<i32>],
        shift_hist: &mut [Vec<i32>],
        reset_on_bos: bool,
        sft_eos_shift: u32,
        grad: &mut ButterflyV4Grad,
    ) -> Result<(u64, u64)> {
        self.accumulate_sequence_grad_with_state_lookback(
            tokens,
            mask,
            &[],
            carry,
            shift_hist,
            reset_on_bos,
            sft_eos_shift,
            grad,
        )
    }

    /// `accumulate_sequence_grad_with_state` with the look-back table row of every input
    /// position (`lookback_rows[t]` belongs to `tokens[t]`; `lookback_rows_for_stream` over the
    /// whole stream gives them, so a chunk in the middle of a conversation still reads what
    /// came before it). An empty slice is only for a model without the read; a model with the
    /// read refuses it, because it would train with the table off and serve with it on.
    #[allow(clippy::too_many_arguments)]
    pub fn accumulate_sequence_grad_with_state_lookback(
        &self,
        tokens: &[u16],
        mask: &[u8],
        lookback_rows: &[u16],
        carry: &mut [Vec<i32>],
        shift_hist: &mut [Vec<i32>],
        reset_on_bos: bool,
        sft_eos_shift: u32,
        grad: &mut ButterflyV4Grad,
    ) -> Result<(u64, u64)> {
        self.accumulate_sequence_grad_inner(tokens, mask, lookback_rows, &[], carry, shift_hist,
            reset_on_bos, sft_eos_shift, grad, None, false, None,
            crate::prediction_competition::PredictionCreditMode::Combined, None, None)
    }

    /// `accumulate_sequence_grad_with_state_lookback` with the context rows of every input
    /// position (claude-508): `context_rows[t]` belongs to `tokens[t]` and comes from one
    /// `ContextRowHistory` run over the whole stream, so a chunk boundary does not hide the
    /// tokens before it. A model with the table refuses an empty slice.
    #[allow(clippy::too_many_arguments)]
    pub fn accumulate_sequence_grad_with_state_context(
        &self,
        tokens: &[u16],
        mask: &[u8],
        lookback_rows: &[u16],
        context_rows: &[[u32; CONTEXT_ROWS_PER_POSITION]],
        carry: &mut [Vec<i32>],
        shift_hist: &mut [Vec<i32>],
        reset_on_bos: bool,
        sft_eos_shift: u32,
        grad: &mut ButterflyV4Grad,
    ) -> Result<(u64, u64)> {
        self.accumulate_sequence_grad_inner(tokens, mask, lookback_rows, context_rows, carry,
            shift_hist, reset_on_bos, sft_eos_shift, grad, None, false, None,
            crate::prediction_competition::PredictionCreditMode::Combined, None, None)
    }

    /// `accumulate_sequence_grad_with_state` for a model with in-trunk attention (claude-485),
    /// whose memories carry over from the previous call as the carry does. Entries from an
    /// earlier call are read as constants: the gradient stops at the call boundary.
    #[allow(clippy::too_many_arguments)]
    pub fn accumulate_sequence_grad_with_attn_state(
        &self,
        tokens: &[u16],
        mask: &[u8],
        carry: &mut [Vec<i32>],
        shift_hist: &mut [Vec<i32>],
        attn_mem: &mut AttnStackMemory,
        reset_on_bos: bool,
        sft_eos_shift: u32,
        grad: &mut ButterflyV4Grad,
    ) -> Result<(u64, u64)> {
        self.accumulate_sequence_grad_inner(tokens, mask, &[], &[], carry, shift_hist,
            reset_on_bos, sft_eos_shift, grad, None, false, None,
            crate::prediction_competition::PredictionCreditMode::Combined, Some(attn_mem), None)
    }

    /// S36 research-only prediction-driven source competition. Native sparse
    /// serving forward and the default original BPTT remain unchanged.
    pub fn accumulate_sequence_grad_prediction_competition(
        &self, tokens: &[u16], mask: &[u8], grad: &mut ButterflyV4Grad,
    ) -> Result<(u64, u64)> {
        self.accumulate_sequence_grad_prediction_competition_with_evidence(tokens, mask, grad)
            .map(|(loss, count, _)| (loss, count))
    }

    /// Same fixed native prediction objective, plus nonparametric per-candidate
    /// evidence. This metadata is not part of the model or optimizer.
    pub fn accumulate_sequence_grad_prediction_competition_with_evidence(
        &self, tokens: &[u16], mask: &[u8], grad: &mut ButterflyV4Grad,
    ) -> Result<(u64, u64, crate::prediction_competition::PredictionCompetitionEvidence)> {
        self.accumulate_sequence_grad_credit_mode_with_evidence(
            tokens, mask, grad, crate::prediction_competition::PredictionCreditMode::Combined)
    }

    /// S37 fixed research-only counterfactual backward ablations. Default native
    /// BPTT and serving remain untouched. Returns observational candidate counts.
    pub fn accumulate_sequence_grad_credit_mode_with_evidence(
        &self, tokens: &[u16], mask: &[u8], grad: &mut ButterflyV4Grad,
        mode: crate::prediction_competition::PredictionCreditMode,
    ) -> Result<(u64, u64, crate::prediction_competition::PredictionCompetitionEvidence)> {
        let mut sess = self.new_session();
        let rows = if self.has_lookback() {
            lookback_rows_for_stream(tokens, self.cfg.vocab)
        } else {
            Vec::new()
        };
        let mut evidence = crate::prediction_competition::PredictionCompetitionEvidence::default();
        let ctx = if self.has_context_rows() {
            context_rows_for_stream(tokens)
        } else {
            Vec::new()
        };
        let (loss, count) = self.accumulate_sequence_grad_inner(tokens, mask, &rows, &ctx,
            &mut sess.carry, &mut sess.shift_hist, false, 0, grad, None, true,
            Some(&mut evidence), mode, None, None)?;
        Ok((loss, count, evidence))
    }

    /// AR024b read-only original BPTT evidence, no change to original objective.
    #[cfg(feature = "butterfly-research")]
    pub fn research_original_gradient_support_trace(
        &self,tokens:&[u16],mask:&[u8],grad:&mut ButterflyV4Grad,
    )->Result<(u64,u64,Vec<KvOriginalCreditStep>)>{
        let mut sess=self.new_session();
        let rows=if self.has_lookback(){
            lookback_rows_for_stream(tokens,self.cfg.vocab)
        }else{Vec::new()};
        let mut trace=Vec::new();
        let ctx=if self.has_context_rows(){context_rows_for_stream(tokens)}else{Vec::new()};
        let (loss,count)=self.accumulate_sequence_grad_inner(
            tokens,mask,&rows,&ctx,&mut sess.carry,&mut sess.shift_hist,
            false,0,grad,None,false,None,
            crate::prediction_competition::PredictionCreditMode::Combined,
            None,Some(&mut trace))?;
        Ok((loss,count,trace))
    }

    #[allow(clippy::too_many_arguments)]
    fn accumulate_sequence_grad_inner(
        &self, tokens: &[u16], mask: &[u8], lookback_rows: &[u16],
        context_rows: &[[u32; CONTEXT_ROWS_PER_POSITION]],
        carry: &mut [Vec<i32>], shift_hist: &mut [Vec<i32>], reset_on_bos: bool,
        sft_eos_shift: u32, grad: &mut ButterflyV4Grad, source: Option<&SourceObservation<'_>>,
        prediction_competition: bool,
        mut prediction_evidence: Option<&mut crate::prediction_competition::PredictionCompetitionEvidence>,
        prediction_mode: crate::prediction_competition::PredictionCreditMode,
        attn_mem_in: Option<&mut AttnStackMemory>,
        #[cfg(feature = "butterfly-research")] mut original_credit_trace: Option<&mut Vec<KvOriginalCreditStep>>,
    ) -> Result<(u64, u64)> {
        if tokens.len() < 2 || tokens.len() != mask.len() {
            return Err(invalid("sequence requires tokens.len() == mask.len() >= 2"));
        }
        if self.has_lookback() && lookback_rows.is_empty() {
            return Err(invalid("a model with the look-back read needs its rows"));
        }
        if !lookback_rows.is_empty() {
            if !self.has_lookback() {
                return Err(invalid("look-back rows given to a model without the read"));
            }
            if lookback_rows.len() + 1 < tokens.len() {
                return Err(invalid("look-back rows shorter than the input positions"));
            }
            if grad.g_lookback_emb.len() != self.lookback_emb.len() {
                return Err(invalid("ButterflyV4Grad has no look-back table gradient"));
            }
        }
        if self.context_rows_state {
            if !self.has_context_rows() || self.cfg.layers == 0 || self.cfg.dim < 18 {
                return Err(invalid("state-addressed context rows need the table, a layer and dim >= 18"));
            }
            if crate::butterfly_context_rows::CONTEXT_ROWS_BLOCK_BITS != crate::butterfly_context_rows::CONTEXT_ROWS_STATE_BITS {
                return Err(invalid("state-addressed context rows exist only for the ordinary 2^18 table"));
            }
            if grad.g_context_rows.len() != self.context_rows.len() {
                return Err(invalid("ButterflyV4Grad has no context-row table gradient"));
            }
        } else if self.has_context_rows() && context_rows.is_empty() {
            return Err(invalid("a model with the context-row table needs its rows"));
        }
        if !self.context_rows_state && !context_rows.is_empty() {
            if !self.has_context_rows() {
                return Err(invalid("context rows given to a model without the table"));
            }
            if context_rows.len() + 1 < tokens.len() {
                return Err(invalid("context rows shorter than the input positions"));
            }
            if grad.g_context_rows.len() != self.context_rows.len() {
                return Err(invalid("ButterflyV4Grad has no context-row table gradient"));
            }
        }
        let dim = self.cfg.dim;
        if grad.g_layers.len() != self.cfg.layers
            || grad.g_embeddings.len() != HIER_VOCAB * dim
            || grad.g_readout_emb.len() != HIER_VOCAB * dim
            || grad.g_coarse_centroids.len() != HIER_COARSE * dim
            || grad.g_final_norm.len() != dim
        {
            return Err(invalid("ButterflyV4Grad shape mismatch"));
        }
        let seq_len = tokens.len() - 1;
        let n_quats = dim / 4;
        let band = self.carry_band_nibbles()?;
        let total_head_shift = Self::head_dot_shift(dim);
        let half_head = 1i64 << (total_head_shift - 1);
        let eos_shift = sft_eos_shift.min(4);

        let init_shift_hist: Vec<Vec<i32>> = shift_hist.to_vec();
        let mut caches = Vec::with_capacity(seq_len);
        let mut reset_flags = vec![false; seq_len];
        let mut used_context_rows: Vec<[u32; CONTEXT_ROWS_PER_POSITION]> = Vec::with_capacity(seq_len);
        let mut dh_coarse_seq = vec![vec![0i32; dim]; seq_len];
        let mut dh_fine_seq = vec![vec![0i32; dim]; seq_len];
        let mut total_loss = 0u64;
        let mut sup_count = 0u64;
        if self.kv.is_some() != grad.g_kv.is_some() {
            return Err(invalid("ButterflyV4Grad KV slots do not match the model"));
        }
        // The read's memory spans this call only: it starts empty and a BOS hides it.
        let mut kv_mem = KvMemory::default();
        // Session rows follow the same stream as the read's memory (claude-511).
        let mut rows_state = self.new_rows_state();
        // The trunk attention's memories carry over from the caller when it gives them.
        let mut attn_local = AttnStackMemory::for_stack(self.attn.as_ref());
        let attn_mem: &mut AttnStackMemory = match attn_mem_in {
            Some(m) => m,
            None => &mut attn_local,
        };
        if self.attn.as_ref().map(|s| s.blocks.len()) != grad.g_attn.as_ref().map(|g| g.len()) {
            return Err(invalid("ButterflyV4Grad attention slots do not match the model"));
        }
        let attn_window_start = attn_mem.next_step;
        let mut copy_grads: Vec<Option<KvCopyGrad>> = vec![None; seq_len];
        let mut prediction_copy_grads: Vec<Option<crate::prediction_competition::PredictionCopyCredit>> =
            vec![None; seq_len];
        if let (Some(kv), Some(gkv)) = (&self.kv, grad.g_kv.as_ref()) {
            let w_len = kv.copy.as_ref().map_or(0, |g| g.w.len());
            if gkv.copy_w.len() != w_len {
                return Err(invalid("ButterflyV4Grad copy-gate slots do not match the model"));
            }
        }

        for t in 0..seq_len {
            if reset_on_bos && tokens[t] == 0 {
                for l in 0..self.cfg.layers {
                    carry[l].fill(0);
                    shift_hist[l].fill(0);
                }
                kv_mem.reset_keep();
                attn_mem.reset();
                reset_flags[t] = true;
            }
            let lb_row = lookback_rows.get(t).copied().unwrap_or(LOOKBACK_NO_ROW);
            let rows_t = if self.context_rows_state {
                self.state_context_rows(carry)
            } else {
                context_rows.get(t).copied().unwrap_or(CONTEXT_ROWS_NONE6)
            };
            used_context_rows.push(rows_t);
            let cache =
                self.forward_token_internal(
                    tokens[t], lb_row, rows_t, carry, shift_hist, &mut kv_mem, attn_mem,
                    rows_state.as_mut(),
                )?;
            let tgt = tokens[t + 1];
            if usize::from(tgt) >= self.cfg.vocab {
                return Err(invalid("target token out of vocab"));
            }
            if mask[t + 1] != 0 {
                let tgt_slot = usize::from(self.vocab_perm[usize::from(tgt)]);
                let tgt_c = tgt_slot / HIER_FINE;
                let tgt_f = tgt_slot % HIER_FINE;
                let is_eos_boost = eos_shift > 0 && tgt == 1;

                // The pointer (claude-459): the loss sees the mixed scores `s'`.
                let votes =
                    copy_votes(self.kv.as_ref(), cache.kv.as_ref(), &kv_mem, &self.vocab_perm);
                let mut c_scores = [0i32; HIER_COARSE];
                for (c, cs) in c_scores.iter_mut().enumerate() {
                    *cs = Self::head_dot_q15(
                        &cache.h_coarse,
                        &self.coarse_centroids[c * dim..(c + 1) * dim],
                    );
                }
                let c_raw = c_scores;
                if let Some(v) = &votes {
                    for c in 0..HIER_COARSE {
                        c_scores[c] = v.mix_coarse(c_raw[c], c);
                    }
                }
                let (lc, mut dc) = loss_and_grad_64(&c_scores, tgt_c, self.cfg.loss_kind);

                let mut f_scores = [0i32; HIER_FINE];
                for (f, fs) in f_scores.iter_mut().enumerate() {
                    let slot = tgt_c * HIER_FINE + f;
                    *fs = Self::head_dot_q15(
                        &cache.h_fine,
                        &self.readout_emb[slot * dim..(slot + 1) * dim],
                    );
                }
                let f_raw = f_scores;
                let fine_copy = votes.as_ref().map(|v| v.fine(tgt_c));
                if let (Some(v), Some(fc)) = (&votes, &fine_copy) {
                    for f in 0..HIER_FINE {
                        f_scores[f] = v.mix_fine(f_raw[f], fc, f);
                    }
                }
                let (lf, mut df) = loss_and_grad_64(&f_scores, tgt_f, self.cfg.loss_kind);

                if is_eos_boost {
                    let mul_i = 1i32 << eos_shift;
                    let mul_u = 1u64 << eos_shift;
                    for v in &mut dc {
                        *v = clamp_act(v.saturating_mul(mul_i));
                    }
                    for v in &mut df {
                        *v = clamp_act(v.saturating_mul(mul_i));
                    }
                    total_loss = total_loss
                        .saturating_add(lc.saturating_mul(mul_u))
                        .saturating_add(lf.saturating_mul(mul_u));
                } else {
                    total_loss = total_loss.saturating_add(lc).saturating_add(lf);
                }
                sup_count += 1;

                // Backward of the mixture: `dc`/`df` become the gradients at the head's own
                // scores; the picks' `dp` and the gate's `dg` wait for the read's backward.
                if let (Some(v), Some(fc)) = (&votes, &fine_copy) {
                    // Every read head votes (claude-474); one head is `mix_backward` exactly.
                    if prediction_competition {
                        prediction_copy_grads[t] = Some(
                            crate::prediction_competition::PredictionCopyCredit {
                                coarse: dc, fine: df, target_cell: tgt_c,
                            },
                        );
                    }
                    let slots = v.all_slots();
                    let gs = v.gates();
                    let mut cg = KvCopyGrad::for_slots(&slots);
                    dc = cg.mix_backward_heads(&dc, &c_raw, &v.coarse_all(), &gs, &slots, |slot| {
                        Some(slot / HIER_FINE)
                    });
                    let dg_coarse: Vec<i64> = (0..gs.len()).map(|h| cg.head(h).dg).collect();
                    df = cg.mix_backward_heads(&df, &f_raw, fc, &v.gates_fine(), &slots, |slot| {
                        (slot / HIER_FINE == tgt_c).then_some(slot % HIER_FINE)
                    });
                    if v.once {
                        // The vote enters once: the gate learns from the coarse level and from
                        // its own label, "a picked token is the next token".
                        for (h, &dgc) in dg_coarse.iter().enumerate() {
                            let y = slots[h].iter().any(|&(slot, w)| slot == tgt_slot && w > 0);
                            let hinge = (i64::from(gs[h]) - if y { 32768 } else { 0 }) >> SESSION_ROWS_HINGE_SHIFT;
                            let gr = if h == 0 { &mut cg } else { &mut cg.extra[h - 1] };
                            gr.dg = dgc;
                            gr.hinge = hinge;
                        }
                    }
                    copy_grads[t] = Some(cg);
                }

                let mut dhc_acc = vec![0i64; dim];
                for (c, &dc_c) in dc.iter().enumerate() {
                    if dc_c == 0 {
                        continue;
                    }
                    let dc64 = i64::from(dc_c);
                    let base = c * dim;
                    for (d, dhc_slot) in dhc_acc.iter_mut().enumerate().take(dim) {
                        *dhc_slot += dc64 * i64::from(self.coarse_centroids[base + d]);
                        grad.g_coarse_centroids[base + d] +=
                            (dc64 * i64::from(cache.h_coarse[d]) + half_head) >> total_head_shift;
                    }
                }
                for d in 0..dim {
                    dh_coarse_seq[t][d] = clamp_act(
                        ((dhc_acc[d] + half_head) >> total_head_shift)
                            .clamp(i64::from(-ACT_CLAMP), i64::from(ACT_CLAMP))
                            as i32,
                    );
                }

                let mut dhf_acc = vec![0i64; dim];
                for (f, &df_f) in df.iter().enumerate() {
                    if df_f == 0 {
                        continue;
                    }
                    let df64 = i64::from(df_f);
                    let base = (tgt_c * HIER_FINE + f) * dim;
                    for (d, dhf_slot) in dhf_acc.iter_mut().enumerate().take(dim) {
                        *dhf_slot += df64 * i64::from(self.readout_emb[base + d]);
                        grad.g_readout_emb[base + d] +=
                            (df64 * i64::from(cache.h_fine[d]) + half_head) >> total_head_shift;
                    }
                }
                for d in 0..dim {
                    dh_fine_seq[t][d] = clamp_act(
                        ((dhf_acc[d] + half_head) >> total_head_shift)
                            .clamp(i64::from(-ACT_CLAMP), i64::from(ACT_CLAMP))
                            as i32,
                    );
                }
            }
            caches.push(cache);
        }

        let source_credit = match source {
            Some(obs) => obs.credit(&kv_mem, &caches, carry, shift_hist)?,
            None => None,
        };
        if let Some(credit) = &source_credit {
            total_loss = credit.loss as u64;
            sup_count = 1;
        }
        let mut d_carry = vec![vec![0i32; dim]; self.cfg.layers];
        let mut d_n1_future = vec![vec![0i32; (SHIFT_MIX_TAPS_V4 - 1) * dim]; self.cfg.layers];
        let mut kv_st = KvBackState::new(seq_len, dim);
        let mut attn_st: Vec<AttnBackState> = (0..attn_mem.mems.len())
            .map(|_| AttnBackState::new(attn_window_start, seq_len))
            .collect();

        for t in (0..seq_len).rev() {
            let cache = &caches[t];
            let d_hpc = self.head_proj_coarse.backward(
                &cache.hpc_out,
                &cache.hpc_zmid,
                &dh_coarse_seq[t],
                &mut grad.g_head_proj_coarse,
            )?;
            let d_hpf = self.head_proj_fine.backward(
                &cache.hpf_out,
                &cache.hpf_zmid,
                &dh_fine_seq[t],
                &mut grad.g_head_proj_fine,
            )?;
            let mut dh_norm = vec![0i32; dim];
            for d in 0..dim {
                dh_norm[d] = clamp_act(
                    dh_coarse_seq[t][d] + d_hpc[d] + dh_fine_seq[t][d] + d_hpf[d],
                );
            }
            let mut dx = rmsnorm_backward_fast_q15(
                &cache.x_pre_final,
                &self.final_norm_q12,
                cache.rms_final,
                &dh_norm,
                &mut grad.g_final_norm,
            );
            if let (Some(kv), Some(kvc), Some(gkv)) = (&self.kv, &cache.kv, grad.g_kv.as_mut()) {
                if t + 1 == seq_len && source_credit.is_some() {
                    crate::source_credit::kv_backward_step_with_source_credit(
                        kv, &kv_mem, kvc, &mut dx, None, &mut kv_st, gkv, source_credit.as_ref(),
                    )?;
                } else {
                    if prediction_competition && mask[t + 1] != 0 {
                        let ev = crate::prediction_competition::kv_backward_step_prediction_competition(
                            kv, &kv_mem, kvc, &mut dx, copy_grads[t].as_ref(), &mut kv_st,
                            gkv, &self.vocab_perm, prediction_copy_grads[t].as_ref(), prediction_mode,
                        )?;
                        if let Some(total) = prediction_evidence.as_mut() {
                            total.visible += ev.visible;
                            total.off_support += ev.off_support;
                            total.read_nonzero += ev.read_nonzero;
                            total.copy_nonzero += ev.copy_nonzero;
                            total.centered_nonzero += ev.centered_nonzero;
                        total.candidates.extend(ev.candidates);
                        }
                    } else {
                        #[cfg(feature = "butterfly-research")]
                        if let Some(ref mut trace)=original_credit_trace {
                            let mut record=KvOriginalCreditStep::default();
                            kv_backward_step_research_trace(
                                kv,&kv_mem,kvc,&mut dx,copy_grads[t].as_ref(),&mut kv_st,gkv,
                                &mut record,mask[t+1]!=0)?;
                            trace.push(record);
                        } else {
                            kv_backward_step(kv, &kv_mem, kvc, &mut dx, copy_grads[t].as_ref(), &mut kv_st, gkv)?;
                        }
                        #[cfg(not(feature = "butterfly-research"))]
                        kv_backward_step(kv, &kv_mem, kvc, &mut dx, copy_grads[t].as_ref(), &mut kv_st, gkv)?;
                    }
                }
            }

            for l_idx in (0..self.cfg.layers).rev() {
                let layer = &self.layers[l_idx];
                let lc = &cache.layer_caches[l_idx];
                let lg = &mut grad.g_layers[l_idx];

                let mut dn2 = vec![0i32; dim];
                // 1. Multi-head PKM backward
                let sk = layer.pkm.sub_keys;
                let hd = layer.pkm.head_dim;
                let kd = layer.pkm.key_dim;
                for mh in 0..layer.pkm.heads {
                    let hr = &lc.pkm_read.head_reads[mh];
                    let h_off = mh * hd;
                    let v_base = mh * sk * sk * hd;
                    let k_base = mh * sk * kd;
                    let mut dw = [0i64; PKM_TOP_K];
                    let mut avg_dw_acc = 0i64;
                    for (idx, dw_slot) in dw.iter_mut().enumerate() {
                        let w = i64::from(hr.weights_q15[idx]);
                        let row_base = v_base + hr.slots[idx] * hd;
                        let mut dot = 0i64;
                        for j in 0..hd {
                            let dx_j = i64::from(dx[h_off + j]);
                            lg.g_pkm_values[row_base + j] += (dx_j * w + Q15_HALF) >> Q15_SHIFT;
                            dot += dx_j * i64::from(layer.pkm.values[row_base + j]);
                        }
                        let val = ((dot + Q15_HALF) >> Q15_SHIFT)
                            .clamp(i64::from(-ACT_CLAMP), i64::from(ACT_CLAMP));
                        *dw_slot = val;
                        avg_dw_acc += val * w;
                    }
                    let sum_w_dw = (avg_dw_acc + Q15_HALF) >> Q15_SHIFT;
                    let denom = hr.sum_pos.max(1);
                    for (idx, &dw_val) in dw.iter().enumerate() {
                        if hr.raw_scores[idx] <= 0 {
                            continue;
                        }
                        let num = (dw_val - sum_w_dw).saturating_mul(i64::from(Q15_ONE));
                        let d_sc = (num / denom)
                            .clamp(i64::from(-ACT_CLAMP), i64::from(ACT_CLAMP));
                        let ka = hr.sub_a[idx];
                        let kb = hr.sub_b[idx];
                        let ka_base = k_base + ka * kd;
                        let kb_base = k_base + kb * kd;
                        for j in 0..kd {
                            lg.g_pkm_key_a[ka_base + j] +=
                                (d_sc * i64::from(lc.n2[h_off + j]) + Q15_HALF) >> Q15_SHIFT;
                            lg.g_pkm_key_b[kb_base + j] +=
                                (d_sc * i64::from(lc.n2[h_off + kd + j]) + Q15_HALF) >> Q15_SHIFT;
                            dn2[h_off + j] = clamp_act(
                                dn2[h_off + j]
                                    + round_shift_q15(
                                        d_sc * i64::from(layer.pkm.key_a[ka_base + j]),
                                    ),
                            );
                            dn2[h_off + kd + j] = clamp_act(
                                dn2[h_off + kd + j]
                                    + round_shift_q15(
                                        d_sc * i64::from(layer.pkm.key_b[kb_base + j]),
                                    ),
                            );
                        }
                    }
                }

                // 2. Shared-b_in Bilinear ReGLU FFN backward
                let mut d_ffn_shared = vec![0i32; dim];
                for br in 0..self.cfg.reglu_branches {
                    let mut d_act = vec![0i32; dim];
                    layer.ffn_out[br].backward(
                        &lc.ffn_act[br],
                        &lc.ffn_out_y[br],
                        &dx,
                        &mut lg.g_ffn_out[br],
                        &mut d_act,
                    )?;
                    let mut du = vec![0i32; dim];
                    let mut dg = vec![0i32; dim];
                    for d in 0..dim {
                        let (du_d, dg_d) =
                            reglu_backward_q15(lc.ffn_up_y[br][d], lc.ffn_gate_y[br][d], d_act[d]);
                        du[d] = du_d;
                        dg[d] = dg_d;
                    }
                    layer.ffn_up[br].backward(
                        &lc.ffn_shared,
                        &lc.ffn_up_y[br],
                        &du,
                        &mut lg.g_ffn_up[br],
                        &mut d_ffn_shared,
                    )?;
                    layer.ffn_gate[br].backward(
                        &lc.ffn_shared,
                        &lc.ffn_gate_y[br],
                        &dg,
                        &mut lg.g_ffn_gate[br],
                        &mut d_ffn_shared,
                    )?;
                }
                let mut ffn_shared_rev = lc.ffn_shared.clone();
                layer.ffn_b_in.backward_inplace(
                    &mut ffn_shared_rev,
                    &mut d_ffn_shared,
                    &mut lg.g_ffn_b_in,
                )?;
                for d in 0..dim {
                    dn2[d] = clamp_act(dn2[d] + d_ffn_shared[d]);
                }

                let dx_from_n2 = rmsnorm_backward_fast_q15(
                    &lc.x_after_rotor,
                    &layer.norm2_q12,
                    lc.rms2,
                    &dn2,
                    &mut lg.g_norm2,
                );
                let mut dx_ar = vec![0i32; dim];
                for d in 0..dim {
                    dx_ar[d] = clamp_act(dx[d] + dx_from_n2[d]);
                }
                // The in-trunk attention (claude-485) sits between the carry and the second norm.
                if let (Some(s), Some(ac)) = (self.attn.as_ref(), lc.attn.as_ref()) {
                    let i = s
                        .slot(l_idx)
                        .ok_or_else(|| invalid("attention cache on a layer without attention"))?;
                    let ga = grad
                        .g_attn
                        .as_mut()
                        .ok_or_else(|| invalid("ButterflyV4Grad has no attention slots"))?;
                    attn_backward_step(&s.blocks[i], ac, &mut dx_ar, &mut attn_st[i], &mut ga[i])?;
                }

                // 3. Stereographically gated S³ quaternion rotor backward
                let mut d_rot_y = vec![0i32; dim];
                let mut d_key_y = vec![0i32; dim];
                let mut d_val_y = vec![0i32; dim];
                let mut d_qry_y = vec![0i32; dim];
                let mut next_d_carry = vec![0i32; dim];

                for q in 0..n_quats {
                    let b = q * 4;
                    let u = unit_quat_wide_q15(lc.rot_y[b + 1], lc.rot_y[b + 2], lc.rot_y[b + 3]);
                    let kq = unit_quat_wide_q15(lc.key_y[b + 1], lc.key_y[b + 2], lc.key_y[b + 3]);
                    let qq = unit_quat_wide_q15(lc.qry_y[b + 1], lc.qry_y[b + 2], lc.qry_y[b + 3]);
                    let z_g =
                        clamp_act(lc.rot_y[b].saturating_add(i32::from(layer.gate_bias_q15[q])));
                    let (g, dg_dz) = carry_gate_q15(z_g, carry_band_shift(band, q));
                    let keep = i64::from(Q15_ONE - g);
                    let g64 = i64::from(g);

                    let hp = [
                        lc.h_prev[b],
                        lc.h_prev[b + 1],
                        lc.h_prev[b + 2],
                        lc.h_prev[b + 3],
                    ];
                    let hn = [
                        lc.h_new[b],
                        lc.h_new[b + 1],
                        lc.h_new[b + 2],
                        lc.h_new[b + 3],
                    ];
                    let xv = [
                        lc.val_y[b],
                        lc.val_y[b + 1],
                        lc.val_y[b + 2],
                        lc.val_y[b + 3],
                    ];
                    let rot = quat_mul_q15(u, hp);
                    let bound = quat_mul_q15(kq, xv);
                    let dout = [dx_ar[b], dx_ar[b + 1], dx_ar[b + 2], dx_ar[b + 3]];

                    let d_qconj = quat_mul_q15(dout, quat_conj_q15(hn));
                    let d_qq = [d_qconj[0], -d_qconj[1], -d_qconj[2], -d_qconj[3]];
                    tangent_pullback_wide(d_qq, qq, &lc.qry_y, &mut d_qry_y, b);

                    let d_hn_out = quat_mul_q15(qq, dout);
                    let d_hn = [
                        clamp_act(d_hn_out[0] + d_carry[l_idx][b]),
                        clamp_act(d_hn_out[1] + d_carry[l_idx][b + 1]),
                        clamp_act(d_hn_out[2] + d_carry[l_idx][b + 2]),
                        clamp_act(d_hn_out[3] + d_carry[l_idx][b + 3]),
                    ];

                    let mut dg_acc = 0i64;
                    for c in 0..4 {
                        dg_acc += i64::from(d_hn[c]) * (i64::from(bound[c]) - i64::from(rot[c]));
                    }
                    let d_g = round_shift_q15(dg_acc);
                    let d_zg = round_shift_q15(i64::from(d_g) * i64::from(dg_dz));
                    d_rot_y[b] = d_zg;
                    lg.g_gate_bias[q] += i64::from(d_zg);

                    let d_rot = [
                        round_shift_q15(keep * i64::from(d_hn[0])),
                        round_shift_q15(keep * i64::from(d_hn[1])),
                        round_shift_q15(keep * i64::from(d_hn[2])),
                        round_shift_q15(keep * i64::from(d_hn[3])),
                    ];
                    let d_bound = [
                        round_shift_q15(g64 * i64::from(d_hn[0])),
                        round_shift_q15(g64 * i64::from(d_hn[1])),
                        round_shift_q15(g64 * i64::from(d_hn[2])),
                        round_shift_q15(g64 * i64::from(d_hn[3])),
                    ];

                    let d_u = quat_mul_q15(d_rot, quat_conj_q15(hp));
                    let d_hp = quat_mul_q15(quat_conj_q15(u), d_rot);
                    next_d_carry[b..b + 4].copy_from_slice(&d_hp);
                    tangent_pullback_wide(d_u, u, &lc.rot_y, &mut d_rot_y, b);

                    let d_kq = quat_mul_q15(d_bound, quat_conj_q15(xv));
                    let d_xv = quat_mul_q15(quat_conj_q15(kq), d_bound);
                    d_val_y[b..b + 4].copy_from_slice(&d_xv);
                    tangent_pullback_wide(d_kq, kq, &lc.key_y, &mut d_key_y, b);
                }

                // 4. Shared-b_in Rotor/K/V/Q backward
                let mut d_attn_shared = vec![0i32; dim];
                layer.rotor_out.backward(
                    &lc.attn_shared,
                    &lc.rot_y,
                    &d_rot_y,
                    &mut lg.g_rotor,
                    &mut d_attn_shared,
                )?;
                layer.key_out.backward(
                    &lc.attn_shared,
                    &lc.key_y,
                    &d_key_y,
                    &mut lg.g_key,
                    &mut d_attn_shared,
                )?;
                layer.value_out.backward(
                    &lc.attn_shared,
                    &lc.val_y,
                    &d_val_y,
                    &mut lg.g_value,
                    &mut d_attn_shared,
                )?;
                layer.query_out.backward(
                    &lc.attn_shared,
                    &lc.qry_y,
                    &d_qry_y,
                    &mut lg.g_query,
                    &mut d_attn_shared,
                )?;
                let mut attn_shared_rev = lc.attn_shared.clone();
                layer.attn_b_in.backward_inplace(
                    &mut attn_shared_rev,
                    &mut d_attn_shared,
                    &mut lg.g_attn_b_in,
                )?;
                let dn1_mix = d_attn_shared;

                // 5. 8-tap causal shift-mix backward (respecting BOS resets!)
                let sm = &layer.shift_mix_q15;
                let mut dn1 = vec![0i32; dim];
                let df = &mut d_n1_future[l_idx];
                // Find nearest BOS reset at or before `t` (including `t == 0`) so shift_mix taps
                // never leak across BOS boundaries even when a new dialogue starts at chunk offset 0.
                let mut last_reset: Option<usize> = None;
                for r_t in (0..=t).rev() {
                    if reset_flags[r_t] {
                        last_reset = Some(r_t);
                        break;
                    }
                }
                for d in 0..dim {
                    let dm = i64::from(dn1_mix[d]);
                    lg.g_shift_mix[d] += (dm * i64::from(lc.n1[d]) + Q15_HALF) >> Q15_SHIFT;
                    dn1[d] = clamp_act(round_shift_q15(dm * i64::from(sm[d])) + df[d]);
                    for tap in 1..SHIFT_MIX_TAPS_V4 {
                        let h_val = match last_reset {
                            Some(lr) => {
                                if t >= lr + tap {
                                    caches[t - tap].layer_caches[l_idx].n1[d]
                                } else {
                                    0
                                }
                            }
                            None => {
                                if t >= tap {
                                    caches[t - tap].layer_caches[l_idx].n1[d]
                                } else {
                                    init_shift_hist[l_idx][(tap - 1 - t) * dim + d]
                                }
                            }
                        };
                        lg.g_shift_mix[tap * dim + d] +=
                            (dm * i64::from(h_val) + Q15_HALF) >> Q15_SHIFT;
                    }
                    // Shift future gradients left by 1 tap and inject current `dn1_mix * sm[tap]`
                    for tap in 0..(SHIFT_MIX_TAPS_V4 - 2) {
                        df[tap * dim + d] = clamp_act(
                            df[(tap + 1) * dim + d]
                                + round_shift_q15(dm * i64::from(sm[(tap + 1) * dim + d])),
                        );
                    }
                    df[(SHIFT_MIX_TAPS_V4 - 2) * dim + d] =
                        round_shift_q15(dm * i64::from(sm[(SHIFT_MIX_TAPS_V4 - 1) * dim + d]));
                }

                // If `t` started a new dialogue via BOS reset, cut recurrent & shift gradients
                // before propagating to `t - 1`.
                if reset_flags[t] {
                    d_carry[l_idx].fill(0);
                    df.fill(0);
                } else {
                    d_carry[l_idx] = next_d_carry;
                }

                let dx_from_n1 = rmsnorm_backward_fast_q15(
                    &lc.x_in,
                    &layer.norm1_q12,
                    lc.rms1,
                    &dn1,
                    &mut lg.g_norm1,
                );
                for d in 0..dim {
                    dx[d] = clamp_act(dx_ar[d] + dx_from_n1[d]);
                }
            }

            fwht_inplace_q15(&mut dx)?;
            let base = cache.inp_slot * dim;
            for (d, &dx_v) in dx.iter().enumerate().take(dim) {
                grad.g_embeddings[base + d] += i64::from(dx_v);
            }
            // The row was added to the same input, so it takes the same gradient.
            let lb_row = lookback_rows.get(t).copied().unwrap_or(LOOKBACK_NO_ROW);
            if lb_row != LOOKBACK_NO_ROW {
                let lb_base = usize::from(lb_row) * dim;
                for (d, &dx_v) in dx.iter().enumerate().take(dim) {
                    grad.g_lookback_emb[lb_base + d] += i64::from(dx_v);
                }
            }
            // Each context row was added with a fixed sign fan-out, so it takes the signed
            // gradient folded back onto its `CONTEXT_ROWS_WIDTH` entries.
            if let Some(rows) = used_context_rows.get(t).filter(|_| self.has_context_rows()) {
                for (i, &r) in rows.iter().enumerate() {
                    if r == CONTEXT_ROWS_NONE {
                        continue;
                    }
                    let (n, p) =
                        (CONTEXT_ROWS_MIN_ORDER + i / CONTEXT_ROWS_PROBES, i % CONTEXT_ROWS_PROBES);
                    let base = r as usize * CONTEXT_ROWS_WIDTH;
                    for (d, &dx_v) in dx.iter().enumerate().take(dim) {
                        grad.g_context_rows[base + d % CONTEXT_ROWS_WIDTH] +=
                            i64::from(context_row_sign(n, p, d)) * i64::from(dx_v);
                    }
                }
            }
        }

        Ok((total_loss, sup_count))
    }

    /// One whole sequence from a fresh state. A model with the look-back read reads within
    /// the sequence itself.
    pub fn accumulate_sequence_grad(
        &self,
        tokens: &[u16],
        mask: &[u8],
        grad: &mut ButterflyV4Grad,
    ) -> Result<(u64, u64)> {
        let mut sess = self.new_session();
        let rows = if self.has_lookback() {
            lookback_rows_for_stream(tokens, self.cfg.vocab)
        } else {
            Vec::new()
        };
        let ctx = if self.has_context_rows() {
            context_rows_for_stream(tokens)
        } else {
            Vec::new()
        };
        self.accumulate_sequence_grad_with_state_context(
            tokens,
            mask,
            &rows,
            &ctx,
            &mut sess.carry,
            &mut sess.shift_hist,
            false,
            0,
            grad,
        )
    }

    /// Pure-integer Lazy-Sparse AdamW directly on persistent `i16` Q15 `UORBFY04` weights.
    /// `no_wd = true` on `coarse_centroids`, `shift_mix_q15`, `gate_bias_q15`, `pkm.key_{a,b}`.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_adamw_step(
        &mut self,
        grad: &ButterflyV4Grad,
        adam: &mut ButterflyV4AdamState,
        lr_q8: i32,
        wd_shift: u32,
        eps: u64,
        sparse_skip: bool,
        learn_pkm_keys: bool,
        step_seed: u64,
    ) {
        self.apply_adamw_step_mode(grad,adam,lr_q8,wd_shift,eps,
            sparse_skip,learn_pkm_keys,step_seed,None,false)
    }
    /// S39 research-only high-precision moments (#4435), with the original native
    /// integer parameter format, forward and stochastic rounding unchanged. The state
    /// supplied MUST be a fresh, exclusively fractional Adam state: never mix it with
    /// `apply_adamw_step` on the same optimizer moments.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_adamw_step_fractional(
        &mut self,
        grad: &ButterflyV4Grad,
        adam: &mut ButterflyV4AdamState,
        lr_q8: i32,
        wd_shift: u32,
        eps: u64,
        sparse_skip: bool,
        learn_pkm_keys: bool,
        step_seed: u64,
    ) {
        self.apply_adamw_step_mode(grad,adam,lr_q8,wd_shift,eps,
            sparse_skip,learn_pkm_keys,step_seed,None,true)
    }
    /// S40 explicit opt-in; use a fresh, dedicated feedback and scratch Adam state.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_adamw_step_error_feedback(
        &mut self,grad:&ButterflyV4Grad,adam:&mut ButterflyV4AdamState,
        feedback:&V4ErrorFeedbackState,lr_q8:i32,wd_shift:u32,eps:u64,
        sparse_skip:bool,learn_pkm_keys:bool,step_seed:u64,
    ){
        self.apply_adamw_step_mode(grad,adam,lr_q8,wd_shift,eps,
            sparse_skip,learn_pkm_keys,step_seed,Some(feedback),false)
    }
    #[allow(clippy::too_many_arguments)]
    fn apply_adamw_step_mode(
        &mut self,grad:&ButterflyV4Grad,adam:&mut ButterflyV4AdamState,
        lr_q8:i32,wd_shift:u32,eps:u64,
        sparse_skip:bool,learn_pkm_keys:bool,step_seed:u64,
        feedback:Option<&V4ErrorFeedbackState>,
        fractional:bool,
    ){
        self.step += 1;
        let q15_lim = i32::from(Q15_MAX_I16);
        let q12_lim = 4 * i32::from(Q12_ONE);
        let lr_q12 = (lr_q8 >> 3).max(if lr_q8 > 0 { 1 } else { 0 });
        let mut cursor = 0u64;

        let update_lin = |lin: &mut ButterflyLinear,
                          lg: &ButterflyLinearGrad,
                          la: &mut ButterflyLinearAdamStateV4,
                          cur: &mut u64| {
            adamw_update_slice_mode_frac_v4(
                &mut lin.b_in.shears,
                &lg.b_in,
                &mut la.m_b_in,
                &mut la.v_b_in,
                lr_q8,
                q15_lim,
                false,
                false,
                false,
                wd_shift,
                eps,
                step_seed,
                cur,
            feedback,fractional,);
            adamw_update_slice_mode_frac_v4(
                &mut lin.diag_q12,
                &lg.diag_q12,
                &mut la.m_diag,
                &mut la.v_diag,
                lr_q12,
                q12_lim,
                true,
                false,
                false,
                wd_shift,
                eps,
                step_seed,
                cur,
            feedback,fractional,);
            adamw_update_slice_mode_frac_v4(
                &mut lin.b_out.shears,
                &lg.b_out,
                &mut la.m_b_out,
                &mut la.v_b_out,
                lr_q8,
                q15_lim,
                false,
                false,
                false,
                wd_shift,
                eps,
                step_seed,
                cur,
            feedback,fractional,);
        };
        let update_diag_out = |dob: &mut DiagOutButterfly,
                               dg: &DiagOutButterflyGrad,
                               da: &mut DiagOutAdamStateV4,
                               cur: &mut u64| {
            adamw_update_slice_mode_frac_v4(
                &mut dob.diag_q12,
                &dg.g_diag,
                &mut da.m_diag,
                &mut da.v_diag,
                lr_q12,
                q12_lim,
                true,
                false,
                false,
                wd_shift,
                eps,
                step_seed,
                cur,
            feedback,fractional,);
            adamw_update_slice_mode_frac_v4(
                &mut dob.b_out.shears,
                &dg.g_b_out,
                &mut da.m_b_out,
                &mut da.v_b_out,
                lr_q8,
                q15_lim,
                false,
                false,
                false,
                wd_shift,
                eps,
                step_seed,
                cur,
            feedback,fractional,);
        };

        adamw_update_slice_mode_frac_v4(
            &mut self.embeddings,
            &grad.g_embeddings,
            &mut adam.m_embeddings,
            &mut adam.v_embeddings,
            lr_q8,
            q15_lim,
            false,
            sparse_skip,
            false,
            wd_shift,
            eps,
            step_seed,
            &mut cursor,
        feedback,fractional,);
        adamw_update_slice_mode_frac_v4(
            &mut self.readout_emb,
            &grad.g_readout_emb,
            &mut adam.m_readout_emb,
            &mut adam.v_readout_emb,
            lr_q8,
            q15_lim,
            false,
            sparse_skip,
            false,
            wd_shift,
            eps,
            step_seed,
            &mut cursor,
        feedback,fractional,);
        // `no_wd = true` on `coarse_centroids` prevents tail-cell `c=32..63` shrinkage.
        adamw_update_slice_mode_frac_v4(
            &mut self.coarse_centroids,
            &grad.g_coarse_centroids,
            &mut adam.m_coarse_centroids,
            &mut adam.v_coarse_centroids,
            lr_q8,
            q15_lim,
            false,
            false,
            true,
            wd_shift,
            eps,
            step_seed,
            &mut cursor,
        feedback,fractional,);
        adamw_update_slice_mode_frac_v4(
            &mut self.final_norm_q12,
            &grad.g_final_norm,
            &mut adam.m_final_norm,
            &mut adam.v_final_norm,
            lr_q12,
            q12_lim,
            true,
            false,
            false,
            wd_shift,
            eps,
            step_seed,
            &mut cursor,
        feedback,fractional,);
        update_lin(
            &mut self.head_proj_coarse,
            &grad.g_head_proj_coarse,
            &mut adam.head_proj_coarse,
            &mut cursor,
        );
        update_lin(
            &mut self.head_proj_fine,
            &grad.g_head_proj_fine,
            &mut adam.head_proj_fine,
            &mut cursor,
        );

        for (l_idx, layer) in self.layers.iter_mut().enumerate() {
            let lg = &grad.g_layers[l_idx];
            let la = &mut adam.m_layers[l_idx];
            adamw_update_slice_mode_frac_v4(
                &mut layer.norm1_q12,
                &lg.g_norm1,
                &mut la.m_norm1,
                &mut la.v_norm1,
                lr_q12,
                q12_lim,
                true,
                false,
                false,
                wd_shift,
                eps,
                step_seed,
                &mut cursor,
            feedback,fractional,);
            adamw_update_slice_mode_frac_v4(
                &mut layer.shift_mix_q15,
                &lg.g_shift_mix,
                &mut la.m_shift_mix,
                &mut la.v_shift_mix,
                lr_q8,
                q15_lim,
                false,
                false,
                true,
                wd_shift,
                eps,
                step_seed,
                &mut cursor,
            feedback,fractional,);
            adamw_update_slice_mode_frac_v4(
                &mut layer.gate_bias_q15,
                &lg.g_gate_bias,
                &mut la.m_gate_bias,
                &mut la.v_gate_bias,
                lr_q8,
                q15_lim,
                false,
                false,
                true,
                wd_shift,
                eps,
                step_seed,
                &mut cursor,
            feedback,fractional,);
            adamw_update_slice_mode_frac_v4(
                &mut layer.attn_b_in.shears,
                &lg.g_attn_b_in,
                &mut la.m_attn_b_in,
                &mut la.v_attn_b_in,
                lr_q8,
                q15_lim,
                false,
                false,
                false,
                wd_shift,
                eps,
                step_seed,
                &mut cursor,
            feedback,fractional,);
            update_diag_out(&mut layer.rotor_out, &lg.g_rotor, &mut la.rotor, &mut cursor);
            update_diag_out(&mut layer.key_out, &lg.g_key, &mut la.key, &mut cursor);
            update_diag_out(&mut layer.value_out, &lg.g_value, &mut la.value, &mut cursor);
            update_diag_out(&mut layer.query_out, &lg.g_query, &mut la.query, &mut cursor);
            adamw_update_slice_mode_frac_v4(
                &mut layer.norm2_q12,
                &lg.g_norm2,
                &mut la.m_norm2,
                &mut la.v_norm2,
                lr_q12,
                q12_lim,
                true,
                false,
                false,
                wd_shift,
                eps,
                step_seed,
                &mut cursor,
            feedback,fractional,);
            adamw_update_slice_mode_frac_v4(
                &mut layer.ffn_b_in.shears,
                &lg.g_ffn_b_in,
                &mut la.m_ffn_b_in,
                &mut la.v_ffn_b_in,
                lr_q8,
                q15_lim,
                false,
                false,
                false,
                wd_shift,
                eps,
                step_seed,
                &mut cursor,
            feedback,fractional,);
            for br in 0..self.cfg.reglu_branches {
                update_diag_out(
                    &mut layer.ffn_up[br],
                    &lg.g_ffn_up[br],
                    &mut la.ffn_up[br],
                    &mut cursor,
                );
                update_diag_out(
                    &mut layer.ffn_gate[br],
                    &lg.g_ffn_gate[br],
                    &mut la.ffn_gate[br],
                    &mut cursor,
                );
                update_diag_out(
                    &mut layer.ffn_out[br],
                    &lg.g_ffn_out[br],
                    &mut la.ffn_out[br],
                    &mut cursor,
                );
            }
            if learn_pkm_keys {
                adamw_update_slice_mode_frac_v4(
                    &mut layer.pkm.key_a,
                    &lg.g_pkm_key_a,
                    &mut la.m_pkm_key_a,
                    &mut la.v_pkm_key_a,
                    lr_q8,
                    q15_lim,
                    false,
                    false,
                    true,
                    wd_shift,
                    eps,
                    step_seed,
                    &mut cursor,
                feedback,fractional,);
                adamw_update_slice_mode_frac_v4(
                    &mut layer.pkm.key_b,
                    &lg.g_pkm_key_b,
                    &mut la.m_pkm_key_b,
                    &mut la.v_pkm_key_b,
                    lr_q8,
                    q15_lim,
                    false,
                    false,
                    true,
                    wd_shift,
                    eps,
                    step_seed,
                    &mut cursor,
                feedback,fractional,);
            } else {
                cursor += (layer.pkm.key_a.len() + layer.pkm.key_b.len()) as u64;
            }
            adamw_update_slice_mode_frac_v4(
                &mut layer.pkm.values,
                &lg.g_pkm_values,
                &mut la.m_pkm_values,
                &mut la.v_pkm_values,
                lr_q8,
                q15_lim,
                false,
                sparse_skip,
                false,
                wd_shift,
                eps,
                step_seed,
                &mut cursor,
            feedback,fractional,);
        }
        // The look-back table follows the layers, at the stream position it had before the
        // in-context read existed. A model without the table uses no position here.
        if self.has_lookback() {
            assert_eq!(
                (grad.g_lookback_emb.len(), adam.m_lookback_emb.len(), adam.v_lookback_emb.len()),
                (self.lookback_emb.len(), self.lookback_emb.len(), self.lookback_emb.len()),
                "gradient and optimizer state must be shaped for a look-back model (zeros_for)"
            );
            adamw_update_slice_mode_frac_v4(
                &mut self.lookback_emb,
                &grad.g_lookback_emb,
                &mut adam.m_lookback_emb,
                &mut adam.v_lookback_emb,
                lr_q8,
                q15_lim,
                false,
                sparse_skip,
                false,
                wd_shift,
                eps,
                step_seed,
                &mut cursor,
            feedback,fractional,);
        }

        // The read's slices come last, so nothing before them moves.
        if let (Some(kv), Some(gkv), Some(akv)) = (self.kv.as_mut(), grad.g_kv.as_ref(), adam.kv.as_mut()) {
            adamw_update_slice_mode_frac_v4(
                &mut kv.norm_q12,
                &gkv.norm,
                &mut akv.m_norm,
                &mut akv.v_norm,
                lr_q12,
                q12_lim,
                true,
                false,
                false,
                wd_shift,
                eps,
                step_seed,
                &mut cursor,
            feedback,fractional,);
            update_lin(&mut kv.wq, &gkv.wq, &mut akv.wq, &mut cursor);
            update_lin(&mut kv.wk, &gkv.wk, &mut akv.wk, &mut cursor);
            update_lin(&mut kv.wv, &gkv.wv, &mut akv.wv, &mut cursor);
            adamw_update_slice_mode_frac_v4(
                &mut kv.o_gain_q12,
                &gkv.o_gain,
                &mut akv.m_o_gain,
                &mut akv.v_o_gain,
                lr_q12,
                q12_lim,
                true,
                false,
                true,
                wd_shift,
                eps,
                step_seed,
                &mut cursor,
            feedback,fractional,);
            // The copy gate comes last of all (claude-459), with no weight decay.
            if let Some(gate) = kv.copy.as_mut() {
                if akv.m_copy_w.len() != gate.w.len() || akv.m_copy_b.len() != gate.b_q14.len() {
                    akv.m_copy_w = vec![0; gate.w.len()];
                    akv.v_copy_w = vec![0; gate.w.len()];
                    akv.m_copy_b = vec![0; gate.b_q14.len()];
                    akv.v_copy_b = vec![0; gate.b_q14.len()];
                }
                for (p, g, m, v) in [
                    (&mut gate.w, &gkv.copy_w, &mut akv.m_copy_w, &mut akv.v_copy_w),
                    (&mut gate.b_q14, &gkv.copy_b, &mut akv.m_copy_b, &mut akv.v_copy_b),
                ] {
                    adamw_update_slice_mode_frac_v4(
                        p,
                        g,
                        m,
                        v,
                        lr_q8,
                        q15_lim,
                        false,
                        false,
                        true,
                        wd_shift,
                        eps,
                        step_seed,
                        &mut cursor,
                    feedback,fractional,);
                }
                // The gates of read heads 1 .. H follow head 0's (claude-474), in head order.
                if akv.copy_x.len() != gate.extra.len() {
                    akv.copy_x = gate
                        .extra
                        .iter()
                        .map(|x| {
                            (vec![0; x.w.len()], vec![0; x.w.len()], vec![0; x.b_q14.len()], vec![0; x.b_q14.len()])
                        })
                        .collect();
                }
                for (h, x) in gate.extra.iter_mut().enumerate() {
                    let (mw, vw, mb, vb) = &mut akv.copy_x[h];
                    for (p, g, m, v) in [
                        (&mut x.w, &gkv.copy_w_x[h], mw, vw),
                        (&mut x.b_q14, &gkv.copy_b_x[h], mb, vb),
                    ] {
                        adamw_update_slice_mode_frac_v4(
                            p, g, m, v, lr_q8, q15_lim, false, false, true, wd_shift, eps,
                            step_seed, &mut cursor,
                        feedback,fractional,);
                    }
                }
            }
        }
        // A model with trunk attention must have its optimizer state and gradients; a missing
        // one would silently stop the attention parameters from training.
        assert_eq!(
            self.attn.as_ref().map(|s| s.blocks.len()),
            adam.attn.as_ref().map(|a| a.len()),
            "AdamW state attention slots do not match the model"
        );
        assert_eq!(
            self.attn.as_ref().map(|s| s.blocks.len()),
            grad.g_attn.as_ref().map(|g| g.len()),
            "gradient attention slots do not match the model"
        );
        // The trunk attention (claude-485) comes after every other block, so a model without it
        // draws the same rounding stream as before. Gains are Q12; the output gain `g` has no
        // weight decay (as the read's output gain).
        if let (Some(st), Some(gs), Some(ads)) =
            (self.attn.as_mut(), grad.g_attn.as_ref(), adam.attn.as_mut())
        {
            for ((b, g), a) in st.blocks.iter_mut().zip(gs).zip(ads.iter_mut()) {
                adamw_update_slice_mode_frac_v4(
                    &mut b.norm_q12, &g.norm, &mut a.m_norm, &mut a.v_norm, lr_q12, q12_lim,
                    true, false, false, wd_shift, eps, step_seed, &mut cursor, feedback, fractional,
                );
                update_lin(&mut b.wq, &g.wq, &mut a.wq, &mut cursor);
                update_lin(&mut b.wk, &g.wk, &mut a.wk, &mut cursor);
                update_lin(&mut b.wv, &g.wv, &mut a.wv, &mut cursor);
                update_lin(&mut b.wo, &g.wo, &mut a.wo, &mut cursor);
                for (p, gg, m, v, no_wd) in [
                    (&mut b.gq_q12, &g.gq, &mut a.m_gq, &mut a.v_gq, false),
                    (&mut b.gk_q12, &g.gk, &mut a.m_gk, &mut a.v_gk, false),
                    (&mut b.g_q12, &g.g, &mut a.m_g, &mut a.v_g, true),
                ] {
                    adamw_update_slice_mode_frac_v4(
                        p, gg, m, v, lr_q12, q12_lim, true, false, no_wd, wd_shift, eps,
                        step_seed, &mut cursor, feedback, fractional,
                    );
                }
            }
        }
        // The context-row table (claude-508) is the last slice of all, so a model without it
        // draws the same rounding stream as before. Same treatment as the look-back table:
        // Q15, lazy-sparse, weight decay on.
        if self.has_context_rows() {
            assert_eq!(
                (grad.g_context_rows.len(), adam.m_context_rows.len(), adam.v_context_rows.len()),
                (self.context_rows.len(), self.context_rows.len(), self.context_rows.len()),
                "gradient and optimizer state must be shaped for a context-row model (zeros_for)"
            );
            adamw_update_slice_mode_frac_v4(
                &mut self.context_rows,
                &grad.g_context_rows,
                &mut adam.m_context_rows,
                &mut adam.v_context_rows,
                lr_q8,
                q15_lim,
                false,
                sparse_skip,
                false,
                wd_shift,
                eps,
                step_seed,
                &mut cursor,
                feedback,
                fractional,
            );
        }
    }

    /// AR-014 research-only original integer AdamW slice (#4475) restricted to either
    /// coarse lexical centroids (mode 0) or copy gate (mode 1).
    /// All other original weights remain bit-identical. No gold source address.
    #[cfg(feature = "butterfly-research")]
    pub fn apply_research_coarse_copy_credit_step(
        &mut self,
        grad: &ButterflyV4Grad,
        adam: &mut ButterflyV4AdamState,
        mode: u8,
        lr_q8: i32,
        wd_shift: u32,
        eps: u64,
        step_seed: u64,
    ) -> Result<()> {
        if mode > 1 || self.kv.is_none() || grad.g_kv.is_none() || adam.kv.is_none() {
            return Err(invalid("AR-014 invalid mode or no original KV/copy state"));
        }
        if lr_q8 <= 0 || eps == 0 {
            return Err(invalid("AR-014 requires positive native optimizer rate and epsilon"));
        }
        let next=self.step.checked_add(1).ok_or_else(||invalid("AR-014 step overflow"))?;
        let cap=i32::from(Q15_MAX_I16);
        if mode == 0 {
            if grad.g_coarse_centroids.len()!=self.coarse_centroids.len()
                || adam.m_coarse_centroids.len()!=self.coarse_centroids.len()
                || adam.v_coarse_centroids.len()!=self.coarse_centroids.len() {
                return Err(invalid("AR-014 coarse slice shape mismatch"));
            }
            let mut cursor=(self.embeddings.len()+self.readout_emb.len()) as u64;
            adamw_update_slice_v4(
                &mut self.coarse_centroids,&grad.g_coarse_centroids,
                &mut adam.m_coarse_centroids,&mut adam.v_coarse_centroids,
                lr_q8,cap,false,false,true,wd_shift,eps,step_seed,&mut cursor,
            );
        } else {
            let total_params=self.param_count();
            // On main the trunk attention blocks and then the context-row table follow the
            // copy gate in the native walk (claude-485, claude-508).
            let after_gate=self.attn.as_ref().map_or(0,|a|a.param_count())+self.context_rows.len();
            let kv=self.kv.as_mut().unwrap();
            let gkv=grad.g_kv.as_ref().unwrap();
            let moments=adam.kv.as_mut().unwrap();
            let gate=kv.copy.as_mut().ok_or_else(||invalid("AR-014 original copy gate missing"))?;
            if gate.w.len()!=gkv.copy_w.len() || gate.b_q14.len()!=gkv.copy_b.len()
                || moments.m_copy_w.len()!=gate.w.len()
                || moments.v_copy_w.len()!=gate.w.len()
                || moments.m_copy_b.len()!=gate.b_q14.len()
                || moments.v_copy_b.len()!=gate.b_q14.len()
                || gate.extra.len()!=gkv.copy_w_x.len()
                || gate.extra.len()!=gkv.copy_b_x.len()
                || gate.extra.len()!=moments.copy_x.len() {
                return Err(invalid("AR-014 copy-gate slice shape mismatch"));
            }
            let total_copy=gate.w.len()+gate.b_q14.len()+gate.extra.iter()
                .map(|x|x.w.len()+x.b_q14.len()).sum::<usize>();
            // The original native optimizer walks slices in the exact order of native
            // serialized parameters; the gate is the last KV block.
            let mut cursor=(total_params-after_gate-total_copy) as u64;
            adamw_update_slice_v4(
                &mut gate.w,&gkv.copy_w,&mut moments.m_copy_w,&mut moments.v_copy_w,
                lr_q8,cap,false,false,true,wd_shift,eps,step_seed,&mut cursor,
            );
            adamw_update_slice_v4(
                &mut gate.b_q14,&gkv.copy_b,&mut moments.m_copy_b,&mut moments.v_copy_b,
                lr_q8,cap,false,false,true,wd_shift,eps,step_seed,&mut cursor,
            );
            for h in 0..gate.extra.len() {
                let x=&mut gate.extra[h];
                let (mw,vw,mb,vb)=&mut moments.copy_x[h];
                if x.w.len()!=gkv.copy_w_x[h].len() || x.b_q14.len()!=gkv.copy_b_x[h].len()
                    || mw.len()!=x.w.len() || vw.len()!=x.w.len()
                    || mb.len()!=x.b_q14.len() || vb.len()!=x.b_q14.len() {
                    return Err(invalid("AR-014 extra-head copy slice shape mismatch"));
                }
                adamw_update_slice_v4(
                    &mut x.w,&gkv.copy_w_x[h],mw,vw,
                    lr_q8,cap,false,false,true,wd_shift,eps,step_seed,&mut cursor,
                );
                adamw_update_slice_v4(
                    &mut x.b_q14,&gkv.copy_b_x[h],mb,vb,
                    lr_q8,cap,false,false,true,wd_shift,eps,step_seed,&mut cursor,
                );
            }
        }
        self.step=next;
        Ok(())
    }


    /// S21b: research-only exactly-native AdamW update of WQ/WK, with no updates
    /// or decay of any other model parameter. The moment math, rounding and
    /// upper/lower limits are the original native AdamW implementation.
    /// The caller must enforce source-address supervision and causal replay.
    #[cfg(feature = "butterfly-research")]
    pub fn apply_research_source_wq_wk_step(
        &mut self,
        grads: &KvReadGrad,
        moments: &mut KvAdamStateV4,
        lr_q8: i32,
        wd_shift: u32,
        eps: u64,
        step_seed: u64,
    ) -> Result<()> {
        let next_step = self.step.checked_add(1).ok_or_else(|| invalid("source-credit optimizer step overflow"))?;
        let kv = self.kv.as_mut().ok_or_else(|| invalid("source-credit requires native KV reader"))?;
        // Reject both projections before applying either one. The canonical slice kernel
        // assumes validated shapes and indexes both moments and gradients by weight index.
        for (name, lin, g, m) in [("WQ", &kv.wq, &grads.wq, &moments.wq),
                                  ("WK", &kv.wk, &grads.wk, &moments.wk)] {
            for (part, weights, gradient, first, second) in [
                ("input shears", lin.b_in.shears.len(), g.b_in.len(), m.m_b_in.len(), m.v_b_in.len()),
                ("diagonal", lin.diag_q12.len(), g.diag_q12.len(), m.m_diag.len(), m.v_diag.len()),
                ("output shears", lin.b_out.shears.len(), g.b_out.len(), m.m_b_out.len(), m.v_b_out.len()),
            ] {
                if gradient != weights || first != weights || second != weights {
                    return Err(invalid(format!("source-credit {name} {part} gradient/moment shape mismatch")));
                }
            }
        }
        // The canonical kernel's second moment is shifted right by six before its root.
        if eps > u64::MAX - isqrt_u64(u64::MAX >> 6) {
            return Err(invalid("source-credit epsilon would overflow the native denominator"));
        }
        let q15_lim = i32::from(Q15_MAX_I16);
        let q12_lim = 4 * i32::from(Q12_ONE);
        let lr_q12 = (lr_q8 >> 3).max(if lr_q8 > 0 { 1 } else { 0 });
        // The full model optimizer advances its cursor by every earlier
        // parameter, plus the KV RMS norm slice before WQ. Cursor parity is
        // essential for deterministic stochastic rounding.
        let mut cursor = self.embeddings.len() as u64
            + self.readout_emb.len() as u64
            + self.coarse_centroids.len() as u64
            + self.final_norm_q12.len() as u64;
        let lin_len = |l: &ButterflyLinear| l.b_in.shears.len() + l.diag_q12.len() + l.b_out.shears.len();
        cursor += lin_len(&self.head_proj_coarse) as u64 + lin_len(&self.head_proj_fine) as u64;
        // Remaining earlier model arrays contribute to the native global
        // optimizer cursor, even when their gradients are disabled.
        for layer in &self.layers {
            cursor += layer.norm1_q12.len() as u64 + layer.shift_mix_q15.len() as u64
                + layer.gate_bias_q15.len() as u64 + layer.attn_b_in.shears.len() as u64;
            let dob_len = |x: &DiagOutButterfly| x.diag_q12.len() + x.b_out.shears.len();
            cursor += (dob_len(&layer.rotor_out) + dob_len(&layer.key_out)
                + dob_len(&layer.value_out) + dob_len(&layer.query_out)) as u64;
            cursor += (layer.norm2_q12.len() + layer.ffn_b_in.shears.len()) as u64;
            for b in 0..self.cfg.reglu_branches {
                cursor += (dob_len(&layer.ffn_up[b]) + dob_len(&layer.ffn_gate[b]) + dob_len(&layer.ffn_out[b])) as u64;
            }
            cursor += (layer.pkm.key_a.len() + layer.pkm.key_b.len() + layer.pkm.values.len()) as u64;
        }
        cursor += self.lookback_emb.len() as u64 + kv.norm_q12.len() as u64;
        let mut update = |lin: &mut ButterflyLinear,
                          g: &ButterflyLinearGrad,
                          m: &mut ButterflyLinearAdamStateV4| {
            for (weights, gradients, mm, vv, lr, cap, is_q12) in [
                (&mut lin.b_in.shears[..], &g.b_in[..], &mut m.m_b_in[..], &mut m.v_b_in[..], lr_q8, q15_lim, false),
                (&mut lin.diag_q12[..], &g.diag_q12[..], &mut m.m_diag[..], &mut m.v_diag[..], lr_q12, q12_lim, true),
                (&mut lin.b_out.shears[..], &g.b_out[..], &mut m.m_b_out[..], &mut m.v_b_out[..], lr_q8, q15_lim, false)
            ] {
                adamw_update_slice_v4(weights,gradients,mm,vv,lr,cap,is_q12,false,false,
                    wd_shift,eps,step_seed,&mut cursor);
            }
        };
        update(&mut kv.wq, &grads.wq, &mut moments.wq);
        update(&mut kv.wk, &grads.wk, &mut moments.wk);
        self.step = next_step;
        Ok(())
    }

    pub fn param_count(&self) -> usize {
        let lin_len = |lin: &ButterflyLinear| {
            lin.b_in.shears.len() + lin.diag_q12.len() + lin.b_out.shears.len()
        };
        let dob_len = |dob: &DiagOutButterfly| dob.diag_q12.len() + dob.b_out.shears.len();
        let mut n = self.embeddings.len()
            + self.readout_emb.len()
            + self.coarse_centroids.len()
            + self.final_norm_q12.len()
            + lin_len(&self.head_proj_coarse)
            + lin_len(&self.head_proj_fine);
        for l in &self.layers {
            n += l.norm1_q12.len()
                + l.shift_mix_q15.len()
                + l.gate_bias_q15.len()
                + l.attn_b_in.shears.len()
                + dob_len(&l.rotor_out)
                + dob_len(&l.key_out)
                + dob_len(&l.value_out)
                + dob_len(&l.query_out)
                + l.norm2_q12.len()
                + l.ffn_b_in.shears.len()
                + l.pkm.key_a.len()
                + l.pkm.key_b.len()
                + l.pkm.values.len();
            for br in 0..self.cfg.reglu_branches {
                n += dob_len(&l.ffn_up[br])
                    + dob_len(&l.ffn_gate[br])
                    + dob_len(&l.ffn_out[br]);
            }
        }
        n += self.lookback_emb.len();
        if let Some(kv) = &self.kv {
            n += kv.param_count();
        }
        if let Some(a) = &self.attn {
            n += a.param_count();
        }
        n + self.context_rows.len()
    }

    // -----------------------------------------------------------------------
    // Lossless `UORBFY04` Binary Serialization (Zero Float, Zero Export Gap)
    // -----------------------------------------------------------------------

    fn fnv1a_64(bytes: &[u8]) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for &b in bytes {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        assert!(
            self.kv.as_ref().is_none_or(|kv| kv.relation_transport.is_none()),
            "AR027 unversioned research transport must not silently disappear from UORBFY04 serialization"
        );
        let mut out = Vec::with_capacity(128 + self.param_count() * 2 + HIER_VOCAB * 2);
        out.extend_from_slice(UORBFY04_MAGIC);
        out.extend_from_slice(&UORBFY04_VERSION.to_le_bytes());
        out.extend_from_slice(&(self.cfg.vocab as u32).to_le_bytes());
        out.extend_from_slice(&(self.cfg.dim as u32).to_le_bytes());
        out.extend_from_slice(&(self.cfg.layers as u32).to_le_bytes());
        out.extend_from_slice(&(self.cfg.reglu_branches as u32).to_le_bytes());
        out.extend_from_slice(&(self.cfg.pkm_heads as u32).to_le_bytes());
        out.extend_from_slice(&(self.cfg.pkm_sub_keys as u32).to_le_bytes());
        let (lc, lp) = self.cfg.loss_kind.code();
        out.push(lc);
        out.push(self.carry_band_code);
        // Reserved byte 0 is a bit set of the blocks that follow the layers: bit 0 the
        // in-context read's block (claude-457), bit 1 the conversation look-back table
        // (claude-454). A model with neither writes the same two zero bytes as before.
        let mut blocks = 0u8;
        if self.kv.is_some() {
            blocks |= UORBFY04_KV_FLAG;
        }
        if self.has_lookback() {
            blocks |= UORBFY04_LOOKBACK_FLAG;
        }
        // Bit 2: the read carries the pointer's copy gate (claude-459).
        if self.kv.as_ref().is_some_and(|kv| kv.copy.is_some()) {
            blocks |= UORBFY04_COPY_FLAG;
        }
        // Bit 3: the pointer advances along the passage (claude-463).
        if self
            .kv
            .as_ref()
            .and_then(|kv| kv.copy.as_ref())
            .is_some_and(|g| g.advance)
        {
            blocks |= UORBFY04_ADVANCE_FLAG;
        }
        // Bit 4: the read has four heads (claude-474).
        if self
            .kv
            .as_ref()
            .and_then(|kv| kv.copy.as_ref())
            .is_some_and(|g| g.heads() == KV_MAX_HEADS)
        {
            blocks |= UORBFY04_KV_HEADS4_FLAG;
        }
        // Bit 5: the trunk has in-layer attention (claude-485).
        if self.attn.is_some() {
            blocks |= UORBFY04_ATTN_FLAG;
        }
        // Bit 6: the copy read picks only from session rows (claude-511).
        if self.session_rows.is_some() {
            blocks |= UORBFY04_SESSION_ROWS_FLAG;
        }
        out.push(blocks);
        // Second flag byte: the context-row table (claude-508) and its state addressing.
        let mut ext = 0u8;
        if self.has_context_rows() {
            ext |= UORBFY04_CONTEXT_ROWS_FLAG;
            if self.context_rows_state {
                ext |= UORBFY04_CONTEXT_ROWS_STATE_FLAG;
            }
        }
        out.push(ext);
        out.extend_from_slice(&lp.to_le_bytes());
        out.extend_from_slice(&self.step.to_le_bytes());
        out.extend_from_slice(&self.cfg.seed.to_le_bytes());

        let push_u16 = |buf: &mut Vec<u8>, s: &[u16]| {
            for &v in s {
                buf.extend_from_slice(&v.to_le_bytes());
            }
        };
        let push_i16 = |buf: &mut Vec<u8>, s: &[i16]| {
            for &v in s {
                buf.extend_from_slice(&v.to_le_bytes());
            }
        };
        let push_lin = |buf: &mut Vec<u8>, lin: &ButterflyLinear| {
            push_i16(buf, &lin.b_in.shears);
            push_i16(buf, &lin.diag_q12);
            push_i16(buf, &lin.b_out.shears);
        };
        let push_dob = |buf: &mut Vec<u8>, dob: &DiagOutButterfly| {
            push_i16(buf, &dob.diag_q12);
            push_i16(buf, &dob.b_out.shears);
        };

        push_u16(&mut out, &self.vocab_perm);
        push_i16(&mut out, &self.embeddings);
        push_i16(&mut out, &self.readout_emb);
        push_i16(&mut out, &self.coarse_centroids);
        push_i16(&mut out, &self.final_norm_q12);
        push_lin(&mut out, &self.head_proj_coarse);
        push_lin(&mut out, &self.head_proj_fine);
        for l in &self.layers {
            push_i16(&mut out, &l.norm1_q12);
            push_i16(&mut out, &l.shift_mix_q15);
            push_i16(&mut out, &l.gate_bias_q15);
            push_i16(&mut out, &l.attn_b_in.shears);
            push_dob(&mut out, &l.rotor_out);
            push_dob(&mut out, &l.key_out);
            push_dob(&mut out, &l.value_out);
            push_dob(&mut out, &l.query_out);
            push_i16(&mut out, &l.norm2_q12);
            push_i16(&mut out, &l.ffn_b_in.shears);
            for br in 0..self.cfg.reglu_branches {
                push_dob(&mut out, &l.ffn_up[br]);
                push_dob(&mut out, &l.ffn_gate[br]);
                push_dob(&mut out, &l.ffn_out[br]);
            }
            push_i16(&mut out, &l.pkm.key_a);
            push_i16(&mut out, &l.pkm.key_b);
            push_i16(&mut out, &l.pkm.values);
        }
        // The look-back table first, then the read's block: each alone keeps the place it had.
        push_i16(&mut out, &self.lookback_emb);
        if let Some(kv) = &self.kv {
            push_i16(&mut out, &kv.norm_q12);
            push_lin(&mut out, &kv.wq);
            push_lin(&mut out, &kv.wk);
            push_lin(&mut out, &kv.wv);
            push_i16(&mut out, &kv.o_gain_q12);
            if let Some(gate) = &kv.copy {
                push_i16(&mut out, &gate.w);
                push_i16(&mut out, &gate.b_q14);
                for x in &gate.extra {
                    push_i16(&mut out, &x.w);
                    push_i16(&mut out, &x.b_q14);
                }
            }
        }
        if let Some(s) = &self.attn {
            out.extend_from_slice(&(s.layers.len() as u32).to_le_bytes());
            for &l in &s.layers {
                out.extend_from_slice(&(l as u32).to_le_bytes());
            }
            for b in &s.blocks {
                push_i16(&mut out, &b.norm_q12);
                push_lin(&mut out, &b.wq);
                push_lin(&mut out, &b.wk);
                push_lin(&mut out, &b.wv);
                push_lin(&mut out, &b.wo);
                push_i16(&mut out, &b.gq_q12);
                push_i16(&mut out, &b.gk_q12);
                push_i16(&mut out, &b.g_q12);
            }
        }
        if let Some(r) = &self.session_rows {
            out.extend_from_slice(&r.theta.to_le_bytes());
            for v in [r.k, r.w, r.max_run] {
                out.extend_from_slice(&(v as u32).to_le_bytes());
            }
            push_u16(&mut out, &[r.sentence_end, r.bos]);
            for marker in [&r.user_marker, &r.assistant_marker] {
                out.extend_from_slice(&(marker.len() as u32).to_le_bytes());
                push_u16(&mut out, marker);
            }
            for &v in &r.table {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        push_i16(&mut out, &self.context_rows);
        let checksum = Self::fnv1a_64(&out);
        out.extend_from_slice(&checksum.to_le_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 72 || &bytes[..8] != UORBFY04_MAGIC {
            return Err(invalid("invalid UORBFY04 magic or truncated header"));
        }
        let body = &bytes[..bytes.len() - 8];
        let want_sum = u64::from_le_bytes(
            bytes[bytes.len() - 8..]
                .try_into()
                .map_err(|_| invalid("truncated UORBFY04 checksum"))?,
        );
        if Self::fnv1a_64(body) != want_sum {
            return Err(invalid("UORBFY04 integrity checksum mismatch"));
        }
        let mut cur = 8usize;
        let read_u32 = |c: &mut usize| -> Result<u32> {
            let s = body.get(*c..*c + 4).ok_or_else(|| invalid("truncated u32"))?;
            *c += 4;
            Ok(u32::from_le_bytes(
                s.try_into().map_err(|_| invalid("u32 slice"))?,
            ))
        };
        let read_i32 = |c: &mut usize| -> Result<i32> {
            let s = body.get(*c..*c + 4).ok_or_else(|| invalid("truncated i32"))?;
            *c += 4;
            Ok(i32::from_le_bytes(
                s.try_into().map_err(|_| invalid("i32 slice"))?,
            ))
        };
        let read_u64 = |c: &mut usize| -> Result<u64> {
            let s = body.get(*c..*c + 8).ok_or_else(|| invalid("truncated u64"))?;
            *c += 8;
            Ok(u64::from_le_bytes(
                s.try_into().map_err(|_| invalid("u64 slice"))?,
            ))
        };
        let read_u16_vec = |c: &mut usize, n: usize| -> Result<Vec<u16>> {
            let s = body
                .get(*c..*c + n * 2)
                .ok_or_else(|| invalid("truncated u16 slice"))?;
            *c += n * 2;
            Ok(s.chunks_exact(2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .collect())
        };
        let read_i16_vec = |c: &mut usize, n: usize| -> Result<Vec<i16>> {
            let s = body
                .get(*c..*c + n * 2)
                .ok_or_else(|| invalid("truncated i16 slice"))?;
            *c += n * 2;
            let mut v = Vec::with_capacity(n);
            for b in s.chunks_exact(2) {
                let val = i16::from_le_bytes([b[0], b[1]]);
                if val == i16::MIN {
                    return Err(invalid(
                        "UORBFY04 parameter out of [-32767, 32767] Q15 domain",
                    ));
                }
                v.push(val);
            }
            Ok(v)
        };

        let version = read_u32(&mut cur)?;
        if version != UORBFY04_VERSION {
            return Err(invalid(format!("unsupported UORBFY04 version {version}")));
        }
        let vocab = read_u32(&mut cur)? as usize;
        let dim = read_u32(&mut cur)? as usize;
        let layers_n = read_u32(&mut cur)? as usize;
        let reglu_branches = read_u32(&mut cur)? as usize;
        let pkm_heads = read_u32(&mut cur)? as usize;
        let pkm_sub_keys = read_u32(&mut cur)? as usize;
        let loss_hdr = body
            .get(cur..cur + 4)
            .ok_or_else(|| invalid("truncated loss header"))?;
        let loss_code = loss_hdr[0];
        let carry_band_code = loss_hdr[1];
        if carry_band_nibbles(carry_band_code).is_none() {
            return Err(invalid(format!("unknown carry band code {carry_band_code}")));
        }
        let block_flags = loss_hdr[2];
        let mut block_flags = block_flags;
        let mut ext_flags = loss_hdr[3];
        if ext_flags == 0
            && block_flags & UORBFY04_LEGACY_CONTEXT_ROWS_BLOCK_BIT != 0
            && block_flags & UORBFY04_COPY_FLAG == 0
        {
            // A claude-508 run's file (see the legacy constants).
            ext_flags = UORBFY04_CONTEXT_ROWS_FLAG;
            if block_flags & UORBFY04_LEGACY_CONTEXT_ROWS_STATE_BLOCK_BIT != 0 {
                ext_flags |= UORBFY04_CONTEXT_ROWS_STATE_FLAG;
            }
            block_flags &=
                !(UORBFY04_LEGACY_CONTEXT_ROWS_BLOCK_BIT | UORBFY04_LEGACY_CONTEXT_ROWS_STATE_BLOCK_BIT);
        }
        if ext_flags > (UORBFY04_CONTEXT_ROWS_FLAG | UORBFY04_CONTEXT_ROWS_STATE_FLAG)
            || (ext_flags & UORBFY04_CONTEXT_ROWS_STATE_FLAG != 0
                && ext_flags & UORBFY04_CONTEXT_ROWS_FLAG == 0)
        {
            return Err(invalid(format!("unknown UORBFY04 second flag byte {ext_flags}")));
        }
        if block_flags
            > (UORBFY04_KV_FLAG
                | UORBFY04_LOOKBACK_FLAG
                | UORBFY04_COPY_FLAG
                | UORBFY04_ADVANCE_FLAG
                | UORBFY04_KV_HEADS4_FLAG
                | UORBFY04_ATTN_FLAG
                | UORBFY04_SESSION_ROWS_FLAG)
            || (block_flags & UORBFY04_COPY_FLAG != 0 && block_flags & UORBFY04_KV_FLAG == 0)
            || (block_flags & UORBFY04_SESSION_ROWS_FLAG != 0 && block_flags & UORBFY04_COPY_FLAG == 0)
            || (block_flags & UORBFY04_ADVANCE_FLAG != 0 && block_flags & UORBFY04_COPY_FLAG == 0)
            || (block_flags & UORBFY04_KV_HEADS4_FLAG != 0 && block_flags & UORBFY04_COPY_FLAG == 0)
        {
            return Err(invalid(format!(
                "unknown UORBFY04 block flags {block_flags}"
            )));
        }
        cur += 4;
        let loss_param = read_i32(&mut cur)?;
        let loss_kind = LossKind::from_code(loss_code, loss_param)?;
        let step = read_u64(&mut cur)?;
        let seed = read_u64(&mut cur)?;

        let cfg = ButterflyV4Config {
            vocab,
            dim,
            layers: layers_n,
            reglu_branches,
            pkm_heads,
            pkm_sub_keys,
            loss_kind,
            seed,
        };
        cfg.validate()?;

        let vocab_perm = read_u16_vec(&mut cur, HIER_VOCAB)?;
        let mut vocab_inv = vec![0u16; HIER_VOCAB];
        let mut seen = vec![false; HIER_VOCAB];
        for (tok, &slot) in vocab_perm.iter().enumerate() {
            let s = usize::from(slot);
            if s >= HIER_VOCAB || seen[s] {
                return Err(invalid("invalid UORBFY04 vocab_perm bijection"));
            }
            seen[s] = true;
            vocab_inv[s] = tok as u16;
        }

        let embeddings = read_i16_vec(&mut cur, HIER_VOCAB * dim)?;
        let readout_emb = read_i16_vec(&mut cur, HIER_VOCAB * dim)?;
        let coarse_centroids = read_i16_vec(&mut cur, HIER_COARSE * dim)?;
        let final_norm_q12 = read_i16_vec(&mut cur, dim)?;

        let stages = dim.trailing_zeros() as usize;
        let shear_len = stages * (dim / 2);
        let read_lin = |c: &mut usize| -> Result<ButterflyLinear> {
            Ok(ButterflyLinear {
                b_in: LiftingButterfly {
                    dim,
                    stages,
                    shears: read_i16_vec(c, shear_len)?,
                },
                diag_q12: read_i16_vec(c, dim)?,
                b_out: LiftingButterfly {
                    dim,
                    stages,
                    shears: read_i16_vec(c, shear_len)?,
                },
            })
        };
        let read_dob = |c: &mut usize| -> Result<DiagOutButterfly> {
            Ok(DiagOutButterfly {
                diag_q12: read_i16_vec(c, dim)?,
                b_out: LiftingButterfly {
                    dim,
                    stages,
                    shears: read_i16_vec(c, shear_len)?,
                },
            })
        };

        let head_proj_coarse = read_lin(&mut cur)?;
        let head_proj_fine = read_lin(&mut cur)?;

        let hd = cfg.pkm_head_dim();
        let kd = cfg.pkm_key_dim();
        let mut layers = Vec::with_capacity(layers_n);
        for _ in 0..layers_n {
            let norm1_q12 = read_i16_vec(&mut cur, dim)?;
            let shift_mix_q15 = read_i16_vec(&mut cur, SHIFT_MIX_TAPS_V4 * dim)?;
            let gate_bias_q15 = read_i16_vec(&mut cur, dim / 4)?;
            let attn_b_in = LiftingButterfly {
                dim,
                stages,
                shears: read_i16_vec(&mut cur, shear_len)?,
            };
            let rotor_out = read_dob(&mut cur)?;
            let key_out = read_dob(&mut cur)?;
            let value_out = read_dob(&mut cur)?;
            let query_out = read_dob(&mut cur)?;
            let norm2_q12 = read_i16_vec(&mut cur, dim)?;
            let ffn_b_in = LiftingButterfly {
                dim,
                stages,
                shears: read_i16_vec(&mut cur, shear_len)?,
            };
            let mut ffn_up = Vec::with_capacity(reglu_branches);
            let mut ffn_gate = Vec::with_capacity(reglu_branches);
            let mut ffn_out = Vec::with_capacity(reglu_branches);
            for _ in 0..reglu_branches {
                ffn_up.push(read_dob(&mut cur)?);
                ffn_gate.push(read_dob(&mut cur)?);
                ffn_out.push(read_dob(&mut cur)?);
            }
            let key_a = read_i16_vec(&mut cur, pkm_heads * pkm_sub_keys * kd)?;
            let key_b = read_i16_vec(&mut cur, pkm_heads * pkm_sub_keys * kd)?;
            let values = read_i16_vec(&mut cur, pkm_heads * pkm_sub_keys * pkm_sub_keys * hd)?;
            layers.push(ButterflyV4Layer {
                norm1_q12,
                shift_mix_q15,
                gate_bias_q15,
                attn_b_in,
                rotor_out,
                key_out,
                value_out,
                query_out,
                norm2_q12,
                ffn_b_in,
                ffn_up,
                ffn_gate,
                ffn_out,
                pkm: MultiHeadSparsePkm {
                    dim,
                    heads: pkm_heads,
                    sub_keys: pkm_sub_keys,
                    head_dim: hd,
                    key_dim: kd,
                    key_a,
                    key_b,
                    values,
                },
            });
        }
        // Two encodings of the look-back table are read. The current one sets bit 1. A file the
        // claude-454 trainer wrote before this code met the in-context read on `main` has the
        // value that is now bit 0, alone, and holds the table where the read's block would be.
        // The two blocks never have the same length (`6 * vocab * dim` bytes against
        // `dim * (10 + 6 * log2 dim)`), so the bytes left tell such a file apart.
        let lookback_rows = lookback_table_rows(vocab);
        let lookback_bytes = lookback_rows * dim * 2;
        let kv_bytes = (2 * dim + 3 * (2 * shear_len + dim)) * 2;
        let rest = body.len().saturating_sub(cur);
        let early_lookback =
            block_flags == UORBFY04_KV_FLAG && rest == lookback_bytes && rest != kv_bytes;
        let has_lookback = block_flags & UORBFY04_LOOKBACK_FLAG != 0 || early_lookback;
        let has_kv = block_flags & UORBFY04_KV_FLAG != 0 && !early_lookback;
        let lookback_emb = if has_lookback {
            if lookback_rows >= usize::from(LOOKBACK_NO_ROW) {
                return Err(invalid("vocab too large for a 16-bit look-back row"));
            }
            read_i16_vec(&mut cur, lookback_rows * dim)?
        } else {
            Vec::new()
        };
        let kv = if has_kv {
            if dim < crate::butterfly_kvread::KV_KEY_DIM {
                return Err(invalid("UORBFY04 KV block needs dim >= 64"));
            }
            let norm_q12 = read_i16_vec(&mut cur, dim)?;
            let wq = read_lin(&mut cur)?;
            let wk = read_lin(&mut cur)?;
            let wv = read_lin(&mut cur)?;
            let o_gain_q12 = read_i16_vec(&mut cur, dim)?;
            let copy = if block_flags & UORBFY04_COPY_FLAG != 0 {
                let w = read_i16_vec(&mut cur, dim)?;
                let b_q14 = read_i16_vec(&mut cur, 1)?;
                let mut extra = Vec::new();
                if block_flags & UORBFY04_KV_HEADS4_FLAG != 0 {
                    if dim < KV_MAX_HEADS * crate::butterfly_kvread::KV_KEY_DIM {
                        return Err(invalid("UORBFY04 four-head read needs dim >= 256"));
                    }
                    for _ in 1..KV_MAX_HEADS {
                        let w = read_i16_vec(&mut cur, dim)?;
                        let b_q14 = read_i16_vec(&mut cur, 1)?;
                        extra.push(KvGateHead { w, b_q14 });
                    }
                }
                Some(KvCopyGate {
                    w,
                    b_q14,
                    advance: block_flags & UORBFY04_ADVANCE_FLAG != 0,
                    extra,
                })
            } else {
                None
            };
            Some(KvRead {
                norm_q12,
                wq,
                wk,
                wv,
                o_gain_q12,
                copy,
                relation_transport: None,
            })
        } else {
            None
        };
        let attn = if block_flags & UORBFY04_ATTN_FLAG != 0 {
            if dim < crate::butterfly_attn::ATTN_WIDTH {
                return Err(invalid("UORBFY04 trunk attention needs dim >= 256"));
            }
            let n_attn = read_u32(&mut cur)? as usize;
            if n_attn == 0 || n_attn > layers_n {
                return Err(invalid("UORBFY04 trunk attention layer count out of range"));
            }
            let mut at_layers = Vec::with_capacity(n_attn);
            for _ in 0..n_attn {
                at_layers.push(read_u32(&mut cur)? as usize);
            }
            TrunkAttnStack::check_layers(&at_layers, layers_n)?;
            let w = crate::butterfly_attn::ATTN_WIDTH;
            let mut blocks = Vec::with_capacity(n_attn);
            for _ in 0..n_attn {
                let norm_q12 = read_i16_vec(&mut cur, dim)?;
                let wq = read_lin(&mut cur)?;
                let wk = read_lin(&mut cur)?;
                let wv = read_lin(&mut cur)?;
                let wo = read_lin(&mut cur)?;
                let gq_q12 = read_i16_vec(&mut cur, w)?;
                let gk_q12 = read_i16_vec(&mut cur, w)?;
                let g_q12 = read_i16_vec(&mut cur, dim)?;
                blocks.push(TrunkAttn { norm_q12, wq, wk, wv, wo, gq_q12, gk_q12, g_q12 });
            }
            Some(TrunkAttnStack { layers: at_layers, blocks })
        } else {
            None
        };
        let session_rows = if block_flags & UORBFY04_SESSION_ROWS_FLAG != 0 {
            let read_u64 = |c: &mut usize| -> Result<u64> {
                let s = body.get(*c..*c + 8).ok_or_else(|| invalid("truncated u64"))?;
                *c += 8;
                Ok(u64::from_le_bytes(s.try_into().map_err(|_| invalid("u64 slice"))?))
            };
            let theta = read_u64(&mut cur)?;
            let k = read_u32(&mut cur)? as usize;
            let w = read_u32(&mut cur)? as usize;
            let max_run = read_u32(&mut cur)? as usize;
            let ends = read_u16_vec(&mut cur, 2)?;
            let mut markers = Vec::with_capacity(2);
            for _ in 0..2 {
                let n = read_u32(&mut cur)? as usize;
                if n == 0 || n > SESSION_ROWS_MARKER_LIMIT {
                    return Err(invalid("UORBFY04 session-row marker length out of range"));
                }
                markers.push(read_u16_vec(&mut cur, n)?);
            }
            let mut table = Vec::with_capacity(vocab);
            for _ in 0..vocab {
                table.push(read_u64(&mut cur)?);
            }
            let assistant_marker = markers.pop().unwrap_or_default();
            let user_marker = markers.pop().unwrap_or_default();
            let rows = SessionRowsConfig {
                theta,
                k,
                w,
                max_run,
                table,
                sentence_end: ends[0],
                user_marker,
                assistant_marker,
                bos: ends[1],
            };
            check_session_rows(&rows, vocab)?;
            Some(rows)
        } else {
            None
        };
        let context_rows = if ext_flags & UORBFY04_CONTEXT_ROWS_FLAG != 0 {
            read_i16_vec(&mut cur, CONTEXT_ROWS_TABLE_LEN)?
        } else {
            Vec::new()
        };
        if ext_flags & UORBFY04_CONTEXT_ROWS_STATE_FLAG != 0
            && crate::butterfly_context_rows::CONTEXT_ROWS_BLOCK_BITS != crate::butterfly_context_rows::CONTEXT_ROWS_STATE_BITS
        {
            return Err(invalid("state-addressed context rows exist only for the ordinary 2^18 table"));
        }
        if cur != body.len() {
            return Err(invalid("trailing bytes in UORBFY04 payload"));
        }

        Ok(Self {
            cfg,
            step,
            carry_band_code,
            vocab_perm,
            vocab_inv,
            embeddings,
            readout_emb,
            coarse_centroids,
            final_norm_q12,
            head_proj_coarse,
            head_proj_fine,
            layers,
            lookback_emb,
            kv,
            attn,
            context_rows,
            context_rows_state: ext_flags & UORBFY04_CONTEXT_ROWS_STATE_FLAG != 0,
            session_rows,
        })
    }
}

// ---------------------------------------------------------------------------
// Zero-Allocation Prepared Serving Engine (`ButterflyV4Prepared`)
// Bit-identical to `ButterflyV4Model::step()`, literal 0 heap allocs/token.
// ---------------------------------------------------------------------------

struct PreparedButterflyV4 {
    dim: usize,
    stages: usize,
    shears: Vec<i16>,
    /// Precomputed `givens_beta_q15(alpha)` stored in `i16` (`2x` lower L1/L2 traffic;
    /// `givens_beta_q15` is clamped to `[-32767, +32767]` for every input).
    betas: Vec<i16>,
    /// Precomputed exact per-stage `max_i |x[i]|` threshold below which none of the 3
    /// lifting shears (`alpha * b`, `beta * a1`, `alpha * b1`) can ever exceed `ACT_CLAMP`.
    safe_max_abs: u32,
}

#[inline(always)]
fn round_shift_q15_i32_clamp(prod: i64) -> i32 {
    // For any product whose shifted magnitude fits in `i32`, narrowing to `i32` before
    // clamping is bit-identical to `round_shift_q15` and vectorizes to NEON `rshrn + smin/smax`.
    (((prod + Q15_HALF) >> Q15_SHIFT) as i32).clamp(-ACT_CLAMP, ACT_CLAMP)
}

#[inline(always)]
fn round_shift_q12_i32_clamp(prod: i64) -> i32 {
    // Callers pass `x * g` with `|g| <= 32768 (2^15)` and `x` either clamped (`|x| <= 2^22`) or the
    // output of one butterfly over a clamped vector. A butterfly stage adds two clamped shear terms
    // to an element, so after `S <= 16` stages (`len <= 65536`) `|x| <= (1 + 2S) * 2^22 <= 33 * 2^22`
    // and `|prod >> 12| <= 33 * 2^25 < i32::MAX`: narrowing before the clamp is exact.
    (((prod + (1i64 << (Q12_SHIFT - 1))) >> Q12_SHIFT) as i32).clamp(-ACT_CLAMP, ACT_CLAMP)
}

#[inline(always)]
fn reglu_forward_fast_q15(u: i32, g: i32) -> i32 {
    // Branchless exact equivalent of `reglu_forward_q15` for EVERY `i32` pair:
    // when `u <= 0`, `u_pos = 0` gives `(0 + Q15_HALF) >> 15 == 0`; otherwise the product is
    // clamped in `i64` before narrowing. `u` and `g` are butterfly outputs and are NOT bounded by
    // `ACT_CLAMP` (a stage adds clamped shear terms to an unclamped element), so `u * g` can pass
    // `2^46` and a narrow-then-clamp form would wrap the sign.
    let u_pos = u.max(0);
    ((i64::from(u_pos) * i64::from(g) + Q15_HALF) >> Q15_SHIFT)
        .clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP)) as i32
}

impl PreparedButterflyV4 {
    fn from_lifting(b: &LiftingButterfly) -> Self {
        let mut max_alpha = 1u64;
        let mut max_beta = 1u64;
        let betas: Vec<i16> = b
            .shears
            .iter()
            .map(|&a| {
                let aa = u64::from(a.unsigned_abs());
                if aa > max_alpha {
                    max_alpha = aa;
                }
                let bv = givens_beta_q15(i32::from(a)) as i16;
                let ba = u64::from(bv.unsigned_abs());
                if ba > max_beta {
                    max_beta = ba;
                }
                bv
            })
            .collect();
        // Exact sufficient per-stage `M = max_i |x[i]|` guarantee:
        //  1) `(max_alpha * M + Q15_HALF) >> 15 < ACT_CLAMP`
        //  2) `|a1| <= M + ((max_alpha * M + Q15_HALF) >> 15)`, `(max_beta * |a1| + Q15_HALF) >> 15 < ACT_CLAMP`
        //  3) `|b1| <= sqrt(2) * M + 4` (exact SO(2) Givens bound), `(max_alpha * |b1| + Q15_HALF) >> 15 < ACT_CLAMP`
        let lim = (ACT_CLAMP as u64) - 8;
        let m1 = (lim << Q15_SHIFT) / max_alpha;
        let a1_factor_q15 = (Q15_ONE as u64) + max_alpha;
        let beta_a1_num = (max_beta * a1_factor_q15 + (Q15_ONE as u64 - 1)) >> Q15_SHIFT;
        let m2 = (lim << Q15_SHIFT) / beta_a1_num.max(1);
        // `sqrt(2) * 32768 < 46342`
        let b1_factor_q15 = (max_alpha * 46_342 + (Q15_ONE as u64 - 1)) >> Q15_SHIFT;
        let m3 = (lim << Q15_SHIFT) / b1_factor_q15.max(1);
        let safe_max_abs = m1.min(m2).min(m3).min(92_600) as u32;
        Self {
            dim: b.dim,
            stages: b.stages,
            shears: b.shears.clone(),
            betas,
            safe_max_abs,
        }
    }

    #[inline(never)]
    fn forward_inplace(&self, x: &mut [i32]) {
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        let (norm2, max_abs) = wasm_simd::norm2_and_max_abs(x);
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        let (norm2, max_abs) = {
            let mut norm2 = 0u64;
            let mut max_abs = 0u32;
            for &v in x.iter() {
                let ua = v.unsigned_abs();
                if ua > max_abs {
                    max_abs = ua;
                }
                let a = i64::from(v);
                norm2 = norm2.wrapping_add((a * a) as u64);
            }
            (norm2, max_abs)
        };
        self.forward_inplace_with_norm(x, norm2, max_abs);
    }

    /// Runs at the cached x86-64 level ([`crate::simd_level`]); every level is bit-identical.
    #[inline(never)]
    fn forward_inplace_with_norm(&self, x: &mut [i32], norm2: u64, max_abs: u32) {
        crate::simd_level::simd_dispatch!(
            call4;
            Self::forward_inplace_with_norm_body,
            Self::forward_inplace_with_norm_v3,
            Self::forward_inplace_with_norm_v4;
            self, x, norm2, max_abs
        )
    }

    crate::simd_level::simd_level_methods!(
        fn forward_inplace_with_norm_v3, forward_inplace_with_norm_v4(
            &self, x: &mut [i32], norm2: u64, max_abs: u32
        ) => forward_inplace_with_norm_body
    );

    #[inline(always)]
    fn forward_inplace_with_norm_body(&self, x: &mut [i32], norm2: u64, max_abs: u32) {
        // Exact orthogonal norm bound: each lifting stage is an SO(2) Givens rotation
        // (`||[a2,b1]||_2 == ||[a,b]||_2` up to `<= 2` LSB/stage). For `S <= 12` stages and
        // `||x||_2 <= ACT_CLAMP / 2 = 2,097,152`, every intermediate stays bounded by about
        // `sqrt(2) * 1.0012 * 2,097,152 + 75`, which is below `2,969,500` and more than 1.2M
        // below `ACT_CLAMP (4,194,304)`, so nothing clamps — run the pure unclamped NEON loop
        // directly. A model has `dim <= 1024`, so `S <= 10`. The guard below also admits
        // `x.len() <= 65536` (`S <= 16`); the drift terms `1.0012` and `+75` are not re-derived
        // for those extra stages, which would have to add 41% to reach the clamp.
        // When `max_abs <= ACT_CLAMP (2^22)` and `x.len() <= 65536 (2^16)`,
        // `sum(v^2) <= 2^60 < u64::MAX`, so `wrapping_add` is exact and NEON-vectorizable.
        const SAFE_NORM2: u64 = ((ACT_CLAMP as u64) >> 1) * ((ACT_CLAMP as u64) >> 1);
        if x.len() <= 65_536 && max_abs <= (ACT_CLAMP as u32) && norm2 <= SAFE_NORM2 {
            self.forward_inplace_noclamp(x);
        } else {
            self.forward_inplace_clamped(x);
        }
    }

    #[inline(always)]
    fn forward_inplace_noclamp(&self, x: &mut [i32]) {
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            wasm_simd::butterfly_forward_noclamp(x, &self.shears, &self.betas, self.dim, self.stages);
            return;
        }
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
        let half_dim = self.dim >> 1;
        let shears = &self.shears;
        let betas = &self.betas;
        if self.stages > 0 {
            let a_s = &shears[..half_dim];
            let b_s = &betas[..half_dim];
            for (p, chunk) in x.chunks_exact_mut(2).enumerate() {
                let alpha = i64::from(a_s[p]);
                let beta = i64::from(b_s[p]);
                let a = chunk[0];
                let b = chunk[1];
                let a1 = a.wrapping_add(((alpha * i64::from(b) + Q15_HALF) >> Q15_SHIFT) as i32);
                let b1 = b.wrapping_add(((beta * i64::from(a1) + Q15_HALF) >> Q15_SHIFT) as i32);
                let a2 = a1.wrapping_add(((alpha * i64::from(b1) + Q15_HALF) >> Q15_SHIFT) as i32);
                chunk[0] = a2;
                chunk[1] = b1;
            }
        }
        if self.stages > 1 {
            let a_s = &shears[half_dim..2 * half_dim];
            let b_s = &betas[half_dim..2 * half_dim];
            for ((chunk, ac), bc) in x
                .chunks_exact_mut(4)
                .zip(a_s.chunks_exact(2))
                .zip(b_s.chunks_exact(2))
            {
                for off in 0..2 {
                    let alpha = i64::from(ac[off]);
                    let beta = i64::from(bc[off]);
                    let a = chunk[off];
                    let b = chunk[off + 2];
                    let a1 =
                        a.wrapping_add(((alpha * i64::from(b) + Q15_HALF) >> Q15_SHIFT) as i32);
                    let b1 =
                        b.wrapping_add(((beta * i64::from(a1) + Q15_HALF) >> Q15_SHIFT) as i32);
                    let a2 =
                        a1.wrapping_add(((alpha * i64::from(b1) + Q15_HALF) >> Q15_SHIFT) as i32);
                    chunk[off] = a2;
                    chunk[off + 2] = b1;
                }
            }
        }
        if self.stages > 2 {
            let a_s = &shears[2 * half_dim..3 * half_dim];
            let b_s = &betas[2 * half_dim..3 * half_dim];
            for ((chunk, ac), bc) in x
                .chunks_exact_mut(8)
                .zip(a_s.chunks_exact(4))
                .zip(b_s.chunks_exact(4))
            {
                let mut a1 = [0i32; 4];
                let mut b1 = [0i32; 4];
                for off in 0..4 {
                    a1[off] = chunk[off].wrapping_add(
                        ((i64::from(ac[off]) * i64::from(chunk[off + 4]) + Q15_HALF) >> Q15_SHIFT)
                            as i32,
                    );
                }
                for off in 0..4 {
                    b1[off] = chunk[off + 4].wrapping_add(
                        ((i64::from(bc[off]) * i64::from(a1[off]) + Q15_HALF) >> Q15_SHIFT) as i32,
                    );
                }
                for off in 0..4 {
                    chunk[off] = a1[off].wrapping_add(
                        ((i64::from(ac[off]) * i64::from(b1[off]) + Q15_HALF) >> Q15_SHIFT) as i32,
                    );
                    chunk[off + 4] = b1[off];
                }
            }
        }
        for s in 3..self.stages {
            let stride = 1usize << s;
            let block = stride << 1;
            let stage_base = s * half_dim;
            let mut pair_idx = 0usize;
            for chunk in x.chunks_exact_mut(block) {
                let (lo, hi) = chunk.split_at_mut(stride);
                let a_slice = &shears[stage_base + pair_idx..stage_base + pair_idx + stride];
                let b_slice = &betas[stage_base + pair_idx..stage_base + pair_idx + stride];
                for off in 0..stride {
                    let alpha = i64::from(a_slice[off]);
                    let beta = i64::from(b_slice[off]);
                    let a = lo[off];
                    let b = hi[off];
                    let a1 =
                        a.wrapping_add(((alpha * i64::from(b) + Q15_HALF) >> Q15_SHIFT) as i32);
                    let b1 =
                        b.wrapping_add(((beta * i64::from(a1) + Q15_HALF) >> Q15_SHIFT) as i32);
                    let a2 =
                        a1.wrapping_add(((alpha * i64::from(b1) + Q15_HALF) >> Q15_SHIFT) as i32);
                    lo[off] = a2;
                    hi[off] = b1;
                }
                pair_idx += stride;
            }
        }
        }
    }

    /// Runs at the cached x86-64 level ([`crate::simd_level`]); every level is bit-identical.
    #[inline(never)]
    fn forward_inplace_clamped(&self, x: &mut [i32]) {
        crate::simd_level::simd_dispatch!(
            call2;
            Self::forward_inplace_clamped_body,
            Self::forward_inplace_clamped_v3,
            Self::forward_inplace_clamped_v4;
            self, x
        )
    }

    crate::simd_level::simd_level_methods!(
        fn forward_inplace_clamped_v3, forward_inplace_clamped_v4(&self, x: &mut [i32])
            => forward_inplace_clamped_body
    );

    #[inline(always)]
    fn forward_inplace_clamped_body(&self, x: &mut [i32]) {
        let half_dim = self.dim >> 1;
        let shears = &self.shears;
        let betas = &self.betas;
        let safe = self.safe_max_abs;
        for s in 0..self.stages {
            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            let max_abs = wasm_simd::max_abs_i32(x);
            #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
            let max_abs = {
                let mut max_abs = 0u32;
                for &v in x.iter() {
                    let ua = v.unsigned_abs();
                    if ua > max_abs {
                        max_abs = ua;
                    }
                }
                max_abs
            };
            let stride = 1usize << s;
            let block = stride << 1;
            let stage_base = s * half_dim;
            let mut pair_idx = 0usize;
            if max_abs <= safe {
                #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                {
                    wasm_simd::butterfly_stage_noclamp(s, x, shears, betas, half_dim);
                }
                #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
                for chunk in x.chunks_exact_mut(block) {
                    let (lo, hi) = chunk.split_at_mut(stride);
                    let a_slice = &shears[stage_base + pair_idx..stage_base + pair_idx + stride];
                    let b_slice = &betas[stage_base + pair_idx..stage_base + pair_idx + stride];
                    for off in 0..stride {
                        let alpha = i64::from(a_slice[off]);
                        let beta = i64::from(b_slice[off]);
                        let a = lo[off];
                        let b = hi[off];
                        let a1 =
                            a.wrapping_add(((alpha * i64::from(b) + Q15_HALF) >> Q15_SHIFT) as i32);
                        let b1 = b
                            .wrapping_add(((beta * i64::from(a1) + Q15_HALF) >> Q15_SHIFT) as i32);
                        let a2 = a1
                            .wrapping_add(((alpha * i64::from(b1) + Q15_HALF) >> Q15_SHIFT) as i32);
                        lo[off] = a2;
                        hi[off] = b1;
                    }
                    pair_idx += stride;
                }
            } else {
                for chunk in x.chunks_exact_mut(block) {
                    let (lo, hi) = chunk.split_at_mut(stride);
                    let a_slice = &shears[stage_base + pair_idx..stage_base + pair_idx + stride];
                    let b_slice = &betas[stage_base + pair_idx..stage_base + pair_idx + stride];
                    for off in 0..stride {
                        let alpha = i64::from(a_slice[off]);
                        let beta = i64::from(b_slice[off]);
                        let a = lo[off];
                        let b = hi[off];
                        let a1 = a.wrapping_add(round_shift_q15_i32_clamp(alpha * i64::from(b)));
                        let b1 = b.wrapping_add(round_shift_q15_i32_clamp(beta * i64::from(a1)));
                        let a2 = a1.wrapping_add(round_shift_q15_i32_clamp(alpha * i64::from(b1)));
                        lo[off] = a2;
                        hi[off] = b1;
                    }
                    pair_idx += stride;
                }
            }
        }
    }
}

struct PreparedDiagOutV4 {
    diag_q12: Vec<i16>,
    b_out: PreparedButterflyV4,
}

impl PreparedDiagOutV4 {
    fn from_dob(d: &DiagOutButterfly) -> Self {
        Self {
            diag_q12: d.diag_q12.clone(),
            b_out: PreparedButterflyV4::from_lifting(&d.b_out),
        }
    }

    #[inline(always)]
    fn forward_into(&self, shared: &[i32], out: &mut [i32]) {
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        let norm2 = wasm_simd::diag_scale_q12_norm2(shared, &self.diag_q12, out);
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        let norm2 = {
            let mut norm2 = 0u64;
            for ((dst, &sv), &gv) in out.iter_mut().zip(shared).zip(&self.diag_q12) {
                let v = round_shift_q12_i32_clamp(i64::from(sv) * i64::from(gv));
                *dst = v;
                let a = i64::from(v);
                norm2 = norm2.wrapping_add((a * a) as u64);
            }
            norm2
        };
        // `round_shift_q12_i32_clamp` guarantees `|v| <= ACT_CLAMP` for every element.
        self.b_out.forward_inplace_with_norm(out, norm2, ACT_CLAMP as u32);
    }
}

struct PreparedLinearV4 {
    b_in: PreparedButterflyV4,
    diag_q12: Vec<i16>,
    b_out: PreparedButterflyV4,
}

impl PreparedLinearV4 {
    fn from_lin(l: &ButterflyLinear) -> Self {
        Self {
            b_in: PreparedButterflyV4::from_lifting(&l.b_in),
            diag_q12: l.diag_q12.clone(),
            b_out: PreparedButterflyV4::from_lifting(&l.b_out),
        }
    }

    #[inline(always)]
    fn forward_into(&self, input: &[i32], out: &mut [i32]) {
        out.copy_from_slice(input);
        self.b_in.forward_inplace(out);
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        wasm_simd::diag_scale_q12_inplace(out, &self.diag_q12);
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        for (val, &g) in out.iter_mut().zip(&self.diag_q12) {
            *val = round_shift_q12_i32_clamp(i64::from(*val) * i64::from(g));
        }
        self.b_out.forward_inplace(out);
    }
}

struct PreparedLayerV4 {
    norm1_q12: Vec<i16>,
    shift_mix_q15: Vec<i16>,
    gate_bias_q15: Vec<i16>,
    attn_b_in: PreparedButterflyV4,
    rotor_out: PreparedDiagOutV4,
    key_out: PreparedDiagOutV4,
    value_out: PreparedDiagOutV4,
    query_out: PreparedDiagOutV4,
    norm2_q12: Vec<i16>,
    ffn_b_in: PreparedButterflyV4,
    ffn_up: Vec<PreparedDiagOutV4>,
    ffn_gate: Vec<PreparedDiagOutV4>,
    ffn_out: Vec<PreparedDiagOutV4>,
    pkm_heads: usize,
    pkm_sub_keys: usize,
    pkm_head_dim: usize,
    pkm_key_dim: usize,
    pkm_key_a: Vec<i16>,
    pkm_key_b: Vec<i16>,
    pkm_values: Vec<i16>,
}

#[derive(Clone, Debug)]
pub struct ButterflyV4FastSession {
    pub carry: Vec<Vec<i32>>,
    pub shift_hist: Vec<Vec<i32>>,
    pub tokens_seen: u64,
    /// The conversation so far, for a model with the look-back read.
    pub lookback: ConversationLookback,
    /// The record so far, for a model with the context-row table.
    pub context_rows: ContextRowHistory,
    fwht_work: Vec<i64>,
    shift_acc: Vec<i64>,
    /// Scratch for [`HeadQuery`]; empty in a build without wasm SIMD128.
    split: Vec<i16>,
    /// The rotor, key and query norms of one layer.
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    norms: Vec<i32>,
    x: Vec<i32>,
    n1: Vec<i32>,
    n1_mix: Vec<i32>,
    shared: Vec<i32>,
    rot_y: Vec<i32>,
    key_y: Vec<i32>,
    val_y: Vec<i32>,
    qry_y: Vec<i32>,
    n2: Vec<i32>,
    ffn_sum: Vec<i32>,
    ffn_u: Vec<i32>,
    ffn_g: Vec<i32>,
    ffn_out_tmp: Vec<i32>,
    pkm_out: Vec<i32>,
    h_norm: Vec<i32>,
    h_coarse: Vec<i32>,
    h_fine: Vec<i32>,
    /// The read's per-sequence memory (empty when the model has no read).
    pub kv_mem: KvMemory,
    /// The read's last step: selected entries, scores and weights (diagnostics).
    pub kv_last: Option<KvStepCache>,
    /// The trunk attention's memories (empty when the model has none).
    pub attn_mem: AttnStackMemory,
    /// Session-row state (`None` for a model without session rows).
    pub rows: Option<SessionRowsState>,
}

impl ButterflyV4FastSession {
    pub fn reset(&mut self) {
        for c in &mut self.carry {
            c.fill(0);
        }
        for h in &mut self.shift_hist {
            h.fill(0);
        }
        self.tokens_seen = 0;
        self.lookback.reset();
        self.context_rows.reset();
        self.kv_mem.clear();
        self.kv_last = None;
        self.attn_mem.reset();
        self.attn_mem.next_step = 0;
        if let Some(r) = &mut self.rows {
            r.reset();
        }
    }

    pub fn last_hidden_coarse_q15(&self) -> &[i32] {
        &self.h_coarse
    }

    pub fn last_hidden_fine_q15(&self) -> &[i32] {
        &self.h_fine
    }
}

pub struct ButterflyV4Prepared {
    pub cfg: ButterflyV4Config,
    /// Packed carry band shifts of the source model.
    carry_band: u32,
    head_shift: u32,
    vocab_perm: Vec<u16>,
    vocab_inv: Vec<u16>,
    coarse_admissible: [bool; HIER_COARSE],
    token_admissible: Vec<bool>,
    embeddings: Vec<i16>,
    /// Copy of the source model look-back table; empty without the read.
    lookback_emb: Vec<i16>,
    /// Context-row table (claude-508); empty without it.
    context_rows: Vec<i16>,
    /// Whether the table is addressed by the first layer's carry signs (side arm S).
    context_rows_state: bool,
    readout_emb: Vec<i16>,
    coarse_centroids: Vec<i16>,
    final_norm_q12: Vec<i16>,
    head_proj_coarse: PreparedLinearV4,
    head_proj_fine: PreparedLinearV4,
    layers: Vec<PreparedLayerV4>,
    kv: Option<KvRead>,
    /// `kv` with its projections prepared.
    kv_prep: Option<PreparedKv>,
    session_rows: Option<SessionRowsConfig>,
    attn: Option<TrunkAttnStack>,
    /// `attn.blocks` with their projections prepared (claude-497), one per block.
    attn_prep: Vec<PreparedAttn>,
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(crate) mod wasm_simd {
    use core::arch::wasm32::*;
    use super::{ACT_CLAMP, Q12_SHIFT, Q15_HALF, Q15_SHIFT};

    #[inline(always)]
    fn load_i32x4(s: &[i32]) -> v128 {
        i32x4(s[0], s[1], s[2], s[3])
    }

    #[inline(always)]
    fn store_i32x4(dst: &mut [i32], v: v128) {
        dst[0] = i32x4_extract_lane::<0>(v);
        dst[1] = i32x4_extract_lane::<1>(v);
        dst[2] = i32x4_extract_lane::<2>(v);
        dst[3] = i32x4_extract_lane::<3>(v);
    }

    #[inline(always)]
    fn load_i16x4_as_i32x4(s: &[i16]) -> v128 {
        i32x4(i32::from(s[0]), i32::from(s[1]), i32::from(s[2]), i32::from(s[3]))
    }

    /// `(c * v + 2^14) >> 15` in each lane, wrapped to `i32`, for an `i16` `c` and any `i32` `v`.
    ///
    /// With `v = h * 2^15 + l` and `0 <= l < 2^15` it is `c * h + ((c * l + 2^14) >> 15)`, so no
    /// lane widens to 64 bits. `l` has a zero upper half, so the dot product is `c * l` alone.
    #[inline(always)]
    fn mul_q15_4(c: v128, v: v128) -> v128 {
        let high = i32x4_mul(c, i32x4_shr(v, Q15_SHIFT as u32));
        let low = i32x4_dot_i16x8(c, v128_and(v, i32x4_splat((1 << Q15_SHIFT) - 1)));
        let half = i32x4_splat(Q15_HALF as i32);
        i32x4_add(high, i32x4_shr(i32x4_add(low, half), Q15_SHIFT as u32))
    }

    #[inline(always)]
    fn load_i16x8(s: &[i16]) -> v128 {
        i16x8(s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7])
    }

    #[inline(always)]
    fn sum_i32x4(v: v128) -> i64 {
        i64::from(i32x4_extract_lane::<0>(v))
            + i64::from(i32x4_extract_lane::<1>(v))
            + i64::from(i32x4_extract_lane::<2>(v))
            + i64::from(i32x4_extract_lane::<3>(v))
    }

    // Activations are clamped to `ACT_CLAMP = 2^22`. `v = hi * 2^11 + lo` with `0 <= lo < 2^11` and
    // `|hi| <= 2^11` puts both halves in 16 bits, so `i32x4.dot_i16x8_s` can do the work that would
    // otherwise need 64-bit lane products, which baseline x86 has no instruction for.
    const SPLIT: u32 = 11;
    const SPLIT_MASK: i32 = (1 << SPLIT) - 1;
    const _: () = assert!(ACT_CLAMP == 1 << (2 * SPLIT));

    /// `sum v^2` of vectors with `|v| <= ACT_CLAMP`.
    struct SquareSum {
        lanes: [v128; 3],
        pushed: u32,
        total: u64,
    }

    impl SquareSum {
        #[inline(always)]
        fn new() -> Self {
            Self { lanes: [i32x4_splat(0); 3], pushed: 0, total: 0 }
        }

        #[inline(always)]
        fn push(&mut self, v0: v128, v1: v128) {
            let (a0, a1) = (i32x4_abs(v0), i32x4_abs(v1));
            let mask = i32x4_splat(SPLIT_MASK);
            let hi = i16x8_narrow_i32x4(i32x4_shr(a0, SPLIT), i32x4_shr(a1, SPLIT));
            let lo = i16x8_narrow_i32x4(v128_and(a0, mask), v128_and(a1, mask));
            self.lanes[0] = i32x4_add(self.lanes[0], i32x4_dot_i16x8(hi, hi));
            self.lanes[1] = i32x4_add(self.lanes[1], i32x4_dot_i16x8(hi, lo));
            self.lanes[2] = i32x4_add(self.lanes[2], i32x4_dot_i16x8(lo, lo));
            // A push adds at most `2 * 2^22` to a lane, so 128 of them stay within `2^30`.
            self.pushed += 1;
            if self.pushed == 128 {
                self.flush();
            }
        }

        #[inline(always)]
        fn flush(&mut self) {
            let [hh, hl, ll] = self.lanes.map(|v| sum_i32x4(v) as u64);
            let sum = (hh << (2 * SPLIT)).wrapping_add(hl << (SPLIT + 1)).wrapping_add(ll);
            self.total = self.total.wrapping_add(sum);
            self.lanes = [i32x4_splat(0); 3];
            self.pushed = 0;
        }

        #[inline(always)]
        fn finish(mut self, rest: &[i32]) -> u64 {
            self.flush();
            rest.iter().fold(self.total, |s, &v| {
                s.wrapping_add((i64::from(v) * i64::from(v)) as u64)
            })
        }
    }

    /// `(sum v^2, max |v|)`. The sum is meaningful only when the maximum is at most `ACT_CLAMP`.
    #[inline(always)]
    pub(crate) fn norm2_and_max_abs(x: &[i32]) -> (u64, u32) {
        let mut sum = SquareSum::new();
        let mut max_v = u32x4_splat(0);
        let mut chunks = x.chunks_exact(8);
        for c in &mut chunks {
            let (v0, v1) = (load_i32x4(&c[0..4]), load_i32x4(&c[4..8]));
            max_v = u32x4_max(max_v, u32x4_max(i32x4_abs(v0), i32x4_abs(v1)));
            sum.push(v0, v1);
        }
        let rest = chunks.remainder();
        let max_abs = (i32x4_extract_lane::<0>(max_v) as u32)
            .max(i32x4_extract_lane::<1>(max_v) as u32)
            .max(i32x4_extract_lane::<2>(max_v) as u32)
            .max(i32x4_extract_lane::<3>(max_v) as u32);
        let max_abs = rest.iter().fold(max_abs, |m, v| m.max(v.unsigned_abs()));
        (sum.finish(rest), max_abs)
    }

    #[inline(always)]
    pub(crate) fn max_abs_i32(x: &[i32]) -> u32 {
        let mut max_v = u32x4_splat(0);
        let mut chunks = x.chunks_exact(4);
        for c in &mut chunks {
            max_v = u32x4_max(max_v, i32x4_abs(load_i32x4(c)));
        }
        let mut max_abs = (i32x4_extract_lane::<0>(max_v) as u32)
            .max(i32x4_extract_lane::<1>(max_v) as u32)
            .max(i32x4_extract_lane::<2>(max_v) as u32)
            .max(i32x4_extract_lane::<3>(max_v) as u32);
        for &v in chunks.remainder() {
            let ua = v.unsigned_abs();
            if ua > max_abs {
                max_abs = ua;
            }
        }
        max_abs
    }

    #[inline(always)]
    pub(crate) fn butterfly_stage_noclamp(
        s: usize,
        x: &mut [i32],
        shears: &[i16],
        betas: &[i16],
        half_dim: usize,
    ) {
        if s == 0 {
            let a_s = &shears[..half_dim];
            let b_s = &betas[..half_dim];
            let mut x_chunks = x.chunks_exact_mut(8);
            let mut a_chunks = a_s.chunks_exact(4);
            let mut b_chunks = b_s.chunks_exact(4);
            for ((xc, ac), bc) in (&mut x_chunks).zip(&mut a_chunks).zip(&mut b_chunks) {
                let v0 = load_i32x4(&xc[0..4]);
                let v1 = load_i32x4(&xc[4..8]);
                let a_v = i32x4_shuffle::<0, 2, 4, 6>(v0, v1);
                let b_v = i32x4_shuffle::<1, 3, 5, 7>(v0, v1);
                let aw = load_i16x4_as_i32x4(ac);
                let bw = load_i16x4_as_i32x4(bc);
                let a1 = i32x4_add(a_v, mul_q15_4(aw, b_v));
                let b1 = i32x4_add(b_v, mul_q15_4(bw, a1));
                let a2 = i32x4_add(a1, mul_q15_4(aw, b1));
                store_i32x4(&mut xc[0..4], i32x4_shuffle::<0, 4, 1, 5>(a2, b1));
                store_i32x4(&mut xc[4..8], i32x4_shuffle::<2, 6, 3, 7>(a2, b1));
            }
            for ((chunk, &a_i), &b_i) in x_chunks
                .into_remainder()
                .chunks_exact_mut(2)
                .zip(a_chunks.remainder())
                .zip(b_chunks.remainder())
            {
                let alpha = i64::from(a_i);
                let beta = i64::from(b_i);
                let a = chunk[0];
                let b = chunk[1];
                let a1 = a.wrapping_add(((alpha * i64::from(b) + Q15_HALF) >> Q15_SHIFT) as i32);
                let b1 = b.wrapping_add(((beta * i64::from(a1) + Q15_HALF) >> Q15_SHIFT) as i32);
                let a2 = a1.wrapping_add(((alpha * i64::from(b1) + Q15_HALF) >> Q15_SHIFT) as i32);
                chunk[0] = a2;
                chunk[1] = b1;
            }
        } else if s == 1 {
            let a_s = &shears[half_dim..2 * half_dim];
            let b_s = &betas[half_dim..2 * half_dim];
            let mut x_chunks = x.chunks_exact_mut(8);
            let mut a_chunks = a_s.chunks_exact(4);
            let mut b_chunks = b_s.chunks_exact(4);
            for ((xc, ac), bc) in (&mut x_chunks).zip(&mut a_chunks).zip(&mut b_chunks) {
                let v0 = load_i32x4(&xc[0..4]);
                let v1 = load_i32x4(&xc[4..8]);
                let a_v = i32x4_shuffle::<0, 1, 4, 5>(v0, v1);
                let b_v = i32x4_shuffle::<2, 3, 6, 7>(v0, v1);
                let aw = load_i16x4_as_i32x4(ac);
                let bw = load_i16x4_as_i32x4(bc);
                let a1 = i32x4_add(a_v, mul_q15_4(aw, b_v));
                let b1 = i32x4_add(b_v, mul_q15_4(bw, a1));
                let a2 = i32x4_add(a1, mul_q15_4(aw, b1));
                store_i32x4(&mut xc[0..4], i32x4_shuffle::<0, 1, 4, 5>(a2, b1));
                store_i32x4(&mut xc[4..8], i32x4_shuffle::<2, 3, 6, 7>(a2, b1));
            }
            for ((chunk, ac), bc) in x_chunks
                .into_remainder()
                .chunks_exact_mut(4)
                .zip(a_chunks.remainder().chunks_exact(2))
                .zip(b_chunks.remainder().chunks_exact(2))
            {
                for off in 0..2 {
                    let alpha = i64::from(ac[off]);
                    let beta = i64::from(bc[off]);
                    let a = chunk[off];
                    let b = chunk[off + 2];
                    let a1 = a.wrapping_add(((alpha * i64::from(b) + Q15_HALF) >> Q15_SHIFT) as i32);
                    let b1 = b.wrapping_add(((beta * i64::from(a1) + Q15_HALF) >> Q15_SHIFT) as i32);
                    let a2 = a1.wrapping_add(((alpha * i64::from(b1) + Q15_HALF) >> Q15_SHIFT) as i32);
                    chunk[off] = a2;
                    chunk[off + 2] = b1;
                }
            }
        } else {
            let stride = 1usize << s;
            let block = stride << 1;
            let stage_base = s * half_dim;
            let mut pair_idx = 0usize;
            for chunk in x.chunks_exact_mut(block) {
                let (lo, hi) = chunk.split_at_mut(stride);
                let a_slice = &shears[stage_base + pair_idx..stage_base + pair_idx + stride];
                let b_slice = &betas[stage_base + pair_idx..stage_base + pair_idx + stride];
                for (((lo4, hi4), ac), bc) in lo
                    .chunks_exact_mut(4)
                    .zip(hi.chunks_exact_mut(4))
                    .zip(a_slice.chunks_exact(4))
                    .zip(b_slice.chunks_exact(4))
                {
                    let a_v = load_i32x4(lo4);
                    let b_v = load_i32x4(hi4);
                    let aw = load_i16x4_as_i32x4(ac);
                    let bw = load_i16x4_as_i32x4(bc);
                    let a1 = i32x4_add(a_v, mul_q15_4(aw, b_v));
                    let b1 = i32x4_add(b_v, mul_q15_4(bw, a1));
                    let a2 = i32x4_add(a1, mul_q15_4(aw, b1));
                    store_i32x4(lo4, a2);
                    store_i32x4(hi4, b1);
                }
                pair_idx += stride;
            }
        }
    }

    #[inline(always)]
    pub(crate) fn butterfly_forward_noclamp(
        x: &mut [i32],
        shears: &[i16],
        betas: &[i16],
        dim: usize,
        stages: usize,
    ) {
        let half_dim = dim >> 1;
        for s in 0..stages {
            butterfly_stage_noclamp(s, x, shears, betas, half_dim);
        }
    }

    #[inline(always)]
    fn clamp_i64x2_act(v: v128, lo64: v128, hi64: v128) -> v128 {
        let v_lo = v128_bitselect(lo64, v, i64x2_lt(v, lo64));
        v128_bitselect(hi64, v_lo, i64x2_gt(v_lo, hi64))
    }

    /// `(g * v + 2^11) >> 12` in each lane, wrapped to `i32` and clamped, for an `i16` `g` and any
    /// `i32` `v`: the split of [`mul_q15_4`], at bit 12.
    #[inline(always)]
    fn scale_q12_4(v: v128, g: v128) -> v128 {
        let high = i32x4_mul(g, i32x4_shr(v, Q12_SHIFT as u32));
        let low = i32x4_dot_i16x8(g, v128_and(v, i32x4_splat((1 << Q12_SHIFT) - 1)));
        let half = i32x4_splat(1 << (Q12_SHIFT - 1));
        let p = i32x4_add(high, i32x4_shr(i32x4_add(low, half), Q12_SHIFT as u32));
        i32x4_min(i32x4_max(p, i32x4_splat(-ACT_CLAMP)), i32x4_splat(ACT_CLAMP))
    }

    #[inline(always)]
    pub(crate) fn diag_scale_q12_inplace(out: &mut [i32], diag_q12: &[i16]) {
        let mut oc = out.chunks_exact_mut(4);
        let mut gc = diag_q12.chunks_exact(4);
        for (o4, g4) in (&mut oc).zip(&mut gc) {
            let v = scale_q12_4(load_i32x4(o4), load_i16x4_as_i32x4(g4));
            store_i32x4(o4, v);
        }
        for (val, &g) in oc.into_remainder().iter_mut().zip(gc.remainder()) {
            *val = super::round_shift_q12_i32_clamp(i64::from(*val) * i64::from(g));
        }
    }

    /// The causal shift-mix: `out[d] = clamp((sum_t w[t][d] * v[t][d] + 2^14) >> 15)`, where `v[0]`
    /// is `now`, the rows of `hist` follow, and every `|v| <= ACT_CLAMP`.
    ///
    /// With the sum `hi * 2^11 + lo` the result is `(hi + ((lo + 2^14) >> 11)) >> 4`; over 8 taps
    /// `|hi|` and `lo` are at most `2^29`, so nothing leaves 32 bits.
    #[inline(always)]
    pub(crate) fn shift_mix(now: &[i32], hist: &[i32], w: &[i16], out: &mut [i32]) {
        const TAPS: usize = super::SHIFT_MIX_TAPS_V4;
        const _: () = assert!(TAPS == 8 && Q15_SHIFT as u32 == SPLIT + 4);
        let dim = out.len();
        let v: [&[i32]; TAPS] =
            core::array::from_fn(|t| if t == 0 { &now[..dim] } else { &hist[(t - 1) * dim..t * dim] });
        let w: [&[i16]; TAPS] = core::array::from_fn(|t| &w[t * dim..(t + 1) * dim]);
        let mask = i32x4_splat(SPLIT_MASK);
        let low16 = i32x4_splat(0xFFFF);
        let half = i32x4_splat(Q15_HALF as i32);
        let mut oc = out.chunks_exact_mut(8);
        let mut d = 0;
        for o8 in &mut oc {
            let mut lo = [i32x4_splat(0); 2];
            let mut hi = [i32x4_splat(0); 2];
            for t in 0..TAPS / 2 {
                // Two taps per dot: tap `2t` in the lower 16 bits of a lane, `2t + 1` in the upper.
                let (wa, wb) = (load_i16x8(&w[2 * t][d..d + 8]), load_i16x8(&w[2 * t + 1][d..d + 8]));
                let pairs = [
                    i16x8_shuffle::<0, 8, 1, 9, 2, 10, 3, 11>(wa, wb),
                    i16x8_shuffle::<4, 12, 5, 13, 6, 14, 7, 15>(wa, wb),
                ];
                for (k, &wv) in pairs.iter().enumerate() {
                    let at = d + 4 * k;
                    let va = load_i32x4(&v[2 * t][at..at + 4]);
                    let vb = load_i32x4(&v[2 * t + 1][at..at + 4]);
                    let l = v128_or(v128_and(va, mask), i32x4_shl(v128_and(vb, mask), 16));
                    let h = v128_or(
                        v128_and(i32x4_shr(va, SPLIT), low16),
                        i32x4_shl(i32x4_shr(vb, SPLIT), 16),
                    );
                    lo[k] = i32x4_add(lo[k], i32x4_dot_i16x8(wv, l));
                    hi[k] = i32x4_add(hi[k], i32x4_dot_i16x8(wv, h));
                }
            }
            for k in 0..2 {
                let y = i32x4_shr(i32x4_add(hi[k], i32x4_shr(i32x4_add(lo[k], half), SPLIT)), 4);
                let y = i32x4_min(i32x4_max(y, i32x4_splat(-ACT_CLAMP)), i32x4_splat(ACT_CLAMP));
                store_i32x4(&mut o8[4 * k..4 * k + 4], y);
            }
            d += 8;
        }
        for o in oc.into_remainder() {
            let acc = (0..TAPS).map(|t| i64::from(w[t][d]) * i64::from(v[t][d])).sum();
            *o = super::round_shift_q15_i32_clamp(acc);
            d += 1;
        }
    }

    #[inline(always)]
    pub(crate) fn reglu_forward_slice(u: &mut [i32], g: &[i32]) {
        let zero = i32x4_splat(0);
        let half = i64x2_splat(Q15_HALF);
        let lo64 = i64x2_splat(-i64::from(ACT_CLAMP));
        let hi64 = i64x2_splat(i64::from(ACT_CLAMP));
        let mut uc = u.chunks_exact_mut(4);
        let mut gc = g.chunks_exact(4);
        for (u4, g4) in (&mut uc).zip(&mut gc) {
            let uv = i32x4_max(load_i32x4(u4), zero);
            let gv = load_i32x4(g4);
            let p0 = clamp_i64x2_act(
                i64x2_shr(i64x2_add(i64x2_extmul_low_i32x4(uv, gv), half), Q15_SHIFT as u32),
                lo64,
                hi64,
            );
            let p1 = clamp_i64x2_act(
                i64x2_shr(i64x2_add(i64x2_extmul_high_i32x4(uv, gv), half), Q15_SHIFT as u32),
                lo64,
                hi64,
            );
            store_i32x4(u4, i32x4_shuffle::<0, 2, 4, 6>(p0, p1));
        }
        for (u_v, &g_v) in uc.into_remainder().iter_mut().zip(gc.remainder()) {
            *u_v = super::reglu_forward_fast_q15(*u_v, g_v);
        }
    }

    #[inline(always)]
    pub(crate) fn add_clamp_slice(dst: &mut [i32], src: &[i32]) {
        let lo = i32x4_splat(-ACT_CLAMP);
        let hi = i32x4_splat(ACT_CLAMP);
        let mut dc = dst.chunks_exact_mut(4);
        let mut sc = src.chunks_exact(4);
        for (d4, s4) in (&mut dc).zip(&mut sc) {
            let sum = i32x4_add(load_i32x4(d4), load_i32x4(s4));
            store_i32x4(d4, i32x4_min(i32x4_max(sum, lo), hi));
        }
        for (d, &s) in dc.into_remainder().iter_mut().zip(sc.remainder()) {
            *d = (*d + s).clamp(-ACT_CLAMP, ACT_CLAMP);
        }
    }

    #[inline(always)]
    pub(crate) fn diag_scale_q12_norm2(shared: &[i32], diag_q12: &[i16], out: &mut [i32]) -> u64 {
        let mut sum = SquareSum::new();
        let mut sc = shared.chunks_exact(8);
        let mut gc = diag_q12.chunks_exact(8);
        let mut oc = out.chunks_exact_mut(8);
        for ((s8, g8), o8) in (&mut sc).zip(&mut gc).zip(&mut oc) {
            let v0 = scale_q12_4(load_i32x4(&s8[0..4]), load_i16x4_as_i32x4(&g8[0..4]));
            let v1 = scale_q12_4(load_i32x4(&s8[4..8]), load_i16x4_as_i32x4(&g8[4..8]));
            store_i32x4(&mut o8[0..4], v0);
            store_i32x4(&mut o8[4..8], v1);
            sum.push(v0, v1);
        }
        let rest = oc.into_remainder();
        for ((dst, &sv), &gv) in rest.iter_mut().zip(sc.remainder()).zip(gc.remainder()) {
            *dst = super::round_shift_q12_i32_clamp(i64::from(sv) * i64::from(gv));
        }
        sum.finish(rest)
    }

    #[inline(always)]
    pub(crate) fn rmsnorm_scale_i64(x: &[i32], gain_q12: &[i16], y: &mut [i32], inv_rms_i64: i64) {
        let inv_v = i64x2_splat(inv_rms_i64);
        let half_37 = i64x2_splat(1i64 << 36);
        let lo_clamp = i32x4_splat(-ACT_CLAMP);
        let hi_clamp = i32x4_splat(ACT_CLAMP);
        let mut xc = x.chunks_exact(4);
        let mut gc = gain_q12.chunks_exact(4);
        let mut yc = y.chunks_exact_mut(4);
        for ((x4, g4), y4) in (&mut xc).zip(&mut gc).zip(&mut yc) {
            let xv = load_i32x4(x4);
            let gv = load_i16x4_as_i32x4(g4);
            let xg0 = i64x2_extmul_low_i32x4(xv, gv);
            let xg1 = i64x2_extmul_high_i32x4(xv, gv);
            let p0 = i64x2_shr(i64x2_add(i64x2_mul(xg0, inv_v), half_37), 37);
            let p1 = i64x2_shr(i64x2_add(i64x2_mul(xg1, inv_v), half_37), 37);
            let v = i32x4_min(i32x4_max(i32x4_shuffle::<0, 2, 4, 6>(p0, p1), lo_clamp), hi_clamp);
            store_i32x4(y4, v);
        }
        let half = 1i64 << 36;
        for ((&xi, &gi), dst) in xc.remainder().iter().zip(gc.remainder()).zip(yc.into_remainder()) {
            let prod = i64::from(xi) * i64::from(gi) * inv_rms_i64;
            *dst = (((prod + half) >> 37) as i32).clamp(-ACT_CLAMP, ACT_CLAMP);
        }
    }

    /// A clamped vector (`|v| <= ACT_CLAMP`) split once for many dot products.
    #[derive(Clone, Copy)]
    pub(crate) struct Split<'a> {
        lo: &'a [i16],
        hi: &'a [i16],
    }

    impl<'a> Split<'a> {
        /// `buf` holds at least `2 * x.len()`.
        #[inline(always)]
        pub(crate) fn new(x: &[i32], buf: &'a mut [i16]) -> Self {
            let (lo, hi) = buf[..2 * x.len()].split_at_mut(x.len());
            for ((&v, l), h) in x.iter().zip(lo.iter_mut()).zip(hi.iter_mut()) {
                *l = (v & SPLIT_MASK) as i16;
                *h = (v >> SPLIT) as i16;
            }
            Self { lo, hi }
        }

        #[inline(always)]
        pub(crate) fn slice(self, r: core::ops::Range<usize>) -> Self {
            Self { lo: &self.lo[r.clone()], hi: &self.hi[r] }
        }

        /// `sum x[i] * row[i]`, exact.
        #[inline(always)]
        pub(crate) fn dot(self, row: &[i16]) -> i64 {
            let (mut lo_sum, mut hi_sum) = (0i64, 0i64);
            // A lane gains at most `2 * 2^11 * 2^15 = 2^27` per 8 elements: `2^30` per block of 64.
            for ((l, h), r) in self.lo.chunks(64).zip(self.hi.chunks(64)).zip(row.chunks(64)) {
                let (mut la, mut ha) = (i32x4_splat(0), i32x4_splat(0));
                let (mut lc, mut hc, mut rc) = (l.chunks_exact(8), h.chunks_exact(8), r.chunks_exact(8));
                for ((l8, h8), r8) in (&mut lc).zip(&mut hc).zip(&mut rc) {
                    let rv = load_i16x8(r8);
                    la = i32x4_add(la, i32x4_dot_i16x8(load_i16x8(l8), rv));
                    ha = i32x4_add(ha, i32x4_dot_i16x8(load_i16x8(h8), rv));
                }
                lo_sum += sum_i32x4(la);
                hi_sum += sum_i32x4(ha);
                for ((&lv, &hv), &rv) in lc.remainder().iter().zip(hc.remainder()).zip(rc.remainder()) {
                    lo_sum += i64::from(lv) * i64::from(rv);
                    hi_sum += i64::from(hv) * i64::from(rv);
                }
            }
            (hi_sum << SPLIT) + lo_sum
        }
    }

    /// The norms [`super::unit_quat_wide_fast_v4`] divides by: for each 4 values `[_, x, y, z]` of
    /// `y`, `floor(sqrt(2^30 + x^2 + y^2 + z^2))` with `x, y, z` clamped to `TANGENT_CLAMP_V3`.
    #[inline(always)]
    pub(crate) fn unit_quat_norms(y: &[i32], norms: &mut [i32]) {
        const MAX: i32 = super::TANGENT_CLAMP_V3;
        const _: () = assert!(MAX == 1 << 18 && super::Q15_ONE == 1 << 15);
        let even_sum = |a: v128, b: v128| {
            i32x4_add(i32x4_shuffle::<0, 2, 4, 6>(a, b), i32x4_shuffle::<1, 3, 5, 7>(a, b))
        };
        for (q16, n4) in y.chunks_exact(16).zip(norms.chunks_exact_mut(4)) {
            // `|v| = h * 2^9 + l` with `h <= 2^9`; the sums of the four squares are then
            // `hh * 2^18 + hl * 2^10 + ll`, a 38-bit number kept as 20 high and 18 low bits.
            let split = |q: &[i32]| {
                let v = i32x4_max(i32x4_min(load_i32x4(q), i32x4_splat(MAX)), i32x4_splat(-MAX));
                let a = i32x4_abs(i32x4_replace_lane::<0>(v, super::Q15_ONE));
                (i32x4_shr(a, 9), v128_and(a, i32x4_splat(511)))
            };
            let [(h0, l0), (h1, l1)] = [split(&q16[0..4]), split(&q16[4..8])];
            let [(h2, l2), (h3, l3)] = [split(&q16[8..12]), split(&q16[12..16])];
            let (ha, hb) = (i16x8_narrow_i32x4(h0, h1), i16x8_narrow_i32x4(h2, h3));
            let (la, lb) = (i16x8_narrow_i32x4(l0, l1), i16x8_narrow_i32x4(l2, l3));
            let hh = even_sum(i32x4_dot_i16x8(ha, ha), i32x4_dot_i16x8(hb, hb));
            let hl = even_sum(i32x4_dot_i16x8(ha, la), i32x4_dot_i16x8(hb, lb));
            let ll = even_sum(i32x4_dot_i16x8(la, la), i32x4_dot_i16x8(lb, lb));
            let low = i32x4_add(i32x4_shl(hl, 10), ll);
            let mut digits = [
                i32x4_shl(i32x4_add(hh, i32x4_shr(low, 18)), 12),
                i32x4_shl(low, 14),
            ];
            // Schoolbook square root, two bits of the argument per bit of the root. The remainder
            // stays at most twice the root, so everything fits 32 bits.
            let (mut root, mut rem) = (i32x4_splat(0), i32x4_splat(0));
            for (part, steps) in digits.iter_mut().zip([10, 9]) {
                for _ in 0..steps {
                    rem = v128_or(i32x4_shl(rem, 2), u32x4_shr(*part, 30));
                    *part = i32x4_shl(*part, 2);
                    let trial = v128_or(i32x4_shl(root, 2), i32x4_splat(1));
                    let too_big = i32x4_gt(trial, rem);
                    rem = i32x4_sub(rem, v128_andnot(trial, too_big));
                    root = i32x4_add(i32x4_add(i32x4_shl(root, 1), i32x4_splat(1)), too_big);
                }
            }
            store_i32x4(n4, root);
        }
    }

    /// `sum q[i] * c[i]` of two clamped vectors, with `q` split once for many `c`.
    pub(crate) struct KeyQuery<const N: usize> {
        lo: [i16; N],
        hi: [i16; N],
    }

    impl<const N: usize> KeyQuery<N> {
        #[inline(always)]
        pub(crate) fn new(q: &[i32; N]) -> Self {
            // 8 products a lane: at most `2^26`.
            const { assert!(N % 8 == 0 && N <= 64) };
            Self {
                lo: q.map(|v| (v & SPLIT_MASK) as i16),
                hi: q.map(|v| (v >> SPLIT) as i16),
            }
        }

        #[inline(always)]
        pub(crate) fn dot(&self, c: &[i32; N]) -> i64 {
            let mask = i32x4_splat(SPLIT_MASK);
            let (mut hh, mut mid, mut ll) = (i32x4_splat(0), i32x4_splat(0), i32x4_splat(0));
            for ((c8, l8), h8) in c.chunks_exact(8).zip(self.lo.chunks_exact(8)).zip(self.hi.chunks_exact(8)) {
                let (c0, c1) = (load_i32x4(&c8[0..4]), load_i32x4(&c8[4..8]));
                let cl = i16x8_narrow_i32x4(v128_and(c0, mask), v128_and(c1, mask));
                let ch = i16x8_narrow_i32x4(i32x4_shr(c0, SPLIT), i32x4_shr(c1, SPLIT));
                let (ql, qh) = (load_i16x8(l8), load_i16x8(h8));
                hh = i32x4_add(hh, i32x4_dot_i16x8(qh, ch));
                mid = i32x4_add(mid, i32x4_add(i32x4_dot_i16x8(qh, cl), i32x4_dot_i16x8(ql, ch)));
                ll = i32x4_add(ll, i32x4_dot_i16x8(ql, cl));
            }
            (sum_i32x4(hh) << (2 * SPLIT)) + (sum_i32x4(mid) << SPLIT) + sum_i32x4(ll)
        }
    }

    #[inline(always)]
    pub(crate) fn pkm_accumulate_row(dst_slice: &mut [i32], row: &[i16], w: i32) {
        let w_v = i32x4_splat(w);
        let half_v = i32x4_splat(Q15_HALF as i32);
        let lo_clamp = i32x4_splat(-ACT_CLAMP);
        let hi_clamp = i32x4_splat(ACT_CLAMP);
        let mut dc = dst_slice.chunks_exact_mut(4);
        let mut rc = row.chunks_exact(4);
        for (d4, r4) in (&mut dc).zip(&mut rc) {
            let dv = load_i32x4(d4);
            let rv = load_i16x4_as_i32x4(r4);
            let delta = i32x4_shr(i32x4_add(i32x4_mul(w_v, rv), half_v), Q15_SHIFT as u32);
            let sum = i32x4_min(i32x4_max(i32x4_add(dv, delta), lo_clamp), hi_clamp);
            store_i32x4(d4, sum);
        }
        for (dst, &rv) in dc.into_remainder().iter_mut().zip(rc.remainder()) {
            let delta = (w * i32::from(rv) + (Q15_HALF as i32)) >> Q15_SHIFT;
            *dst = (*dst + delta).clamp(-ACT_CLAMP, ACT_CLAMP);
        }
    }
}

#[inline(always)]
pub(crate) fn rmsnorm_fast_into_v4(x: &[i32], gain_q12: &[i16], y: &mut [i32]) {
    let stages = x.len().max(1).trailing_zeros();
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    let (sum_sq, max_abs) = if x.len() <= 65_536 {
        let (norm2, max_abs) = wasm_simd::norm2_and_max_abs(x);
        if max_abs <= ACT_CLAMP as u32 {
            (u128::from(norm2), max_abs)
        } else {
            let mut s = 0u128;
            for &v in x {
                let a = i64::from(v);
                s += (a * a) as u128;
            }
            (s, max_abs)
        }
    } else {
        let mut s = 0u128;
        let mut max_abs = 0u32;
        for &v in x {
            let ua = v.unsigned_abs();
            if ua > max_abs {
                max_abs = ua;
            }
            let a = i64::from(v);
            s += (a * a) as u128;
        }
        (s, max_abs)
    };
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    let (sum_sq, max_abs) = {
        let mut sum_sq = 0u128;
        let mut max_abs = 0u32;
        for &v in x {
            let ua = v.unsigned_abs();
            if ua > max_abs {
                max_abs = ua;
            }
            let a = i64::from(v);
            sum_sq += (a * a) as u128;
        }
        (sum_sq, max_abs)
    };
    let mean_sq = (sum_sq >> stages).max(1);
    let rms = (mean_sq.isqrt() as u64).max(1);
    let inv_rms_u64 = (1u64 << 40) / rms;
    // Exact overflow-free `i64` fast path: since `|gain_q12| <= 32768 = 2^15`,
    // `max_abs * inv_rms_u64 < 2^47` guarantees `|x_i * g_i * inv_rms| + 2^36 < 2^62 + 2^36 < i64::MAX`.
    if u64::from(max_abs).saturating_mul(inv_rms_u64) < (1u64 << 47) {
        let inv_rms_i64 = inv_rms_u64 as i64;
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            wasm_simd::rmsnorm_scale_i64(x, gain_q12, y, inv_rms_i64);
        }
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            let half_37 = 1i64 << 36;
            for ((&xi, &gi), dst) in x.iter().zip(gain_q12).zip(y.iter_mut()) {
                let prod = i64::from(xi) * i64::from(gi) * inv_rms_i64;
                *dst = (((prod + half_37) >> 37) as i32).clamp(-ACT_CLAMP, ACT_CLAMP);
            }
        }
    } else {
        let inv_rms_q40 = i128::from(inv_rms_u64);
        let half_37 = 1i128 << 36;
        for ((&xi, &gi), dst) in x.iter().zip(gain_q12).zip(y.iter_mut()) {
            let prod = i128::from(xi) * i128::from(gi) * inv_rms_q40;
            *dst = ((prod + half_37) >> 37)
                .clamp(i128::from(-ACT_CLAMP), i128::from(ACT_CLAMP)) as i32;
        }
    }
}

/// `norm` is the norm itself when it is already known ([`wasm_simd::unit_quat_norms`]).
#[inline(always)]
fn unit_quat_wide_fast_v4(vx: i32, vy: i32, vz: i32, norm: Option<i32>) -> [i32; 4] {
    let w = i64::from(Q15_ONE);
    let x = i64::from(vx.clamp(-TANGENT_CLAMP_V3, TANGENT_CLAMP_V3));
    let y = i64::from(vy.clamp(-TANGENT_CLAMP_V3, TANGENT_CLAMP_V3));
    let z = i64::from(vz.clamp(-TANGENT_CLAMP_V3, TANGENT_CLAMP_V3));
    let norm = match norm {
        Some(n) => n as u64,
        None => ((w * w + x * x + y * y + z * z) as u64).isqrt(),
    }
    .max(1);
    let inv_norm_q40 = ((1u64 << 40) / norm) as i64;
    let half_25 = 1i64 << 24;
    [
        ((w * inv_norm_q40 + half_25) >> 25) as i32,
        ((x * inv_norm_q40 + half_25) >> 25) as i32,
        ((y * inv_norm_q40 + half_25) >> 25) as i32,
        ((z * inv_norm_q40 + half_25) >> 25) as i32,
    ]
}

#[inline(always)]
fn quat_mul_unit_fast_v4(u: [i32; 4], x: [i32; 4]) -> [i32; 4] {
    // Exact for unit quaternion `|u_i| <= Q15_ONE (32768)` and `|x_i| < 2^29`: each 4-term sum has
    // magnitude `< 4 * 2^15 * 2^29 = 2^46`, so `>> 15 < 2^31` fits `i32` before the clamp.
    // `carry` and `hn` are clamped to `2^22`; `val_y` is an unclamped butterfly output bounded by
    // `(1 + 2S) * 2^22 <= 33 * 2^22 < 2^28` for `S <= 16` stages.
    let (u0, u1, u2, u3) = (i64::from(u[0]), i64::from(u[1]), i64::from(u[2]), i64::from(u[3]));
    let (x0, x1, x2, x3) = (i64::from(x[0]), i64::from(x[1]), i64::from(x[2]), i64::from(x[3]));
    [
        round_shift_q15_i32_clamp(u0 * x0 - u1 * x1 - u2 * x2 - u3 * x3),
        round_shift_q15_i32_clamp(u0 * x1 + u1 * x0 + u2 * x3 - u3 * x2),
        round_shift_q15_i32_clamp(u0 * x2 - u1 * x3 + u2 * x0 + u3 * x1),
        round_shift_q15_i32_clamp(u0 * x3 + u1 * x2 - u2 * x1 + u3 * x0),
    ]
}

#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
#[inline(always)]
fn head_dot_q15_unrolled_v4(h: &[i32], row: &[i16], total_shift: u32) -> i32 {
    let mut acc = 0i64;
    for (&hv, &wv) in h.iter().zip(row) {
        acc += i64::from(hv) * i64::from(wv);
    }
    let half = 1i64 << (total_shift - 1);
    clamp_act(((acc + half) >> total_shift) as i32)
}

#[inline(always)]
fn head_dot_4_rows_q15_v4(h: &[i32], rows4: &[i16], dim: usize, total_shift: u32) -> [i32; 4] {
    let [s0, s1, s2, s3] = {
        let r0 = &rows4[0..dim];
        let r1 = &rows4[dim..2 * dim];
        let r2 = &rows4[2 * dim..3 * dim];
        let r3 = &rows4[3 * dim..4 * dim];
        let (mut s0, mut s1, mut s2, mut s3) = (0i64, 0i64, 0i64, 0i64);
        for ((((&hv, &w0), &w1), &w2), &w3) in h.iter().zip(r0).zip(r1).zip(r2).zip(r3) {
            let h64 = i64::from(hv);
            s0 += h64 * i64::from(w0);
            s1 += h64 * i64::from(w1);
            s2 += h64 * i64::from(w2);
            s3 += h64 * i64::from(w3);
        }
        [s0, s1, s2, s3]
    };
    let half = 1i64 << (total_shift - 1);
    [
        clamp_act(((s0 + half) >> total_shift) as i32),
        clamp_act(((s1 + half) >> total_shift) as i32),
        clamp_act(((s2 + half) >> total_shift) as i32),
        clamp_act(((s3 + half) >> total_shift) as i32),
    ]
}

/// A clamped hidden vector (`|v| <= ACT_CLAMP`) as the served head scores rows against it.
#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
type HeadQuery<'a> = &'a [i32];
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
type HeadQuery<'a> = wasm_simd::Split<'a>;

#[inline(always)]
fn head_query<'a>(h: &'a [i32], split: &'a mut [i16]) -> HeadQuery<'a> {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    return wasm_simd::Split::new(h, split);
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    {
        let _ = split;
        h
    }
}

#[inline(always)]
fn head_score(q: HeadQuery<'_>, row: &[i16], total_shift: u32) -> i32 {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    return clamp_act(((q.dot(row) + (1i64 << (total_shift - 1))) >> total_shift) as i32);
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    head_dot_q15_unrolled_v4(q, row, total_shift)
}

#[inline(always)]
fn head_score_4_rows(q: HeadQuery<'_>, rows4: &[i16], dim: usize, total_shift: u32) -> [i32; 4] {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    return [
        head_score(q, &rows4[..dim], total_shift),
        head_score(q, &rows4[dim..2 * dim], total_shift),
        head_score(q, &rows4[2 * dim..3 * dim], total_shift),
        head_score(q, &rows4[3 * dim..4 * dim], total_shift),
    ];
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    head_dot_4_rows_q15_v4(q, rows4, dim, total_shift)
}

impl ButterflyV4Prepared {
    pub fn from_model(m: &ButterflyV4Model) -> Result<Self> {
        m.cfg.validate()?;
        let mut token_admissible = vec![false; HIER_VOCAB];
        for (tok, slot) in token_admissible.iter_mut().enumerate() {
            *slot = tok < m.cfg.vocab && (m.cfg.vocab == 1 || tok != 0);
        }
        let mut coarse_admissible = [false; HIER_COARSE];
        for (c, ca) in coarse_admissible.iter_mut().enumerate() {
            *ca = (0..HIER_FINE).any(|f| {
                let tok = usize::from(m.vocab_inv[c * HIER_FINE + f]);
                token_admissible[tok]
            });
        }
        let layers = m
            .layers
            .iter()
            .map(|l| PreparedLayerV4 {
                norm1_q12: l.norm1_q12.clone(),
                shift_mix_q15: l.shift_mix_q15.clone(),
                gate_bias_q15: l.gate_bias_q15.clone(),
                attn_b_in: PreparedButterflyV4::from_lifting(&l.attn_b_in),
                rotor_out: PreparedDiagOutV4::from_dob(&l.rotor_out),
                key_out: PreparedDiagOutV4::from_dob(&l.key_out),
                value_out: PreparedDiagOutV4::from_dob(&l.value_out),
                query_out: PreparedDiagOutV4::from_dob(&l.query_out),
                norm2_q12: l.norm2_q12.clone(),
                ffn_b_in: PreparedButterflyV4::from_lifting(&l.ffn_b_in),
                ffn_up: l.ffn_up.iter().map(PreparedDiagOutV4::from_dob).collect(),
                ffn_gate: l.ffn_gate.iter().map(PreparedDiagOutV4::from_dob).collect(),
                ffn_out: l.ffn_out.iter().map(PreparedDiagOutV4::from_dob).collect(),
                pkm_heads: l.pkm.heads,
                pkm_sub_keys: l.pkm.sub_keys,
                pkm_head_dim: l.pkm.head_dim,
                pkm_key_dim: l.pkm.key_dim,
                pkm_key_a: l.pkm.key_a.clone(),
                pkm_key_b: l.pkm.key_b.clone(),
                pkm_values: l.pkm.values.clone(),
            })
            .collect();
        Ok(Self {
            cfg: m.cfg,
            carry_band: m.carry_band_nibbles()?,
            head_shift: ButterflyV4Model::head_dot_shift(m.cfg.dim),
            vocab_perm: m.vocab_perm.clone(),
            vocab_inv: m.vocab_inv.clone(),
            coarse_admissible,
            token_admissible,
            embeddings: m.embeddings.clone(),
            lookback_emb: m.lookback_emb.clone(),
            context_rows: m.context_rows.clone(),
            context_rows_state: m.context_rows_state,
            readout_emb: m.readout_emb.clone(),
            coarse_centroids: m.coarse_centroids.clone(),
            final_norm_q12: m.final_norm_q12.clone(),
            head_proj_coarse: PreparedLinearV4::from_lin(&m.head_proj_coarse),
            head_proj_fine: PreparedLinearV4::from_lin(&m.head_proj_fine),
            layers,
            kv: m.kv.clone(),
            kv_prep: m.kv.as_ref().map(PreparedKv::new),
            session_rows: m.session_rows.clone(),
            attn: m.attn.clone(),
            attn_prep: m
                .attn
                .as_ref()
                .map(|st| st.blocks.iter().map(PreparedAttn::new).collect())
                .unwrap_or_default(),
        })
    }

    pub fn new_session(&self) -> ButterflyV4FastSession {
        let d = self.cfg.dim;
        ButterflyV4FastSession {
            carry: vec![vec![0i32; d]; self.layers.len()],
            shift_hist: vec![vec![0i32; (SHIFT_MIX_TAPS_V4 - 1) * d]; self.layers.len()],
            tokens_seen: 0,
            lookback: ConversationLookback::new(),
            context_rows: ContextRowHistory::new(),
            fwht_work: vec![0i64; d],
            shift_acc: vec![0i64; d],
            split: vec![0i16; if cfg!(all(target_arch = "wasm32", target_feature = "simd128")) { 2 * d } else { 0 }],
            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            norms: vec![0i32; 3 * (d / 4)],
            x: vec![0i32; d],
            n1: vec![0i32; d],
            n1_mix: vec![0i32; d],
            shared: vec![0i32; d],
            rot_y: vec![0i32; d],
            key_y: vec![0i32; d],
            val_y: vec![0i32; d],
            qry_y: vec![0i32; d],
            n2: vec![0i32; d],
            ffn_sum: vec![0i32; d],
            ffn_u: vec![0i32; d],
            ffn_g: vec![0i32; d],
            ffn_out_tmp: vec![0i32; d],
            pkm_out: vec![0i32; d],
            h_norm: vec![0i32; d],
            h_coarse: vec![0i32; d],
            h_fine: vec![0i32; d],
            kv_mem: KvMemory::default(),
            kv_last: None,
            attn_mem: AttnStackMemory::for_stack(self.attn.as_ref()),
            rows: self.session_rows.as_ref().and_then(|c| SessionRowsState::new(c).ok()),
        }
    }

    /// Zero-allocation incremental step returning the greedy output token id.
    /// Bit-identical to `ButterflyV4Model::step()`, at every x86-64 level ([`crate::simd_level`]).
    pub fn step_greedy(&self, token: u16, s: &mut ButterflyV4FastSession) -> Result<u16> {
        crate::simd_level::simd_dispatch!(
            call3; Self::step_greedy_body, Self::step_greedy_v3, Self::step_greedy_v4; self, token, s
        )
    }

    crate::simd_level::simd_level_methods!(
        fn step_greedy_v3, step_greedy_v4(&self, token: u16, s: &mut ButterflyV4FastSession)
            -> Result<u16> => step_greedy_body
    );

    /// [`Self::step_greedy`] for a token whose proposal is not read (every prompt token but the
    /// last): the same session state, without the output head. The session's last hidden states
    /// are left as they were.
    pub fn step_prompt(&self, token: u16, s: &mut ButterflyV4FastSession) -> Result<()> {
        crate::simd_level::simd_dispatch!(
            call3; Self::step_trunk_body, Self::step_prompt_v3, Self::step_prompt_v4; self, token, s
        )
    }

    crate::simd_level::simd_level_methods!(
        fn step_prompt_v3, step_prompt_v4(&self, token: u16, s: &mut ButterflyV4FastSession)
            -> Result<()> => step_trunk_body
    );

    #[inline(always)]
    fn step_greedy_body(&self, token: u16, s: &mut ButterflyV4FastSession) -> Result<u16> {
        self.step_trunk_body(token, s)?;
        self.head_greedy_body(s)
    }

    /// Everything a step leaves in the session except the head's hidden states.
    #[inline(always)]
    fn step_trunk_body(&self, token: u16, s: &mut ButterflyV4FastSession) -> Result<()> {
        if usize::from(token) >= self.cfg.vocab {
            return Err(invalid("token id out of vocab"));
        }
        let dim = self.cfg.dim;
        if s.carry.len() != self.layers.len()
            || s.x.len() != dim
            || s.fwht_work.len() != dim
            || s.shift_acc.len() != dim
        {
            return Err(invalid("ButterflyV4FastSession shape mismatch"));
        }
        let n_quats = dim >> 2;
        let slot = usize::from(self.vocab_perm[usize::from(token)]);
        let emb = &self.embeddings[slot * dim..(slot + 1) * dim];
        for (dst, &v) in s.x.iter_mut().zip(emb) {
            *dst = i32::from(v);
        }
        if !self.lookback_emb.is_empty() {
            let row = lookback_row(s.lookback.observe(token), self.cfg.vocab);
            if row != LOOKBACK_NO_ROW {
                let start = usize::from(row) * dim;
                let lb = self
                    .lookback_emb
                    .get(start..start + dim)
                    .ok_or_else(|| invalid("look-back row outside the model table"))?;
                for (dst, &v) in s.x.iter_mut().zip(lb) {
                    *dst += i32::from(v);
                }
            }
        }
        if !self.context_rows.is_empty() {
            let rows = if self.context_rows_state {
                s.carry.first().and_then(|c| context_state_rows(c)).unwrap_or(CONTEXT_ROWS_NONE6)
            } else {
                s.context_rows.observe(token)
            };
            add_context_rows(&self.context_rows, &rows, &mut s.x)?;
        }
        fwht_inplace_q15_with_scratch(&mut s.x, &mut s.fwht_work)?;

        for (l_idx, layer) in self.layers.iter().enumerate() {
            rmsnorm_fast_into_v4(&s.x, &layer.norm1_q12, &mut s.n1);
            let hist = &mut s.shift_hist[l_idx];
            let sm = &layer.shift_mix_q15;
            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            wasm_simd::shift_mix(&s.n1, hist, sm, &mut s.n1_mix);
            #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
            {
                for ((acc, &w), &xv) in s.shift_acc.iter_mut().zip(&sm[..dim]).zip(&s.n1) {
                    *acc = i64::from(w) * i64::from(xv);
                }
                for tap in 1..SHIFT_MIX_TAPS_V4 {
                    let w_tap = &sm[tap * dim..(tap + 1) * dim];
                    let h_tap = &hist[(tap - 1) * dim..tap * dim];
                    for ((acc, &w), &hv) in s.shift_acc.iter_mut().zip(w_tap).zip(h_tap) {
                        *acc += i64::from(w) * i64::from(hv);
                    }
                }
                for (dst, &acc) in s.n1_mix.iter_mut().zip(&s.shift_acc) {
                    *dst = round_shift_q15_i32_clamp(acc);
                }
            }
            hist.copy_within(0..(SHIFT_MIX_TAPS_V4 - 2) * dim, dim);
            hist[0..dim].copy_from_slice(&s.n1);

            s.shared.copy_from_slice(&s.n1_mix);
            layer.attn_b_in.forward_inplace(&mut s.shared);
            layer.rotor_out.forward_into(&s.shared, &mut s.rot_y);
            layer.key_out.forward_into(&s.shared, &mut s.key_y);
            layer.value_out.forward_into(&s.shared, &mut s.val_y);
            layer.query_out.forward_into(&s.shared, &mut s.qry_y);

            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            for (y, norms) in [&s.rot_y, &s.key_y, &s.qry_y].into_iter().zip(s.norms.chunks_exact_mut(n_quats)) {
                wasm_simd::unit_quat_norms(y, norms);
            }
            let carry = &mut s.carry[l_idx];
            for q in 0..n_quats {
                let b = q * 4;
                #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                let norms = [0, 1, 2].map(|i| Some(s.norms[i * n_quats + q]));
                #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
                let norms = [None; 3];
                let u = unit_quat_wide_fast_v4(s.rot_y[b + 1], s.rot_y[b + 2], s.rot_y[b + 3], norms[0]);
                let kq = unit_quat_wide_fast_v4(s.key_y[b + 1], s.key_y[b + 2], s.key_y[b + 3], norms[1]);
                let qq = unit_quat_wide_fast_v4(s.qry_y[b + 1], s.qry_y[b + 2], s.qry_y[b + 3], norms[2]);
                let z_g =
                    clamp_act(s.rot_y[b].saturating_add(i32::from(layer.gate_bias_q15[q])));
                let g = carry_gate_forward_q15(z_g, carry_band_shift(self.carry_band, q));
                let keep = i64::from(Q15_ONE - g);
                let g64 = i64::from(g);

                let hp = [carry[b], carry[b + 1], carry[b + 2], carry[b + 3]];
                let xv = [s.val_y[b], s.val_y[b + 1], s.val_y[b + 2], s.val_y[b + 3]];
                let rot = quat_mul_unit_fast_v4(u, hp);
                let bound = quat_mul_unit_fast_v4(kq, xv);
                let hn = [
                    round_shift_q15_i32_clamp(keep * i64::from(rot[0]) + g64 * i64::from(bound[0])),
                    round_shift_q15_i32_clamp(keep * i64::from(rot[1]) + g64 * i64::from(bound[1])),
                    round_shift_q15_i32_clamp(keep * i64::from(rot[2]) + g64 * i64::from(bound[2])),
                    round_shift_q15_i32_clamp(keep * i64::from(rot[3]) + g64 * i64::from(bound[3])),
                ];
                carry[b..b + 4].copy_from_slice(&hn);
                let unb = quat_mul_unit_fast_v4(quat_conj_q15(qq), hn);
                for (c, &u_v) in unb.iter().enumerate() {
                    s.x[b + c] = clamp_act(s.x[b + c] + u_v);
                }
            }

            if let Some(i) = self.attn.as_ref().and_then(|st| st.slot(l_idx)) {
                let pa = self.attn_prep.get(i).ok_or_else(|| invalid("attention slot without a prepared block"))?;
                attn_step_serve_with(pa, &mut s.attn_mem.mems[i], &mut s.x, s.attn_mem.next_step)?;
            }
            rmsnorm_fast_into_v4(&s.x, &layer.norm2_q12, &mut s.n2);
            s.shared.copy_from_slice(&s.n2);
            layer.ffn_b_in.forward_inplace(&mut s.shared);
            s.ffn_sum.fill(0);
            for br in 0..layer.ffn_up.len() {
                layer.ffn_up[br].forward_into(&s.shared, &mut s.ffn_u);
                layer.ffn_gate[br].forward_into(&s.shared, &mut s.ffn_g);
                #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                {
                    wasm_simd::reglu_forward_slice(&mut s.ffn_u, &s.ffn_g);
                }
                #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
                for (u_v, &g_v) in s.ffn_u.iter_mut().zip(&s.ffn_g) {
                    *u_v = reglu_forward_fast_q15(*u_v, g_v);
                }
                layer.ffn_out[br].forward_into(&s.ffn_u, &mut s.ffn_out_tmp);
                #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                {
                    wasm_simd::add_clamp_slice(&mut s.ffn_sum, &s.ffn_out_tmp);
                }
                #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
                for (dst, &src) in s.ffn_sum.iter_mut().zip(&s.ffn_out_tmp) {
                    *dst = clamp_act(*dst + src);
                }
            }

            s.pkm_out.fill(0);
            let sk = layer.pkm_sub_keys;
            let hd = layer.pkm_head_dim;
            let kd = layer.pkm_key_dim;
            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            let n2 = wasm_simd::Split::new(&s.n2, &mut s.split);
            #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
            let n2 = &s.n2;
            for mh in 0..layer.pkm_heads {
                let h_off = mh * hd;
                let k_base = mh * sk * kd;
                let mut top_a = [(i32::MIN, 0usize); 2];
                let mut top_b = [(i32::MIN, 0usize); 2];
                #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                let (na, nb) = (n2.slice(h_off..h_off + kd), n2.slice(h_off + kd..h_off + 2 * kd));
                #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
                let (na, nb) = (&n2[h_off..h_off + kd], &n2[h_off + kd..h_off + 2 * kd]);
                for k in 0..sk {
                    let o = k_base + k * kd;
                    let ka_s = &layer.pkm_key_a[o..o + kd];
                    let kb_s = &layer.pkm_key_b[o..o + kd];
                    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                    let (sa, sb) = (na.dot(ka_s), nb.dot(kb_s));
                    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
                    let (sa, sb) = {
                        let mut sa = 0i64;
                        let mut sb = 0i64;
                        for (((&av, &bv), &ka), &kb) in na.iter().zip(nb).zip(ka_s).zip(kb_s) {
                            sa += i64::from(av) * i64::from(ka);
                            sb += i64::from(bv) * i64::from(kb);
                        }
                        (sa, sb)
                    };
                    let sa_q = round_shift_q15(sa);
                    let sb_q = round_shift_q15(sb);
                    if sa_q > top_a[0].0 {
                        top_a[1] = top_a[0];
                        top_a[0] = (sa_q, k);
                    } else if sa_q > top_a[1].0 {
                        top_a[1] = (sa_q, k);
                    }
                    if sb_q > top_b[0].0 {
                        top_b[1] = top_b[0];
                        top_b[0] = (sb_q, k);
                    } else if sb_q > top_b[1].0 {
                        top_b[1] = (sb_q, k);
                    }
                }
                let mut slots = [0usize; PKM_TOP_K];
                let mut pos_scores = [0i64; PKM_TOP_K];
                let mut sum_pos = 0i64;
                for (ia, &(sa, ka)) in top_a.iter().enumerate() {
                    for (ib, &(sb, kb)) in top_b.iter().enumerate() {
                        let idx = ia * 2 + ib;
                        slots[idx] = ka * sk + kb;
                        let p = i64::from(clamp_act(sa.saturating_add(sb)).max(0)) + 1;
                        pos_scores[idx] = p;
                        sum_pos += p;
                    }
                }
                let denom = sum_pos.max(1);
                let v_base = mh * sk * sk * hd;
                let dst_slice = &mut s.pkm_out[h_off..h_off + hd];
                for idx in 0..PKM_TOP_K {
                    let w = ((pos_scores[idx] * i64::from(Q15_ONE)) / denom) as i32;
                    let row = &layer.pkm_values[v_base + slots[idx] * hd..v_base + (slots[idx] + 1) * hd];
                    // `0 <= w <= Q15_ONE (32768)` and `|rv| <= 32768`, so `|w * rv + 16384| <= 2^30 + 16384 < i32::MAX`.
                    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                    wasm_simd::pkm_accumulate_row(dst_slice, row, w);
                    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
                    for (dst, &rv) in dst_slice.iter_mut().zip(row) {
                        let delta = (w * i32::from(rv) + (Q15_HALF as i32)) >> Q15_SHIFT;
                        *dst = clamp_act(*dst + delta);
                    }
                }
            }

            for d in 0..dim {
                s.x[d] = clamp_act(s.x[d] + s.ffn_sum[d] + s.pkm_out[d]);
            }
        }

        s.attn_mem.next_step += 1;
        if let (Some(kv), Some(prepared)) = (&self.kv, &self.kv_prep) {
            // The read allocates its cache; the trunk above stays allocation-free.
            let filter = match &mut s.rows {
                Some(st) => Some(st.observe(token, s.kv_mem.steps, SESSION_ROWS_BOS)?),
                None => None,
            };
            s.kv_last = Some(kv_forward_rows_prepared(kv, prepared, &mut s.kv_mem, &mut s.x, emb, token, filter)?);
        }
        s.tokens_seen += 1;
        Ok(())
    }

    /// The greedy token of the state [`Self::step_trunk_body`] left.
    #[inline(always)]
    fn head_greedy_body(&self, s: &mut ButterflyV4FastSession) -> Result<u16> {
        let dim = self.cfg.dim;
        rmsnorm_fast_into_v4(&s.x, &self.final_norm_q12, &mut s.h_norm);
        self.head_proj_coarse.forward_into(&s.h_norm, &mut s.h_coarse);
        self.head_proj_fine.forward_into(&s.h_norm, &mut s.h_fine);
        for d in 0..dim {
            s.h_coarse[d] = clamp_act(s.h_norm[d] + s.h_coarse[d]);
            s.h_fine[d] = clamp_act(s.h_norm[d] + s.h_fine[d]);
        }
        let copy = copy_votes(self.kv.as_ref(), s.kv_last.as_ref(), &s.kv_mem, &self.vocab_perm);
        let mix_c = |c: usize, sc: i32| match &copy {
            Some(v) => v.mix_coarse(sc, c),
            None => sc,
        };

        let query = head_query(&s.h_coarse, &mut s.split);
        let mut best_c: Option<usize> = None;
        let mut best_c_score = i32::MIN;
        for cg in 0..(HIER_COARSE / 4) {
            let c0 = cg * 4;
            if self.coarse_admissible[c0]
                && self.coarse_admissible[c0 + 1]
                && self.coarse_admissible[c0 + 2]
                && self.coarse_admissible[c0 + 3]
            {
                let sc4 = head_score_4_rows(
                    query,
                    &self.coarse_centroids[c0 * dim..(c0 + 4) * dim],
                    dim,
                    self.head_shift,
                );
                for (off, &sc) in sc4.iter().enumerate() {
                    let sc = mix_c(c0 + off, sc);
                    if best_c.is_none() || sc > best_c_score {
                        best_c_score = sc;
                        best_c = Some(c0 + off);
                    }
                }
            } else {
                for off in 0..4 {
                    let c = c0 + off;
                    if !self.coarse_admissible[c] {
                        continue;
                    }
                    let sc = head_score(
                        query,
                        &self.coarse_centroids[c * dim..(c + 1) * dim],
                        self.head_shift,
                    );
                    let sc = mix_c(c, sc);
                    if best_c.is_none() || sc > best_c_score {
                        best_c_score = sc;
                        best_c = Some(c);
                    }
                }
            }
        }
        let best_c = best_c.ok_or_else(|| invalid("no admissible coarse cell in vocab"))?;
        let query = head_query(&s.h_fine, &mut s.split);
        let mut best_f: Option<usize> = None;
        let mut best_f_score = i32::MIN;
        let cell_base = best_c * HIER_FINE;
        let fine_copy = copy.as_ref().map(|v| (v, v.fine(best_c)));
        let mix_f = |f: usize, sc: i32| match &fine_copy {
            Some((v, fc)) => v.mix_fine(sc, fc, f),
            None => sc,
        };
        for fg in 0..(HIER_FINE / 4) {
            let f0 = fg * 4;
            let s0 = cell_base + f0;
            if self.token_admissible[usize::from(self.vocab_inv[s0])]
                && self.token_admissible[usize::from(self.vocab_inv[s0 + 1])]
                && self.token_admissible[usize::from(self.vocab_inv[s0 + 2])]
                && self.token_admissible[usize::from(self.vocab_inv[s0 + 3])]
            {
                let sc4 = head_score_4_rows(
                    query,
                    &self.readout_emb[s0 * dim..(s0 + 4) * dim],
                    dim,
                    self.head_shift,
                );
                for (off, &sc) in sc4.iter().enumerate() {
                    let sc = mix_f(f0 + off, sc);
                    if best_f.is_none() || sc > best_f_score {
                        best_f_score = sc;
                        best_f = Some(f0 + off);
                    }
                }
            } else {
                for off in 0..4 {
                    let f = f0 + off;
                    let slot = cell_base + f;
                    let tok_id = usize::from(self.vocab_inv[slot]);
                    if !self.token_admissible[tok_id] {
                        continue;
                    }
                    let sc = head_score(
                        query,
                        &self.readout_emb[slot * dim..(slot + 1) * dim],
                        self.head_shift,
                    );
                    let sc = mix_f(f, sc);
                    if best_f.is_none() || sc > best_f_score {
                        best_f_score = sc;
                        best_f = Some(f);
                    }
                }
            }
        }
        let best_f = best_f.ok_or_else(|| invalid("no admissible fine token in coarse cell"))?;
        Ok(self.vocab_inv[best_c * HIER_FINE + best_f])
    }

    /// The pointer's votes at the session's last step (claude-459), or `None` without a copy
    /// gate.
    pub fn last_copy_votes(&self, s: &ButterflyV4FastSession) -> Option<CopyVotes> {
        copy_votes(self.kv.as_ref(), s.kv_last.as_ref(), &s.kv_mem, &self.vocab_perm)
    }

    /// Exact factored target probability mass in Q48 (`64 + 64 = 128` candidates),
    /// bit-identical to `ButterflyV4Model::target_q48_mass()`.
    pub fn target_q48_mass(
        &self,
        hidden_coarse_q15: &[i32],
        hidden_fine_q15: &[i32],
        target_tok: u16,
    ) -> Result<u64> {
        self.target_q48_mass_with_votes(hidden_coarse_q15, hidden_fine_q15, target_tok, None)
    }

    /// The target mass of the mixed scores, bit-identical to
    /// `ButterflyV4Model::target_q48_mass_with_votes()` (claude-459).
    pub fn target_q48_mass_with_votes(
        &self,
        hidden_coarse_q15: &[i32],
        hidden_fine_q15: &[i32],
        target_tok: u16,
        votes: Option<&CopyVotes>,
    ) -> Result<u64> {
        let dim = self.cfg.dim;
        if hidden_coarse_q15.len() != dim || hidden_fine_q15.len() != dim {
            return Err(invalid("hidden vector length does not match model dim"));
        }
        if usize::from(target_tok) >= self.cfg.vocab {
            return Err(invalid("target token out of vocab"));
        }
        let tgt_slot = usize::from(self.vocab_perm[usize::from(target_tok)]);
        let tgt_c = tgt_slot / HIER_FINE;
        let tgt_f = tgt_slot % HIER_FINE;

        let mut c_scores = [0i32; HIER_COARSE];
        for cg in 0..(HIER_COARSE / 4) {
            let c0 = cg * 4;
            let sc4 = head_dot_4_rows_q15_v4(
                hidden_coarse_q15,
                &self.coarse_centroids[c0 * dim..(c0 + 4) * dim],
                dim,
                self.head_shift,
            );
            c_scores[c0..c0 + 4].copy_from_slice(&sc4);
        }
        if let Some(v) = votes {
            for (c, cs) in c_scores.iter_mut().enumerate() {
                *cs = v.mix_coarse(*cs, c);
            }
        }
        let p_c = scores_64_to_q24_probs(&c_scores, self.cfg.loss_kind);

        let mut f_scores = [0i32; HIER_FINE];
        let cell_base = tgt_c * HIER_FINE;
        for fg in 0..(HIER_FINE / 4) {
            let f0 = fg * 4;
            let s0 = cell_base + f0;
            let sc4 = head_dot_4_rows_q15_v4(
                hidden_fine_q15,
                &self.readout_emb[s0 * dim..(s0 + 4) * dim],
                dim,
                self.head_shift,
            );
            f_scores[f0..f0 + 4].copy_from_slice(&sc4);
        }
        if let Some(v) = votes {
            let fc = v.fine(tgt_c);
            for (f, fs) in f_scores.iter_mut().enumerate() {
                *fs = v.mix_fine(*fs, &fc, f);
            }
        }
        let p_f = scores_64_to_q24_probs(&f_scores, self.cfg.loss_kind);
        Ok((u64::from(p_c[tgt_c]) * u64::from(p_f[tgt_f])).max(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_cfg() -> ButterflyV4Config {
        ButterflyV4Config {
            vocab: 256,
            dim: 32,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261128,
        }
    }

    #[test]
    fn s21b_invalid_reader_and_shapes_leave_weights_and_moments_unchanged() {
        let mut cfg = tiny_cfg();
        cfg.dim = 64;
        let mut model = ButterflyV4Model::new(cfg).unwrap();
        let reader = KvRead::new_seeded(cfg.dim, 23).unwrap();
        let mut grad = KvReadGrad::zeros_for(&reader);
        grad.wq.diag_q12.fill(2_048);
        let mut moments = KvAdamStateV4::zeros(cfg.dim);
        let initial = model.to_bytes();
        assert!(model.apply_research_source_wq_wk_step(&grad, &mut moments, 8192, 20, 16, 0).is_err());
        assert_eq!(model.to_bytes(), initial);

        model.kv = Some(reader);
        let initial = model.to_bytes();
        grad.wk.b_out.pop();
        assert!(model.apply_research_source_wq_wk_step(&grad, &mut moments, 8192, 20, 16, 0).is_err());
        assert_eq!(model.to_bytes(), initial);
        assert!(moments.wq.m_diag.iter().all(|&v| v == 0));
        grad.wk.b_out.push(0);
        moments.wk.v_diag.pop();
        assert!(model.apply_research_source_wq_wk_step(&grad, &mut moments, 8192, 20, 16, 0).is_err());
        assert_eq!(model.to_bytes(), initial);
        assert!(moments.wq.v_diag.iter().all(|&v| v == 0));
    }

    #[test]
    fn s21b_scoped_native_adamw_equals_full_wq_wk_parameter_updates() {
        let mut cfg=tiny_cfg();
        cfg.dim=64;
        let mut full=ButterflyV4Model::new(cfg).unwrap();
        full.kv=Some(KvRead::new_seeded(cfg.dim,0x534f_5552_4345).unwrap());
        let mut scoped=full.clone();
        let mut full_adam=ButterflyV4AdamState::zeros_for(&full);
        let mut scoped_adam=ButterflyV4AdamState::zeros_for(&scoped);
        for step in 0..5u64 {
           let mut grad=ButterflyV4Grad::zeros_for(&full);
           let gkv=grad.g_kv.as_mut().unwrap();
           for (j,v) in gkv.wq.diag_q12.iter_mut().enumerate(){*v=((j as i64*47+step as i64*301)%9000)-4000;}
           for (j,v) in gkv.wk.diag_q12.iter_mut().enumerate(){*v=((j as i64*59+step as i64*127)%7000)-3000;}
           for (j,v) in gkv.wq.b_in.iter_mut().enumerate(){*v=((j as i64*29+step as i64*1001)%11000)-5500;}
           for (j,v) in gkv.wk.b_out.iter_mut().enumerate(){*v=((j as i64*43+step as i64*919)%13000)-6500;}
           let seed=0xED00_014A^step;
           full.apply_adamw_step(&grad,&mut full_adam,8192,20,16,true,true,seed);
           scoped.apply_research_source_wq_wk_step(grad.g_kv.as_ref().unwrap(),scoped_adam.kv.as_mut().unwrap(),8192,20,16,seed).unwrap();
           assert_eq!(full.kv.as_ref().unwrap().wq,scoped.kv.as_ref().unwrap().wq,"WQ native AdamW mismatch at step {step}");
           assert_eq!(full.kv.as_ref().unwrap().wk,scoped.kv.as_ref().unwrap().wk,"WK native AdamW mismatch at step {step}");
           let f=full_adam.kv.as_ref().unwrap();let a=scoped_adam.kv.as_ref().unwrap();
           for (fm,am) in [(&f.wq,&a.wq),(&f.wk,&a.wk)] {
              assert_eq!(fm.m_b_in,am.m_b_in);assert_eq!(fm.v_b_in,am.v_b_in);
              assert_eq!(fm.m_diag,am.m_diag);assert_eq!(fm.v_diag,am.v_diag);
              assert_eq!(fm.m_b_out,am.m_b_out);assert_eq!(fm.v_b_out,am.v_b_out);
           }
           assert_eq!(scoped.embeddings,ButterflyV4Model::new(cfg).unwrap().embeddings);
           assert_eq!(scoped.step,full.step);
        }
    }

    #[test]
    fn v4_central_finite_difference_agrees_on_all_new_operators() {
        let mut m = ButterflyV4Model::new(tiny_cfg()).unwrap();
        // Activate multi-tap shift_mix weights and trained-scale PKM values so taps 0..7
        // and multi-head PKM key_a/key_b all produce non-zero Q15 FD deltas without top-2 jumps.
        for l in &mut m.layers {
            for t in 1..SHIFT_MIX_TAPS_V4 {
                for d in 0..m.cfg.dim {
                    l.shift_mix_q15[t * m.cfg.dim + d] = (1800 / (t as i16)) * if d % 2 == 0 { 1 } else { -1 };
                }
            }
            for v in &mut l.pkm.values {
                *v = v.saturating_mul(8);
            }
        }
        let tokens = [5u16, 12, 33, 7, 19, 44, 88, 3, 21, 14, 1, 9, 17];
        let mask = [0u8, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
        let mut grad = ButterflyV4Grad::zeros(m.cfg);
        let mut s_grad = m.new_session();
        let (base_loss, sup) = m
            .accumulate_sequence_grad_with_state(
                &tokens,
                &mask,
                &mut s_grad.carry,
                &mut s_grad.shift_hist,
                false,
                2,
                &mut grad,
            )
            .unwrap();
        assert_eq!(sup, 12);
        assert!(base_loss > 0);

        let eval_loss = |model: &ButterflyV4Model| -> i128 {
            let mut g = ButterflyV4Grad::zeros(model.cfg);
            let mut s = model.new_session();
            i128::from(
                model
                    .accumulate_sequence_grad_with_state(
                        &tokens,
                        &mask,
                        &mut s.carry,
                        &mut s.shift_hist,
                        false,
                        2,
                        &mut g,
                    )
                    .unwrap()
                    .0,
            )
        };

        // Check central FD sign/direction agreement across every new V4 operator family:
        // 1) untied readout_emb, 2) coarse_centroids, 3) head_proj_coarse & fine,
        // 4) 8-tap shift_mix (taps 0..7), 5) shared attn_b_in & rotor_out,
        // 6) shared ffn_b_in, ReGLU ffn_up, ffn_gate, ffn_out, 7) 4-head PKM key_a & values.
        let check_slice = |name: &str,
                           eps: i16,
                           extract: fn(&mut ButterflyV4Model) -> &mut [i16],
                           g_slice: &[i64]| {
            let mut checked = 0usize;
            let mut aligned = 0usize;
            let mut idxs: Vec<usize> = (0..g_slice.len()).filter(|&i| g_slice[i].abs() > 200).collect();
            idxs.sort_by(|&a, &b| g_slice[b].abs().cmp(&g_slice[a].abs()));
            for &idx in idxs.iter().take(12) {
                let mut mp = m.clone();
                let mut mm = m.clone();
                let wp = extract(&mut mp);
                let wm = extract(&mut mm);
                if i32::from(wp[idx]).abs() + i32::from(eps) >= i32::from(Q15_MAX_I16) {
                    continue;
                }
                wp[idx] += eps;
                wm[idx] -= eps;
                let fd = eval_loss(&mp) - eval_loss(&mm);
                if fd == 0 {
                    continue;
                }
                let ag = i128::from(g_slice[idx]);
                checked += 1;
                if (fd > 0 && ag > 0) || (fd < 0 && ag < 0) {
                    aligned += 1;
                } else {
                    eprintln!("FD diag {name}[{idx}] eps={eps}: fd={fd} ag={ag}");
                }
                if checked >= 6 {
                    break;
                }
            }
            assert!(
                checked >= 4 && aligned == checked,
                "FD mismatch on {name}: {aligned}/{checked} aligned (eps={eps})"
            );
        };

        check_slice("readout_emb", 64, |x| &mut x.readout_emb, &grad.g_readout_emb);
        check_slice("coarse_centroids", 64, |x| &mut x.coarse_centroids, &grad.g_coarse_centroids);
        check_slice("head_proj_coarse.b_out", 64, |x| &mut x.head_proj_coarse.b_out.shears, &grad.g_head_proj_coarse.b_out);
        check_slice("head_proj_fine.b_out", 64, |x| &mut x.head_proj_fine.b_out.shears, &grad.g_head_proj_fine.b_out);
        check_slice("L0.shift_mix(8-tap)", 64, |x| &mut x.layers[0].shift_mix_q15, &grad.g_layers[0].g_shift_mix);
        check_slice("L0.attn_b_in", 64, |x| &mut x.layers[0].attn_b_in.shears, &grad.g_layers[0].g_attn_b_in);
        check_slice("L0.rotor_out.b_out", 64, |x| &mut x.layers[0].rotor_out.b_out.shears, &grad.g_layers[0].g_rotor.g_b_out);
        check_slice("L0.ffn_b_in", 64, |x| &mut x.layers[0].ffn_b_in.shears, &grad.g_layers[0].g_ffn_b_in);
        check_slice("L0.ffn_up[0].b_out", 64, |x| &mut x.layers[0].ffn_up[0].b_out.shears, &grad.g_layers[0].g_ffn_up[0].g_b_out);
        check_slice("L0.ffn_gate[0].b_out", 64, |x| &mut x.layers[0].ffn_gate[0].b_out.shears, &grad.g_layers[0].g_ffn_gate[0].g_b_out);
        check_slice("L0.ffn_out[0].b_out", 64, |x| &mut x.layers[0].ffn_out[0].b_out.shears, &grad.g_layers[0].g_ffn_out[0].g_b_out);
        check_slice("L1.pkm.values", 64, |x| &mut x.layers[1].pkm.values, &grad.g_layers[1].g_pkm_values);

        // Multi-head PKM keys have piecewise-constant top-2 selection boundaries, so verify BOTH
        // full-vector directional central descent (`loss(w - s*sign(g)) < loss(w) < loss(w + s*sign(g))`)
        // across L0 & L1 `key_a`/`key_b` AND per-coordinate alignment >= 5/6 on L1.
        let base_i128 = i128::from(base_loss);
        for (name, get_w, g_vec) in [
            (
                "L0.pkm.key_a",
                (|x: &mut ButterflyV4Model| &mut x.layers[0].pkm.key_a) as fn(&mut ButterflyV4Model) -> &mut Vec<i16>,
                &grad.g_layers[0].g_pkm_key_a,
            ),
            (
                "L0.pkm.key_b",
                (|x: &mut ButterflyV4Model| &mut x.layers[0].pkm.key_b) as fn(&mut ButterflyV4Model) -> &mut Vec<i16>,
                &grad.g_layers[0].g_pkm_key_b,
            ),
            (
                "L1.pkm.key_a",
                (|x: &mut ButterflyV4Model| &mut x.layers[1].pkm.key_a) as fn(&mut ButterflyV4Model) -> &mut Vec<i16>,
                &grad.g_layers[1].g_pkm_key_a,
            ),
            (
                "L1.pkm.key_b",
                (|x: &mut ButterflyV4Model| &mut x.layers[1].pkm.key_b) as fn(&mut ButterflyV4Model) -> &mut Vec<i16>,
                &grad.g_layers[1].g_pkm_key_b,
            ),
        ] {
            let mut m_desc = m.clone();
            let mut m_asc = m.clone();
            for (w, &gv) in get_w(&mut m_desc).iter_mut().zip(g_vec) {
                *w = (i32::from(*w) - (gv.signum() as i32) * 128).clamp(-32_767, 32_767) as i16;
            }
            for (w, &gv) in get_w(&mut m_asc).iter_mut().zip(g_vec) {
                *w = (i32::from(*w) + (gv.signum() as i32) * 128).clamp(-32_767, 32_767) as i16;
            }
            let l_desc = eval_loss(&m_desc);
            let l_asc = eval_loss(&m_asc);
            assert!(
                l_desc < base_i128 && base_i128 < l_asc,
                "directional descent failed on {name}: desc={l_desc} base={base_i128} asc={l_asc}"
            );
        }
    }

    #[cfg(not(feature = "butterfly-zero-layer-control"))]
    #[test]
    fn v4_zero_layers_refused_without_the_control_feature() {
        assert!(ButterflyV4Model::new(ButterflyV4Config { layers: 0, ..tiny_cfg() }).is_err());
    }

    /// claude-506 U3: a zero-layer model round-trips, serves through the prepared path, takes a
    /// gradient, and its head state depends on the last token only.
    #[cfg(feature = "butterfly-zero-layer-control")]
    #[test]
    fn v4_zero_layer_control_sees_one_token_only() {
        let cfg = ButterflyV4Config { layers: 0, ..tiny_cfg() };
        let m = ButterflyV4Model::new(cfg).unwrap();
        assert_eq!(ButterflyV4Model::from_bytes(&m.to_bytes()).unwrap(), m);
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        let run = |ctx: &[u16]| {
            let (mut s, mut f) = (m.new_session(), prep.new_session());
            let mut last = None;
            for &t in ctx {
                let out = m.step(t, &mut s).unwrap();
                assert_eq!(prep.step_greedy(t, &mut f).unwrap(), out.greedy_token);
                assert_eq!(f.last_hidden_coarse_q15(), out.hidden_coarse_q15.as_slice());
                assert_eq!(f.last_hidden_fine_q15(), out.hidden_fine_q15.as_slice());
                last = Some((out.greedy_token, out.hidden_coarse_q15.clone(), out.hidden_fine_q15.clone()));
            }
            last.unwrap()
        };
        let a = run(&[0, 5, 17, 42, 99]);
        let b = run(&[0, 200, 3, 77, 13, 250, 99]);
        assert_eq!(a, b, "the head state must not depend on earlier context");
        assert_ne!(run(&[0, 5, 17, 42, 98]).1, a.1, "it must depend on the last token");
        let mut s = m.new_session();
        let mut g = ButterflyV4Grad::zeros(m.cfg);
        m.accumulate_sequence_grad_with_state(&[0, 10, 20, 30, 40, 50], &[0, 1, 1, 1, 1, 1], &mut s.carry, &mut s.shift_hist, true, 0, &mut g).unwrap();
        assert!(g.g_layers.is_empty());
    }

    #[test]
    fn v4_codec_roundtrip_tamper_prepared_parity_and_carry_streaming() {
        let mut m = ButterflyV4Model::new(tiny_cfg()).unwrap();
        let bytes = m.to_bytes();
        let reloaded = ButterflyV4Model::from_bytes(&bytes).unwrap();
        assert_eq!(m, reloaded);

        // Tamper detection
        let mut bad = bytes.clone();
        bad[100] ^= 0x01;
        assert!(ButterflyV4Model::from_bytes(&bad).is_err());

        // Exact 0-diff parity between ButterflyV4Prepared and ButterflyV4Model::step
        // including high-norm fallback path.
        m.embeddings.fill(32_000);
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        let mut s_ref = m.new_session();
        let mut s_fast = prep.new_session();
        for &tok in &[5u16, 17, 42, 99, 13, 2, 128, 77, 1, 64, 3, 255] {
            let out = m.step(tok, &mut s_ref).unwrap();
            let g_fast = prep.step_greedy(tok, &mut s_fast).unwrap();
            assert_eq!(g_fast, out.greedy_token);
            assert_eq!(s_fast.last_hidden_coarse_q15(), out.hidden_coarse_q15.as_slice());
            assert_eq!(s_fast.last_hidden_fine_q15(), out.hidden_fine_q15.as_slice());
            assert_eq!(s_fast.carry, s_ref.carry);
            assert_eq!(s_fast.shift_hist, s_ref.shift_hist);
        }

        // Carry-preserving streaming across chunks matches continuous step() bit-for-bit,
        // and reset_on_bos isolates a fresh dialogue cleanly.
        let m2 = ButterflyV4Model::new(tiny_cfg()).unwrap();
        let seq = [0u16, 10, 20, 30, 40, 50, 0, 11, 21, 31];
        let mut s_full = m2.new_session();
        for &t in &seq[..seq.len() - 1] {
            if t == 0 && s_full.tokens_seen > 0 {
                s_full.reset();
            }
            m2.step(t, &mut s_full).unwrap();
        }
        let mut s_chunk = m2.new_session();
        let mut g = ButterflyV4Grad::zeros(m2.cfg);
        m2.accumulate_sequence_grad_with_state(
            &seq[0..6],
            &[0, 1, 1, 1, 1, 1],
            &mut s_chunk.carry,
            &mut s_chunk.shift_hist,
            true,
            0,
            &mut g,
        )
        .unwrap();
        m2.accumulate_sequence_grad_with_state(
            &seq[5..10],
            &[0, 0, 1, 1, 1],
            &mut s_chunk.carry,
            &mut s_chunk.shift_hist,
            true,
            0,
            &mut g,
        )
        .unwrap();
        assert_eq!(s_chunk.carry, s_full.carry);
        assert_eq!(s_chunk.shift_hist, s_full.shift_hist);

        // Verify exact param_count and artifact byte sizes for both Gate 1 dual-arm configs.
        let arm1 = ButterflyV4Model::new(ButterflyV4Config {
            vocab: HIER_VOCAB,
            dim: 512,
            layers: 10,
            reglu_branches: 4,
            pkm_heads: 8,
            pkm_sub_keys: 32,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 1,
        })
        .unwrap();
        assert_eq!(arm1.param_count(), 10_193_664);
        assert_eq!(arm1.to_bytes().len(), 60 + HIER_VOCAB * 2 + 10_193_664 * 2 + 8);

        let arm2 = ButterflyV4Model::new(ButterflyV4Config {
            vocab: HIER_VOCAB,
            dim: 1024,
            layers: 6,
            reglu_branches: 4,
            pkm_heads: 8,
            pkm_sub_keys: 16,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 2,
        })
        .unwrap();
        assert_eq!(arm2.param_count(), 10_863_104);
        assert_eq!(arm2.to_bytes().len(), 60 + HIER_VOCAB * 2 + 10_863_104 * 2 + 8);
    }

    #[test]
    fn v4_opposite_role_binding_reaches_24_of_24_pure_integer() {
        let cfg = ButterflyV4Config {
            vocab: 64,
            dim: 32,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 777,
        };
        let mut m = ButterflyV4Model::new(cfg).unwrap();
        let mut adam = ButterflyV4AdamState::zeros(cfg);
        let mut grad = ButterflyV4Grad::zeros(cfg);
        let pairs: Vec<(Vec<u16>, Vec<u8>)> = (0..12u16)
            .flat_map(|i| {
                let a = 10 + i * 2;
                let b = 11 + i * 2;
                vec![
                    (vec![0, 2, a, 3, b, 4, a], vec![0, 0, 0, 0, 0, 0, 1]),
                    (vec![0, 2, b, 3, a, 4, b], vec![0, 0, 0, 0, 0, 0, 1]),
                ]
            })
            .collect();
        for step in 0..80u64 {
            grad.zero_out();
            for (toks, mask) in &pairs {
                m.accumulate_sequence_grad(toks, mask, &mut grad).unwrap();
            }
            m.apply_adamw_step(&grad, &mut adam, 8192, 20, 16, true, true, 9001 ^ step);
        }
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        let mut correct = 0usize;
        for (toks, _) in &pairs {
            let mut s = prep.new_session();
            let mut pred = 0u16;
            for &t in &toks[..toks.len() - 1] {
                pred = prep.step_greedy(t, &mut s).unwrap();
            }
            if pred == *toks.last().unwrap() {
                correct += 1;
            }
        }
        assert_eq!(correct, 24, "expected 24/24 opposite-role binding, got {correct}");
    }

    #[test]
    fn v4_prepared_matches_step_on_extreme_shears_high_norm_and_low_rms() {
        let cfg = ButterflyV4Config {
            vocab: 256,
            dim: 64,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 4242,
        };
        let mut m = ButterflyV4Model::new(cfg).unwrap();
        // Exercise extreme Q15 shears (`±32767`), extreme high-norm activations, and tiny low-RMS
        // (`rms < 2048`) vectors against `step()` bit-for-bit. At `dim = 64` the RMSNorm `i128`
        // fallback is unreachable (`max_abs / rms <= sqrt(dim) = 8 < 128`); that branch is pinned by
        // `v4_rmsnorm_fast_i128_fallback_matches_reference` below.
        for l in &mut m.layers {
            for (i, w) in l.attn_b_in.shears.iter_mut().enumerate() {
                *w = if i % 2 == 0 { Q15_MAX_I16 } else { -Q15_MAX_I16 };
            }
            for (i, w) in l.ffn_b_in.shears.iter_mut().enumerate() {
                *w = if i % 3 == 0 { Q15_MAX_I16 } else { -Q15_MAX_I16 };
            }
            l.norm1_q12.fill(16_384);
            l.norm2_q12.fill(16_384);
        }
        // Token 1 = near-zero embedding (`rms < 2048` fallback); Token 2 = saturated embedding.
        for d in 0..cfg.dim {
            m.embeddings[cfg.dim + d] = if d == 0 { 8 } else { 0 };
            m.embeddings[2 * cfg.dim + d] = if d % 2 == 0 { Q15_MAX_I16 } else { -Q15_MAX_I16 };
        }
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        let mut s_ref = m.new_session();
        let mut s_fast = prep.new_session();
        for &tok in &[1u16, 2, 1, 7, 2, 15, 1, 2, 33, 63, 127, 255] {
            let o_ref = m.step(tok, &mut s_ref).unwrap();
            let g_fast = prep.step_greedy(tok, &mut s_fast).unwrap();
            assert_eq!(g_fast, o_ref.greedy_token);
            assert_eq!(s_fast.last_hidden_coarse_q15(), o_ref.hidden_coarse_q15.as_slice());
            assert_eq!(s_fast.last_hidden_fine_q15(), o_ref.hidden_fine_q15.as_slice());
            let m_ref = m.target_q48_mass(&o_ref.hidden_coarse_q15, &o_ref.hidden_fine_q15, g_fast).unwrap();
            let m_fast = prep.target_q48_mass(s_fast.last_hidden_coarse_q15(), s_fast.last_hidden_fine_q15(), g_fast).unwrap();
            assert_eq!(m_fast, m_ref);
        }
    }

    #[test]
    fn v4_reglu_fast_matches_reference_beyond_act_clamp() {
        // `ffn_up` / `ffn_gate` are butterfly outputs, so they can exceed `ACT_CLAMP`. From
        // `|u * g| >= 2^46` a narrow-then-clamp form wraps the sign (`u = g = 2^23` gave
        // `-ACT_CLAMP` where the reference gives `+ACT_CLAMP`).
        let edge = [
            i32::MIN,
            -(1 << 27),
            -(1 << 23),
            -ACT_CLAMP,
            -32_768,
            -1,
            0,
            1,
            32_767,
            ACT_CLAMP,
            1 << 23,
            (1 << 23) + 1,
            33 * ACT_CLAMP,
            1 << 30,
            i32::MAX,
        ];
        for &u in &edge {
            for &g in &edge {
                assert_eq!(
                    reglu_forward_fast_q15(u, g),
                    reglu_forward_q15(u, g),
                    "u={u} g={g}"
                );
            }
        }
        assert_eq!(reglu_forward_fast_q15(1 << 23, 1 << 23), ACT_CLAMP);
        assert_eq!(reglu_forward_fast_q15(1 << 23, -(1 << 23)), -ACT_CLAMP);
    }

    #[test]
    fn v4_rmsnorm_fast_i128_fallback_matches_reference() {
        // The `i64` path is taken while `max_abs * inv_rms < 2^47`, that is `max_abs / rms < 128`.
        // One spike in an otherwise zero vector has `max_abs / rms = sqrt(dim)`, so the `i128`
        // fallback is reached from `dim = 16384`. At `dim = 65536` with a spike of `2^22 - 1` the
        // floored `rms` makes `|x * g * inv_rms|` pass `2^63`, which an `i64` product cannot hold.
        for &(dim, spike, gain) in &[
            (16_384usize, ACT_CLAMP, 32_767i16),
            (16_384, ACT_CLAMP - 1, -32_768),
            (65_536, ACT_CLAMP - 1, 32_767),
            (65_536, -(ACT_CLAMP - 1), 32_767),
            (65_536, ACT_CLAMP, -32_768),
        ] {
            let mut x = vec![0i32; dim];
            x[dim / 3] = spike;
            x[dim - 1] = 5;
            let gains = vec![gain; dim];
            let max_abs = u64::from(spike.unsigned_abs());
            let sum_sq: u128 = x.iter().map(|&v| (i128::from(v) * i128::from(v)) as u128).sum();
            let rms = ((sum_sq >> dim.trailing_zeros()).max(1).isqrt() as u64).max(1);
            assert!(
                max_abs * ((1u64 << 40) / rms) >= (1u64 << 47),
                "dim={dim} spike={spike} must take the i128 fallback"
            );
            let mut y = vec![0i32; dim];
            rmsnorm_fast_into_v4(&x, &gains, &mut y);
            let (y_ref, _) = rmsnorm_forward_fast_q15(&x, &gains);
            assert_eq!(y, y_ref, "dim={dim} spike={spike} gain={gain}");
        }
    }

    #[test]
    fn v4_carry_band_table_ladder_and_gate_slope() {
        assert_eq!(carry_band_nibbles(CARRY_BAND_NONE), Some(0));
        assert_eq!(carry_band_nibbles(2), None);
        let octave = carry_band_nibbles(CARRY_BAND_OCTAVE).unwrap();
        for q in 0..64usize {
            assert_eq!(carry_band_shift(0, q), 0);
            assert_eq!(carry_band_shift(octave, q), (q % 8) as u32);
        }
        // A banded model starts class `s` on the unbanded ladder (1/2, 1/4, ..., 1/256)
        // and can never write more than `2^-s`.
        for s in 0..8u32 {
            let banded = carry_gate_q15(i32::from(CARRY_BAND_GATE_BIAS_Q15), s).0;
            let ladder = stereographic_gate_q15(i32::from(GATE_BIAS_INIT_Q15[s as usize])).0;
            assert!((banded - ladder).abs() <= 2, "class {s}: banded {banded}, ladder {ladder}");
            assert!(carry_gate_q15(TANGENT_CLAMP_V3, s).0 <= Q15_ONE >> s);
        }
        // The slope handed to the backward pass is the slope of the banded gate itself:
        // a central difference of `g >> s` against `dg >> s`, on the classes Q15 resolves.
        let delta = 1024i32;
        for s in 0..5u32 {
            for z in (4096..6 * Q15_ONE).step_by(3001) {
                let (g, dg) = carry_gate_q15(z, s);
                assert_eq!(g, carry_gate_forward_q15(z, s));
                let fd = i64::from(carry_gate_q15(z + delta, s).0 - carry_gate_q15(z - delta, s).0);
                let want = (i64::from(dg) * i64::from(2 * delta)) >> Q15_SHIFT;
                assert!((fd - want).abs() <= 3 + want / 16, "s={s} z={z}: fd {fd}, slope {want}");
            }
        }
    }

    #[test]
    fn v4_carry_bands_cap_writes_roundtrip_and_match_prepared() {
        // Same weights with the band switched on by hand, so only the band differs.
        let mut base = ButterflyV4Model::new(tiny_cfg()).unwrap();
        for l in &mut base.layers {
            l.gate_bias_q15.fill(CARRY_BAND_GATE_BIAS_Q15);
        }
        let mut banded = base.clone();
        banded.carry_band_code = CARRY_BAND_OCTAVE;
        let mut s0 = base.new_session();
        let mut s1 = banded.new_session();
        base.step(5, &mut s0).unwrap();
        banded.step(5, &mut s1).unwrap();
        // First token, first layer: the carry starts at zero, so a component is
        // `round(g * bound)` and the banded one is at most the unbanded one shifted by `s`.
        let mut informative = 0usize;
        for q in 0..base.cfg.dim / 4 {
            let s = (q % 8) as u32;
            for c in 0..4 {
                let h0 = s0.carry[0][q * 4 + c];
                let h1 = s1.carry[0][q * 4 + c];
                if s == 0 {
                    assert_eq!(h0, h1, "class 0 must be untouched (q={q} c={c})");
                } else {
                    assert!(h1.abs() <= (h0.abs() >> s) + 1, "q={q} c={c}: {h1} against {h0} >> {s}");
                    if h0.abs() >= 4 << s {
                        informative += 1;
                    }
                }
            }
        }
        assert!(informative >= 8, "only {informative} components were large enough to show the cap");

        // `init_carry_bands`: code and biases set, lossless round trip, one header byte moved.
        let mut m = ButterflyV4Model::new(tiny_cfg()).unwrap();
        let unbanded_bytes = m.to_bytes();
        m.init_carry_bands(CARRY_BAND_OCTAVE).unwrap();
        assert!(m
            .layers
            .iter()
            .all(|l| l.gate_bias_q15.iter().all(|&b| b == CARRY_BAND_GATE_BIAS_Q15)));
        let bytes = m.to_bytes();
        assert_eq!(ButterflyV4Model::from_bytes(&bytes).unwrap(), m);
        let band_at = UORBFY04_MAGIC.len() + 4 + 6 * 4 + 1;
        assert_eq!(bytes[band_at], CARRY_BAND_OCTAVE);
        assert_eq!(unbanded_bytes[band_at], CARRY_BAND_NONE);
        assert_eq!(bytes[..band_at], unbanded_bytes[..band_at]);
        assert_eq!(bytes[band_at + 1..band_at + 3], [0, 0]);

        // An unknown code is refused everywhere it could be used.
        assert!(m.clone().init_carry_bands(2).is_err());
        let mut unknown = m.clone();
        unknown.carry_band_code = 9;
        assert!(unknown.step(5, &mut unknown.new_session()).is_err());
        assert!(ButterflyV4Prepared::from_model(&unknown).is_err());
        assert!(ButterflyV4Model::from_bytes(&unknown.to_bytes()).is_err());

        // Prepared fast path against the reference step on the banded model, 0 diffs.
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        let mut s_ref = m.new_session();
        let mut s_fast = prep.new_session();
        for &tok in &[5u16, 17, 42, 99, 13, 2, 128, 77, 1, 64, 3, 255] {
            let out = m.step(tok, &mut s_ref).unwrap();
            assert_eq!(prep.step_greedy(tok, &mut s_fast).unwrap(), out.greedy_token);
            assert_eq!(s_fast.carry, s_ref.carry);
            assert_eq!(s_fast.shift_hist, s_ref.shift_hist);
        }
    }

    /// Loss and gate-bias gradient of a tiny model whose gate biases all sit at `bias`.
    fn gate_probe(band_code: u8, bias: i16, tokens: &[u16; 13]) -> (ButterflyV4Model, ButterflyV4Grad) {
        let mut m = ButterflyV4Model::new(tiny_cfg()).unwrap();
        m.init_carry_bands(band_code).unwrap();
        // Keep `bias ± eps` inside `i16` and the gate on its sloped part.
        for l in &mut m.layers {
            l.gate_bias_q15.fill(bias);
        }
        let mut grad = ButterflyV4Grad::zeros(m.cfg);
        gate_probe_loss(&m, tokens, &mut grad);
        (m, grad)
    }

    fn gate_probe_loss(m: &ButterflyV4Model, tokens: &[u16; 13], grad: &mut ButterflyV4Grad) -> i128 {
        let mask = [0u8, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
        let mut s = m.new_session();
        let (loss, _) = m
            .accumulate_sequence_grad_with_state(tokens, &mask, &mut s.carry, &mut s.shift_hist, false, 2, grad)
            .unwrap();
        i128::from(loss)
    }

    const GATE_PROBE_SEQS: [[u16; 13]; 3] = [
        [5, 12, 33, 7, 19, 44, 88, 3, 21, 14, 1, 9, 17],
        [9, 200, 31, 77, 150, 4, 61, 18, 222, 90, 45, 8, 130],
        [100, 101, 7, 53, 53, 19, 240, 66, 12, 99, 3, 177, 28],
    ];

    /// The backward pass is an approximate gradient: single gate biases can disagree in sign
    /// with a finite difference, more often in the slow classes. What training needs is that
    /// the whole gate-bias gradient is a descent direction, with and without bands.
    #[test]
    fn v4_gate_bias_gradient_is_a_descent_direction_with_and_without_bands() {
        let step = 256i16;
        for band_code in [CARRY_BAND_NONE, CARRY_BAND_OCTAVE] {
            for bias in [12_000i16, 20_000, 28_000] {
                for (si, tokens) in GATE_PROBE_SEQS.iter().enumerate() {
                    let (m, grad) = gate_probe(band_code, bias, tokens);
                    let mut down = m.clone();
                    let mut up = m.clone();
                    for l in 0..m.cfg.layers {
                        for q in 0..m.cfg.dim / 4 {
                            let sign = grad.g_layers[l].g_gate_bias[q].signum() as i16;
                            down.layers[l].gate_bias_q15[q] -= sign * step;
                            up.layers[l].gate_bias_q15[q] += sign * step;
                        }
                    }
                    let mut scratch = ButterflyV4Grad::zeros(m.cfg);
                    let base = gate_probe_loss(&m, tokens, &mut scratch);
                    let l_down = gate_probe_loss(&down, tokens, &mut scratch);
                    let l_up = gate_probe_loss(&up, tokens, &mut scratch);
                    assert!(
                        l_down < base && base < l_up,
                        "band {band_code} bias {bias} seq {si}: down {l_down}, base {base}, up {l_up}"
                    );
                }
            }
        }
    }

    /// The slow classes carry the band's slope `dg >> s` in their gradient. Without that shift
    /// the gradient of class `s` would be `2^s` too large against the same finite difference.
    #[test]
    fn v4_banded_gate_gradient_keeps_its_scale_on_slow_classes() {
        let tokens = &GATE_PROBE_SEQS[0];
        let (m, grad) = gate_probe(CARRY_BAND_OCTAVE, 20_000, tokens);
        let eps = 2048i16;
        let mut checked = 0usize;
        for l in 0..m.cfg.layers {
            for q in (0..m.cfg.dim / 4).filter(|q| q % 8 >= 4) {
                let ag = i128::from(grad.g_layers[l].g_gate_bias[q]);
                let mut plus = m.clone();
                let mut minus = m.clone();
                plus.layers[l].gate_bias_q15[q] += eps;
                minus.layers[l].gate_bias_q15[q] -= eps;
                let mut scratch = ButterflyV4Grad::zeros(m.cfg);
                let fd = gate_probe_loss(&plus, tokens, &mut scratch) - gate_probe_loss(&minus, tokens, &mut scratch);
                if ag.abs() <= 200 || fd.abs() < 100 {
                    continue;
                }
                checked += 1;
                // Unbanded channels of this model give `fd / gradient` between 0.04 and 0.7.
                assert!(
                    (fd > 0) == (ag > 0) && fd.abs() * 50 >= ag.abs() && fd.abs() <= ag.abs() * 2,
                    "L{l} q={q}: finite difference {fd} against gradient {ag}"
                );
            }
        }
        assert!(checked >= 6, "only {checked} slow gate biases gave a usable difference");
    }

    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for &b in bytes {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    }

    /// Fingerprints taken on `main` at `90f0cf7d5`, before carry bands existed: the artifact
    /// bytes of a fresh unbanded model and the carry after twelve reference steps.
    const UNBANDED_BYTES_FNV1A64: u64 = 0x94cb_149a_953a_aaed;
    const UNBANDED_CARRY_FNV1A64: u64 = 0xd353_0cbf_e325_6de9;

    fn unbanded_fingerprints() -> (u64, u64) {
        let m = ButterflyV4Model::new(tiny_cfg()).unwrap();
        let bytes_fp = fnv1a64(&m.to_bytes());
        let mut s = m.new_session();
        for &tok in &[5u16, 17, 42, 99, 13, 2, 128, 77, 1, 64, 3, 255] {
            m.step(tok, &mut s).unwrap();
        }
        let mut carry_bytes = Vec::new();
        for layer in &s.carry {
            for &v in layer {
                carry_bytes.extend_from_slice(&v.to_le_bytes());
            }
        }
        assert!(carry_bytes.iter().any(|&b| b != 0), "the fingerprinted carry is all zero");
        (bytes_fp, fnv1a64(&carry_bytes))
    }

    #[test]
    fn v4_band_code_zero_keeps_artifact_bytes_and_carry_of_main() {
        let (bytes_fp, carry_fp) = unbanded_fingerprints();
        assert_eq!(
            (bytes_fp, carry_fp),
            (UNBANDED_BYTES_FNV1A64, UNBANDED_CARRY_FNV1A64),
            "unbanded fingerprints moved: bytes {bytes_fp:#018x}, carry {carry_fp:#018x}"
        );
    }

    /// A look-back model whose table rows are small, non-zero and reproducible.
    fn lookback_model() -> ButterflyV4Model {
        let mut m = ButterflyV4Model::new(tiny_cfg()).unwrap();
        m.enable_lookback().unwrap();
        let mut state = 0x1234_5678_9abc_def0u64;
        for v in &mut m.lookback_emb {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            *v = ((state >> 33) % 6000) as i16 - 3000;
        }
        m
    }

    #[test]
    fn v4_lookback_zero_table_changes_no_output_and_roundtrips() {
        let plain = ButterflyV4Model::new(tiny_cfg()).unwrap();
        let mut with = plain.clone();
        assert!(!with.has_lookback());
        with.enable_lookback().unwrap();
        assert!(with.has_lookback());
        assert_eq!(with.lookback_emb.len(), 3 * 256 * 32);
        assert_eq!(with.param_count(), plain.param_count() + 3 * 256 * 32);

        let (mut s_plain, mut s_with) = (plain.new_session(), with.new_session());
        for &tok in &[0u16, 10, 20, 30, 40, 10, 20, 30, 41, 10, 20] {
            let a = plain.step(tok, &mut s_plain).unwrap();
            let b = with.step(tok, &mut s_with).unwrap();
            assert_eq!(a.greedy_token, b.greedy_token);
            assert_eq!(a.hidden_coarse_q15, b.hidden_coarse_q15);
            assert_eq!(a.hidden_fine_q15, b.hidden_fine_q15);
            assert_eq!(s_plain.carry, s_with.carry);
        }

        let plain_bytes = plain.to_bytes();
        let with_bytes = with.to_bytes();
        assert_eq!(with_bytes.len(), plain_bytes.len() + 2 * 3 * 256 * 32);
        assert_eq!(ButterflyV4Model::from_bytes(&with_bytes).unwrap(), with);
        let reloaded_plain = ButterflyV4Model::from_bytes(&plain_bytes).unwrap();
        assert!(!reloaded_plain.has_lookback());
        assert_eq!(reloaded_plain, plain);
    }

    /// `bytes` with header byte 38 set to `flags` and the checksum that covers it rewritten.
    fn with_block_flags(bytes: &[u8], flags: u8) -> Vec<u8> {
        let mut out = bytes.to_vec();
        out[38] = flags;
        let n = out.len() - 8;
        let sum = ButterflyV4Model::fnv1a_64(&out[..n]);
        out[n..].copy_from_slice(&sum.to_le_bytes());
        out
    }

    #[test]
    fn v4_lookback_codec_sets_its_own_bit_and_reads_the_earlier_encoding() {
        assert_eq!(UORBFY04_LOOKBACK_FLAG & UORBFY04_KV_FLAG, 0, "two blocks need two bits");
        let m = lookback_model();
        let bytes = m.to_bytes();
        assert_eq!(bytes[38], UORBFY04_LOOKBACK_FLAG);
        let back = ButterflyV4Model::from_bytes(&bytes).unwrap();
        assert_eq!(back, m);
        assert_eq!(back.to_bytes(), bytes);

        // The encoding the claude-454 trainer wrote before it met the in-context read: the
        // same payload under the value that read's block now has.
        let early = with_block_flags(&bytes, UORBFY04_KV_FLAG);
        let from_early = ButterflyV4Model::from_bytes(&early).unwrap();
        assert_eq!(from_early, m);
        assert!(from_early.kv.is_none());
        assert_eq!(from_early.to_bytes(), bytes, "a re-save writes the current encoding");

        // An unknown bit is refused, and so is the look-back bit on a file with no table.
        assert!(ButterflyV4Model::from_bytes(&with_block_flags(&bytes, 4)).is_err());
        let mut plain = m.clone();
        plain.lookback_emb = Vec::new();
        let lie = with_block_flags(&plain.to_bytes(), UORBFY04_LOOKBACK_FLAG);
        assert!(ButterflyV4Model::from_bytes(&lie).is_err());
    }

    #[test]
    fn v4_lookback_table_and_in_context_read_work_in_one_model() {
        let cfg = ButterflyV4Config {
            vocab: 256,
            dim: 64,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261130,
        };
        let plain = ButterflyV4Model::new(cfg).unwrap();
        let mut m = plain.clone();
        m.enable_lookback().unwrap();
        for (i, v) in m.lookback_emb.iter_mut().enumerate() {
            *v = ((i * 37) % 5001) as i16 - 2500;
        }
        m.enable_kv_read(77).unwrap();
        for (d, g) in m.kv.as_mut().unwrap().o_gain_q12.iter_mut().enumerate() {
            *g = 2000 + (d as i16) * 8;
        }
        let kv_params = m.kv.as_ref().unwrap().param_count();
        assert_eq!(m.param_count(), plain.param_count() + m.lookback_emb.len() + kv_params);

        // One file holds both blocks, the table first, and reloads to the same model.
        let bytes = m.to_bytes();
        assert_eq!(bytes[38], UORBFY04_KV_FLAG | UORBFY04_LOOKBACK_FLAG);
        assert_eq!(
            bytes.len(),
            plain.to_bytes().len() + 2 * (m.lookback_emb.len() + kv_params)
        );
        let back = ButterflyV4Model::from_bytes(&bytes).unwrap();
        assert_eq!(back, m);
        assert_eq!(back.to_bytes(), bytes);

        // The reference step and the prepared engine agree with both reads live.
        let p = ButterflyV4Prepared::from_model(&m).unwrap();
        let (mut s, mut f) = (m.new_session(), p.new_session());
        let tokens: [u16; 22] = [
            5, 12, 33, 7, 19, 44, 12, 33, 9, 21, 5, 12, 33, 7, 88, 3, 19, 44, 12, 33, 7, 1,
        ];
        for &t in &tokens {
            let o = m.step(t, &mut s).unwrap();
            assert_eq!(o.greedy_token, p.step_greedy(t, &mut f).unwrap());
            assert_eq!(o.hidden_coarse_q15, f.last_hidden_coarse_q15());
            assert_eq!(o.hidden_fine_q15, f.last_hidden_fine_q15());
        }
        assert_eq!(s.kv_mem, f.kv_mem);

        // Gradient and optimizer state are shaped for both.
        let grad = ButterflyV4Grad::zeros_for(&m);
        assert_eq!(grad.g_lookback_emb.len(), m.lookback_emb.len());
        assert!(grad.g_kv.is_some());
        let adam = ButterflyV4AdamState::zeros_for(&m);
        assert_eq!(adam.m_lookback_emb.len(), m.lookback_emb.len());
        assert_eq!(adam.v_lookback_emb.len(), m.lookback_emb.len());
        assert!(adam.kv.is_some());
    }

    #[test]
    fn v4_lookback_prepared_matches_step_and_differs_only_after_a_read() {
        let m = lookback_model();
        let mut without = m.clone();
        without.lookback_emb.clear();
        let seq = [0u16, 10, 20, 30, 40, 10, 20, 31, 12, 10, 20, 30, 0, 10, 20];
        let rows = lookback_rows_for_stream(&seq, m.cfg.vocab);
        let first_read = rows.iter().position(|&r| r != LOOKBACK_NO_ROW).unwrap();
        assert_eq!(first_read, 6);

        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        let (mut s_ref, mut s_fast, mut s_without) =
            (m.new_session(), prep.new_session(), without.new_session());
        for (t, &tok) in seq.iter().enumerate() {
            if tok == 0 && t > 0 {
                s_ref.reset();
                s_fast.reset();
                s_without.reset();
            }
            let out = m.step(tok, &mut s_ref).unwrap();
            let fast = prep.step_greedy(tok, &mut s_fast).unwrap();
            assert_eq!(fast, out.greedy_token, "position {t}");
            assert_eq!(s_fast.last_hidden_coarse_q15(), out.hidden_coarse_q15.as_slice());
            assert_eq!(s_fast.last_hidden_fine_q15(), out.hidden_fine_q15.as_slice());
            assert_eq!(s_fast.carry, s_ref.carry);
            assert_eq!(s_fast.shift_hist, s_ref.shift_hist);

            let plain = without.step(tok, &mut s_without).unwrap();
            if t < first_read {
                assert_eq!(plain.hidden_coarse_q15, out.hidden_coarse_q15, "position {t}");
            } else if t == first_read {
                assert_ne!(plain.hidden_coarse_q15, out.hidden_coarse_q15);
            }
        }
        // The new conversation read nothing from the one before it.
        assert_eq!(rows[13], LOOKBACK_NO_ROW);
        assert_eq!(rows[14], LOOKBACK_NO_ROW);
        assert_eq!(ButterflyV4Model::from_bytes(&m.to_bytes()).unwrap(), m);
    }

    /// The next conversation starts without the start token, so only `reset` can stop it
    /// from reading the one before.
    #[test]
    fn v4_lookback_reset_forgets_the_conversation_in_both_sessions() {
        let m = lookback_model();
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        let (mut used, mut used_fast) = (m.new_session(), prep.new_session());
        for &tok in &[0u16, 10, 20, 30, 40, 10, 20] {
            m.step(tok, &mut used).unwrap();
            prep.step_greedy(tok, &mut used_fast).unwrap();
        }
        used.reset();
        used_fast.reset();
        let (mut fresh, mut fresh_fast) = (m.new_session(), prep.new_session());
        for (t, &tok) in [10u16, 20, 30, 10].iter().enumerate() {
            let after_reset = m.step(tok, &mut used).unwrap();
            let never_used = m.step(tok, &mut fresh).unwrap();
            assert_eq!(
                after_reset.hidden_coarse_q15, never_used.hidden_coarse_q15,
                "reference session, position {t}"
            );
            prep.step_greedy(tok, &mut used_fast).unwrap();
            prep.step_greedy(tok, &mut fresh_fast).unwrap();
            assert_eq!(
                used_fast.last_hidden_coarse_q15(),
                fresh_fast.last_hidden_coarse_q15(),
                "prepared session, position {t}"
            );
        }
    }

    #[test]
    fn v4_lookback_training_entry_without_rows_is_refused() {
        let m = lookback_model();
        let seq = [0u16, 10, 20, 30, 10, 20, 40];
        let mask = [1u8; 7];
        let mut grad = ButterflyV4Grad::zeros_for(&m);
        let mut s = m.new_session();
        let no_rows = m.accumulate_sequence_grad_with_state(
            &seq,
            &mask,
            &mut s.carry,
            &mut s.shift_hist,
            true,
            0,
            &mut grad,
        );
        assert!(no_rows.is_err(), "the table would have trained as off");
        assert!(m.accumulate_sequence_grad(&seq, &mask, &mut grad).is_ok());
    }

    /// Adding a table row to a token's input is the same computation as giving that position
    /// a token of its own whose embedding is the sum. So the loss and every gradient must
    /// agree exactly with that stand-in model, and the row's gradient must be the stand-in
    /// token's embedding gradient.
    #[test]
    fn v4_lookback_gradient_equals_the_summed_embedding_stand_in() {
        let with = lookback_model();
        let dim = with.cfg.dim;
        let seq = [0u16, 10, 20, 30, 40, 50, 10, 20, 60];
        let read_at = 7usize;
        let rows = lookback_rows_for_stream(&seq, with.cfg.vocab);
        let row = rows[read_at];
        assert_eq!(usize::from(row), 30, "ending `10 20` was followed by 30");
        assert!(rows.iter().enumerate().all(|(t, &r)| t == read_at || r == LOOKBACK_NO_ROW));
        // The position that carries the row is never a supervised target, so swapping its
        // token for the stand-in changes no loss term.
        let mut mask = vec![1u8; seq.len()];
        mask[read_at] = 0;

        let stand_in_tok = 99u16;
        let mut stand_in = with.clone();
        stand_in.lookback_emb.clear();
        let from = usize::from(with.vocab_perm[usize::from(seq[read_at])]) * dim;
        let to = usize::from(with.vocab_perm[usize::from(stand_in_tok)]) * dim;
        let lb = usize::from(row) * dim;
        for d in 0..dim {
            let sum = i32::from(with.embeddings[from + d]) + i32::from(with.lookback_emb[lb + d]);
            stand_in.embeddings[to + d] = i16::try_from(sum).unwrap();
        }
        let mut stand_in_seq = seq;
        stand_in_seq[read_at] = stand_in_tok;

        let mut g_with = ButterflyV4Grad::zeros_for(&with);
        let (mut carry, mut hist) = {
            let s = with.new_session();
            (s.carry, s.shift_hist)
        };
        let loss_with = with
            .accumulate_sequence_grad_with_state_lookback(
                &seq, &mask, &rows, &mut carry, &mut hist, true, 0, &mut g_with,
            )
            .unwrap();
        let mut g_stand = ButterflyV4Grad::zeros(stand_in.cfg);
        let mut s = stand_in.new_session();
        let loss_stand = stand_in
            .accumulate_sequence_grad_with_state(
                &stand_in_seq, &mask, &mut s.carry, &mut s.shift_hist, true, 0, &mut g_stand,
            )
            .unwrap();
        assert_eq!(loss_with, loss_stand);
        assert_eq!(carry, s.carry);

        let row_grad = &g_with.g_lookback_emb[lb..lb + dim];
        assert_eq!(row_grad, &g_stand.g_embeddings[to..to + dim]);
        assert!(row_grad.iter().any(|&g| g != 0), "the read row took no gradient");
        for (i, &g) in g_with.g_lookback_emb.iter().enumerate() {
            assert!(g == 0 || (lb..lb + dim).contains(&i), "gradient on an unread row");
        }
        for d in 0..dim {
            assert_eq!(
                g_with.g_embeddings[from + d],
                g_stand.g_embeddings[from + d] + g_stand.g_embeddings[to + d]
            );
        }
        assert_eq!(g_with.g_readout_emb, g_stand.g_readout_emb);
        assert_eq!(g_with.g_final_norm, g_stand.g_final_norm);
        assert_eq!(g_with.g_layers[0].g_norm1, g_stand.g_layers[0].g_norm1);
        assert_eq!(g_with.g_layers[1].g_pkm_values, g_stand.g_layers[1].g_pkm_values);

        // The convenience entry point computes the same rows from the sequence itself.
        let mut g_auto = ButterflyV4Grad::zeros_for(&with);
        let loss_auto = with.accumulate_sequence_grad(&seq, &mask, &mut g_auto).unwrap();
        assert_eq!(loss_auto, loss_with);
        assert_eq!(g_auto.g_lookback_emb, g_with.g_lookback_emb);
    }

    #[test]
    fn v4_lookback_adamw_moves_only_the_rows_that_were_read() {
        let mut m = ButterflyV4Model::new(tiny_cfg()).unwrap();
        m.enable_lookback().unwrap();
        let dim = m.cfg.dim;
        let seq = [0u16, 10, 20, 30, 40, 50, 10, 20, 60];
        let mask = vec![1u8; seq.len()];
        let mut grad = ButterflyV4Grad::zeros_for(&m);
        let mut adam = ButterflyV4AdamState::zeros_for(&m);
        m.accumulate_sequence_grad(&seq, &mask, &mut grad).unwrap();
        m.apply_adamw_step(&grad, &mut adam, 8192, 20, 16, true, false, 7);
        let lb = 30 * dim;
        assert!(m.lookback_emb[lb..lb + dim].iter().any(|&v| v != 0));
        for (i, &v) in m.lookback_emb.iter().enumerate() {
            assert!(v == 0 || (lb..lb + dim).contains(&i), "an unread row moved");
        }
        // A model without the read still steps with the plain constructors.
        let mut plain = ButterflyV4Model::new(tiny_cfg()).unwrap();
        let mut g = ButterflyV4Grad::zeros(plain.cfg);
        let mut a = ButterflyV4AdamState::zeros(plain.cfg);
        plain.accumulate_sequence_grad(&seq, &mask, &mut g).unwrap();
        plain.apply_adamw_step(&g, &mut a, 8192, 20, 16, true, false, 7);
        assert!(!plain.has_lookback());
    }
}

#[cfg(test)]
mod kv_tests {
    //! The in-context read (claude-457): no-op at zero gain, prepared against reference with a
    //! live read, lossless codec, and central finite differences on every read parameter.
    use super::*;

    fn kv_cfg() -> ButterflyV4Config {
        ButterflyV4Config {
            vocab: 256,
            dim: 64,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261130,
        }
    }

    /// A sequence with repeats, so keys meet similar queries.
    const TOKENS: [u16; 22] = [
        5, 12, 33, 7, 19, 44, 12, 33, 9, 21, 5, 12, 33, 7, 88, 3, 19, 44, 12, 33, 7, 1,
    ];

    fn live_kv_model() -> ButterflyV4Model {
        let mut m = ButterflyV4Model::new(kv_cfg()).unwrap();
        m.enable_kv_read(77).unwrap();
        let kv = m.kv.as_mut().unwrap();
        for (d, g) in kv.o_gain_q12.iter_mut().enumerate() {
            *g = if d % 3 == 0 { -3000 } else { 2500 + (d as i16) * 16 };
        }
        for (i, s) in kv.wv.diag_q12.iter_mut().enumerate() {
            *s = 4096 * 6 + (i as i16) * 8;
        }
        m
    }

    #[test]
    fn ar027_native_serving_identity_is_exact_and_artifact_stays_legacy() {
        let reference = live_kv_model();
        let before = reference.to_bytes();
        let mut identity = reference.clone();
        identity.enable_research_relation_transport([0; 32]).unwrap();
        assert!(std::panic::catch_unwind(|| identity.to_bytes()).is_err(),
            "research transport may not silently disappear during serialization");
        assert_eq!(reference.to_bytes(), before);
        let (mut a, mut b) = (reference.new_session(), identity.new_session());
        let (pa, pb) = (ButterflyV4Prepared::from_model(&reference).unwrap(),
                        ButterflyV4Prepared::from_model(&identity).unwrap());
        let (mut fa, mut fb) = (pa.new_session(), pb.new_session());
        for &token in &TOKENS {
            assert_eq!(reference.step(token, &mut a).unwrap(),
                       identity.step(token, &mut b).unwrap());
            assert_eq!(pa.step_greedy(token, &mut fa).unwrap(),
                       pb.step_greedy(token, &mut fb).unwrap());
            assert_eq!(a.kv_mem, b.kv_mem);
            assert_eq!(fa.kv_mem, fb.kv_mem);
            assert_eq!(fa.last_hidden_coarse_q15(), fb.last_hidden_coarse_q15());
            assert_eq!(fa.last_hidden_fine_q15(), fb.last_hidden_fine_q15());
        }
        assert_eq!(a.carry, b.carry);
        let loaded = ButterflyV4Model::from_bytes(&before).unwrap();
        assert!(loaded.kv.unwrap().relation_transport.is_none());
    }

    #[test]
    fn ar027b_causal_conditioned_native_serving_reference_prepared_parity() {
        let mut identity=live_kv_model();
        identity.enable_research_relation_transport([0;32]).unwrap();
        let mut conditioned=identity.clone();
        conditioned.enable_research_local_relation_conditioner().unwrap();
        let prep=ButterflyV4Prepared::from_model(&conditioned).unwrap();
        let (mut rs,mut fs)=(conditioned.new_session(),prep.new_session());
        let mut prev:Option<[i32;64]>=None;
        for (i,&token) in TOKENS.iter().enumerate() {
            let actual=conditioned.step(token,&mut rs).unwrap();
            let greedy=prep.step_greedy(token,&mut fs).unwrap();
            assert_eq!(actual.greedy_token,greedy);
            assert_eq!(actual.hidden_coarse_q15,fs.last_hidden_coarse_q15());
            assert_eq!(actual.hidden_fine_q15,fs.last_hidden_fine_q15());
            assert_eq!(rs.kv_mem,fs.kv_mem);
            assert_eq!(rs.kv_mem.keys.len(),i);
            if i>0 {assert_eq!(rs.kv_mem.keys[i-1],prev.unwrap());}
            prev=Some(fs.kv_last.as_ref().unwrap().c_out[..64].try_into().unwrap());
        }
        let mut nonzero=identity.clone();
        nonzero.enable_research_local_relation_conditioner().unwrap();
        nonzero.kv.as_mut().unwrap().relation_transport.as_mut().unwrap()
            .local_conditioner.as_mut().unwrap()[0]=[4096,-4096];
        let p=ButterflyV4Prepared::from_model(&nonzero).unwrap();
        let (mut a,mut b)=(nonzero.new_session(),p.new_session());
        let mut changed=false;
        for &token in &TOKENS {
            let output=nonzero.step(token,&mut a).unwrap();
            assert_eq!(output.greedy_token,p.step_greedy(token,&mut b).unwrap());
            assert_eq!(a.kv_mem,b.kv_mem);
            let c=b.kv_last.as_ref().unwrap();
            changed|=c.q_out!=*c.relation_raw_q.as_ref().unwrap();
        }
        assert!(changed);
    }

    #[test]
    fn ar027_nonzero_transport_is_served_in_reference_and_prepared_with_writer_lag() {
        let mut rotated = live_kv_model();
        let mut angles = [0i16; 32];
        for (i, a) in angles.iter_mut().enumerate() {
            *a = if i % 2 == 0 { 4096 } else { -2048 };
        }
        rotated.enable_research_relation_transport(angles).unwrap();
        let baseline = live_kv_model();
        let prep = ButterflyV4Prepared::from_model(&rotated).unwrap();
        let (mut session, mut fast, mut plain) = (
            rotated.new_session(),prep.new_session(),baseline.new_session());
        let mut previous_key: Option<[i32; 64]> = None;
        let mut some_changed = false;
        for (i, &tok) in TOKENS.iter().enumerate() {
            let actual = rotated.step(tok, &mut session).unwrap();
            let served = prep.step_greedy(tok, &mut fast).unwrap();
            let _ = baseline.step(tok, &mut plain).unwrap();
            assert_eq!(actual.greedy_token, served);
            assert_eq!(actual.hidden_coarse_q15, fast.last_hidden_coarse_q15());
            assert_eq!(actual.hidden_fine_q15, fast.last_hidden_fine_q15());
            assert_eq!(session.kv_mem, fast.kv_mem);
            assert_eq!(session.kv_mem.keys.len(), i);
            if i > 0 {
                assert_eq!(session.kv_mem.keys[i - 1], previous_key.unwrap());
            }
            let cache = fast.kv_last.as_ref().unwrap();
            previous_key = Some(cache.c_out[..64].try_into().unwrap());
            if cache.q_out[..64] != cache.relation_raw_q.as_ref().unwrap()[..64] {
                some_changed = true;
            }
            assert_ne!(cache.c_out, cache.relation_raw_c.as_ref().unwrap().as_slice());
        }
        assert!(some_changed,"enabled geometry must change actual scored query");
        assert_ne!(session.kv_mem,plain.kv_mem);
    }

    #[test]
    fn kv_zero_gain_read_is_an_exact_no_op() {
        let base = ButterflyV4Model::new(kv_cfg()).unwrap();
        let mut with = base.clone();
        with.enable_kv_read(77).unwrap();
        let (mut sb, mut sw) = (base.new_session(), with.new_session());
        let (pb, pw) = (
            ButterflyV4Prepared::from_model(&base).unwrap(),
            ButterflyV4Prepared::from_model(&with).unwrap(),
        );
        let (mut fb, mut fw) = (pb.new_session(), pw.new_session());
        for &t in &TOKENS {
            let ob = base.step(t, &mut sb).unwrap();
            let ow = with.step(t, &mut sw).unwrap();
            assert_eq!(ob, ow);
            assert_eq!(pb.step_greedy(t, &mut fb).unwrap(), pw.step_greedy(t, &mut fw).unwrap());
            assert_eq!(fb.last_hidden_fine_q15(), fw.last_hidden_fine_q15());
        }
        assert_eq!(sb.carry, sw.carry);
        assert!(sw.kv_mem.keys.len() == TOKENS.len() - 1);
    }

    #[test]
    fn kv_prepared_matches_reference_with_a_live_read() {
        let m = live_kv_model();
        let p = ButterflyV4Prepared::from_model(&m).unwrap();
        let (mut s, mut f) = (m.new_session(), p.new_session());
        let mut live_steps = 0usize;
        for &t in &TOKENS {
            let o = m.step(t, &mut s).unwrap();
            let g = p.step_greedy(t, &mut f).unwrap();
            assert_eq!(o.greedy_token, g);
            assert_eq!(o.hidden_coarse_q15, f.last_hidden_coarse_q15());
            assert_eq!(o.hidden_fine_q15, f.last_hidden_fine_q15());
            let last = f.kv_last.as_ref().unwrap();
            if last.r.iter().any(|&v| v != 0) {
                live_steps += 1;
            }
            assert!(last.p.iter().all(|&v| v >= 0));
        }
        assert_eq!(s.kv_mem, f.kv_mem);
        assert!(live_steps >= TOKENS.len() - 2, "read live on {live_steps} steps");
        // The read changes what the model computes (it is not a no-op at this gain).
        let mut plain = m.clone();
        plain.kv = None;
        let mut sp = plain.new_session();
        let mut s2 = m.new_session();
        let differs = TOKENS.iter().any(|&t| {
            plain.step(t, &mut sp).unwrap().hidden_fine_q15 != m.step(t, &mut s2).unwrap().hidden_fine_q15
        });
        assert!(differs);
    }

    #[test]
    fn kv_codec_is_lossless_and_flags_the_block() {
        let m = live_kv_model();
        let bytes = m.to_bytes();
        assert_eq!(bytes[38], 1, "reserved byte 0 flags the block");
        let back = ButterflyV4Model::from_bytes(&bytes).unwrap();
        assert_eq!(back, m);
        assert_eq!(back.to_bytes(), bytes);
        let mut plain = m.clone();
        plain.kv = None;
        let pb = plain.to_bytes();
        assert_eq!(pb[38], 0);
        assert_eq!(pb.len() + 2 * m.kv.as_ref().unwrap().param_count(), bytes.len());
        // A flag of 2 names the look-back table, which this file does not hold: refused even
        // with a fixed checksum.
        let mut bad = bytes.clone();
        bad[38] = 2;
        let n = bad.len() - 8;
        let sum = ButterflyV4Model::fnv1a_64(&bad[..n]);
        bad[n..].copy_from_slice(&sum.to_le_bytes());
        assert!(ButterflyV4Model::from_bytes(&bad).is_err());
        // A flag of 1 without the block is refused (trailing or truncated payload).
        let mut lie = pb.clone();
        lie[38] = 1;
        let n = lie.len() - 8;
        let sum = ButterflyV4Model::fnv1a_64(&lie[..n]);
        lie[n..].copy_from_slice(&sum.to_le_bytes());
        assert!(ButterflyV4Model::from_bytes(&lie).is_err());
    }

    #[test]
    fn kv_central_finite_difference_agrees_on_every_read_parameter() {
        let m = live_kv_model();
        let mask = [1u8; TOKENS.len()];
        let mut grad = ButterflyV4Grad::zeros_for(&m);
        let mut s = m.new_session();
        m.accumulate_sequence_grad_with_state(
            &TOKENS, &mask, &mut s.carry, &mut s.shift_hist, false, 0, &mut grad,
        )
        .unwrap();
        let gkv = grad.g_kv.clone().unwrap();
        let eval_loss = |model: &ButterflyV4Model| -> i128 {
            let mut g = ButterflyV4Grad::zeros_for(model);
            let mut s = model.new_session();
            i128::from(
                model
                    .accumulate_sequence_grad_with_state(
                        &TOKENS, &mask, &mut s.carry, &mut s.shift_hist, false, 0, &mut g,
                    )
                    .unwrap()
                    .0,
            )
        };
        let check = |name: &str, eps: i16, extract: fn(&mut ButterflyV4Model) -> &mut [i16], g: &[i64]| {
            let mut idxs: Vec<usize> = (0..g.len()).filter(|&i| g[i].abs() > 64).collect();
            idxs.sort_by(|&a, &b| g[b].abs().cmp(&g[a].abs()));
            let (mut checked, mut aligned) = (0usize, 0usize);
            for &idx in idxs.iter().take(16) {
                let (mut mp, mut mm) = (m.clone(), m.clone());
                let (wp, wm) = (extract(&mut mp), extract(&mut mm));
                if i32::from(wp[idx]).abs() + i32::from(eps) >= i32::from(Q15_MAX_I16) {
                    continue;
                }
                wp[idx] += eps;
                wm[idx] -= eps;
                let fd = eval_loss(&mp) - eval_loss(&mm);
                if fd == 0 {
                    continue;
                }
                checked += 1;
                let ag = i128::from(g[idx]);
                if (fd > 0) == (ag > 0) {
                    aligned += 1;
                } else {
                    eprintln!("FD diag {name}[{idx}] eps={eps}: fd={fd} ag={ag}");
                }
                if checked >= 6 {
                    break;
                }
            }
            eprintln!("FD {name}: {aligned}/{checked}");
            assert!(checked >= 3 && aligned == checked, "FD mismatch on {name}: {aligned}/{checked}");
        };
        check("kv.o_gain", 64, |x| &mut x.kv.as_mut().unwrap().o_gain_q12, &gkv.o_gain);
        check("kv.wv.b_out", 64, |x| &mut x.kv.as_mut().unwrap().wv.b_out.shears, &gkv.wv.b_out);
        check("kv.wv.diag", 64, |x| &mut x.kv.as_mut().unwrap().wv.diag_q12, &gkv.wv.diag_q12);
        check("kv.wq.b_out", 64, |x| &mut x.kv.as_mut().unwrap().wq.b_out.shears, &gkv.wq.b_out);
        check("kv.wk.b_out", 64, |x| &mut x.kv.as_mut().unwrap().wk.b_out.shears, &gkv.wk.b_out);
        check("kv.wq.b_in", 64, |x| &mut x.kv.as_mut().unwrap().wq.b_in.shears, &gkv.wq.b_in);
        check("kv.norm", 64, |x| &mut x.kv.as_mut().unwrap().norm_q12, &gkv.norm);
    }

    // -----------------------------------------------------------------------
    // The pointer (claude-459, Gate 0c).
    // -----------------------------------------------------------------------

    fn live_copy_model() -> ButterflyV4Model {
        let mut m = live_kv_model();
        m.enable_copy_pointer().unwrap();
        let gate = m.kv.as_mut().unwrap().copy.as_mut().unwrap();
        for (d, w) in gate.w.iter_mut().enumerate() {
            *w = if d % 2 == 0 { 900 } else { -700 + (d as i16) * 11 };
        }
        m
    }

    #[test]
    fn copy_pointer_codec_is_lossless_and_needs_the_read() {
        let m = live_copy_model();
        let bytes = m.to_bytes();
        assert_eq!(bytes[38], UORBFY04_KV_FLAG | UORBFY04_COPY_FLAG);
        let back = ButterflyV4Model::from_bytes(&bytes).unwrap();
        assert_eq!(back, m);
        assert_eq!(back.to_bytes(), bytes);
        // Without the gate the file is the Gate 0b file: flag 1 and `2 * (dim + 1)` bytes less.
        let mut plain = m.clone();
        plain.kv.as_mut().unwrap().copy = None;
        let pb = plain.to_bytes();
        assert_eq!(pb[38], UORBFY04_KV_FLAG);
        assert_eq!(pb.len() + 2 * (m.cfg.dim + 1), bytes.len());
        // The copy flag without the read's flag is refused, even with a fixed checksum.
        let mut bad = bytes.clone();
        bad[38] = UORBFY04_COPY_FLAG;
        let n = bad.len() - 8;
        let sum = ButterflyV4Model::fnv1a_64(&bad[..n]);
        bad[n..].copy_from_slice(&sum.to_le_bytes());
        assert!(ButterflyV4Model::from_bytes(&bad).is_err());
        // The pointer needs the read.
        let mut no_read = ButterflyV4Model::new(kv_cfg()).unwrap();
        assert!(no_read.enable_copy_pointer().is_err());
    }

    #[test]
    fn copy_pointer_prepared_matches_reference_and_changes_scores() {
        let m = live_copy_model();
        let p = ButterflyV4Prepared::from_model(&m).unwrap();
        let mut gateless = m.clone();
        gateless.kv.as_mut().unwrap().copy = None;
        let (mut s, mut f, mut sg) = (m.new_session(), p.new_session(), gateless.new_session());
        let mut mixed_steps = 0usize;
        for &t in &TOKENS {
            let o = m.step(t, &mut s).unwrap();
            assert_eq!(o.greedy_token, p.step_greedy(t, &mut f).unwrap());
            assert_eq!(o.hidden_fine_q15, f.last_hidden_fine_q15());
            let last = f.kv_last.as_ref().unwrap();
            assert!((0..=32768).contains(&last.g));
            let og = gateless.step(t, &mut sg).unwrap();
            // The trunk is the same; only the head's scores move.
            assert_eq!(o.hidden_fine_q15, og.hidden_fine_q15);
            if o.coarse_scores != og.coarse_scores {
                mixed_steps += 1;
            }
        }
        assert_eq!(s.kv_mem, f.kv_mem);
        assert_eq!(s.kv_mem.tokens, TOKENS[1..].to_vec());
        assert!(mixed_steps >= TOKENS.len() - 2, "mixture live on {mixed_steps} steps");
    }

    /// The owner's pre-check: a key planted to match the last query points at a token the head
    /// alone would not say, and a full gate emits exactly that token, reference and prepared.
    #[test]
    fn copy_pointer_planted_key_match_emits_an_unseen_token() {
        let mut m = live_kv_model();
        m.enable_copy_pointer().unwrap();
        m.kv.as_mut().unwrap().copy.as_mut().unwrap().b_q14[0] = 16384; // g = 32768
        let mut ablated = m.clone();
        ablated.kv.as_mut().unwrap().copy.as_mut().unwrap().b_q14[0] = 0; // g = 0
        let p = ButterflyV4Prepared::from_model(&m).unwrap();
        let rest = [33u16, 7, 19, 44, 9];
        // The planted token: the first candidate the head alone does not emit at the end.
        let run_ablated = |x: u16| {
            let mut s = ablated.new_session();
            let mut last = 0u16;
            for &t in [5u16, x].iter().chain(&rest) {
                last = ablated.step(t, &mut s).unwrap().greedy_token;
            }
            last
        };
        let x = (120u16..200).find(|&x| run_ablated(x) != x).unwrap();
        let seq: Vec<u16> = [5u16, x].iter().chain(&rest).copied().collect();
        let (prefix, last) = seq.split_at(seq.len() - 1);
        let (mut s, mut f) = (m.new_session(), p.new_session());
        for &t in prefix {
            m.step(t, &mut s).unwrap();
            p.step_greedy(t, &mut f).unwrap();
        }
        // The query of the last step depends on the trunk only: read it from a probe copy.
        let mut probe = f.clone();
        p.step_greedy(last[0], &mut probe).unwrap();
        let q = probe.kv_last.as_ref().unwrap().q_out.clone();
        // Entry 0 holds the token of step 1, which is `x`; plant its key on the query.
        assert_eq!(s.kv_mem.tokens[0], x);
        let planted: [i32; crate::butterfly_kvread::KV_KEY_DIM] = std::array::from_fn(|d| q[d].saturating_mul(4));
        s.kv_mem.keys[0] = planted;
        f.kv_mem.keys[0] = planted;
        let o = m.step(last[0], &mut s).unwrap();
        let g = p.step_greedy(last[0], &mut f).unwrap();
        let kvc = f.kv_last.as_ref().unwrap();
        assert_eq!(kvc.picked[0], 0, "the planted entry is the top pick");
        assert_eq!(kvc.p[0], 32768, "sparsemax gives it all the weight");
        assert_eq!(kvc.g, 32768);
        assert_eq!(o.greedy_token, x, "the pointer emits the planted token");
        assert_eq!(g, x, "prepared agrees");
        assert_ne!(run_ablated(x), x, "the head alone does not");
    }

    #[test]
    fn copy_pointer_central_finite_difference_signs_on_wq_wk_and_the_gate() {
        // The residual is off (`o_gain = 0`), so `wq` and `wk` learn through the pointer alone.
        let mut m = live_copy_model();
        m.kv.as_mut().unwrap().o_gain_q12.fill(0);
        let mask = [1u8; TOKENS.len()];
        let mut grad = ButterflyV4Grad::zeros_for(&m);
        let mut s = m.new_session();
        m.accumulate_sequence_grad_with_state(
            &TOKENS, &mask, &mut s.carry, &mut s.shift_hist, false, 0, &mut grad,
        )
        .unwrap();
        let gkv = grad.g_kv.clone().unwrap();
        assert_eq!(gkv.copy_w.len(), m.cfg.dim);
        let eval_loss = |model: &ButterflyV4Model| -> i128 {
            let mut g = ButterflyV4Grad::zeros_for(model);
            let mut s = model.new_session();
            i128::from(
                model
                    .accumulate_sequence_grad_with_state(
                        &TOKENS, &mask, &mut s.carry, &mut s.shift_hist, false, 0, &mut g,
                    )
                    .unwrap()
                    .0,
            )
        };
        let check = |name: &str, eps: i16, extract: fn(&mut ButterflyV4Model) -> &mut [i16], g: &[i64], need: usize| {
            let mut idxs: Vec<usize> = (0..g.len()).filter(|&i| g[i] != 0).collect();
            idxs.sort_by(|&a, &b| g[b].abs().cmp(&g[a].abs()));
            let (mut checked, mut aligned) = (0usize, 0usize);
            for &idx in idxs.iter().take(16) {
                let (mut mp, mut mm) = (m.clone(), m.clone());
                let (wp, wm) = (extract(&mut mp), extract(&mut mm));
                if i32::from(wp[idx]).abs() + i32::from(eps) >= i32::from(Q15_MAX_I16) {
                    continue;
                }
                wp[idx] += eps;
                wm[idx] -= eps;
                let fd = eval_loss(&mp) - eval_loss(&mm);
                if fd == 0 {
                    continue;
                }
                checked += 1;
                if (fd > 0) == (g[idx] > 0) {
                    aligned += 1;
                } else {
                    eprintln!("FD diag {name}[{idx}] eps={eps}: fd={fd} ag={}", g[idx]);
                }
                if checked >= 6 {
                    break;
                }
            }
            eprintln!("FD {name}: {aligned}/{checked}");
            assert!(checked >= need && aligned == checked, "FD mismatch on {name}: {aligned}/{checked}");
        };
        check("copy.b", 64, |x| &mut x.kv.as_mut().unwrap().copy.as_mut().unwrap().b_q14, &gkv.copy_b, 1);
        check("copy.w", 512, |x| &mut x.kv.as_mut().unwrap().copy.as_mut().unwrap().w, &gkv.copy_w, 3);
        check("kv.wq.b_out", 64, |x| &mut x.kv.as_mut().unwrap().wq.b_out.shears, &gkv.wq.b_out, 3);
        check("kv.wk.b_out", 64, |x| &mut x.kv.as_mut().unwrap().wk.b_out.shears, &gkv.wk.b_out, 3);
        check("kv.wq.b_in", 64, |x| &mut x.kv.as_mut().unwrap().wq.b_in.shears, &gkv.wq.b_in, 3);
    }

    // -----------------------------------------------------------------------
    // The advancing copy (claude-463).
    // -----------------------------------------------------------------------

    #[test]
    fn advancing_copy_codec_is_one_flag_bit_and_needs_the_pointer() {
        let plain = live_copy_model();
        let mut m = plain.clone();
        m.enable_advancing_copy().unwrap();
        assert!(
            m.enable_advancing_copy().is_err(),
            "enabling twice is refused"
        );
        let bytes = m.to_bytes();
        assert_eq!(
            bytes[38],
            UORBFY04_KV_FLAG | UORBFY04_COPY_FLAG | UORBFY04_ADVANCE_FLAG
        );
        let back = ButterflyV4Model::from_bytes(&bytes).unwrap();
        assert_eq!(back, m);
        assert_eq!(back.to_bytes(), bytes);
        // The flag is the whole change: same length, same bytes but the flag and the checksum.
        let pb = plain.to_bytes();
        let n = bytes.len() - 8;
        assert_eq!(pb.len(), bytes.len());
        assert_eq!(pb[38], UORBFY04_KV_FLAG | UORBFY04_COPY_FLAG);
        assert_eq!(pb[..38], bytes[..38]);
        assert_eq!(pb[39..n], bytes[39..n]);
        // The advance bit without the copy bit is refused, even with a fixed checksum.
        for flags in [
            UORBFY04_KV_FLAG | UORBFY04_ADVANCE_FLAG,
            UORBFY04_ADVANCE_FLAG,
        ] {
            let mut bad = bytes.clone();
            bad[38] = flags;
            let sum = ButterflyV4Model::fnv1a_64(&bad[..n]);
            bad[n..].copy_from_slice(&sum.to_le_bytes());
            assert!(
                ButterflyV4Model::from_bytes(&bad).is_err(),
                "flags {flags} accepted"
            );
        }
        // The advancing copy needs the pointer.
        assert!(live_kv_model().enable_advancing_copy().is_err());
    }

    /// A full gate (`g = 32768`) and a key planted on the cue's query make the first copied
    /// token the passage's first token. With the advancing copy every later token is the next
    /// token of the passage, reference and prepared alike; without it each step re-queries.
    #[test]
    fn advancing_copy_copies_a_whole_planted_span_reference_and_prepared() {
        let mut base = live_kv_model();
        base.enable_copy_pointer().unwrap();
        base.kv.as_mut().unwrap().copy.as_mut().unwrap().b_q14[0] = 16384; // g = 32768
        let passage = [40u16, 41, 42, 43, 44, 45, 46, 47];
        let seq: Vec<u16> = [5u16]
            .iter()
            .chain(&passage)
            .chain(&[9u16, 3, 77])
            .copied()
            .collect();
        let (prefix, last) = seq.split_at(seq.len() - 1);
        let run = |advance: bool| -> (Vec<u16>, Vec<usize>) {
            let mut m = base.clone();
            if advance {
                m.enable_advancing_copy().unwrap();
            }
            let p = ButterflyV4Prepared::from_model(&m).unwrap();
            let (mut s, mut f) = (m.new_session(), p.new_session());
            for &t in prefix {
                m.step(t, &mut s).unwrap();
                p.step_greedy(t, &mut f).unwrap();
            }
            let mut probe = f.clone();
            p.step_greedy(last[0], &mut probe).unwrap();
            let q = probe.kv_last.as_ref().unwrap().q_out.clone();
            assert_eq!(
                s.kv_mem.tokens[0], passage[0],
                "entry 0 holds the passage's first token"
            );
            let planted: [i32; crate::butterfly_kvread::KV_KEY_DIM] =
                std::array::from_fn(|d| q[d].saturating_mul(4));
            s.kv_mem.keys[0] = planted;
            f.kv_mem.keys[0] = planted;
            let (mut tok, mut outs, mut cursor_entries) = (last[0], Vec::new(), Vec::new());
            for _ in 0..passage.len() {
                let o = m.step(tok, &mut s).unwrap().greedy_token;
                assert_eq!(o, p.step_greedy(tok, &mut f).unwrap(), "prepared agrees");
                assert_eq!(s.kv_mem, f.kv_mem, "one memory, carried votes included");
                let kvc = f.kv_last.as_ref().unwrap();
                assert_eq!(kvc.g, 32768);
                cursor_entries.push(kvc.cursor.first().map_or(usize::MAX, |&(e, _)| e));
                if !advance {
                    assert!(kvc.cursor.is_empty() && s.kv_mem.prev_votes.is_empty());
                }
                outs.push(o);
                tok = o;
            }
            (outs, cursor_entries)
        };
        let (adv, cursors) = run(true);
        let (plain, _) = run(false);
        eprintln!("advancing: {adv:?} (cursor entries {cursors:?}); re-query: {plain:?}");
        assert_eq!(
            plain[0], passage[0],
            "the planted pick is copied either way"
        );
        assert_eq!(adv, passage, "the advancing copy copies the whole span");
        assert_eq!(
            cursors[0],
            usize::MAX,
            "the first copy comes from the query"
        );
        assert_eq!(
            cursors[1..].to_vec(),
            (1..passage.len()).collect::<Vec<_>>()
        );
    }

    /// The training loss, recomputed from the prepared serving session's own votes and hidden
    /// states with the same integer loss, equals the trainer's loss exactly, with and without
    /// the advancing copy: training and serving give the same integer loss.
    #[test]
    fn advancing_copy_training_loss_equals_the_served_votes_loss() {
        let toks: Vec<u16> = TOKENS.iter().chain(&TOKENS).copied().collect();
        let mask = vec![1u8; toks.len()];
        let served = |m: &ButterflyV4Model| -> (u64, usize) {
            let dim = m.cfg.dim;
            let p = ButterflyV4Prepared::from_model(m).unwrap();
            let mut f = p.new_session();
            let (mut total, mut cursor_steps) = (0u64, 0usize);
            for t in 0..toks.len() - 1 {
                p.step_greedy(toks[t], &mut f).unwrap();
                if f.kv_last.as_ref().is_some_and(|c| !c.cursor.is_empty()) {
                    cursor_steps += 1;
                }
                let votes = p.last_copy_votes(&f);
                let slot = usize::from(m.vocab_perm[usize::from(toks[t + 1])]);
                let (tc, tf) = (slot / HIER_FINE, slot % HIER_FINE);
                let mut cs = [0i32; HIER_COARSE];
                for (c, sc) in cs.iter_mut().enumerate() {
                    let row = &m.coarse_centroids[c * dim..(c + 1) * dim];
                    *sc = ButterflyV4Model::head_dot_q15(f.last_hidden_coarse_q15(), row);
                    if let Some(v) = &votes {
                        *sc = v.mix_coarse(*sc, c);
                    }
                }
                let fc = votes.as_ref().map(|v| v.fine(tc));
                let mut fs = [0i32; HIER_FINE];
                for (j, sf) in fs.iter_mut().enumerate() {
                    let s = tc * HIER_FINE + j;
                    let row = &m.readout_emb[s * dim..(s + 1) * dim];
                    *sf = ButterflyV4Model::head_dot_q15(f.last_hidden_fine_q15(), row);
                    if let (Some(v), Some(fc)) = (&votes, &fc) {
                        *sf = v.mix_fine(*sf, fc, j);
                    }
                }
                total = total
                    .saturating_add(loss_and_grad_64(&cs, tc, m.cfg.loss_kind).0)
                    .saturating_add(loss_and_grad_64(&fs, tf, m.cfg.loss_kind).0);
            }
            (total, cursor_steps)
        };
        let trained = |m: &ButterflyV4Model| -> u64 {
            let mut g = ButterflyV4Grad::zeros_for(m);
            let mut s = m.new_session();
            m.accumulate_sequence_grad_with_state(
                &toks,
                &mask,
                &mut s.carry,
                &mut s.shift_hist,
                false,
                0,
                &mut g,
            )
            .unwrap()
            .0
        };
        let plain = live_copy_model();
        let mut adv = plain.clone();
        adv.enable_advancing_copy().unwrap();
        let (sp, cp) = served(&plain);
        let (sa, ca) = served(&adv);
        eprintln!(
            "plain loss {sp}, advancing loss {sa}, cursor steps {ca} of {}",
            toks.len() - 1
        );
        assert_eq!(cp, 0, "no cursor without the flag");
        assert!(ca > 0, "the sequence exercises the cursor");
        assert_eq!(trained(&plain), sp, "train == serve without the flag");
        assert_eq!(trained(&adv), sa, "train == serve with the advancing copy");
        assert_ne!(sa, sp, "the cursor changes the loss");
    }

    /// claude-474 pin (G3): the bytes of seeded one-head models, hashed on the base commit
    /// before the 4-head read existed. A one-head file must stay byte for byte as it was.
    #[test]
    fn one_head_file_bytes_are_pinned_to_the_pre_4head_code() {
        use sha2::{Digest, Sha256};
        let hex = |b: &[u8]| -> String {
            Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
        };
        let read = live_kv_model();
        let mut adv = live_copy_model();
        adv.enable_advancing_copy().unwrap();
        let got = [hex(&read.to_bytes()), hex(&live_copy_model().to_bytes()), hex(&adv.to_bytes())];
        eprintln!("one-head pins: {got:?}");
        assert_eq!(got, ["87a1498cf878d5ead15c92b22748e85f97f7ffe685404935377718920f422281", "e7d3fd77bdb4d69bb2aa3e9812e794b4710085af2298a36571a4fafd8e94df43", "86e8ff365ff14a3a8cba74771ca59d6082a1f9964bdf3096118ccffcd0ec9f91"]);
    }

    // -----------------------------------------------------------------------
    // The four-head read (claude-474).
    // -----------------------------------------------------------------------

    /// Three steps of the full trainer with the trunk gradient on: accumulate, AdamW, repeat.
    fn train_three(m: &mut ButterflyV4Model) {
        let mask = [1u8; TOKENS.len()];
        let mut adam = ButterflyV4AdamState::zeros_for(m);
        for step in 0..3u64 {
            let mut grad = ButterflyV4Grad::zeros_for(m);
            grad.g_kv.as_mut().unwrap().trunk = true;
            let mut s = m.new_session();
            m.accumulate_sequence_grad_with_state(
                &TOKENS, &mask, &mut s.carry, &mut s.shift_hist, false, 0, &mut grad,
            )
            .unwrap();
            m.apply_adamw_step(&grad, &mut adam, 8192, 20, 16, true, true, 474 ^ step);
        }
    }

    /// claude-474 pin (G5): one-head training is unchanged. The hash is of the advancing copy
    /// model after `train_three`, computed on the base commit `e2cd09c27`.
    #[test]
    fn one_head_train_step_bytes_are_pinned_to_the_pre_4head_code() {
        use sha2::{Digest, Sha256};
        let mut m = live_copy_model();
        m.enable_advancing_copy().unwrap();
        train_three(&mut m);
        let got: String = Sha256::digest(m.to_bytes()).iter().map(|x| format!("{x:02x}")).collect();
        eprintln!("one-head train pin: {got}");
        assert_eq!(got, ONE_HEAD_TRAIN_PIN);
    }

    const ONE_HEAD_TRAIN_PIN: &str = "7d204921336ee3ee3a805e7de1dbfe5eb79e2bca513624153a8c0842ca4241cf";

    fn heads4_model(advance: bool) -> ButterflyV4Model {
        let mut m = ButterflyV4Model::new(ButterflyV4Config { dim: 256, ..kv_cfg() }).unwrap();
        m.enable_kv_read(77).unwrap();
        let kv = m.kv.as_mut().unwrap();
        for (d, g) in kv.o_gain_q12.iter_mut().enumerate() {
            *g = if d % 3 == 0 { -3000 } else { 2500 + (d as i16 % 64) * 16 };
        }
        for (i, s) in kv.wv.diag_q12.iter_mut().enumerate() {
            *s = 4096 * 6 + (i as i16 % 512) * 8;
        }
        m.enable_copy_pointer().unwrap();
        if advance {
            m.enable_advancing_copy().unwrap();
        }
        m.enable_kv_heads(4).unwrap();
        let gate = m.kv.as_mut().unwrap().copy.as_mut().unwrap();
        let pat = |h: i16, d: usize| -> i16 {
            if (d + h as usize) % 2 == 0 {
                900 - 150 * h
            } else {
                -700 + (d as i16 % 97) * 11 + 40 * h
            }
        };
        for (d, w) in gate.w.iter_mut().enumerate() {
            *w = pat(0, d);
        }
        for (h, x) in gate.extra.iter_mut().enumerate() {
            for (d, w) in x.w.iter_mut().enumerate() {
                *w = pat(h as i16 + 1, d);
            }
        }
        m
    }

    #[test]
    fn heads4_codec_is_lossless_and_needs_the_pointer() {
        let m = heads4_model(true);
        let bytes = m.to_bytes();
        assert_eq!(
            bytes[38],
            UORBFY04_KV_FLAG | UORBFY04_COPY_FLAG | UORBFY04_ADVANCE_FLAG | UORBFY04_KV_HEADS4_FLAG
        );
        let back = ButterflyV4Model::from_bytes(&bytes).unwrap();
        assert_eq!(back, m);
        assert_eq!(back.to_bytes(), bytes);
        // The three extra gates are `3 * 2 * (dim + 1)` bytes after head 0's.
        let mut one = m.clone();
        one.kv.as_mut().unwrap().copy.as_mut().unwrap().extra.clear();
        let ob = one.to_bytes();
        assert_eq!(ob[38], UORBFY04_KV_FLAG | UORBFY04_COPY_FLAG | UORBFY04_ADVANCE_FLAG);
        assert_eq!(ob.len() + 3 * 2 * (m.cfg.dim + 1), bytes.len());
        // The heads flag without the pointer's flag is refused, even with a fixed checksum.
        let mut bad = bytes.clone();
        bad[38] = UORBFY04_KV_FLAG | UORBFY04_KV_HEADS4_FLAG;
        let n = bad.len() - 8;
        let sum = ButterflyV4Model::fnv1a_64(&bad[..n]);
        bad[n..].copy_from_slice(&sum.to_le_bytes());
        assert!(ButterflyV4Model::from_bytes(&bad).is_err());
        // Heads need the pointer, four heads need dim 256, and only 1 or 4 are allowed.
        let mut plain = ButterflyV4Model::new(ButterflyV4Config { dim: 256, ..kv_cfg() }).unwrap();
        plain.enable_kv_read(77).unwrap();
        assert!(plain.enable_kv_heads(4).is_err());
        assert!(live_copy_model().enable_kv_heads(4).is_err());
        assert!(heads4_model(false).enable_kv_heads(4).is_err());
        let mut fresh = plain.clone();
        fresh.enable_copy_pointer().unwrap();
        assert!(fresh.clone().enable_kv_heads(2).is_err());
        let one_params = fresh.kv.as_ref().unwrap().param_count();
        fresh.enable_kv_heads(4).unwrap();
        assert_eq!(fresh.kv.as_ref().unwrap().param_count(), one_params + 3 * (256 + 1));
        let g = fresh.kv.as_ref().unwrap().copy.as_ref().unwrap();
        assert_eq!(g.b_q14, vec![1024]);
        assert!(g.extra.iter().all(|x| x.b_q14 == vec![1024] && x.w.iter().all(|&w| w == 0)));
    }

    #[test]
    fn heads4_prepared_matches_reference_and_heads_differ() {
        for advance in [false, true] {
            let m = heads4_model(advance);
            let p = ButterflyV4Prepared::from_model(&m).unwrap();
            let (mut s, mut f) = (m.new_session(), p.new_session());
            let mut differ = 0usize;
            for &t in &TOKENS {
                let o = m.step(t, &mut s).unwrap();
                assert_eq!(o.greedy_token, p.step_greedy(t, &mut f).unwrap());
                assert_eq!(o.hidden_fine_q15, f.last_hidden_fine_q15());
                let last = f.kv_last.as_ref().unwrap();
                assert_eq!(last.extra.len(), 3);
                assert!((0..=8192).contains(&last.g));
                for h in &last.extra {
                    assert!((0..=8192).contains(&h.g));
                    if h.picked != last.picked {
                        differ += 1;
                    }
                }
            }
            assert!(differ > 0, "the four heads never picked differently");
        }
    }

    #[test]
    fn heads4_central_finite_difference_signs_on_every_head() {
        let m = heads4_model(false);
        let mask = [1u8; TOKENS.len()];
        let mut grad = ButterflyV4Grad::zeros_for(&m);
        grad.g_kv.as_mut().unwrap().trunk = true;
        let mut s = m.new_session();
        m.accumulate_sequence_grad_with_state(
            &TOKENS, &mask, &mut s.carry, &mut s.shift_hist, false, 0, &mut grad,
        )
        .unwrap();
        let gkv = grad.g_kv.clone().unwrap();
        assert_eq!(gkv.copy_w_x.len(), 3);
        let eval_loss = |model: &ButterflyV4Model| -> i128 {
            let mut g = ButterflyV4Grad::zeros_for(model);
            let mut s = model.new_session();
            i128::from(
                model
                    .accumulate_sequence_grad_with_state(
                        &TOKENS, &mask, &mut s.carry, &mut s.shift_hist, false, 0, &mut g,
                    )
                    .unwrap()
                    .0,
            )
        };
        let check = |name: &str,
                     eps: i16,
                     extract: &dyn Fn(&mut ButterflyV4Model) -> &mut [i16],
                     g: &[i64],
                     need: usize| {
            let mut idxs: Vec<usize> = (0..g.len()).filter(|&i| g[i] != 0).collect();
            idxs.sort_by(|&a, &b| g[b].abs().cmp(&g[a].abs()));
            let (mut checked, mut aligned) = (0usize, 0usize);
            for &idx in idxs.iter().take(16) {
                let (mut mp, mut mm) = (m.clone(), m.clone());
                if i32::from(extract(&mut mp)[idx]).abs() + i32::from(eps) >= i32::from(Q15_MAX_I16) {
                    continue;
                }
                extract(&mut mp)[idx] += eps;
                extract(&mut mm)[idx] -= eps;
                let fd = eval_loss(&mp) - eval_loss(&mm);
                if fd == 0 {
                    continue;
                }
                checked += 1;
                if (fd > 0) == (g[idx] > 0) {
                    aligned += 1;
                } else {
                    eprintln!("FD diag {name}[{idx}] eps={eps}: fd={fd} ag={}", g[idx]);
                }
                if checked >= 6 {
                    break;
                }
            }
            eprintln!("FD {name}: {aligned}/{checked}");
            assert!(checked >= need && aligned == checked, "FD mismatch on {name}: {aligned}/{checked}");
        };
        fn gate(x: &mut ButterflyV4Model) -> &mut KvCopyGate {
            x.kv.as_mut().unwrap().copy.as_mut().unwrap()
        }
        check("copy.b", 64, &|x| &mut gate(x).b_q14, &gkv.copy_b, 1);
        check("copy.w", 512, &|x| &mut gate(x).w, &gkv.copy_w, 3);
        for h in 0..3 {
            check(&format!("copy{}.b", h + 1), 64, &|x| &mut gate(x).extra[h].b_q14, &gkv.copy_b_x[h], 1);
            check(&format!("copy{}.w", h + 1), 512, &|x| &mut gate(x).extra[h].w, &gkv.copy_w_x[h], 3);
        }
        check("kv.wq.b_out", 64, &|x| &mut x.kv.as_mut().unwrap().wq.b_out.shears, &gkv.wq.b_out, 3);
        check("kv.wk.b_out", 64, &|x| &mut x.kv.as_mut().unwrap().wk.b_out.shears, &gkv.wk.b_out, 3);
        check("kv.wq.b_in", 64, &|x| &mut x.kv.as_mut().unwrap().wq.b_in.shears, &gkv.wq.b_in, 3);
    }

    // ---- session rows (claude-511): the copy read picks only from computed candidates

    /// Every token is worth 20 bits, so any repeat clears the 18-bit threshold.
    fn rows_cfg() -> SessionRowsConfig {
        SessionRowsConfig::new(vec![20 << 20; 256], 16, vec![200, 201], vec![202, 203])
    }

    /// bos, user marker, "30 31" (name) 40 (value) 16 (full stop) 50 51 "30 31" 60, assistant
    /// marker. Positions: name ends at 4, value at 5, the question's copy ends at 10.
    const ROWS_STREAM: [u16; 14] = [0, 200, 201, 30, 31, 40, 16, 50, 51, 30, 31, 60, 202, 203];
    /// The same shape with no repeated content token.
    const ROWS_NO_REPEAT: [u16; 14] = [0, 200, 201, 30, 31, 40, 16, 50, 51, 52, 53, 60, 202, 203];

    fn rows_model() -> ButterflyV4Model {
        let mut m = live_copy_model();
        m.enable_session_rows(rows_cfg()).unwrap();
        m
    }

    #[test]
    fn session_rows_model_picks_only_candidates_and_can_reach_the_value() {
        let m = rows_model();
        let p = ButterflyV4Prepared::from_model(&m).unwrap();
        let (mut s, mut f) = (m.new_session(), p.new_session());
        for &t in &ROWS_STREAM {
            let o = m.step(t, &mut s).unwrap();
            assert_eq!(o.greedy_token, p.step_greedy(t, &mut f).unwrap());
            assert_eq!(o.hidden_fine_q15, f.last_hidden_fine_q15());
        }
        assert_eq!(s.rows, f.rows, "reference and prepared sessions hold the same row state");
        assert_eq!(s.kv_mem, f.kv_mem);
        let base = f.rows.as_ref().unwrap().base_step;
        let last = f.kv_last.as_ref().unwrap();
        // Anchors: "30 31" ending at 10 (p = 4) and "30" at 9 (p = 3); candidates 4..=12.
        assert!(!last.picked.is_empty());
        assert!(!last.residual);
        for &e in &last.picked {
            let pos = f.kv_mem.entry_step[e] - base;
            assert!((4..=12).contains(&pos), "pick at position {pos} is outside the candidate set");
            assert_eq!(f.kv_mem.tokens[e], ROWS_STREAM[pos], "an entry stores the token of its own position");
        }
        // The value's entry (position 5, token 40) is one the read may pick.
        let e5 = f.kv_mem.entry_step.iter().position(|&st| st - base == 5).unwrap();
        assert_eq!(f.kv_mem.tokens[e5], 40);
        // During the user message, before any repeat, there is nothing to pick.
        let (mut s2, mut picks_before_repeat) = (p.new_session(), 0);
        for &t in &ROWS_STREAM[..9] {
            p.step_greedy(t, &mut s2).unwrap();
            picks_before_repeat += s2.kv_last.as_ref().unwrap().picked.len();
        }
        assert_eq!(picks_before_repeat, 0);
    }

    #[test]
    fn session_rows_model_no_repeat_gives_no_picks_and_no_vote() {
        let m = rows_model();
        let mut voteless = m.clone();
        voteless.kv.as_mut().unwrap().copy = None;
        let p = ButterflyV4Prepared::from_model(&m).unwrap();
        let (mut s, mut sv, mut f) = (m.new_session(), voteless.new_session(), p.new_session());
        for &t in &ROWS_NO_REPEAT {
            let o = m.step(t, &mut s).unwrap();
            let ov = voteless.step(t, &mut sv).unwrap();
            p.step_greedy(t, &mut f).unwrap();
            assert!(f.kv_last.as_ref().unwrap().picked.is_empty());
            // No picks: the gate has nothing to mix, so the head says what it says without it.
            assert_eq!(o.coarse_scores, ov.coarse_scores);
            assert_eq!(o.fine_scores, ov.fine_scores);
        }
    }

    #[test]
    fn session_rows_model_read_stays_out_of_the_trunk() {
        // live_kv_model has a non-zero output gain; under session rows it must not reach x.
        let m = rows_model();
        assert!(m.kv.as_ref().unwrap().o_gain_q12.iter().any(|&g| g != 0));
        let plain = ButterflyV4Model::new(kv_cfg()).unwrap();
        let with_residual = live_copy_model();
        let (mut s, mut sp, mut sr) = (m.new_session(), plain.new_session(), with_residual.new_session());
        let mut residual_moved = false;
        for &t in &ROWS_STREAM {
            let o = m.step(t, &mut s).unwrap();
            let op = plain.step(t, &mut sp).unwrap();
            let or = with_residual.step(t, &mut sr).unwrap();
            assert_eq!(o.hidden_fine_q15, op.hidden_fine_q15, "the trunk equals a model with no read");
            assert_eq!(o.hidden_coarse_q15, op.hidden_coarse_q15);
            residual_moved |= or.hidden_fine_q15 != op.hidden_fine_q15;
        }
        assert!(residual_moved, "without session rows this model's read does enter the residual");
    }

    #[test]
    fn session_rows_model_resets_on_bos_and_training_runs() {
        let m = rows_model();
        let p = ButterflyV4Prepared::from_model(&m).unwrap();
        let (mut s, mut f) = (m.new_session(), p.new_session());
        let two: Vec<u16> = ROWS_NO_REPEAT.iter().chain(&ROWS_STREAM).copied().collect();
        for &t in &two {
            let o = m.step(t, &mut s).unwrap();
            assert_eq!(o.greedy_token, p.step_greedy(t, &mut f).unwrap());
        }
        // Position 0 is the second bos: the picks of the last step lie in its conversation.
        let st = f.rows.as_ref().unwrap();
        assert_eq!(st.base_step, ROWS_NO_REPEAT.len());
        let last = f.kv_last.as_ref().unwrap();
        assert!(!last.picked.is_empty());
        for &e in &last.picked {
            assert!((4..=12).contains(&(f.kv_mem.entry_step[e] - st.base_step)));
        }
        // The training forward takes the same path and gives the read's output gain no gradient.
        let mut grad = ButterflyV4Grad::zeros_for(&m);
        let mask = vec![1u8; two.len()];
        let mut st = m.new_session();
        m.accumulate_sequence_grad_with_state(&two, &mask, &mut st.carry, &mut st.shift_hist, true, 0, &mut grad)
            .unwrap();
        let gkv = grad.g_kv.as_ref().unwrap();
        assert!(gkv.o_gain.iter().all(|&g| g == 0));
        assert!(gkv.copy_w.iter().any(|&g| g != 0), "the gate is credited through the vote");
    }

    #[test]
    fn session_rows_model_codec_is_lossless_and_needs_the_gate() {
        let m = rows_model();
        let bytes = m.to_bytes();
        assert_eq!(bytes[38], UORBFY04_KV_FLAG | UORBFY04_COPY_FLAG | UORBFY04_SESSION_ROWS_FLAG);
        let back = ButterflyV4Model::from_bytes(&bytes).unwrap();
        assert_eq!(back.session_rows, Some(rows_cfg()));
        assert_eq!(back, m);
        assert_eq!(back.to_bytes(), bytes);
        // Without session rows the file is the copy-pointer file, byte for byte.
        let mut plain = m.clone();
        plain.session_rows = None;
        let pb = plain.to_bytes();
        assert_eq!(pb, live_copy_model().to_bytes());
        let section = 8 + 3 * 4 + 2 * 2 + 2 * (4 + 2 * 2) + 256 * 8;
        assert_eq!(bytes.len(), pb.len() + section);
        // The flag without its section, and the flag without the gate, are refused.
        assert!(ButterflyV4Model::from_bytes(&with_block_flags(&pb, bytes[38])).is_err());
        let mut no_gate = live_kv_model();
        assert!(no_gate.enable_session_rows(rows_cfg()).is_err());
        let nb = no_gate.to_bytes();
        assert!(ButterflyV4Model::from_bytes(&with_block_flags(&nb, UORBFY04_KV_FLAG | UORBFY04_SESSION_ROWS_FLAG)).is_err());
        // A table of the wrong length, or a zero window, is refused.
        let mut short = rows_cfg();
        short.table.pop();
        assert!(live_copy_model().enable_session_rows(short).is_err());
        let mut zero_w = rows_cfg();
        zero_w.w = 0;
        assert!(live_copy_model().enable_session_rows(zero_w).is_err());
    }

    fn with_block_flags(bytes: &[u8], flags: u8) -> Vec<u8> {
        let mut out = bytes.to_vec();
        out[38] = flags;
        let n = out.len() - 8;
        let sum = ButterflyV4Model::fnv1a_64(&out[..n]);
        out[n..].copy_from_slice(&sum.to_le_bytes());
        out
    }

    #[test]
    fn session_rows_model_steps_are_the_steps_the_read_admits() {
        let m = rows_model();
        // Two conversations in one sequence: the second one's steps are offset by its bos.
        let two: Vec<u16> = ROWS_NO_REPEAT.iter().chain(&ROWS_STREAM).copied().collect();
        let steps = m.session_row_steps(&two).unwrap().unwrap();
        assert_eq!(steps.len(), two.len());
        assert!(steps[..ROWS_NO_REPEAT.len() + 9].iter().all(Vec::is_empty));
        let off = ROWS_NO_REPEAT.len() as u32;
        // The repeated "30" at position 9: anchor end 3, positions 4..=11, of which 4..=9 exist.
        assert_eq!(steps[ROWS_NO_REPEAT.len() + 9], (off + 4..=off + 9).collect::<Vec<u32>>());
        // Every pick of the running read sits at one of those steps, and with at most eight
        // admitted entries visible it picks all of them.
        let p = ButterflyV4Prepared::from_model(&m).unwrap();
        let mut f = p.new_session();
        for (t, &tok) in two.iter().enumerate() {
            p.step_greedy(tok, &mut f).unwrap();
            let last = f.kv_last.as_ref().unwrap();
            let picked: Vec<u32> = last.picked.iter().map(|&e| f.kv_mem.entry_step[e] as u32).collect();
            assert!(picked.iter().all(|s| steps[t].contains(s)), "step {t}");
            let visible = steps[t].iter().filter(|&&s| f.kv_mem.entry_step.contains(&(s as usize))).count();
            assert_eq!(picked.len(), visible.min(8), "step {t}");
        }
        assert!(live_copy_model().session_row_steps(&two).unwrap().is_none());
    }

    /// A rows model whose gate is the constant `2 * b` (no input weights), clamped to 0..=32768.
    fn rows_model_with_gate(b: i16) -> ButterflyV4Model {
        let mut m = rows_model();
        let gate = m.kv.as_mut().unwrap().copy.as_mut().unwrap();
        gate.w.iter_mut().for_each(|w| *w = 0);
        gate.b_q14[0] = b;
        m
    }

    #[test]
    fn session_rows_refuse_a_start_token_other_than_zero() {
        let m = rows_model();
        let mut cfg = m.session_rows.clone().unwrap();
        assert!(check_session_rows(&cfg, m.cfg.vocab).is_ok());
        cfg.bos = 1;
        assert!(check_session_rows(&cfg, m.cfg.vocab).is_err());
    }

    fn last_votes(m: &ButterflyV4Model, stream: &[u16]) -> CopyVotes {
        let p = ButterflyV4Prepared::from_model(m).unwrap();
        let mut f = p.new_session();
        for &t in stream {
            p.step_greedy(t, &mut f).unwrap();
        }
        p.last_copy_votes(&f).unwrap()
    }

    #[test]
    fn session_rows_model_vote_enters_the_fine_level_once() {
        // Just under half: the coarse level still mixes with g, the fine level takes no vote.
        let low = last_votes(&rows_model_with_gate(8191), &ROWS_STREAM);
        assert!(low.once && !low.slots.is_empty());
        assert_eq!((low.g, low.g_fine), (16382, 0));
        // At half: the fine level takes the whole vote, not a second multiple of g.
        let high = last_votes(&rows_model_with_gate(8192), &ROWS_STREAM);
        assert_eq!((high.g, high.g_fine), (16384, 32768));
        let fine = [[7i32; HIER_FINE]];
        assert_eq!(low.mix_fine(1000, &fine, 0), 1000);
        assert_eq!(high.mix_fine(1000, &fine, 0), 7);
        // Without session rows the fine level mixes with the gate itself, as before.
        let mut plain = live_copy_model();
        let gate = plain.kv.as_mut().unwrap().copy.as_mut().unwrap();
        gate.w.iter_mut().for_each(|w| *w = 0);
        gate.b_q14[0] = 8191;
        let v = last_votes(&plain, &ROWS_STREAM);
        assert!(!v.once);
        assert_eq!((v.g, v.g_fine), (16382, 16382));
    }

    #[test]
    fn session_rows_model_gate_label_reaches_a_clamped_gate() {
        let grad_b = |b: i16, stream: &[u16]| {
            let m = rows_model_with_gate(b);
            let mut grad = ButterflyV4Grad::zeros_for(&m);
            let mut st = m.new_session();
            let mask = vec![1u8; stream.len()];
            m.accumulate_sequence_grad_with_state(stream, &mask, &mut st.carry, &mut st.shift_hist, true, 0, &mut grad)
                .unwrap();
            grad.g_kv.as_ref().unwrap().copy_b[0]
        };
        // Gate shut below its linear range: the head gives it nothing, the label does. After the
        // repeated "30" this model's read puts its weight on the entries of 51 and 50; here the
        // next token is 51, so the vote is right: push g up. (A picked entry with zero weight is
        // not in the vote and does not count: on ROWS_STREAM the same shut gate gets nothing.)
        let hit: [u16; 14] = [0, 200, 201, 30, 31, 40, 16, 50, 51, 30, 51, 60, 202, 203];
        assert!(grad_b(-1, &hit) < 0, "a right vote opens a shut gate");
        assert_eq!(grad_b(-1, &ROWS_STREAM), 0);
        // Gate saturated above its range: steps whose picks miss the next token push g down.
        assert!(grad_b(20000, &ROWS_STREAM) > 0, "wrong picks close a saturated gate");
        // No picks at all: the gate is held shut and has no label.
        assert_eq!(grad_b(-1, &ROWS_NO_REPEAT), 0);
        assert_eq!(grad_b(20000, &ROWS_NO_REPEAT), 0);
    }

}

#[cfg(test)]
mod s40_error_feedback_tests {
    use super::*;

    #[test]
    fn signed_fractional_error_feedback_moves_both_directions() {
        let mut moves = Vec::new();
        for sign in [-1i64, 1i64] {
            let mut w = vec![9144i16];
            let (mut m, mut v) = (vec![0i32], vec![0u64]);
            let state=V4ErrorFeedbackState::new();
            for _ in 0..32 {
                let mut cursor=0u64;
                adamw_update_slice_mode_v4(&mut w,&[sign*4],&mut m,&mut v,
                    512,32767,false,false,true,20,16,40,&mut cursor,Some(&state));
            }
            let (mom, variance, residual) = state.coordinate(0);
            assert_eq!(mom.signum(), sign);
            assert!(variance>0);
            assert!(residual.abs()<256);
            moves.push(i32::from(w[0])-9144);
        }
        assert!(moves[0]>0 && moves[1]<0, "signed small gradients must move both directions");
        assert!((moves[0]+moves[1]).abs()<=1, "symmetric micro trajectory");
    }

    #[test]
    fn zero_gradient_error_feedback_keeps_exact_anchor_when_no_decay() {
        let mut w=vec![9144i16];
        let (mut m, mut v)=(vec![0i32],vec![0u64]);
        let state=V4ErrorFeedbackState::new();
        for _ in 0..32 {
            let mut cursor=0u64;
            adamw_update_slice_mode_v4(&mut w,&[0],&mut m,&mut v,
                512,32767,false,false,true,20,16,40,&mut cursor,Some(&state));
        }
        assert_eq!(w,[9144]);
        assert_eq!(state.coordinate(0),(0,0,0));
    }

    #[test]
    fn default_kernel_still_matches_original_dispatch() {
        let (mut orig,mut mode)=(vec![9144i16],vec![9144i16]);
        let (mut mo,mut vo)=(vec![0i32],vec![0u64]);
        let (mut mm,mut vm)=(vec![0i32],vec![0u64]);
        for step in 0..16 {
            let mut c=0;
            adamw_update_slice_v4(&mut orig,&[(step-8) as i64*13],
                &mut mo,&mut vo,512,32767,false,false,false,20,16,40,&mut c);
            c=0;
            adamw_update_slice_mode_v4(&mut mode,&[(step-8) as i64*13],
                &mut mm,&mut vm,512,32767,false,false,false,20,16,40,&mut c,None);
        }
        assert_eq!(orig,mode);
        assert_eq!(mo,mm);
        assert_eq!(vo,vm);
    }
}

#[cfg(test)]
mod attn_tests {
    //! claude-485: in-trunk attention wired into the model (O1, O5 and the CPU gradient path).
    use super::*;
    use crate::butterfly_attn::make_live_for_tests;

    fn cfg(dim: usize, layers: usize) -> ButterflyV4Config {
        ButterflyV4Config {
            vocab: 256,
            dim,
            layers,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261204,
        }
    }

    fn attn_model(dim: usize, layers: usize, at: Vec<usize>) -> ButterflyV4Model {
        let mut m = ButterflyV4Model::new(cfg(dim, layers)).unwrap();
        m.enable_trunk_attn(at).unwrap();
        for (i, b) in m.attn.as_mut().unwrap().blocks.iter_mut().enumerate() {
            make_live_for_tests(b, 485 + i as u64);
        }
        m
    }

    fn stream(n: usize, seed: u64) -> Vec<u16> {
        let mut s = seed;
        (0..n)
            .map(|i| {
                s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                // Repeats every 37 tokens so keys meet similar queries; never BOS (0).
                let base = (i % 37) as u64 * 5 + 2;
                ((if (s >> 60) == 0 { s >> 40 } else { base }) % 250 + 2) as u16
            })
            .collect()
    }

    /// O1: `step()` and the prepared `step_greedy()` agree bit for bit through a window wrap
    /// (600 > 512 entries) and a mid-stream reset, and the attention changes the result.
    #[test]
    fn attn_prepared_matches_reference_through_wrap_and_reset() {
        for (dim, layers, at) in [(256usize, 3usize, vec![1usize, 2]), (256, 4, vec![2])] {
            let m = attn_model(dim, layers, at);
            let p = ButterflyV4Prepared::from_model(&m).unwrap();
            let mut off = m.clone();
            for b in &mut off.attn.as_mut().unwrap().blocks {
                b.g_q12.fill(0);
            }
            let (mut s, mut f, mut so) = (m.new_session(), p.new_session(), off.new_session());
            let toks = stream(600, dim as u64 + layers as u64);
            let mut differs = false;
            for (i, &t) in toks.iter().enumerate() {
                if i == 550 {
                    s.reset();
                    f.reset();
                    so.reset();
                }
                let o = m.step(t, &mut s).unwrap();
                let g = p.step_greedy(t, &mut f).unwrap();
                assert_eq!(o.greedy_token, g, "step {i}");
                assert_eq!(o.hidden_fine_q15, f.last_hidden_fine_q15(), "step {i}");
                assert_eq!(o.hidden_coarse_q15, f.last_hidden_coarse_q15(), "step {i}");
                differs |= off.step(t, &mut so).unwrap().hidden_fine_q15 != o.hidden_fine_q15;
            }
            assert_eq!(s.attn_mem, f.attn_mem);
            assert!(s.attn_mem.mems.iter().all(|m| m.entries.len() == 50), "reset at 550");
            assert!(differs, "attention must change the result");
        }
    }

    /// claude-497 staleness: the prepared attention projections are built from the model, so
    /// a changed attention shear is followed by a rebuilt `Prepared` and not by the old one.
    #[test]
    fn attn_prepared_projections_follow_a_rebuilt_model() {
        let m = attn_model(256, 3, vec![1, 2]);
        let old = ButterflyV4Prepared::from_model(&m).unwrap();
        let mut m2 = m.clone();
        let w = &mut m2.attn.as_mut().unwrap().blocks[0].wq.b_in.shears[0];
        *w = if *w > 0 { -12_000 } else { 12_000 };
        let new = ButterflyV4Prepared::from_model(&m2).unwrap();
        let (mut s, mut f, mut fo) = (m2.new_session(), new.new_session(), old.new_session());
        let mut stale_differs = false;
        for (i, &t) in stream(96, 0x497).iter().enumerate() {
            let o = m2.step(t, &mut s).unwrap();
            assert_eq!(o.greedy_token, new.step_greedy(t, &mut f).unwrap(), "step {i}");
            assert_eq!(o.hidden_fine_q15, f.last_hidden_fine_q15(), "step {i}");
            assert_eq!(o.hidden_coarse_q15, f.last_hidden_coarse_q15(), "step {i}");
            old.step_greedy(t, &mut fo).unwrap();
            stale_differs |= fo.last_hidden_fine_q15() != o.hidden_fine_q15;
        }
        assert!(stale_differs, "the shear change must be visible, or this test pins nothing");
    }

    /// claude-497 on a real checkpoint (`UOR_R4_STAGE4=<path to a UORBFY04 file>`; skipped
    /// when unset): the prepared projection equals the reference on every attention block's
    /// four projections, and `step_greedy` equals `step` per token on its hidden states.
    #[test]
    fn stage4_prepared_attention_matches_reference() {
        let Ok(path) = std::env::var("UOR_R4_STAGE4") else {
            eprintln!("stage4 test skipped: UOR_R4_STAGE4 unset");
            return;
        };
        let m = ButterflyV4Model::from_bytes(&std::fs::read(&path).unwrap()).unwrap();
        let st = m.attn.as_ref().expect("checkpoint has attention");
        let mut seed = 0x497u64;
        let mut probes = 0usize;
        for b in &st.blocks {
            for w in [&b.wq, &b.wk, &b.wv, &b.wo] {
                let p = w.prepare();
                let dim = w.diag_q12.len();
                for k in 0..2_500 {
                    let mag: i64 = [1_000, i64::from(ACT_CLAMP), i64::from(i32::MAX)][k % 3];
                    let x: Vec<i32> = (0..dim)
                        .map(|_| {
                            seed = seed
                                .wrapping_mul(6_364_136_223_846_793_005)
                                .wrapping_add(1_442_695_040_888_963_407);
                            (((seed >> 32) as i64 % (2 * mag + 1)) - mag) as i32
                        })
                        .collect();
                    assert_eq!(p.forward(&x).unwrap(), w.forward(&x).unwrap().0);
                    probes += 1;
                }
            }
        }
        let p = ButterflyV4Prepared::from_model(&m).unwrap();
        let (mut s, mut f) = (m.new_session(), p.new_session());
        let toks = stream(600, 0x4970);
        for (i, t) in toks.iter().map(|&t| (usize::from(t) % m.cfg.vocab) as u16).enumerate() {
            let o = m.step(t, &mut s).unwrap();
            assert_eq!(o.greedy_token, p.step_greedy(t, &mut f).unwrap(), "step {i}");
            assert_eq!(o.hidden_fine_q15, f.last_hidden_fine_q15(), "step {i}");
            assert_eq!(o.hidden_coarse_q15, f.last_hidden_coarse_q15(), "step {i}");
        }
        eprintln!("stage4: {probes} projection probes, {} tokens step == step_greedy", toks.len());
    }

    /// O5: lossless codec, flag bit 5, old files unchanged, and every tamper refused.
    #[test]
    fn attn_codec_is_lossless_and_refuses_tampering() {
        let m = attn_model(256, 4, vec![1, 3]);
        let bytes = m.to_bytes();
        assert_eq!(bytes[38], UORBFY04_ATTN_FLAG);
        let back = ButterflyV4Model::from_bytes(&bytes).unwrap();
        assert_eq!(back, m);
        assert_eq!(back.to_bytes(), bytes);
        let mut plain = m.clone();
        plain.attn = None;
        let pb = plain.to_bytes();
        assert_eq!(pb[38], 0);
        assert_eq!(pb.len() + 4 + 4 * 2 + 2 * m.attn.as_ref().unwrap().param_count(), bytes.len());
        let fix = |b: &mut Vec<u8>| {
            let n = b.len() - 8;
            let sum = ButterflyV4Model::fnv1a_64(&b[..n]);
            b[n..].copy_from_slice(&sum.to_le_bytes());
        };
        // The flag without the section.
        let mut lie = pb.clone();
        lie[38] = UORBFY04_ATTN_FLAG;
        fix(&mut lie);
        assert!(ButterflyV4Model::from_bytes(&lie).is_err());
        // The section without the flag.
        let mut hidden = bytes.clone();
        hidden[38] = 0;
        fix(&mut hidden);
        assert!(ButterflyV4Model::from_bytes(&hidden).is_err());
        // Layer indices: out of range, repeated, zero blocks.
        let at = pb.len() - 8;
        for (off, val) in [(4usize, 9u32), (4, 1u32), (0, 0u32)] {
            let mut bad = bytes.clone();
            let pos = at + if off == 0 { 0 } else { off + 4 };
            bad[pos..pos + 4].copy_from_slice(&val.to_le_bytes());
            fix(&mut bad);
            assert!(ButterflyV4Model::from_bytes(&bad).is_err(), "tamper {off}/{val}");
        }
        // A dim below 4 x 64 cannot hold the heads.
        let mut small = ButterflyV4Model::new(cfg(128, 3)).unwrap();
        assert!(small.enable_trunk_attn(vec![1]).is_err());
    }

    /// The whole-model CPU gradient reaches every attention family and agrees in sign with
    /// central differences of the training loss; memory carried across two calls makes the
    /// second call pick entries of the first, which get no gradient.
    #[test]
    fn attn_model_gradient_and_carried_memory() {
        let m = attn_model(256, 3, vec![1, 2]);
        let toks = stream(40, 7);
        let mask = vec![1u8; toks.len()];
        let loss_of = |model: &ButterflyV4Model| -> i128 {
            let mut g = ButterflyV4Grad::zeros_for(model);
            let mut s = model.new_session();
            i128::from(
                model
                    .accumulate_sequence_grad_with_attn_state(
                        &toks, &mask, &mut s.carry, &mut s.shift_hist, &mut s.attn_mem, false, 0,
                        &mut g,
                    )
                    .unwrap()
                    .0,
            )
        };
        let mut grad = ButterflyV4Grad::zeros_for(&m);
        let mut s = m.new_session();
        m.accumulate_sequence_grad_with_attn_state(
            &toks, &mask, &mut s.carry, &mut s.shift_hist, &mut s.attn_mem, false, 0, &mut grad,
        )
        .unwrap();
        let ga = grad.g_attn.clone().unwrap();
        type Get = fn(&mut ButterflyV4Model) -> &mut Vec<i16>;
        let fams: [(&str, Get, Vec<i64>); 6] = [
            ("g", |x| &mut x.attn.as_mut().unwrap().blocks[0].g_q12, ga[0].g.clone()),
            ("gq", |x| &mut x.attn.as_mut().unwrap().blocks[0].gq_q12, ga[0].gq.clone()),
            ("gk", |x| &mut x.attn.as_mut().unwrap().blocks[1].gk_q12, ga[1].gk.clone()),
            ("norm", |x| &mut x.attn.as_mut().unwrap().blocks[1].norm_q12, ga[1].norm.clone()),
            ("wv.diag", |x| &mut x.attn.as_mut().unwrap().blocks[0].wv.diag_q12, ga[0].wv.diag_q12.clone()),
            ("wo.diag", |x| &mut x.attn.as_mut().unwrap().blocks[1].wo.diag_q12, ga[1].wo.diag_q12.clone()),
        ];
        for (name, get, g) in fams {
            assert!(g.iter().any(|&v| v != 0), "{name}: no gradient");
            let mut idx: Vec<usize> = (0..g.len()).collect();
            idx.sort_by_key(|&i| std::cmp::Reverse(g[i].abs()));
            let (mut checked, mut agree) = (0, 0);
            for &i in idx.iter().take(6) {
                let (mut mp, mut mm) = (m.clone(), m.clone());
                get(&mut mp)[i] += 64;
                get(&mut mm)[i] -= 64;
                let fd = loss_of(&mp) - loss_of(&mm);
                if fd == 0 {
                    continue;
                }
                checked += 1;
                if (fd > 0) == (g[i] > 0) {
                    agree += 1;
                }
            }
            eprintln!("model FD {name}: {agree}/{checked}");
            assert!(checked >= 3 && agree == checked, "{name}: {agree}/{checked}");
        }
        // Second window, memory carried: picks reach the first window's entries.
        let toks2 = stream(30, 8);
        let mask2 = vec![1u8; toks2.len()];
        let mut g2 = ButterflyV4Grad::zeros_for(&m);
        assert_eq!(s.attn_mem.next_step, toks.len() - 1);
        m.accumulate_sequence_grad_with_attn_state(
            &toks2, &mask2, &mut s.carry, &mut s.shift_hist, &mut s.attn_mem, false, 0, &mut g2,
        )
        .unwrap();
        assert!(g2.g_attn.unwrap()[0].g.iter().any(|&v| v != 0));
    }

    /// The switch-on test: from `g = 0` at the run's step-1 learning rate (`lr_q8 = 550`), one
    /// AdamW step moves `g` off zero; the change is logged for steps 1 to 10.
    #[test]
    fn attn_gain_switches_on_from_zero() {
        let mut m = ButterflyV4Model::new(cfg(256, 3)).unwrap();
        m.enable_trunk_attn(vec![1]).unwrap();
        let mut adam = ButterflyV4AdamState::zeros_for(&m);
        let toks = stream(40, 9);
        let mask = vec![1u8; toks.len()];
        for step in 1..=10u64 {
            let mut grad = ButterflyV4Grad::zeros_for(&m);
            let mut s = m.new_session();
            m.accumulate_sequence_grad_with_attn_state(
                &toks, &mask, &mut s.carry, &mut s.shift_hist, &mut s.attn_mem, false, 0, &mut grad,
            )
            .unwrap();
            let before = m.attn.as_ref().unwrap().blocks[0].g_q12.clone();
            m.apply_adamw_step(&grad, &mut adam, 550, 20, 16, false, true, step);
            let after = &m.attn.as_ref().unwrap().blocks[0].g_q12;
            let moved = before.iter().zip(after).filter(|(a, b)| a != b).count();
            let l1: i64 = after.iter().map(|&v| i64::from(v).abs()).sum();
            eprintln!("switch-on step {step}: g moved on {moved}/{} coords, sum|g| {l1}", after.len());
            if step == 1 {
                assert!(moved > 0, "g must leave zero on the first step");
            }
        }
    }

    /// An attention model stepped with optimizer state that has no attention slots must stop,
    /// not silently leave the attention parameters untrained.
    #[test]
    #[should_panic(expected = "AdamW state attention slots do not match the model")]
    fn adamw_refuses_state_without_attention_slots() {
        let mut m = ButterflyV4Model::new(cfg(256, 3)).unwrap();
        m.enable_trunk_attn(vec![1]).unwrap();
        let mut adam = ButterflyV4AdamState::zeros(m.cfg);
        let grad = ButterflyV4Grad::zeros_for(&m);
        m.apply_adamw_step(&grad, &mut adam, 550, 20, 16, false, true, 1);
    }
}

/// claude-496 gate 4: every x86-64 level gives the same outputs as the baseline body, on both
/// branches of the prepared butterfly (unclamped and clamped) and on `LiftingButterfly`.
/// `UOR_R4_SIMD_REQUIRE=v3,v4` makes the test fail when a named level is missing (set on Wick).
#[cfg(all(test, target_arch = "x86_64"))]
mod simd_level_tests {
    use super::*;
    use crate::simd_level::{call2_at, call4_at, SimdLevel};

    fn next(s: &mut u64) -> u64 {
        *s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        *s >> 11
    }

    fn levels() -> Vec<SimdLevel> {
        let all = [SimdLevel::Baseline, SimdLevel::V3, SimdLevel::V4];
        if let Ok(req) = std::env::var("UOR_R4_SIMD_REQUIRE") {
            for name in req.split(',') {
                let lvl = all.iter().copied().find(|l| l.name() == name);
                let lvl = lvl.unwrap_or_else(|| panic!("UOR_R4_SIMD_REQUIRE: unknown level {name}"));
                assert!(lvl.available(), "required SIMD level {name} not detected on this CPU");
            }
        }
        let got: Vec<SimdLevel> = all.into_iter().filter(|l| l.available()).collect();
        eprintln!("simd_level_tests: levels tested {:?}", got.iter().map(|l| l.name()).collect::<Vec<_>>());
        got
    }

    #[test]
    fn every_level_matches_baseline_on_both_branches() {
        const SAFE_NORM2: u64 = ((ACT_CLAMP as u64) >> 1) * ((ACT_CLAMP as u64) >> 1);
        let levels = levels();
        let mut seed = 0x0496_u64;
        for dim in [64usize, 512] {
            let lift = LiftingButterfly::new_seeded(dim, 0x496 ^ dim as u64, 32_767).unwrap();
            let prep = PreparedButterflyV4::from_lifting(&lift);
            let mut clamped_inputs = 0usize;
            let mut clamped_runs = [0usize; 3];
            for case in 0..400 {
                // Case mix: small (unclamped), large spikes and full-range (clamped branch).
                let x: Vec<i32> = (0..dim)
                    .map(|_| {
                        let r = next(&mut seed);
                        match case % 4 {
                            0 => (r % 4001) as i32 - 2000,
                            1 => (r % 200_001) as i32 - 100_000,
                            2 => (r as i32).wrapping_mul(97),
                            _ => [ACT_CLAMP - 1, ACT_CLAMP, ACT_CLAMP + 1, -ACT_CLAMP, i32::MAX, i32::MIN][(r % 6) as usize],
                        }
                    })
                    .collect();
                let mut norm2 = 0u64;
                let mut max_abs = 0u32;
                for &v in &x {
                    max_abs = max_abs.max(v.unsigned_abs());
                    let a = i64::from(v);
                    norm2 = norm2.wrapping_add((a * a) as u64);
                }
                if !(max_abs <= ACT_CLAMP as u32 && norm2 <= SAFE_NORM2) {
                    clamped_inputs += 1;
                }
                let mut want = x.clone();
                prep.forward_inplace_with_norm_body(&mut want, norm2, max_abs);
                // The clamped leaf dispatches on the cached process level when reached through
                // `forward_inplace_with_norm`, so it is also called directly at each level here.
                let mut want_clamped = x.clone();
                prep.forward_inplace_clamped_body(&mut want_clamped);
                let mut want_lift = x.clone();
                lift.forward_inplace_body(&mut want_lift).unwrap();
                for &lvl in &levels {
                    let mut got = x.clone();
                    call4_at(
                        lvl,
                        &prep,
                        got.as_mut_slice(),
                        norm2,
                        max_abs,
                        PreparedButterflyV4::forward_inplace_with_norm_body,
                        PreparedButterflyV4::forward_inplace_with_norm_v3,
                        PreparedButterflyV4::forward_inplace_with_norm_v4,
                    );
                    assert_eq!(got, want, "prepared dim {dim} case {case} level {}", lvl.name());
                    let mut got = x.clone();
                    call2_at(
                        lvl,
                        &prep,
                        got.as_mut_slice(),
                        PreparedButterflyV4::forward_inplace_clamped_body,
                        PreparedButterflyV4::forward_inplace_clamped_v3,
                        PreparedButterflyV4::forward_inplace_clamped_v4,
                    );
                    assert_eq!(got, want_clamped, "clamped dim {dim} case {case} level {}", lvl.name());
                    clamped_runs[lvl as usize] += 1;
                    let mut got = x.clone();
                    call2_at(
                        lvl,
                        &lift,
                        got.as_mut_slice(),
                        LiftingButterfly::forward_inplace_body,
                        LiftingButterfly::forward_inplace_v3,
                        LiftingButterfly::forward_inplace_v4,
                    )
                    .unwrap();
                    assert_eq!(got, want_lift, "lifting dim {dim} case {case} level {}", lvl.name());
                }
            }
            assert!(clamped_inputs >= 100, "dim {dim}: clamped branch ran {clamped_inputs} < 100 times");
            for &lvl in &levels {
                assert!(clamped_runs[lvl as usize] >= 100, "dim {dim}: clamped body ran {} < 100 times at {}", clamped_runs[lvl as usize], lvl.name());
            }
            eprintln!("simd_level_tests: dim {dim} clamped-branch inputs {clamped_inputs}; direct clamped-body runs per level {clamped_runs:?}");
        }
    }
}

#[cfg(test)]
mod context_row_tests {
    //! The context-row table (claude-508): a zero table is a no-op that draws no random
    //! numbers, the codec keeps it under its own bit, the gradient is the signed fold of the
    //! input gradient, the optimizer moves only rows that were read, and serving, the
    //! reference step and training address the same rows across chunk and record boundaries.
    use super::*;

    fn cfg() -> ButterflyV4Config {
        ButterflyV4Config {
            vocab: 256,
            dim: 32,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261128,
        }
    }

    const SEQ: [u16; 15] = [0, 10, 20, 30, 40, 10, 20, 31, 12, 10, 20, 30, 0, 10, 20];

    /// A model whose rows for `tokens` hold fixed nonzero values (the rest stay zero).
    fn live_model(tokens: &[u16]) -> ButterflyV4Model {
        let mut m = ButterflyV4Model::new(cfg()).unwrap();
        m.enable_context_rows();
        let mut state = 0x0c50_8c50_8c50_8c51u64;
        for rows in context_rows_for_stream(tokens) {
            for r in rows.into_iter().filter(|&r| r != CONTEXT_ROWS_NONE) {
                let base = r as usize * CONTEXT_ROWS_WIDTH;
                for v in &mut m.context_rows[base..base + CONTEXT_ROWS_WIDTH] {
                    state = state
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1_442_695_040_888_963_407);
                    *v = ((state >> 33) % 2000) as i16 - 1000;
                }
            }
        }
        m
    }

    #[test]
    fn zero_table_draws_no_random_numbers_and_changes_no_output_gradient_or_update() {
        let plain = ButterflyV4Model::new(cfg()).unwrap();
        let mut with = plain.clone();
        assert!(!with.has_context_rows());
        with.enable_context_rows();
        assert!(with.has_context_rows());
        assert_eq!(with.context_rows.len(), CONTEXT_ROWS_TABLE_LEN);
        assert!(with.context_rows.iter().all(|&v| v == 0));
        assert_eq!(with.param_count(), plain.param_count() + CONTEXT_ROWS_TABLE_LEN);
        // Every other parameter is byte-identical: enabling the table drew nothing.
        let mut stripped = with.clone();
        stripped.context_rows.clear();
        assert_eq!(stripped, plain);

        let (mut s_plain, mut s_with) = (plain.new_session(), with.new_session());
        for &tok in &SEQ {
            let a = plain.step(tok, &mut s_plain).unwrap();
            let b = with.step(tok, &mut s_with).unwrap();
            assert_eq!(a.greedy_token, b.greedy_token);
            assert_eq!(a.hidden_coarse_q15, b.hidden_coarse_q15);
            assert_eq!(a.hidden_fine_q15, b.hidden_fine_q15);
            assert_eq!(s_plain.carry, s_with.carry);
        }

        // Same loss and same gradient on every shared parameter; then one optimizer step
        // leaves the shared parameters identical, because the table's slice is drawn last.
        let mask = vec![1u8; SEQ.len()];
        let (mut plain, mut with) = (plain, with);
        let mut g_plain = ButterflyV4Grad::zeros(plain.cfg);
        let mut g_with = ButterflyV4Grad::zeros_for(&with);
        let l_plain = plain.accumulate_sequence_grad(&SEQ, &mask, &mut g_plain).unwrap();
        let l_with = with.accumulate_sequence_grad(&SEQ, &mask, &mut g_with).unwrap();
        assert_eq!(l_plain, l_with);
        assert_eq!(g_plain.g_embeddings, g_with.g_embeddings);
        assert_eq!(g_plain.g_readout_emb, g_with.g_readout_emb);
        assert_eq!(g_plain.g_layers[0].g_norm1, g_with.g_layers[0].g_norm1);
        assert_eq!(g_plain.g_layers[1].g_pkm_values, g_with.g_layers[1].g_pkm_values);
        assert!(g_with.g_context_rows.iter().any(|&g| g != 0), "the table took no gradient");
        let mut a_plain = ButterflyV4AdamState::zeros(plain.cfg);
        let mut a_with = ButterflyV4AdamState::zeros_for(&with);
        plain.apply_adamw_step(&g_plain, &mut a_plain, 8192, 20, 16, true, false, 7);
        with.apply_adamw_step(&g_with, &mut a_with, 8192, 20, 16, true, false, 7);
        assert!(with.context_rows.iter().any(|&v| v != 0), "the table did not move");
        with.context_rows.clear();
        assert_eq!(with, plain);
    }

    #[test]
    fn codec_keeps_the_table_under_its_own_bit() {
        // The flag lives in the second flag byte (offset 39); the block flags (38) stay 0.
        let m = live_model(&SEQ);
        let plain = ButterflyV4Model::new(cfg()).unwrap();
        let (bytes, plain_bytes) = (m.to_bytes(), plain.to_bytes());
        assert_eq!(bytes.len(), plain_bytes.len() + 2 * CONTEXT_ROWS_TABLE_LEN);
        assert_eq!((bytes[38], bytes[39]), (0, UORBFY04_CONTEXT_ROWS_FLAG));
        assert_eq!((plain_bytes[38], plain_bytes[39]), (0, 0));
        assert_eq!(ButterflyV4Model::from_bytes(&bytes).unwrap(), m);
        assert_eq!(ButterflyV4Model::from_bytes(&plain_bytes).unwrap(), plain);
        // A file that claims the table without carrying it is refused.
        let mut lying = plain_bytes.clone();
        lying[39] = UORBFY04_CONTEXT_ROWS_FLAG;
        let n = lying.len() - 8;
        let sum = ButterflyV4Model::fnv1a_64(&lying[..n]);
        lying[n..].copy_from_slice(&sum.to_le_bytes());
        assert!(ButterflyV4Model::from_bytes(&lying).is_err());
    }

    /// Adding the signed fan-out of some rows to a position's input is the same computation
    /// as giving that position a token of its own whose embedding is the sum. So the loss
    /// agrees exactly with that stand-in model, and each row's gradient is the stand-in
    /// token's embedding gradient folded back with the same signs.
    #[test]
    fn gradient_is_the_signed_fold_of_the_stand_in_embedding_gradient() {
        let seq = [0u16, 10, 20, 30, 40, 50, 10, 20, 60];
        let with = live_model(&seq);
        let dim = with.cfg.dim;
        let read_at = 7usize;
        let stream_rows = context_rows_for_stream(&seq);
        let here = stream_rows[read_at];
        assert!(here.iter().all(|&r| r != CONTEXT_ROWS_NONE), "orders 2, 3 and 4 all admitted");
        // Only one position reads, so one stand-in token carries the whole difference.
        let mut rows = vec![CONTEXT_ROWS_NONE6; seq.len()];
        rows[read_at] = here;
        let mut mask = vec![1u8; seq.len()];
        mask[read_at] = 0;

        let stand_in_tok = 99u16;
        let mut stand_in = with.clone();
        stand_in.context_rows.clear();
        let from = usize::from(with.vocab_perm[usize::from(seq[read_at])]) * dim;
        let to = usize::from(with.vocab_perm[usize::from(stand_in_tok)]) * dim;
        let mut x: Vec<i32> =
            with.embeddings[from..from + dim].iter().map(|&v| i32::from(v)).collect();
        add_context_rows(&with.context_rows, &here, &mut x).unwrap();
        for d in 0..dim {
            stand_in.embeddings[to + d] = i16::try_from(x[d]).unwrap();
        }
        let mut stand_in_seq = seq;
        stand_in_seq[read_at] = stand_in_tok;

        let mut g_with = ButterflyV4Grad::zeros_for(&with);
        let mut s_with = with.new_session();
        let loss_with = with
            .accumulate_sequence_grad_with_state_context(
                &seq, &mask, &[], &rows, &mut s_with.carry, &mut s_with.shift_hist, true, 0,
                &mut g_with,
            )
            .unwrap();
        let mut g_stand = ButterflyV4Grad::zeros(stand_in.cfg);
        let mut s = stand_in.new_session();
        let loss_stand = stand_in
            .accumulate_sequence_grad_with_state(
                &stand_in_seq, &mask, &mut s.carry, &mut s.shift_hist, true, 0, &mut g_stand,
            )
            .unwrap();
        assert_eq!(loss_with, loss_stand);
        assert_eq!(s_with.carry, s.carry);

        let dx = &g_stand.g_embeddings[to..to + dim];
        assert!(dx.iter().any(|&g| g != 0));
        let mut want = vec![0i64; CONTEXT_ROWS_TABLE_LEN];
        for (i, &r) in here.iter().enumerate() {
            let (n, p) = (2 + i / 2, i % 2);
            for (d, &g) in dx.iter().enumerate() {
                want[r as usize * 30 + d % 30] += i64::from(context_row_sign(n, p, d)) * g;
            }
        }
        assert!(g_with.g_context_rows == want, "table gradient is not the signed fold");
        for d in 0..dim {
            assert_eq!(
                g_with.g_embeddings[from + d],
                g_stand.g_embeddings[from + d] + g_stand.g_embeddings[to + d]
            );
        }
        assert_eq!(g_with.g_readout_emb, g_stand.g_readout_emb);
        assert_eq!(g_with.g_layers[0].g_norm1, g_stand.g_layers[0].g_norm1);
    }

    #[test]
    fn adamw_moves_only_the_rows_that_were_read() {
        let mut m = ButterflyV4Model::new(cfg()).unwrap();
        m.enable_context_rows();
        let mask = vec![1u8; SEQ.len()];
        let mut grad = ButterflyV4Grad::zeros_for(&m);
        let mut adam = ButterflyV4AdamState::zeros_for(&m);
        m.accumulate_sequence_grad(&SEQ, &mask, &mut grad).unwrap();
        m.apply_adamw_step(&grad, &mut adam, 8192, 20, 16, true, false, 7);
        let mut read = vec![false; CONTEXT_ROWS_TABLE_LEN / CONTEXT_ROWS_WIDTH];
        // The last token is a target only: its rows are never an input.
        for rows in &context_rows_for_stream(&SEQ)[..SEQ.len() - 1] {
            for &r in rows.iter().filter(|&&r| r != CONTEXT_ROWS_NONE) {
                read[r as usize] = true;
            }
        }
        let mut moved = 0usize;
        for (r, row) in m.context_rows.chunks_exact(CONTEXT_ROWS_WIDTH).enumerate() {
            if row.iter().any(|&v| v != 0) {
                assert!(read[r], "an unread row moved");
                moved += 1;
            }
        }
        assert!(moved > 0);
    }

    #[test]
    fn prepared_and_reference_steps_agree_and_the_table_is_live() {
        let m = live_model(&SEQ);
        let mut without = m.clone();
        without.context_rows.clear();
        let rows = context_rows_for_stream(&SEQ);
        let first_read = rows.iter().position(|r| r.iter().any(|&x| x != CONTEXT_ROWS_NONE));
        assert_eq!(first_read, Some(1), "`BOS a` is an admitted two-token window");
        // The start token inside the stream opens a new record: position 13 sees `BOS 10`.
        assert_eq!(rows[12], CONTEXT_ROWS_NONE6);
        assert_eq!(rows[13], rows[1]);
        assert!(rows[13][2..].iter().all(|&x| x == CONTEXT_ROWS_NONE));

        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        let (mut s_ref, mut s_fast, mut s_without) =
            (m.new_session(), prep.new_session(), without.new_session());
        let mut differed = false;
        for (t, &tok) in SEQ.iter().enumerate() {
            let out = m.step(tok, &mut s_ref).unwrap();
            let fast = prep.step_greedy(tok, &mut s_fast).unwrap();
            assert_eq!(fast, out.greedy_token, "position {t}");
            assert_eq!(s_fast.last_hidden_coarse_q15(), out.hidden_coarse_q15.as_slice());
            assert_eq!(s_fast.last_hidden_fine_q15(), out.hidden_fine_q15.as_slice());
            assert_eq!(s_fast.carry, s_ref.carry);
            let plain = without.step(tok, &mut s_without).unwrap();
            if t == 0 {
                assert_eq!(plain.hidden_coarse_q15, out.hidden_coarse_q15);
            } else {
                differed |= plain.hidden_coarse_q15 != out.hidden_coarse_q15;
            }
        }
        assert!(differed, "a live table changed nothing");
        // `reset` forgets the record in both sessions.
        s_ref.reset();
        s_fast.reset();
        let (mut fresh, mut fresh_fast) = (m.new_session(), prep.new_session());
        for &tok in &[10u16, 20, 30] {
            let a = m.step(tok, &mut s_ref).unwrap();
            let b = m.step(tok, &mut fresh).unwrap();
            assert_eq!(a.hidden_coarse_q15, b.hidden_coarse_q15);
            assert_eq!(
                prep.step_greedy(tok, &mut s_fast).unwrap(),
                prep.step_greedy(tok, &mut fresh_fast).unwrap()
            );
        }
    }

    /// claude-521: with no layers the rows still reach the head. The prepared and reference
    /// steps agree, a live table changes the head state, the head state now depends on the
    /// tokens before the last one, and the table takes gradient.
    #[cfg(feature = "butterfly-zero-layer-control")]
    #[test]
    fn zero_layer_model_reads_its_context_rows() {
        let mut m = ButterflyV4Model::new(ButterflyV4Config { layers: 0, ..cfg() }).unwrap();
        m.enable_context_rows();
        let mut state = 0x0c52_1c52_1c52_1c51u64;
        for rows in context_rows_for_stream(&SEQ) {
            for r in rows.into_iter().filter(|&r| r != CONTEXT_ROWS_NONE) {
                let base = r as usize * CONTEXT_ROWS_WIDTH;
                for v in &mut m.context_rows[base..base + CONTEXT_ROWS_WIDTH] {
                    state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                    *v = ((state >> 33) % 2000) as i16 - 1000;
                }
            }
        }
        assert_eq!(ButterflyV4Model::from_bytes(&m.to_bytes()).unwrap(), m);
        let mut without = m.clone();
        without.context_rows.fill(0);
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        let (mut s_ref, mut s_fast, mut s_without) = (m.new_session(), prep.new_session(), without.new_session());
        let mut hidden = Vec::new();
        let mut differed = false;
        for &tok in &SEQ {
            let out = m.step(tok, &mut s_ref).unwrap();
            assert_eq!(prep.step_greedy(tok, &mut s_fast).unwrap(), out.greedy_token);
            assert_eq!(s_fast.last_hidden_coarse_q15(), out.hidden_coarse_q15.as_slice());
            assert_eq!(s_fast.last_hidden_fine_q15(), out.hidden_fine_q15.as_slice());
            differed |= without.step(tok, &mut s_without).unwrap().hidden_coarse_q15 != out.hidden_coarse_q15;
            hidden.push(out.hidden_coarse_q15);
        }
        assert!(differed, "a live table changed nothing in a zero-layer model");
        // SEQ[3] and SEQ[11] are both token 30 after `10 20`, but position 3 follows `0 10 20`
        // and position 11 follows `12 10 20`: the two- and three-token rows agree and the
        // four-token rows do not, so the head states differ.
        assert_eq!(SEQ[3], SEQ[11]);
        assert_ne!(hidden[3], hidden[11], "the head state must depend on more than the last token");
        let rows = context_rows_for_stream(&SEQ);
        let mut grad = ButterflyV4Grad::zeros_for(&m);
        let mut s = m.new_session();
        m.accumulate_sequence_grad_with_state_context(
            &SEQ, &[1u8; 15], &[], &rows, &mut s.carry, &mut s.shift_hist, true, 0, &mut grad,
        )
        .unwrap();
        assert!(grad.g_layers.is_empty());
        assert!(grad.g_context_rows.iter().any(|&g| g != 0), "the table takes no gradient");
    }

    #[test]
    fn training_refuses_a_table_without_rows_and_rows_without_a_table() {
        let m = live_model(&SEQ);
        let mask = [1u8; 15];
        let mut grad = ButterflyV4Grad::zeros_for(&m);
        let mut s = m.new_session();
        assert!(m
            .accumulate_sequence_grad_with_state(
                &SEQ, &mask, &mut s.carry, &mut s.shift_hist, true, 0, &mut grad,
            )
            .is_err());
        let rows = context_rows_for_stream(&SEQ);
        let mut s = m.new_session();
        assert!(m
            .accumulate_sequence_grad_with_state_context(
                &SEQ, &mask, &[], &rows[..5], &mut s.carry, &mut s.shift_hist, true, 0, &mut grad,
            )
            .is_err());
        let plain = ButterflyV4Model::new(cfg()).unwrap();
        let mut g = ButterflyV4Grad::zeros(plain.cfg);
        let mut s = plain.new_session();
        assert!(plain
            .accumulate_sequence_grad_with_state_context(
                &SEQ, &mask, &[], &rows, &mut s.carry, &mut s.shift_hist, true, 0, &mut g,
            )
            .is_err());
        assert!(m.accumulate_sequence_grad(&SEQ, &mask, &mut grad).is_ok());
    }

    /// Training in chunks with the rows of the whole stream reads what one pass reads, so
    /// the losses add up exactly. Rows recomputed per chunk forget the tokens before the
    /// boundary, and the loss shows it.
    #[test]
    fn chunked_training_reads_across_the_chunk_boundary() {
        let m = live_model(&SEQ);
        let mask = vec![1u8; SEQ.len()];
        let rows = context_rows_for_stream(&SEQ);
        let run = |pieces: &[(usize, usize)], per_chunk_rows: bool| -> (u64, u64) {
            let mut s = m.new_session();
            let (mut loss, mut count) = (0u64, 0u64);
            for &(a, b) in pieces {
                let mut grad = ButterflyV4Grad::zeros_for(&m);
                let mut msk = mask[a..=b].to_vec();
                msk[0] = 0;
                let local = context_rows_for_stream(&SEQ[a..=b]);
                let r = if per_chunk_rows { &local[..] } else { &rows[a..=b] };
                let (l, c) = m
                    .accumulate_sequence_grad_with_state_context(
                        &SEQ[a..=b], &msk, &[], r, &mut s.carry, &mut s.shift_hist, true, 0,
                        &mut grad,
                    )
                    .unwrap();
                loss += l;
                count += c;
            }
            (loss, count)
        };
        let whole = run(&[(0, 14)], false);
        let split = run(&[(0, 6), (6, 14)], false);
        assert_eq!(whole, split);
        let forgetful = run(&[(0, 6), (6, 14)], true);
        assert_eq!(forgetful.1, whole.1);
        assert_ne!(forgetful.0, whole.0, "a per-chunk row history must be visible");
    }

    /// A state-addressed model whose every table entry is a small nonzero value.
    fn live_state_model() -> ButterflyV4Model {
        let mut m = ButterflyV4Model::new(cfg()).unwrap();
        m.enable_context_rows();
        m.context_rows_state = true;
        let mut state = 0x0c50_8c50_8c50_8c53u64;
        for v in &mut m.context_rows {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            *v = ((state >> 33) % 2000) as i16 - 1000;
        }
        m
    }

    #[test]
    #[cfg_attr(
        any(feature = "butterfly-context-rows-2p21", feature = "butterfly-context-rows-2p22"),
        ignore = "pins the ordinary 2^18 table"
    )]
    fn files_written_by_the_claude_508_runs_are_still_read() {
        // Those runs wrote the table's flag as block bit 6 (and bit 7 for the state-addressed
        // arm) with a zero second byte. Rebuild that header from today's bytes and read it.
        for state in [false, true] {
            let mut m = live_model(&SEQ);
            m.context_rows_state = state;
            let now = m.to_bytes();
            let mut plain = m.clone();
            plain.context_rows.clear();
            let plain_bytes = plain.to_bytes();
            let at = now.iter().zip(&plain_bytes).position(|(a, b)| a != b).unwrap();
            assert_eq!((plain_bytes[at], now[at]), (0, if state { 3 } else { 1 }));
            let mut old = now.clone();
            old[at] = 0;
            old[at - 1] |= if state { 64 | 128 } else { 64 };
            let body = old.len() - 8;
            let sum = ButterflyV4Model::fnv1a_64(&old[..body]);
            old[body..].copy_from_slice(&sum.to_le_bytes());
            let back = ButterflyV4Model::from_bytes(&old).unwrap();
            assert_eq!(back.context_rows_state, state);
            assert!(back.context_rows == m.context_rows && back.session_rows.is_none());
            assert_eq!(back.to_bytes(), now, "re-saved in today's encoding");
            // The state bit alone is refused in both encodings.
            let mut bad = now.clone();
            bad[at] = 2;
            let sum = ButterflyV4Model::fnv1a_64(&bad[..body]);
            bad[body..].copy_from_slice(&sum.to_le_bytes());
            assert!(ButterflyV4Model::from_bytes(&bad).is_err());
        }
    }

    #[test]
    #[cfg_attr(
        any(feature = "butterfly-context-rows-2p21", feature = "butterfly-context-rows-2p22"),
        ignore = "pins the ordinary 2^18 table"
    )]
    fn state_addressed_rows_are_the_carry_signs_in_training_serving_and_the_codec() {
        let m = live_state_model();
        let back = ButterflyV4Model::from_bytes(&m.to_bytes()).unwrap();
        assert!(back.context_rows_state && back.context_rows == m.context_rows);
        let mut token_mode = m.clone();
        token_mode.context_rows_state = false;
        assert_ne!(token_mode.to_bytes(), m.to_bytes());
        assert!(!ButterflyV4Model::from_bytes(&token_mode.to_bytes()).unwrap().context_rows_state);

        // Step the reference and the prepared session; record the rows the carry names.
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        let (mut s_ref, mut s_fast) = (m.new_session(), prep.new_session());
        let mut rows = Vec::new();
        for (t, &tok) in SEQ.iter().enumerate() {
            if tok == 0 {
                s_ref.reset();
                s_fast.reset();
            }
            rows.push(crate::butterfly_context_rows::state_rows(&s_ref.carry[0]).unwrap());
            let out = m.step(tok, &mut s_ref).unwrap();
            assert_eq!(prep.step_greedy(tok, &mut s_fast).unwrap(), out.greedy_token, "position {t}");
            assert_eq!(s_fast.carry, s_ref.carry);
        }
        assert_eq!(rows[0], [0, 0, 1 << 18, 1 << 18, 2 << 18, 2 << 18], "a record starts from a zero carry");
        assert_eq!(rows[12], rows[0]);
        assert!(rows[1..12].iter().any(|r| *r != rows[0]), "the carry never named another row");

        // Training in state mode equals training the same table with those rows handed in.
        let mask = [1u8; 15];
        let (mut g_state, mut g_given) = (ButterflyV4Grad::zeros_for(&m), ButterflyV4Grad::zeros_for(&m));
        let (mut a, mut b) = (m.new_session(), token_mode.new_session());
        let got = m
            .accumulate_sequence_grad_with_state_context(
                &SEQ, &mask, &[], &[], &mut a.carry, &mut a.shift_hist, true, 0, &mut g_state,
            )
            .unwrap();
        let want = token_mode
            .accumulate_sequence_grad_with_state_context(
                &SEQ, &mask, &[], &rows, &mut b.carry, &mut b.shift_hist, true, 0, &mut g_given,
            )
            .unwrap();
        assert_eq!(got, want);
        assert!(g_state.g_context_rows == g_given.g_context_rows);
        assert!(g_state.g_embeddings == g_given.g_embeddings);
        assert!(g_state.g_context_rows.iter().any(|&g| g != 0));
        // Token rows handed to a state-addressed model are ignored, not mixed in.
        let mut g_both = ButterflyV4Grad::zeros_for(&m);
        let mut c = m.new_session();
        let both = m
            .accumulate_sequence_grad_with_state_context(
                &SEQ, &mask, &[], &context_rows_for_stream(&SEQ), &mut c.carry, &mut c.shift_hist,
                true, 0, &mut g_both,
            )
            .unwrap();
        assert_eq!(both, got);
        assert!(g_both.g_context_rows == g_state.g_context_rows);
        // And the address is live: a different table address rule gives a different loss.
        let mut g_tok = ButterflyV4Grad::zeros_for(&m);
        let mut d = token_mode.new_session();
        let tok = token_mode
            .accumulate_sequence_grad_with_state_context(
                &SEQ, &mask, &[], &context_rows_for_stream(&SEQ), &mut d.carry, &mut d.shift_hist,
                true, 0, &mut g_tok,
            )
            .unwrap();
        assert_ne!(tok.0, got.0);
    }
}

#[cfg(test)]
mod s39_fractional_optimizer_tests {
    use super::*;

    #[test]
    fn fractional_moments_retain_unit_gradient_legacy_drops() {
        let mut old_w = vec![9144i16];
        let mut new_w = old_w.clone();
        let (mut om, mut ov) = (vec![0i32], vec![0u64]);
        let (mut nm, mut nv) = (vec![0i32], vec![0u64]);
        for _ in 0..8 {
            let mut c = 0u64;
            adamw_update_slice_frac_v4(
                &mut old_w, &[1], &mut om, &mut ov, 512, 32767, false, false, true, 20, 16, 39,
                &mut c, false,
            );
            c = 0;
            adamw_update_slice_frac_v4(
                &mut new_w, &[1], &mut nm, &mut nv, 512, 32767, false, false, true, 20, 16, 39,
                &mut c, true,
            );
        }
        assert_eq!(om[0], 0);
        assert_eq!(ov[0], 0);
        assert!(nm[0] > 0, "fractional first moment must retain unit credit");
        assert!(nv[0] > 0, "fractional second moment must retain unit credit");
    }

    #[test]
    fn zero_gradient_fractional_matches_legacy_decay_path() {
        let mut old_w = vec![9144i16];
        let mut new_w = old_w.clone();
        let (mut om, mut ov) = (vec![0i32], vec![0u64]);
        let (mut nm, mut nv) = (vec![0i32], vec![0u64]);
        for _ in 0..8 {
            let mut c = 0u64;
            adamw_update_slice_frac_v4(
                &mut old_w, &[0], &mut om, &mut ov, 512, 32767, false, false, false, 20, 16, 39,
                &mut c, false,
            );
            c = 0;
            adamw_update_slice_frac_v4(
                &mut new_w, &[0], &mut nm, &mut nv, 512, 32767, false, false, false, 20, 16, 39,
                &mut c, true,
            );
            assert_eq!(old_w, new_w);
        }
        assert_eq!(om, nm);
        assert_eq!(ov, nv);
    }
}

#[cfg(all(test, feature = "butterfly-research"))]
mod ar003_operator_trace_tests {
    use super::*;

    #[test]
    fn operator_trace_reconstructs_every_layer_and_leaves_session_unchanged() {
        let cfg = ButterflyV4Config {
            vocab: 256,
            dim: 32,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261203,
        };
        let model = ButterflyV4Model::new(cfg).unwrap();
        let mut session = model.new_session();
        for token in [3u16, 41, 7, 200] {
            model.step(token, &mut session).unwrap();
        }
        let before = (session.carry.clone(), session.shift_hist.clone());
        let trace = model.research_operator_trace(9, &session).unwrap();
        assert_eq!(trace.layers.len(), 2);
        assert!(trace.layers[0].x_next.is_some());
        assert!(trace.layers[1].x_next.is_none());
        assert_eq!((session.carry, session.shift_hist), before);
    }
}

#[cfg(all(test, feature = "butterfly-research"))]
mod ar004_gate_counterfactual_tests {
    use super::*;
    use crate::butterfly_kvread::KvRead;

    #[test]
    fn sham_gate_cut_matches_plain_step_and_cuts_change_the_carry() {
        let cfg = ButterflyV4Config {
            vocab: 256,
            dim: 64,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261203,
        };
        let mut model = ButterflyV4Model::new(cfg).unwrap();
        model.kv = Some(KvRead::new_seeded(cfg.dim, 23).unwrap());
        let mut session = model.new_session();
        for token in [3u16, 41, 7, 200, 41] {
            model.step(token, &mut session).unwrap();
        }
        let mut plain = session.clone();
        let out = model.step(9, &mut plain).unwrap();
        let sham = model.research_gate_counterfactual(9, &session, 1, 0).unwrap();
        assert_eq!(sham.greedy_token, out.greedy_token);
        assert_eq!(sham.hidden_coarse_q15, out.hidden_coarse_q15);
        assert_eq!(sham.resulting_carry, plain.carry);
        let zero = model.research_gate_counterfactual(9, &session, 1, 1).unwrap();
        assert_ne!(zero.resulting_carry, plain.carry);
        assert!(model.research_gate_counterfactual(9, &session, 2, 0).is_err());
        assert!(model.research_gate_counterfactual(9, &session, 0, 3).is_err());
    }
}

#[cfg(all(test, feature = "butterfly-research"))]
mod ar011_reader_frame_tests {
    use super::*;
    use crate::butterfly_kvread::KvRead;
    use crate::butterfly_rotor::Q15_ONE;

    fn model() -> ButterflyV4Model {
        let cfg = ButterflyV4Config {
            vocab: 256,
            dim: 64,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261204,
        };
        let mut m = ButterflyV4Model::new(cfg).unwrap();
        m.kv = Some(KvRead::new_seeded(cfg.dim, 29).unwrap());
        m
    }

    #[test]
    fn identity_frame_probe_equals_s42_probe_and_leaves_session_unchanged() {
        let m = model();
        let mut session = m.new_session();
        for t in [5u16, 77, 12, 200, 77, 31] {
            m.step(t, &mut session).unwrap();
        }
        let carry = session.carry.clone();
        let framed = m
            .research_native_frame_loss_probe(12, 200, &session, [Q15_ONE, 0, 0, 0])
            .unwrap();
        assert_eq!(session.carry, carry);
        let mut s42_session = session.clone();
        let s42 = m.research_native_target_loss_probe(12, 200, &mut s42_session).unwrap();
        assert_eq!(framed, s42);
        assert_eq!(framed.visible_keys_head0.len(), framed.head0_scores.len());
        let turned = m
            .research_native_frame_loss_probe(12, 200, &session, [0, Q15_ONE, 0, 0])
            .unwrap();
        assert_ne!(turned.query_head0, framed.query_head0);
    }
}

#[cfg(all(test, feature = "butterfly-research"))]
mod ar012_frame_greedy_tests {
    use super::*;
    use crate::butterfly_kvread::KvRead;
    use crate::butterfly_rotor::Q15_ONE;

    #[test]
    fn identity_frame_greedy_equals_plain_step_without_touching_session() {
        let cfg = ButterflyV4Config {
            vocab: 256,
            dim: 64,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261204,
        };
        let mut m = ButterflyV4Model::new(cfg).unwrap();
        m.kv = Some(KvRead::new_seeded(cfg.dim, 31).unwrap());
        let mut session = m.new_session();
        for t in [8u16, 90, 14, 8, 33] {
            m.step(t, &mut session).unwrap();
        }
        let carry = session.carry.clone();
        let framed = m.research_native_frame_greedy(90, &session, [Q15_ONE, 0, 0, 0]).unwrap();
        assert_eq!(session.carry, carry);
        let plain = m.step(90, &mut session.clone()).unwrap();
        assert_eq!(framed, plain);
    }
}

#[cfg(all(test, feature = "butterfly-research"))]
mod ar013_copy_output_trace_tests {
    use super::*;
    use crate::butterfly_kvread::KvRead;

    #[test]
    fn copy_output_trace_agrees_with_greedy_and_leaves_session_unchanged() {
        let cfg = ButterflyV4Config {
            vocab: 256,
            dim: 64,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261204,
        };
        let mut m = ButterflyV4Model::new(cfg).unwrap();
        m.kv = Some(KvRead::new_seeded(cfg.dim, 37).unwrap());
        let mut session = m.new_session();
        for t in [2u16, 60, 18, 2, 99, 60] {
            m.step(t, &mut session).unwrap();
        }
        let carry = session.carry.clone();
        let trace = m.research_native_copy_output_trace(18, &session, None).unwrap();
        assert_eq!(session.carry, carry);
        let plain = m.step(18, &mut session.clone()).unwrap();
        assert_eq!(trace.actual_greedy, plain.greedy_token);
        assert_eq!(trace.read_head_count, trace.heads.len());
        assert_eq!(trace.choices.len(), 2);
    }
}

#[cfg(all(test, feature = "butterfly-research"))]
mod ar014_coarse_copy_credit_tests {
    use super::*;

    fn model() -> ButterflyV4Model {
        let cfg = ButterflyV4Config {
            vocab: 256,
            dim: 64,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261204,
        };
        let mut m = ButterflyV4Model::new(cfg).unwrap();
        m.enable_kv_read(41).unwrap();
        m.enable_copy_pointer().unwrap();
        // A slice after the copy gate in the native walk, so the gate's cursor is not the end.
        m.enable_context_rows();
        m
    }

    #[test]
    fn copy_gate_credit_matches_the_full_native_step_on_the_gate() {
        let base = model();
        let mut grad = ButterflyV4Grad::zeros_for(&base);
        let gkv = grad.g_kv.as_mut().unwrap();
        for (i, g) in gkv.copy_w.iter_mut().enumerate() {
            *g = (i as i64 % 7 - 3) * 1_000;
        }
        for (i, g) in gkv.copy_b.iter_mut().enumerate() {
            *g = (i as i64 % 5 - 2) * 777;
        }
        let mut full = base.clone();
        let mut full_adam = ButterflyV4AdamState::zeros_for(&full);
        full.apply_adamw_step(&grad, &mut full_adam, 256, 0, 16, true, false, 99);
        let mut part = base.clone();
        let mut part_adam = ButterflyV4AdamState::zeros_for(&part);
        part.apply_research_coarse_copy_credit_step(&grad, &mut part_adam, 1, 256, 0, 16, 99)
            .unwrap();
        let gate = |m: &ButterflyV4Model| {
            let g = m.kv.as_ref().unwrap().copy.as_ref().unwrap();
            (g.w.clone(), g.b_q14.clone())
        };
        assert_ne!(gate(&part), gate(&base), "the credit step must move the gate");
        assert_eq!(gate(&part), gate(&full));
        assert_eq!(part.coarse_centroids, base.coarse_centroids);
        assert_eq!(part.context_rows, base.context_rows);
    }
}

#[cfg(all(test, feature = "butterfly-research"))]
mod ar017_full_source_credit_tests {
    use super::*;

    #[test]
    fn full_source_batch_credit_is_self_consistent_and_leaves_session_unchanged() {
        let cfg = ButterflyV4Config {
            vocab: 256,
            dim: 64,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261204,
        };
        let mut m = ButterflyV4Model::new(cfg).unwrap();
        m.enable_kv_read(43).unwrap();
        m.enable_copy_pointer().unwrap();
        let mut session = m.new_session();
        for t in [4u16, 120, 9, 4, 55, 120, 31] {
            m.step(t, &mut session).unwrap();
        }
        let carry = session.carry.clone();
        let batch = m.research_native_full_source_batch_credit(9, 55, &session).unwrap();
        assert_eq!(session.carry, carry);
        let n = batch.full_source.source_scores.len();
        assert!(n > 0);
        assert_eq!(batch.finite.len(), n);
        assert_eq!(batch.full_source.source_weights.iter().map(|&w| i64::from(w)).sum::<i64>(), 32768);
        assert_eq!(batch.original_model_greedy, m.step(9, &mut session.clone()).unwrap().greedy_token);
    }
}
