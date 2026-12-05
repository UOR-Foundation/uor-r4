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

/// one probed position: passage index, step, label, flags (all flags are label-given and used only to split and to report)
#[derive(Clone)]
pub struct Pos {
    pub pi: usize,
    pub t: usize,
    pub y: bool,
    pub tok: u16,
    pub held: bool,       // its clause signature is held out
    pub cs: bool,         // first position of its clause
    pub filler: bool,     // its clause holds no fact
    pub first_open: bool, // name-end of the first-written actor, in the passage's opening clause
    pub first_late: bool, // name-end of the first-written actor, after at least one other clause
    pub later: bool,      // name-end of a later actor
    pub mid: bool,        // name-end whose name does not open its clause
    pub multi: bool,      // name-end of a name of two or more BPE
    pub inname: bool,     // a name BPE that is not the last
    pub ambig: bool,      // causally undecidable from the name tokens alone (see Ctx); skipped in fits and metrics
}
pub struct Passage<'a> {
    pub it: &'a Item,
    pub range: std::ops::Range<usize>, // into the Pos vector
}

fn fold(h: u64, x: u64) -> u64 {
    splitmix(h ^ x.wrapping_mul(0x9E3779B97F4A7C15))
}
/// clause signature: the clause's token ids with name spans and value tokens removed (label-given, used only to split).
/// Also returns the stratum: 0 = a fact whose name opens the clause, 1 = a fact whose name comes later, 2 = no fact.
pub fn clause_sigs(it: &Item) -> Vec<(std::ops::Range<usize>, u64, u8)> {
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
            let names: Vec<usize> = (0..l.name_ends.len()).filter(|&i| l.name_ends[i] >= s && l.name_ends[i] <= t).collect();
            let stratum = if names.is_empty() { 2 } else if names.iter().any(|&i| l.name_starts[i] == s) { 0 } else { 1 };
            out.push((s..t + 1, h, stratum));
            s = t + 1;
        }
    }
    out
}
fn unique<'a>(items: &'a [Item]) -> Vec<&'a Item> {
    let mut seen: BTreeSet<Vec<u16>> = BTreeSet::new();
    items.iter().filter(|it| !it.lab.name_ends.is_empty() && seen.insert(it.obs.ids[..it.obs.qstart].to_vec())).collect()
}
/// split and ambiguity context, from labels and token ids only (no frames)
pub struct Ctx {
    pub held: BTreeSet<u64>,
    pub strata: [(usize, usize); 3], // (signatures, held) per stratum
    pub full: BTreeSet<Vec<u16>>,    // every name's BPE sequence
    pub pfx: BTreeSet<Vec<u16>>,     // every proper prefix of a name
}
pub fn context(train: &[Item], val: &[Item]) -> Ctx {
    let mut sig: BTreeMap<u64, u8> = BTreeMap::new();
    let (mut full, mut pfx) = (BTreeSet::new(), BTreeSet::new());
    for it in unique(train).into_iter().chain(unique(val)) {
        for (_, h, st) in clause_sigs(it) {
            let e = sig.entry(h).or_insert(st);
            *e = (*e).min(st);
        }
        for i in 0..it.lab.name_ends.len() {
            let q = &it.obs.ids[it.lab.name_starts[i]..=it.lab.name_ends[i]];
            full.insert(q.to_vec());
            for k in 1..q.len() {
                pfx.insert(q[..k].to_vec());
            }
        }
    }
    let mut held = BTreeSet::new();
    let mut strata = [(0, 0); 3];
    for st in 0..3u8 {
        let mut v: Vec<u64> = sig.iter().filter(|(_, &s)| s == st).map(|(&h, _)| h).collect();
        v.sort_by_key(|&h| splitmix(h ^ HOLD_SALT));
        let k = (v.len() + 2) / 3; // a third, rounded up
        strata[st as usize] = (v.len(), k);
        held.extend(v.into_iter().take(k));
    }
    Ctx { held, strata, full, pfx }
}
/// unique passages (by passage token ids) and their positions
pub fn build<'a>(items: &'a [Item], cx: &Ctx) -> (Vec<Passage<'a>>, Vec<Pos>) {
    let (mut ps, mut pos) = (Vec::new(), Vec::new());
    for it in unique(items) {
        let l = &it.lab;
        let start = pos.len();
        for (r, sig, st) in clause_sigs(it) {
            let held = cx.held.contains(&sig);
            for t in r.clone() {
                let fi = (0..l.name_ends.len()).find(|&i| t >= l.name_starts[i] && t <= l.name_ends[i]);
                let y = fi.map_or(false, |i| l.name_ends[i] == t);
                let seq = fi.map(|i| it.obs.ids[l.name_starts[i]..=t].to_vec());
                let ambig = match &seq {
                    Some(q) if y => cx.pfx.contains(q),   // another name continues past this point
                    Some(q) => cx.full.contains(q),       // another name ends at this point
                    None => false,
                };
                pos.push(Pos { pi: ps.len(), t, y, tok: it.obs.ids[t], held, cs: t == r.start, filler: st == 2,
                    first_open: y && fi == Some(0) && r.start == PREFIX, first_late: y && fi == Some(0) && r.start != PREFIX, later: y && fi != Some(0),
                    mid: y && fi.map_or(false, |i| l.name_starts[i] != r.start), multi: y && fi.map_or(false, |i| l.name_starts[i] != t),
                    inname: fi.is_some() && !y, ambig });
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
/// position and passage metrics for predictions over `idx` (ambiguous positions are never in `idx`)
pub fn metrics(pos: &[Pos], idx: &[usize], pred: &[bool], train_tok: &BTreeSet<u16>, with_items: bool) -> Value {
    let mut c: BTreeMap<&str, [u64; 2]> = BTreeMap::new();
    let mut per: BTreeMap<usize, bool> = BTreeMap::new();
    let mut add = |k: &'static str, on: bool, ok: bool| {
        if on {
            let e = c.entry(k).or_insert([0, 0]);
            e[1] += 1;
            e[0] += ok as u64;
        }
    };
    for (&i, &p) in idx.iter().zip(pred) {
        let q = &pos[i];
        let e = per.entry(q.pi).or_insert(true);
        if p != q.y {
            *e = false;
        }
        add("recall", q.y, p);
        add("precision", p, q.y);
        add("nonfinal_name_bpe_false_positive", q.inname, p);
        add("first_written_opening_clause_recall", q.first_open, p);
        add("first_written_after_another_clause_recall", q.first_late, p);
        add("later_actor_recall", q.later, p);
        add("mid_clause_name_recall", q.mid, p);
        add("clause_opening_name_recall", q.y && !q.mid, p);
        add("multi_bpe_name_end_recall", q.multi, p);
        add("unseen_final_token_recall", q.y && !train_tok.contains(&q.tok), p);
    }
    let mut v = json!({"positions": idx.len()});
    for k in ["recall", "precision", "nonfinal_name_bpe_false_positive", "first_written_opening_clause_recall", "first_written_after_another_clause_recall",
        "later_actor_recall", "mid_clause_name_recall", "clause_opening_name_recall", "multi_bpe_name_end_recall", "unseen_final_token_recall"] {
        let e = c.get(k).cloned().unwrap_or([0, 0]);
        v[k] = bin(e[0], e[1]);
    }
    if with_items {
        v["passage_exact"] = bin(per.values().filter(|&&x| x).count() as u64, per.len() as u64);
    }
    v
}
fn lo(v: &Value) -> i64 {
    v["lo_bp"].as_i64().unwrap()
}
fn nn(v: &Value) -> u64 {
    v["n"].as_u64().unwrap()
}
pub const MIN_N: u64 = 100;
/// the registered rule for one family on one seed
pub fn family_pass(std_m: &Value, hold_m: &Value) -> Value {
    let a = lo(&std_m["recall"]) >= 9500 && lo(&std_m["precision"]) >= 9000 && std_m["nonfinal_name_bpe_false_positive"]["hi_bp"].as_i64().unwrap() <= 1000;
    let b = nn(&hold_m["mid_clause_name_recall"]) >= MIN_N && lo(&hold_m["mid_clause_name_recall"]) >= 9000 && lo(&hold_m["precision"]) >= 9000;
    let (f1, f2) = (&std_m["first_written_opening_clause_recall"], &std_m["first_written_after_another_clause_recall"]);
    let c = nn(f1) >= MIN_N && nn(f2) >= MIN_N && lo(f1) >= 9000 && lo(f2) >= 9000;
    let d = nn(&std_m["unseen_final_token_recall"]) >= MIN_N && lo(&std_m["unseen_final_token_recall"]) >= 8000;
    json!({"1_standard_recall_95_precision_90_inside_name_fp_10": a, "2_holdout_mid_clause_recall_90_precision_90": b,
           "3_first_written_recall_90_both_groups": c, "4_unseen_final_token_recall_80": d, "all": a && b && c && d})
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
struct Sets<'a> {
    tps: Vec<Passage<'a>>,
    tpos: Vec<Pos>,
    vps: Vec<Passage<'a>>,
    vpos: Vec<Pos>,
    all_t: Vec<usize>,
    all_v: Vec<usize>,
    keep_t: Vec<usize>,
    held_v: Vec<usize>,
    tok_all: BTreeSet<u16>,
    tok_keep: BTreeSet<u16>,
}
fn sets<'a>(train: &'a [Item], val: &'a [Item], cx: &Ctx) -> Sets<'a> {
    let (tps, tpos) = build(train, cx);
    let (vps, vpos) = build(val, cx);
    let all_t: Vec<usize> = (0..tpos.len()).filter(|&i| !tpos[i].ambig).collect();
    let all_v: Vec<usize> = (0..vpos.len()).filter(|&i| !vpos[i].ambig).collect();
    let keep_t: Vec<usize> = all_t.iter().cloned().filter(|&i| !tpos[i].held).collect();
    let held_v: Vec<usize> = all_v.iter().cloned().filter(|&i| vpos[i].held).collect();
    let toks = |ix: &[usize]| ix.iter().filter(|&&i| tpos[i].y).map(|&i| tpos[i].tok).collect::<BTreeSet<u16>>();
    let (tok_all, tok_keep) = (toks(&all_t), toks(&keep_t));
    Sets { tps, tpos, vps, vpos, all_t, all_v, keep_t, held_v, tok_all, tok_keep }
}
/// label-only census: sizes of every gated group and the stop-and-ask conditions. Reads no frame.
pub fn census(train: &[Item], val: &[Item]) -> Value {
    let cx = context(train, val);
    let s = sets(train, val, &cx);
    let cnt = |pos: &[Pos], ix: &[usize], f: &dyn Fn(&Pos) -> bool| ix.iter().filter(|&&i| f(&pos[i])).count();
    let raw_v: Vec<usize> = (0..s.vpos.len()).collect();
    let raw_t: Vec<usize> = (0..s.tpos.len()).collect();
    let g = json!({
        "holdout_mid_clause_name_ends": cnt(&s.vpos, &s.held_v, &|p| p.mid),
        "first_written_opening_clause": cnt(&s.vpos, &s.all_v, &|p| p.first_open),
        "first_written_after_another_clause": cnt(&s.vpos, &s.all_v, &|p| p.first_late),
        "unseen_final_token_name_ends": cnt(&s.vpos, &s.all_v, &|p| p.y && !s.tok_all.contains(&p.tok))});
    let small: Vec<String> = g.as_object().unwrap().iter().filter(|(_, v)| v.as_u64().unwrap() < MIN_N).map(|(k, _)| k.clone()).collect();
    let stop = cx.strata[1].1 < 2 || cx.strata[0].1 + cx.strata[1].1 < 4 || !small.is_empty();
    json!({"train": {"passages": s.tps.len(), "positions": s.tpos.len(), "name_ends": cnt(&s.tpos, &raw_t, &|p| p.y), "ambiguous_skipped": s.tpos.len() - s.all_t.len(),
                     "kept_for_holdout_fit": s.keep_t.len(), "name_end_token_ids": s.tok_all.len()},
           "val": {"passages": s.vps.len(), "positions": s.vpos.len(), "name_ends": cnt(&s.vpos, &raw_v, &|p| p.y),
                   "ambiguous_skipped": s.vpos.len() - s.all_v.len(), "ambiguous_name_ends": cnt(&s.vpos, &raw_v, &|p| p.ambig && p.y),
                   "passages_with_an_ambiguous_position": s.vps.iter().filter(|p| p.range.clone().any(|i| s.vpos[i].ambig)).count(),
                   "multi_bpe_name_ends": cnt(&s.vpos, &s.all_v, &|p| p.multi), "nonfinal_name_bpe": cnt(&s.vpos, &s.all_v, &|p| p.inname),
                   "positions_in_held_clauses": s.held_v.len()},
           "clause_signatures": {"name_opens_clause": {"total": cx.strata[0].0, "held": cx.strata[0].1}, "name_mid_clause": {"total": cx.strata[1].0, "held": cx.strata[1].1},
                                 "no_fact": {"total": cx.strata[2].0, "held": cx.strata[2].1}},
           "distinct_names": cx.full.len(), "gated_group_sizes_val": g, "groups_under_100": small, "stop_and_ask": stop})
}
pub fn run_seed(seed: u64, train: &[Item], val: &[Item], threads: usize) -> Value {
    let nm = norm(train);
    let cx = context(train, val);
    let s = sets(train, val, &cx);
    assert!(s.keep_t.iter().all(|&i| !s.tpos[i].held) && s.held_v.iter().all(|&i| s.vpos[i].held), "holdout split leaked");
    let (tps, tpos, vps, vpos) = (&s.tps, &s.tpos, &s.vps, &s.vpos);
    let ty: Vec<bool> = tpos.iter().map(|p| p.y).collect();
    let ysh = shuffled(tps, tpos, seed);
    let mut fams = serde_json::Map::new();
    for fam in FAMS {
        let m = fit(fam, &nm, tps, tpos, &s.all_t, &ty, seed);
        let std_m = metrics(vpos, &s.all_v, &predict_all(&m, fam, &nm, vps, vpos, &s.all_v, threads), &s.tok_all, true);
        let mh = fit(fam, &nm, tps, tpos, &s.keep_t, &ty, seed);
        let hold_m = metrics(vpos, &s.held_v, &predict_all(&mh, fam, &nm, vps, vpos, &s.held_v, threads), &s.tok_keep, false);
        let ms = fit(fam, &nm, tps, tpos, &s.all_t, &ysh, seed);
        let sh_m = metrics(vpos, &s.all_v, &predict_all(&ms, fam, &nm, vps, vpos, &s.all_v, threads), &s.tok_all, true);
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
        fams.insert(fam.name().into(), json!({"causal": fam.causal(), "standard": std_m, "clause_holdout": hold_m, "shuffled_label_fit_reported_only": sh_m,
            "question_segment": {"name_end_recall": bin(q_ok, q_n), "false_positives": q_fp, "positions": q_pos}, "pass": pass}));
    }
    // baselines that use no frame. Token identity: positive iff the token id was a name-end token in TRAIN.
    let tok_pred: Vec<bool> = s.all_v.iter().map(|&i| s.tok_all.contains(&vpos[i].tok)).collect();
    // Structure: positive iff the position opens a clause and its token never opened a no-fact clause in TRAIN.
    let openers: BTreeSet<u16> = s.all_t.iter().filter(|&&i| tpos[i].cs && tpos[i].filler).map(|&i| tpos[i].tok).collect();
    let st_pred = |ix: &[usize]| ix.iter().map(|&i| vpos[i].cs && !openers.contains(&vpos[i].tok)).collect::<Vec<bool>>();
    json!({"seed": seed, "c": nm.c,
        "baselines_no_frame": {"token_identity": metrics(vpos, &s.all_v, &tok_pred, &s.tok_all, true),
                               "clause_opening_structure": {"standard": metrics(vpos, &s.all_v, &st_pred(&s.all_v), &s.tok_all, true),
                                                            "clause_holdout": metrics(vpos, &s.held_v, &st_pred(&s.held_v), &s.tok_keep, false)}},
        "families": fams})
}
/// SEPARABLE iff one causal family passes every clause on both seeds
pub fn verdict(seeds: &[Value]) -> Value {
    let passing: Vec<&str> = FAMS.iter().filter(|f| f.causal()).map(|f| f.name()).filter(|n| seeds.iter().all(|s| s["families"][*n]["pass"]["all"] == true)).collect();
    json!({"separable": !passing.is_empty(), "passing_causal_families": passing})
}

#[cfg(test)]
pub mod synth {
    use super::*;
    use crate::data::{Lab, Obs};
    /// Planted passages. Fact clauses: [w, NAME.., w, VALUE, DOT] (name mid-clause, 6 wordings) or [NAME.., w, w, VALUE, DOT]
    /// (name opens, 6 wordings); filler clauses [w, w, DOT] (3 wordings). Names are one or two BPE; a name-end frame carries
    /// +6000 on dims 0..8 when `signal`; every frame carries a token code plus noise. Question = [w, NAME.., ?].
    pub fn set(seed: u64, n: usize, signal: bool) -> Vec<Item> {
        let mut r = Rng(splitmix(seed));
        let off = if seed % 2 == 0 { 100 } else { 0 };
        let mut out = Vec::new();
        for i in 0..n {
            let actors = 2 + r.below(3);
            let mut ids: Vec<u16> = vec![0, 55, 2728, 28];
            let (mut ne, mut ns, mut vs) = (vec![], vec![], vec![]);
            for a in 0..actors {
                if r.below(3) == 0 {
                    let j = r.below(3) as u16;
                    ids.extend([230 + j, 240 + j, 16]);
                }
                let kind = r.below(12) as u16;
                if kind < 6 {
                    ids.push(200 + kind);
                }
                ns.push(ids.len());
                if r.below(2) == 0 {
                    ids.push(700 + off + r.below(5) as u16);
                }
                ne.push(ids.len());
                ids.push(1000 + off + r.below(40) as u16);
                ids.push(250 + kind);
                if kind >= 6 {
                    ids.push(220 + kind);
                }
                vs.push(ids.len());
                ids.push(500 + ((i * 7 + a) % 50) as u16);
                ids.push(16);
            }
            let qstart = ids.len();
            let q: Vec<u16> = ids[ns[0]..=ne[0]].to_vec();
            ids.push(300);
            ids.extend(&q);
            let qne = ids.len() - 1;
            ids.extend([33, 1]);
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
                lab: Lab { real: true, order: 0, pair: format!("s{}-{}", seed, i), twin: String::new(), name_ends: ne, name_starts: ns, value_steps: vs, asked: Some(0), qname_end: Some(qne) },
            });
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn planted_signal_is_separable_and_frame_free_baselines_are_not() {
        let (tr, va) = (synth::set(1, 600, true), synth::set(2, 400, true));
        let c = census(&tr, &va);
        assert_eq!(c["stop_and_ask"], false, "{}", c);
        let seeds = [run_seed(1, &tr, &va, 4), run_seed(2, &tr, &va, 4)];
        let f = &seeds[0]["families"]["p1_single_frame_perceptron"];
        assert_eq!(f["pass"]["all"], true, "{}", f);
        assert!(f["shuffled_label_fit_reported_only"]["recall"]["point_bp"].as_u64().unwrap() < 5000);
        assert_eq!(verdict(&seeds)["separable"], true);
        // names are disjoint between the two synthetic sets, so the token baseline finds nothing
        assert_eq!(seeds[0]["baselines_no_frame"]["token_identity"]["recall"]["k"], 0);
        // the structure baseline cannot find a mid-clause name or the end of a two-BPE name
        let st = &seeds[0]["baselines_no_frame"]["clause_opening_structure"]["standard"];
        assert_eq!(st["mid_clause_name_recall"]["k"], 0);
        assert_eq!(st["multi_bpe_name_end_recall"]["k"], 0);
    }
    #[test]
    fn no_signal_is_not_separable() {
        let (tr, va) = (synth::set(1, 300, false), synth::set(2, 150, false));
        let v = verdict(&[run_seed(1, &tr, &va, 4), run_seed(2, &tr, &va, 4)]);
        assert_eq!(v["separable"], false, "{}", v);
    }
    #[test]
    fn holdout_is_stratified_disjoint_and_ignores_names_and_values() {
        let (tr, va) = (synth::set(3, 200, true), synth::set(4, 200, true));
        let cx = context(&tr, &va);
        assert_eq!(cx.strata, [(6, 2), (6, 2), (3, 1)], "six, six and three wordings per stratum whatever the names and values");
        let s = sets(&tr, &va, &cx);
        let sig_of = |ps: &[Passage], pos: &[Pos], ix: &[usize]| {
            let mut out = BTreeSet::new();
            for p in ps {
                for (r, h, _) in clause_sigs(p.it) {
                    if ix.iter().any(|&i| pos[i].pi == pos[p.range.start].pi && r.contains(&pos[i].t)) {
                        out.insert(h);
                    }
                }
            }
            out
        };
        let (kept, held) = (sig_of(&s.tps[..40], &s.tpos, &s.keep_t), sig_of(&s.vps[..40], &s.vpos, &s.held_v));
        assert!(!kept.is_empty() && !held.is_empty() && kept.is_disjoint(&held));
        assert_eq!(s.tpos.iter().filter(|p| p.y).count(), s.tps.iter().map(|p| p.it.lab.name_ends.len()).sum::<usize>());
        assert!(s.tpos.iter().all(|p| p.t >= PREFIX && p.t < s.tps[p.pi].it.obs.qstart));
        assert!(s.tpos.iter().any(|p| p.inname) && s.tpos.iter().any(|p| p.mid) && s.tpos.iter().any(|p| p.first_late) && s.tpos.iter().any(|p| p.filler));
    }
    #[test]
    fn ambiguous_name_prefixes_are_flagged_and_skipped() {
        let mut its = synth::set(5, 50, true);
        // make the one-BPE name 1007 also the first BPE of a two-BPE name in the first passage
        let it = &mut its[0];
        let (s0, e0) = (it.lab.name_starts[0], it.lab.name_ends[0]);
        for t in s0..=e0 {
            it.obs.ids[t] = 1007;
        }
        let single = its.iter().position(|i| (0..i.lab.name_ends.len()).any(|k| i.lab.name_starts[k] == i.lab.name_ends[k])).unwrap();
        let k = (0..its[single].lab.name_ends.len()).find(|&k| its[single].lab.name_starts[k] == its[single].lab.name_ends[k]).unwrap();
        let t = its[single].lab.name_ends[k];
        its[single].obs.ids[t] = 1007;
        let cx = context(&its, &its[..0]);
        let (_, pos) = build(&its, &cx);
        if e0 > s0 {
            assert!(pos.iter().any(|p| p.ambig && p.y) && pos.iter().any(|p| p.ambig && p.inname));
        }
    }
    #[test]
    fn verdict_needs_the_same_family_on_both_seeds() {
        let mk = |a: bool, b: bool| json!({"families": {
            "p1_single_frame_perceptron": {"pass": {"all": a}}, "p2_prev_and_current_perceptron": {"pass": {"all": b}},
            "p3_current_and_next_perceptron_lookahead": {"pass": {"all": true}}, "p4_l1_nearest_centroid": {"pass": {"all": false}}, "p5_l1_5nn": {"pass": {"all": false}}}});
        assert_eq!(verdict(&[mk(true, false), mk(false, true)])["separable"], false);
        assert_eq!(verdict(&[mk(true, false), mk(true, true)])["passing_causal_families"], json!(["p1_single_frame_perceptron"]));
    }
}
