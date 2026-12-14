//! The in-context associative read of `UORBFY04` (claude-457, D94): pure integer pieces.
//!
//! Each function here is one step of the read, written so a CUDA port can mirror it line by
//! line. Rounding everywhere is `(acc + 2^(s-1)) >> s` on i64 (arithmetic shift, half rounds
//! toward +inf), the convention of `head_dot_q15` in `butterfly_rotor_v4.rs`.

use crate::butterfly_rotor::ACT_CLAMP;
use crate::butterfly_relation_transport::{RelationTransport, RELATION_PAIRS};

/// Width of the query and key vectors.
pub const KV_KEY_DIM: usize = 64;
/// Number of entries the read selects.
pub const KV_TOP_K: usize = 8;
/// Q15 one, the sum the sparsemax weights target.
pub const KV_ONE_Q15: i64 = 1 << 15;
/// Total right shift of a score: Q15 plus 3.
pub const KV_SCORE_SHIFT: u32 = 15 + 3;

/// AR028b research-only per-thread source-score competition shift.
/// Production/nonresearch builds always use 0.
#[cfg(feature = "butterfly-research")]
thread_local! {
    static AR028B_NATIVE_SCORE_SHIFT: std::cell::Cell<u32> =
        const { std::cell::Cell::new(0) };
}

#[cfg(feature = "butterfly-research")]
pub fn research_set_native_score_shift(shift: u32) {
    assert!(matches!(shift, 0 | 8), "AR028b frozen score arms");
    AR028B_NATIVE_SCORE_SHIFT.with(|s| s.set(shift));
}

#[inline(always)]
fn research_native_score_shift() -> u32 {
    #[cfg(feature = "butterfly-research")]
    { return AR028B_NATIVE_SCORE_SHIFT.with(|s| s.get()); }
    #[cfg(not(feature = "butterfly-research"))]
    { 0 }
}

#[inline(always)]
fn round_shift_i64(acc: i64, shift: u32) -> i64 {
    (acc + (1i64 << (shift - 1))) >> shift
}

/// Floor division toward minus infinity, `d > 0`.
#[inline(always)]
pub fn kv_floor_div(n: i64, d: i64) -> i64 {
    debug_assert!(d > 0);
    let q = n / d;
    if (n % d != 0) && (n < 0) {
        q - 1
    } else {
        q
    }
}

/// Score of one entry: `clamp_i32((sum_{d<64} q[d]*c[d] + 2^17) >> 18)`, the sum in i64.
pub fn kv_score(q: &[i32; KV_KEY_DIM], c: &[i32; KV_KEY_DIM]) -> i32 {
    let mut acc = 0i64;
    for d in 0..KV_KEY_DIM {
        acc += i64::from(q[d]) * i64::from(c[d]);
    }
    kv_score_of_sum(acc)
}

/// [`kv_score`] from its sum.
#[inline(always)]
pub(crate) fn kv_score_of_sum(acc: i64) -> i32 {
    round_shift_i64(acc, KV_SCORE_SHIFT).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// Research-only competition score, the original public kv_score is
/// unchanged and its native Q18 oracle remains valid.
#[inline(always)]
fn native_competition_score(q: &[i32; KV_KEY_DIM], k: &[i32; KV_KEY_DIM]) -> i32 {
    let score=kv_score(q,k);
    let shift=research_native_score_shift();
    if shift==0 {score}
    else {round_shift_i64(i64::from(score),shift) as i32}
}

// AR028k frozen RESEARCH-only key competition: original, original
// shift8, integer key-angle balance, or causal key displacement.
#[cfg(feature = "butterfly-research")]
thread_local! {
    static AR028K_KEY_GEOMETRY_MODE: std::cell::Cell<u32> =
        const { std::cell::Cell::new(0) };
}

#[cfg(feature = "butterfly-research")]
pub fn research_set_native_key_geometry_mode(mode: u32) {
    assert!(mode <= 3, "AR028k frozen modes 0..3");
    AR028K_KEY_GEOMETRY_MODE.with(|s| s.set(mode));
}

#[inline(always)]
fn native_key_geometry_mode() -> u32 {
    #[cfg(feature = "butterfly-research")]
    {
        return AR028K_KEY_GEOMETRY_MODE.with(|s| s.get());
    }
    #[cfg(not(feature = "butterfly-research"))]
    {
        0
    }
}

/// No actor/protocol source identity, output target, or causal writer label
/// enters the research-only scorer. Only Q, K and previous physical K from
/// the same causal head are available.
#[inline]
pub fn research_native_candidate_geometry_score(
    q: &[i32; KV_KEY_DIM],
    k: &[i32; KV_KEY_DIM],
    previous: Option<&[i32; KV_KEY_DIM]>,
) -> i32 {
    match native_key_geometry_mode() {
        0 => native_competition_score(q, k),
        1 => round_shift_i64(i64::from(kv_score(q, k)), 8) as i32,
        2 => {
            let sq = k
                .iter()
                .map(|&v| {
                    let x = i64::from(v);
                    (x * x) as u64
                })
                .sum::<u64>();
            let norm = sq.isqrt().max(1);
            let balanced = (i128::from(kv_score(q, k)) * 32768i128) / i128::from(norm);
            let limited = balanced.clamp(i128::from(i32::MIN), i128::from(i32::MAX)) as i64;
            round_shift_i64(limited, 8) as i32
        }
        3 => {
            let total = q
                .iter()
                .enumerate()
                .map(|(d, &v)| {
                    let prev = previous.map_or(0i64, |p| i64::from(p[d]));
                    i64::from(v) * (i64::from(k[d]) - prev)
                })
                .sum::<i64>();
            let raw = round_shift_i64(total, KV_SCORE_SHIFT)
                .clamp(i64::from(i32::MIN), i64::from(i32::MAX));
            round_shift_i64(raw, 8) as i32
        }
        _ => unreachable!("frozen research-only key geometry mode"),
    }
}

/// The top `min(K, scores.len())` entries by score, descending; ties go to the lower index.
/// Returns `(index, score)` pairs in that order.
pub fn kv_top_k(scores: &[i32]) -> Vec<(usize, i32)> {
    let mut picked: Vec<(usize, i32)> = Vec::with_capacity(KV_TOP_K);
    for (j, &s) in scores.iter().enumerate() {
        // Insert after every entry with score >= s (lower index wins a tie).
        let pos = picked
            .iter()
            .position(|&(_, ps)| ps < s)
            .unwrap_or(picked.len());
        if pos < KV_TOP_K {
            picked.insert(pos, (j, s));
            picked.truncate(KV_TOP_K);
        }
    }
    picked
}

/// Exact integer sparsemax in Q15 over scores `z` sorted descending (as `kv_top_k` returns).
///
/// Finds the largest `k` in `1..=z.len()` with `ONE + k*z_k > sum_{i<=k} z_i` (i64), sets
/// `tau = floor_div(sum_{i<=k} z_i - ONE, k)` and returns `p_i = max(z_i - tau, 0)` and `k`.
/// Because `tau` is floored, `sum p` lies in `ONE ..= ONE + k - 1` (exactly `ONE` when `k`
/// divides `sum - ONE`); weights are never negative and are non-zero only on the first `k`.
pub fn kv_sparsemax(z: &[i32]) -> (Vec<i32>, usize) {
    if z.is_empty() {
        return (Vec::new(), 0);
    }
    let mut support = 1usize;
    let mut support_sum = i64::from(z[0]);
    let mut running = 0i64;
    for (i, &zi) in z.iter().enumerate() {
        let k = (i + 1) as i64;
        running += i64::from(zi);
        if KV_ONE_Q15 + k * i64::from(zi) > running {
            support = i + 1;
            support_sum = running;
        }
    }
    let tau = kv_floor_div(support_sum - KV_ONE_Q15, support as i64);
    let p = z
        .iter()
        .map(|&zi| (i64::from(zi) - tau).max(0) as i32)
        .collect();
    (p, support)
}

/// Readout: `r[d] = clamp_act((sum_i p_i * u_i[d] + 2^14) >> 15)`, the sum in i64.
pub fn kv_combine(p: &[i32], values: &[&[i32]], out: &mut [i32]) {
    for (d, o) in out.iter_mut().enumerate() {
        let mut acc = 0i64;
        for (&pi, u) in p.iter().zip(values) {
            acc += i64::from(pi) * i64::from(u[d]);
        }
        *o = round_shift_i64(acc, 15).clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP)) as i32;
    }
}

/// Residual add: `x[d] = clamp_act(x[d] + ((o_gain_q12[d] * r[d] + 2^11) >> 12))`.
pub fn kv_residual_add(x: &mut [i32], o_gain_q12: &[i16], r: &[i32]) {
    for ((xd, &g), &rd) in x.iter_mut().zip(o_gain_q12).zip(r) {
        let add = round_shift_i64(i64::from(g) * i64::from(rd), 12);
        *xd = (i64::from(*xd) + add).clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP)) as i32;
    }
}

// ---------------------------------------------------------------------------
// The read as a model component: parameters, per-sequence memory, forward, backward.
// ---------------------------------------------------------------------------

use crate::butterfly_rotor::{ButterflyLinear, ButterflyLinearGrad, PreparedButterflyLinear, Q12_ONE};
use crate::butterfly_rotor_v3::{rmsnorm_backward_fast_q15, rmsnorm_forward_fast_q15};
use crate::Result;

/// Shear amplitude of the read's projections at initialization (the model's own `init_shear`).
pub const KV_INIT_SHEAR: i32 = 12_288;

/// Round-shift by `s` then clamp to the activation range, on an i64.
#[inline(always)]
fn rs_clamp(acc: i64, s: u32) -> i32 {
    round_shift_i64(acc, s).clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP)) as i32
}

#[inline(always)]
fn clamp_i64_act(v: i64) -> i32 {
    v.clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP)) as i32
}

/// Parameters of the read (all i16, Q12 gains and Q15 shears).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KvRead {
    /// Q12 gain of the read's own RMSNorm of the trunk output.
    pub norm_q12: Vec<i16>,
    /// Query projection; the query is the first [`KV_KEY_DIM`] coordinates of its output.
    pub wq: ButterflyLinear,
    /// Key projection; the key is the first [`KV_KEY_DIM`] coordinates of its output.
    pub wk: ButterflyLinear,
    /// Value projection of the input embedding row of the current token.
    pub wv: ButterflyLinear,
    /// Q12 output gain; `0` everywhere makes the read an exact no-op.
    pub o_gain_q12: Vec<i16>,
    /// The pointer's copy gate (claude-459); `None` is the read without a pointer.
    pub copy: Option<KvCopyGate>,
    /// The explicit opt-in, research-only native causal geometric read/write.
    pub relation_transport: Option<RelationTransport>,
}

impl KvRead {
    /// A fresh read: unit norm gain, seeded projections, zero output gain (an exact no-op).
    pub fn new_seeded(dim: usize, seed: u64) -> Result<Self> {
        if dim < KV_KEY_DIM {
            return Err(crate::Error::Invalid(format!(
                "KV read needs dim >= {KV_KEY_DIM}, got {dim}"
            )));
        }
        Ok(Self {
            norm_q12: vec![Q12_ONE; dim],
            wq: ButterflyLinear::new_seeded(dim, seed ^ 0x4B56_5100_0000_0001, KV_INIT_SHEAR)?,
            wk: ButterflyLinear::new_seeded(dim, seed ^ 0x4B56_4B00_0000_0002, KV_INIT_SHEAR)?,
            wv: ButterflyLinear::new_seeded(dim, seed ^ 0x4B56_5600_0000_0003, KV_INIT_SHEAR)?,
            o_gain_q12: vec![0; dim],
            copy: None,
            relation_transport: None,
        })
    }

    /// Number of i16 parameters.
    pub fn param_count(&self) -> usize {
        let lin =
            |l: &ButterflyLinear| l.b_in.shears.len() + l.diag_q12.len() + l.b_out.shears.len();
        self.norm_q12.len()
            + lin(&self.wq)
            + lin(&self.wk)
            + lin(&self.wv)
            + self.o_gain_q12.len()
            + self.copy.as_ref().map_or(0, |g| {
                g.w.len()
                    + g.b_q14.len()
                    + g.extra
                        .iter()
                        .map(|x| x.w.len() + x.b_q14.len())
                        .sum::<usize>()
            })
    }
}

// ---------------------------------------------------------------------------
// The pointer (claude-459, Gate 0c): the read's picks vote for their own token ids in the
// output head, mixed with the head's scores by a learned integer gate.
// ---------------------------------------------------------------------------

/// Right shift of the copy gate's dot product `sum_d w[d] * n[d]` (`n` is Q15 with unit RMS).
pub const KV_GATE_SHIFT: u32 = 24;
/// Initial copy-gate bias in Q14; the gate starts at `2 * 4096 = 8192` (Q15, a quarter).
pub const KV_GATE_BIAS_INIT_Q14: i16 = 4096;
/// Cells of the coarse head and slots of one cell (the `UORBFY04` 64 x 64 head).
pub const KV_HEAD_CELLS: usize = 64;

/// The copy gate: `g = clamp(2 * b + rs(sum_d w[d] * n[d], 24), 0, 32768)`, all integer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KvCopyGate {
    /// One i16 weight per coordinate of the read's normalized trunk state `n`.
    pub w: Vec<i16>,
    /// The bias, Q14, as a one-element slice so the optimizer treats it like any other row.
    pub b_q14: Vec<i16>,
    /// The advancing copy (claude-463): after a copied token the votes step to the next entry
    /// of the passage instead of coming from the query (see [`kv_advance_cursor`]).
    pub advance: bool,
    /// The gates of read heads `1 .. H` (claude-474); empty for the one-head read. Head `h`
    /// queries with `q_out[64h .. 64h+64]` and keys with `c_out[64h .. 64h+64]`.
    pub extra: Vec<KvGateHead>,
}

/// The gate of one extra read head (claude-474): the same form as head 0's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KvGateHead {
    pub w: Vec<i16>,
    pub b_q14: Vec<i16>,
}

/// Most read heads a model may have: four heads of 64 fill `q_out[..256]`.
pub const KV_MAX_HEADS: usize = 4;
/// Initial bias of every gate of a multi-head read, Q14: each `g_h` starts at `2048`, so the
/// heads' sum starts at the one-head read's `8192`.
pub const KV_GATE_BIAS_INIT_MULTI_Q14: i16 = 1024;

impl KvCopyGate {
    /// A fresh gate: `w = 0`, so `g = 8192` on every step.
    pub fn new(dim: usize) -> Self {
        Self {
            w: vec![0; dim],
            b_q14: vec![KV_GATE_BIAS_INIT_Q14],
            advance: false,
            extra: Vec::new(),
        }
    }

    /// Number of read heads, `H`.
    pub fn heads(&self) -> usize {
        1 + self.extra.len()
    }

    /// The upper clamp of every head's gate: `32768 / H` (`32768` for one head).
    pub fn gate_max(&self) -> i64 {
        KV_ONE_Q15 / self.heads() as i64
    }

    /// Head `h`'s gate parameters `(w, b)`; head 0 is this gate's own.
    pub fn head(&self, h: usize) -> (&[i16], &[i16]) {
        if h == 0 {
            (&self.w, &self.b_q14)
        } else {
            (&self.extra[h - 1].w, &self.extra[h - 1].b_q14)
        }
    }

    /// Head `h`'s gate `(g, pre)`, clamped to `0 ..= gate_max()`.
    pub fn gate_of(&self, h: usize, n: &[i32]) -> (i32, i64) {
        let (w, b) = self.head(h);
        kv_gate_eval(w, b[0], n, self.gate_max())
    }
}

fn kv_gate_eval(w: &[i16], b_q14: i16, n: &[i32], max: i64) -> (i32, i64) {
    let mut acc = 0i64;
    for (&w, &v) in w.iter().zip(n) {
        acc += i64::from(w) * i64::from(v);
    }
    let pre = 2 * i64::from(b_q14) + round_shift_i64(acc, KV_GATE_SHIFT);
    (pre.clamp(0, max) as i32, pre)
}

/// The mixture of one head score with every read head's copy score:
/// `rs((32768 - sum_h g_h) * s + sum_h g_h * copy_h, 15)`; one head is [`kv_mix`].
#[inline]
pub fn kv_mix_heads(s: i32, terms: &[(i32, i32)]) -> i32 {
    let gsum: i64 = terms.iter().map(|&(_, g)| i64::from(g)).sum();
    let mut acc = (KV_ONE_Q15 - gsum) * i64::from(s);
    for &(copy, g) in terms {
        acc += i64::from(g) * i64::from(copy);
    }
    round_shift_i64(acc, 15).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// The gate before and after its clamp: `(g, pre)`. The clamp is the only nonlinearity, and
/// it is piecewise linear: the gradient passes where `0 <= pre <= 32768` and stops outside.
pub fn kv_copy_gate(gate: &KvCopyGate, n: &[i32]) -> (i32, i64) {
    let mut acc = 0i64;
    for (&w, &v) in gate.w.iter().zip(n) {
        acc += i64::from(w) * i64::from(v);
    }
    let pre = 2 * i64::from(gate.b_q14[0]) + round_shift_i64(acc, KV_GATE_SHIFT);
    (pre.clamp(0, KV_ONE_Q15) as i32, pre)
}

/// The mixture of one head score with its copy score: `rs((32768 - g) * s + g * copy, 15)`.
#[inline(always)]
pub fn kv_mix(s: i32, copy: i32, g: i32) -> i32 {
    let acc = (KV_ONE_Q15 - i64::from(g)) * i64::from(s) + i64::from(g) * i64::from(copy);
    round_shift_i64(acc, 15).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// The head slot and weight of every pick, in pick order (a zero weight adds nothing forward,
/// but its pick still has a gradient).
/// `vocab_perm[token]` is the token's slot; its cell is `slot / 64`, its place `slot % 64`.
///
/// With the advancing copy (claude-463), a step whose cursor is not empty votes with its
/// cursor entries instead, one slot per cursor entry, and its picks get no copy gradient.
pub fn kv_copy_slots(cache: &KvStepCache, mem: &KvMemory, vocab_perm: &[u16]) -> Vec<(usize, i32)> {
    kv_head_slots(&cache.picked, &cache.p, &cache.cursor, mem, vocab_perm)
}

/// [`kv_copy_slots`] of any read head, from that head's picks, weights and cursor.
pub fn kv_head_slots(
    picked: &[usize],
    p: &[i32],
    cursor: &[(usize, i32)],
    mem: &KvMemory,
    vocab_perm: &[u16],
) -> Vec<(usize, i32)> {
    let slot = |e: usize| usize::from(vocab_perm[usize::from(mem.tokens[e])]);
    if !cursor.is_empty() {
        return cursor.iter().map(|&(e, w)| (slot(e), w)).collect();
    }
    picked.iter().zip(p).map(|(&e, &p)| (slot(e), p)).collect()
}

/// The slots of every read head at one step, head 0 first.
pub fn kv_copy_slots_heads(
    cache: &KvStepCache,
    mem: &KvMemory,
    vocab_perm: &[u16],
) -> Vec<Vec<(usize, i32)>> {
    let mut out = vec![kv_copy_slots(cache, mem, vocab_perm)];
    for h in &cache.extra {
        out.push(kv_head_slots(&h.picked, &h.p, &h.cursor, mem, vocab_perm));
    }
    out
}

/// The advancing copy's cursor at step `step`, whose input token is `tok` (claude-463).
///
/// Every vote `(e, w)` the last step kept moves to `(e + 1, w)` when the token just fed in
/// is the token entry `e` voted for, and entry `e + 1` is visible, is the next step of the
/// same passage, and is older than this step's own entry. The surviving weights are rescaled
/// to Q15 one with floor division, so the cursor's weights sum to at most `32768` and at
/// least `32768 - (len - 1)`. Pure integer; no gradient flows through it.
pub fn kv_advance_cursor(mem: &KvMemory, step: usize, tok: u16) -> Vec<(usize, i32)> {
    kv_advance_cursor_from(mem, &mem.prev_votes, step, tok)
}

/// [`kv_advance_cursor`] of any read head, from that head's last votes (claude-474).
pub fn kv_advance_cursor_from(
    mem: &KvMemory,
    prev_votes: &[(usize, i32)],
    step: usize,
    tok: u16,
) -> Vec<(usize, i32)> {
    let mut cur: Vec<(usize, i32)> = Vec::new();
    for &(e, w) in prev_votes {
        let n = e + 1;
        if w > 0
            && mem.tokens[e] == tok
            && n < mem.tokens.len()
            && n >= mem.start
            && mem.entry_step[n] == mem.entry_step[e] + 1
            && mem.entry_step[n] < step
        {
            cur.push((n, w));
        }
    }
    let sum: i64 = cur.iter().map(|&(_, w)| i64::from(w)).sum();
    if sum > 0 {
        for (_, w) in &mut cur {
            *w = kv_floor_div(i64::from(*w) * KV_ONE_Q15, sum) as i32;
        }
    }
    cur
}

/// Copy score of each coarse cell: the sum of the weights of the picks whose token is in it.
pub fn kv_copy_coarse(slots: &[(usize, i32)]) -> [i32; KV_HEAD_CELLS] {
    let mut c = [0i32; KV_HEAD_CELLS];
    for &(slot, p) in slots {
        c[slot / KV_HEAD_CELLS] += p;
    }
    c
}

/// Copy score of each slot of `cell`: the sum of the weights of the picks of that token.
pub fn kv_copy_fine(slots: &[(usize, i32)], cell: usize) -> [i32; KV_HEAD_CELLS] {
    let mut f = [0i32; KV_HEAD_CELLS];
    for &(slot, p) in slots {
        if slot / KV_HEAD_CELLS == cell {
            f[slot % KV_HEAD_CELLS] += p;
        }
    }
    f
}

/// The pointer's gradient of one step, built by the head's loss: `dp[i]` for each pick and
/// `dg` for the gate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KvCopyGrad {
    pub dp: Vec<i64>,
    pub dg: i64,
    /// Session rows (claude-511): the gate's own local-label term, added to the gate's
    /// pre-clamp gradient whether or not the clamp is in its linear range. Zero elsewhere.
    pub hinge: i64,
    /// Read heads `1 .. H` (claude-474), each with its own picks and gate; empty for one head.
    pub extra: Vec<KvCopyGrad>,
}

impl KvCopyGrad {
    /// A zero gradient for heads whose slots are `slots[h]`, head 0 first.
    pub fn for_slots(slots: &[Vec<(usize, i32)>]) -> Self {
        let mut extra = Vec::new();
        for s in &slots[1..] {
            extra.push(Self {
                dp: vec![0; s.len()],
                dg: 0,
                hinge: 0,
                extra: Vec::new(),
            });
        }
        Self {
            dp: vec![0; slots[0].len()],
            dg: 0,
            hinge: 0,
            extra,
        }
    }

    /// Head `h`'s gradient; head 0 is `self`.
    pub fn head(&self, h: usize) -> &KvCopyGrad {
        if h == 0 {
            self
        } else {
            &self.extra[h - 1]
        }
    }

    /// [`Self::mix_backward`] over every read head of [`kv_mix_heads`]: `copies[h]`, `gs[h]`
    /// and `slots[h]` are head `h`'s copy scores, gate and slots. With one head this is
    /// exactly `mix_backward`.
    pub fn mix_backward_heads(
        &mut self,
        ds: &[i32; KV_HEAD_CELLS],
        s: &[i32; KV_HEAD_CELLS],
        copies: &[[i32; KV_HEAD_CELLS]],
        gs: &[i32],
        slots: &[Vec<(usize, i32)>],
        slot_of: impl Fn(usize) -> Option<usize>,
    ) -> [i32; KV_HEAD_CELLS] {
        let gsum: i64 = gs.iter().map(|&g| i64::from(g)).sum();
        let mut d_head = [0i32; KV_HEAD_CELLS];
        for j in 0..KV_HEAD_CELLS {
            d_head[j] = rs_clamp(i64::from(ds[j]) * (KV_ONE_Q15 - gsum), 15);
        }
        for h in 0..gs.len() {
            let g64 = i64::from(gs[h]);
            let gr = if h == 0 {
                &mut *self
            } else {
                &mut self.extra[h - 1]
            };
            let mut d_copy = [0i64; KV_HEAD_CELLS];
            for j in 0..KV_HEAD_CELLS {
                let d = i64::from(ds[j]);
                d_copy[j] = round_shift_i64(d * g64, 15);
                gr.dg += round_shift_i64(d * (i64::from(copies[h][j]) - i64::from(s[j])), 15);
            }
            for (i, &(slot, _)) in slots[h].iter().enumerate() {
                if let Some(j) = slot_of(slot) {
                    gr.dp[i] += d_copy[j];
                }
            }
        }
        d_head
    }

    /// Backward of the mixture over one level of the head. `ds` is the loss gradient at the
    /// mixed scores `s'`; it returns the gradient at the head's own scores `s`, and adds the
    /// level's share of `dg` and of each pick's `dp` (a pick votes through `slot_of(slot)`,
    /// which names the entry of `copy` it feeds, or `None` when it feeds none; `slots` is
    /// `kv_copy_slots`, one entry per pick).
    pub fn mix_backward(
        &mut self,
        ds: &[i32; KV_HEAD_CELLS],
        s: &[i32; KV_HEAD_CELLS],
        copy: &[i32; KV_HEAD_CELLS],
        g: i32,
        slots: &[(usize, i32)],
        slot_of: impl Fn(usize) -> Option<usize>,
    ) -> [i32; KV_HEAD_CELLS] {
        let g64 = i64::from(g);
        let mut d_head = [0i32; KV_HEAD_CELLS];
        let mut d_copy = [0i64; KV_HEAD_CELLS];
        for j in 0..KV_HEAD_CELLS {
            let d = i64::from(ds[j]);
            d_head[j] = rs_clamp(d * (KV_ONE_Q15 - g64), 15);
            d_copy[j] = round_shift_i64(d * g64, 15);
            self.dg += round_shift_i64(d * (i64::from(copy[j]) - i64::from(s[j])), 15);
        }
        for (i, &(slot, _)) in slots.iter().enumerate() {
            if let Some(j) = slot_of(slot) {
                self.dp[i] += d_copy[j];
            }
        }
        d_head
    }
}

/// Per-sequence memory of the read. Entry `e` pairs the key of step `entry_step[e] - 1` with
/// the value of step `entry_step[e]`; entries before `start` are invisible (a BOS reset).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KvMemory {
    pub keys: Vec<[i32; KV_KEY_DIM]>,
    pub values: Vec<Vec<i32>>,
    /// The token of each entry: the input token of step `entry_step[e]`, whose embedding is
    /// the entry's value (claude-459).
    pub tokens: Vec<u16>,
    pub entry_step: Vec<usize>,
    pub start: usize,
    pub prev_key: Option<[i32; KV_KEY_DIM]>,
    /// Steps taken through this memory (the next step's index).
    pub steps: usize,
    /// The last step's copy votes as `(entry, weight)`, kept only by the advancing copy
    /// (claude-463); empty otherwise.
    pub prev_votes: Vec<(usize, i32)>,
    /// Read heads `1 .. H` (claude-474): `keys_x[h - 1][e]` is head `h`'s key of entry `e`,
    /// `prev_key_x[h - 1]` its pending key (set with `prev_key`), `prev_votes_x[h - 1]` its
    /// last votes. All empty for one head.
    pub keys_x: Vec<Vec<[i32; KV_KEY_DIM]>>,
    pub prev_key_x: Vec<[i32; KV_KEY_DIM]>,
    pub prev_votes_x: Vec<Vec<(usize, i32)>>,
}

impl KvMemory {
    /// Forget everything (serving reset).
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// A BOS inside one training sequence: hide every entry so far, keep them for backward.
    pub fn reset_keep(&mut self) {
        self.start = self.keys.len();
        self.prev_key = None;
        self.prev_votes.clear();
        self.prev_key_x.clear();
        for v in &mut self.prev_votes_x {
            v.clear();
        }
    }

    /// Head `h`'s key of entry `e`.
    pub fn key(&self, h: usize, e: usize) -> &[i32; KV_KEY_DIM] {
        if h == 0 {
            &self.keys[e]
        } else {
            &self.keys_x[h - 1][e]
        }
    }

    /// Number of entries visible to the next read.
    pub fn visible(&self) -> usize {
        self.keys.len() - self.start
    }
}

/// Everything the backward needs from one step of the read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KvStepCache {
    pub step: usize,
    pub x_trunk: Vec<i32>,
    pub n: Vec<i32>,
    pub rms: u64,
    pub q_out: Vec<i32>,
    pub q_zmid: Vec<i32>,
    pub c_out: Vec<i32>,
    pub c_zmid: Vec<i32>,
    /// Original untransported projector outputs for true native WQ/WK BPTT.
    pub relation_raw_q: Option<Vec<i32>>,
    pub relation_raw_c: Option<Vec<i32>>,
    pub u_out: Vec<i32>,
    pub u_zmid: Vec<i32>,
    /// Absolute entry indices of the selection, in descending score order.
    pub picked: Vec<usize>,
    pub z: Vec<i32>,
    pub p: Vec<i32>,
    pub support: usize,
    pub r: Vec<i32>,
    /// The copy gate after and before its clamp (`0, 0` without a pointer).
    pub g: i32,
    pub g_pre: i64,
    /// The advancing copy's cursor `(entry, weight)` (claude-463). When it is not empty the
    /// step's copy votes come from it instead of from the picks.
    pub cursor: Vec<(usize, i32)>,
    /// Read heads `1 .. H` (claude-474); empty for one head.
    pub extra: Vec<KvHeadCache>,
    /// Whether `r` entered the residual (claude-511): `false` under a session-row filter,
    /// where the read's only effect is its copy vote and the backward sends nothing through
    /// `r` (no `o_gain` gradient, no `dr`).
    pub residual: bool,
}

/// One extra read head's selection at one step (claude-474), as head 0's fields above.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KvHeadCache {
    pub picked: Vec<usize>,
    pub z: Vec<i32>,
    pub p: Vec<i32>,
    pub support: usize,
    pub g: i32,
    pub g_pre: i64,
    pub cursor: Vec<(usize, i32)>,
}

impl KvStepCache {
    /// Head `h`'s `(picked, p, support, g, g_pre, cursor)`; head 0 is the cache's own.
    pub fn head(&self, h: usize) -> (&[usize], &[i32], usize, i32, i64, &[(usize, i32)]) {
        if h == 0 {
            (
                &self.picked,
                &self.p,
                self.support,
                self.g,
                self.g_pre,
                &self.cursor,
            )
        } else {
            let x = &self.extra[h - 1];
            (&x.picked, &x.p, x.support, x.g, x.g_pre, &x.cursor)
        }
    }

    /// Number of read heads at this step.
    pub fn heads(&self) -> usize {
        1 + self.extra.len()
    }
}

/// One step of the read. `x` holds the trunk output on entry and the residual after the read
/// on return; `emb_row` is the input embedding row of the current token `tok`.
///
/// Order: project query, key and value; append the entry `(previous key, this value)`; score
/// every visible entry; top-k; sparsemax; combine; add; remember this key for the next step.
pub fn kv_forward(
    kv: &KvRead,
    mem: &mut KvMemory,
    x: &mut [i32],
    emb_row: &[i16],
    tok: u16,
) -> Result<KvStepCache> {
    kv_forward_rows(kv, mem, x, emb_row, tok, None)
}

/// The session-row candidate set of one read step (claude-511).
///
/// Entry `e` stores the token of step `mem.entry_step[e]` (see the push in
/// [`kv_forward_rows`]), so its stream position is `entry_step[e] - base_step`, where
/// `base_step` is the read step at which `SessionRows` took position 0 (the last BOS, or the
/// first token after its reset). Entries from before `base_step` have no position.
#[derive(Clone, Copy, Debug)]
pub struct KvRowFilter<'a> {
    /// The read step of stream position 0.
    pub base_step: usize,
    /// Candidate stream positions, sorted ascending and unique (`SessionRows::observe`).
    pub candidates: &'a [u32],
}

impl KvRowFilter<'_> {
    /// Whether the token stored in entry `e` of `mem` sits at a candidate position.
    pub fn admits(&self, mem: &KvMemory, e: usize) -> bool {
        mem.entry_step[e]
            .checked_sub(self.base_step)
            .and_then(|pos| u32::try_from(pos).ok())
            .is_some_and(|pos| self.candidates.binary_search(&pos).is_ok())
    }
}

/// [`kv_forward`] with an optional session-row filter (claude-511). With `rows`, every head
/// scores only the visible entries `rows` admits, and the read does not enter the residual:
/// `x` is left as the trunk output and the read acts only through its copy vote. With `None`
/// it is exactly [`kv_forward`].
pub fn kv_forward_rows(
    kv: &KvRead,
    mem: &mut KvMemory,
    x: &mut [i32],
    emb_row: &[i16],
    tok: u16,
    rows: Option<KvRowFilter<'_>>,
) -> Result<KvStepCache> {
    kv_forward_internal(
        kv,
        None,
        mem,
        x,
        emb_row,
        tok,
        rows,
        #[cfg(feature = "butterfly-research")]
        None,
    )
}

/// AR-011 research-only Q8 head-0 query-frame intervention (#4472): the genuine read
/// (full visible-key scan, top-k, sparsemax, value combination, cursor and copy-vote
/// bookkeeping) with head 0's query rotated by `frame`; every writer key stays fixed.
#[cfg(feature = "butterfly-research")]
pub fn kv_forward_reader_frame(
    kv: &KvRead,
    mem: &mut KvMemory,
    x: &mut [i32],
    emb_row: &[i16],
    tok: u16,
    frame: [i32; 4],
) -> Result<KvStepCache> {
    kv_forward_internal(kv, None, mem, x, emb_row, tok, None, Some(frame))
}

/// [`kv_forward_reader_frame`] with the session-row filter of [`kv_forward_rows`].
#[cfg(feature = "butterfly-research")]
pub fn kv_forward_rows_reader_frame(
    kv: &KvRead,
    mem: &mut KvMemory,
    x: &mut [i32],
    emb_row: &[i16],
    tok: u16,
    rows: Option<KvRowFilter<'_>>,
    frame: [i32; 4],
) -> Result<KvStepCache> {
    kv_forward_internal(kv, None, mem, x, emb_row, tok, rows, Some(frame))
}

/// The read's three projections prepared for serving. Built from an immutable [`KvRead`]; rebuild it
/// after any change to the weights.
#[derive(Clone, Debug)]
pub(crate) struct PreparedKv {
    q: PreparedButterflyLinear,
    k: PreparedButterflyLinear,
    v: PreparedButterflyLinear,
}

impl PreparedKv {
    pub(crate) fn new(kv: &KvRead) -> Self {
        Self { q: kv.wq.prepare(), k: kv.wk.prepare(), v: kv.wv.prepare() }
    }
}

/// [`kv_forward_rows`] with the projections of `kv` prepared; the same cache, memory and `x`.
pub(crate) fn kv_forward_rows_prepared(
    kv: &KvRead,
    prepared: &PreparedKv,
    mem: &mut KvMemory,
    x: &mut [i32],
    emb_row: &[i16],
    tok: u16,
    rows: Option<KvRowFilter<'_>>,
) -> Result<KvStepCache> {
    kv_forward_internal(
        kv,
        Some(prepared),
        mem,
        x,
        emb_row,
        tok,
        rows,
        #[cfg(feature = "butterfly-research")]
        None,
    )
}

fn kv_forward_internal(
    kv: &KvRead,
    prepared: Option<&PreparedKv>,
    mem: &mut KvMemory,
    x: &mut [i32],
    emb_row: &[i16],
    tok: u16,
    rows: Option<KvRowFilter<'_>>,
    #[cfg(feature = "butterfly-research")] reader_frame: Option<[i32; 4]>,
) -> Result<KvStepCache> {
    let step = mem.steps;
    mem.steps += 1;
    let x_trunk = x.to_vec();
    let (n, rms) = rmsnorm_forward_fast_q15(&x_trunk, &kv.norm_q12);
    let ((mut q_out, q_zmid), (mut c_out, c_zmid)) = match prepared {
        Some(p) => (p.q.forward_with_mid(&n)?, p.k.forward_with_mid(&n)?),
        None => (kv.wq.forward(&n)?, kv.wk.forward(&n)?),
    };
    // Actual original native Q/K forward and physically lagged writer-key
    // transport, shared exactly by reference and prepared inference.
    let relation_raw_q = kv.relation_transport.as_ref().map(|_| q_out.clone());
    let relation_raw_c = kv.relation_transport.as_ref().map(|_| c_out.clone());
    if let Some(transport) = kv.relation_transport.as_ref() {
        transport.apply_heads(&mut q_out, 1);
        transport.apply_heads(&mut c_out, -1);
    }
    let e_in: Vec<i32> = emb_row.iter().map(|&v| i32::from(v)).collect();
    let (u_out, u_zmid) = match prepared {
        Some(p) => p.v.forward_with_mid(&e_in)?,
        None => kv.wv.forward(&e_in)?,
    };

    let heads = kv.copy.as_ref().map_or(1, |g| g.heads());
    if heads > KV_MAX_HEADS || heads * KV_KEY_DIM > q_out.len().min(c_out.len()) {
        return Err(crate::Error::Invalid(format!(
            "KV read with {heads} heads needs dim >= {}",
            heads * KV_KEY_DIM
        )));
    }
    if mem.keys_x.len() != heads - 1 {
        // A pending key counts as memory: it becomes an entry on this step.
        if !mem.keys.is_empty() || mem.prev_key.is_some() {
            return Err(crate::Error::Invalid(
                "KV memory head count does not match the read".into(),
            ));
        }
        mem.keys_x = vec![Vec::new(); heads - 1];
        mem.prev_votes_x = vec![Vec::new(); heads - 1];
        mem.prev_key_x.clear();
    }

    if let Some(pk) = mem.prev_key.take() {
        mem.keys.push(pk);
        mem.values.push(u_out.clone());
        mem.tokens.push(tok);
        mem.entry_step.push(step);
        for (h, k) in mem.prev_key_x.drain(..).enumerate() {
            mem.keys_x[h].push(k);
        }
    }

    // Each head scores the visible entries with its own query and keys (claude-474).
    let select = |h: usize, mem: &KvMemory| {
        let mut q = [0i32; KV_KEY_DIM];
        q.copy_from_slice(&q_out[h * KV_KEY_DIM..(h + 1) * KV_KEY_DIM]);
        #[cfg(feature = "butterfly-research")]
        if let Some(g) = reader_frame {
            if h == 0 {
                for lane in q.chunks_exact_mut(4) {
                    let v = crate::butterfly_rotor::quat_mul_q15(g, [lane[0], lane[1], lane[2], lane[3]]);
                    lane.copy_from_slice(&v);
                }
            }
        }
        let keys = if h == 0 {
            &mem.keys
        } else {
            &mem.keys_x[h - 1]
        };
        // `cand[i]` is the entry scored `i`-th: every visible entry, or (claude-511) only those
        // the session-row filter admits.
        let cand: Vec<usize> = match &rows {
            None => (mem.start..keys.len()).collect(),
            Some(f) => (mem.start..keys.len()).filter(|&e| f.admits(mem, e)).collect(),
        };
        // The AR028K research mode is read once per head; mode 0 (the default, and the only
        // mode outside research builds) is exactly main's score with no extra work.
        let geometry_mode = native_key_geometry_mode();
        let scores: Vec<i32> = cand
            .iter()
            .map(|&e| {
                if geometry_mode == 0 {
                    native_competition_score(&q, &keys[e])
                } else {
                    research_native_candidate_geometry_score(
                        &q,
                        &keys[e],
                        if e > mem.start {
                            Some(&keys[e - 1])
                        } else {
                            None
                        },
                    )
                }
            })
            .collect();
        let top = kv_top_k(&scores);
        let picked: Vec<usize> = top.iter().map(|&(i, _)| cand[i]).collect();
        let z: Vec<i32> = top.iter().map(|&(_, s)| s).collect();
        let (p, support) = kv_sparsemax(&z);
        (picked, z, p, support)
    };
    let (picked, z, p, support) = select(0, mem);
    let mut extra: Vec<KvHeadCache> = (1..heads)
        .map(|h| {
            let (picked, z, p, support) = select(h, mem);
            KvHeadCache {
                picked,
                z,
                p,
                support,
                ..KvHeadCache::default()
            }
        })
        .collect();
    let mut r = vec![0i32; x.len()];
    if !picked.is_empty() {
        let vals: Vec<&[i32]> = picked.iter().map(|&e| mem.values[e].as_slice()).collect();
        kv_combine(&p, &vals, &mut r);
        // `r = clamp(sum_h r_h)`: every head reads the shared values with its own weights.
        let mut r_h = vec![0i32; x.len()];
        for hc in &extra {
            let vals: Vec<&[i32]> = hc
                .picked
                .iter()
                .map(|&e| mem.values[e].as_slice())
                .collect();
            kv_combine(&hc.p, &vals, &mut r_h);
            for (rd, &v) in r.iter_mut().zip(&r_h) {
                *rd = clamp_i64_act(i64::from(*rd) + i64::from(v));
            }
        }
        // Under session rows (claude-511) the read stays out of the residual.
        if rows.is_none() {
            kv_residual_add(x, &kv.o_gain_q12, &r);
        }
    }

    let mut c = [0i32; KV_KEY_DIM];
    c.copy_from_slice(&c_out[..KV_KEY_DIM]);
    mem.prev_key = Some(c);
    for h in 1..heads {
        let mut c = [0i32; KV_KEY_DIM];
        c.copy_from_slice(&c_out[h * KV_KEY_DIM..(h + 1) * KV_KEY_DIM]);
        mem.prev_key_x.push(c);
    }
    let (g, g_pre) = match &kv.copy {
        Some(gate) => gate.gate_of(0, &n),
        None => (0, 0),
    };
    if let Some(gate) = &kv.copy {
        for (h, hc) in extra.iter_mut().enumerate() {
            (hc.g, hc.g_pre) = gate.gate_of(h + 1, &n);
        }
    }
    // Session rows (claude-511): a head with no picks has nothing to mix. Its gate is shut for
    // the step and takes no gradient (`pre < 0` is outside the clamp's linear range).
    let (g, g_pre) = if rows.is_some() && picked.is_empty() { (0, -1) } else { (g, g_pre) };
    if rows.is_some() {
        for hc in extra.iter_mut() {
            if hc.picked.is_empty() {
                (hc.g, hc.g_pre) = (0, -1);
            }
        }
    }
    // The advancing copy (claude-463): step the last votes along the passage, then keep this
    // step's votes (the cursor if any survived, else the picks) for the next step. Each head
    // keeps its own cursor (claude-474). With a session-row filter the cursor is off (claude-511):
    // it steps a vote onto the next entry whatever that entry's position, so it could vote
    // outside the candidate set; the votes are this step's picks only.
    let advance = rows.is_none() && kv.copy.as_ref().is_some_and(|gate| gate.advance);
    let votes_of = |picked: &[usize], p: &[i32], cursor: &[(usize, i32)]| -> Vec<(usize, i32)> {
        if cursor.is_empty() {
            picked
                .iter()
                .zip(p)
                .filter(|&(_, &w)| w > 0)
                .map(|(&e, &w)| (e, w))
                .collect()
        } else {
            cursor.to_vec()
        }
    };
    let cursor = if advance {
        kv_advance_cursor(mem, step, tok)
    } else {
        Vec::new()
    };
    if advance {
        mem.prev_votes = votes_of(&picked, &p, &cursor);
        for (h, hc) in extra.iter_mut().enumerate() {
            hc.cursor = kv_advance_cursor_from(mem, &mem.prev_votes_x[h], step, tok);
            mem.prev_votes_x[h] = votes_of(&hc.picked, &hc.p, &hc.cursor);
        }
    }

    Ok(KvStepCache {
        residual: rows.is_none(),
        step,
        x_trunk,
        n,
        rms,
        q_out,
        q_zmid,
        c_out,
        c_zmid,
        relation_raw_q,
        relation_raw_c,
        u_out,
        u_zmid,
        picked,
        z,
        p,
        support,
        r,
        g,
        g_pre,
        cursor,
        extra,
    })
}

/// Gradients of the read's parameters.
#[derive(Clone, Debug)]
pub struct KvReadGrad {
    pub norm: Vec<i64>,
    pub wq: ButterflyLinearGrad,
    pub wk: ButterflyLinearGrad,
    pub wv: ButterflyLinearGrad,
    pub o_gain: Vec<i64>,
    /// The copy gate's `w` and `b` (empty without a pointer).
    pub copy_w: Vec<i64>,
    pub copy_b: Vec<i64>,
    /// The gates of read heads `1 .. H` (claude-474), `w` and `b` per head.
    pub copy_w_x: Vec<Vec<i64>>,
    pub copy_b_x: Vec<Vec<i64>>,
    /// When true the query and key gradient passes through the read's RMSNorm into the
    /// trunk (claude-467); when false it stops at `n`, as through claude-466. Not a parameter:
    /// [`Self::zero_out`] keeps it.
    pub trunk: bool,
    /// Angular straight-through gradient from real original masked next BPE.
    pub relation_theta: [i64; RELATION_PAIRS],
    pub relation_conditioner: [[i64; 2]; RELATION_PAIRS],
}

impl KvReadGrad {
    pub fn zeros_for(kv: &KvRead) -> Self {
        Self {
            norm: vec![0; kv.norm_q12.len()],
            wq: kv.wq.zero_grad(),
            wk: kv.wk.zero_grad(),
            wv: kv.wv.zero_grad(),
            o_gain: vec![0; kv.o_gain_q12.len()],
            copy_w: vec![0; kv.copy.as_ref().map_or(0, |g| g.w.len())],
            copy_b: vec![0; kv.copy.as_ref().map_or(0, |g| g.b_q14.len())],
            copy_w_x: kv.copy.as_ref().map_or(Vec::new(), |g| {
                g.extra.iter().map(|x| vec![0; x.w.len()]).collect()
            }),
            copy_b_x: kv.copy.as_ref().map_or(Vec::new(), |g| {
                g.extra.iter().map(|x| vec![0; x.b_q14.len()]).collect()
            }),
            trunk: false,
            relation_theta: [0; RELATION_PAIRS],
            relation_conditioner: [[0; 2]; RELATION_PAIRS],
        }
    }

    pub fn zero_out(&mut self) {
        self.norm.fill(0);
        self.relation_theta.fill(0);
        self.relation_conditioner.fill([0; 2]);
        for g in [&mut self.wq, &mut self.wk, &mut self.wv] {
            g.b_in.fill(0);
            g.diag_q12.fill(0);
            g.b_out.fill(0);
        }
        self.o_gain.fill(0);
        self.copy_w.fill(0);
        self.copy_b.fill(0);
        for v in self.copy_w_x.iter_mut().chain(self.copy_b_x.iter_mut()) {
            v.fill(0);
        }
    }
}

/// Adjoint accumulators of one sequence: `dc[step]` for keys, `du[step]` for values.
#[derive(Clone, Debug)]
pub struct KvBackState {
    pub dc: Vec<[i64; KV_KEY_DIM]>,
    pub du: Vec<Vec<i64>>,
    /// `dc_x[h - 1][step]`: the key adjoints of read heads `1 .. H` (claude-474), sized by
    /// the first backward step that needs them.
    pub dc_x: Vec<Vec<[i64; KV_KEY_DIM]>>,
}

impl KvBackState {
    pub fn new(steps: usize, dim: usize) -> Self {
        Self {
            dc: vec![[0i64; KV_KEY_DIM]; steps],
            du: vec![vec![0i64; dim]; steps],
            dc_x: Vec::new(),
        }
    }
}

/// AR027i immutable observation of exact *original forward* top-k scores at a
/// backward step with nonzero readout gradient. No source labels or selection changes.
#[cfg(feature = "butterfly-research")]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KvOriginalScoreGapGroup {
    pub head: usize,
    pub step: usize,
    pub total_visible: usize,
    pub topk_len: usize,
    pub positive_support: usize,
    pub score_first: i32,
    pub score_second: Option<i32>,
    pub gap_first_second: Option<i64>,
    pub second_eligible_by_exact_threshold: bool,
    pub weight_first: i32,
    pub weight_second: i32,
    pub first_entry_value_step: Option<usize>,
    pub second_entry_value_step: Option<usize>,
    pub first_entry_key_writer_step: Option<usize>,
    pub second_entry_key_writer_step: Option<usize>,
    pub nonzero_dr: usize,
    pub nonzero_dp: usize,
    pub nonzero_dz: usize,
    pub copy_cursor: bool,
    pub copy_grad_present: bool,
}

/// AR027n: research-only causal original physical writer-key score-credit record.
#[cfg(feature = "butterfly-research")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KvOriginalWriterCredit {
    pub read_step: usize,
    pub head: usize,
    pub source_entry: usize,
    pub source_value_step: usize,
    pub writer_key_step: usize,
    pub positive_weight_q15: i32,
    pub centered_dz: i64,
    pub key64: [i32; KV_KEY_DIM],
    pub query64: [i32; KV_KEY_DIM],
    pub raw_dz_times_key_nonzero: usize,
    pub raw_dz_times_query_nonzero: usize,
    pub shifted_query_adjoint_nonzero: usize,
    pub shifted_writer_adjoint_nonzero: usize,
    pub raw_query_adjoint_L1: i128,
    pub raw_writer_adjoint_L1: i128,
    pub shifted_query_adjoint_L1: i64,
    pub shifted_writer_adjoint_L1: i64,
}

#[cfg(feature = "butterfly-research")]
impl Default for KvOriginalWriterCredit {
    fn default()->Self {
        Self {
            read_step:0, head:0, source_entry:0, source_value_step:0,
            writer_key_step:0, positive_weight_q15:0, centered_dz:0,
            key64:[0; KV_KEY_DIM],query64:[0; KV_KEY_DIM],
            raw_dz_times_key_nonzero:0,raw_dz_times_query_nonzero:0,
            shifted_query_adjoint_nonzero:0,shifted_writer_adjoint_nonzero:0,
            raw_query_adjoint_L1:0,raw_writer_adjoint_L1:0,
            shifted_query_adjoint_L1:0,shifted_writer_adjoint_L1:0,
        }
    }
}

/// AR027o original-read/copy backward credit timing; observational only.
#[cfg(feature = "butterfly-research")]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KvOriginalCopyTiming {
    pub read_step: usize,
    pub head: usize,
    pub selected_count: usize,
    pub positive_support: usize,
    pub writer_steps: Vec<usize>,
    pub selected_weights_q15: Vec<i32>,
    pub copy_gate_q15: i32,
    pub copy_cursor_nonempty: bool,
    pub copy_grad_present: bool,
    pub copy_dg_nonzero: bool,
    pub dr_nonzero: usize,
    pub read_dp: Vec<i64>,
    pub copy_dp: Vec<i64>,
    pub combined_dp: Vec<i64>,
    pub centered_dz: Vec<i64>,
}

#[cfg(feature = "butterfly-research")]
thread_local! {
    static AR027Q_RESEARCH_SOURCE_STEPS: std::cell::Cell<Option<(usize, usize)>> =
        const { std::cell::Cell::new(None) };
}

/// ONLY opt-in research harness sets these steps, with automatic cleanup before
/// any unrelated native call; source addresses are NEVER gradients or rankings.
#[cfg(feature = "butterfly-research")]
pub fn research_set_actor_probe_steps(steps: Option<(usize, usize)>) {
    AR027Q_RESEARCH_SOURCE_STEPS.with(|s| s.set(steps));
}

/// AR027q full original native precenter readout/value contrast. Native K64
/// geometry and gradient source addresses are RESEARCH-ONLY measurements.
#[cfg(feature = "butterfly-research")]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KvOriginalPrecenterProbe {
    pub read_step: usize,
    pub head: usize,
    pub model_dim: usize,
    pub dr: Vec<i32>,
    pub original_query64: Vec<i32>,
    pub original_positive_support: usize,
    pub original_selected_writer_steps: Vec<usize>,
    pub original_selected_weights_q15: Vec<i32>,
    pub actor0_value_step: usize,
    pub actor1_value_step: usize,
    pub actor0_writer_step: usize,
    pub actor1_writer_step: usize,
    pub actor0_key64: Vec<i32>,
    pub actor1_key64: Vec<i32>,
    pub actor0_value: Vec<i32>,
    pub actor1_value: Vec<i32>,
    pub actor0_raw_dr_dot_value: i64,
    pub actor1_raw_dr_dot_value: i64,
    pub actor0_rounded_read_dp: i64,
    pub actor1_rounded_read_dp: i64,
    pub original_actor0_qk_score: i32,
    pub original_actor1_qk_score: i32,
}

/// AR024b original-native gradient support trace; observations only.
#[cfg(feature = "butterfly-research")]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KvOriginalCreditStep {
    pub step: usize,
    pub final_supervised: bool,
    pub picked: usize,
    pub sparse_support: usize,
    pub copy_grad_present: bool,
    pub copy_dp_nonzero: usize,
    pub copy_dg_nonzero: usize,
    pub gate_q15: i32,
    pub cursor_nonempty: bool,
    pub dx_nonzero: usize,
    pub dr_nonzero: usize,
    /// AR027t: exact original supervised native 1024D dr, research-only
    /// observation. No source-address input, change to BPTT or optimizer.
    pub t_original_supervised_dr: Vec<i32>,
    pub read_dp_nonzero: usize,
    pub combined_dp_nonzero: usize,
    pub dz_nonzero: usize,
    /// AR027o exact original selected read/copy derivative timing.
    pub o_copy_read_timing: Vec<KvOriginalCopyTiming>,
    /// AR027q read-only positive and nonpositive actor-value precenter analysis.
    pub q_precenter_actor_value_probe: Vec<KvOriginalPrecenterProbe>,
    /// AR027n original score credit to immutable earlier physical writer steps.
    pub n_nonzero_writer_score_credit: Vec<KvOriginalWriterCredit>,
    /// AR027f.1 observational selected-memory derivative diagnostic.
    pub score_groups_processed: usize,
    pub score_groups_singleton: usize,
    pub score_groups_nonzero_dp: usize,
    pub score_groups_uniform_dp: usize,
    pub score_groups_nonzero_dp_zero_dz: usize,
    pub score_groups_nonuniform_dp_zero_dz: usize,
    pub score_groups_positive_sparse: usize,
    pub h_active_groups: usize,
    pub h_active_support_singleton: usize,
    pub h_active_pairs: usize,
    pub h_active_distinct_pairs: usize,
    pub h_active_overlap_pairs: usize,
    pub h_active_nonzero_dot_pairs: usize,
    pub h_active_cancelled_pairs: usize,
    pub h_active_copy_difference_pairs: usize,
    /// AR027i: exact top-k + sparsemax source gap at original native credit steps.
    pub i_active_score_gaps: Vec<KvOriginalScoreGapGroup>,

    /// Observational decomposition of selected-entry score gradient sources.
    pub score_groups_nonzero_read_dp: usize,
    pub score_groups_nonzero_copy_dp: usize,
    pub score_groups_nonuniform_value_vectors: usize,
    pub score_groups_nonuniform_value_dot_before_shift: usize,
    pub score_groups_nonuniform_read_dp_after_shift: usize,
    pub score_groups_nonuniform_copy_dp: usize,
    pub score_groups_nonuniform_combined_dp: usize,
    pub score_groups_all_read_dp_rounded_zero: usize,
    pub score_groups_copy_cursor_suppressed: usize,
    pub q_product_pre_nonzero: usize,
    pub q_product_post_nonzero: usize,
    pub k_product_pre_nonzero: usize,
    pub k_product_post_nonzero: usize,
    pub dq_full_nonzero: usize,
    /// AR028a exact original NTP score-space query adjoint BEFORE geometric
    /// transport and WQ backward, only when this is supervised. Read-only.
    pub a_supervised_query64: Vec<i32>,
    pub a_supervised_dq_raw64: Vec<i64>,
    pub a_supervised_dq_clamped64: Vec<i32>,
    pub dc_full_nonzero: usize,
    pub wq_param_nonzero_after: usize,
    pub wk_param_nonzero_after: usize,
}

/// Backward of one step, called in reverse step order. `dx` is the gradient at the residual
/// after the read. It always passes to the trunk; when `grad.trunk` is set (claude-467) the
/// query and key gradient is added to it through the read's RMSNorm, so on return `dx` is
/// the gradient at the trunk output. The remaining stops: none through the copy gate's `n`,
/// none through `u` into the embedding rows.
///
/// Every product is rounded on its own before it is summed, so the integer sums do not depend
/// on summation order (the CUDA port sums the same terms in any order).
pub fn kv_backward_step(
    kv: &KvRead,
    mem: &KvMemory,
    cache: &KvStepCache,
    dx: &mut [i32],
    copy: Option<&KvCopyGrad>,
    st: &mut KvBackState,
    grad: &mut KvReadGrad,
) -> Result<()> {
    kv_backward_step_with_trace(kv,mem,cache,dx,copy,st,grad,None,false)
}

#[cfg(feature = "butterfly-research")]
#[allow(clippy::too_many_arguments)]
pub fn kv_backward_step_research_trace(
    kv:&KvRead,mem:&KvMemory,cache:&KvStepCache,dx:&mut [i32],
    copy:Option<&KvCopyGrad>,st:&mut KvBackState,grad:&mut KvReadGrad,
    trace:&mut KvOriginalCreditStep,final_supervised:bool,
)->Result<()>{
    kv_backward_step_with_trace(kv,mem,cache,dx,copy,st,grad,Some(trace),final_supervised)
}

#[allow(clippy::too_many_arguments)]
fn kv_backward_step_with_trace(
    kv:&KvRead,mem:&KvMemory,cache:&KvStepCache,dx:&mut [i32],
    copy:Option<&KvCopyGrad>,st:&mut KvBackState,grad:&mut KvReadGrad,
    #[cfg(feature = "butterfly-research")] mut trace:Option<&mut KvOriginalCreditStep>,
    #[cfg(not(feature = "butterfly-research"))] _trace:Option<&mut ()>,
    final_supervised:bool,
)->Result<()>{
    let dim = dx.len();
    let t = cache.step;
    let heads = cache.heads();
    #[cfg(feature = "butterfly-research")]
    if let Some(ref mut e)=trace {
        e.step=t;e.final_supervised=final_supervised;e.picked=cache.picked.len();
        e.sparse_support=cache.p.iter().filter(|&&p|p>0).count();
        e.copy_grad_present=copy.is_some();
        e.copy_dp_nonzero=copy.map_or(0,|v|v.dp.iter().filter(|&&x|x!=0).count());
        e.copy_dg_nonzero=usize::from(copy.is_some_and(|c|c.dg!=0));
        e.gate_q15=cache.g;e.cursor_nonempty=!cache.cursor.is_empty();
        e.dx_nonzero=dx.iter().filter(|&&x|x!=0).count();
    }
    // Read-only research correction: sparsemax derivative is restricted to positive
    // support. Record it explicitly; no numerical forward/backward change here.
    #[cfg(feature = "butterfly-research")]
    if let Some(ref mut e)=trace {
        e.sparse_support=cache.p.iter().filter(|&&p|p>0).count();
    }
    if st.dc_x.len() != heads - 1 {
        st.dc_x = vec![vec![[0i64; KV_KEY_DIM]; st.dc.len()]; heads - 1];
    }
    // `dq[h]` is head `h`'s query adjoint (claude-474); one head is `dq[0]` alone.
    let mut dq = vec![[0i64; KV_KEY_DIM]; heads];
    if !cache.picked.is_empty() {
        let mut dr = vec![0i32; dim];
        // Without the residual add (claude-511 session rows) nothing flows through `r`: no
        // `o_gain` gradient and `dr = 0`, so only the copy vote's `dp` reaches the picks.
        if cache.residual {
            for d in 0..dim {
                grad.o_gain[d] += round_shift_i64(i64::from(dx[d]) * i64::from(cache.r[d]), 12);
                dr[d] = rs_clamp(i64::from(dx[d]) * i64::from(kv.o_gain_q12[d]), 12);
            }
        }
        #[cfg(feature = "butterfly-research")]
        if let Some(ref mut e)=trace {
            e.dr_nonzero=dr.iter().filter(|&&v|v!=0).count();
            if final_supervised {
                e.t_original_supervised_dr=dr.clone();
            }
        }
        // `r = clamp(sum_h r_h)`, so every head's `r_h` gets the same `dr`.
        for (h, dq_h) in dq.iter_mut().enumerate() {
            let (picked, p, k, _, _, cursor) = cache.head(h);
            #[cfg(feature = "butterfly-research")]
            if final_supervised && trace.is_some() && dr.iter().any(|&x| x != 0) {
                AR027Q_RESEARCH_SOURCE_STEPS.with(|source_steps| {
                    if let Some((src0, src1)) = source_steps.get() {
                        let find = |wanted: usize| {
                            (mem.start..mem.keys.len()).find(|&id| mem.entry_step[id] == wanted)
                        };
                        let e0 = find(src0).expect("actor source0 native physical memory");
                        let e1 = find(src1).expect("actor source1 native physical memory");
                        assert!(mem.entry_step[e0] > 0 && mem.entry_step[e1] > 0);
                        let q = &cache.q_out[h * KV_KEY_DIM..(h + 1) * KV_KEY_DIM];
                        let mut raw = [0i64; 2];
                        for (j, &e) in [e0, e1].iter().enumerate() {
                            for d in 0..dim {
                                raw[j] += i64::from(dr[d]) * i64::from(mem.values[e][d]);
                            }
                        }
                        let rec = KvOriginalPrecenterProbe {
                            read_step: t,
                            head: h,
                            model_dim: dim,
                            dr: dr.clone(),
                            original_query64: q.to_vec(),
                            original_positive_support: k,
                            original_selected_writer_steps: picked
                                .iter()
                                .map(|&e| mem.entry_step[e] - 1)
                                .collect(),
                            original_selected_weights_q15: p.to_vec(),
                            actor0_value_step: src0,
                            actor1_value_step: src1,
                            actor0_writer_step: src0 - 1,
                            actor1_writer_step: src1 - 1,
                            actor0_key64: mem.key(h, e0).to_vec(),
                            actor1_key64: mem.key(h, e1).to_vec(),
                            actor0_value: mem.values[e0].clone(),
                            actor1_value: mem.values[e1].clone(),
                            actor0_raw_dr_dot_value: raw[0],
                            actor1_raw_dr_dot_value: raw[1],
                            actor0_rounded_read_dp: round_shift_i64(raw[0], 15),
                            actor1_rounded_read_dp: round_shift_i64(raw[1], 15),
                            original_actor0_qk_score: kv_score(
                                q.try_into().unwrap(),
                                mem.key(h, e0),
                            ),
                            original_actor1_qk_score: kv_score(
                                q.try_into().unwrap(),
                                mem.key(h, e1),
                            ),
                        };
                        if let Some(ev) = trace.as_mut() {
                            ev.q_precenter_actor_value_probe.push(rec);
                        }
                    }
                });
            }
            let copy_h = copy.map(|c| c.head(h));
            let mut dp = vec![0i64; k];
            #[cfg(feature = "butterfly-research")]
            let mut read_dp_before_rounding = Vec::with_capacity(k);
            #[cfg(feature = "butterfly-research")]
            let mut read_dp_after_rounding = Vec::with_capacity(k);
            #[cfg(feature = "butterfly-research")]
            let mut copy_dp_values = Vec::with_capacity(k);
            for (i, dpi) in dp.iter_mut().enumerate() {
                let u = &mem.values[picked[i]];
                let mut acc = 0i64;
                for d in 0..dim {
                    acc += i64::from(dr[d]) * i64::from(u[d]);
                }
                // A cursor step votes with its cursor, so its picks get no copy gradient
                // (claude-463).
                let copy_dp = if cursor.is_empty() {
                    copy_h.map_or(0, |c| c.dp[i])
                } else {
                    0
                };
                let read_dp=round_shift_i64(acc,15);
                #[cfg(feature = "butterfly-research")]
                {
                    read_dp_before_rounding.push(acc);
                    read_dp_after_rounding.push(read_dp);
                    copy_dp_values.push(copy_dp);
                }
                #[cfg(feature = "butterfly-research")]
                if let Some(ref mut e)=trace {e.read_dp_nonzero+=usize::from(read_dp!=0);}
                *dpi = read_dp + copy_dp;
                #[cfg(feature = "butterfly-research")]
                if let Some(ref mut e)=trace {e.combined_dp_nonzero+=usize::from(*dpi!=0);}
            }
            let mean = kv_floor_div(dp.iter().sum::<i64>(), k as i64);
            #[cfg(feature = "butterfly-research")]
            if let Some(ref mut ev)=trace {
                ev.score_groups_processed+=1;
                ev.score_groups_singleton+=usize::from(k==1);
                let nonzero_dp=dp.iter().any(|&v|v!=0);
                ev.score_groups_nonzero_dp+=usize::from(nonzero_dp);
                let uniform=dp.iter().all(|&v|v==dp[0]);
                ev.o_copy_read_timing.push(KvOriginalCopyTiming {
                    read_step: t,
                    head: h,
                    selected_count: picked.len(),
                    positive_support: k,
                    writer_steps: picked.iter().map(|&e| mem.entry_step[e] - 1).collect(),
                    selected_weights_q15: p.to_vec(),
                    copy_gate_q15: cache.head(h).3,
                    copy_cursor_nonempty: !cursor.is_empty(),
                    copy_grad_present: copy_h.is_some(),
                    copy_dg_nonzero: copy_h.is_some_and(|g| g.dg != 0),
                    dr_nonzero: dr.iter().filter(|&&v| v != 0).count(),
                    read_dp: read_dp_after_rounding.clone(),
                    copy_dp: copy_dp_values.clone(),
                    combined_dp: dp.clone(),
                    centered_dz: dp.iter().map(|&v| v - mean).collect(),
                });
                ev.score_groups_uniform_dp+=usize::from(uniform);
                let zero_dz=dp.iter().all(|&v|v==mean);
                ev.score_groups_nonzero_dp_zero_dz+=usize::from(nonzero_dp && zero_dz);
                ev.score_groups_nonuniform_dp_zero_dz+=usize::from(!uniform && zero_dz);
                ev.score_groups_positive_sparse+=usize::from(p.iter().any(|&v|v>0));
                let uniform_i64=|xs:&[i64]|xs.iter().all(|&x|x==xs[0]);
                ev.score_groups_nonzero_read_dp+=usize::from(read_dp_after_rounding.iter().any(|&x|x!=0));
                ev.score_groups_nonzero_copy_dp+=usize::from(copy_dp_values.iter().any(|&x|x!=0));
                ev.score_groups_nonuniform_value_dot_before_shift+=usize::from(!uniform_i64(&read_dp_before_rounding));
                ev.score_groups_nonuniform_read_dp_after_shift+=usize::from(!uniform_i64(&read_dp_after_rounding));
                ev.score_groups_nonuniform_copy_dp+=usize::from(!uniform_i64(&copy_dp_values));
                ev.score_groups_nonuniform_combined_dp+=usize::from(!uniform_i64(&dp));
                ev.score_groups_all_read_dp_rounded_zero+=usize::from(
                    read_dp_before_rounding.iter().any(|&x|x!=0) &&
                    read_dp_after_rounding.iter().all(|&x|x==0));
                ev.score_groups_copy_cursor_suppressed+=usize::from(!cursor.is_empty() && copy_h.is_some());
                let nonuniform_values=picked[1..].iter().any(|&e|mem.values[e]!=mem.values[picked[0]]);
                ev.score_groups_nonuniform_value_vectors+=usize::from(nonuniform_values);
                if dr.iter().any(|&v|v!=0) {
                    let scores = if h == 0 { &cache.z } else { &cache.extra[h-1].z };
                    debug_assert_eq!(scores.len(), picked.len());
                    debug_assert_eq!(p.len(), picked.len());
                    let first = scores.first().copied();
                    let second = scores.get(1).copied();
                    if let Some(first_score) = first {
                        let gap = second.map(|v| i64::from(first_score)-i64::from(v));
                        let winner_step = picked.first().map(|&id| mem.entry_step[id]);
                        let runner_step = picked.get(1).map(|&id|mem.entry_step[id]);
                        ev.i_active_score_gaps.push(KvOriginalScoreGapGroup {
                            head:h,step:t,total_visible:mem.keys.len()-mem.start,
                            topk_len:picked.len(),positive_support:k,
                            score_first:first_score,score_second:second,
                            gap_first_second:gap,
                            second_eligible_by_exact_threshold:gap.is_some_and(|g|g<KV_ONE_Q15),
                            weight_first:p.first().copied().unwrap_or(0),
                            weight_second:p.get(1).copied().unwrap_or(0),
                            first_entry_value_step:winner_step,
                            second_entry_value_step:runner_step,
                            first_entry_key_writer_step:winner_step.and_then(|v|v.checked_sub(1)),
                            second_entry_key_writer_step:runner_step.and_then(|v|v.checked_sub(1)),
                            nonzero_dr:dr.iter().filter(|&&v|v!=0).count(),
                            nonzero_dp:dp.iter().filter(|&&v|v!=0).count(),
                            nonzero_dz:dp.iter().filter(|&&v|v!=mean).count(),
                            copy_cursor:!cursor.is_empty(),copy_grad_present:copy_h.is_some(),
                        });
                    }
                    ev.h_active_groups+=1;
                    ev.h_active_support_singleton+=usize::from(k==1);
                    for i in 0..k {
                        for j in i+1..k {
                            ev.h_active_pairs+=1;
                            let a=&mem.values[picked[i]];
                            let b=&mem.values[picked[j]];
                            let mut distinct=false;
                            let mut overlap=false;
                            let mut dot=0i128;
                            for d in 0..dim {
                                let delta=i128::from(a[d])-i128::from(b[d]);
                                distinct |= delta!=0;
                                overlap |= delta!=0 && dr[d]!=0;
                                dot+=delta*i128::from(dr[d]);
                            }
                            ev.h_active_distinct_pairs+=usize::from(distinct);
                            ev.h_active_overlap_pairs+=usize::from(overlap);
                            ev.h_active_nonzero_dot_pairs+=usize::from(dot!=0);
                            ev.h_active_cancelled_pairs+=usize::from(overlap && dot==0);
                            ev.h_active_copy_difference_pairs+=usize::from(copy_dp_values[i]!=copy_dp_values[j]);
                            debug_assert_eq!(dot,i128::from(read_dp_before_rounding[i])-i128::from(read_dp_before_rounding[j]));
                        }
                    }
                }

            }
            let q_h = &cache.q_out[h * KV_KEY_DIM..(h + 1) * KV_KEY_DIM];
            let score_gradient_shift=KV_SCORE_SHIFT+research_native_score_shift();
            for i in 0..k {
                let e = picked[i];
                let dz = dp[i] - mean;
                let key = mem.key(h, e);
                #[cfg(feature = "butterfly-research")]
                if let Some(ref mut ev)=trace {ev.dz_nonzero+=usize::from(dz!=0);}
                let key_step = mem.entry_step[e] - 1;
                #[cfg(feature = "butterfly-research")]
                if dz != 0 {
                    if let Some(ref mut ev)=trace {
                        debug_assert!(key_step<t);
                        let mut rec=KvOriginalWriterCredit {
                            read_step:t,head:h,source_entry:e,
                            source_value_step:mem.entry_step[e],
                            writer_key_step:key_step,
                            positive_weight_q15:p[i],
                            centered_dz:dz,
                            key64:*key,query64:q_h.try_into().unwrap(),
                            ..KvOriginalWriterCredit::default()
                        };
                        for d in 0..KV_KEY_DIM {
                            let raw_q=i128::from(dz)*i128::from(key[d]);
                            let raw_k=i128::from(dz)*i128::from(q_h[d]);
                            rec.raw_dz_times_key_nonzero+=usize::from(raw_q!=0);
                            rec.raw_dz_times_query_nonzero+=usize::from(raw_k!=0);
                            rec.raw_query_adjoint_L1+=raw_q.abs();
                            rec.raw_writer_adjoint_L1+=raw_k.abs();
                            let q_shift=round_shift_i64(dz*i64::from(key[d]),score_gradient_shift);
                            let k_shift=round_shift_i64(dz*i64::from(q_h[d]),score_gradient_shift);
                            rec.shifted_query_adjoint_nonzero+=usize::from(q_shift!=0);
                            rec.shifted_writer_adjoint_nonzero+=usize::from(k_shift!=0);
                            rec.shifted_query_adjoint_L1+=q_shift.abs();
                            rec.shifted_writer_adjoint_L1+=k_shift.abs();
                        }
                        ev.n_nonzero_writer_score_credit.push(rec);
                    }
                }
                let dc_row = if h == 0 {
                    &mut st.dc[key_step]
                } else {
                    &mut st.dc_x[h - 1][key_step]
                };
                for d in 0..KV_KEY_DIM {
                    let raw_q=dz*i64::from(key[d]);
                    let raw_k=dz*i64::from(q_h[d]);
                    let adj_q=round_shift_i64(raw_q,score_gradient_shift);
                    let adj_k=round_shift_i64(raw_k,score_gradient_shift);
                    #[cfg(feature = "butterfly-research")]
                    if let Some(ref mut ev)=trace {
                        ev.q_product_pre_nonzero+=usize::from(raw_q!=0);
                        ev.q_product_post_nonzero+=usize::from(adj_q!=0);
                        ev.k_product_pre_nonzero+=usize::from(raw_k!=0);
                        ev.k_product_post_nonzero+=usize::from(adj_k!=0);
                    }
                    dq_h[d] += adj_q;
                    dc_row[d] += adj_k;
                }
            }
            for (i, &e) in picked.iter().enumerate() {
                let pi = i64::from(p[i]);
                if pi == 0 {
                    continue;
                }
                let val_step = mem.entry_step[e];
                for d in 0..dim {
                    st.du[val_step][d] += round_shift_i64(pi * i64::from(dr[d]), 15);
                }
            }
        }
    }

    // The copy gate: `pre = 2 b + rs(w . n, 24)`, passed through where the clamp is linear.
    // Like the read's other parameters it stops at `n`: nothing flows into the trunk.
    if let (Some(gate), Some(c)) = (&kv.copy, copy) {
        let max = gate.gate_max();
        for h in 0..heads {
            let (_, _, _, _, g_pre, _) = cache.head(h);
            let through = if (0..=max).contains(&g_pre) { c.head(h).dg } else { 0 };
            let dg = through + c.head(h).hinge;
            if dg != 0 {
                let (gw, gb) = if h == 0 {
                    (&mut grad.copy_w, &mut grad.copy_b)
                } else {
                    (&mut grad.copy_w_x[h - 1], &mut grad.copy_b_x[h - 1])
                };
                for (gw, &nd) in gw.iter_mut().zip(&cache.n) {
                    *gw += round_shift_i64(dg * i64::from(nd), KV_GATE_SHIFT);
                }
                gb[0] += 2 * dg;
            }
        }
    }

    // This step's projections are complete now: every read that used them came later.
    let mut dq_full = vec![0i32; dim];
    let mut dc_full = vec![0i32; dim];
    for h in 0..heads {
        let dc_t = if h == 0 {
            &st.dc[t]
        } else {
            &st.dc_x[h - 1][t]
        };
        for d in 0..KV_KEY_DIM {
            dq_full[h * KV_KEY_DIM + d] = clamp_i64_act(dq[h][d]);
            dc_full[h * KV_KEY_DIM + d] = clamp_i64_act(dc_t[d]);
        }
    }
    #[cfg(feature = "butterfly-research")]
    if let Some(ref mut ev)=trace {
        ev.dq_full_nonzero=dq_full.iter().filter(|&&v|v!=0).count();
        if final_supervised {
            ev.a_supervised_query64=cache.q_out[..KV_KEY_DIM].to_vec();
            ev.a_supervised_dq_raw64=dq[0].to_vec();
            ev.a_supervised_dq_clamped64=dq_full[..KV_KEY_DIM].to_vec();
        }
        ev.dc_full_nonzero=dc_full.iter().filter(|&&v|v!=0).count();
    }
    // Restore original WQ/WK projector coordinates after real native source
    // competition, with a bounded straight-through Q15 angle adjoint. Integer
    // top-k and sparsemax are not claimed to possess an exact smooth Jacobian.
    let (raw_q, raw_c) = if let Some(transport) = kv.relation_transport.as_ref() {
        let raw_q = cache.relation_raw_q.as_ref().expect("missing raw geometric query");
        let raw_c = cache.relation_raw_c.as_ref().expect("missing raw geometric writer");
        if transport.local_conditioner.is_some() {
            transport.backward_heads_conditioned(raw_q,&mut dq_full,1,
                &mut grad.relation_theta,&mut grad.relation_conditioner);
            transport.backward_heads_conditioned(raw_c,&mut dc_full,-1,
                &mut grad.relation_theta,&mut grad.relation_conditioner);
        } else {
            transport.backward_heads(raw_q, &mut dq_full, 1, &mut grad.relation_theta);
            transport.backward_heads(raw_c, &mut dc_full, -1, &mut grad.relation_theta);
        }
        (raw_q.as_slice(), raw_c.as_slice())
    } else {
        (cache.q_out.as_slice(), cache.c_out.as_slice())
    };
    let du_full: Vec<i32> = st.du[t].iter().map(|&v| clamp_i64_act(v)).collect();
    let dn_q = kv
        .wq
        .backward(raw_q, &cache.q_zmid, &dq_full, &mut grad.wq)?;
    let dn_c = kv
        .wk
        .backward(raw_c, &cache.c_zmid, &dc_full, &mut grad.wk)?;
    let _ = kv
        .wv
        .backward(&cache.u_out, &cache.u_zmid, &du_full, &mut grad.wv)?;
    #[cfg(feature = "butterfly-research")]
    if let Some(ref mut ev)=trace {
        ev.wq_param_nonzero_after=grad.wq.b_in.iter().chain(&grad.wq.diag_q12).chain(&grad.wq.b_out).filter(|&&x|x!=0).count();
        ev.wk_param_nonzero_after=grad.wk.b_in.iter().chain(&grad.wk.diag_q12).chain(&grad.wk.b_out).filter(|&&x|x!=0).count();
    }
    let dn: Vec<i32> = dn_q
        .iter()
        .zip(&dn_c)
        .map(|(&a, &b)| clamp_i64_act(i64::from(a) + i64::from(b)))
        .collect();
    let dx_kv =
        rmsnorm_backward_fast_q15(&cache.x_trunk, &kv.norm_q12, cache.rms, &dn, &mut grad.norm);
    if grad.trunk {
        for (d, v) in dx.iter_mut().zip(&dx_kv) {
            *d = clamp_i64_act(i64::from(*d) + i64::from(*v));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_invariants(z: &[i32]) {
        let (p, k) = kv_sparsemax(z);
        assert!(p.iter().all(|&w| w >= 0));
        let sum: i64 = p.iter().map(|&w| i64::from(w)).sum();
        assert!(
            sum >= KV_ONE_Q15 && sum <= KV_ONE_Q15 + k as i64 - 1,
            "{z:?} {p:?} {k}"
        );
        assert!(p[k..].iter().all(|&w| w == 0));
    }

    #[cfg(feature = "butterfly-research")]
    #[test]
    fn ar028k_key_geometry_modes_default_to_original_score() {
        let mut q = [0i32; KV_KEY_DIM];
        let mut k = [0i32; KV_KEY_DIM];
        let mut prev = [0i32; KV_KEY_DIM];
        q[0] = 1 << 12;
        k[0] = 3 << 14;
        prev[0] = 1 << 14;
        // kv_score = (2^12 * 3 * 2^14) >> 18 = 768.
        assert_eq!(kv_score(&q, &k), 768);
        // Mode 0 (the default) is exactly the original competition score.
        assert_eq!(
            research_native_candidate_geometry_score(&q, &k, Some(&prev)),
            768
        );
        research_set_native_key_geometry_mode(1);
        assert_eq!(
            research_native_candidate_geometry_score(&q, &k, Some(&prev)),
            3
        );
        research_set_native_key_geometry_mode(2);
        // 768 * 32768 / |k| = 512, then rounded >> 8.
        assert_eq!(
            research_native_candidate_geometry_score(&q, &k, Some(&prev)),
            2
        );
        research_set_native_key_geometry_mode(3);
        // q . (k - prev) >> 18 = 512, then rounded >> 8; no previous key is k alone.
        assert_eq!(
            research_native_candidate_geometry_score(&q, &k, Some(&prev)),
            2
        );
        assert_eq!(research_native_candidate_geometry_score(&q, &k, None), 3);
        research_set_native_key_geometry_mode(0);
        assert_eq!(research_native_candidate_geometry_score(&q, &k, None), 768);
    }

    #[test]
    fn kv_sparsemax_all_equal_splits_evenly() {
        let (p, k) = kv_sparsemax(&[1000; 8]);
        assert_eq!(k, 8);
        assert_eq!(p, vec![4096; 8]);
        // Three equal: tau = floor((3000 - 32768) / 3) = -9923 (floored), p = 10923 each.
        let (p, k) = kv_sparsemax(&[1000, 1000, 1000]);
        assert_eq!((p, k), (vec![10923; 3], 3));
        check_invariants(&[1000, 1000, 1000]);
    }

    #[test]
    fn kv_sparsemax_one_dominant_takes_all() {
        let (p, k) = kv_sparsemax(&[100_000, 10, 5]);
        assert_eq!(k, 1);
        assert_eq!(p, vec![32768, 0, 0]);
        // Two near the top: 40000 and 30000; k = 2, tau = floor((70000-32768)/2) = 18616.
        let (p, k) = kv_sparsemax(&[40_000, 30_000, -50_000]);
        assert_eq!((p, k), (vec![21384, 11384, 0], 2));
    }

    #[test]
    fn kv_sparsemax_ties_and_invariants() {
        for z in [
            vec![5, 5, 5, 5, 5, 5, 5],
            vec![32768, 0],
            vec![-7, -7, -9, -100_000],
            vec![i32::MAX, i32::MAX, i32::MIN],
            vec![0],
        ] {
            check_invariants(&z);
        }
        assert_eq!(kv_floor_div(-7, 2), -4);
        assert_eq!(kv_floor_div(7, 2), 3);
        assert_eq!(kv_floor_div(-8, 2), -4);
    }

    #[test]
    fn kv_top_k_orders_descending_with_lower_index_on_ties() {
        let s = [3, 9, 9, 1, 7, 9, 2, 8, 8, 0, 5];
        let top = kv_top_k(&s);
        let idx: Vec<usize> = top.iter().map(|&(j, _)| j).collect();
        assert_eq!(idx, vec![1, 2, 5, 7, 8, 4, 10, 0]);
        assert_eq!(kv_top_k(&[4, 4]), vec![(0, 4), (1, 4)]);
    }

    #[test]
    fn kv_score_combine_and_add_round_as_documented() {
        let q = [1i32 << 15; KV_KEY_DIM];
        let c = [1i32 << 9; KV_KEY_DIM];
        // 64 * 2^24 = 2^30, >> 18 = 2^12.
        assert_eq!(kv_score(&q, &c), 4096);
        let u0 = [100i32, -3];
        let u1 = [-100i32, 3];
        let mut r = [0i32; 2];
        kv_combine(&[16384, 16384], &[&u0, &u1], &mut r);
        assert_eq!(r, [0, 0]);
        kv_combine(&[32768, 0], &[&u0, &u1], &mut r);
        assert_eq!(r, [100, -3]);
        let mut x = [10i32, ACT_CLAMP];
        kv_residual_add(&mut x, &[0, 4096], &r);
        assert_eq!(x, [10, ACT_CLAMP - 3]);
        let mut x = [10i32, 0];
        kv_residual_add(&mut x, &[2048, 0], &[3, 0]);
        // (2048*3 + 2048) >> 12 = 2.
        assert_eq!(x, [12, 0]);
    }

    // -----------------------------------------------------------------------
    // The advancing copy (claude-463).
    // -----------------------------------------------------------------------

    /// Two passages: entries 0..4 are steps 1..4, entries 4..6 are steps 6..7 (a break).
    fn cursor_mem(votes: Vec<(usize, i32)>) -> KvMemory {
        KvMemory {
            tokens: vec![10, 11, 12, 13, 20, 21],
            entry_step: vec![1, 2, 3, 4, 6, 7],
            prev_votes: votes,
            steps: 9,
            ..KvMemory::default()
        }
    }

    #[test]
    fn kv_advance_cursor_steps_only_on_a_matching_token() {
        let mem = cursor_mem(vec![(0, 20000), (4, 12768)]);
        assert_eq!(kv_advance_cursor(&mem, 9, 10), vec![(1, 32768)]);
        assert_eq!(kv_advance_cursor(&mem, 9, 20), vec![(5, 32768)]);
        assert!(kv_advance_cursor(&mem, 9, 99).is_empty());
    }

    #[test]
    fn kv_advance_cursor_drops_a_passage_break_a_hidden_entry_and_this_steps_entry() {
        // Entry 3 is step 4 and entry 4 is step 6: not the next step of the same passage.
        assert!(kv_advance_cursor(&cursor_mem(vec![(3, 32768)]), 9, 13).is_empty());
        // A BOS reset hid entry 2.
        let mut hidden = cursor_mem(vec![(1, 32768)]);
        hidden.start = 3;
        assert!(kv_advance_cursor(&hidden, 9, 11).is_empty());
        hidden.start = 2;
        assert_eq!(kv_advance_cursor(&hidden, 9, 11), vec![(2, 32768)]);
        // Entry 5 is step 7: at step 7 it is this step's own entry, at step 8 it is history.
        let own = cursor_mem(vec![(4, 32768)]);
        assert!(kv_advance_cursor(&own, 7, 20).is_empty());
        assert_eq!(kv_advance_cursor(&own, 8, 20), vec![(5, 32768)]);
        // The last entry has no successor.
        assert!(kv_advance_cursor(&cursor_mem(vec![(5, 32768)]), 9, 21).is_empty());
    }

    #[test]
    fn kv_advance_cursor_rescales_exactly_to_q15_one_and_skips_zero_weights() {
        // floor(32768 / 3) = 10922 and floor(65536 / 3) = 21845; the zero weight is dropped.
        let mem = cursor_mem(vec![(0, 1), (0, 2), (2, 0)]);
        assert_eq!(kv_advance_cursor(&mem, 9, 10), vec![(1, 10922), (1, 21845)]);
        let mem = cursor_mem(vec![(0, 5), (4, 7)]);
        assert!(kv_advance_cursor(&mem, 9, 12).is_empty());
        // `reset_keep` forgets the carried votes.
        let mut m = cursor_mem(vec![(0, 32768)]);
        m.reset_keep();
        assert!(m.prev_votes.is_empty());
    }

    /// A small live read over a short sequence, and the probe loss `L = sum_t w_t . out_t`.
    struct TrunkProbe {
        kv: KvRead,
        xs: Vec<Vec<i32>>,
        embs: Vec<Vec<i16>>,
        w: Vec<Vec<i32>>,
    }

    impl TrunkProbe {
        fn new(dim: usize, steps: usize, seed: u64) -> Self {
            let mut s = seed;
            let mut next = move |m: i64| -> i64 {
                s = s
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                ((s >> 33) as i64 % (2 * m + 1)) - m
            };
            let mut kv = KvRead::new_seeded(dim, seed).unwrap();
            // A live read, as in the kit's GPU parity case: nonzero output gain, strong values.
            for (d, g) in kv.o_gain_q12.iter_mut().enumerate() {
                *g = if d % 3 == 0 {
                    -3000
                } else {
                    2500 + ((d % 64) as i16) * 16
                };
            }
            for (i, v) in kv.wv.diag_q12.iter_mut().enumerate() {
                *v = 4096 * 6 + ((i % 64) as i16) * 8;
            }
            let xs = (0..steps)
                .map(|_| (0..dim).map(|_| next(30_000) as i32).collect())
                .collect();
            let embs = (0..steps)
                .map(|_| (0..dim).map(|_| next(3_000) as i16).collect())
                .collect();
            let w = (0..steps)
                .map(|_| (0..dim).map(|_| next(4_096) as i32).collect())
                .collect();
            Self { kv, xs, embs, w }
        }

        fn forward(&self, xs: &[Vec<i32>]) -> (i128, KvMemory, Vec<KvStepCache>) {
            let mut mem = KvMemory::default();
            let mut caches = Vec::new();
            let mut loss = 0i128;
            for (t, x0) in xs.iter().enumerate() {
                let mut x = x0.clone();
                caches
                    .push(kv_forward(&self.kv, &mut mem, &mut x, &self.embs[t], t as u16).unwrap());
                for (a, b) in x.iter().zip(&self.w[t]) {
                    loss += i128::from(*a) * i128::from(*b);
                }
            }
            (loss, mem, caches)
        }

        /// The gradient at each step's trunk output, with or without the claude-467 route.
        fn backward(&self, trunk: bool) -> Vec<Vec<i32>> {
            let (_, mem, caches) = self.forward(&self.xs);
            let mut grad = KvReadGrad::zeros_for(&self.kv);
            grad.trunk = trunk;
            let mut st = KvBackState::new(self.xs.len(), self.kv.norm_q12.len());
            let mut dxs = self.w.clone();
            for t in (0..self.xs.len()).rev() {
                kv_backward_step(
                    &self.kv,
                    &mem,
                    &caches[t],
                    &mut dxs[t],
                    None,
                    &mut st,
                    &mut grad,
                )
                .unwrap();
            }
            dxs
        }
    }

    /// claude-511: the probe's stream (token `100 + t` at step `t`) through the read with the
    /// session-row filter `(base, cands)` at every step (or none), returning each step's `x`
    /// after the read, the memory and the caches.
    fn session_rows_run(
        p: &TrunkProbe,
        rows: Option<(usize, &[u32])>,
    ) -> (Vec<Vec<i32>>, KvMemory, Vec<KvStepCache>) {
        let mut mem = KvMemory::default();
        let (mut xs, mut caches) = (Vec::new(), Vec::new());
        for (t, x0) in p.xs.iter().enumerate() {
            let mut x = x0.clone();
            let f = rows.map(|(base_step, candidates)| KvRowFilter {
                base_step,
                candidates,
            });
            let c = kv_forward_rows(&p.kv, &mut mem, &mut x, &p.embs[t], 100 + t as u16, f);
            caches.push(c.unwrap());
            xs.push(x);
        }
        (xs, mem, caches)
    }

    /// With a filter the advancing cursor is off (claude-511 D3). Stream 100..=104 repeated: the
    /// unfiltered read with `advance` builds a non-empty cursor (asserted, so the setup reaches
    /// the cursor), while the same read with a filter admitting every position, or only {1, 2},
    /// keeps every head's cursor and the last votes empty, so no vote can leave the set.
    #[test]
    fn kv_session_rows_filter_turns_the_advancing_cursor_off() {
        let mut p = TrunkProbe::new(128, 10, 13);
        let mut gate = p.kv.copy.clone().unwrap_or_else(|| KvCopyGate::new(128));
        gate.advance = true;
        p.kv.copy = Some(gate);
        let all: Vec<u32> = (0..10).collect();
        let run = |rows: Option<&[u32]>| {
            let mut mem = KvMemory::default();
            let mut caches = Vec::new();
            for (t, x0) in p.xs.iter().enumerate() {
                let mut x = x0.clone();
                let f = rows.map(|candidates| KvRowFilter { base_step: 0, candidates });
                let tok = 100 + (t % 5) as u16;
                caches.push(kv_forward_rows(&p.kv, &mut mem, &mut x, &p.embs[t], tok, f).unwrap());
            }
            (mem, caches)
        };
        let (_, plain) = run(None);
        assert!(plain.iter().any(|c| !c.cursor.is_empty()));
        for rows in [&all[..], &[1u32, 2][..]] {
            let (mem, caches) = run(Some(rows));
            assert!(mem.prev_votes.is_empty());
            for c in &caches {
                assert!(c.cursor.is_empty(), "step {} kept a cursor", c.step);
                assert!(c.extra.iter().all(|h| h.cursor.is_empty()));
            }
        }
    }

    /// Entry `e` is pushed at step `e + 1` (step 0 has no pending key) with that step's token,
    /// so with base step 2 the candidate positions {1, 3, 4} are steps {3, 5, 6}, entries
    /// {2, 4, 5}, tokens {103, 105, 106}. Three admitted entries are fewer than top-k (8), so
    /// at the last step the picks are exactly those entries; asserting on the stored tokens
    /// pins the t-1 key / t token pairing, not only the indices.
    #[test]
    fn kv_session_rows_pick_only_candidate_positions() {
        let p = TrunkProbe::new(128, 10, 11);
        let cands: &[u32] = &[1, 3, 4];
        let (_, mem, caches) = session_rows_run(&p, Some((2, cands)));
        for c in &caches {
            for &e in &c.picked {
                let pos = (mem.entry_step[e] - 2) as u32;
                assert!(cands.contains(&pos), "step {} picked entry {e} at {pos}", c.step);
                assert_eq!(mem.tokens[e], 100 + 2 + pos as u16);
            }
        }
        let mut last: Vec<usize> = caches[9].picked.clone();
        last.sort_unstable();
        assert_eq!(last, vec![2, 4, 5]);
        let toks: Vec<u16> = last.iter().map(|&e| mem.tokens[e]).collect();
        assert_eq!(toks, vec![103, 105, 106]);
    }

    /// A candidate set covering every position scores every visible entry, so the picks and
    /// weights equal the unfiltered read's (the filter changes the set, not the scoring); the
    /// residual is the only difference.
    #[test]
    fn kv_session_rows_full_set_picks_as_unfiltered() {
        let p = TrunkProbe::new(128, 10, 12);
        let all: Vec<u32> = (0..10).collect();
        let (_, _, filtered) = session_rows_run(&p, Some((0, &all)));
        let (_, _, plain) = session_rows_run(&p, None);
        for (a, b) in filtered.iter().zip(&plain) {
            assert_eq!((&a.picked, &a.p, a.support), (&b.picked, &b.p, b.support));
            assert!(!a.residual && b.residual);
        }
        assert!(plain[9].picked.len() > 1);
    }

    /// An empty candidate set admits no entry: no picks at any step and `x` stays the trunk
    /// output (nothing is added).
    #[test]
    fn kv_session_rows_empty_set_gives_no_picks() {
        let p = TrunkProbe::new(128, 10, 13);
        let (xs, _, caches) = session_rows_run(&p, Some((0, &[])));
        for (t, c) in caches.iter().enumerate() {
            assert!(c.picked.is_empty() && c.p.is_empty());
            assert_eq!(xs[t], p.xs[t]);
        }
    }

    /// The probe's `o_gain` is non-zero, so the unfiltered read moves `x`; under session rows
    /// the picks are non-empty yet `x` is exactly the trunk output: the read is out of the
    /// residual.
    #[test]
    fn kv_session_rows_read_stays_out_of_the_residual() {
        let p = TrunkProbe::new(128, 10, 14);
        let all: Vec<u32> = (0..10).collect();
        let (xs, _, caches) = session_rows_run(&p, Some((0, &all)));
        let (plain, _, _) = session_rows_run(&p, None);
        assert_ne!(plain[9], p.xs[9]);
        for t in 1..10 {
            assert!(!caches[t].picked.is_empty());
            assert_eq!(xs[t], p.xs[t]);
        }
    }

    /// With the read out of the residual and no copy gradient, the backward sends nothing
    /// through `r`: `o_gain` gets no gradient and every trunk gradient is left as given (the
    /// unfiltered read, by contrast, gives `o_gain` a gradient).
    #[test]
    fn kv_session_rows_backward_sends_nothing_through_r() {
        let p = TrunkProbe::new(128, 10, 15);
        let all: Vec<u32> = (0..10).collect();
        for filtered in [true, false] {
            let rows = filtered.then_some((0usize, all.as_slice()));
            let (_, mem, caches) = session_rows_run(&p, rows);
            let mut grad = KvReadGrad::zeros_for(&p.kv);
            grad.trunk = true;
            let mut st = KvBackState::new(p.xs.len(), p.kv.norm_q12.len());
            let mut dxs = p.w.clone();
            for t in (0..p.xs.len()).rev() {
                kv_backward_step(&p.kv, &mem, &caches[t], &mut dxs[t], None, &mut st, &mut grad)
                    .unwrap();
            }
            let o_gain_moved = grad.o_gain.iter().any(|&g| g != 0);
            assert_eq!(o_gain_moved, !filtered);
            if filtered {
                assert_eq!(dxs, p.w);
            }
        }
    }

    /// claude-474 review: a memory that holds only a pending key (one step taken) must refuse a
    /// head-count change, or the extra heads' keys fall one entry behind the shared values.
    #[test]
    fn kv_memory_refuses_a_head_count_change_after_one_step() {
        let mut p = TrunkProbe::new(256, 2, 474);
        p.kv.copy = Some(KvCopyGate::new(256));
        let mut mem = KvMemory::default();
        let mut x = p.xs[0].clone();
        kv_forward(&p.kv, &mut mem, &mut x, &p.embs[0], 0).unwrap();
        assert!(mem.keys.is_empty() && mem.prev_key.is_some());
        p.kv.copy.as_mut().unwrap().extra = (1..KV_MAX_HEADS)
            .map(|_| KvGateHead {
                w: vec![0; 256],
                b_q14: vec![KV_GATE_BIAS_INIT_MULTI_Q14],
            })
            .collect();
        let mut x = p.xs[1].clone();
        assert!(kv_forward(&p.kv, &mut mem, &mut x, &p.embs[1], 1).is_err());
    }

    /// claude-467: with `trunk` set, the read's share of the trunk-output gradient (`dx - w`)
    /// matches a central finite difference of the probe loss; with it unset the share is zero
    /// while the finite difference is not, which is the gradient claude-457..466 dropped.
    #[test]
    fn kv_trunk_gradient_matches_finite_differences() {
        let (dim, steps, h) = (64usize, 10usize, 64i32);
        let probe = TrunkProbe::new(dim, steps, 0x4B56_0467);
        let on = probe.backward(true);
        let off = probe.backward(false);
        let (mut num, mut den_a, mut den_f) = (0f64, 0f64, 0f64);
        let (mut checked, mut sign_ok, mut live, mut fd_live) = (0usize, 0usize, 0usize, 0usize);
        let mut worst = 0f64;
        for t in 0..steps {
            for d in 0..dim {
                assert_eq!(off[t][d], probe.w[t][d], "flag off must leave dx unchanged");
                let a = f64::from(on[t][d] - probe.w[t][d]);
                let mut xp = probe.xs.clone();
                xp[t][d] += h;
                let mut xm = probe.xs.clone();
                xm[t][d] -= h;
                let fd = (probe.forward(&xp).0 - probe.forward(&xm).0) as f64 / f64::from(2 * h)
                    - f64::from(probe.w[t][d]);
                num += a * fd;
                den_a += a * a;
                den_f += fd * fd;
                if a != 0.0 {
                    live += 1;
                }
                if fd.abs() > 64.0 {
                    fd_live += 1;
                }
                if fd.abs() > 256.0 {
                    checked += 1;
                    if a.signum() == fd.signum() {
                        sign_ok += 1;
                    }
                    worst = worst.max((a - fd).abs() / fd.abs());
                }
            }
        }
        let cos = num / (den_a.sqrt() * den_f.sqrt());
        let rel = ((den_a - 2.0 * num + den_f).max(0.0) / den_f).sqrt();
        eprintln!(
            "kv trunk FD: live {live}/{} fd_live {fd_live} checked {checked} sign {sign_ok} cos {cos:.4} rel_l2 {rel:.4} worst {worst:.3}",
            steps * dim
        );
        assert!(
            live > steps * dim / 2,
            "the read's trunk gradient is mostly zero"
        );
        assert!(
            fd_live > steps * dim / 2,
            "the probe loss barely depends on the trunk via the read"
        );
        // The read is piecewise (top-k and sparsemax support), so a step of `h` can cross a
        // selection boundary; allow 1% of the large coordinates to disagree in sign.
        assert!(
            checked > 100 && 100 * sign_ok >= 99 * checked,
            "sign mismatch: {sign_ok}/{checked}"
        );
        assert!(cos > 0.99 && rel < 0.1, "cos {cos} rel {rel}");
    }
}
