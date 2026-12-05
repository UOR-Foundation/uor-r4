//! Punctuation-anchored slot model (claude-504, from claude-502/slot3). Slot candidates are the passage's DOT positions and the
//! only query candidate is the question mark, both found by token id. The read is the DOT whose masked key is nearest in L1
//! to the masked question-mark query. A ternary pointer then picks the payload looking back from the selected DOT over its
//! sentence. Integer only. Prediction paths take `&Obs` only (no labels).
use crate::data::*;
use crate::rng::{splitmix, Rng};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Params {
    pub m: [Vec<i8>; 3], // 0 key, 1 query, 2 value pointer
    pub mu: Vec<i32>,
    pub c: i32,
    pub tau: i64,
}
pub const K: usize = 0;
pub const Q: usize = 1;
pub const V: usize = 2;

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
pub fn init_masks(seed: u64) -> [Vec<i8>; 3] {
    let mut r = Rng(splitmix(seed * 7919 + 13));
    let mut m: [Vec<i8>; 3] = Default::default();
    for k in 0..3 {
        m[k] = (0..D).map(|_| (r.below(3) as i8) - 1).collect();
    }
    m
}
pub struct Pred {
    pub slot: Option<usize>,    // selected passage position
    pub qpos: Option<usize>,    // selected question position
    pub payload: Option<usize>, // payload position
    pub dmin: i64,
    pub rejected: bool,
}
pub fn none_pred() -> Pred {
    Pred { slot: None, qpos: None, payload: None, dmin: i64::MAX, rejected: true }
}
/// pointer window: positions before the anchor t, back to (not including) the previous DOT or the role prefix, at most WIN, nearest first
pub fn window(o: &Obs, t: usize) -> Vec<usize> {
    let mut w = Vec::new();
    let mut x = t;
    while x > PREFIX && w.len() < WIN && !o.dots[x - 1] {
        x -= 1;
        w.push(x);
    }
    w
}
pub fn window_best(p: &Params, o: &Obs, t: usize) -> Option<usize> {
    let (mut best, mut bs) = (None, i64::MIN);
    for x in window(o, t) {
        let s = dotm(&p.m[V], &o.frames[x], &p.mu);
        if s > bs {
            bs = s;
            best = Some(x);
        }
    }
    best
}
/// all pair distances: rows = question positions (qstart..=qm), cols = passage positions (0..qstart)
pub fn pair_dist(mk: &[i8], mq: &[i8], mu: &[i32], c: i32, o: &Obs, qs: &[usize], ts: &[usize]) -> Vec<Vec<i64>> {
    let keys: Vec<[i32; D]> = ts.iter().map(|&t| masked(mk, &o.frames[t], mu, c)).collect();
    qs.iter().map(|&p| {
        let q = masked(mq, &o.frames[p], mu, c);
        keys.iter().map(|k| l1(&q, k)).collect()
    }).collect()
}
/// Core read over given candidate sets. Ties: lowest passage position, then lowest question position.
pub fn read(p: &Params, o: &Obs, qs: &[usize], ts: &[usize], mk: &[i8], mq: &[i8], use_tau: bool) -> Pred {
    if qs.is_empty() || ts.is_empty() {
        return none_pred();
    }
    let d = pair_dist(mk, mq, &p.mu, p.c, o, qs, ts);
    let (mut bt, mut bp, mut bd) = (0usize, 0usize, i64::MAX);
    for (j, _) in ts.iter().enumerate() {
        for (i, _) in qs.iter().enumerate() {
            if d[i][j] < bd {
                bd = d[i][j];
                bt = j;
                bp = i;
            }
        }
    }
    Pred { slot: Some(ts[bt]), qpos: Some(qs[bp]), payload: window_best(p, o, ts[bt]), dmin: bd, rejected: use_tau && bd > p.tau }
}
pub const PREFIX: usize = 4;
pub fn qcands(o: &Obs) -> Vec<usize> {
    vec![o.qm]
}
pub fn tcands(o: &Obs) -> Vec<usize> {
    (0..o.qstart).filter(|&t| o.dots[t]).collect()
}
pub fn predict(p: &Params, o: &Obs) -> Pred {
    read(p, o, &qcands(o), &tcands(o), &p.m[K], &p.m[Q], true)
}
/// attribution row: same pair search on raw centred frames (all-ones masks), trained pointer, rejection off
pub fn predict_ones(p: &Params, o: &Obs) -> Pred {
    read(p, o, &qcands(o), &tcands(o), &vec![1; D], &vec![1; D], false)
}
/// R0: true passage name-ends as the only candidates and the true question name-end as the query (labels: diagnostic row)
pub fn predict_oracle(p: &Params, it: &Item) -> Pred {
    match it.lab.qname_end {
        Some(q) => read(p, &it.obs, &[q], &it.lab.name_ends, &p.m[K], &p.m[Q], true),
        None => none_pred(),
    }
}
pub fn correct(pr: &Pred, gold: Option<usize>) -> bool {
    !pr.rejected && pr.payload.is_some() && pr.payload == gold
}
pub fn gold_of(l: &Lab) -> Option<usize> {
    l.asked.map(|a| l.value_steps[a])
}

// ---------------- training loss: key family (b, c, d) and pointer family (e), registered margins 2c ----------------
/// key-family loss of one item: (b) the true pair beats every other pair by 2c: hardest rival + floor(mean over rivals);
/// (c) the true pair within tau by 2c; (d) no-source: the nearest pair beyond tau by 2c.
pub fn key_loss(p: &Params, it: &Item, tau: i64) -> i64 {
    let (o, l) = (&it.obs, &it.lab);
    let c = p.c as i64;
    let (qs, ts) = (qcands(o), tcands(o));
    if qs.is_empty() || ts.is_empty() {
        return 0;
    }
    let d = pair_dist(&p.m[K], &p.m[Q], &p.mu, p.c, o, &qs, &ts);
    match (l.real, l.asked, l.qname_end) {
        (true, Some(ai), Some(qe)) => {
            let (ti, pi) = match (ts.iter().position(|&t| t == l.name_ends[ai]), qs.iter().position(|&q| q == qe)) {
                (Some(a), Some(b)) => (a, b),
                _ => return 0,
            };
            let dt = d[pi][ti];
            let (mut hard, mut sum, mut n) = (0i64, 0i64, 0i64);
            for (i, row) in d.iter().enumerate() {
                for (j, &x) in row.iter().enumerate() {
                    if i == pi && j == ti {
                        continue;
                    }
                    let h = (2 * c + dt - x).max(0);
                    hard = hard.max(h);
                    sum += h;
                    n += 1;
                }
            }
            hard + if n > 0 { sum / n } else { 0 } + (dt + 2 * c - tau).max(0)
        }
        (false, _, _) => {
            let dmin = d.iter().flat_map(|r| r.iter()).min().copied().unwrap_or(i64::MAX / 4);
            (tau + 2 * c - dmin).max(0)
        }
        _ => 0,
    }
}
/// (e) pointer: in every fact's window the gold value position scores 2c above each rival
pub fn ptr_loss(p: &Params, it: &Item) -> i64 {
    let (o, l) = (&it.obs, &it.lab);
    let c = p.c as i64;
    let mut e = 0i64;
    for (i, &t) in l.name_ends.iter().enumerate() {
        let gold = l.value_steps[i];
        let w = window(o, t);
        if !w.contains(&gold) {
            continue;
        }
        let sg = dotm(&p.m[V], &o.frames[gold], &p.mu);
        for &x in &w {
            if x != gold {
                e += (2 * c + dotm(&p.m[V], &o.frames[x], &p.mu) - sg).max(0);
            }
        }
    }
    e
}
pub fn percentile(v: &mut Vec<i64>, num: usize, den: usize) -> i64 {
    if v.is_empty() {
        return 0;
    }
    v.sort();
    v[(v.len() - 1) * num / den]
}
/// tau_cur for a sweep: midpoint of the 90th percentile of true-pair distances (real) and the 10th percentile of no-source minima
pub fn tau_cur(p: &Params, items: &[&Item]) -> i64 {
    let (mut asked, mut nos) = (Vec::new(), Vec::new());
    for it in items {
        let (o, l) = (&it.obs, &it.lab);
        let (qs, ts) = (qcands(o), tcands(o));
        let d = pair_dist(&p.m[K], &p.m[Q], &p.mu, p.c, o, &qs, &ts);
        match (l.real, l.asked, l.qname_end) {
            (true, Some(ai), Some(qe)) => {
                if let (Some(a), Some(b)) = (ts.iter().position(|&t| t == l.name_ends[ai]), qs.iter().position(|&q| q == qe)) {
                    asked.push(d[b][a]);
                }
            }
            (false, _, _) => nos.push(d.iter().flat_map(|r| r.iter()).min().copied().unwrap_or(i64::MAX)),
            _ => {}
        }
    }
    let hi = percentile(&mut asked, 9, 10);
    if nos.is_empty() {
        return hi + 2 * p.c as i64;
    }
    (hi + percentile(&mut nos, 1, 10)) / 2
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
    Params { m: init_masks(seed), mu, c, tau: i64::MAX }
}
/// slot-correct count on real items with rejection off (monitoring and the patience rule)
pub fn acc(p: &Params, items: &[Item]) -> (u64, u64) {
    let mut q = p.clone();
    q.tau = i64::MAX;
    let (mut k, mut n) = (0u64, 0u64);
    for it in items.iter().filter(|i| i.lab.real) {
        n += 1;
        if correct(&predict(&q, &it.obs), gold_of(&it.lab)) {
            k += 1;
        }
    }
    (k, n)
}
#[derive(Clone, Serialize)]
pub struct TrainCfg {
    pub patience: usize,
    pub max_sweeps: usize,
    pub minibatch: usize,
    pub threads: usize,
    pub log_every: usize,
}
impl Default for TrainCfg {
    fn default() -> Self {
        TrainCfg { patience: 600, max_sweeps: 4000, minibatch: 512, threads: 4, log_every: 25 }
    }
}
fn par_eval(n: usize, threads: usize, f: &(dyn Fn(usize) -> i64 + Sync)) -> Vec<i64> {
    let mut res = vec![i64::MAX; n];
    let nt = threads.max(1);
    let chunk = (n + nt - 1) / nt;
    std::thread::scope(|s| {
        for (ci, ch) in res.chunks_mut(chunk).enumerate() {
            s.spawn(move || {
                for (j, slot) in ch.iter_mut().enumerate() {
                    *slot = f(ci * chunk + j);
                }
            });
        }
    });
    res
}
/// Counterfactual descent. Per sweep, on one minibatch: every single-entry change of the key and query masks is scored on the
/// key-family loss and the best strictly improving one is applied; the same for the pointer mask on the pointer loss.
pub fn train2(seed: u64, train: &[Item], val: &[Item], cfg: &TrainCfg, log: &mut dyn FnMut(String)) -> (Params, Params) {
    let mut p = init(seed, train);
    let mut rng = Rng(splitmix(seed * 104729 + 7));
    let mut best = (acc(&p, val).0, p.clone());
    let mut since = 0usize;
    let fam: [Vec<(usize, usize, i8)>; 2] = [
        [K, Q].iter().flat_map(|&w| (0..D).flat_map(move |d| [-1i8, 0, 1].into_iter().map(move |v| (w, d, v)))).collect(),
        (0..D).flat_map(|d| [-1i8, 0, 1].into_iter().map(move |v| (V, d, v))).collect(),
    ];
    for sweep in 0..cfg.max_sweeps {
        let mb: Vec<&Item> = (0..cfg.minibatch.min(train.len())).map(|_| &train[rng.below(train.len())]).collect();
        let tau = tau_cur(&p, &mb);
        let mut moved = false;
        let mut lg = [0i64; 4];
        for (fi, moves) in fam.iter().enumerate() {
            let loss = |q: &Params| -> i64 { mb.iter().map(|it| if fi == 0 { key_loss(q, it, tau) } else { ptr_loss(q, it) }).sum() };
            let base = loss(&p);
            let pr = &p;
            let res = par_eval(moves.len(), cfg.threads, &|i| {
                let (w, d, v) = moves[i];
                if pr.m[w][d] == v {
                    return i64::MAX;
                }
                let mut q = pr.clone();
                q.m[w][d] = v;
                loss(&q)
            });
            let (mut bi, mut bl) = (usize::MAX, base);
            for (i, &l) in res.iter().enumerate() {
                if l < bl {
                    bl = l;
                    bi = i;
                }
            }
            if bi != usize::MAX {
                let (w, d, v) = moves[bi];
                p.m[w][d] = v;
                moved = true;
            }
            lg[fi * 2] = base;
            lg[fi * 2 + 1] = bl;
        }
        let _ = moved;
        if sweep % cfg.log_every == 0 {
            let (k, n) = acc(&p, val);
            if k > best.0 {
                best = (k, p.clone());
                since = 0;
            }
            log(format!("sweep {} key {} -> {} ptr {} -> {} tau_cur {} val {}/{} best {}", sweep, lg[0], lg[1], lg[2], lg[3], tau, k, n, best.0));
        }
        since += 1;
        if since >= cfg.patience {
            log(format!("patience reached at sweep {}", sweep));
            break;
        }
    }
    let (k, _) = acc(&p, val);
    if k > best.0 {
        best = (k, p.clone());
    }
    (best.1, p)
}
/// frozen tau on TRAIN: maximise (real correct and within tau) + (no-source beyond tau); ties to the smaller tau
pub fn choose_tau(p: &Params, train: &[Item]) -> i64 {
    let mut q = p.clone();
    q.tau = i64::MAX;
    let mut real: Vec<(i64, bool)> = Vec::new();
    let mut nos: Vec<i64> = Vec::new();
    for it in train {
        let pr = predict(&q, &it.obs);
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
/// component diagnosis on labelled A-sets only
pub fn diag(p: &Params, items: &[Item]) -> serde_json::Value {
    let (mut slot_ok, mut q_ok, mut n, mut ptr_ok, mut ptr_n, mut r0) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut q = p.clone();
    q.tau = i64::MAX;
    for it in items.iter().filter(|i| i.lab.real) {
        let l = &it.lab;
        let pr = predict(&q, &it.obs);
        n += 1;
        if pr.slot == l.asked.map(|a| l.name_ends[a]) { slot_ok += 1 }
        if pr.qpos.is_some() && pr.qpos == l.qname_end { q_ok += 1 }
        if correct(&predict_oracle(&q, it), gold_of(l)) { r0 += 1 }
        for (i, &t) in l.name_ends.iter().enumerate() {
            ptr_n += 1;
            if window_best(p, &it.obs, t) == Some(l.value_steps[i]) { ptr_ok += 1 }
        }
    }
    serde_json::json!({"real": n, "real_unanchored": items.iter().filter(|i| i.lab.real && i.lab.unanchored).count(), "slot_is_asked_anchor": slot_ok, "qpos_is_question_name_end": q_ok, "r0_oracle_correct": r0, "pointer_at_true_anchors": [ptr_ok, ptr_n],
        "nonzero_mask_entries": [p.m[0].iter().filter(|&&x| x != 0).count(), p.m[1].iter().filter(|&&x| x != 0).count(), p.m[2].iter().filter(|&&x| x != 0).count()]})
}

/// A3-only failure breakdown for the REPORT (written after the pre-read gate failed; diagnosis, not a registered row).
pub fn breakdown(p: &Params, items: &[Item]) -> serde_json::Value {
    use std::collections::BTreeMap;
    let mut q = p.clone();
    q.tau = i64::MAX;
    let mut out: BTreeMap<String, [u64; 2]> = BTreeMap::new();
    let mut bump = |k: String, ok: bool| {
        let e = out.entry(k).or_insert([0, 0]);
        e[1] += 1;
        if ok { e[0] += 1 }
    };
    for it in items.iter().filter(|i| i.lab.real && i.lab.asked.is_some()) {
        let l = &it.lab;
        let a = l.asked.unwrap();
        let (pr, prt) = (predict(&q, &it.obs), predict(p, &it.obs));
        let ok = correct(&pr, gold_of(l));
        let shared = l.name_ends.iter().enumerate().any(|(i, &t)| i != a && it.obs.ids[t] == it.obs.ids[l.name_ends[a]]);
        bump(format!("actors={}", l.name_ends.len()), ok);
        bump(format!("asked_index={}", a), ok);
        bump(format!("asked_final_token_shared={}", shared), ok);
        bump(format!("qpos_is_question_name_end={}", pr.qpos.is_some() && pr.qpos == l.qname_end), ok);
        let kind = if ok { "correct" } else if pr.slot == Some(l.name_ends[a]) { "asked_slot_wrong_payload" }
            else if pr.slot.map_or(false, |t| l.name_ends.contains(&t)) { "other_actor_anchor" } else { "dot_of_a_sentence_without_a_fact" };
        bump(format!("outcome_rejection_off={}", kind), true);
        bump("rejected_with_tau_when_correct".to_string(), ok && prt.rejected);
    }
    serde_json::json!(out.into_iter().map(|(k, v)| (k, serde_json::json!(v))).collect::<serde_json::Map<_, _>>())
}

#[cfg(test)]
pub mod synth {
    use super::*;
    pub const A: i32 = 100;
    /// Planted-structure items. Clause = [name, a, b, value, e, DOT]; the DOT frame carries a marker (dims 0..16) and the
    /// clause's per-name identity code (dims 16..24); a value frame carries a pointer pattern (dims 30..46). The question
    /// repeats the name token and its question-mark frame carries the asked name's code. Twins share a passage (first- and last-written actor asked); every 4th passage adds a no-source item.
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
                        id = 100 + n as u16;
                    }
                    if k == 5 {
                        f = name_frame(&mut r, &codes[n]);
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
                    let f = if k == 3 { name_frame(r, &codes[qn]) } else { noise(r) };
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
                        name_ends: ne.clone(), value_steps: vs.clone(), asked, qname_end: if real { Some(qm) } else { None }, unanchored: false },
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
            lab: Lab { real: false, order: 0, pair: String::new(), twin: String::new(), name_ends: vec![], value_steps: vec![], asked: None, qname_end: None, unanchored: false },
        }).collect()
    }
    pub fn trained() -> (Params, Vec<Item>, Vec<Item>) {
        let all = set(1, 720); // 60 no-source validation items: 30 cannot show an 80% lower bound short of 29/30
        let cut = all.len() * 2 / 3;
        let mut tr = all;
        let va = tr.split_off(cut);
        let cfg = TrainCfg { patience: 200, max_sweeps: 300, minibatch: 96, threads: 4, log_every: 10 };
        let mut p = train2(3, &tr, &va, &cfg, &mut |_| {}).0;
        p.tau = choose_tau(&p, &tr);
        (p, tr, va)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn planted_structure_is_learned_at_the_anchors() {
        let (p, _tr, va) = synth::trained();
        let (k, n) = acc(&p, &va);
        assert!(k * 100 >= n * 90, "val {}/{}", k, n);
        let rej = va.iter().filter(|i| !i.lab.real).filter(|i| predict(&p, &i.obs).rejected).count();
        let tot = va.iter().filter(|i| !i.lab.real).count();
        assert!(rej * 100 >= tot * 80, "nosrc rejected {}/{}", rej, tot);
    }
    #[test]
    fn prediction_needs_no_labels() {
        let it = synth::set(2, 2).remove(0);
        let p = init(1, std::slice::from_ref(&it));
        let _ = predict(&p, &it.obs); // takes Obs only
        let _ = predict_oracle(&p, &it);
    }
    #[test]
    fn window_runs_back_from_the_anchor_to_the_previous_dot() {
        let it = synth::set(2, 2).remove(0);
        let (t0, t1) = (it.lab.name_ends[0], it.lab.name_ends[1]);
        assert_eq!(window(&it.obs, t0), vec![t0 - 1, t0 - 2, t0 - 3, t0 - 4, t0 - 5]);
        assert_eq!(window(&it.obs, t1), vec![t1 - 1, t1 - 2, t1 - 3, t1 - 4, t1 - 5]);
        assert_eq!(tcands(&it.obs), it.lab.name_ends);
        assert_eq!(qcands(&it.obs), vec![it.obs.qm]);
    }
}
