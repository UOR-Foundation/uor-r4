//! claude-485: causal multi-head integer sparsemax self-attention inside the `UORBFY04` trunk.
//!
//! One sublayer, placed after a layer's carry residual and before its second RMSNorm:
//!
//! ```text
//! n = RMSNorm_a(x);  q, k, v = Wq(n), Wk(n), Wv(n)       (dim -> dim butterflies)
//! per head h < 4:    q^_h = RMSNorm(q[h], gq_h);  k^_h = RMSNorm(k[h], gk_h)   (QK-Norm)
//! entry t = (k^_t, v_t) is appended first, so a token can read itself;
//! z_j = kv_score(q^_h, k^_j) over the last ATTN_WINDOW entries since BOS;
//! top-8, exact integer sparsemax, o[h] = kv_combine(p, v_picked[h]);
//! x = kv_residual_add(x, g, Wo(o))
//! ```
//!
//! Integer only: no float, no exp, no normalized exponential, no matrix product. The integer divisions are
//! the ones the kit already uses (RMSNorm's one reciprocal per vector, sparsemax's floor).
//! `g = 0` makes the sublayer an exact no-op (the training init); it still gets a gradient.
//! Every product in the backward is rounded on its own and summed in i64; values are clamped
//! once, when an accumulator is flushed, so the sums do not depend on order.

use std::collections::VecDeque;

use crate::butterfly_kvread::{
    kv_combine, kv_floor_div, kv_residual_add, kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM,
    KV_SCORE_SHIFT,
};
use crate::butterfly_rotor::{
    ButterflyLinear, ButterflyLinearGrad, PreparedButterflyLinear, ACT_CLAMP, Q12_ONE,
};
use crate::butterfly_rotor_v3::{rmsnorm_backward_fast_q15, rmsnorm_forward_fast_q15};
use crate::Result;

/// Heads per attention sublayer.
pub const ATTN_HEADS: usize = 4;
/// Coordinates of `q`, `k`, `v` and `o` that the heads use (`4 x 64`).
pub const ATTN_WIDTH: usize = ATTN_HEADS * KV_KEY_DIM;
/// Entries visible to a query: the last `ATTN_WINDOW` since the latest BOS.
pub const ATTN_WINDOW: usize = 512;
/// Attention parameters come from their own seed stream, drawn after every trunk parameter.
pub const ATTN_SEED_XOR: u64 = 0x485A_7754_4E00_0000;
/// Shear amplitude of the projections at initialization (the trunk's own `init_shear`).
pub const ATTN_INIT_SHEAR: i32 = 12_288;

type Head = [i32; KV_KEY_DIM];

#[inline(always)]
fn rs(acc: i64, s: u32) -> i64 {
    (acc + (1i64 << (s - 1))) >> s
}

#[inline(always)]
fn clamp_act(v: i64) -> i32 {
    v.clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP)) as i32
}

fn head_range(h: usize) -> std::ops::Range<usize> {
    h * KV_KEY_DIM..(h + 1) * KV_KEY_DIM
}

/// Parameters of one attention sublayer (all i16: Q12 gains, Q15 shears).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrunkAttn {
    /// Q12 gain of the sublayer's RMSNorm of the trunk state.
    pub norm_q12: Vec<i16>,
    pub wq: ButterflyLinear,
    pub wk: ButterflyLinear,
    pub wv: ButterflyLinear,
    pub wo: ButterflyLinear,
    /// QK-Norm gains, `ATTN_WIDTH` each (head `h` owns `h*64 .. h*64+64`).
    pub gq_q12: Vec<i16>,
    pub gk_q12: Vec<i16>,
    /// Q12 output gain, `dim`; all zero is an exact no-op.
    pub g_q12: Vec<i16>,
}

impl TrunkAttn {
    /// A fresh sublayer: unit gains, seeded projections, zero output gain (an exact no-op).
    pub fn new_seeded(dim: usize, seed: u64) -> Result<Self> {
        if dim < ATTN_WIDTH || !dim.is_power_of_two() {
            return Err(crate::Error::Invalid(format!(
                "trunk attention needs a power-of-two dim >= {ATTN_WIDTH}, got {dim}"
            )));
        }
        let s = seed ^ ATTN_SEED_XOR;
        Ok(Self {
            norm_q12: vec![Q12_ONE; dim],
            wq: ButterflyLinear::new_seeded(dim, s ^ 0x01, ATTN_INIT_SHEAR)?,
            wk: ButterflyLinear::new_seeded(dim, s ^ 0x02, ATTN_INIT_SHEAR)?,
            wv: ButterflyLinear::new_seeded(dim, s ^ 0x03, ATTN_INIT_SHEAR)?,
            wo: ButterflyLinear::new_seeded(dim, s ^ 0x04, ATTN_INIT_SHEAR)?,
            gq_q12: vec![Q12_ONE; ATTN_WIDTH],
            gk_q12: vec![Q12_ONE; ATTN_WIDTH],
            g_q12: vec![0; dim],
        })
    }

    pub fn dim(&self) -> usize {
        self.norm_q12.len()
    }
}

/// Gradient accumulators of one sublayer, same layout as [`TrunkAttn`].
#[derive(Clone, Debug)]
pub struct AttnGrad {
    pub norm: Vec<i64>,
    pub wq: ButterflyLinearGrad,
    pub wk: ButterflyLinearGrad,
    pub wv: ButterflyLinearGrad,
    pub wo: ButterflyLinearGrad,
    pub gq: Vec<i64>,
    pub gk: Vec<i64>,
    pub g: Vec<i64>,
}

impl AttnGrad {
    pub fn zero_out(&mut self) {
        for v in [&mut self.norm, &mut self.gq, &mut self.gk, &mut self.g] {
            v.fill(0);
        }
        for l in [&mut self.wq, &mut self.wk, &mut self.wv, &mut self.wo] {
            l.b_in.fill(0);
            l.diag_q12.fill(0);
            l.b_out.fill(0);
        }
    }

    pub fn zeros_for(a: &TrunkAttn) -> Self {
        Self {
            norm: vec![0; a.norm_q12.len()],
            wq: a.wq.zero_grad(),
            wk: a.wk.zero_grad(),
            wv: a.wv.zero_grad(),
            wo: a.wo.zero_grad(),
            gq: vec![0; ATTN_WIDTH],
            gk: vec![0; ATTN_WIDTH],
            g: vec![0; a.g_q12.len()],
        }
    }
}

/// One stored position: its normalized keys and its values, per head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttnEntry {
    /// Absolute step of the position (the backward finds its accumulators by it).
    pub step: usize,
    pub k: [Head; ATTN_HEADS],
    pub v: [Head; ATTN_HEADS],
}

/// The sublayer's memory: at most `ATTN_WINDOW` entries since the latest BOS, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttnMemory {
    pub entries: VecDeque<AttnEntry>,
}

impl AttnMemory {
    /// A BOS: nothing before it can be read after it.
    pub fn reset(&mut self) {
        self.entries.clear();
    }
}

/// What one head read at one step (copies of the picked keys and values for the backward).
#[derive(Clone, Debug, Default)]
pub struct AttnHeadCache {
    pub picked_step: Vec<usize>,
    pub k: Vec<Head>,
    pub v: Vec<Head>,
    pub z: Vec<i32>,
    pub p: Vec<i32>,
    pub support: usize,
}

/// Everything the backward needs from one forward step.
#[derive(Clone, Debug)]
pub struct AttnStepCache {
    pub step: usize,
    pub x_in: Vec<i32>,
    pub rms: u64,
    pub q_out: Vec<i32>,
    pub q_zmid: Vec<i32>,
    pub k_out: Vec<i32>,
    pub k_zmid: Vec<i32>,
    pub v_out: Vec<i32>,
    pub v_zmid: Vec<i32>,
    pub q_hat: [Head; ATTN_HEADS],
    pub q_rms: [u64; ATTN_HEADS],
    pub k_rms: [u64; ATTN_HEADS],
    pub heads: Vec<AttnHeadCache>,
    pub o: Vec<i32>,
    pub r_out: Vec<i32>,
    pub r_zmid: Vec<i32>,
}

/// Forward of one step at absolute position `step`; `x` is updated in place.
pub fn attn_forward(
    a: &TrunkAttn,
    mem: &mut AttnMemory,
    x: &mut [i32],
    step: usize,
) -> Result<AttnStepCache> {
    let dim = a.dim();
    if x.len() != dim {
        return Err(crate::Error::Invalid(format!(
            "trunk attention: x has {} coordinates, the sublayer {dim}",
            x.len()
        )));
    }
    let x_in = x.to_vec();
    let (n, rms) = rmsnorm_forward_fast_q15(&x_in, &a.norm_q12);
    let (q_out, q_zmid) = a.wq.forward(&n)?;
    let (k_out, k_zmid) = a.wk.forward(&n)?;
    let (v_out, v_zmid) = a.wv.forward(&n)?;

    let mut q_hat = [[0i32; KV_KEY_DIM]; ATTN_HEADS];
    let mut k_hat = [[0i32; KV_KEY_DIM]; ATTN_HEADS];
    let mut v = [[0i32; KV_KEY_DIM]; ATTN_HEADS];
    let mut q_rms = [0u64; ATTN_HEADS];
    let mut k_rms = [0u64; ATTN_HEADS];
    for h in 0..ATTN_HEADS {
        let r = head_range(h);
        let (qn, qr) = rmsnorm_forward_fast_q15(&q_out[r.clone()], &a.gq_q12[r.clone()]);
        let (kn, kr) = rmsnorm_forward_fast_q15(&k_out[r.clone()], &a.gk_q12[r.clone()]);
        q_hat[h].copy_from_slice(&qn);
        k_hat[h].copy_from_slice(&kn);
        v[h].copy_from_slice(&v_out[r]);
        q_rms[h] = qr;
        k_rms[h] = kr;
    }

    // The entry is appended before the query scores, so position `step` can read itself.
    mem.entries.push_back(AttnEntry { step, k: k_hat, v });
    while mem.entries.len() > ATTN_WINDOW {
        mem.entries.pop_front();
    }

    let mut o = vec![0i32; dim];
    let mut heads = Vec::with_capacity(ATTN_HEADS);
    for h in 0..ATTN_HEADS {
        let scores: Vec<i32> = mem
            .entries
            .iter()
            .map(|e| kv_score(&q_hat[h], &e.k[h]))
            .collect();
        let top = kv_top_k(&scores);
        let z: Vec<i32> = top.iter().map(|&(_, s)| s).collect();
        let (p, support) = kv_sparsemax(&z);
        let picked: Vec<&AttnEntry> = top.iter().map(|&(i, _)| &mem.entries[i]).collect();
        let vals: Vec<&[i32]> = picked.iter().map(|e| &e.v[h][..]).collect();
        kv_combine(&p, &vals, &mut o[head_range(h)]);
        heads.push(AttnHeadCache {
            picked_step: picked.iter().map(|e| e.step).collect(),
            k: picked.iter().map(|e| e.k[h]).collect(),
            v: picked.iter().map(|e| e.v[h]).collect(),
            z,
            p,
            support,
        });
    }
    let (r_out, r_zmid) = a.wo.forward(&o)?;
    kv_residual_add(x, &a.g_q12, &r_out);
    Ok(AttnStepCache {
        step,
        x_in,
        rms,
        q_out,
        q_zmid,
        k_out,
        k_zmid,
        v_out,
        v_zmid,
        q_hat,
        q_rms,
        k_rms,
        heads,
        o,
        r_out,
        r_zmid,
    })
}

/// The serving step (claude-485): the same integer result as [`attn_forward`] with no cache.
/// It keeps its own top-K selection, so the parity oracle compares two selections, not one.
/// Runs at the cached x86-64 level ([`crate::simd_level`]); every level is bit-identical.
pub fn attn_step_serve(
    a: &TrunkAttn,
    mem: &mut AttnMemory,
    x: &mut [i32],
    step: usize,
) -> Result<()> {
    attn_step_serve_with(a, mem, x, step)
}

/// The four projections of one attention sublayer, and its gains. [`TrunkAttn`] runs the
/// reference `ButterflyLinear::forward`; the prepared serve path (claude-497) runs the same
/// operator with its Givens coefficients computed once.
pub(crate) trait AttnProjections {
    fn attn(&self) -> &TrunkAttn;
    fn project(&self, which: AttnProj, x: &[i32]) -> Result<Vec<i32>>;
    /// Whether this is the prepared serve path, which may use its faster kernels.
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    const PREPARED: bool = false;
    fn norm(&self, x: &[i32], gain_q12: &[i16]) -> Vec<i32> {
        rmsnorm_forward_fast_q15(x, gain_q12).0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AttnProj {
    Q,
    K,
    V,
    O,
}

impl AttnProjections for TrunkAttn {
    fn attn(&self) -> &TrunkAttn {
        self
    }
    fn project(&self, which: AttnProj, x: &[i32]) -> Result<Vec<i32>> {
        let w = match which {
            AttnProj::Q => &self.wq,
            AttnProj::K => &self.wk,
            AttnProj::V => &self.wv,
            AttnProj::O => &self.wo,
        };
        w.forward(x).map(|(y, _)| y)
    }
}

/// One attention sublayer with its four projections prepared for serving (claude-497).
/// Built from an immutable [`TrunkAttn`]; rebuild it after any change to the weights.
#[derive(Clone, Debug)]
pub(crate) struct PreparedAttn {
    attn: TrunkAttn,
    q: PreparedButterflyLinear,
    k: PreparedButterflyLinear,
    v: PreparedButterflyLinear,
    o: PreparedButterflyLinear,
}

impl PreparedAttn {
    pub(crate) fn new(a: &TrunkAttn) -> Self {
        Self {
            attn: a.clone(),
            q: a.wq.prepare(),
            k: a.wk.prepare(),
            v: a.wv.prepare(),
            o: a.wo.prepare(),
        }
    }
}

impl AttnProjections for PreparedAttn {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    const PREPARED: bool = true;
    fn attn(&self) -> &TrunkAttn {
        &self.attn
    }
    #[inline(always)]
    fn project(&self, which: AttnProj, x: &[i32]) -> Result<Vec<i32>> {
        match which {
            AttnProj::Q => self.q.forward(x),
            AttnProj::K => self.k.forward(x),
            AttnProj::V => self.v.forward(x),
            AttnProj::O => self.o.forward(x),
        }
    }
    #[inline(always)]
    fn norm(&self, x: &[i32], gain_q12: &[i16]) -> Vec<i32> {
        let mut y = vec![0i32; x.len()];
        crate::butterfly_rotor_v4::rmsnorm_fast_into_v4(x, gain_q12, &mut y);
        y
    }
}

/// [`attn_step_serve`] over any [`AttnProjections`]; bit-identical for every implementation
/// that computes the reference projections.
pub(crate) fn attn_step_serve_with<P: AttnProjections>(
    p: &P,
    mem: &mut AttnMemory,
    x: &mut [i32],
    step: usize,
) -> Result<()> {
    crate::simd_level::simd_dispatch!(
        call4;
        attn_step_serve_body::<P>,
        attn_step_serve_v3::<P>,
        attn_step_serve_v4::<P>;
        p, mem, x, step
    )
}

/// [`attn_step_serve`] compiled for x86-64-v3; called only through [`crate::simd_level::call4`].
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,bmi1,bmi2,fma,lzcnt,movbe")]
fn attn_step_serve_v3<P: AttnProjections>(
    a: &P,
    mem: &mut AttnMemory,
    x: &mut [i32],
    step: usize,
) -> Result<()> {
    attn_step_serve_body(a, mem, x, step)
}

/// [`attn_step_serve`] compiled for x86-64-v4; called only through [`crate::simd_level::call4`].
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,bmi1,bmi2,fma,lzcnt,movbe,avx512f,avx512bw,avx512cd,avx512dq,avx512vl")]
fn attn_step_serve_v4<P: AttnProjections>(
    a: &P,
    mem: &mut AttnMemory,
    x: &mut [i32],
    step: usize,
) -> Result<()> {
    attn_step_serve_body(a, mem, x, step)
}

#[inline(always)]
fn attn_step_serve_body<P: AttnProjections>(
    proj: &P,
    mem: &mut AttnMemory,
    x: &mut [i32],
    step: usize,
) -> Result<()> {
    let a = proj.attn();
    let n = proj.norm(x, &a.norm_q12);
    let q_out = proj.project(AttnProj::Q, &n)?;
    let k_out = proj.project(AttnProj::K, &n)?;
    let v_out = proj.project(AttnProj::V, &n)?;
    let mut entry = AttnEntry {
        step,
        k: [[0i32; KV_KEY_DIM]; ATTN_HEADS],
        v: [[0i32; KV_KEY_DIM]; ATTN_HEADS],
    };
    let mut q_hat = [[0i32; KV_KEY_DIM]; ATTN_HEADS];
    for h in 0..ATTN_HEADS {
        let r = head_range(h);
        let qn = proj.norm(&q_out[r.clone()], &a.gq_q12[r.clone()]);
        let kn = proj.norm(&k_out[r.clone()], &a.gk_q12[r.clone()]);
        q_hat[h].copy_from_slice(&qn);
        entry.k[h].copy_from_slice(&kn);
        entry.v[h].copy_from_slice(&v_out[r]);
    }
    if mem.entries.len() == ATTN_WINDOW {
        mem.entries.pop_front();
    }
    mem.entries.push_back(entry);
    let mut o = vec![0i32; x.len()];
    for h in 0..ATTN_HEADS {
        // Top-K by score, descending; an equal score never displaces an earlier entry.
        let mut top: [(usize, i32); crate::butterfly_kvread::KV_TOP_K] =
            [(0, 0); crate::butterfly_kvread::KV_TOP_K];
        let mut len = 0usize;
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        let query = crate::butterfly_rotor_v4::wasm_simd::KeyQuery::new(&q_hat[h]);
        for (j, e) in mem.entries.iter().enumerate() {
            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            let sc = if P::PREPARED {
                crate::butterfly_kvread::kv_score_of_sum(query.dot(&e.k[h]))
            } else {
                kv_score(&q_hat[h], &e.k[h])
            };
            #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
            let sc = kv_score(&q_hat[h], &e.k[h]);
            let mut pos = len;
            while pos > 0 && top[pos - 1].1 < sc {
                pos -= 1;
            }
            if pos < top.len() {
                let end = len.min(top.len() - 1);
                let mut i = end;
                while i > pos {
                    top[i] = top[i - 1];
                    i -= 1;
                }
                top[pos] = (j, sc);
                len = (len + 1).min(top.len());
            }
        }
        let mut z = [0i32; crate::butterfly_kvread::KV_TOP_K];
        for (slot, &(_, s)) in z.iter_mut().zip(&top[..len]) {
            *slot = s;
        }
        let (p, _) = kv_sparsemax(&z[..len]);
        let mut vals: [&[i32]; crate::butterfly_kvread::KV_TOP_K] =
            [&[]; crate::butterfly_kvread::KV_TOP_K];
        for (slot, &(j, _)) in vals.iter_mut().zip(&top[..len]) {
            *slot = &mem.entries[j].v[h][..];
        }
        kv_combine(&p, &vals[..len], &mut o[head_range(h)]);
    }
    let r_out = proj.project(AttnProj::O, &o)?;
    kv_residual_add(x, &a.g_q12, &r_out);
    Ok(())
}

/// Adjoint accumulators of one training window: `dk[s]`, `dv[s]` for the entry at absolute
/// step `window_start + s`. Entries before `window_start` (an earlier window) are constants:
/// picks of them add nothing, the same truncation the trunk's carry has.
#[derive(Clone, Debug)]
pub struct AttnBackState {
    pub window_start: usize,
    pub dk: Vec<[[i64; KV_KEY_DIM]; ATTN_HEADS]>,
    pub dv: Vec<[[i64; KV_KEY_DIM]; ATTN_HEADS]>,
    /// How many sparsemax means had a negative sum that the support size did not divide
    /// (the floor rule's interesting case; the tests assert it occurs).
    pub floor_neg_rem: usize,
}

impl AttnBackState {
    pub fn new(window_start: usize, steps: usize) -> Self {
        Self {
            window_start,
            dk: vec![[[0; KV_KEY_DIM]; ATTN_HEADS]; steps],
            dv: vec![[[0; KV_KEY_DIM]; ATTN_HEADS]; steps],
            floor_neg_rem: 0,
        }
    }

    fn slot(&self, step: usize) -> Option<usize> {
        step.checked_sub(self.window_start)
            .filter(|&s| s < self.dk.len())
    }
}

/// Exact sparsemax backward on the picks: `dz_i = dp_i - floor(sum_S dp / |S|)` for `i` in the
/// support `S = {i : p_i > 0}`, else `0`. Returns `dz` and whether the floor rounded a negative
/// sum (for the tests).
pub fn sparsemax_backward(p: &[i32], dp: &[i64]) -> (Vec<i64>, bool) {
    let support: Vec<usize> = (0..p.len()).filter(|&i| p[i] > 0).collect();
    let mut dz = vec![0i64; p.len()];
    if support.is_empty() {
        return (dz, false);
    }
    let sum: i64 = support.iter().map(|&i| dp[i]).sum();
    let n = support.len() as i64;
    let mean = kv_floor_div(sum, n);
    for &i in &support {
        dz[i] = dp[i] - mean;
    }
    (dz, sum < 0 && sum % n != 0)
}

/// Backward of one step, called in reverse step order inside the trunk's reverse pass.
/// `dx` is the gradient at the sublayer's output; on return it is the gradient at its input.
///
/// Order: the query side adds `dk`, `dv` for every pick (this step's own included), then this
/// step's accumulators, complete now, are flushed through QK-Norm(k), `Wk` and `Wv`, then `dq`
/// through QK-Norm(q) and `Wq`, and the three `dn` go through `RMSNorm_a`.
pub fn attn_backward_step(
    a: &TrunkAttn,
    c: &AttnStepCache,
    dx: &mut [i32],
    st: &mut AttnBackState,
    grad: &mut AttnGrad,
) -> Result<()> {
    let dim = a.dim();
    let own = st.slot(c.step).ok_or_else(|| {
        crate::Error::Invalid(format!(
            "trunk attention backward: step {} is outside the window",
            c.step
        ))
    })?;
    let dy = dx.to_vec();
    let mut dr = vec![0i32; dim];
    for d in 0..dim {
        grad.g[d] += rs(i64::from(dy[d]) * i64::from(c.r_out[d]), 12);
        dr[d] = clamp_act(rs(i64::from(dy[d]) * i64::from(a.g_q12[d]), 12));
    }
    let d_o = a.wo.backward(&c.r_out, &c.r_zmid, &dr, &mut grad.wo)?;

    let mut dq = [[0i64; KV_KEY_DIM]; ATTN_HEADS];
    for (h, hc) in c.heads.iter().enumerate() {
        let doh = &d_o[head_range(h)];
        let dp: Vec<i64> =
            hc.v.iter()
                .map(|vi| {
                    let acc: i64 = (0..KV_KEY_DIM)
                        .map(|d| i64::from(doh[d]) * i64::from(vi[d]))
                        .sum();
                    rs(acc, 15)
                })
                .collect();
        for (i, &pi) in hc.p.iter().enumerate() {
            if pi == 0 {
                continue;
            }
            if let Some(s) = st.slot(hc.picked_step[i]) {
                for d in 0..KV_KEY_DIM {
                    st.dv[s][h][d] += rs(i64::from(pi) * i64::from(doh[d]), 15);
                }
            }
        }
        let (dz, neg_rem) = sparsemax_backward(&hc.p, &dp);
        if neg_rem {
            st.floor_neg_rem += 1;
        }
        for (i, &dzi) in dz.iter().enumerate() {
            if dzi == 0 {
                continue;
            }
            for d in 0..KV_KEY_DIM {
                dq[h][d] += rs(dzi * i64::from(hc.k[i][d]), KV_SCORE_SHIFT);
            }
            if let Some(s) = st.slot(hc.picked_step[i]) {
                for d in 0..KV_KEY_DIM {
                    st.dk[s][h][d] += rs(dzi * i64::from(c.q_hat[h][d]), KV_SCORE_SHIFT);
                }
            }
        }
    }

    // This step's own entry is complete: every query that read it came at this step or later.
    let mut dk_full = vec![0i32; dim];
    let mut dv_full = vec![0i32; dim];
    let mut dq_full = vec![0i32; dim];
    for h in 0..ATTN_HEADS {
        let r = head_range(h);
        let dkh: Vec<i32> = st.dk[own][h].iter().map(|&v| clamp_act(v)).collect();
        let dk_raw = rmsnorm_backward_fast_q15(
            &c.k_out[r.clone()],
            &a.gk_q12[r.clone()],
            c.k_rms[h],
            &dkh,
            &mut grad.gk[r.clone()],
        );
        dk_full[r.clone()].copy_from_slice(&dk_raw);
        for (d, &v) in st.dv[own][h].iter().enumerate() {
            dv_full[h * KV_KEY_DIM + d] = clamp_act(v);
        }
        let dqh: Vec<i32> = dq[h].iter().map(|&v| clamp_act(v)).collect();
        let dq_raw = rmsnorm_backward_fast_q15(
            &c.q_out[r.clone()],
            &a.gq_q12[r.clone()],
            c.q_rms[h],
            &dqh,
            &mut grad.gq[r.clone()],
        );
        dq_full[r].copy_from_slice(&dq_raw);
    }
    let dn_k = a.wk.backward(&c.k_out, &c.k_zmid, &dk_full, &mut grad.wk)?;
    let dn_v = a.wv.backward(&c.v_out, &c.v_zmid, &dv_full, &mut grad.wv)?;
    let dn_q = a.wq.backward(&c.q_out, &c.q_zmid, &dq_full, &mut grad.wq)?;
    let dn: Vec<i32> = (0..dim)
        .map(|d| clamp_act(i64::from(dn_q[d]) + i64::from(dn_k[d]) + i64::from(dn_v[d])))
        .collect();
    let dxa = rmsnorm_backward_fast_q15(&c.x_in, &a.norm_q12, c.rms, &dn, &mut grad.norm);
    for d in 0..dim {
        dx[d] = clamp_act(i64::from(dy[d]) + i64::from(dxa[d]));
    }
    Ok(())
}

/// Seed of the block at trunk layer `layer` (each block then XORs [`ATTN_SEED_XOR`]).
pub fn attn_block_seed(seed: u64, layer: usize) -> u64 {
    seed.wrapping_add((layer as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

/// The SHEET's placement for an `n`-layer trunk: every even layer from 2 up to `n - 2`
/// (layers 2, 4, 6 and 8 of the 10-layer `UORBFY04` trunk).
pub fn attn_default_layers(n_layers: usize) -> Vec<usize> {
    (2..n_layers.saturating_sub(1)).step_by(2).collect()
}

/// The attention sublayers of a trunk: `layers[i]` (strictly increasing) holds `blocks[i]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrunkAttnStack {
    pub layers: Vec<usize>,
    pub blocks: Vec<TrunkAttn>,
}

impl TrunkAttnStack {
    pub fn new_seeded(dim: usize, n_layers: usize, layers: Vec<usize>, seed: u64) -> Result<Self> {
        Self::check_layers(&layers, n_layers)?;
        let blocks = layers
            .iter()
            .map(|&l| TrunkAttn::new_seeded(dim, attn_block_seed(seed, l)))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self { layers, blocks })
    }

    pub fn check_layers(layers: &[usize], n_layers: usize) -> Result<()> {
        if layers.is_empty()
            || layers.windows(2).any(|w| w[0] >= w[1])
            || layers.iter().any(|&l| l >= n_layers)
        {
            return Err(crate::Error::Invalid(format!(
                "trunk attention layers {layers:?} must be strictly increasing, nonempty and < {n_layers}"
            )));
        }
        Ok(())
    }

    /// Which block sits at trunk layer `l`, if any.
    pub fn slot(&self, l: usize) -> Option<usize> {
        self.layers.iter().position(|&x| x == l)
    }

    pub fn param_count(&self) -> usize {
        self.blocks.iter().map(|b| b.param_count()).sum()
    }
}

impl TrunkAttn {
    pub fn param_count(&self) -> usize {
        let lin =
            |l: &ButterflyLinear| l.b_in.shears.len() + l.diag_q12.len() + l.b_out.shears.len();
        self.norm_q12.len()
            + lin(&self.wq)
            + lin(&self.wk)
            + lin(&self.wv)
            + lin(&self.wo)
            + self.gq_q12.len()
            + self.gk_q12.len()
            + self.g_q12.len()
    }
}

/// Per-sequence state of a trunk's attention: one memory per block and the step counter that
/// names each entry. A BOS clears the memories; the counter keeps running.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttnStackMemory {
    pub mems: Vec<AttnMemory>,
    pub next_step: usize,
}

impl AttnStackMemory {
    pub fn for_stack(stack: Option<&TrunkAttnStack>) -> Self {
        Self {
            mems: vec![AttnMemory::default(); stack.map_or(0, |s| s.blocks.len())],
            next_step: 0,
        }
    }

    /// A BOS: no entry before it can be read after it.
    pub fn reset(&mut self) {
        for m in &mut self.mems {
            m.reset();
        }
    }
}

/// Test-only: makes a block live as the SHEET's oracles require (`g` in `±[64, 2048]`, QK gains
/// in `[2048, 3840] ∪ [4352, 6144]`, strong values, uneven norm gains).
#[cfg(test)]
pub(crate) fn make_live_for_tests(a: &mut TrunkAttn, seed: u64) {
    let mut s = seed ^ 0xA77;
    let mut next = move |m: i64| -> i64 {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((s >> 33) as i64 % (2 * m + 1)) - m
    };
    for g in a.g_q12.iter_mut() {
        let m = next(2048 - 64);
        *g = (if m >= 0 { 64 + m } else { m - 64 }) as i16;
    }
    for g in a.gq_q12.iter_mut().chain(a.gk_q12.iter_mut()) {
        let m = next(896);
        *g = (if m >= 0 { 4352 + 2 * m } else { 3840 + 2 * m }) as i16;
    }
    for (i, v) in a.wv.diag_q12.iter_mut().enumerate() {
        *v = 4096 * 6 + ((i % 64) as i16) * 8;
    }
    for (i, n) in a.norm_q12.iter_mut().enumerate() {
        *n = 4096 + ((i % 17) as i16) * 64 - 512;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: u64) -> impl FnMut(i64) -> i64 {
        let mut s = seed;
        move |m: i64| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((s >> 33) as i64 % (2 * m + 1)) - m
        }
    }

    /// A value in `[lo, hi]` or `[-hi, -lo]` (never near zero).
    fn away_from_zero(next: &mut impl FnMut(i64) -> i64, lo: i64, hi: i64) -> i16 {
        let m = next(hi - lo);
        (if m >= 0 { lo + m } else { m - lo }) as i16
    }

    /// A live sublayer as the SHEET's oracles require: `g` in `±[64, 2048]`, QK gains in
    /// `[2048, 3840] U [4352, 6144]`, strong values.
    fn live(dim: usize, seed: u64) -> TrunkAttn {
        let mut a = TrunkAttn::new_seeded(dim, seed).unwrap();
        let mut next = lcg(seed ^ 0xA77);
        for g in a.g_q12.iter_mut() {
            *g = away_from_zero(&mut next, 64, 2048);
        }
        for g in a.gq_q12.iter_mut().chain(a.gk_q12.iter_mut()) {
            let m = next(896);
            *g = (if m >= 0 { 4352 + 2 * m } else { 3840 + 2 * m }) as i16;
        }
        for (i, v) in a.wv.diag_q12.iter_mut().enumerate() {
            *v = 4096 * 6 + ((i % 64) as i16) * 8;
        }
        for (i, n) in a.norm_q12.iter_mut().enumerate() {
            *n = 4096 + ((i % 17) as i16) * 64 - 512;
        }
        a
    }

    struct Probe {
        a: TrunkAttn,
        xs: Vec<Vec<i32>>,
        w: Vec<Vec<i32>>,
    }

    impl Probe {
        fn new(dim: usize, steps: usize, seed: u64) -> Self {
            let mut next = lcg(seed);
            let xs = (0..steps)
                .map(|_| (0..dim).map(|_| next(30_000) as i32).collect())
                .collect();
            let w = (0..steps)
                .map(|_| (0..dim).map(|_| next(4_096) as i32).collect())
                .collect();
            Self {
                a: live(dim, seed),
                xs,
                w,
            }
        }

        fn loss_with(a: &TrunkAttn, xs: &[Vec<i32>], w: &[Vec<i32>]) -> i128 {
            let mut mem = AttnMemory::default();
            let mut loss = 0i128;
            for (t, x0) in xs.iter().enumerate() {
                let mut x = x0.clone();
                attn_forward(a, &mut mem, &mut x, t).unwrap();
                for (u, v) in x.iter().zip(&w[t]) {
                    loss += i128::from(*u) * i128::from(*v);
                }
            }
            loss
        }

        /// `(dx per step, parameter gradient, back state)` for `L = sum_t w_t . y_t`.
        fn backward(&self) -> (Vec<Vec<i32>>, AttnGrad, AttnBackState) {
            let mut mem = AttnMemory::default();
            let caches: Vec<AttnStepCache> = self
                .xs
                .iter()
                .enumerate()
                .map(|(t, x0)| {
                    let mut x = x0.clone();
                    attn_forward(&self.a, &mut mem, &mut x, t).unwrap()
                })
                .collect();
            let mut grad = AttnGrad::zeros_for(&self.a);
            let mut st = AttnBackState::new(0, self.xs.len());
            let mut dxs = self.w.clone();
            for t in (0..self.xs.len()).rev() {
                attn_backward_step(&self.a, &caches[t], &mut dxs[t], &mut st, &mut grad).unwrap();
            }
            (dxs, grad, st)
        }
    }

    /// Agreement of an analytic gradient with central finite differences, with the thresholds
    /// of `kv_trunk_gradient_matches_finite_differences` (cos > 0.99, rel L2 < 0.1, 99% sign).
    fn assert_fd(name: &str, pairs: &[(f64, f64)], big: f64) {
        let (mut num, mut da, mut df) = (0f64, 0f64, 0f64);
        let (mut checked, mut sign_ok, mut live) = (0usize, 0usize, 0usize);
        for &(a, f) in pairs {
            num += a * f;
            da += a * a;
            df += f * f;
            if a != 0.0 {
                live += 1;
            }
            if f.abs() > big {
                checked += 1;
                if a.signum() == f.signum() {
                    sign_ok += 1;
                }
            }
        }
        let cos = num / (da.sqrt() * df.sqrt());
        let rel = ((da - 2.0 * num + df).max(0.0) / df).sqrt();
        eprintln!(
            "{name} FD: n {} live {live} checked {checked} sign {sign_ok} cos {cos:.4} rel {rel:.4}",
            pairs.len()
        );
        assert!(live > 0, "{name}: analytic gradient is all zero");
        assert!(
            checked >= 8 && 100 * sign_ok >= 99 * checked,
            "{name}: sign {sign_ok}/{checked}"
        );
        assert!(cos > 0.99 && rel < 0.1, "{name}: cos {cos} rel {rel}");
    }

    #[test]
    fn zero_gain_is_an_exact_no_op_with_only_a_gain_gradient() {
        let mut p = Probe::new(256, 6, 485);
        p.a.g_q12.fill(0);
        let mut mem = AttnMemory::default();
        for (t, x0) in p.xs.iter().enumerate() {
            let mut x = x0.clone();
            attn_forward(&p.a, &mut mem, &mut x, t).unwrap();
            assert_eq!(&x, x0);
        }
        let (dxs, grad, _) = p.backward();
        assert_eq!(dxs, p.w, "no-op sublayer must pass dx through unchanged");
        assert!(grad.g.iter().any(|&v| v != 0), "the gain must still learn");
        for (name, v) in [
            ("norm", &grad.norm),
            ("gq", &grad.gq),
            ("gk", &grad.gk),
            ("wq.diag", &grad.wq.diag_q12),
            ("wk.diag", &grad.wk.diag_q12),
            ("wv.diag", &grad.wv.diag_q12),
            ("wo.diag", &grad.wo.diag_q12),
        ] {
            assert!(v.iter().all(|&g| g == 0), "{name} must be zero at g = 0");
        }
    }

    #[test]
    fn live_sublayer_changes_the_state_and_every_family_has_a_gradient() {
        let p = Probe::new(256, 10, 0x485_0001);
        let mut off = p.a.clone();
        off.g_q12.fill(0);
        let (mut m_on, mut m_off) = (AttnMemory::default(), AttnMemory::default());
        let mut differs = false;
        for (t, x0) in p.xs.iter().enumerate() {
            let (mut a, mut b) = (x0.clone(), x0.clone());
            attn_forward(&p.a, &mut m_on, &mut a, t).unwrap();
            attn_forward(&off, &mut m_off, &mut b, t).unwrap();
            differs |= a != b;
        }
        assert!(differs, "a live sublayer must change the state");
        let (_, grad, _) = p.backward();
        for (name, v) in [
            ("norm", &grad.norm),
            ("gq", &grad.gq),
            ("gk", &grad.gk),
            ("g", &grad.g),
            ("wq.diag", &grad.wq.diag_q12),
            ("wk.diag", &grad.wk.diag_q12),
            ("wv.diag", &grad.wv.diag_q12),
            ("wo.diag", &grad.wo.diag_q12),
            ("wq.b_in", &grad.wq.b_in),
            ("wk.b_in", &grad.wk.b_in),
            ("wv.b_in", &grad.wv.b_in),
            ("wo.b_out", &grad.wo.b_out),
        ] {
            assert!(v.iter().any(|&g| g != 0), "{name} has no nonzero gradient");
        }
    }

    /// O3 (input): the gradient at the sublayer's input against central differences.
    /// The step is 256 (under 1% of the inputs' range): every one-unit rounding flip in the
    /// RMSNorms and butterflies moves the probe loss by up to |w| = 4096, and at h = 8..64 those
    /// flips swamp the difference quotient (measured: one coordinate gave 22240, 4775, 2413 and
    /// -2831 at h = 8, 16, 64, 256 against an analytic -2625).
    #[test]
    fn input_gradient_matches_finite_differences() {
        let (dim, steps, h) = (256usize, 8usize, 256i32);
        let p = Probe::new(dim, steps, 0x485_0003);
        let (dxs, _, st) = p.backward();
        assert!(
            st.floor_neg_rem > 0,
            "no negative sparsemax sum that |S| does not divide was exercised"
        );
        let mut pairs = Vec::new();
        for t in 0..steps {
            for d in (0..dim).step_by(5) {
                let mut xp = p.xs.clone();
                xp[t][d] += h;
                let mut xm = p.xs.clone();
                xm[t][d] -= h;
                let fd = (Probe::loss_with(&p.a, &xp, &p.w) - Probe::loss_with(&p.a, &xm, &p.w))
                    as f64
                    / f64::from(2 * h);
                // Remove the identity path (dy = w passes straight through) so only the
                // sublayer's own contribution is compared.
                let w = f64::from(p.w[t][d]);
                pairs.push((f64::from(dxs[t][d]) - w, fd - w));
            }
        }
        assert_fd("input", &pairs, 64.0);
    }

    /// O3 (parameters): every i16 family against central differences on sampled coordinates.
    #[test]
    fn parameter_gradients_match_finite_differences() {
        let p = Probe::new(256, 8, 0x485_0004);
        let (_, grad, _) = p.backward();
        type Get = fn(&mut TrunkAttn) -> &mut Vec<i16>;
        let families: [(&str, Get, &Vec<i64>, i16, usize); 8] = [
            ("g", |a| &mut a.g_q12, &grad.g, 64, 3),
            ("gq", |a| &mut a.gq_q12, &grad.gq, 64, 3),
            ("gk", |a| &mut a.gk_q12, &grad.gk, 64, 3),
            ("norm", |a| &mut a.norm_q12, &grad.norm, 64, 3),
            ("wq.diag", |a| &mut a.wq.diag_q12, &grad.wq.diag_q12, 64, 3),
            ("wk.diag", |a| &mut a.wk.diag_q12, &grad.wk.diag_q12, 64, 3),
            ("wv.diag", |a| &mut a.wv.diag_q12, &grad.wv.diag_q12, 64, 3),
            ("wo.diag", |a| &mut a.wo.diag_q12, &grad.wo.diag_q12, 64, 3),
        ];
        for (name, get, g, h, stride) in families {
            let len = get(&mut p.a.clone()).len();
            let mut pairs = Vec::new();
            for i in (0..len).step_by(stride) {
                let mut ap = p.a.clone();
                get(&mut ap)[i] += h;
                let mut am = p.a.clone();
                get(&mut am)[i] -= h;
                let fd = (Probe::loss_with(&ap, &p.xs, &p.w) - Probe::loss_with(&am, &p.xs, &p.w))
                    as f64
                    / f64::from(2 * h);
                pairs.push((g[i] as f64, fd));
            }
            assert_fd(name, &pairs, 4096.0);
        }
    }

    /// O1 forced tie: twelve entries share one key, so every head's 8th pick ties with the
    /// 9th entry. The serving step must pick as the training forward does (lower index first).
    #[test]
    fn serve_matches_forward_on_a_forced_tie() {
        let mut a = TrunkAttn::new_seeded(256, 11).unwrap();
        super::make_live_for_tests(&mut a, 11);
        let mut next = lcg(5);
        let x: Vec<i32> = (0..256).map(|_| next(20_000) as i32).collect();
        let c0 = attn_forward(&a, &mut AttnMemory::default(), &mut x.clone(), 100).unwrap();
        let mut mem = AttnMemory::default();
        for j in 0..12usize {
            let mut v = [[0i32; KV_KEY_DIM]; ATTN_HEADS];
            for (h, vh) in v.iter_mut().enumerate() {
                for (d, vd) in vh.iter_mut().enumerate() {
                    *vd = ((j * 977 + d * 131 + h * 61) % 8000) as i32 - 4000;
                }
            }
            mem.entries.push_back(AttnEntry {
                step: j,
                k: c0.q_hat,
                v,
            });
        }
        let (mut m1, mut m2) = (mem.clone(), mem.clone());
        let (mut x1, mut x2) = (x.clone(), x.clone());
        let c1 = attn_forward(&a, &mut m1, &mut x1, 12).unwrap();
        attn_step_serve(&a, &mut m2, &mut x2, 12).unwrap();
        for (h, hc) in c1.heads.iter().enumerate() {
            assert_eq!(hc.z.len(), 8);
            let unpicked: Vec<usize> = (0..12).filter(|j| !hc.picked_step.contains(j)).collect();
            let tie = unpicked
                .iter()
                .find(|&&j| kv_score(&c1.q_hat[h], &mem.entries[j].k[h]) == hc.z[7])
                .copied();
            let j9 =
                tie.unwrap_or_else(|| panic!("head {h}: the 8th pick ties with no other entry"));
            assert_ne!(
                hc.v[7], mem.entries[j9].v[h],
                "head {h}: tied values must differ"
            );
            assert!(
                hc.p[7] > 0,
                "head {h}: the tied 8th pick must be in the support"
            );
        }
        assert_eq!(m1, m2);
        assert_eq!(x1, x2, "serving and training forward disagree on a tie");
        assert_ne!(x1, x, "the case must be live");
    }

    #[test]
    fn sparsemax_backward_floors_a_negative_sum() {
        // Support {0, 1, 2} (p > 0), sum -7: floor(-7 / 3) = -3, so dz = dp + 3.
        let (dz, neg) = sparsemax_backward(&[9000, 5000, 1, 0], &[-4, -2, -1, 50]);
        assert!(neg);
        assert_eq!(dz, vec![-1, 1, 2, 0]);
        let (dz, neg) = sparsemax_backward(&[1, 1, 0], &[-4, -2, 9]);
        assert!(!neg);
        assert_eq!(dz, vec![-1, 1, 0]);
    }

    #[test]
    fn window_keeps_the_last_entries_and_bos_clears() {
        let a = live(256, 7);
        let mut mem = AttnMemory::default();
        let mut next = lcg(9);
        for t in 0..ATTN_WINDOW + 3 {
            let mut x: Vec<i32> = (0..256).map(|_| next(20_000) as i32).collect();
            attn_forward(&a, &mut mem, &mut x, t).unwrap();
        }
        assert_eq!(mem.entries.len(), ATTN_WINDOW);
        assert_eq!(mem.entries.front().unwrap().step, 3);
        mem.reset();
        let mut x: Vec<i32> = (0..256).map(|_| next(20_000) as i32).collect();
        let c = attn_forward(&a, &mut mem, &mut x, 0).unwrap();
        for hc in &c.heads {
            assert_eq!(
                hc.picked_step,
                vec![0],
                "after BOS only the token itself is visible"
            );
        }
    }

    /// Picks of an earlier window's entries add nothing to its accumulators (they are
    /// constants), while the current window's are filled.
    #[test]
    fn earlier_window_entries_get_no_gradient() {
        let p = Probe::new(256, 8, 0x485_0006);
        let mut mem = AttnMemory::default();
        let caches: Vec<AttnStepCache> =
            p.xs.iter()
                .enumerate()
                .map(|(t, x0)| {
                    let mut x = x0.clone();
                    attn_forward(&p.a, &mut mem, &mut x, t).unwrap()
                })
                .collect();
        assert!(
            caches[4..]
                .iter()
                .any(|c| c.heads.iter().any(|h| h.picked_step.iter().any(|&s| s < 4))),
            "the case must pick into the earlier window"
        );
        let mut grad = AttnGrad::zeros_for(&p.a);
        let mut st = AttnBackState::new(4, 4);
        let mut dxs = p.w.clone();
        for t in (4..8).rev() {
            attn_backward_step(&p.a, &caches[t], &mut dxs[t], &mut st, &mut grad).unwrap();
        }
        assert!(st.dk.iter().any(|s| s.iter().flatten().any(|&v| v != 0)));
        assert!(attn_backward_step(&p.a, &caches[3], &mut dxs[3], &mut st, &mut grad).is_err());
        // The windowed state must hold exactly what a state over all eight steps holds for
        // steps 4..8 when the same backward runs: a slot that wrapped or shifted would differ.
        let mut grad_full = AttnGrad::zeros_for(&p.a);
        let mut full = AttnBackState::new(0, 8);
        let mut dxs_full = p.w.clone();
        for t in (4..8).rev() {
            attn_backward_step(
                &p.a,
                &caches[t],
                &mut dxs_full[t],
                &mut full,
                &mut grad_full,
            )
            .unwrap();
        }
        assert_eq!(st.dk[..], full.dk[4..8]);
        assert_eq!(st.dv[..], full.dv[4..8]);
        // The full state does give the earlier entries gradient; the windowed one holds them fixed.
        assert!(full.dk[..4]
            .iter()
            .any(|s| s.iter().flatten().any(|&v| v != 0)));
        assert_eq!(dxs[4..8], dxs_full[4..8]);
    }

    /// claude-497 cancel probe: the prepared projection equals `ButterflyLinear::forward(..).0`
    /// (both butterflies and the Q12 diagonal) on synthetic extreme shear sets, random diagonals
    /// with their extremes, and 10^5 random plus named edge vectors.
    #[test]
    fn prepared_projection_equals_reference() {
        use crate::butterfly_rotor::ButterflyLinear;
        let mut next = lcg(0x497);
        let edge = [
            ACT_CLAMP - 1,
            ACT_CLAMP,
            ACT_CLAMP + 1,
            1 << 30,
            i32::MAX,
            i32::MIN,
            -ACT_CLAMP,
            -(1 << 30),
        ];
        // The trunk's SAFE_NORM2 bound, for vectors just either side of it.
        let safe_norm = i64::from(ACT_CLAMP >> 1);
        let shear_sets: [(&str, fn(usize) -> i16); 6] = [
            ("seeded", |_| 0),
            ("max", |_| i16::MAX),
            ("neg_max", |_| -i16::MAX),
            ("min", |_| i16::MIN),
            ("zero", |_| 0),
            ("alternating", |i| if i % 2 == 0 { i16::MAX } else { i16::MIN }),
        ];
        let mut total = 0usize;
        for dim in [256usize, 512] {
            let stages = dim.trailing_zeros() as usize;
            assert!(stages <= 12, "attention dim {dim}");
            for (name, f) in shear_sets {
                let mut w = ButterflyLinear::new_seeded(dim, 0x497 ^ dim as u64, ATTN_INIT_SHEAR).unwrap();
                assert_eq!(w.b_in.stages, stages);
                if name != "seeded" {
                    for (i, s) in w.b_in.shears.iter_mut().chain(w.b_out.shears.iter_mut()).enumerate() {
                        *s = f(i);
                    }
                }
                for g in w.diag_q12.iter_mut() {
                    *g = match next(3) {
                        -3 => i16::MIN,
                        3 => i16::MAX,
                        _ => next(i64::from(i16::MAX)) as i16,
                    };
                }
                let p = w.prepare();
                let mut check = |x: &[i32], what: &str| {
                    assert_eq!(p.forward(x).unwrap(), w.forward(x).unwrap().0, "{name} dim {dim} {what}");
                    total += 1;
                };
                for k in 0..8_400 {
                    let m = match k % 3 {
                        0 => 1_000,
                        1 => i64::from(ACT_CLAMP),
                        _ => i64::from(i32::MAX),
                    };
                    let x: Vec<i32> = (0..dim).map(|_| next(m) as i32).collect();
                    check(&x, "random");
                }
                for k in 0..64 {
                    let x: Vec<i32> =
                        (0..dim).map(|_| edge[(next(1_000).unsigned_abs() as usize + k) % edge.len()]).collect();
                    check(&x, "edge fill");
                }
                for &e in &edge {
                    for pos in [0, 1, dim / 2, dim - 1] {
                        let mut x = vec![0i32; dim];
                        x[pos] = e;
                        check(&x, "spike");
                    }
                }
                // All entries equal: norm2 = dim * v^2 just below and above SAFE_NORM2.
                let v = (safe_norm * safe_norm / dim as i64).isqrt();
                for c in [v - 1, v, v + 1, v + 2] {
                    check(&vec![c as i32; dim], "norm edge");
                    check(&vec![-c as i32; dim], "norm edge");
                }
                assert!(p.forward(&vec![0; dim + 2]).is_err());
            }
        }
        assert!(total >= 100_000, "vectors checked {total}");
    }
}
