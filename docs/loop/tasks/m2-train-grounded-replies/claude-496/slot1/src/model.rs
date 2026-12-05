//! Trained write gate and key selection over trunk frames. Integer only.
use crate::data::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Params {
    pub m_g: Vec<i8>,
    pub m_k: Vec<i8>,
    pub m_q: Vec<i8>,
    pub theta: i64,
    pub mu: Vec<i32>, // TRAIN mean frame (frozen)
    pub c: i32,       // clamp, TRAIN 99th percentile of |P - mu| (frozen)
    pub tau: i64,     // reject threshold (frozen from TRAIN)
}

pub fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = splitmix(self.0);
        self.0
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

pub fn masked(m: &[i8], x: &[i32; D], mu: &[i32], c: i32) -> [i32; D] {
    std::array::from_fn(|d| {
        let v = x[d] - mu[d];
        let v = match m[d] {
            1 => v,
            -1 => -v,
            _ => 0,
        };
        v.clamp(-c, c)
    })
}
pub fn gate_dot(m: &[i8], u: &[i32; D], mu: &[i32]) -> i64 {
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
pub fn l1(a: &[i32; D], b: &[i32; D]) -> i64 {
    (0..D).map(|d| (a[d] - b[d]).abs() as i64).sum()
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Full,
    GateOnly,  // trained gate, all-ones key masks
    NoGate,    // every candidate, trained key masks
}

pub struct Out {
    pub best: Option<usize>, // step
    pub dmin: i64,
    pub dgold: Option<i64>,
    pub drival: i64,
    pub n_cand: usize,
}

pub const CAP_MUL: i64 = 128;

/// Select among gated candidates by nearest key. `perm` (if any) permutes keys across the gated set.
pub fn run(p: &Params, it: &Item, mode: Mode, q_override: Option<&[i32; D]>, perm: Option<&mut Rng>) -> Out {
    let ones: Vec<i8> = vec![1; D];
    let (mk, mq): (&[i8], &[i8]) = if mode == Mode::GateOnly { (&ones, &ones) } else { (&p.m_k, &p.m_q) };
    let q = masked(mq, q_override.unwrap_or(&it.q), &p.mu, p.c);
    let mut idx: Vec<usize> = Vec::new();
    for i in 0..it.steps.len() {
        if mode == Mode::NoGate || gate_dot(&p.m_g, &it.u[i], &p.mu) >= p.theta {
            idx.push(i);
        }
    }
    let mut keys: Vec<[i32; D]> = idx.iter().map(|&i| masked(mk, &it.p[i], &p.mu, p.c)).collect();
    if let Some(r) = perm {
        for i in (1..keys.len()).rev() {
            let j = r.below(i + 1);
            keys.swap(i, j);
        }
    }
    let cap = CAP_MUL * p.c as i64;
    let mut best: Option<(i64, usize)> = None;
    let mut dgold = None;
    let mut drival = cap;
    for (k, &i) in idx.iter().enumerate() {
        let d = l1(&q, &keys[k]);
        let s = it.steps[i];
        if Some(s) == it.gold {
            dgold = Some(d);
        } else if d < drival {
            drival = d;
        }
        if best.map_or(true, |(bd, bs)| d < bd || (d == bd && s < bs)) {
            best = Some((d, s));
        }
    }
    Out { best: best.map(|b| b.1), dmin: best.map_or(cap, |b| b.0), dgold, drival, n_cand: idx.len() }
}

fn loss_items(p: &Params, items: &[&Item]) -> i64 {
    let cap = CAP_MUL * p.c as i64;
    let m = 2 * p.c as i64;
    let outs: Vec<Out> = items.iter().map(|it| run(p, it, Mode::Full, None, None)).collect();
    let mut g: Vec<i64> = items.iter().zip(&outs).filter(|(it, _)| it.real).map(|(_, o)| o.dgold.unwrap_or(cap)).collect();
    g.sort();
    let t = if g.is_empty() { cap } else { g[g.len() / 2] * 5 / 4 };
    let mut tot = 0i64;
    for (it, o) in items.iter().zip(&outs) {
        if it.real {
            let dg = o.dgold.unwrap_or(cap);
            tot += (dg - o.drival + m).max(0) + (dg - t + m).max(0);
        } else {
            tot += (t - o.dmin + m).max(0);
        }
    }
    tot
}

pub const NCAND: usize = 64 * 2 * 3 + 4;

enum Undo {
    G(usize, i8),
    K(usize, i8),
    Q(usize, i8),
    T(i64),
}
fn other(old: i8, k: usize) -> i8 {
    let r: Vec<i8> = [-1i8, 0, 1].iter().cloned().filter(|&v| v != old).collect();
    r[k]
}
fn apply(p: &mut Params, c: usize) -> Undo {
    let sc = (p.c as i64 / 8).max(1);
    if c < 128 {
        let o = p.m_g[c / 2];
        p.m_g[c / 2] = other(o, c % 2);
        Undo::G(c / 2, o)
    } else if c < 256 {
        let c = c - 128;
        let o = p.m_k[c / 2];
        p.m_k[c / 2] = other(o, c % 2);
        Undo::K(c / 2, o)
    } else if c < 384 {
        let c = c - 256;
        let o = p.m_q[c / 2];
        p.m_q[c / 2] = other(o, c % 2);
        Undo::Q(c / 2, o)
    } else {
        let o = p.theta;
        p.theta += [sc, -sc, 8 * sc, -8 * sc][c - 384];
        Undo::T(o)
    }
}
fn undo(p: &mut Params, u: Undo) {
    match u {
        Undo::G(i, o) => p.m_g[i] = o,
        Undo::K(i, o) => p.m_k[i] = o,
        Undo::Q(i, o) => p.m_q[i] = o,
        Undo::T(o) => p.theta = o,
    }
}

pub fn init(seed: u64, train: &[Item]) -> Params {
    // mu: integer floor mean over all TRAIN candidate frames (u); c: 99th percentile of |p - mu|
    let mut s = vec![0i64; D];
    let mut n = 0i64;
    for it in train {
        for u in &it.u {
            for d in 0..D {
                s[d] += u[d] as i64;
            }
            n += 1;
        }
    }
    let mu: Vec<i32> = (0..D).map(|d| floor_div(s[d], n.max(1)) as i32).collect();
    let empty = n == 0;
    let mut a: Vec<i32> = Vec::new();
    for it in train {
        for pp in &it.p {
            for d in 0..D {
                a.push((pp[d] - mu[d]).abs());
            }
        }
    }
    a.sort();
    let c = if empty { 1 } else { a[(a.len() * 99 / 100).min(a.len() - 1)].max(1) };
    let mut r = Rng(seed * 7919 + 13);
    let tern = |r: &mut Rng| (r.below(3) as i8) - 1;
    let m_g: Vec<i8> = (0..D).map(|_| tern(&mut r)).collect();
    let m_k: Vec<i8> = (0..D).map(|_| tern(&mut r)).collect();
    let m_q = m_k.clone(); // shared init, trained separately
    Params { m_g, m_k, m_q, theta: 0, mu, c, tau: 0 }
}

pub fn choose_tau(p: &Params, train: &[Item]) -> i64 {
    let rows: Vec<(bool, i64, bool)> = train
        .iter()
        .map(|it| {
            let o = run(p, it, Mode::Full, None, None);
            (o.best.is_some() && o.best == it.gold, o.dmin, it.real)
        })
        .collect();
    let step = (p.c as i64 / 4).max(1);
    let (mut bt, mut ba) = (0i64, -1i64);
    let mut t = 0;
    while t <= CAP_MUL * p.c as i64 {
        let a = rows.iter().filter(|r| if r.2 { r.0 && r.1 <= t } else { r.1 > t }).count() as i64;
        if a > ba {
            ba = a;
            bt = t;
        }
        t += step;
    }
    bt
}

pub fn train(seed: u64, train: &[Item], val: &[Item]) -> Params {
    let tr: Vec<&Item> = train.iter().filter(|i| !i.gold_missing).collect();
    let vl: Vec<&Item> = val.iter().filter(|i| !i.gold_missing).collect();
    let mut p = init(seed, train);
    let mut rng = Rng(seed * 1000 + 5);
    let mut best = p.clone();
    let mut best_val = loss_items(&p, &vl);
    let (mut stale, mut sweep) = (0usize, 0usize);
    let maxs: usize = std::env::var("SLOT1_MAXSWEEPS").ok().and_then(|v| v.parse().ok()).unwrap_or(4000);
    let patience: usize = std::env::var("SLOT1_PATIENCE").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
    let mbn: usize = std::env::var("SLOT1_MB").ok().and_then(|v| v.parse().ok()).unwrap_or(512);
    let ncand: usize = std::env::var("SLOT1_CANDS").ok().and_then(|v| v.parse().ok()).unwrap_or(NCAND);
    while sweep < maxs && stale < patience {
        let mb: Vec<&Item> = (0..mbn).map(|_| tr[rng.below(tr.len())]).collect();
        let base = loss_items(&p, &mb);
        let (mut bl, mut bc) = (base, None);
        for k in 0..ncand {
            let c = if ncand >= NCAND { k } else { rng.below(NCAND) };
            let u = apply(&mut p, c);
            let l = loss_items(&p, &mb);
            undo(&mut p, u);
            if l < bl {
                bl = l;
                bc = Some(c);
            }
        }
        if let Some(c) = bc {
            apply(&mut p, c);
        }
        let v = loss_items(&p, &vl);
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
    best.tau = choose_tau(&best, &tr.iter().map(|i| (*i).clone()).collect::<Vec<_>>());
    eprintln!("seed {} done: sweeps {} best_val {} tau {} c {}", seed, sweep, best_val, best.tau, best.c);
    best
}
