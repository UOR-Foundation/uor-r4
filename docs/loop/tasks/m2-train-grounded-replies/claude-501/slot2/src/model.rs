//! Slot model (claude-501): ternary write gate, key/query masks, payload pointer. Integer only.
//! Prediction paths take `&Obs` only (no labels). Training uses labels as targets only.
use crate::data::*;
use crate::rng::{splitmix, Rng};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Params {
    pub m: [Vec<i8>; 4], // 0 gate, 1 key, 2 query, 3 value pointer
    pub theta: i64,
    pub mu: Vec<i32>,
    pub c: i32,
    pub tau: i64,
}
pub const G: usize = 0;
pub const K: usize = 1;
pub const Q: usize = 2;
pub const V: usize = 3;

pub fn dotm(m: &[i8], u: &[i32; D], mu: &[i32]) -> i64 {
    let mut s = 0i64;
    for d in 0..D {
        let v = (u[d] - mu[d]) as i64;
        s += match m[d] {
            1 => v,
            -1 => -v,
            _ => 0,
        };
    }
    s
}
pub fn masked(m: &[i8], u: &[i32; D], mu: &[i32], c: i32) -> [i32; D] {
    std::array::from_fn(|d| {
        let v = u[d] - mu[d];
        match m[d] {
            1 => v,
            -1 => -v,
            _ => 0,
        }
        .clamp(-c, c)
    })
}
pub fn l1(a: &[i32; D], b: &[i32; D]) -> i64 {
    (0..D).map(|d| (a[d] - b[d]).abs() as i64).sum()
}
pub fn init_masks(seed: u64) -> [Vec<i8>; 4] {
    let mut r = Rng(splitmix(seed * 7919 + 13));
    let mut m: [Vec<i8>; 4] = Default::default();
    for k in 0..4 {
        m[k] = (0..D).map(|_| (r.below(3) as i8) - 1).collect();
    }
    m
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Gate,     // written = gate positives in the passage
    Every,    // every passage position written, window stops only at DOT
    GateOnly, // trained gate, ones key/query masks (attribution)
}
pub struct Pred {
    pub slot: Option<usize>,    // selected slot position
    pub payload: Option<usize>, // payload position
    pub dmin: i64,
    pub rejected: bool,
}
pub fn ones() -> Vec<i8> {
    vec![1; D]
}

/// Core read. `written` and `qpos` can be forced (oracle row, controls); `stop_at_written` ends the pointer window at the next written slot.
pub fn read(p: &Params, o: &Obs, written: &[usize], qpos: usize, stop_at_written: bool, mk: &[i8], mq: &[i8], use_tau: bool) -> Pred {
    if written.is_empty() {
        return Pred { slot: None, payload: None, dmin: i64::MAX, rejected: true };
    }
    let q = masked(mq, &o.frames[qpos], &p.mu, p.c);
    let (mut best, mut bd) = (written[0], i64::MAX);
    for &t in written {
        let d = l1(&q, &masked(mk, &o.frames[t], &p.mu, p.c));
        if d < bd {
            bd = d;
            best = t;
        }
    }
    let rejected = use_tau && bd > p.tau;
    let payload = window_best(p, o, best, written, stop_at_written);
    Pred { slot: Some(best), payload, dmin: bd, rejected }
}
/// pointer window: positions after slot t until a DOT (or the next written slot), at most WIN
pub fn window(o: &Obs, t: usize, written: &[usize], stop_at_written: bool) -> Vec<usize> {
    let mut w = Vec::new();
    let mut x = t + 1;
    while x < o.frames.len() && w.len() < WIN {
        if o.dots[x] || x >= o.qstart || (stop_at_written && written.contains(&x)) {
            break;
        }
        w.push(x);
        x += 1;
    }
    w
}
pub fn window_best(p: &Params, o: &Obs, t: usize, written: &[usize], stop_at_written: bool) -> Option<usize> {
    let w = window(o, t, written, stop_at_written);
    let (mut best, mut bs) = (None, i64::MIN);
    for &x in &w {
        let s = dotm(&p.m[V], &o.frames[x], &p.mu);
        if s > bs {
            bs = s;
            best = Some(x);
        }
    }
    best
}
pub fn gdots(p: &Params, o: &Obs) -> Vec<i64> {
    (0..=o.qm).map(|t| dotm(&p.m[G], &o.frames[t], &p.mu)).collect()
}
pub fn qpos_of(gd: &[i64], o: &Obs) -> usize {
    let (mut b, mut bv) = (o.qstart, i64::MIN);
    for t in o.qstart..=o.qm {
        if gd[t] > bv {
            bv = gd[t];
            b = t;
        }
    }
    b
}
pub fn written_of(p: &Params, gd: &[i64], o: &Obs, mode: Mode) -> Vec<usize> {
    match mode {
        Mode::Every => (0..o.qstart).collect(),
        _ => (0..o.qstart).filter(|&t| gd[t] >= p.theta).collect(),
    }
}
pub fn predict(p: &Params, o: &Obs, mode: Mode) -> Pred {
    let gd = gdots(p, o);
    let wr = written_of(p, &gd, o, mode);
    let qp = qpos_of(&gd, o);
    let (mk, mq) = if mode == Mode::GateOnly { (ones(), ones()) } else { (p.m[K].clone(), p.m[Q].clone()) };
    read(p, o, &wr, qp, mode != Mode::Every, &mk, &mq, true)
}
/// R0: true passage name-ends written, true question name-end as the query (labels used: diagnostic row)
pub fn predict_oracle(p: &Params, it: &Item) -> Pred {
    let (o, l) = (&it.obs, &it.lab);
    let qp = l.qname_end.unwrap_or(o.qstart);
    read(p, o, &l.name_ends, qp, true, &p.m[K], &p.m[Q], true)
}
pub fn correct(pr: &Pred, gold: Option<usize>) -> bool {
    !pr.rejected && pr.payload.is_some() && pr.payload == gold
}
pub fn gold_of(l: &Lab) -> Option<usize> {
    l.asked.map(|a| l.value_steps[a])
}

// ---------------- training loss (teacher forced; five hinges, weight 1, registered margins) ----------------
pub struct Loss {
    pub a: i64,
    pub b: i64,
    pub c: i64,
    pub d: i64,
    pub e: i64,
}
impl Loss {
    pub fn total(&self) -> i64 {
        self.a + self.b + self.c + self.d + self.e
    }
}
#[derive(Clone, Copy)]
pub struct GateCfg {
    pub num: i64,
    pub den: i64,
    pub balance: bool,
    pub only: bool,
}
pub const GATE_501: GateCfg = GateCfg { num: 8, den: 1, balance: false, only: false };
pub fn item_loss(p: &Params, it: &Item, tau: i64, g: GateCfg, out: &mut Loss) {
    let (o, l) = (&it.obs, &it.lab);
    let c = p.c as i64;
    let gd = gdots(p, o);
    // (a) gate: true name-ends (passage and question) above theta + 8c, every other position below theta - 8c
    let mut pos: Vec<usize> = l.name_ends.clone();
    if let Some(q) = l.qname_end {
        pos.push(q);
    }
    let gm = c * g.num / g.den;
    let wpos = if g.balance && !pos.is_empty() { ((o.qm + 1 - pos.len()) / pos.len()).max(1) as i64 } else { 1 };
    for t in 0..=o.qm {
        if pos.contains(&t) {
            out.a += wpos * (p.theta + gm - gd[t]).max(0);
        } else {
            out.a += (gd[t] - p.theta + gm).max(0);
        }
    }
    if l.name_ends.is_empty() || g.only {
        return;
    }
    let qp = qpos_of(&gd, o);
    let q = masked(&p.m[Q], &o.frames[qp], &p.mu, p.c);
    let dist: Vec<i64> = l.name_ends.iter().map(|&t| l1(&q, &masked(&p.m[K], &o.frames[t], &p.mu, p.c))).collect();
    match l.asked {
        Some(ai) if l.real => {
            let da = dist[ai];
            for (i, &d) in dist.iter().enumerate() {
                if i != ai {
                    out.b += (2 * c + da - d).max(0);
                }
            }
            out.c += (da + 2 * c - tau).max(0);
        }
        _ => {
            if !l.real {
                let dmin = *dist.iter().min().unwrap();
                out.d += (tau + 2 * c - dmin).max(0);
            }
        }
    }
    if l.real {
        // (e) pointer on every fact window (true name-ends, window stops at the next true name-end or DOT)
        for (i, &t) in l.name_ends.iter().enumerate() {
            let gold = l.value_steps[i];
            let w = window(o, t, &l.name_ends, true);
            if !w.contains(&gold) {
                continue;
            }
            let sg = dotm(&p.m[V], &o.frames[gold], &p.mu);
            for &x in &w {
                if x != gold {
                    out.e += (2 * c + dotm(&p.m[V], &o.frames[x], &p.mu) - sg).max(0);
                }
            }
        }
    }
}
pub fn batch_loss(p: &Params, items: &[&Item], tau: i64, g: GateCfg) -> i64 {
    let mut l = Loss { a: 0, b: 0, c: 0, d: 0, e: 0 };
    for it in items {
        item_loss(p, it, tau, g, &mut l);
    }
    l.total()
}
pub fn percentile(v: &mut Vec<i64>, num: usize, den: usize) -> i64 {
    if v.is_empty() {
        return 0;
    }
    v.sort();
    v[(v.len() - 1) * num / den]
}
/// tau_cur for a sweep: midpoint of the 90th percentile of asked-slot distances (real) and the 10th percentile of no-source minima
pub fn tau_cur(p: &Params, items: &[&Item]) -> i64 {
    let (mut asked, mut nos) = (Vec::new(), Vec::new());
    for it in items {
        let (o, l) = (&it.obs, &it.lab);
        if l.name_ends.is_empty() {
            continue;
        }
        let gd = gdots(p, o);
        let qp = qpos_of(&gd, o);
        let q = masked(&p.m[Q], &o.frames[qp], &p.mu, p.c);
        let dist: Vec<i64> = l.name_ends.iter().map(|&t| l1(&q, &masked(&p.m[K], &o.frames[t], &p.mu, p.c))).collect();
        match l.asked {
            Some(ai) if l.real => asked.push(dist[ai]),
            _ => {
                if !l.real {
                    nos.push(*dist.iter().min().unwrap())
                }
            }
        }
    }
    let hi = percentile(&mut asked, 9, 10);
    if nos.is_empty() {
        return hi + 2 * p.c as i64;
    }
    (hi + percentile(&mut nos, 1, 10)) / 2
}

// ---------------- moves and training ----------------
#[derive(Clone, Copy)]
pub enum Move {
    Mask(usize, usize, i8),
    Theta(i64),
}
pub fn all_moves(c: i32) -> Vec<Move> {
    let mut v = Vec::new();
    for w in 0..4 {
        for d in 0..D {
            for val in [-1i8, 0, 1] {
                v.push(Move::Mask(w, d, val));
            }
        }
    }
    let c = c as i64;
    for dl in [-c, -c / 4, c / 4, c] {
        v.push(Move::Theta(dl));
    }
    v
}
pub fn apply(p: &Params, m: Move) -> Option<Params> {
    let mut q = p.clone();
    match m {
        Move::Mask(w, d, val) => {
            if q.m[w][d] == val {
                return None;
            }
            q.m[w][d] = val;
        }
        Move::Theta(dl) => q.theta += dl,
    }
    Some(q)
}
pub fn mu_c(train: &[Item]) -> (Vec<i32>, i32) {
    let mut sum = vec![0i64; D];
    let mut n = 0i64;
    for it in train {
        for f in &it.obs.frames {
            for d in 0..D {
                sum[d] += f[d] as i64;
            }
            n += 1;
        }
    }
    let mu: Vec<i32> = sum.iter().map(|&s| s.div_euclid(n) as i32).collect();
    let mut abs: Vec<i64> = Vec::new();
    for it in train {
        for f in &it.obs.frames {
            for d in 0..D {
                abs.push(((f[d] - mu[d]) as i64).abs());
            }
        }
    }
    abs.sort();
    let c = abs[(abs.len() - 1) * 99 / 100].max(1) as i32;
    (mu, c)
}
pub fn init(seed: u64, train: &[Item]) -> Params {
    let (mu, c) = mu_c(train);
    Params { m: init_masks(seed), theta: 0, mu, c, tau: i64::MAX }
}
/// slot-correct rate (real items) with rejection off, used for monitoring and the patience rule
pub fn acc(p: &Params, items: &[Item]) -> (u64, u64) {
    let mut q = p.clone();
    q.tau = i64::MAX;
    let (mut k, mut n) = (0u64, 0u64);
    for it in items.iter().filter(|i| i.lab.real) {
        n += 1;
        if correct(&predict(&q, &it.obs, Mode::Gate), gold_of(&it.lab)) {
            k += 1;
        }
    }
    (k, n)
}
pub struct TrainCfg {
    pub gate_margin_c_num: i64, // gate margin = c * num / den (claude-501 registered 8/1; claude-502 amends it)
    pub gate_margin_c_den: i64,
    pub gate_balance: bool,     // weight the positive gate hinge by floor(negatives/positives) per item (claude-502)
    pub gate_only: bool,        // diagnosis: only the gate mask and theta move, loss = hinge (a)
    pub patience: usize,
    pub max_sweeps: usize,
    pub minibatch: usize,
    pub threads: usize,
    pub log_every: usize,
}
impl Default for TrainCfg {
    fn default() -> Self {
        TrainCfg { gate_margin_c_num: 8, gate_margin_c_den: 1, gate_balance: false, gate_only: false, patience: 600, max_sweeps: 4000, minibatch: 512, threads: 4, log_every: 25 }
    }
}
/// Steepest counterfactual descent: per sweep every move is evaluated on one minibatch; the best strictly improving move is applied.
pub fn train(seed: u64, train: &[Item], val: &[Item], cfg: &TrainCfg, log: &mut dyn FnMut(String)) -> Params {
    train2(seed, train, val, cfg, log).0
}
/// returns (selected by validation, last state)
pub fn train2(seed: u64, train: &[Item], val: &[Item], cfg: &TrainCfg, log: &mut dyn FnMut(String)) -> (Params, Params) {
    let mut p = init(seed, train);
    let g = GateCfg { num: cfg.gate_margin_c_num, den: cfg.gate_margin_c_den, balance: cfg.gate_balance, only: cfg.gate_only };
    let moves: Vec<Move> = all_moves(p.c).into_iter().filter(|m| !cfg.gate_only || matches!(m, Move::Mask(0, _, _) | Move::Theta(_))).collect();
    let mut rng = Rng(splitmix(seed * 104729 + 7));
    let monitor = |p: &Params| -> u64 { if cfg.gate_only { gate_score(p, val) } else { acc(p, val).0 } };
    let mut best = (monitor(&p), p.clone());
    let mut since = 0usize;
    for sweep in 0..cfg.max_sweeps {
        let idx: Vec<usize> = (0..cfg.minibatch.min(train.len())).map(|_| rng.below(train.len())).collect();
        let mb: Vec<&Item> = idx.iter().map(|&i| &train[i]).collect();
        let tau = tau_cur(&p, &mb);
        let base = batch_loss(&p, &mb, tau, g);
        let mut res: Vec<i64> = vec![i64::MAX; moves.len()];
        let nt = cfg.threads.max(1);
        std::thread::scope(|s| {
            let chunks: Vec<_> = res.chunks_mut((moves.len() + nt - 1) / nt).collect();
            for (ci, ch) in chunks.into_iter().enumerate() {
                let (p, mb, moves) = (&p, &mb, &moves);
                let base_i = ci * ((moves.len() + nt - 1) / nt);
                s.spawn(move || {
                    for (j, slot) in ch.iter_mut().enumerate() {
                        if let Some(q) = apply(p, moves[base_i + j]) {
                            *slot = batch_loss(&q, mb, tau, g);
                        }
                    }
                });
            }
        });
        let (mut bi, mut bl) = (usize::MAX, base);
        for (i, &l) in res.iter().enumerate() {
            if l < bl {
                bl = l;
                bi = i;
            }
        }
        if bi != usize::MAX {
            p = apply(&p, moves[bi]).unwrap();
        }
        if sweep % cfg.log_every == 0 || bi == usize::MAX {
            let k = monitor(&p);
            if k > best.0 {
                best = (k, p.clone());
                since = 0;
            }
            log(format!("sweep {} loss {} -> {} tau_cur {} val {} best {}", sweep, base, bl, tau, k, best.0));
        }
        since += 1;
        if since >= cfg.patience {
            log(format!("patience reached at sweep {}", sweep));
            break;
        }
    }
    let k = monitor(&p);
    if k >= best.0 {
        best = (k, p.clone());
    }
    (best.1, p)
}
/// gate-only monitor: items whose written set equals the true name-end set and whose question argmax is the true question name-end
pub fn gate_score(p: &Params, items: &[Item]) -> u64 {
    items.iter().filter(|it| {
        let (o, l) = (&it.obs, &it.lab);
        let gd = gdots(p, o);
        let wr = written_of(p, &gd, o, Mode::Gate);
        wr == l.name_ends && l.qname_end.map_or(true, |q| qpos_of(&gd, o) == q)
    }).count() as u64
}
/// Diagnosis on labelled A2 data only (never on a sealed panel): per-hinge loss, gate separation, component accuracies.
pub fn diag(p: &Params, items: &[Item]) -> serde_json::Value {
    let c = p.c as i64;
    let mut l = Loss { a: 0, b: 0, c: 0, d: 0, e: 0 };
    let refs: Vec<&Item> = items.iter().collect();
    let tau = tau_cur(p, &refs);
    for it in &refs {
        item_loss(p, it, tau, GATE_501, &mut l);
    }
    let (mut pos, mut neg): (Vec<i64>, Vec<i64>) = (vec![], vec![]);
    let (mut ne_tot, mut ne_written, mut written_tot, mut q_ok, mut q_n) = (0u64, 0u64, 0u64, 0u64, 0u64);
    let (mut key_ok, mut key_n, mut ptr_ok, mut ptr_n) = (0u64, 0u64, 0u64, 0u64);
    // ideal ternary gate gap: sum over dims of |mean(name-end) - mean(other)|
    let (mut sp, mut sn) = (vec![0i64; D], vec![0i64; D]);
    let (mut np_, mut nn) = (0i64, 0i64);
    for it in items {
        let (o, lb) = (&it.obs, &it.lab);
        let gd = gdots(p, o);
        let mut ps = lb.name_ends.clone();
        if let Some(q) = lb.qname_end {
            ps.push(q);
        }
        for t in 0..=o.qm {
            let isp = ps.contains(&t);
            if isp { pos.push(gd[t] - p.theta) } else { neg.push(gd[t] - p.theta) }
            for d in 0..D {
                let v = (o.frames[t][d] - p.mu[d]) as i64;
                if isp { sp[d] += v } else { sn[d] += v }
            }
            if isp { np_ += 1 } else { nn += 1 }
        }
        let wr = written_of(p, &gd, o, Mode::Gate);
        written_tot += wr.len() as u64;
        ne_tot += lb.name_ends.len() as u64;
        ne_written += lb.name_ends.iter().filter(|t| wr.contains(t)).count() as u64;
        if let (Some(qe), true) = (lb.qname_end, lb.real) {
            q_n += 1;
            if qpos_of(&gd, o) == qe { q_ok += 1 }
            // key with oracle slots and oracle query, rejection off
            let pr = read(p, o, &lb.name_ends, qe, true, &p.m[K], &p.m[Q], false);
            key_n += 1;
            if pr.slot == lb.asked.map(|a| lb.name_ends[a]) { key_ok += 1 }
        }
        if lb.real {
            for (i, &t) in lb.name_ends.iter().enumerate() {
                ptr_n += 1;
                if window_best(p, o, t, &lb.name_ends, true) == Some(lb.value_steps[i]) { ptr_ok += 1 }
            }
        }
    }
    let gap: i64 = (0..D).map(|d| (sp[d] / np_.max(1) - sn[d] / nn.max(1)).abs()).sum();
    let pc = |v: &mut Vec<i64>, a: usize| percentile(v, a, 100) / c.max(1);
    serde_json::json!({"c": c, "theta_over_c": p.theta / c.max(1), "tau_cur": tau,
        "hinge": {"a_gate": l.a, "b_key": l.b, "c_key_tau": l.c, "d_nosrc": l.d, "e_pointer": l.e},
        "gate_minus_theta_over_c": {"pos_p10": pc(&mut pos, 10), "pos_p50": pc(&mut pos, 50), "pos_p90": pc(&mut pos, 90),
                                     "neg_p10": pc(&mut neg, 10), "neg_p50": pc(&mut neg, 50), "neg_p90": pc(&mut neg, 90), "neg_p99": pc(&mut neg, 99)},
        "ideal_ternary_gate_gap_over_c_x100": gap * 100 / c.max(1),
        "name_ends_written": [ne_written, ne_tot], "written_total": written_tot, "items": items.len(),
        "query_pos_correct": [q_ok, q_n], "key_oracle_slots_and_query": [key_ok, key_n], "pointer_at_true_name_ends": [ptr_ok, ptr_n],
        "nonzero_mask_entries": [p.m[0].iter().filter(|&&x| x != 0).count(), p.m[1].iter().filter(|&&x| x != 0).count(), p.m[2].iter().filter(|&&x| x != 0).count(), p.m[3].iter().filter(|&&x| x != 0).count()]})
}
/// frozen tau on TRAIN: maximise (real correct and within tau) + (no-source beyond tau); ties to the smaller tau
pub fn choose_tau(p: &Params, train: &[Item]) -> i64 {
    let mut q = p.clone();
    q.tau = i64::MAX;
    let mut real: Vec<(i64, bool)> = Vec::new();
    let mut nos: Vec<i64> = Vec::new();
    for it in train {
        let pr = predict(&q, &it.obs, Mode::Gate);
        if it.lab.real {
            real.push((pr.dmin, pr.payload.is_some() && pr.payload == gold_of(&it.lab)));
        } else {
            nos.push(pr.dmin);
        }
    }
    let mut cand: Vec<i64> = real.iter().map(|x| x.0).chain(nos.iter().cloned()).filter(|&d| d != i64::MAX).collect();
    cand.sort();
    cand.dedup();
    let (mut best, mut bs) = (i64::MAX, -1i64);
    for &t in &cand {
        let s = real.iter().filter(|(d, ok)| *ok && *d <= t).count() as i64 + nos.iter().filter(|&&d| d > t).count() as i64;
        if s > bs {
            bs = s;
            best = t;
        }
    }
    best
}

#[cfg(test)]
pub mod synth {
    use super::*;
    pub const A: i32 = 100;
    /// Planted-structure items. Clause = [name, a, b, value, e, DOT]; a name-end frame carries a gate pattern (dims 0..16)
    /// and a per-name identity code (dims 16..24); a value frame carries a pointer pattern (dims 30..46). The question
    /// repeats the name. Twins share a passage (first- and last-written actor asked); every 4th passage adds a no-source item.
    fn noise(r: &mut Rng) -> [i32; D] {
        std::array::from_fn(|_| (r.below(11) as i32) - 5)
    }
    fn name_frame(r: &mut Rng, code: &[i32; 8]) -> [i32; D] {
        let mut f = noise(r);
        for j in 0..16 {
            f[j] = A;
        }
        for j in 0..8 {
            f[16 + j] = A * code[j];
        }
        f
    }
    pub fn set(seed: u64, passages: usize) -> Vec<Item> {
        let mut r = Rng(splitmix(seed));
        let codes: Vec<[i32; 8]> = (0..12).map(|_| std::array::from_fn(|_| if r.below(2) == 0 { -1 } else { 1 })).collect();
        let mut out = Vec::new();
        for b in 0..passages {
            let e = 2 + r.below(3);
            let mut names: Vec<usize> = Vec::new();
            while names.len() < e + 1 {
                let x = r.below(codes.len());
                if !names.contains(&x) {
                    names.push(x);
                }
            }
            let absent = names.pop().unwrap();
            let mut frames: Vec<[i32; D]> = (0..4).map(|_| noise(&mut r)).collect();
            let mut ids: Vec<u16> = vec![1; 4];
            let mut dots = vec![false; 4];
            let (mut ne, mut vs) = (vec![], vec![]);
            for &n in &names {
                for k in 0..6 {
                    let mut f = noise(&mut r);
                    let mut id = 1u16;
                    if k == 0 {
                        f = name_frame(&mut r, &codes[n]);
                        id = 100 + n as u16;
                        ne.push(frames.len());
                    }
                    if k == 3 {
                        for j in 30..46 {
                            f[j] = A;
                        }
                        vs.push(frames.len());
                    }
                    frames.push(f);
                    ids.push(id);
                    dots.push(k == 5);
                }
            }
            let qstart = frames.len();
            let mut mk = |r: &mut Rng, qn: usize, real: bool, asked: Option<usize>, order: i64, tag: &str| {
                let (mut fr, mut id, mut dt) = (frames.clone(), ids.clone(), dots.clone());
                for k in 0..4 {
                    let f = if k == 2 { name_frame(r, &codes[qn]) } else { noise(r) };
                    fr.push(f);
                    id.push(if k == 2 { 100 + qn as u16 } else { 1 });
                    dt.push(false);
                }
                let qm = fr.len() - 1;
                fr.push(noise(r));
                id.push(1);
                dt.push(false);
                Item {
                    obs: Obs { id: format!("s{}-{}", b, tag), ids: id, qm, qstart, frames: fr, dots: dt, native_best: None },
                    lab: Lab { real, order, pair: if real { format!("s{}", b) } else { String::new() }, twin: String::new(),
                        name_ends: ne.clone(), value_steps: vs.clone(), asked, qname_end: if real { Some(qstart + 2) } else { None } },
                }
            };
            out.push(mk(&mut r, names[0], true, Some(0), 0, "0"));
            out.push(mk(&mut r, names[e - 1], true, Some(e - 1), 1, "1"));
            if b % 4 == 0 {
                out.push(mk(&mut r, absent, false, None, 0, "n"));
            }
        }
        out
    }
    /// the same items with every label removed (what `load(.., strip=true)` yields)
    pub fn stripped(items: &[Item]) -> Vec<Item> {
        items.iter().map(|it| Item {
            obs: Obs { id: it.obs.id.clone(), ids: it.obs.ids.clone(), qm: it.obs.qm, qstart: it.obs.qstart, frames: it.obs.frames.clone(), dots: it.obs.dots.clone(), native_best: it.obs.native_best },
            lab: Lab { real: false, order: 0, pair: String::new(), twin: String::new(), name_ends: vec![], value_steps: vec![], asked: None, qname_end: None },
        }).collect()
    }
    pub fn trained() -> (Params, Vec<Item>, Vec<Item>) {
        let all = set(1, 360);
        let cut = all.len() * 2 / 3;
        let mut tr = all;
        let va = tr.split_off(cut);
        let cfg = TrainCfg { patience: 200, max_sweeps: 400, minibatch: 96, threads: 4, log_every: 10, ..TrainCfg::default() };
        let mut p = train(3, &tr, &va, &cfg, &mut |_| {});
        p.tau = choose_tau(&p, &tr);
        (p, tr, va)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn planted_structure_is_learned() {
        let (p, _tr, va) = synth::trained();
        let (k, n) = acc(&p, &va);
        assert!(k * 100 >= n * 90, "val {}/{}", k, n);
        let rej = va.iter().filter(|i| !i.lab.real).filter(|i| predict(&p, &i.obs, Mode::Gate).rejected).count();
        let tot = va.iter().filter(|i| !i.lab.real).count();
        assert!(rej * 100 >= tot * 80, "nosrc rejected {}/{}", rej, tot);
    }
    #[test]
    fn oracle_row_uses_labels_and_full_row_does_not() {
        let it = synth::set(2, 4).remove(0);
        let p = init(1, std::slice::from_ref(&it));
        // prediction functions take Obs only: this compiles only if no label is needed
        let _ = predict(&p, &it.obs, Mode::Gate);
        let _ = predict_oracle(&p, &it);
    }
}
