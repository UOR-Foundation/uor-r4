//! Counterfactual-move integer trainer (discrete-learning style). No floats.
use crate::gen::*;
use crate::model::*;
use crate::{params_hash, Frozen};

pub fn init(seed: u64) -> Params {
    let mut r = Rng(seed.wrapping_mul(7919) + 11);
    let tern = |r: &mut Rng| (r.below(3) as i8) - 1;
    let m_w = (0..D).map(|_| tern(&mut r)).collect();
    let m_q = (0..D).map(|_| tern(&mut r)).collect();
    let cue = (0..NF).map(|_| (0..8).map(|_| r.below(5) as i32 - 2).collect()).collect();
    Params { m_w, m_q, cue, theta: 4 }
}

pub fn mix(i: usize) -> (u8, u8) {
    // 6/8 real (alternating order), 1/8 nosrc a, 1/8 nosrc b
    match i % 8 {
        0..=5 => (0, (i & 1) as u8),
        6 => (1, 0),
        _ => (2, 0),
    }
}

pub fn dists(p: &Params, e: &Election) -> (Vec<(usize, i32)>, Memory) {
    let (mem, q, _) = build(p, &e.tokens);
    let mut v = Vec::new();
    for (i, s) in mem.slots.iter().enumerate() {
        if let Some(s) = s {
            v.push((s.clause, l1(&q, &s.key)));
            let _ = i;
        }
    }
    (v, mem)
}

fn elect_loss(p: &Params, e: &Election) -> i32 {
    let (d, _) = dists(p, e);
    let cap = 200;
    if e.kind == 0 {
        let g = e.gold_clause.unwrap();
        let dg = d.iter().find(|x| x.0 == g).map(|x| x.1.min(cap)).unwrap_or(cap);
        let dr = d.iter().filter(|x| x.0 != g).map(|x| x.1.min(cap)).min().unwrap_or(cap);
        (dg - dr + 8).max(0) + (dg - 32).max(0)
    } else {
        let dm = d.iter().map(|x| x.1.min(cap)).min().unwrap_or(cap);
        (40 - dm + 8).max(0)
    }
}

pub fn total_loss(p: &Params, es: &[Election]) -> i64 {
    es.iter().map(|e| elect_loss(p, e) as i64).sum()
}

pub const NCAND: usize = 64 + 64 + NF * 8 * 4 + 4;

/// Apply candidate `c` in place; returns an undo closure's data.
fn apply(p: &mut Params, c: usize) -> Undo {
    if c < 64 {
        let (d, k) = (c / 2, c % 2);
        let old = p.m_w[d];
        p.m_w[d] = other(old, k);
        Undo::W(d, old)
    } else if c < 128 {
        let c = c - 64;
        let (d, k) = (c / 2, c % 2);
        let old = p.m_q[d];
        p.m_q[d] = other(old, k);
        Undo::Q(d, old)
    } else if c < 128 + NF * 32 {
        let c = c - 128;
        let (id, rest) = (c / 32, c % 32);
        let (d, m) = (rest / 4, rest % 4);
        let old = p.cue[id][d];
        let delta = [1, -1, 4, -4][m];
        p.cue[id][d] = (old + delta).clamp(-8, 8);
        Undo::Cue(id, d, old)
    } else {
        let m = c - 128 - NF * 32;
        let old = p.theta;
        p.theta = (old + [1, -1, 8, -8][m]).max(0);
        Undo::Theta(old)
    }
}

fn other(old: i8, k: usize) -> i8 {
    let all = [-1i8, 0, 1];
    let rest: Vec<i8> = all.iter().cloned().filter(|&v| v != old).collect();
    rest[k]
}

enum Undo {
    W(usize, i8),
    Q(usize, i8),
    Cue(usize, usize, i32),
    Theta(i32),
}

fn undo(p: &mut Params, u: Undo) {
    match u {
        Undo::W(d, o) => p.m_w[d] = o,
        Undo::Q(d, o) => p.m_q[d] = o,
        Undo::Cue(i, d, o) => p.cue[i][d] = o,
        Undo::Theta(o) => p.theta = o,
    }
}

fn stream(seed_tag: u64, n: usize, start: usize) -> Vec<Election> {
    let mut r = Rng(seed_tag);
    (start..start + n)
        .map(|i| {
            let (k, o) = mix(i);
            gen_a(&mut r, Split::Train, k, o)
        })
        .collect()
}

/// tau chosen from TRAIN only: maximise accuracy over gold (selected slot correct and dmin <= tau)
/// and no-source (dmin > tau); ties to the smaller tau.
pub fn choose_tau(p: &Params, seed: u64) -> i32 {
    let es = stream(seed * 1000 + 3, 2000, 0);
    let rows: Vec<(bool, i32, u8)> = es
        .iter()
        .map(|e| {
            let (d, _) = dists(p, e);
            let best = d.iter().min_by_key(|x| (x.1, x.0)).cloned();
            let (sel_ok, dm) = match best {
                Some((c, dm)) => (e.gold_clause == Some(c), dm),
                None => (false, FAR),
            };
            (sel_ok, dm, e.kind)
        })
        .collect();
    let mut best_t = 0;
    let mut best_a = -1i32;
    for t in 0..=160 {
        let a = rows.iter().filter(|r| if r.2 == 0 { r.0 && r.1 <= t } else { r.1 > t }).count() as i32;
        if a > best_a {
            best_a = a;
            best_t = t;
        }
    }
    best_t
}

pub fn train(seed: u64) -> Frozen {
    let mut p = init(seed);
    let val = stream(seed * 1000 + 2, 512, 0);
    let mut rng = Rng(seed * 1000 + 5);
    let mut best = p.clone();
    let mut best_val = total_loss(&p, &val);
    let mut stale = 0;
    let mut sweep = 0usize;
    let maxs: usize = std::env::var("SLOT0_MAXSWEEPS").ok().and_then(|v| v.parse().ok()).unwrap_or(3000);
    while sweep < maxs && stale < 60 {
        let mb = stream(seed * 1000 + 100 + sweep as u64, 256, 0);
        let base = total_loss(&p, &mb);
        let mut bl = base;
        let mut bc = None;
        for _ in 0..96 {
            let c = rng.below(NCAND);
            let u = apply(&mut p, c);
            let l = total_loss(&p, &mb);
            undo(&mut p, u);
            if l < bl {
                bl = l;
                bc = Some(c);
            }
        }
        if let Some(c) = bc {
            apply(&mut p, c);
        }
        let v = total_loss(&p, &val);
        if v < best_val {
            best_val = v;
            best = p.clone();
            stale = 0;
        } else {
            stale += 1;
        }
        sweep += 1;
        if sweep % 100 == 0 {
            eprintln!("seed {} sweep {} base {} val {} best_val {} stale {}", seed, sweep, base, v, best_val, stale);
        }
    }
    let tau = choose_tau(&best, seed);
    eprintln!("seed {} done: sweeps {} best_val {} tau {}", seed, sweep, best_val, tau);
    let h = params_hash(&best);
    Frozen { seed, params: best, tau, params_sha256: h }
}
