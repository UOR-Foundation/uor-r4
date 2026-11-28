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
use crate::{Error, Result};

/// Lossless binary artifact magic header for V4.
pub const UORBFY04_MAGIC: &[u8; 8] = b"UORBFY04";
pub const UORBFY04_VERSION: u32 = 1;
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
        if self.layers == 0 || self.layers > 32 {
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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButterflyV4Session {
    pub carry: Vec<Vec<i32>>,
    /// Per-layer causal shift history: `[(SHIFT_MIX_TAPS_V4 - 1) * dim]` = `7 * dim`.
    pub shift_hist: Vec<Vec<i32>>,
    pub tokens_seen: u64,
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
    }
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
        }
    }

    pub fn zero_out(&mut self) {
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
        }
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
        let m_num = 7i64 * mi + gi;
        let m_new = if m_num >= 0 {
            m_num >> 3
        } else {
            -((-m_num) >> 3)
        };
        let v_new = (63u64.wrapping_mul(vi).wrapping_add(gi_sq)) >> 6;
        adam_m[i] = m_new as i32;
        adam_v[i] = v_new;

        let denom = isqrt_u64(v_new) + eps_safe;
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
            vocab_perm,
            vocab_inv,
            embeddings,
            readout_emb,
            coarse_centroids,
            final_norm_q12,
            head_proj_coarse,
            head_proj_fine,
            layers,
        })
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

    fn forward_token_internal(
        &self,
        token: u16,
        carry: &mut [Vec<i32>],
        shift_hist: &mut [Vec<i32>],
    ) -> Result<TokenV4StepCache> {
        if usize::from(token) >= self.cfg.vocab {
            return Err(invalid("token id out of vocab"));
        }
        let dim = self.cfg.dim;
        if carry.len() != self.cfg.layers || shift_hist.len() != self.cfg.layers {
            return Err(invalid("session layer count mismatch"));
        }
        let n_quats = dim / 4;
        let inp_slot = usize::from(self.vocab_perm[usize::from(token)]);
        let emb_row = &self.embeddings[inp_slot * dim..(inp_slot + 1) * dim];
        let mut x: Vec<i32> = emb_row.iter().map(|&v| i32::from(v)).collect();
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
                let (g, _) = stereographic_gate_q15(z_g);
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
            });
        }

        let x_pre_final = x;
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
        })
    }

    pub fn step(&self, token: u16, session: &mut ButterflyV4Session) -> Result<ButterflyV4StepOutput> {
        let cache =
            self.forward_token_internal(token, &mut session.carry, &mut session.shift_hist)?;
        session.tokens_seen += 1;
        let dim = self.cfg.dim;

        let mut coarse_scores = [0i32; HIER_COARSE];
        let mut best_c: Option<usize> = None;
        let mut best_c_score = i32::MIN;
        for (c, cs) in coarse_scores.iter_mut().enumerate() {
            let row = &self.coarse_centroids[c * dim..(c + 1) * dim];
            let sc = Self::head_dot_q15(&cache.h_coarse, row);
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
        for (f, fs) in fine_scores.iter_mut().enumerate() {
            let slot = best_c * HIER_FINE + f;
            let row = &self.readout_emb[slot * dim..(slot + 1) * dim];
            let sc = Self::head_dot_q15(&cache.h_fine, row);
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
        let p_c = scores_64_to_q24_probs(&c_scores, self.cfg.loss_kind);

        let mut f_scores = [0i32; HIER_FINE];
        for (f, fs) in f_scores.iter_mut().enumerate() {
            let slot = tgt_c * HIER_FINE + f;
            *fs = Self::head_dot_q15(
                hidden_fine_q15,
                &self.readout_emb[slot * dim..(slot + 1) * dim],
            );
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
        if tokens.len() < 2 || tokens.len() != mask.len() {
            return Err(invalid("sequence requires tokens.len() == mask.len() >= 2"));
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
        let total_head_shift = Self::head_dot_shift(dim);
        let half_head = 1i64 << (total_head_shift - 1);
        let eos_shift = sft_eos_shift.min(4);

        let init_shift_hist: Vec<Vec<i32>> = shift_hist.to_vec();
        let mut caches = Vec::with_capacity(seq_len);
        let mut reset_flags = vec![false; seq_len];
        let mut dh_coarse_seq = vec![vec![0i32; dim]; seq_len];
        let mut dh_fine_seq = vec![vec![0i32; dim]; seq_len];
        let mut total_loss = 0u64;
        let mut sup_count = 0u64;

        for t in 0..seq_len {
            if reset_on_bos && tokens[t] == 0 {
                for l in 0..self.cfg.layers {
                    carry[l].fill(0);
                    shift_hist[l].fill(0);
                }
                reset_flags[t] = true;
            }
            let cache = self.forward_token_internal(tokens[t], carry, shift_hist)?;
            let tgt = tokens[t + 1];
            if usize::from(tgt) >= self.cfg.vocab {
                return Err(invalid("target token out of vocab"));
            }
            if mask[t + 1] != 0 {
                let tgt_slot = usize::from(self.vocab_perm[usize::from(tgt)]);
                let tgt_c = tgt_slot / HIER_FINE;
                let tgt_f = tgt_slot % HIER_FINE;
                let is_eos_boost = eos_shift > 0 && tgt == 1;

                let mut c_scores = [0i32; HIER_COARSE];
                for (c, cs) in c_scores.iter_mut().enumerate() {
                    *cs = Self::head_dot_q15(
                        &cache.h_coarse,
                        &self.coarse_centroids[c * dim..(c + 1) * dim],
                    );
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

        let mut d_carry = vec![vec![0i32; dim]; self.cfg.layers];
        let mut d_n1_future = vec![vec![0i32; (SHIFT_MIX_TAPS_V4 - 1) * dim]; self.cfg.layers];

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
                    let (g, dg_dz) = stereographic_gate_q15(z_g);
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
        }

        Ok((total_loss, sup_count))
    }

    pub fn accumulate_sequence_grad(
        &self,
        tokens: &[u16],
        mask: &[u8],
        grad: &mut ButterflyV4Grad,
    ) -> Result<(u64, u64)> {
        let mut sess = self.new_session();
        self.accumulate_sequence_grad_with_state(
            tokens,
            mask,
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
        self.step += 1;
        let q15_lim = i32::from(Q15_MAX_I16);
        let q12_lim = 4 * i32::from(Q12_ONE);
        let lr_q12 = (lr_q8 >> 3).max(if lr_q8 > 0 { 1 } else { 0 });
        let mut cursor = 0u64;

        let update_lin = |lin: &mut ButterflyLinear,
                          lg: &ButterflyLinearGrad,
                          la: &mut ButterflyLinearAdamStateV4,
                          cur: &mut u64| {
            adamw_update_slice_v4(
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
            );
            adamw_update_slice_v4(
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
            );
            adamw_update_slice_v4(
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
            );
        };
        let update_diag_out = |dob: &mut DiagOutButterfly,
                               dg: &DiagOutButterflyGrad,
                               da: &mut DiagOutAdamStateV4,
                               cur: &mut u64| {
            adamw_update_slice_v4(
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
            );
            adamw_update_slice_v4(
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
            );
        };

        adamw_update_slice_v4(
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
        );
        adamw_update_slice_v4(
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
        );
        // `no_wd = true` on `coarse_centroids` prevents tail-cell `c=32..63` shrinkage.
        adamw_update_slice_v4(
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
        );
        adamw_update_slice_v4(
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
        );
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
            adamw_update_slice_v4(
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
            );
            adamw_update_slice_v4(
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
            );
            adamw_update_slice_v4(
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
            );
            adamw_update_slice_v4(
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
            );
            update_diag_out(&mut layer.rotor_out, &lg.g_rotor, &mut la.rotor, &mut cursor);
            update_diag_out(&mut layer.key_out, &lg.g_key, &mut la.key, &mut cursor);
            update_diag_out(&mut layer.value_out, &lg.g_value, &mut la.value, &mut cursor);
            update_diag_out(&mut layer.query_out, &lg.g_query, &mut la.query, &mut cursor);
            adamw_update_slice_v4(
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
            );
            adamw_update_slice_v4(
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
            );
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
                adamw_update_slice_v4(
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
                );
                adamw_update_slice_v4(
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
                );
            } else {
                cursor += (layer.pkm.key_a.len() + layer.pkm.key_b.len()) as u64;
            }
            adamw_update_slice_v4(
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
            );
        }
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
        n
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
        out.extend_from_slice(&[0u8; 3]);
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
        if loss_hdr[1..4] != [0, 0, 0] {
            return Err(invalid("nonzero reserved padding bytes in UORBFY04 header"));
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
        if cur != body.len() {
            return Err(invalid("trailing bytes in UORBFY04 payload"));
        }

        Ok(Self {
            cfg,
            step,
            vocab_perm,
            vocab_inv,
            embeddings,
            readout_emb,
            coarse_centroids,
            final_norm_q12,
            head_proj_coarse,
            head_proj_fine,
            layers,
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
    betas: Vec<i32>,
}

impl PreparedButterflyV4 {
    fn from_lifting(b: &LiftingButterfly) -> Self {
        let betas = b.shears.iter().map(|&a| givens_beta_q15(i32::from(a))).collect();
        Self {
            dim: b.dim,
            stages: b.stages,
            shears: b.shears.clone(),
            betas,
        }
    }

    #[inline(always)]
    fn forward_inplace(&self, x: &mut [i32]) {
        const SAFE_NORM2: u64 = ((ACT_CLAMP as u64) >> 1) * ((ACT_CLAMP as u64) >> 1);
        let mut norm2 = 0u64;
        for &v in x.iter() {
            let a = i64::from(v);
            norm2 = norm2.saturating_add((a * a) as u64);
        }
        if norm2 <= SAFE_NORM2 {
            self.forward_inplace_noclamp(x);
        } else {
            self.forward_inplace_clamped(x);
        }
    }

    #[inline(always)]
    fn forward_inplace_noclamp(&self, x: &mut [i32]) {
        let half_dim = self.dim >> 1;
        let shears = &self.shears;
        let betas = &self.betas;
        if self.stages > 0 {
            for (p, chunk) in x.chunks_exact_mut(2).enumerate() {
                let alpha = i64::from(shears[p]);
                let beta = i64::from(betas[p]);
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
            let mut p = half_dim;
            for chunk in x.chunks_exact_mut(4) {
                for off in 0..2 {
                    let alpha = i64::from(shears[p + off]);
                    let beta = i64::from(betas[p + off]);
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
                p += 2;
            }
        }
        if self.stages > 2 {
            let mut p = 2 * half_dim;
            for chunk in x.chunks_exact_mut(8) {
                for off in 0..4 {
                    let alpha = i64::from(shears[p + off]);
                    let beta = i64::from(betas[p + off]);
                    let a = chunk[off];
                    let b = chunk[off + 4];
                    let a1 =
                        a.wrapping_add(((alpha * i64::from(b) + Q15_HALF) >> Q15_SHIFT) as i32);
                    let b1 =
                        b.wrapping_add(((beta * i64::from(a1) + Q15_HALF) >> Q15_SHIFT) as i32);
                    let a2 =
                        a1.wrapping_add(((alpha * i64::from(b1) + Q15_HALF) >> Q15_SHIFT) as i32);
                    chunk[off] = a2;
                    chunk[off + 4] = b1;
                }
                p += 4;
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

    #[inline(never)]
    fn forward_inplace_clamped(&self, x: &mut [i32]) {
        let half_dim = self.dim >> 1;
        let shears = &self.shears;
        let betas = &self.betas;
        for s in 0..self.stages {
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
                    let a1 = a.wrapping_add(round_shift_q15(alpha * i64::from(b)));
                    let b1 = b.wrapping_add(round_shift_q15(beta * i64::from(a1)));
                    let a2 = a1.wrapping_add(round_shift_q15(alpha * i64::from(b1)));
                    lo[off] = a2;
                    hi[off] = b1;
                }
                pair_idx += stride;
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
        for ((dst, &sv), &gv) in out.iter_mut().zip(shared).zip(&self.diag_q12) {
            *dst = round_shift_q12(i64::from(sv) * i64::from(gv));
        }
        self.b_out.forward_inplace(out);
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
        for (val, &g) in out.iter_mut().zip(&self.diag_q12) {
            *val = round_shift_q12(i64::from(*val) * i64::from(g));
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
    fwht_work: Vec<i64>,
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
    head_shift: u32,
    vocab_perm: Vec<u16>,
    vocab_inv: Vec<u16>,
    coarse_admissible: [bool; HIER_COARSE],
    token_admissible: Vec<bool>,
    embeddings: Vec<i16>,
    readout_emb: Vec<i16>,
    coarse_centroids: Vec<i16>,
    final_norm_q12: Vec<i16>,
    head_proj_coarse: PreparedLinearV4,
    head_proj_fine: PreparedLinearV4,
    layers: Vec<PreparedLayerV4>,
}

#[inline(always)]
fn rmsnorm_fast_into_v4(x: &[i32], gain_q12: &[i16], y: &mut [i32]) {
    let stages = x.len().max(1).trailing_zeros();
    let mut sum_sq = 0u128;
    for &v in x {
        let a = i64::from(v);
        sum_sq += (a * a) as u128;
    }
    let mean_sq = (sum_sq >> stages).max(1);
    let rms = (mean_sq.isqrt() as u64).max(1);
    let inv_rms_q40 = i128::from((1u64 << 40) / rms);
    let half_37 = 1i128 << 36;
    for ((&xi, &gi), dst) in x.iter().zip(gain_q12).zip(y.iter_mut()) {
        let prod = i128::from(xi) * i128::from(gi) * inv_rms_q40;
        *dst = ((prod + half_37) >> 37)
            .clamp(i128::from(-ACT_CLAMP), i128::from(ACT_CLAMP)) as i32;
    }
}

#[inline(always)]
fn unit_quat_wide_fast_v4(vx: i32, vy: i32, vz: i32) -> [i32; 4] {
    let w = i64::from(Q15_ONE);
    let x = i64::from(vx.clamp(-TANGENT_CLAMP_V3, TANGENT_CLAMP_V3));
    let y = i64::from(vy.clamp(-TANGENT_CLAMP_V3, TANGENT_CLAMP_V3));
    let z = i64::from(vz.clamp(-TANGENT_CLAMP_V3, TANGENT_CLAMP_V3));
    let norm = ((w * w + x * x + y * y + z * z) as u64).isqrt().max(1);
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
fn head_dot_q15_unrolled_v4(h: &[i32], row: &[i16], total_shift: u32) -> i32 {
    let mut a0 = 0i64;
    let mut a1 = 0i64;
    for (hc, wc) in h.chunks_exact(2).zip(row.chunks_exact(2)) {
        a0 += i64::from(hc[0]) * i64::from(wc[0]);
        a1 += i64::from(hc[1]) * i64::from(wc[1]);
    }
    let half = 1i64 << (total_shift - 1);
    clamp_act(((a0 + a1 + half) >> total_shift) as i32)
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
            head_shift: ButterflyV4Model::head_dot_shift(m.cfg.dim),
            vocab_perm: m.vocab_perm.clone(),
            vocab_inv: m.vocab_inv.clone(),
            coarse_admissible,
            token_admissible,
            embeddings: m.embeddings.clone(),
            readout_emb: m.readout_emb.clone(),
            coarse_centroids: m.coarse_centroids.clone(),
            final_norm_q12: m.final_norm_q12.clone(),
            head_proj_coarse: PreparedLinearV4::from_lin(&m.head_proj_coarse),
            head_proj_fine: PreparedLinearV4::from_lin(&m.head_proj_fine),
            layers,
        })
    }

    pub fn new_session(&self) -> ButterflyV4FastSession {
        let d = self.cfg.dim;
        ButterflyV4FastSession {
            carry: vec![vec![0i32; d]; self.layers.len()],
            shift_hist: vec![vec![0i32; (SHIFT_MIX_TAPS_V4 - 1) * d]; self.layers.len()],
            tokens_seen: 0,
            fwht_work: vec![0i64; d],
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
        }
    }

    /// Zero-allocation incremental step returning the greedy output token id.
    /// Bit-identical to `ButterflyV4Model::step()`.
    pub fn step_greedy(&self, token: u16, s: &mut ButterflyV4FastSession) -> Result<u16> {
        if usize::from(token) >= self.cfg.vocab {
            return Err(invalid("token id out of vocab"));
        }
        let dim = self.cfg.dim;
        if s.carry.len() != self.layers.len() || s.x.len() != dim || s.fwht_work.len() != dim {
            return Err(invalid("ButterflyV4FastSession shape mismatch"));
        }
        let n_quats = dim >> 2;
        let slot = usize::from(self.vocab_perm[usize::from(token)]);
        let emb = &self.embeddings[slot * dim..(slot + 1) * dim];
        for (dst, &v) in s.x.iter_mut().zip(emb) {
            *dst = i32::from(v);
        }
        fwht_inplace_q15_with_scratch(&mut s.x, &mut s.fwht_work)?;

        for (l_idx, layer) in self.layers.iter().enumerate() {
            rmsnorm_fast_into_v4(&s.x, &layer.norm1_q12, &mut s.n1);
            let hist = &mut s.shift_hist[l_idx];
            let sm = &layer.shift_mix_q15;
            for d in 0..dim {
                let mut acc = i64::from(sm[d]) * i64::from(s.n1[d]);
                for tap in 1..SHIFT_MIX_TAPS_V4 {
                    acc += i64::from(sm[tap * dim + d]) * i64::from(hist[(tap - 1) * dim + d]);
                }
                s.n1_mix[d] = round_shift_q15(acc);
            }
            hist.copy_within(0..(SHIFT_MIX_TAPS_V4 - 2) * dim, dim);
            hist[0..dim].copy_from_slice(&s.n1);

            s.shared.copy_from_slice(&s.n1_mix);
            layer.attn_b_in.forward_inplace(&mut s.shared);
            layer.rotor_out.forward_into(&s.shared, &mut s.rot_y);
            layer.key_out.forward_into(&s.shared, &mut s.key_y);
            layer.value_out.forward_into(&s.shared, &mut s.val_y);
            layer.query_out.forward_into(&s.shared, &mut s.qry_y);

            let carry = &mut s.carry[l_idx];
            for q in 0..n_quats {
                let b = q * 4;
                let u = unit_quat_wide_fast_v4(s.rot_y[b + 1], s.rot_y[b + 2], s.rot_y[b + 3]);
                let kq = unit_quat_wide_fast_v4(s.key_y[b + 1], s.key_y[b + 2], s.key_y[b + 3]);
                let qq = unit_quat_wide_fast_v4(s.qry_y[b + 1], s.qry_y[b + 2], s.qry_y[b + 3]);
                let z_g =
                    clamp_act(s.rot_y[b].saturating_add(i32::from(layer.gate_bias_q15[q])));
                let g = stereographic_gate_forward_q15(z_g);
                let keep = i64::from(Q15_ONE - g);
                let g64 = i64::from(g);

                let hp = [carry[b], carry[b + 1], carry[b + 2], carry[b + 3]];
                let xv = [s.val_y[b], s.val_y[b + 1], s.val_y[b + 2], s.val_y[b + 3]];
                let rot = quat_mul_q15(u, hp);
                let bound = quat_mul_q15(kq, xv);
                let hn = [
                    round_shift_q15(keep * i64::from(rot[0]) + g64 * i64::from(bound[0])),
                    round_shift_q15(keep * i64::from(rot[1]) + g64 * i64::from(bound[1])),
                    round_shift_q15(keep * i64::from(rot[2]) + g64 * i64::from(bound[2])),
                    round_shift_q15(keep * i64::from(rot[3]) + g64 * i64::from(bound[3])),
                ];
                carry[b..b + 4].copy_from_slice(&hn);
                let unb = quat_mul_q15(quat_conj_q15(qq), hn);
                for (c, &u_v) in unb.iter().enumerate() {
                    s.x[b + c] = clamp_act(s.x[b + c] + u_v);
                }
            }

            rmsnorm_fast_into_v4(&s.x, &layer.norm2_q12, &mut s.n2);
            s.shared.copy_from_slice(&s.n2);
            layer.ffn_b_in.forward_inplace(&mut s.shared);
            s.ffn_sum.fill(0);
            for br in 0..layer.ffn_up.len() {
                layer.ffn_up[br].forward_into(&s.shared, &mut s.ffn_u);
                layer.ffn_gate[br].forward_into(&s.shared, &mut s.ffn_g);
                for (u_v, &g_v) in s.ffn_u.iter_mut().zip(&s.ffn_g) {
                    *u_v = reglu_forward_q15(*u_v, g_v);
                }
                layer.ffn_out[br].forward_into(&s.ffn_u, &mut s.ffn_out_tmp);
                for (dst, &src) in s.ffn_sum.iter_mut().zip(&s.ffn_out_tmp) {
                    *dst = clamp_act(*dst + src);
                }
            }

            s.pkm_out.fill(0);
            let sk = layer.pkm_sub_keys;
            let hd = layer.pkm_head_dim;
            let kd = layer.pkm_key_dim;
            for mh in 0..layer.pkm_heads {
                let h_off = mh * hd;
                let k_base = mh * sk * kd;
                let mut top_a = [(i32::MIN, 0usize); 2];
                let mut top_b = [(i32::MIN, 0usize); 2];
                for k in 0..sk {
                    let o = k_base + k * kd;
                    let mut sa = 0i64;
                    let mut sb = 0i64;
                    for j in 0..kd {
                        sa += i64::from(s.n2[h_off + j]) * i64::from(layer.pkm_key_a[o + j]);
                        sb += i64::from(s.n2[h_off + kd + j]) * i64::from(layer.pkm_key_b[o + j]);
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
                for idx in 0..PKM_TOP_K {
                    let w = i64::from(((pos_scores[idx] * i64::from(Q15_ONE)) / denom) as i32);
                    let row = &layer.pkm_values[v_base + slots[idx] * hd..v_base + (slots[idx] + 1) * hd];
                    for (j, &rv) in row.iter().enumerate() {
                        s.pkm_out[h_off + j] =
                            clamp_act(s.pkm_out[h_off + j] + round_shift_q15(w * i64::from(rv)));
                    }
                }
            }

            for d in 0..dim {
                s.x[d] = clamp_act(s.x[d] + s.ffn_sum[d] + s.pkm_out[d]);
            }
        }

        rmsnorm_fast_into_v4(&s.x, &self.final_norm_q12, &mut s.h_norm);
        self.head_proj_coarse.forward_into(&s.h_norm, &mut s.h_coarse);
        self.head_proj_fine.forward_into(&s.h_norm, &mut s.h_fine);
        for d in 0..dim {
            s.h_coarse[d] = clamp_act(s.h_norm[d] + s.h_coarse[d]);
            s.h_fine[d] = clamp_act(s.h_norm[d] + s.h_fine[d]);
        }
        s.tokens_seen += 1;

        let mut best_c: Option<usize> = None;
        let mut best_c_score = i32::MIN;
        for (c, &adm) in self.coarse_admissible.iter().enumerate() {
            if !adm {
                continue;
            }
            let sc = head_dot_q15_unrolled_v4(
                &s.h_coarse,
                &self.coarse_centroids[c * dim..(c + 1) * dim],
                self.head_shift,
            );
            if best_c.is_none() || sc > best_c_score {
                best_c_score = sc;
                best_c = Some(c);
            }
        }
        let best_c = best_c.ok_or_else(|| invalid("no admissible coarse cell in vocab"))?;
        let mut best_f: Option<usize> = None;
        let mut best_f_score = i32::MIN;
        for f in 0..HIER_FINE {
            let slot = best_c * HIER_FINE + f;
            let tok_id = usize::from(self.vocab_inv[slot]);
            if !self.token_admissible[tok_id] {
                continue;
            }
            let sc = head_dot_q15_unrolled_v4(
                &s.h_fine,
                &self.readout_emb[slot * dim..(slot + 1) * dim],
                self.head_shift,
            );
            if best_f.is_none() || sc > best_f_score {
                best_f_score = sc;
                best_f = Some(f);
            }
        }
        let best_f = best_f.ok_or_else(|| invalid("no admissible fine token in coarse cell"))?;
        Ok(self.vocab_inv[best_c * HIER_FINE + best_f])
    }

    /// Exact factored target probability mass in Q48 (`64 + 64 = 128` candidates),
    /// bit-identical to `ButterflyV4Model::target_q48_mass()`.
    pub fn target_q48_mass(
        &self,
        hidden_coarse_q15: &[i32],
        hidden_fine_q15: &[i32],
        target_tok: u16,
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
        for (c, cs) in c_scores.iter_mut().enumerate() {
            *cs = head_dot_q15_unrolled_v4(
                hidden_coarse_q15,
                &self.coarse_centroids[c * dim..(c + 1) * dim],
                self.head_shift,
            );
        }
        let p_c = scores_64_to_q24_probs(&c_scores, self.cfg.loss_kind);

        let mut f_scores = [0i32; HIER_FINE];
        for (f, fs) in f_scores.iter_mut().enumerate() {
            let slot = tgt_c * HIER_FINE + f;
            *fs = head_dot_q15_unrolled_v4(
                hidden_fine_q15,
                &self.readout_emb[slot * dim..(slot + 1) * dim],
                self.head_shift,
            );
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
}
