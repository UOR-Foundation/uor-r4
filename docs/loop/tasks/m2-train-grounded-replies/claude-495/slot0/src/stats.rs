//! Scoring, baselines, controls. Integer Wilson bounds (basis points). No floats.
use crate::gen::*;
use crate::model::*;
use crate::train::{choose_tau, init};
use crate::Frozen;
use serde_json::{json, Value};

fn isqrt(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// Wilson 95% bounds in basis points (1e-4) for k of n.
pub fn wilson(k: u64, n: u64) -> (i64, i64) {
    if n == 0 {
        return (0, 10000);
    }
    let (k, n) = (k as u128, n as u128);
    let z2: u128 = 38416; // 3.8416 * 1e4
    let v = z2 + 4 * k * (n - k) * 10000 / n; // scale 1e4
    let s = isqrt(v * 10000); // sqrt(v/1e4) scaled 1e4
    let zs = 19600 * s; // 1e8 scale
    let mid = (2 * k * 10000 + z2) * 10000; // 1e8 scale
    let den = 2 * (n * 10000 + z2); // 1e4 scale
    let lo = if mid > zs { (mid - zs) / den } else { 0 };
    let hi = ((mid + zs) / den).min(10000);
    (lo as i64, hi as i64)
}

fn bin(k: u64, n: u64) -> Value {
    let (lo, hi) = wilson(k, n);
    json!({"k": k, "n": n, "point_bp": if n > 0 { k * 10000 / n } else { 0 }, "lo_bp": lo, "hi_bp": hi})
}

/// Selected clause (None = reject) for the model.
fn select(p: &Params, tau: i32, e: &Election) -> (Option<usize>, Option<u16>, i32, usize) {
    let (mem, q, home) = build(p, &e.tokens);
    let nw = mem.slots.iter().flatten().count();
    let r = read(&mem, &q);
    match r.best {
        Some(i) if r.dmin <= tau => {
            let s = mem.slots[i].as_ref().unwrap();
            (Some(s.clause), Some(decode(&s.payload, home)), r.dsecond - r.dmin, nw)
        }
        _ => (None, None, 0, nw),
    }
}

struct Tally {
    real: (u64, u64),
    ord: [(u64, u64); 2],
    ans: (u64, u64),
    nsa: (u64, u64),
    nsb: (u64, u64),
    chance_bp: u64,
}

fn tally<F: Fn(&Election) -> (Option<usize>, Option<u16>, usize)>(es: &[Election], f: F) -> Tally {
    let mut t = Tally { real: (0, 0), ord: [(0, 0); 2], ans: (0, 0), nsa: (0, 0), nsb: (0, 0), chance_bp: 0 };
    let mut ch = 0u64;
    for e in es {
        let (c, a, nw) = f(e);
        match e.kind {
            0 => {
                let ok = c.is_some() && c == e.gold_clause;
                t.real.1 += 1;
                t.real.0 += ok as u64;
                let o = (e.order & 1) as usize;
                t.ord[o].1 += 1;
                t.ord[o].0 += ok as u64;
                t.ans.1 += 1;
                t.ans.0 += (a.is_some() && a == e.answer) as u64;
                ch += 10000 / nw.max(1) as u64;
            }
            1 => {
                t.nsa.1 += 1;
                t.nsa.0 += c.is_none() as u64;
            }
            _ => {
                t.nsb.1 += 1;
                t.nsb.0 += c.is_none() as u64;
            }
        }
    }
    t.chance_bp = if t.real.1 > 0 { ch / t.real.1 } else { 0 };
    t
}

fn tj(t: &Tally) -> Value {
    json!({
        "selection_real": bin(t.real.0, t.real.1),
        "selection_order0": bin(t.ord[0].0, t.ord[0].1),
        "selection_order1": bin(t.ord[1].0, t.ord[1].1),
        "answer_real": bin(t.ans.0, t.ans.1),
        "nosource_a_selects_nothing": bin(t.nsa.0, t.nsa.1),
        "nosource_b_selects_nothing": bin(t.nsb.0, t.nsb.1),
        "chance_selection_bp": t.chance_bp,
    })
}

pub fn report_a(fr: &Frozen) -> Value {
    let mut r = Rng(fr.seed * 1000 + 4);
    let mut es = Vec::new();
    for i in 0..400 {
        es.push(gen_a(&mut r, Split::Heldout, 0, (i & 1) as u8));
    }
    for i in 0..200 {
        es.push(gen_a(&mut r, Split::Heldout, 1 + (i & 1) as u8, 0));
    }
    report(fr, &es, "A-heldout")
}

pub fn report(fr: &Frozen, es: &[Election], panel: &str) -> Value {
    let p = &fr.params;
    let tau = fr.tau;
    let model = tally(es, |e| {
        let (c, a, _, nw) = select(p, tau, e);
        (c, a, nw)
    });
    // G1: untrained model at init, tau chosen from TRAIN the same way
    let p0 = init(fr.seed);
    let t0 = choose_tau(&p0, fr.seed);
    let g1 = tally(es, |e| {
        let (c, a, _, nw) = select(&p0, t0, e);
        (c, a, nw)
    });
    // G2: role-blind name-only lookup (mask on name blocks only), tau from TRAIN
    let mut pn = p.clone();
    pn.m_w = (0..D).map(|d| if d < 16 { 1 } else { 0 }).collect();
    pn.m_q = pn.m_w.clone();
    let tn = choose_tau(&pn, fr.seed);
    let g2 = tally(es, |e| {
        let (c, a, _, nw) = select(&pn, tn, e);
        (c, a, nw)
    });
    // hand lookup: all-ones masks on blocks 0,1,3 with the trained cues
    let mut ph = p.clone();
    ph.m_w = (0..D).map(|d| if (16..24).contains(&d) { 0 } else { 1 }).collect();
    ph.m_q = ph.m_w.clone();
    let th = choose_tau(&ph, fr.seed);
    let hand = tally(es, |e| {
        let (c, a, _, nw) = select(&ph, th, e);
        (c, a, nw)
    });
    // shuffled-key: rotate stored keys across written slots, payloads stay
    let shuf = tally(es, |e| {
        let (mut mem, q, home) = build(p, &e.tokens);
        let idx: Vec<usize> = (0..KSLOTS).filter(|&i| mem.slots[i].is_some()).collect();
        let nw = idx.len();
        if nw > 1 {
            let keys: Vec<[i32; D]> = idx.iter().map(|&i| mem.slots[i].as_ref().unwrap().key).collect();
            for (j, &i) in idx.iter().enumerate() {
                mem.slots[i].as_mut().unwrap().key = keys[(j + 1) % nw];
            }
        }
        let r = read(&mem, &q);
        match r.best {
            Some(i) if r.dmin <= tau => {
                let s = mem.slots[i].as_ref().unwrap();
                (Some(s.clause), Some(decode(&s.payload, home)), nw)
            }
            _ => (None, None, nw),
        }
    });
    // exchanged-answer: swap gold payload with a same-role, different-value rival
    let (mut ex_n, mut ex_ok) = (0u64, 0u64);
    for e in es.iter().filter(|e| e.kind == 0) {
        let (mut mem, q, home) = build(p, &e.tokens);
        let r = read(&mem, &q);
        let (Some(gi), g) = (r.best, e.gold_clause.unwrap()) else { continue };
        if r.dmin > tau || mem.slots[gi].as_ref().unwrap().clause != g {
            continue;
        }
        let gv = e.clauses[g].as_ref().unwrap().value;
        let rival = (0..KSLOTS).find(|&i| {
            i != gi
                && mem.slots[i].as_ref().map_or(false, |s| {
                    e.clauses[s.clause].as_ref().map_or(false, |f| f.home == e.asked_home && f.value != gv)
                })
        });
        let Some(ri) = rival else { continue };
        let rv = e.clauses[mem.slots[ri].as_ref().unwrap().clause].as_ref().unwrap().value;
        let (pg, pr) = (mem.slots[gi].as_ref().unwrap().payload, mem.slots[ri].as_ref().unwrap().payload);
        mem.slots[gi].as_mut().unwrap().payload = pr;
        mem.slots[ri].as_mut().unwrap().payload = pg;
        let r2 = read(&mem, &q);
        ex_n += 1;
        if r2.best == Some(gi) && decode(&mem.slots[gi].as_ref().unwrap().payload, home) == rv {
            ex_ok += 1;
        }
    }
    // reference baselines with fields (hash, oracle ceiling)
    let (mut hash_ok, mut hash_ns_ok, mut hash_ns_n, mut real_n) = (0u64, 0u64, 0u64, 0u64);
    let mut or_ok = 0u64;
    for e in es {
        let mut table: Vec<Option<u16>> = vec![None; KSLOTS];
        for f in e.clauses.iter().flatten() {
            let s = (splitmix(((f.name as u64) << 1) | f.home as u64) % KSLOTS as u64) as usize;
            table[s] = Some(f.value);
        }
        let s = (splitmix(((e.asked_name as u64) << 1) | e.asked_home as u64) % KSLOTS as u64) as usize;
        if e.kind == 0 {
            real_n += 1;
            hash_ok += (table[s] == e.answer) as u64;
            or_ok += e.clauses.iter().flatten().any(|f| f.name == e.asked_name && f.home == e.asked_home && Some(f.value) == e.answer) as u64;
        } else {
            hash_ns_n += 1;
            hash_ns_ok += table[s].is_none() as u64;
        }
    }
    // count table over (name, role) from TRAIN: fresh identities are unseen
    let mut seen = std::collections::HashSet::new();
    let mut r = Rng(fr.seed * 1000 + 9);
    for i in 0..4000 {
        let e = gen_a(&mut r, Split::Train, 0, (i & 1) as u8);
        for f in e.clauses.iter().flatten() {
            seen.insert((f.name, f.home));
        }
    }
    let ct = es.iter().filter(|e| e.kind == 0 && seen.contains(&(e.asked_name, e.asked_home))).count() as u64;
    json!({
        "panel": panel, "seed": fr.seed, "tau": tau, "params_sha256": fr.params_sha256,
        "n_real": real_n,
        "model": tj(&model),
        "G1_untrained_init": tj(&g1),
        "G2_name_only_lookup": tj(&g2),
        "hand_lookup_trained_cues": tj(&hand),
        "shuffled_key_control": tj(&shuf),
        "exchanged_answer_flip": bin(ex_ok, ex_n),
        "hash_baseline_fields": {"real": bin(hash_ok, real_n), "nosource_selects_nothing": bin(hash_ns_ok, hash_ns_n)},
        "oracle_ceiling_fields": bin(or_ok, real_n),
        "count_table_real_asked_pairs_seen_in_train": ct,
    })
}
