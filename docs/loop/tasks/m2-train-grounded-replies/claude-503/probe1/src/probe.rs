//! claude-503: label-given probes for "is this passage position a name-end?" on frozen trunk frames.
//! Integer only: averaged integer perceptron, L1 nearest class centroid, L1 5-nearest-neighbour vote.
//! A measurement instrument, not a model path: nothing here is served or trained into the trunk.
use crate::data::{Item, D};
use crate::rng::{splitmix, Rng};
use crate::stats::bin;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const PREFIX: usize = 4; // role-prefix tokens, never probed
pub const SHIFT: u32 = 8;
pub const STEPS: usize = 400_000;
pub const BIAS_UNIT: i64 = 64;
pub const KNN_REF: usize = 4096; // per class
pub const KNN_K: usize = 5;
pub const HOLD_SALT: u64 = 0x503_c1a5e;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fam {
    P1Single,
    P2PrevCur,
    P3CurNext,
    P4Centroid,
    P5Knn,
}
pub const FAMS: [Fam; 5] = [Fam::P1Single, Fam::P2PrevCur, Fam::P3CurNext, Fam::P4Centroid, Fam::P5Knn];
impl Fam {
    pub fn name(self) -> &'static str {
        match self {
            Fam::P1Single => "p1_single_frame_perceptron",
            Fam::P2PrevCur => "p2_prev_and_current_perceptron",
            Fam::P3CurNext => "p3_current_and_next_perceptron_lookahead",
            Fam::P4Centroid => "p4_l1_nearest_centroid",
            Fam::P5Knn => "p5_l1_5nn",
        }
    }
    pub fn causal(self) -> bool {
        self != Fam::P3CurNext
    }
}

/// one probed position: passage index, step, label, flags
#[derive(Clone)]
pub struct Pos {
    pub pi: usize,
    pub t: usize,
    pub y: bool,
    pub first: bool, // name-end of the first-written actor
    pub held: bool,  // its clause signature is held out
    pub tok: u16,
}
pub struct Passage<'a> {
    pub it: &'a Item,
    pub range: std::ops::Range<usize>, // into the Pos vector
}

fn fold(h: u64, x: u64) -> u64 {
    splitmix(h ^ x.wrapping_mul(0x9E3779B97F4A7C15))
}
/// clause signature: the clause's token ids with name spans and value tokens removed (label-given, used only to split)
pub fn clause_sigs(it: &Item) -> Vec<(std::ops::Range<usize>, u64)> {
    let (o, l) = (&it.obs, &it.lab);
    let masked = |t: usize| l.value_steps.contains(&t) || (0..l.name_ends.len()).any(|i| t >= l.name_starts[i] && t <= l.name_ends[i]);
    let mut out = Vec::new();
    let mut s = PREFIX.min(o.qstart);
    for t in s..o.qstart {
        if o.dots[t] || t + 1 == o.qstart {
            let mut h = 0x5eed_u64;
            for u in s..=t {
                if !masked(u) {
                    h = fold(h, o.ids[u] as u64);
                }
            }
            out.push((s..t + 1, h));
            s = t + 1;
        }
    }
    out
}
pub fn held_sig(sig: u64) -> bool {
    splitmix(sig ^ HOLD_SALT) % 3 == 0
}
/// unique passages (by passage token ids) and their positions
pub fn build(items: &[Item]) -> (Vec<Passage<'_>>, Vec<Pos>) {
    let mut seen: BTreeSet<Vec<u16>> = BTreeSet::new();
    let (mut ps, mut pos) = (Vec::new(), Vec::new());
    for it in items {
        if it.lab.name_ends.is_empty() || !seen.insert(it.obs.ids[..it.obs.qstart].to_vec()) {
            continue;
        }
        let start = pos.len();
        for (r, sig) in clause_sigs(it) {
            let held = held_sig(sig);
            for t in r {
                let y = it.lab.name_ends.contains(&t);
                pos.push(Pos { pi: ps.len(), t, y, first: y && it.lab.name_ends[0] == t, held, tok: it.obs.ids[t] });
            }
        }
        ps.push(Passage { it, range: start..pos.len() });
    }
    (ps, pos)
}

pub struct Norm {
    pub mu: Vec<i32>,
    pub c: i32,
}
pub fn norm(train: &[Item]) -> Norm {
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
    let mu: Vec<i32> = sum.iter().map(|&s| s.div_euclid(n.max(1)) as i32).collect();
    let mut abs: Vec<i64> = Vec::new();
    for it in train {
        for f in &it.obs.frames {
            for d in 0..D {
                abs.push(((f[d] - mu[d]) as i64).abs());
            }
        }
    }
    abs.sort();
    let c = if abs.is_empty() { 1 } else { abs[(abs.len() - 1) * 99 / 100].max(1) as i32 };
    Norm { mu, c }
}
fn sh(nm: &Norm, f: &[i32; D], out: &mut Vec<i32>) {
    for d in 0..D {
        out.push((f[d] - nm.mu[d]).clamp(-nm.c, nm.c) >> SHIFT);
    }
}
pub fn feat(fam: Fam, nm: &Norm, it: &Item, t: usize) -> Vec<i32> {
    let fr = &it.obs.frames;
    let mut x = Vec::with_capacity(2 * D);
    match fam {
        Fam::P2PrevCur => {
            sh(nm, &fr[t - 1], &mut x);
            sh(nm, &fr[t], &mut x);
        }
        Fam::P3CurNext => {
            sh(nm, &fr[t], &mut x);
            sh(nm, &fr[(t + 1).min(fr.len() - 1)], &mut x);
        }
        _ => sh(nm, &fr[t], &mut x),
    }
    x
}

pub enum Model {
    Lin { w: Vec<i128>, b: i128 },
    Cent { pos: Vec<i32>, neg: Vec<i32> },
    Knn { refs: Vec<(Vec<i32>, bool)> },
}
fn l1(a: &[i32], b: &[i32]) -> i64 {
    a.iter().zip(b).map(|(x, y)| (*x as i64 - *y as i64).abs()).sum()
}
impl Model {
    pub fn predict(&self, x: &[i32]) -> bool {
        match self {
            Model::Lin { w, b } => w.iter().zip(x).map(|(w, x)| w * *x as i128).sum::<i128>() + b > 0,
            Model::Cent { pos, neg } => l1(x, pos) < l1(x, neg),
            Model::Knn { refs } => {
                let mut best: Vec<(i64, usize)> = Vec::with_capacity(KNN_K + 1);
                for (i, (r, _)) in refs.iter().enumerate() {
                    let d = l1(x, r);
                    if best.len() < KNN_K || d < best[best.len() - 1].0 {
                        let at = best.iter().position(|b| d < b.0).unwrap_or(best.len());
                        best.insert(at, (d, i));
                        best.truncate(KNN_K);
                    }
                }
                best.iter().filter(|b| refs[b.1].1).count() * 2 > best.len()
            }
        }
    }
}
/// train one family on labelled positions; `ys` are the training labels (true or shuffled)
pub fn fit(fam: Fam, nm: &Norm, ps: &[Passage], pos: &[Pos], idx: &[usize], ys: &[bool], seed: u64) -> Model {
    let (p_i, n_i): (Vec<usize>, Vec<usize>) = idx.iter().partition(|&&i| ys[i]);
    let fx = |i: usize| feat(fam, nm, ps[pos[i].pi].it, pos[i].t);
    let mut r = Rng(splitmix(seed.wrapping_mul(7919).wrapping_add(503)));
    match fam {
        Fam::P4Centroid => {
            let mean = |ix: &[usize]| {
                let mut s = vec![0i64; D];
                for &i in ix {
                    for (a, b) in s.iter_mut().zip(fx(i)) {
                        *a += b as i64;
                    }
                }
                s.iter().map(|&v| v.div_euclid(ix.len().max(1) as i64) as i32).collect::<Vec<i32>>()
            };
            Model::Cent { pos: mean(&p_i), neg: mean(&n_i) }
        }
        Fam::P5Knn => {
            let mut refs = Vec::new();
            for (ix, y) in [(&p_i, true), (&n_i, false)] {
                let mut v = ix.clone();
                for k in 0..v.len().min(KNN_REF) {
                    let j = k + r.below(v.len() - k);
                    v.swap(k, j);
                    refs.push((fx(v[k]), y));
                }
            }
            Model::Knn { refs }
        }
        _ => {
            let dim = fx(idx[0]).len();
            let (mut w, mut b) = (vec![0i64; dim], 0i64);
            let (mut ws, mut bs) = (vec![0i128; dim], 0i128);
            if p_i.is_empty() || n_i.is_empty() {
                return Model::Lin { w: ws, b: bs };
            }
            for s in 0..STEPS {
                let y = s % 2 == 0;
                let i = if y { p_i[r.below(p_i.len())] } else { n_i[r.below(n_i.len())] };
                let x = fx(i);
                let sc: i64 = w.iter().zip(&x).map(|(w, x)| w * *x as i64).sum::<i64>() + b;
                if (sc > 0) != y {
                    let sg = if y { 1 } else { -1 };
                    for (w, x) in w.iter_mut().zip(&x) {
                        *w += sg * *x as i64;
                    }
                    b += sg * BIAS_UNIT;
                }
                for (a, w) in ws.iter_mut().zip(&w) {
                    *a += *w as i128;
                }
                bs += b as i128;
            }
            Model::Lin { w: ws, b: bs }
        }
    }
}
pub fn predict_all(m: &Model, fam: Fam, nm: &Norm, ps: &[Passage], pos: &[Pos], idx: &[usize], threads: usize) -> Vec<bool> {
    let chunk = (idx.len() / threads.max(1)).max(1);
    let mut out = vec![false; idx.len()];
    std::thread::scope(|s| {
        for (o, ix) in out.chunks_mut(chunk).zip(idx.chunks(chunk)) {
            s.spawn(move || {
                for (o, &i) in o.iter_mut().zip(ix) {
                    *o = m.predict(&feat(fam, nm, ps[pos[i].pi].it, pos[i].t));
                }
            });
        }
    });
    out
}
/// position and passage metrics for predictions over `idx`; `train_tok` = name-end token ids seen in training
pub fn metrics(pos: &[Pos], idx: &[usize], pred: &[bool], train_tok: &BTreeSet<u16>, with_items: bool) -> Value {
    let (mut tp, mut fp, mut fnn, mut f_ok, mut f_n, mut l_ok, mut l_n, mut fr_ok, mut fr_n) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut per: BTreeMap<usize, bool> = BTreeMap::new();
    for (&i, &p) in idx.iter().zip(pred) {
        let q = &pos[i];
        let e = per.entry(q.pi).or_insert(true);
        if p != q.y {
            *e = false;
        }
        match (q.y, p) {
            (true, true) => tp += 1,
            (false, true) => fp += 1,
            (true, false) => fnn += 1,
            _ => {}
        }
        if q.y {
            if q.first { f_n += 1; f_ok += p as u64 } else { l_n += 1; l_ok += p as u64 }
            if !train_tok.contains(&q.tok) { fr_n += 1; fr_ok += p as u64 }
        }
    }
    let mut v = json!({"positions": idx.len(), "recall": bin(tp, tp + fnn), "precision": bin(tp, tp + fp),
        "first_written_recall": bin(f_ok, f_n), "later_recall": bin(l_ok, l_n), "unseen_final_token_recall": bin(fr_ok, fr_n)});
    if with_items {
        v["passage_exact"] = bin(per.values().filter(|&&x| x).count() as u64, per.len() as u64);
    }
    v
}
fn lo(v: &Value) -> i64 {
    v["lo_bp"].as_i64().unwrap()
}
/// the registered rule for one family on one seed
pub fn family_pass(std_m: &Value, hold_m: &Value) -> Value {
    let a = lo(&std_m["passage_exact"]) >= 8000;
    let b = lo(&hold_m["recall"]) >= 9000 && lo(&hold_m["precision"]) >= 9000;
    let c = lo(&std_m["first_written_recall"]) >= 9000;
    let n_fresh = std_m["unseen_final_token_recall"]["n"].as_u64().unwrap();
    let d = n_fresh >= 100 && lo(&std_m["unseen_final_token_recall"]) >= 8000;
    json!({"i_passage_exact_lb_80": a, "ii_holdout_recall_precision_lb_90": b, "iii_first_written_recall_lb_90": c,
           "iv_unseen_final_token_recall_lb_80": d, "iv_underpowered": n_fresh < 100, "all": a && b && c && d})
}
pub fn shuffled(ps: &[Passage], pos: &[Pos], seed: u64) -> Vec<bool> {
    let mut ys: Vec<bool> = pos.iter().map(|p| p.y).collect();
    let mut r = Rng(splitmix(seed ^ 0x5aff1e));
    for p in ps {
        let n = p.range.len();
        for k in (1..n).rev() {
            let j = r.below(k + 1);
            ys.swap(p.range.start + k, p.range.start + j);
        }
    }
    ys
}
pub fn run_seed(seed: u64, train: &[Item], val: &[Item], threads: usize) -> Value {
    let nm = norm(train);
    let (tps, tpos) = build(train);
    let (vps, vpos) = build(val);
    let ty: Vec<bool> = tpos.iter().map(|p| p.y).collect();
    let all_t: Vec<usize> = (0..tpos.len()).collect();
    let all_v: Vec<usize> = (0..vpos.len()).collect();
    let keep_t: Vec<usize> = all_t.iter().cloned().filter(|&i| !tpos[i].held).collect();
    let held_v: Vec<usize> = all_v.iter().cloned().filter(|&i| vpos[i].held).collect();
    let toks = |ix: &[usize]| ix.iter().filter(|&&i| tpos[i].y).map(|&i| tpos[i].tok).collect::<BTreeSet<u16>>();
    let (tok_all, tok_keep) = (toks(&all_t), toks(&keep_t));
    let ysh = shuffled(&tps, &tpos, seed);
    let mut fams = serde_json::Map::new();
    for fam in FAMS {
        let m = fit(fam, &nm, &tps, &tpos, &all_t, &ty, seed);
        let std_m = metrics(&vpos, &all_v, &predict_all(&m, fam, &nm, &vps, &vpos, &all_v, threads), &tok_all, true);
        let mh = fit(fam, &nm, &tps, &tpos, &keep_t, &ty, seed);
        let hold_m = metrics(&vpos, &held_v, &predict_all(&mh, fam, &nm, &vps, &vpos, &held_v, threads), &tok_keep, false);
        let ms = fit(fam, &nm, &tps, &tpos, &all_t, &ysh, seed);
        let sh_m = metrics(&vpos, &all_v, &predict_all(&ms, fam, &nm, &vps, &vpos, &all_v, threads), &tok_all, true);
        // question segment (reported, not gated): real items only, every question position
        let (mut q_ok, mut q_n, mut q_fp, mut q_pos) = (0u64, 0u64, 0u64, 0u64);
        for it in val.iter().filter(|i| i.lab.real) {
            for t in it.obs.qstart..=it.obs.qm {
                let p = m.predict(&feat(fam, &nm, it, t));
                q_pos += 1;
                if Some(t) == it.lab.qname_end { q_n += 1; q_ok += p as u64 } else { q_fp += p as u64 }
            }
        }
        let pass = family_pass(&std_m, &hold_m);
        fams.insert(fam.name().into(), json!({"causal": fam.causal(), "standard": std_m, "clause_holdout": hold_m, "shuffled_label_control": sh_m,
            "shuffled_control_ok": sh_m["passage_exact"]["hi_bp"].as_i64().unwrap() < 2000,
            "question_segment": {"name_end_recall": bin(q_ok, q_n), "false_positives": q_fp, "positions": q_pos}, "pass": pass}));
    }
    // token-identity baseline: positive iff the token id was a name-end token in training
    let tok_pred: Vec<bool> = all_v.iter().map(|&i| tok_all.contains(&vpos[i].tok)).collect();
    let sig_n = |ps: &[Passage], want: bool| ps.iter().flat_map(|p| clause_sigs(p.it)).filter(|(_, s)| held_sig(*s) == want).map(|(_, s)| s).collect::<BTreeSet<u64>>().len();
    json!({"seed": seed, "c": nm.c,
        "counts": {"train_passages": tps.len(), "val_passages": vps.len(), "train_positions": tpos.len(), "val_positions": vpos.len(),
                   "train_name_ends": ty.iter().filter(|&&y| y).count(), "val_name_ends": vpos.iter().filter(|p| p.y).count(),
                   "train_positions_kept_for_holdout": keep_t.len(), "val_positions_in_held_clauses": held_v.len(),
                   "val_name_ends_in_held_clauses": held_v.iter().filter(|&&i| vpos[i].y).count(),
                   "clause_signatures_train_kept": sig_n(&tps, false), "clause_signatures_val_held": sig_n(&vps, true),
                   "name_end_token_ids_train": tok_all.len()},
        "token_identity_baseline": metrics(&vpos, &all_v, &tok_pred, &tok_all, true),
        "families": fams})
}
/// SEPARABLE iff one causal family passes every clause on both seeds and its shuffled-label control fails as it should
pub fn verdict(seeds: &[Value]) -> Value {
    let mut passing = Vec::new();
    let mut underpowered = false;
    for fam in FAMS.iter().filter(|f| f.causal()) {
        let ok = seeds.iter().all(|s| {
            let f = &s["families"][fam.name()];
            f["pass"]["all"] == true && f["shuffled_control_ok"] == true
        });
        underpowered |= seeds.iter().any(|s| s["families"][fam.name()]["pass"]["iv_underpowered"] == true);
        if ok {
            passing.push(fam.name());
        }
    }
    json!({"separable": !passing.is_empty(), "passing_causal_families": passing, "clause_iv_underpowered_somewhere": underpowered})
}

#[cfg(test)]
pub mod synth {
    use super::*;
    use crate::data::{Lab, Obs};
    /// Planted passages: clauses [w, NAME, w, VALUE, DOT] or [NAME, w, w, VALUE, DOT]; a name-end frame carries +A on dims 0..8
    /// when `signal`; every frame carries token noise. Question = [w, NAME, ?].
    pub fn set(seed: u64, n: usize, signal: bool) -> Vec<Item> {
        let mut r = Rng(splitmix(seed));
        let mut out = Vec::new();
        for i in 0..n {
            let actors = 2 + r.below(3);
            let mut ids: Vec<u16> = vec![0, 55, 2728, 28];
            let (mut ne, mut ns, mut vs) = (vec![], vec![], vec![]);
            for a in 0..actors {
                let name = 1000 + r.below(40) as u16 + if seed % 2 == 0 { 100 } else { 0 };
                let kind = r.below(6) as u16;
                if kind < 3 {
                    ids.push(200 + kind);
                }
                ns.push(ids.len());
                ne.push(ids.len());
                ids.push(name);
                ids.push(210 + kind);
                if kind >= 3 {
                    ids.push(220 + kind);
                }
                vs.push(ids.len());
                ids.push(500 + ((i * 7 + a) % 50) as u16);
                ids.push(16);
            }
            let qstart = ids.len();
            ids.extend([300, ids[ne[0]], 33, 1]);
            let qm = ids.len() - 2;
            let frames: Vec<[i32; D]> = (0..ids.len())
                .map(|t| {
                    let mut f: [i32; D] = std::array::from_fn(|d| ((splitmix(ids[t] as u64 * 131 + d as u64) % 2001) as i32 - 1000) + (r.below(201) as i32 - 100));
                    if signal && ne.contains(&t) {
                        for d in 0..8 {
                            f[d] += 6000;
                        }
                    }
                    f
                })
                .collect();
            let dots = ids.iter().map(|&t| t == 16).collect();
            out.push(Item {
                obs: Obs { id: format!("s{}-{}", seed, i), ids, qm, qstart, frames, dots, native_best: None },
                lab: Lab { real: true, order: 0, pair: format!("s{}-{}", seed, i), twin: String::new(), name_ends: ne, name_starts: ns, value_steps: vs, asked: Some(0), qname_end: Some(qstart + 1) },
            });
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn planted_signal_is_separable_and_shuffled_control_fails() {
        let (tr, va) = (synth::set(1, 300, true), synth::set(2, 150, true));
        let s = run_seed(1, &tr, &va, 4);
        let f = &s["families"]["p1_single_frame_perceptron"];
        assert!(f["standard"]["passage_exact"]["point_bp"].as_u64().unwrap() >= 9500, "{}", f);
        assert!(f["clause_holdout"]["recall"]["point_bp"].as_u64().unwrap() >= 9500);
        assert_eq!(f["shuffled_control_ok"], true, "{}", f["shuffled_label_control"]);
        // names are disjoint between the two synthetic sets, so the token baseline finds nothing
        assert_eq!(s["token_identity_baseline"]["recall"]["k"], 0);
        assert!(s["families"]["p5_l1_5nn"]["standard"]["recall"]["point_bp"].as_u64().unwrap() >= 9000);
    }
    #[test]
    fn no_signal_is_not_separable() {
        let (tr, va) = (synth::set(1, 300, false), synth::set(2, 150, false));
        let v = verdict(&[run_seed(1, &tr, &va, 4), run_seed(2, &tr, &va, 4)]);
        assert_eq!(v["separable"], false, "{}", v);
    }
    #[test]
    fn clause_signature_ignores_names_and_values_and_splits_both_ways() {
        let its = synth::set(3, 200, true);
        let mut sigs = BTreeSet::new();
        for it in &its {
            for (_, s) in clause_sigs(it) {
                sigs.insert(s);
            }
        }
        assert_eq!(sigs.len(), 6, "six clause kinds, whatever the names and values");
        let (ps, pos) = build(&its);
        assert_eq!(pos.iter().filter(|p| p.y).count(), ps.iter().map(|p| p.it.lab.name_ends.len()).sum::<usize>());
        assert!(pos.iter().all(|p| p.t >= PREFIX && p.t < ps[p.pi].it.obs.qstart));
    }
    #[test]
    fn verdict_needs_the_same_family_on_both_seeds() {
        let mk = |a: bool, b: bool| json!({"families": {
            "p1_single_frame_perceptron": {"pass": {"all": a, "iv_underpowered": false}, "shuffled_control_ok": true},
            "p2_prev_and_current_perceptron": {"pass": {"all": b, "iv_underpowered": false}, "shuffled_control_ok": true},
            "p3_current_and_next_perceptron_lookahead": {"pass": {"all": true, "iv_underpowered": false}, "shuffled_control_ok": true},
            "p4_l1_nearest_centroid": {"pass": {"all": false, "iv_underpowered": false}, "shuffled_control_ok": true},
            "p5_l1_5nn": {"pass": {"all": false, "iv_underpowered": false}, "shuffled_control_ok": true}}});
        assert_eq!(verdict(&[mk(true, false), mk(false, true)])["separable"], false);
        assert_eq!(verdict(&[mk(true, false), mk(true, true)])["passing_causal_families"], json!(["p1_single_frame_perceptron"]));
    }
}
