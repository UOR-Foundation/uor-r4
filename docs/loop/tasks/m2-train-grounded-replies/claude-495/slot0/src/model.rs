//! The model path: i32 add, subtract, compare, clamp, abs. Mask entries in {-1,0,1} select or negate.
use serde::{Deserialize, Serialize};

pub const NF: usize = 40; // function ids 0..40
pub const DOT: u16 = 0;
pub const WORKS: u16 = 1;
pub const AS: u16 = 2;
pub const LIVES: u16 = 3;
pub const IN: u16 = 4;
pub const WHERE: u16 = 5;
pub const DOES: u16 = 6;
pub const LIVE: u16 = 7;
pub const WHAT: u16 = 8;
pub const DO: u16 = 9;
pub const WORK: u16 = 10;
pub const QMARK: u16 = 11;
pub const FILL0: u16 = 12; // 12..40 filler
pub const NAME_BASE: u16 = 100;
pub const NAMES: u16 = 2048;
pub const JOB_BASE: u16 = 3000;
pub const HOME_BASE: u16 = 3500;
pub const VALS: u16 = 256;
pub const D: usize = 32;
pub const KSLOTS: usize = 16;
pub const CLAMP: i32 = 4;
pub const FAR: i32 = 1000;

#[derive(Serialize, Deserialize, Clone)]
pub struct Params {
    pub m_w: Vec<i8>,       // D
    pub m_q: Vec<i8>,       // D
    pub cue: Vec<Vec<i32>>, // NF x 8, block 3
    pub theta: i32,
}

pub fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

/// Precomputed host codebook (SplitMix is not in the model path): entries in [-3,3].
pub fn code(id: u16, dim: usize) -> i32 {
    (splitmix(((id as u64) << 8) | dim as u64) % 7) as i32 - 3
}

pub fn is_name(t: u16) -> bool {
    t >= NAME_BASE && t < NAME_BASE + NAMES
}
pub fn is_job(t: u16) -> bool {
    t >= JOB_BASE && t < JOB_BASE + VALS
}
pub fn is_home(t: u16) -> bool {
    t >= HOME_BASE && t < HOME_BASE + VALS
}

pub fn add_embed(p: &Params, t: u16, s: &mut [i32; D]) {
    if is_name(t) {
        for d in 0..16 {
            s[d] += code(t, d);
        }
    } else if is_job(t) || is_home(t) {
        for d in 0..8 {
            s[16 + d] += code(t, d);
        }
    } else if (t as usize) < NF {
        for d in 0..8 {
            s[24 + d] += p.cue[t as usize][d];
        }
    }
}

pub fn state(p: &Params, toks: &[u16]) -> [i32; D] {
    let mut s = [0i32; D];
    for &t in toks {
        add_embed(p, t, &mut s);
    }
    s
}

pub fn keyed(m: &[i8], s: &[i32; D]) -> [i32; D] {
    let mut k = [0i32; D];
    for d in 0..D {
        let v = match m[d] {
            1 => s[d],
            -1 => -s[d],
            _ => 0,
        };
        k[d] = v.clamp(-CLAMP, CLAMP);
    }
    k
}

pub fn l1(a: &[i32; D], b: &[i32; D]) -> i32 {
    let mut t = 0;
    for d in 0..D {
        t += (a[d] - b[d]).abs();
    }
    t
}

pub struct Slot {
    pub key: [i32; D],
    pub payload: [i32; 8],
    pub clause: usize,
}

pub struct Memory {
    pub slots: Vec<Option<Slot>>,
}

/// Split into clauses at DOT; the last (question) clause ends at QMARK. Returns (write clauses, question).
pub fn split(tokens: &[u16]) -> (Vec<&[u16]>, &[u16]) {
    let mut cl = Vec::new();
    let mut start = 0;
    for (i, &t) in tokens.iter().enumerate() {
        if t == DOT {
            cl.push(&tokens[start..i]);
            start = i + 1;
        }
    }
    (cl, &tokens[start..])
}

pub fn build(p: &Params, tokens: &[u16]) -> (Memory, [i32; D], bool) {
    let (cl, q) = split(tokens);
    let mut slots: Vec<Option<Slot>> = (0..KSLOTS).map(|_| None).collect();
    let mut n = 0usize;
    for (ci, c) in cl.iter().enumerate() {
        let s = state(p, c);
        let mut e = 0;
        for d in 16..24 {
            e += s[d].abs();
        }
        if e >= p.theta {
            let mut pl = [0i32; 8];
            pl.copy_from_slice(&s[16..24]);
            slots[n % KSLOTS] = Some(Slot { key: keyed(&p.m_w, &s), payload: pl, clause: ci });
            n += 1;
        }
    }
    let qs = state(p, q);
    // value codebook chosen by a fixed token rule (not learned, not a field)
    let home = q.iter().any(|&t| t == WHERE || t == LIVE);
    (Memory { slots }, keyed(&p.m_q, &qs), home)
}

pub struct Read {
    pub best: Option<usize>, // slot index
    pub dmin: i32,
    pub dsecond: i32,
}

pub fn read(mem: &Memory, q: &[i32; D]) -> Read {
    let mut best = None;
    let mut dmin = FAR;
    let mut dsecond = FAR;
    for (i, s) in mem.slots.iter().enumerate() {
        if let Some(s) = s {
            let d = l1(q, &s.key);
            if d < dmin {
                dsecond = dmin;
                dmin = d;
                best = Some(i);
            } else if d < dsecond {
                dsecond = d;
            }
        }
    }
    Read { best, dmin, dsecond }
}

/// Nearest codebook entry (L1, ties to lower id) to the payload within the HOME or JOB codebook.
pub fn decode(payload: &[i32; 8], home: bool) -> u16 {
    let base = if home { HOME_BASE } else { JOB_BASE };
    let mut best = base;
    let mut bd = i32::MAX;
    for v in 0..VALS {
        let id = base + v;
        let mut d = 0;
        for k in 0..8 {
            d += (payload[k] - code(id, k)).abs();
        }
        if d < bd {
            bd = d;
            best = id;
        }
    }
    best
}
