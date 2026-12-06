//! claude-530: claude-529's copy read inside the integer V4 decoder.
//!
//! At every step the decoder has the model's full next-token distribution (64 coarse masses
//! times 64 fine masses per cell, Q24 each, as the served head gives them). The read looks at
//! the tokens of the record so far, proposes one earlier token, and a counted constant `g / 512`
//! per bucket moves that share of the mass onto the proposal:
//!
//!   mass'(x) = ((512 - g) * mass(x) + g * [x == vote] * 2^48) / 512
//!
//! `score` writes the target masses of that mixed distribution over a token file, `chat` decodes
//! greedily from it, `fit` chooses the constants on stream records outside the scored set.
//!
//! The served path (keys, queries, dots, buckets, mix, choice) is integer. Floats appear in two
//! labelled places only: the reference keys of the census parity gate (`Keys::F`, the claude-529
//! arithmetic copied operation for operation) and the offline choice of the constants
//! (`fit_table`, the claude-529 search copied). No softmax, exponential or matrix product.

use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use uor_r4_integer::lawful_likelihood::bits_q12;
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4FastSession, ButterflyV4Model, ButterflyV4Prepared};
use uor_r4_native_vector::{clamp_act, scores_64_to_q24_probs, HIER_COARSE, HIER_FINE};

type R<T> = Result<T, String>;

const VOCAB: usize = 4096;
const WIN: usize = 4096;
const LCAP: usize = 32;
const Q48: u64 = 1 << 48;
const DEN: u64 = 512;
const NOVOTE: u16 = u16::MAX;
const BOS: u16 = 0;
const EOS: u16 = 1;
/// Integer rows are the trained rows times 2^16, rounded.
const ROW_ONE: f32 = 65536.0;
/// Every `SUM_EVERY`-th target has its whole mixed distribution summed.
const SUM_EVERY: usize = 64;

fn er<E: std::fmt::Debug>(e: E) -> String {
    format!("{e:?}")
}

fn grid() -> Vec<u64> {
    let mut g: Vec<u64> = (0..64).map(|x| x * 8).collect();
    g.extend([508, 510, 511]);
    g
}

// ---------------------------------------------------------------------------------------------
// arguments and files
// ---------------------------------------------------------------------------------------------

struct Args(HashMap<String, Vec<String>>);

impl Args {
    fn parse(argv: &[String]) -> R<Self> {
        let mut m: HashMap<String, Vec<String>> = HashMap::new();
        let mut i = 0;
        while i < argv.len() {
            let k = argv[i].strip_prefix("--").ok_or_else(|| format!("unexpected argument {}", argv[i]))?;
            let v = argv.get(i + 1).ok_or_else(|| format!("--{k} needs a value"))?;
            m.entry(k.to_string()).or_default().push(v.clone());
            i += 2;
        }
        Ok(Args(m))
    }
    fn get(&self, k: &str) -> R<&str> {
        self.opt(k).ok_or_else(|| format!("missing --{k}"))
    }
    fn opt(&self, k: &str) -> Option<&str> {
        self.0.get(k).and_then(|v| v.last()).map(|s| s.as_str())
    }
    fn num<T: std::str::FromStr>(&self, k: &str, default: T) -> R<T> {
        match self.opt(k) {
            Some(s) => s.parse().map_err(|_| format!("--{k}: bad number {s}")),
            None => Ok(default),
        }
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn read_file(path: &str) -> R<Vec<u8>> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn uort(bytes: &[u8], path: &str) -> R<Vec<u16>> {
    if bytes.len() < 64 || &bytes[..4] != b"UORT" {
        return Err(format!("{path}: no UORT header"));
    }
    let count = u64::from_le_bytes(bytes[8..16].try_into().unwrap()) as usize;
    if bytes.len() != 64 + 2 * count {
        return Err(format!("{path}: UORT payload length"));
    }
    Ok(bytes[64..].chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect())
}

/// The last `want` tokens of a UORT file (all of them if it is shorter), the offset of the first
/// one returned, and the file's token count.
fn read_uort_tail(path: &str, want: usize) -> R<(Vec<u16>, usize, usize)> {
    let mut f = std::fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
    let mut head = [0u8; 64];
    f.read_exact(&mut head).map_err(|e| format!("{path}: {e}"))?;
    if &head[..4] != b"UORT" {
        return Err(format!("{path}: no UORT header"));
    }
    let count = u64::from_le_bytes(head[8..16].try_into().unwrap()) as usize;
    let len = f.metadata().map_err(er)?.len() as usize;
    if len != 64 + 2 * count {
        return Err(format!("{path}: UORT payload length"));
    }
    let take = want.min(count);
    let first = count - take;
    f.seek(SeekFrom::Start(64 + 2 * first as u64)).map_err(er)?;
    let mut buf = vec![0u8; 2 * take];
    f.read_exact(&mut buf).map_err(|e| format!("{path}: {e}"))?;
    Ok((buf.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect(), first, count))
}

fn masses_bytes(masses: &[u64]) -> Vec<u8> {
    masses.iter().flat_map(|m| m.to_le_bytes()).collect()
}

/// Records: `[start, end)` with a BOS at `start`. Tokens before the first BOS are dropped.
fn records(tokens: &[u16]) -> Vec<(usize, usize)> {
    let starts: Vec<usize> = (0..tokens.len()).filter(|&j| tokens[j] == BOS).collect();
    (0..starts.len()).map(|i| (starts[i], starts.get(i + 1).copied().unwrap_or(tokens.len()))).collect()
}

fn par_map<T: Send>(n: usize, threads: usize, label: &str, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    let slots: Vec<Mutex<Option<T>>> = (0..n).map(|_| Mutex::new(None)).collect();
    let started = std::time::Instant::now();
    std::thread::scope(|s| {
        for _ in 0..threads.max(1).min(n.max(1)) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                let r = f(i);
                *slots[i].lock().unwrap() = Some(r);
                let d = done.fetch_add(1, Ordering::Relaxed) + 1;
                if d % 200 == 0 {
                    eprintln!("{label} {d}/{n} {} s", started.elapsed().as_secs());
                }
            });
        }
    });
    slots.into_iter().map(|m| m.into_inner().unwrap().expect("slot filled")).collect()
}

// ---------------------------------------------------------------------------------------------
// the dot read: rows, keys, queries
// ---------------------------------------------------------------------------------------------

/// The claude-529 read file. Key rows: offsets 0..=w (offset 0 is the candidate token itself,
/// offset o the token o before it). Query rows: offsets 1..=w (the token o before the target).
struct ReadF {
    d: usize,
    w: usize,
    k: Vec<f32>,
    q: Vec<f32>,
}

impl ReadF {
    fn from_bytes(b: &[u8]) -> R<Self> {
        if b.len() < 12 || &b[..4] != b"C529" {
            return Err("not a claude-529 read file".into());
        }
        let d = u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
        let w = u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
        let v: Vec<f32> = b[12..].chunks_exact(4).map(|p| f32::from_le_bytes(p.try_into().unwrap())).collect();
        let nk = (w + 1) * VOCAB * d;
        if v.len() != nk + w * VOCAB * d {
            return Err("read file size".into());
        }
        Ok(ReadF { d, w, k: v[..nk].to_vec(), q: v[nk..].to_vec() })
    }
    fn kr(&self, o: usize, tok: u16) -> &[f32] {
        let at = (o * VOCAB + tok as usize) * self.d;
        &self.k[at..at + self.d]
    }
    fn qr(&self, o: usize, tok: u16) -> &[f32] {
        let at = ((o - 1) * VOCAB + tok as usize) * self.d;
        &self.q[at..at + self.d]
    }
}

/// The served form of the same rows: integers, rows times 2^16.
struct ReadI {
    d: usize,
    w: usize,
    k: Vec<i32>,
    q: Vec<i32>,
}

impl ReadI {
    fn from_float(r: &ReadF) -> Self {
        let cv = |v: &[f32]| v.iter().map(|&x| (x * ROW_ONE).round() as i32).collect();
        ReadI { d: r.d, w: r.w, k: cv(&r.k), q: cv(&r.q) }
    }
    fn kr(&self, o: usize, tok: u16) -> &[i32] {
        let at = (o * VOCAB + tok as usize) * self.d;
        &self.k[at..at + self.d]
    }
    fn qr(&self, o: usize, tok: u16) -> &[i32] {
        let at = ((o - 1) * VOCAB + tok as usize) * self.d;
        &self.q[at..at + self.d]
    }
}

fn isqrt(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    let mut x = 1u128 << (128 - n.leading_zeros()).div_ceil(2);
    loop {
        let y = (x + n / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

/// Integer unit vector at scale 127: round(127 * a / |a|), half away from zero.
fn unit_i8(acc: &[i64], out: &mut [i8]) {
    let n2: u128 = acc.iter().map(|&x| (i128::from(x) * i128::from(x)) as u128).sum();
    let n = isqrt(n2);
    if n == 0 {
        out.fill(0);
        return;
    }
    for (o, &x) in out.iter_mut().zip(acc) {
        let q = ((254 * u128::from(x.unsigned_abs()) + n) / (2 * n)).min(127) as i8;
        *o = if x < 0 { -q } else { q };
    }
}

fn normalise(v: &mut [f32]) -> f32 {
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if n > 0.0 {
        for x in v.iter_mut() {
            *x /= n;
        }
    }
    n
}

fn quantise(v: &[f32], out: &mut [i8]) {
    for (o, x) in out.iter_mut().zip(v) {
        *o = (x * 127.0).round().clamp(-127.0, 127.0) as i8;
    }
}

fn dot_i8(a: &[i8], b: &[i8]) -> i32 {
    a.iter().zip(b).map(|(&x, &y)| i32::from(x) * i32::from(y)).sum()
}

/// `I` is the decoder's read. `F` is the claude-529 float arithmetic, kept for the parity gate.
enum Keys<'a> {
    I(&'a ReadI),
    F(&'a ReadF),
}

struct Scratch {
    f: Vec<f32>,
    a: Vec<i64>,
}

impl Keys<'_> {
    fn d(&self) -> usize {
        match self {
            Keys::I(r) => r.d,
            Keys::F(r) => r.d,
        }
    }
    fn scratch(&self) -> Scratch {
        Scratch { f: vec![0.0; self.d()], a: vec![0; self.d()] }
    }
    /// 8-bit key of candidate `j` (`rec[j]` is the token it proposes; reads `rec[..=j]`).
    fn key(&self, rec: &[u16], j: usize, sc: &mut Scratch, out: &mut [i8]) {
        match self {
            Keys::F(r) => {
                sc.f.copy_from_slice(r.kr(0, rec[j]));
                for o in 1..=r.w.min(j) {
                    for (a, b) in sc.f.iter_mut().zip(r.kr(o, rec[j - o]).iter()) {
                        *a += *b;
                    }
                }
                normalise(&mut sc.f);
                quantise(&sc.f, out);
            }
            Keys::I(r) => {
                for (a, &b) in sc.a.iter_mut().zip(r.kr(0, rec[j])) {
                    *a = i64::from(b);
                }
                for o in 1..=r.w.min(j) {
                    for (a, &b) in sc.a.iter_mut().zip(r.kr(o, rec[j - o])) {
                        *a += i64::from(b);
                    }
                }
                unit_i8(&sc.a, out);
            }
        }
    }
    /// 8-bit query of target `t` (reads `rec[..t]` only).
    fn query(&self, rec: &[u16], t: usize, sc: &mut Scratch, out: &mut [i8]) {
        match self {
            Keys::F(r) => {
                sc.f.fill(0.0);
                for o in 1..=r.w.min(t) {
                    for (a, b) in sc.f.iter_mut().zip(r.qr(o, rec[t - o]).iter()) {
                        *a += *b;
                    }
                }
                normalise(&mut sc.f);
                quantise(&sc.f, out);
            }
            Keys::I(r) => {
                sc.a.fill(0);
                for o in 1..=r.w.min(t) {
                    for (a, &b) in sc.a.iter_mut().zip(r.qr(o, rec[t - o])) {
                        *a += i64::from(b);
                    }
                }
                unit_i8(&sc.a, out);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// votes (claude-529 `record_feats` at window 4096, one target at a time)
// ---------------------------------------------------------------------------------------------

/// What the read says about one target, from the tokens before it only.
/// E: longest exact suffix match (`el` tokens, capped; candidate `ec`; distance bin `eb`).
/// D: the token with the highest key score (`dc`, score `ds`, lead over the next token `dm`).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Vote {
    el: u8,
    eb: u8,
    ec: u16,
    dc: u16,
    ds: i32,
    dm: i32,
}

struct Best {
    best: Vec<i32>,
    touched: Vec<u16>,
}

impl Best {
    fn new() -> Self {
        Best { best: vec![i32::MIN; VOCAB], touched: Vec::new() }
    }
}

/// Longest common suffix of `rec[..t]` and `rec[..j]`, capped.
fn suffix_len(rec: &[u16], t: usize, j: usize) -> usize {
    let cap = LCAP.min(t).min(j);
    let mut l = 0;
    while l < cap && rec[t - 1 - l] == rec[j - 1 - l] {
        l += 1;
    }
    l
}

/// The vote for position `t` of `rec` (`t >= 1`). `keys` holds the 8-bit keys of positions
/// `0..t` at least; nothing at or after `t` is read.
fn vote_at(rec: &[u16], t: usize, keys: &[i8], d: usize, qi: &[i8], b: &mut Best) -> Vote {
    let (mut bl, mut bc, mut bd) = (0usize, NOVOTE, 0usize);
    let maxd = WIN.min(t - 1);
    for dist in 1..=maxd {
        let j = t - dist;
        let c = rec[j];
        let l = suffix_len(rec, t, j);
        if l > bl {
            (bl, bc, bd) = (l, c, dist);
        }
        let s = dot_i8(qi, &keys[j * d..(j + 1) * d]);
        if b.best[c as usize] == i32::MIN {
            b.touched.push(c);
        }
        if s > b.best[c as usize] {
            b.best[c as usize] = s;
        }
    }
    let (mut s1, mut c1, mut s2) = (i32::MIN, NOVOTE, i32::MIN);
    for &c in &b.touched {
        let s = b.best[c as usize];
        if s > s1 {
            (s2, s1, c1) = (s1, s, c);
        } else if s > s2 {
            s2 = s;
        }
    }
    for &c in &b.touched {
        b.best[c as usize] = i32::MIN;
    }
    b.touched.clear();
    Vote {
        el: bl as u8,
        eb: if bd <= 64 {
            0
        } else if bd <= 512 {
            1
        } else {
            2
        },
        ec: bc,
        dc: c1,
        ds: s1,
        dm: if c1 == NOVOTE {
            0
        } else if s2 == i32::MIN {
            i32::MAX
        } else {
            s1 - s2
        },
    }
}

fn all_keys(keys: &Keys, rec: &[u16]) -> Vec<i8> {
    let d = keys.d();
    let mut sc = keys.scratch();
    let mut out = vec![0i8; rec.len() * d];
    for j in 1..rec.len() {
        keys.key(rec, j, &mut sc, &mut out[j * d..(j + 1) * d]);
    }
    out
}

/// Votes of targets `1..rec.len()` of one record.
fn record_votes(keys: &Keys, rec: &[u16]) -> Vec<Vote> {
    let d = keys.d();
    let k8 = all_keys(keys, rec);
    let mut sc = keys.scratch();
    let mut qi = vec![0i8; d];
    let mut b = Best::new();
    (1..rec.len())
        .map(|t| {
            keys.query(rec, t, &mut sc, &mut qi);
            vote_at(rec, t, &k8, d, &qi, &mut b)
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// buckets and constants
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Arm {
    /// The trained integer-dot read alone.
    D,
    /// Per bucket the better of the exact-match vote and the dot vote.
    ED,
}

impl Arm {
    fn name(self) -> &'static str {
        match self {
            Arm::D => "D",
            Arm::ED => "ED",
        }
    }
    fn buckets(self) -> usize {
        match self {
            Arm::D => 65,
            Arm::ED => 10 * 4 * 4 * 2,
        }
    }
    /// Which votes a bucket may use: 0 = E, 1 = D.
    fn votes(self) -> &'static [usize] {
        match self {
            Arm::D => &[1],
            Arm::ED => &[0, 1],
        }
    }
}

fn lbin(l: u8) -> usize {
    match l {
        0..=4 => l as usize,
        5..=6 => 5,
        7..=8 => 6,
        9..=12 => 7,
        13..=16 => 8,
        _ => 9,
    }
}

fn edges(values: &mut [i32], bins: usize) -> Vec<i32> {
    values.sort_unstable();
    if values.is_empty() {
        return vec![0; bins - 1];
    }
    (1..bins).map(|b| values[(values.len() * b / bins).min(values.len() - 1)]).collect()
}

fn bin_of(e: &[i32], v: i32) -> usize {
    e.partition_point(|&x| x <= v)
}

fn vote_token(v: &Vote, which: usize) -> u16 {
    if which == 0 {
        if v.el > 0 {
            v.ec
        } else {
            NOVOTE
        }
    } else {
        v.dc
    }
}

/// One arm's constants: bucket edges, and per bucket which vote is used and its weight `g/512`.
#[derive(Clone, Debug, PartialEq)]
struct Table {
    arm: Arm,
    se: Vec<i32>,
    me: Vec<i32>,
    vote: Vec<u8>,
    g: Vec<u16>,
    n: Vec<u64>,
    hits: Vec<u64>,
}

impl Table {
    fn bucket(&self, v: &Vote) -> usize {
        let has_d = v.dc != NOVOTE;
        let (sb, mb) = if has_d { (bin_of(&self.se, v.ds), bin_of(&self.me, v.dm)) } else { (0, 0) };
        match self.arm {
            Arm::D => {
                if has_d {
                    sb * 8 + mb
                } else {
                    64
                }
            }
            Arm::ED => {
                let agree = usize::from(has_d && v.el > 0 && v.ec == v.dc);
                ((lbin(v.el) * 4 + sb) * 4 + mb) * 2 + agree
            }
        }
    }
    /// The proposed token and its weight for one vote, as claude-529 applied them.
    fn pick(&self, v: &Vote) -> (u16, u16) {
        let k = self.bucket(v);
        (vote_token(v, self.vote[k] as usize), self.g[k])
    }
    /// The decoder's form: where the read proposes nothing the weight is zero, so the model's
    /// distribution is left whole (claude-529's formula took the weight off it all the same).
    fn pick_served(&self, v: &Vote) -> (u16, u16) {
        match self.pick(v) {
            (NOVOTE, _) => (NOVOTE, 0),
            p => p,
        }
    }
    fn json(&self) -> serde_json::Value {
        serde_json::json!({"arm": self.arm.name(), "score_edges": self.se, "lead_edges": self.me,
            "vote": self.vote, "weight_512": self.g, "targets": self.n, "vote_right": self.hits})
    }
    fn from_json(arm: Arm, v: &serde_json::Value) -> R<Self> {
        fn list<T: TryFrom<i64>>(v: &serde_json::Value, k: &str) -> R<Vec<T>> {
            v[k].as_array()
                .ok_or_else(|| format!("weights: no {k}"))?
                .iter()
                .map(|x| x.as_i64().and_then(|x| T::try_from(x).ok()).ok_or_else(|| format!("weights: bad {k}")))
                .collect()
        }
        let t = Table {
            arm,
            se: list(v, "score_edges")?,
            me: list(v, "lead_edges")?,
            vote: list(v, "vote")?,
            g: list(v, "weight_512")?,
            n: list::<i64>(v, "targets")?.into_iter().map(|x| x as u64).collect(),
            hits: list::<i64>(v, "vote_right")?.into_iter().map(|x| x as u64).collect(),
        };
        let bins = if arm == Arm::ED { 4 } else { 8 };
        if v["arm"].as_str() != Some(arm.name())
            || t.se.len() != bins - 1
            || t.me.len() != bins - 1
            || t.vote.len() != arm.buckets()
            || t.g.len() != arm.buckets()
            || t.g.iter().any(|&g| u64::from(g) >= DEN)
            || t.vote.iter().any(|&x| !arm.votes().contains(&(x as usize)))
        {
            return Err(format!("weights: table {} malformed", arm.name()));
        }
        Ok(t)
    }
}

fn mix_mass(m: u64, g: u64, hit: bool) -> u64 {
    let v = (u128::from(DEN - g) * u128::from(m) + if hit { u128::from(g) * u128::from(Q48) } else { 0 }) / u128::from(DEN);
    (v as u64).clamp(1, Q48)
}

/// The claude-529 choice of constants, copied: bucket edges from every 16th selected target,
/// then per bucket the vote and weight with the fewest total bits over the selected targets.
/// Offline, in floats; it yields integers and nothing of it runs in the decoder.
fn fit_table(arm: Arm, votes: &[Vote], y: &[u16], masses: &[u64], sel: &dyn Fn(usize) -> bool) -> Table {
    let bins = if arm == Arm::ED { 4 } else { 8 };
    let (mut s, mut m) = (Vec::new(), Vec::new());
    for i in (0..y.len()).step_by(16) {
        if sel(i) && votes[i].dc != NOVOTE {
            s.push(votes[i].ds);
            m.push(votes[i].dm);
        }
    }
    let nb = arm.buckets();
    let mut t = Table { arm, se: edges(&mut s, bins), me: edges(&mut m, bins), vote: vec![0; nb], g: vec![0; nb], n: vec![0; nb], hits: vec![0; nb] };
    let gr = grid();
    let mut miss = vec![[0usize; 2]; nb];
    let mut hit = vec![[0usize; 2]; nb];
    let mut gain = vec![vec![0f64; gr.len() * 2]; nb];
    for i in 0..y.len() {
        if !sel(i) {
            continue;
        }
        let k = t.bucket(&votes[i]);
        t.n[k] += 1;
        let p = masses[i] as f64 / Q48 as f64;
        for &v in arm.votes() {
            if vote_token(&votes[i], v) == y[i] {
                hit[k][v] += 1;
                for (gi, &g) in gr.iter().enumerate() {
                    let l = g as f64 / DEN as f64;
                    gain[k][v * gr.len() + gi] -= (((1.0 - l) * p + l) / p).log2();
                }
            } else {
                miss[k][v] += 1;
            }
        }
    }
    for k in 0..nb {
        let v0 = arm.votes()[0];
        let (mut bv, mut bg, mut bh) = (v0, 0u64, hit[k][v0]);
        let mut best_bits = 0f64;
        for &v in arm.votes() {
            for (gi, &g) in gr.iter().enumerate() {
                let l = g as f64 / DEN as f64;
                let bits = gain[k][v * gr.len() + gi] - (miss[k][v] as f64) * (1.0 - l).log2();
                if bits < best_bits - 1e-9 {
                    best_bits = bits;
                    (bv, bg, bh) = (v, g, hit[k][v]);
                }
            }
        }
        t.vote[k] = bv as u8;
        t.g[k] = bg as u16;
        t.hits[k] = bh as u64;
    }
    t
}

/// The claude-529 two-fold mix: constants fitted on the records of one parity, applied to the
/// records of the other. `rec[i]` is the record index of target `i`.
fn two_fold(arm: Arm, votes: &[Vote], y: &[u16], rec: &[u32], masses: &[u64]) -> Vec<u64> {
    let mut out = masses.to_vec();
    for fold in 0..2u32 {
        let t = fit_table(arm, votes, y, masses, &|i| rec[i] % 2 == fold);
        for i in 0..y.len() {
            if rec[i] % 2 != fold {
                let (tok, g) = t.pick(&votes[i]);
                out[i] = mix_mass(masses[i], u64::from(g), tok == y[i]);
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// the model's distribution (claude-500 `score_record` at shift 0, kept whole)
// ---------------------------------------------------------------------------------------------

struct Head<'a> {
    model: &'a ButterflyV4Model,
    prep: &'a ButterflyV4Prepared,
    shift: u32,
}

impl<'a> Head<'a> {
    fn new(model: &'a ButterflyV4Model, prep: &'a ButterflyV4Prepared) -> Self {
        Head { model, prep, shift: ButterflyV4Model::head_dot_shift(model.cfg.dim) }
    }
    fn slot(&self, token: u16) -> usize {
        usize::from(self.model.vocab_perm[usize::from(token)])
    }
}

/// The served head dot (`ButterflyV4Model::head_dot_q15`); the integer sum is exact.
#[inline(always)]
fn head_dot(h: &[i32], row: &[i16], shift: u32) -> i32 {
    let mut acc = 0i64;
    for (&hv, &wv) in h.iter().zip(row) {
        acc += i64::from(hv) * i64::from(wv);
    }
    let half = 1i64 << (shift - 1);
    clamp_act(((acc + half) >> shift) as i32)
}

/// The full next-token distribution after a step: mass(slot) = p_c[cell] * p_f[cell][fine].
struct Dist {
    p_c: [u32; HIER_COARSE],
    p_f: Vec<[u32; HIER_FINE]>,
}

impl Dist {
    fn new() -> Self {
        Dist { p_c: [0; HIER_COARSE], p_f: vec![[0; HIER_FINE]; HIER_COARSE] }
    }
    fn mass(&self, slot: usize) -> u64 {
        u64::from(self.p_c[slot / HIER_FINE]) * u64::from(self.p_f[slot / HIER_FINE][slot % HIER_FINE])
    }
    fn fill(&mut self, h: &Head, sess: &ButterflyV4FastSession) -> R<()> {
        if h.prep.last_copy_votes(sess).is_some() {
            return Err("this unit covers models without a built-in copy head".into());
        }
        let dim = h.model.cfg.dim;
        let hc = sess.last_hidden_coarse_q15();
        let hf = sess.last_hidden_fine_q15();
        let mut cs = [0i32; HIER_COARSE];
        for (c, s) in cs.iter_mut().enumerate() {
            *s = head_dot(hc, &h.model.coarse_centroids[c * dim..(c + 1) * dim], h.shift);
        }
        self.p_c = scores_64_to_q24_probs(&cs, h.model.cfg.loss_kind);
        for c in 0..HIER_COARSE {
            let mut fs = [0i32; HIER_FINE];
            for (f, s) in fs.iter_mut().enumerate() {
                let slot = c * HIER_FINE + f;
                *s = head_dot(hf, &h.model.readout_emb[slot * dim..(slot + 1) * dim], h.shift);
            }
            self.p_f[c] = scores_64_to_q24_probs(&fs, h.model.cfg.loss_kind);
        }
        Ok(())
    }
}

/// The decoder's choice. It keeps the model's served token unless the read proposes another
/// admissible token whose mixed mass is larger than the served token's mixed mass. With weight
/// zero this is the stock decoder exactly.
fn decide(h: &Head, dist: &Dist, served: u16, vote: u16, g: u16) -> u16 {
    if g == 0 || vote == NOVOTE || vote == BOS || usize::from(vote) >= h.model.cfg.vocab || vote == served {
        return served;
    }
    let mv = mix_mass(dist.mass(h.slot(vote)), u64::from(g), true);
    let ms = mix_mass(dist.mass(h.slot(served)), u64::from(g), false);
    if mv > ms {
        vote
    } else {
        served
    }
}

#[derive(Default)]
struct RecScore {
    base: Vec<u64>,
    mix: [Vec<u64>; 2],
    summed: u64,
    sum_bad: [u64; 2],
    stock_top1: u64,
    arm_top1: [u64; 2],
    arm_copies: [u64; 2],
}

/// One record `[BOS, t1, .., tn]` from a fresh session. `picks[a][i]` is arm `a`'s proposal and
/// weight for target `i`; `first` is the global index of the record's first target.
fn score_record(h: &Head, rec: &[u16], picks: Option<[&[(u16, u16)]; 2]>, first: usize) -> R<RecScore> {
    let mut sess = h.prep.new_session();
    let mut dist = Dist::new();
    let mut out = RecScore::default();
    for i in 0..rec.len() - 1 {
        let served = h.prep.step_greedy(rec[i], &mut sess).map_err(er)?;
        let y = rec[i + 1];
        dist.fill(h, &sess)?;
        // The served mass (`target_q48_mass_with_votes`) is raised to 1 where the product is 0.
        let base = dist.mass(h.slot(y)).max(1);
        if base > Q48 {
            return Err(format!("target {}: model mass {base} above 2^48", first + i));
        }
        out.base.push(base);
        out.stock_top1 += u64::from(served == y);
        let Some(p) = picks else { continue };
        for a in 0..2 {
            let (tok, g) = p[a][i];
            out.mix[a].push(mix_mass(base, u64::from(g), tok == y));
            let emitted = decide(h, &dist, served, tok, g);
            out.arm_top1[a] += u64::from(emitted == y);
            out.arm_copies[a] += u64::from(emitted != served);
            if (first + i) % SUM_EVERY == 0 {
                let vslot = if tok == NOVOTE || usize::from(tok) >= VOCAB { usize::MAX } else { h.slot(tok) };
                let total: u128 = (0..VOCAB).map(|s| u128::from(mix_mass(dist.mass(s), u64::from(g), s == vslot))).sum();
                let off = total.abs_diff(u128::from(Q48));
                out.sum_bad[a] += u64::from(off > VOCAB as u128);
            }
        }
        if (first + i) % SUM_EVERY == 0 {
            out.summed += 1;
        }
    }
    Ok(out)
}

fn load_model(path: &str) -> R<(ButterflyV4Model, String)> {
    let bytes = read_file(path)?;
    let sha = sha256_hex(&bytes);
    Ok((ButterflyV4Model::from_bytes(&bytes).map_err(er)?, sha))
}

fn load_read(path: &str) -> R<(ReadF, String)> {
    let bytes = read_file(path)?;
    let sha = sha256_hex(&bytes);
    Ok((ReadF::from_bytes(&bytes).map_err(|e| format!("{path}: {e}"))?, sha))
}

fn load_tables(path: &str) -> R<([Table; 2], String)> {
    let bytes = read_file(path)?;
    let v: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| format!("{path}: {e}"))?;
    Ok(([Table::from_json(Arm::D, &v["tables"]["D"])?, Table::from_json(Arm::ED, &v["tables"]["ED"])?], sha256_hex(&bytes)))
}

fn bits_sum(masses: &[u64]) -> R<u128> {
    let mut s = 0u128;
    for &m in masses {
        s += u128::from(bits_q12(m).map_err(er)?);
    }
    Ok(s)
}

// ---------------------------------------------------------------------------------------------
// fit: constants from stream records outside the scored set
// ---------------------------------------------------------------------------------------------

const WINDOW: usize = 64;

fn window_hash(w: &[u16]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &t in w {
        h = (h ^ u64::from(t)).wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Hashes of every 64-token window that lies inside one record's tokens after its BOS.
fn window_set(tokens: &[u16], recs: &[(usize, usize)]) -> HashSet<u64> {
    let mut set = HashSet::new();
    for &(s, e) in recs {
        if e - s > WINDOW {
            for w in tokens[s + 1..e].windows(WINDOW) {
                set.insert(window_hash(w));
            }
        } else {
            // A record too short for a window is entered whole.
            set.insert(window_hash(&tokens[s..e]));
        }
    }
    set
}

fn shares_window(rec: &[u16], set: &HashSet<u64>) -> bool {
    if rec.len() > WINDOW {
        rec[1..].windows(WINDOW).any(|w| set.contains(&window_hash(w)))
    } else {
        set.contains(&window_hash(rec))
    }
}

/// The last `want` complete records of the tail that share no 64-token window with the scored
/// set, newest first, with the count skipped for sharing one.
fn clean_tail_records(tail: &[u16], avoid: &HashSet<u64>, want: usize) -> (Vec<(usize, usize)>, usize) {
    let recs = records(tail);
    let mut out = Vec::new();
    let mut skipped = 0;
    for &(s, e) in recs.iter().rev() {
        if out.len() == want {
            break;
        }
        if e - s < 2 {
            continue;
        }
        if shares_window(&tail[s..e], avoid) {
            skipped += 1;
        } else {
            out.push((s, e));
        }
    }
    (out, skipped)
}

fn cmd_fit(a: &Args) -> R<()> {
    let threads: usize = a.num("threads", 8)?;
    let want: usize = a.num("records", 1000)?;
    let after: usize = a.num("after-token", 300_000_000)?;
    let (model, model_sha) = load_model(a.get("model")?)?;
    let prep = ButterflyV4Prepared::from_model(&model).map_err(er)?;
    let h = Head::new(&model, &prep);
    let (rf, read_sha) = load_read(a.get("read")?)?;
    let ri = ReadI::from_float(&rf);
    let dev_bytes = read_file(a.get("dev")?)?;
    let dev = uort(&dev_bytes, a.get("dev")?)?;
    let avoid = window_set(&dev, &records(&dev));
    let (tail, first, total) = read_uort_tail(a.get("stream")?, a.num("tail-tokens", 48_000_000)?)?;
    let (recs, skipped) = clean_tail_records(&tail, &avoid, want);
    if recs.len() < want {
        return Err(format!("only {} clean records in the tail, {want} wanted", recs.len()));
    }
    let lowest = first + recs.iter().map(|r| r.0).min().unwrap();
    if lowest < after {
        return Err(format!("fit records reach back to stream token {lowest}, before --after-token {after}"));
    }
    let keys = Keys::I(&ri);
    let votes_per = par_map(recs.len(), threads, "fit votes", |i| record_votes(&keys, &tail[recs[i].0..recs[i].1]));
    let scores = par_map(recs.len(), threads, "fit model", |i| score_record(&h, &tail[recs[i].0..recs[i].1], None, 0));
    let (mut votes, mut y, mut masses) = (Vec::new(), Vec::new(), Vec::new());
    for (i, (v, s)) in votes_per.into_iter().zip(scores).enumerate() {
        votes.extend(v);
        y.extend_from_slice(&tail[recs[i].0 + 1..recs[i].1]);
        masses.extend(s?.base);
    }
    let all = |_: usize| true;
    let tables = [fit_table(Arm::D, &votes, &y, &masses, &all), fit_table(Arm::ED, &votes, &y, &masses, &all)];
    let mut fitted = serde_json::Map::new();
    for t in &tables {
        let mixed: Vec<u64> = (0..y.len())
            .map(|i| {
                let (tok, g) = t.pick_served(&votes[i]);
                mix_mass(masses[i], u64::from(g), tok == y[i])
            })
            .collect();
        fitted.insert(t.arm.name().into(), bits_sum(&mixed)?.to_string().into());
    }
    let out = serde_json::json!({
        "unit": "claude-530", "kind": "weights", "window": WIN, "keys": "integer",
        "model_sha256": model_sha, "read_sha256": read_sha,
        "avoid_sha256": sha256_hex(&dev_bytes), "stream": a.get("stream")?, "stream_tokens": total,
        "lowest_fit_token": lowest, "records": recs.len(), "targets": y.len(),
        "records_skipped_for_a_shared_64_token_window": skipped,
        "bits_q12_on_fit_records": {"model": bits_sum(&masses)?.to_string(), "mixed": fitted},
        "tables": {"D": tables[0].json(), "ED": tables[1].json()},
    });
    let text = serde_json::to_string(&out).map_err(er)? + "\n";
    std::fs::write(a.get("out")?, &text).map_err(er)?;
    println!("{}", serde_json::json!({"weights": a.get("out")?, "sha256": sha256_hex(text.as_bytes()), "records": recs.len(),
        "targets": y.len(), "skipped": skipped, "lowest_fit_token": lowest, "bits_q12": out["bits_q12_on_fit_records"]}));
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// score: the mixed distribution's target masses over a token file
// ---------------------------------------------------------------------------------------------

fn cmd_score(a: &Args) -> R<()> {
    let threads: usize = a.num("threads", 8)?;
    let limit: usize = a.num("limit-records", usize::MAX)?;
    let out_dir = a.get("out-dir")?.to_string();
    std::fs::create_dir_all(&out_dir).map_err(er)?;
    let (model, model_sha) = load_model(a.get("model")?)?;
    let prep = ButterflyV4Prepared::from_model(&model).map_err(er)?;
    let h = Head::new(&model, &prep);
    let (rf, read_sha) = load_read(a.get("read")?)?;
    let ri = ReadI::from_float(&rf);
    let (tables, weights_sha) = load_tables(a.get("weights")?)?;
    let dev_bytes = read_file(a.get("dev")?)?;
    let dev = uort(&dev_bytes, a.get("dev")?)?;
    let mut recs = records(&dev);
    recs.truncate(limit);
    let rec_of = |i: usize| &dev[recs[i].0..recs[i].1];
    let mut firsts = vec![0usize; recs.len()];
    for i in 1..recs.len() {
        firsts[i] = firsts[i - 1] + (recs[i - 1].1 - recs[i - 1].0 - 1);
    }
    let keys = Keys::I(&ri);
    let votes: Vec<Vec<Vote>> = par_map(recs.len(), threads, "votes", |i| record_votes(&keys, rec_of(i)));
    let picks: Vec<[Vec<(u16, u16)>; 2]> =
        votes.iter().map(|v| [v.iter().map(|x| tables[0].pick_served(x)).collect(), v.iter().map(|x| tables[1].pick_served(x)).collect()]).collect();
    let scores = par_map(recs.len(), threads, "model", |i| score_record(&h, rec_of(i), Some([&picks[i][0], &picks[i][1]]), firsts[i]));
    let mut base = Vec::new();
    let mut mix: [Vec<u64>; 2] = [Vec::new(), Vec::new()];
    let mut tot = RecScore::default();
    for s in scores {
        let s = s?;
        base.extend(s.base);
        tot.summed += s.summed;
        tot.stock_top1 += s.stock_top1;
        for a in 0..2 {
            mix[a].extend_from_slice(&s.mix[a]);
            tot.sum_bad[a] += s.sum_bad[a];
            tot.arm_top1[a] += s.arm_top1[a];
            tot.arm_copies[a] += s.arm_copies[a];
        }
    }
    let n = base.len();
    let mut tapes = serde_json::Map::new();
    let mut put = |name: &str, m: &[u64]| -> R<()> {
        let b = masses_bytes(m);
        std::fs::write(format!("{out_dir}/{name}.u64"), &b).map_err(er)?;
        tapes.insert(name.into(), serde_json::json!({"sha256": sha256_hex(&b), "bits_q12": bits_sum(m)?.to_string()}));
        Ok(())
    };
    put("model", &base)?;
    put("model+D", &mix[0])?;
    put("model+ED", &mix[1])?;
    if a.opt("census") == Some("1") {
        // Parity reference: claude-529's own arithmetic (float keys, constants fitted two-fold on
        // this same token file) applied to the masses this decoder computed.
        let fkeys = Keys::F(&rf);
        let fv: Vec<Vote> = par_map(recs.len(), threads, "census votes", |i| record_votes(&fkeys, rec_of(i))).into_iter().flatten().collect();
        let y: Vec<u16> = (0..recs.len()).flat_map(|i| rec_of(i)[1..].to_vec()).collect();
        let rec: Vec<u32> = (0..recs.len()).flat_map(|i| vec![i as u32; recs[i].1 - recs[i].0 - 1]).collect();
        let iv: Vec<Vote> = votes.iter().flatten().copied().collect();
        let differ = fv.iter().zip(&iv).filter(|(x, y)| x.dc != y.dc).count();
        put("census+D", &two_fold(Arm::D, &fv, &y, &rec, &base))?;
        put("census+ED", &two_fold(Arm::ED, &fv, &y, &rec, &base))?;
        tapes.insert("integer_and_float_keys_disagree_on_dot_vote".into(), differ.into());
    }
    let summary = serde_json::json!({
        "unit": "claude-530", "kind": "score", "records": recs.len(), "targets": n, "window": WIN,
        "model_sha256": model_sha, "read_sha256": read_sha, "weights_sha256": weights_sha, "tokens_sha256": sha256_hex(&dev_bytes),
        "tapes": tapes,
        "distribution_check": {"targets_summed": tot.summed, "every": SUM_EVERY,
            "sums_off_by_more_than_4096_of_2pow48": {"D": tot.sum_bad[0], "ED": tot.sum_bad[1]}},
        "greedy_next_token_right": {"model": tot.stock_top1, "D": tot.arm_top1[0], "ED": tot.arm_top1[1]},
        "decoder_emits_the_vote": {"D": tot.arm_copies[0], "ED": tot.arm_copies[1]},
    });
    let text = serde_json::to_string_pretty(&summary).map_err(er)? + "\n";
    std::fs::write(format!("{out_dir}/score.json"), &text).map_err(er)?;
    print!("{text}");
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// chat: greedy replies from the mixed distribution
// ---------------------------------------------------------------------------------------------

struct Reply {
    ids: Vec<u16>,
    stop: &'static str,
    /// For each emitted token (the end token included): 0 = the model's served token,
    /// 1 = the exact-match vote, 2 = the dot vote.
    source: Vec<u8>,
}

/// Greedy reply to `prefix`, the loop of `uor-chat --butterfly-v4`. With `table` none it is the
/// stock decoder.
fn reply(h: &Head, keys: &Keys, table: Option<&Table>, prefix: &[u16], cap: usize) -> R<Reply> {
    let d = keys.d();
    let mut ctx = prefix.to_vec();
    let mut k8 = all_keys(keys, &ctx);
    let mut sc = keys.scratch();
    let mut qi = vec![0i8; d];
    let mut best = Best::new();
    let mut dist = Dist::new();
    let mut sess = h.prep.new_session();
    let mut served = BOS;
    for &id in prefix {
        served = h.prep.step_greedy(id, &mut sess).map_err(er)?;
    }
    let mut out = Reply { ids: Vec::new(), stop: "cap", source: Vec::new() };
    for _ in 0..cap {
        let mut next = served;
        let mut src = 0u8;
        if let Some(t) = table {
            dist.fill(h, &sess)?;
            keys.query(&ctx, ctx.len(), &mut sc, &mut qi);
            let v = vote_at(&ctx, ctx.len(), &k8, d, &qi, &mut best);
            let k = t.bucket(&v);
            next = decide(h, &dist, served, vote_token(&v, t.vote[k] as usize), t.g[k]);
            if next != served {
                src = 1 + t.vote[k];
            }
        }
        out.source.push(src);
        match next {
            EOS => {
                out.stop = "eos";
                return Ok(out);
            }
            BOS => {
                out.stop = "invalid_bos";
                return Ok(out);
            }
            id => out.ids.push(id),
        }
        ctx.push(next);
        k8.resize(ctx.len() * d, 0);
        let j = ctx.len() - 1;
        keys.key(&ctx, j, &mut sc, &mut k8[j * d..(j + 1) * d]);
        served = h.prep.step_greedy(next, &mut sess).map_err(er)?;
    }
    Ok(out)
}

fn cmd_chat(a: &Args) -> R<()> {
    let cap: usize = a.num("cap", 48)?;
    let (model, model_sha) = load_model(a.get("model")?)?;
    let prep = ButterflyV4Prepared::from_model(&model).map_err(er)?;
    let h = Head::new(&model, &prep);
    let (rf, read_sha) = load_read(a.get("read")?)?;
    let ri = ReadI::from_float(&rf);
    let (tables, weights_sha) = load_tables(a.get("weights")?)?;
    let tok_bytes = read_file(a.get("tokenizer")?)?;
    let tokenizer = uor_r4_tokenizer::ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).ok_or("not a byte-level BPE tokenizer")?;
    let conv = String::from_utf8(read_file(a.get("conversations")?)?).map_err(er)?;
    let want: Vec<&str> = a.get("ids")?.split(',').collect();
    let keys = Keys::I(&ri);
    let mut text = format!(
        "claude-530 replies. model sha256 {model_sha}; read sha256 {read_sha}; weights sha256 {weights_sha}; tokenizer sha256 {}; {cap}-token cap, greedy.\n\
         Arms: model = the stock decoder; D = model with the dot read; ED = model with the exact-match and dot reads.\n\
         [..] marks tokens the decoder took from the read.\n",
        sha256_hex(&tok_bytes)
    );
    let mut trace = Vec::new();
    for id in want {
        let line = conv
            .lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(l).map_err(er))
            .collect::<R<Vec<_>>>()?
            .into_iter()
            .find(|v| v["id"].as_str() == Some(id))
            .ok_or_else(|| format!("no conversation {id}"))?;
        let prefix: Vec<u16> = line["prefix"]
            .as_array()
            .ok_or("conversation without prefix ids")?
            .iter()
            .map(|x| x.as_u64().and_then(|x| u16::try_from(x).ok()).ok_or("bad prefix id".to_string()))
            .collect::<R<_>>()?;
        if prefix.first() != Some(&BOS) || prefix.iter().any(|&t| usize::from(t) >= model.cfg.vocab) {
            return Err(format!("{id}: prefix does not start with BOS or leaves the vocabulary"));
        }
        text += &format!("=== {id}\nPROMPT (messages): {}\n", line["messages"]);
        // Gate P3b: with every weight forced to zero the read path (votes, buckets, choice) runs
        // and must give the stock reply token for token.
        let stock = reply(&h, &keys, None, &prefix, cap)?;
        for t in &tables {
            let mut zero = t.clone();
            zero.g.iter_mut().for_each(|g| *g = 0);
            let r = reply(&h, &keys, Some(&zero), &prefix, cap)?;
            if r.ids != stock.ids || r.stop != stock.stop {
                return Err(format!("{id}: gate P3b failed, arm {} at weight zero differs from the stock reply", t.arm.name()));
            }
        }
        text += "P3b: both arms at weight zero give the stock reply.\n";
        for (name, table) in [("model", None), ("D", Some(&tables[0])), ("ED", Some(&tables[1]))] {
            let r = reply(&h, &keys, table, &prefix, cap)?;
            let plain = String::from_utf8_lossy(&tokenizer.decode_bytes(&r.ids.iter().map(|&t| u32::from(t)).collect::<Vec<_>>())).into_owned();
            let mut marked = String::new();
            for (i, &t) in r.ids.iter().enumerate() {
                let piece = String::from_utf8_lossy(&tokenizer.decode_bytes(&[u32::from(t)])).into_owned();
                if r.source[i] != 0 {
                    marked += &format!("[{piece}]");
                } else {
                    marked += &piece;
                }
            }
            let copied = r.source.iter().filter(|&&s| s != 0).count();
            text += &format!("ARM {name}: stop={} tokens={} taken_from_read={copied}\nREPLY:\n{plain}\n<<END>>\n", r.stop, r.ids.len());
            if copied > 0 {
                text += &format!("MARKED:\n{marked}\n<<END>>\n");
            }
            trace.push(serde_json::json!({"id": id, "arm": name, "stop": r.stop, "ids": r.ids, "source": r.source, "reply": plain}));
        }
    }
    std::fs::write(a.get("out")?, &text).map_err(er)?;
    if let Some(p) = a.opt("trace") {
        let lines: Vec<String> = trace.iter().map(|t| t.to_string()).collect();
        std::fs::write(p, lines.join("\n") + "\n").map_err(er)?;
    }
    print!("{text}");
    Ok(())
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let run = || -> R<()> {
        let a = Args::parse(argv.get(2..).unwrap_or(&[]))?;
        match argv.get(1).map(|s| s.as_str()) {
            Some("fit") => cmd_fit(&a),
            Some("score") => cmd_score(&a),
            Some("chat") => cmd_chat(&a),
            Some("recall") => recall::cmd_recall(&a),
            Some("prompt-rows") => prompt_rows::cmd_prompt_rows(&a),
            _ => Err("usage: claude530-decoder fit|score|chat|recall|prompt-rows --flag value ...".into()),
        }
    };
    if let Err(e) = run() {
        eprintln!("claude530-decoder: {e}");
        std::process::exit(1);
    }
}

mod prompt_rows;
mod recall;
#[cfg(test)]
mod tests;
