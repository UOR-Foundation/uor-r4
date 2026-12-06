//! claude-529: a copy read on text, measured in bits against count tables. Census instrument.
//!
//! For every DEV-tune target the read elects one earlier token of the same record and proposes
//! it as the next token. Two reads: E, the longest exact suffix match (an instrument reference,
//! computed address), and D, a trained dot read (keys and queries are sums of per-offset token
//! rows, scored as an integer dot of 8-bit vectors). A vote is mixed with a base model's mass
//! for the true token as `(1 - l) * p + l * [vote == true token]`, where `l` is a constant per
//! bucket of context-only features, chosen by grid search on the other half of the records.
//! No softmax, no exponential, no matrix product. Final numbers come from the integer scorer
//! (`claude500-q0 tally`) on the tapes written here; the floats printed here are a guide.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const VOCAB: usize = 4096;
const WINS: [usize; 3] = [64, 512, 4096];
const LCAP: usize = 32;
const Q48: u64 = 1 << 48;
const DEN: u64 = 512;
const NOVOTE: u16 = u16::MAX;

fn grid() -> Vec<u64> {
    let mut g: Vec<u64> = (0..64).map(|x| x * 8).collect();
    g.extend([508, 510, 511]);
    g
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn unit(state: &mut u64) -> f32 {
    ((splitmix64(state) >> 40) as f32) / ((1u64 << 24) as f32)
}

fn gauss(state: &mut u64) -> f32 {
    // Sum of 12 uniforms minus 6: close enough to a normal for an initial vector.
    (0..12).map(|_| unit(state)).sum::<f32>() - 6.0
}

// ---------------------------------------------------------------------------------------------
// arguments and files
// ---------------------------------------------------------------------------------------------

struct Args(HashMap<String, Vec<String>>);

impl Args {
    fn parse(argv: &[String]) -> Self {
        let mut m: HashMap<String, Vec<String>> = HashMap::new();
        let mut i = 0;
        while i < argv.len() {
            let k = argv[i].strip_prefix("--").unwrap_or_else(|| panic!("expected --flag, got {}", argv[i]));
            if i + 1 < argv.len() && !argv[i + 1].starts_with("--") {
                m.entry(k.to_string()).or_default().push(argv[i + 1].clone());
                i += 2;
            } else {
                m.entry(k.to_string()).or_default().push("1".to_string());
                i += 1;
            }
        }
        Args(m)
    }
    fn get(&self, k: &str) -> &str {
        self.0.get(k).unwrap_or_else(|| panic!("missing --{k}"))[0].as_str()
    }
    fn opt(&self, k: &str) -> Option<&str> {
        self.0.get(k).map(|v| v[0].as_str())
    }
    fn all(&self, k: &str) -> Vec<String> {
        self.0.get(k).cloned().unwrap_or_default()
    }
    fn num<T: std::str::FromStr>(&self, k: &str, default: T) -> T {
        match self.opt(k) {
            Some(v) => v.parse().unwrap_or_else(|_| panic!("--{k}: bad value {v}")),
            None => default,
        }
    }
}

fn read_uort(path: &str) -> Vec<u16> {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(bytes.len() >= 64 && &bytes[..4] == b"UORT", "{path}: no UORT header");
    let count = u64::from_le_bytes(bytes[8..16].try_into().unwrap()) as usize;
    assert_eq!(bytes.len(), 64 + 2 * count, "{path}: UORT payload length");
    bytes[64..].chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect()
}

fn read_masses(path: &str) -> Vec<u64> {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert_eq!(bytes.len() % 8, 0, "{path}: not a u64 tape");
    let v: Vec<u64> = bytes.chunks_exact(8).map(|p| u64::from_le_bytes(p.try_into().unwrap())).collect();
    assert!(v.iter().all(|&m| (1..=Q48).contains(&m)), "{path}: a mass outside 1..=2^48");
    v
}

fn write_masses(path: &str, masses: &[u64]) {
    let mut out = Vec::with_capacity(masses.len() * 8);
    for m in masses {
        out.extend_from_slice(&m.to_le_bytes());
    }
    std::fs::write(path, out).unwrap_or_else(|e| panic!("{path}: {e}"));
}

/// Records: `[start, end)` with a BOS (token 0) at `start`.
fn records(tokens: &[u16]) -> Vec<(usize, usize)> {
    assert_eq!(tokens.first(), Some(&0), "stream does not start with BOS");
    let starts: Vec<usize> = (0..tokens.len()).filter(|&j| tokens[j] == 0).collect();
    (0..starts.len()).map(|i| (starts[i], starts.get(i + 1).copied().unwrap_or(tokens.len()))).collect()
}

// ---------------------------------------------------------------------------------------------
// the dot read
// ---------------------------------------------------------------------------------------------

/// Key rows: offsets 0..=w (offset 0 is the candidate token itself, offset o the token o before
/// it). Query rows: offsets 1..=w (the token o before the target).
struct Model {
    d: usize,
    w: usize,
    k: Vec<f32>,
    q: Vec<f32>,
}

#[derive(Clone, Copy)]
struct Raw {
    d: usize,
    w: usize,
    k: usize,
    q: usize,
}

impl Model {
    fn new(d: usize, w: usize, seed: u64) -> Self {
        let mut s = seed;
        let scale = 1.0 / (d as f32).sqrt();
        let k: Vec<f32> = (0..(w + 1) * VOCAB * d).map(|_| gauss(&mut s) * scale).collect();
        // A query row starts equal to the key row of the same offset and token, so the untrained
        // read already scores equal windows highest.
        let q = k[VOCAB * d..].to_vec();
        Model { d, w, k, q }
    }
    fn raw(&self) -> Raw {
        Raw { d: self.d, w: self.w, k: self.k.as_ptr() as usize, q: self.q.as_ptr() as usize }
    }
    fn save(&self, path: &str) {
        let mut out = Vec::with_capacity(12 + 4 * (self.k.len() + self.q.len()));
        out.extend_from_slice(b"C529");
        out.extend_from_slice(&(self.d as u32).to_le_bytes());
        out.extend_from_slice(&(self.w as u32).to_le_bytes());
        for v in self.k.iter().chain(&self.q) {
            out.extend_from_slice(&v.to_le_bytes());
        }
        std::fs::write(path, out).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
    fn load(path: &str) -> Self {
        let b = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert!(&b[..4] == b"C529", "{path}: not a claude-529 read file");
        let d = u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
        let w = u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
        let v: Vec<f32> = b[12..].chunks_exact(4).map(|p| f32::from_le_bytes(p.try_into().unwrap())).collect();
        let nk = (w + 1) * VOCAB * d;
        assert_eq!(v.len(), nk + w * VOCAB * d, "{path}: size");
        Model { d, w, k: v[..nk].to_vec(), q: v[nk..].to_vec() }
    }
}

impl Raw {
    /// Rows are read and (in training) written through raw pointers by several threads at once,
    /// lock-free: a lost update is tolerated, as in claude-528's trainer.
    #[allow(clippy::mut_from_ref)]
    fn krow(&self, o: usize, tok: u16) -> &mut [f32] {
        unsafe { std::slice::from_raw_parts_mut((self.k as *mut f32).add((o * VOCAB + tok as usize) * self.d), self.d) }
    }
    #[allow(clippy::mut_from_ref)]
    fn qrow(&self, o: usize, tok: u16) -> &mut [f32] {
        unsafe { std::slice::from_raw_parts_mut((self.q as *mut f32).add(((o - 1) * VOCAB + tok as usize) * self.d), self.d) }
    }
    fn kr(&self, o: usize, tok: u16) -> &[f32] {
        unsafe { std::slice::from_raw_parts((self.k as *const f32).add((o * VOCAB + tok as usize) * self.d), self.d) }
    }
    fn qr(&self, o: usize, tok: u16) -> &[f32] {
        unsafe { std::slice::from_raw_parts((self.q as *const f32).add(((o - 1) * VOCAB + tok as usize) * self.d), self.d) }
    }
    /// Unit key of candidate `j` (`rec[j]` is the token it proposes). Returns the norm before
    /// normalising.
    fn key(&self, rec: &[u16], j: usize, out: &mut [f32]) -> f32 {
        out.copy_from_slice(self.kr(0, rec[j]));
        for o in 1..=self.w.min(j) {
            for (a, b) in out.iter_mut().zip(self.kr(o, rec[j - o]).iter()) {
                *a += *b;
            }
        }
        normalise(out)
    }
    /// Unit query of target `t` (reads `rec[..t]` only).
    fn query(&self, rec: &[u16], t: usize, out: &mut [f32]) -> f32 {
        out.fill(0.0);
        for o in 1..=self.w.min(t) {
            for (a, b) in out.iter_mut().zip(self.qr(o, rec[t - o]).iter()) {
                *a += *b;
            }
        }
        normalise(out)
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

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn dot_i8(a: &[i8], b: &[i8]) -> i32 {
    a.iter().zip(b).map(|(&x, &y)| i32::from(x) * i32::from(y)).sum()
}

fn quantise(v: &[f32], out: &mut [i8]) {
    for (o, x) in out.iter_mut().zip(v) {
        *o = (x * 127.0).round().clamp(-127.0, 127.0) as i8;
    }
}

/// Longest common suffix of `own[..t]` and `ctx[..j]`, capped.
fn suffix_len(own: &[u16], t: usize, ctx: &[u16], j: usize) -> usize {
    let cap = LCAP.min(t).min(j);
    let mut l = 0;
    while l < cap && own[t - 1 - l] == ctx[j - 1 - l] {
        l += 1;
    }
    l
}

// ---------------------------------------------------------------------------------------------
// training
// ---------------------------------------------------------------------------------------------

struct TrainCfg {
    ctx: usize,
    batch: usize,
    examples: usize,
    margin: f32,
    lr0: f32,
    lr1: f32,
    threads: usize,
    seed: u64,
}

struct TrainStats {
    seen: usize,
    with_positive: usize,
    violations: usize,
}

fn add_scaled(row: &mut [f32], g: &[f32], s: f32) {
    for (a, b) in row.iter_mut().zip(g) {
        *a += s * b;
    }
}

/// Hinge on cosine: the best-scoring candidate that holds the true next token must beat the
/// best-scoring candidate that holds any other token by `margin`.
fn train(model: &Model, tokens: &[u16], recs: &[(usize, usize)], cfg: &TrainCfg) -> TrainStats {
    let raw = model.raw();
    let (d, w) = (raw.d, raw.w);
    let total_tokens: usize = recs.last().map(|r| r.1).unwrap_or(0) - recs.first().map(|r| r.0).unwrap_or(0);
    let base = recs[0].0;
    let counter = AtomicUsize::new(0);
    let stats = Mutex::new(TrainStats { seen: 0, with_positive: 0, violations: 0 });
    std::thread::scope(|sc| {
        for th in 0..cfg.threads {
            let (counter, stats) = (&counter, &stats);
            sc.spawn(move || {
                let mut rng = cfg.seed ^ (0xC529_0000 + th as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                let span = cfg.ctx + cfg.batch;
                let mut keys = vec![0f32; span * d];
                let mut knorm = vec![0f32; span];
                let (mut q, mut gq, mut gk) = (vec![0f32; d], vec![0f32; d], vec![0f32; d]);
                let mut local = TrainStats { seen: 0, with_positive: 0, violations: 0 };
                loop {
                    let step = counter.fetch_add(cfg.batch, Ordering::Relaxed);
                    if step >= cfg.examples {
                        break;
                    }
                    let lr = cfg.lr0 + (cfg.lr1 - cfg.lr0) * (step as f32 / cfg.examples as f32);
                    let p = base + (splitmix64(&mut rng) as usize) % total_tokens;
                    let ri = recs.partition_point(|r| r.1 <= p);
                    let rec = &tokens[recs[ri].0..recs[ri].1];
                    let n = rec.len();
                    if n < 4 {
                        continue;
                    }
                    let t0 = (p - recs[ri].0).max(2);
                    let t1 = n.min(t0 + cfg.batch);
                    let a = t0.saturating_sub(cfg.ctx).max(1);
                    for j in a..t1 - 1 {
                        knorm[j - a] = raw.key(rec, j, &mut keys[(j - a) * d..(j - a + 1) * d]);
                    }
                    for t in t0..t1 {
                        let lo = t.saturating_sub(cfg.ctx).max(1);
                        let qn = raw.query(rec, t, &mut q);
                        if qn == 0.0 {
                            continue;
                        }
                        let y = rec[t];
                        let (mut sp, mut jp, mut sn, mut jn) = (f32::MIN, 0usize, f32::MIN, 0usize);
                        for j in lo..t {
                            let s = dot(&q, &keys[(j - a) * d..(j - a + 1) * d]);
                            if rec[j] == y {
                                if s > sp {
                                    (sp, jp) = (s, j);
                                }
                            } else if s > sn {
                                (sn, jn) = (s, j);
                            }
                        }
                        local.seen += 1;
                        if jp == 0 || jn == 0 {
                            continue;
                        }
                        local.with_positive += 1;
                        if cfg.margin - sp + sn <= 0.0 {
                            continue;
                        }
                        local.violations += 1;
                        let kp = keys[(jp - a) * d..(jp - a + 1) * d].to_vec();
                        let kn = keys[(jn - a) * d..(jn - a + 1) * d].to_vec();
                        // d cos / d q = (k - s q) / |q|; the same with q and k swapped for a key.
                        for i in 0..d {
                            gq[i] = (kp[i] - sp * q[i] - kn[i] + sn * q[i]) / qn;
                        }
                        for o in 1..=w.min(t) {
                            add_scaled(raw.qrow(o, rec[t - o]), &gq, lr);
                        }
                        for (j, k, s, sign) in [(jp, &kp, sp, 1.0f32), (jn, &kn, sn, -1.0f32)] {
                            let kn_ = knorm[j - a].max(1e-6);
                            for i in 0..d {
                                gk[i] = (q[i] - s * k[i]) / kn_;
                            }
                            add_scaled(raw.krow(0, rec[j]), &gk, sign * lr);
                            for o in 1..=w.min(j) {
                                add_scaled(raw.krow(o, rec[j - o]), &gk, sign * lr);
                            }
                        }
                    }
                }
                let mut g = stats.lock().unwrap();
                g.seen += local.seen;
                g.with_positive += local.with_positive;
                g.violations += local.violations;
            });
        }
    });
    stats.into_inner().unwrap()
}

// ---------------------------------------------------------------------------------------------
// features: one pass over every target
// ---------------------------------------------------------------------------------------------

/// Per target, per window: E's vote (`el` = match length, 0 = none), D's vote (`ds` = best score,
/// `dm` = its lead over the best candidate proposing another token). `nd`: distance to the
/// nearest earlier occurrence of the true token in the own record (0 = none within 4,096).
#[derive(Default)]
struct Feats {
    y: Vec<u16>,
    rec: Vec<u32>,
    nd: Vec<u16>,
    el: [Vec<u8>; 3],
    eb: [Vec<u8>; 3],
    ec: [Vec<u16>; 3],
    dc: [Vec<u16>; 3],
    ds: [Vec<i32>; 3],
    dm: [Vec<i32>; 3],
}

impl Feats {
    fn append(&mut self, mut o: Feats) {
        self.y.append(&mut o.y);
        self.rec.append(&mut o.rec);
        self.nd.append(&mut o.nd);
        for w in 0..3 {
            self.el[w].append(&mut o.el[w]);
            self.eb[w].append(&mut o.eb[w]);
            self.ec[w].append(&mut o.ec[w]);
            self.dc[w].append(&mut o.dc[w]);
            self.ds[w].append(&mut o.ds[w]);
            self.dm[w].append(&mut o.dm[w]);
        }
    }
}

fn int_keys(raw: &Raw, rec: &[u16]) -> Vec<i8> {
    let d = raw.d;
    let mut out = vec![0i8; rec.len() * d];
    let mut f = vec![0f32; d];
    for j in 1..rec.len() {
        raw.key(rec, j, &mut f);
        quantise(&f, &mut out[j * d..(j + 1) * d]);
    }
    out
}

/// Features of one record. `ctx` is the record the candidates come from: the record itself, or
/// (control) another record, whose first `min(t, len)` tokens then stand in for the own prefix.
fn record_feats(raw: Option<&Raw>, ri: usize, own: &[u16], ctx: &[u16], foreign: bool) -> Feats {
    let mut f = Feats::default();
    let d = raw.map(|r| r.d).unwrap_or(0);
    let keys = raw.map(|r| int_keys(r, ctx)).unwrap_or_default();
    let mut best = vec![i32::MIN; VOCAB];
    let mut touched: Vec<u16> = Vec::new();
    let (mut qf, mut qi) = (vec![0f32; d], vec![0i8; d]);
    for t in 1..own.len() {
        let y = own[t];
        let tc = if foreign { t.min(ctx.len()) } else { t };
        if let Some(r) = raw {
            r.query(own, t, &mut qf);
            quantise(&qf, &mut qi);
        }
        let (mut bl, mut bc, mut bd) = (0usize, NOVOTE, 0usize);
        let mut snap = 0;
        let maxd = WINS[2].min(tc.saturating_sub(1));
        let take = |snap: usize, bl: usize, bc: u16, bd: usize, best: &[i32], touched: &[u16], f: &mut Feats| {
            let (mut s1, mut c1, mut s2) = (i32::MIN, NOVOTE, i32::MIN);
            for &c in touched {
                let s = best[c as usize];
                if s > s1 {
                    (s2, s1, c1) = (s1, s, c);
                } else if s > s2 {
                    s2 = s;
                }
            }
            f.el[snap].push(bl as u8);
            f.eb[snap].push(if bd <= WINS[0] { 0 } else if bd <= WINS[1] { 1 } else { 2 });
            f.ec[snap].push(bc);
            f.dc[snap].push(c1);
            f.ds[snap].push(s1);
            f.dm[snap].push(if c1 == NOVOTE { 0 } else if s2 == i32::MIN { i32::MAX } else { s1 - s2 });
        };
        for dist in 1..=maxd {
            let j = tc - dist;
            let c = ctx[j];
            let l = suffix_len(own, t, ctx, j);
            if l > bl {
                (bl, bc, bd) = (l, c, dist);
            }
            if raw.is_some() {
                let s = dot_i8(&qi, &keys[j * d..(j + 1) * d]);
                if best[c as usize] == i32::MIN {
                    touched.push(c);
                }
                if s > best[c as usize] {
                    best[c as usize] = s;
                }
            }
            if dist == WINS[0] || dist == WINS[1] {
                take(snap, bl, bc, bd, &best, &touched, &mut f);
                snap += 1;
            }
        }
        while snap < 3 {
            take(snap, bl, bc, bd, &best, &touched, &mut f);
            snap += 1;
        }
        for &c in &touched {
            best[c as usize] = i32::MIN;
        }
        touched.clear();
        let mut nd = 0u16;
        for dist in 1..=WINS[2].min(t - 1) {
            if own[t - dist] == y {
                nd = dist as u16;
                break;
            }
        }
        f.y.push(y);
        f.rec.push(ri as u32);
        f.nd.push(nd);
    }
    f
}

fn features(model: Option<&Model>, tokens: &[u16], recs: &[(usize, usize)], foreign: bool, threads: usize) -> Feats {
    let raw = model.map(|m| m.raw());
    let next = AtomicUsize::new(0);
    let slots: Mutex<Vec<Option<Feats>>> = Mutex::new((0..recs.len()).map(|_| None).collect());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let ri = next.fetch_add(1, Ordering::Relaxed);
                if ri >= recs.len() {
                    break;
                }
                let own = &tokens[recs[ri].0..recs[ri].1];
                let other = recs[(ri + recs.len() - 1) % recs.len()];
                let ctx = if foreign { &tokens[other.0..other.1] } else { own };
                let f = record_feats(raw.as_ref(), ri, own, ctx, foreign);
                slots.lock().unwrap()[ri] = Some(f);
            });
        }
    });
    let mut all = Feats::default();
    for s in slots.into_inner().unwrap() {
        all.append(s.unwrap());
    }
    all
}

// ---------------------------------------------------------------------------------------------
// mixing: constants per bucket, chosen on the other half of the records
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Arm {
    E,
    D,
    ED,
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

struct Bucketer {
    arm: Arm,
    se: Vec<i32>,
    me: Vec<i32>,
}

impl Bucketer {
    fn fit(arm: Arm, f: &Feats, w: usize, fold: u32) -> Self {
        let bins = if arm == Arm::ED { 4 } else { 8 };
        let (mut s, mut m) = (Vec::new(), Vec::new());
        if arm != Arm::E {
            for i in (0..f.y.len()).step_by(16) {
                if f.rec[i] % 2 == fold && f.dc[w][i] != NOVOTE {
                    s.push(f.ds[w][i]);
                    m.push(f.dm[w][i]);
                }
            }
        }
        Bucketer { arm, se: edges(&mut s, bins), me: edges(&mut m, bins) }
    }
    fn count(&self) -> usize {
        match self.arm {
            Arm::E => 30,
            Arm::D => 65,
            Arm::ED => 10 * 4 * 4 * 2,
        }
    }
    fn bucket(&self, f: &Feats, w: usize, i: usize) -> usize {
        let has_d = f.dc[w][i] != NOVOTE;
        let (sb, mb) = if has_d { (bin_of(&self.se, f.ds[w][i]), bin_of(&self.me, f.dm[w][i])) } else { (0, 0) };
        match self.arm {
            Arm::E => lbin(f.el[w][i]) * 3 + f.eb[w][i] as usize,
            Arm::D => {
                if has_d {
                    sb * 8 + mb
                } else {
                    64
                }
            }
            Arm::ED => {
                let agree = usize::from(has_d && f.el[w][i] > 0 && f.ec[w][i] == f.dc[w][i]);
                ((lbin(f.el[w][i]) * 4 + sb) * 4 + mb) * 2 + agree
            }
        }
    }
    /// Which votes a bucket may use: 0 = E, 1 = D.
    fn votes(&self) -> &'static [usize] {
        match self.arm {
            Arm::E => &[0],
            Arm::D => &[1],
            Arm::ED => &[0, 1],
        }
    }
}

fn vote_token(f: &Feats, w: usize, i: usize, vote: usize) -> u16 {
    if vote == 0 {
        if f.el[w][i] > 0 {
            f.ec[w][i]
        } else {
            NOVOTE
        }
    } else {
        f.dc[w][i]
    }
}

#[derive(Clone, Copy, Default)]
struct Choice {
    vote: usize,
    g: u64,
    n: usize,
    hits: usize,
}

/// For each bucket: the vote and the weight `g / 512` with the lowest total bits on fold `fold`.
fn calibrate(b: &Bucketer, f: &Feats, masses: &[u64], w: usize, fold: u32) -> Vec<Choice> {
    let gr = grid();
    let nb = b.count();
    let mut miss = vec![[0usize; 2]; nb];
    let mut hit = vec![[0usize; 2]; nb];
    let mut gain = vec![vec![0f64; gr.len() * 2]; nb];
    let mut n = vec![0usize; nb];
    for i in 0..f.y.len() {
        if f.rec[i] % 2 != fold {
            continue;
        }
        let k = b.bucket(f, w, i);
        n[k] += 1;
        let p = masses[i] as f64 / Q48 as f64;
        for &v in b.votes() {
            let c = vote_token(f, w, i, v);
            if c == f.y[i] {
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
    (0..nb)
        .map(|k| {
            let mut best = Choice { vote: b.votes()[0], g: 0, n: n[k], hits: hit[k][b.votes()[0]] };
            let mut best_bits = 0f64;
            for &v in b.votes() {
                for (gi, &g) in gr.iter().enumerate() {
                    let l = g as f64 / DEN as f64;
                    let bits = gain[k][v * gr.len() + gi] - (miss[k][v] as f64) * (1.0 - l).log2();
                    if bits < best_bits - 1e-9 {
                        best_bits = bits;
                        best = Choice { vote: v, g, n: n[k], hits: hit[k][v] };
                    }
                }
            }
            best
        })
        .collect()
}

fn mix_mass(m: u64, g: u64, hit: bool) -> u64 {
    let v = (u128::from(DEN - g) * u128::from(m) + if hit { u128::from(g) * u128::from(Q48) } else { 0 }) / u128::from(DEN);
    (v as u64).clamp(1, Q48)
}

struct Mixed {
    masses: Vec<u64>,
    tables: [Vec<Choice>; 2],
}

/// Two-fold: constants fitted on the records of one parity are applied to the other.
fn mix(arm: Arm, f: &Feats, masses: &[u64], w: usize) -> Mixed {
    let mut out = masses.to_vec();
    let mut tables: [Vec<Choice>; 2] = [Vec::new(), Vec::new()];
    for fold in 0..2u32 {
        let b = Bucketer::fit(arm, f, w, fold);
        let ch = calibrate(&b, f, masses, w, fold);
        for i in 0..f.y.len() {
            if f.rec[i] % 2 == fold {
                continue;
            }
            let c = ch[b.bucket(f, w, i)];
            out[i] = mix_mass(masses[i], c.g, vote_token(f, w, i, c.vote) == f.y[i]);
        }
        tables[fold as usize] = ch;
    }
    Mixed { masses: out, tables }
}

fn bits(m: u64) -> f64 {
    -((m as f64) / Q48 as f64).log2()
}

fn total_bits(masses: &[u64]) -> f64 {
    masses.iter().map(|&m| bits(m)).sum()
}

// ---------------------------------------------------------------------------------------------
// commands
// ---------------------------------------------------------------------------------------------

/// Copy accuracy of both reads on sampled targets of held-out records (context `ctx` tokens).
fn holdout(model: &Model, tokens: &[u16], recs: &[(usize, usize)], ctx: usize, threads: usize) -> String {
    let widx = WINS.iter().position(|&w| w == ctx).expect("holdout context must be 64, 512 or 4096");
    let f = features(Some(model), tokens, recs, false, threads);
    let (mut n, mut inw, mut dr, mut er, mut both) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for i in 0..f.y.len() {
        n += 1;
        if f.nd[i] == 0 || f.nd[i] as usize > ctx {
            continue;
        }
        inw += 1;
        let d_ok = f.dc[widx][i] == f.y[i];
        let e_ok = f.el[widx][i] > 0 && f.ec[widx][i] == f.y[i];
        dr += usize::from(d_ok);
        er += usize::from(e_ok);
        both += usize::from(d_ok || e_ok);
    }
    format!(
        "{{\"targets\":{n},\"true_token_in_context\":{inw},\"context\":{ctx},\"d_right\":{dr},\"e_right\":{er},\"either_right\":{both},\"d_rate_ppm\":{},\"e_rate_ppm\":{}}}",
        dr as u64 * 1_000_000 / inw.max(1) as u64,
        er as u64 * 1_000_000 / inw.max(1) as u64
    )
}

fn cmd_train(a: &Args) {
    let tokens = read_uort(a.get("train"));
    let recs = records(&tokens);
    let hold: usize = a.num("holdout", 500);
    assert!(recs.len() > hold * 2, "stream too short for the held-out records");
    let (tr, ho) = recs.split_at(recs.len() - hold);
    let cfg = TrainCfg {
        ctx: a.num("ctx", 4096),
        batch: a.num("batch", 32),
        examples: a.num("examples", 30_000_000),
        margin: a.num("margin", 0.2),
        lr0: a.num("lr", 0.05),
        lr1: a.num("lr-end", 0.005),
        threads: a.num("threads", 8),
        seed: a.num("seed", 20261206),
    };
    let model = Model::new(a.num("dim", 64), a.num("w", 8), cfg.seed);
    let before = holdout(&model, &tokens, ho, cfg.ctx, cfg.threads);
    let t0 = std::time::Instant::now();
    let st = train(&model, &tokens, tr, &cfg);
    let secs = t0.elapsed().as_secs();
    let after = holdout(&model, &tokens, ho, cfg.ctx, cfg.threads);
    model.save(a.get("out"));
    let json = format!(
        "{{\"dim\":{},\"w\":{},\"ctx\":{},\"examples\":{},\"margin\":{},\"seed\":{},\"train_records\":{},\"holdout_records\":{},\"seen\":{},\"with_positive\":{},\"violations\":{},\"train_seconds\":{secs},\"holdout_before\":{before},\"holdout_after\":{after}}}",
        model.d, model.w, cfg.ctx, cfg.examples, cfg.margin, cfg.seed, tr.len(), ho.len(), st.seen, st.with_positive, st.violations
    );
    println!("{json}");
    if let Some(p) = a.opt("json") {
        std::fs::write(p, json + "\n").unwrap();
    }
}

fn arm_name(a: Arm) -> &'static str {
    match a {
        Arm::E => "E",
        Arm::D => "D",
        Arm::ED => "ED",
    }
}

fn cmd_eval(a: &Args) {
    let tokens = read_uort(a.get("dev"));
    let recs = records(&tokens);
    let model = a.opt("read").map(Model::load);
    let foreign = a.opt("foreign").is_some();
    let threads: usize = a.num("threads", 8);
    let out_dir = a.get("out-dir").to_string();
    std::fs::create_dir_all(&out_dir).unwrap();
    let id_bytes: Option<Vec<u8>> = a.opt("id-bytes").map(|p| std::fs::read(p).unwrap());
    let f = features(model.as_ref(), &tokens, &recs, foreign, threads);
    let n = f.y.len();
    let bytes: f64 = match &id_bytes {
        Some(b) => f.y.iter().map(|&y| f64::from(b[y as usize])).sum(),
        None => n as f64,
    };
    let micro = |b: f64| (b * 1_000_000.0 / bytes).round() as i64;
    let mut rows: Vec<String> = Vec::new();
    // Copy probes: how often each vote is the true token, by distance to its nearest occurrence.
    for (wi, &w) in WINS.iter().enumerate() {
        let lim = [(1usize, 64usize), (65, 512), (513, 4096)];
        for (lo, hi) in lim {
            if lo > w {
                continue;
            }
            let (mut c, mut e, mut d) = (0usize, 0usize, 0usize);
            for i in 0..n {
                let nd = f.nd[i] as usize;
                if nd >= lo && nd <= hi.min(w) {
                    c += 1;
                    e += usize::from(f.el[wi][i] > 0 && f.ec[wi][i] == f.y[i]);
                    d += usize::from(f.dc[wi][i] == f.y[i]);
                }
            }
            rows.push(format!("{{\"kind\":\"probe\",\"window\":{w},\"nearest_from\":{lo},\"nearest_to\":{},\"targets\":{c},\"e_right\":{e},\"d_right\":{d}}}", hi.min(w)));
        }
        let absent = (0..n).filter(|&i| f.nd[i] == 0 || f.nd[i] as usize > w).count();
        rows.push(format!("{{\"kind\":\"probe\",\"window\":{w},\"true_token_absent\":{absent},\"targets\":{n}}}"));
    }
    let arms: Vec<Arm> = if model.is_some() { vec![Arm::E, Arm::D, Arm::ED] } else { vec![Arm::E] };
    for spec in a.all("base") {
        let (name, path) = spec.split_once('=').expect("--base NAME=tape.u64");
        let masses = read_masses(path);
        assert_eq!(masses.len(), n, "{path}: {} masses for {n} targets", masses.len());
        let b0 = total_bits(&masses);
        rows.push(format!("{{\"kind\":\"base\",\"base\":\"{name}\",\"targets\":{n},\"bytes\":{bytes},\"bits\":{b0:.1},\"micro_bpb\":{}}}", micro(b0)));
        for &w in WINS.iter() {
            // Bound: a perfect read with a perfect gate gives mass one whenever the true token
            // is anywhere in the window.
            let ob: f64 = (0..n).map(|i| if f.nd[i] > 0 && f.nd[i] as usize <= w { 0.0 } else { bits(masses[i]) }).sum();
            rows.push(format!("{{\"kind\":\"bound\",\"base\":\"{name}\",\"window\":{w},\"micro_bpb\":{},\"gain_micro_bpb\":{}}}", micro(ob), micro(b0 - ob)));
        }
        let jobs: Vec<(Arm, usize)> = arms.iter().flat_map(|&arm| (0..3).map(move |wi| (arm, wi))).collect();
        let next = AtomicUsize::new(0);
        let done: Mutex<Vec<String>> = Mutex::new(Vec::new());
        std::thread::scope(|sc| {
            for _ in 0..threads.min(jobs.len()) {
                sc.spawn(|| loop {
                    let ji = next.fetch_add(1, Ordering::Relaxed);
                    if ji >= jobs.len() {
                        break;
                    }
                    let (arm, wi) = jobs[ji];
                    let mx = mix(arm, &f, &masses, wi);
                    let b1 = total_bits(&mx.masses);
                    let tag = format!("{name}+{}{}@{}", arm_name(arm), if foreign { "-foreign" } else { "" }, WINS[wi]);
                    write_masses(&format!("{out_dir}/{tag}.u64"), &mx.masses);
                    let mut local = vec![format!(
                        "{{\"kind\":\"mix\",\"base\":\"{name}\",\"arm\":\"{}\",\"window\":{},\"foreign\":{foreign},\"bits\":{b1:.1},\"micro_bpb\":{},\"gain_micro_bpb\":{},\"tape\":\"{tag}.u64\"}}",
                        arm_name(arm), WINS[wi], micro(b1), micro(b0 - b1)
                    )];
                    for (fold, t) in mx.tables.iter().enumerate() {
                        for (k, c) in t.iter().enumerate() {
                            if c.n > 0 {
                                local.push(format!(
                                    "{{\"kind\":\"bucket\",\"base\":\"{name}\",\"arm\":\"{}\",\"window\":{},\"fit_fold\":{fold},\"bucket\":{k},\"targets\":{},\"vote\":\"{}\",\"vote_right\":{},\"weight_512\":{}}}",
                                    arm_name(arm), WINS[wi], c.n, if c.vote == 0 { "E" } else { "D" }, c.hits, c.g
                                ));
                            }
                        }
                    }
                    done.lock().unwrap().push(local.join("\n"));
                });
            }
        });
        let mut d = done.into_inner().unwrap();
        d.sort();
        rows.extend(d);
    }
    let text = rows.join("\n") + "\n";
    std::fs::write(format!("{out_dir}/eval{}.jsonl", if foreign { "-foreign" } else { "" }), &text).unwrap();
    for r in text.lines().filter(|l| !l.contains("\"kind\":\"bucket\"")) {
        println!("{r}");
    }
}

/// A stream where the only way to know some next tokens is to look back: each record binds a
/// few (cue, value) pairs of its own; fillers are noise.
fn planted_stream(records: usize, seed: u64) -> Vec<u16> {
    let mut s = seed;
    let mut out = Vec::new();
    for _ in 0..records {
        out.push(0u16);
        let pairs: Vec<(u16, u16)> = (0..6)
            .map(|_| (1000 + (splitmix64(&mut s) % 400) as u16, 2000 + (splitmix64(&mut s) % 2000) as u16))
            .collect();
        let mut n = 0;
        while n < 400 {
            if splitmix64(&mut s) % 10 < 3 {
                let (c, v) = pairs[(splitmix64(&mut s) % 6) as usize];
                out.extend([c, v]);
                n += 2;
            } else {
                out.push(1 + (splitmix64(&mut s) % 200) as u16);
                n += 1;
            }
        }
    }
    out
}

struct SelfOut {
    base: f64,
    e: f64,
    d: f64,
    d_untrained: f64,
    ed: f64,
    e_foreign: f64,
    d_foreign: f64,
}

fn selftest_run() -> SelfOut {
    let train_tokens = planted_stream(3000, 1);
    let dev = planted_stream(300, 2);
    let (tr, dr) = (records(&train_tokens), records(&dev));
    let cfg = TrainCfg { ctx: 512, batch: 32, examples: 2_000_000, margin: 0.2, lr0: 0.05, lr1: 0.005, threads: 4, seed: 7 };
    let untrained = Model::new(32, 4, 7);
    let model = Model::new(32, 4, 7);
    train(&model, &train_tokens, &tr, &cfg);
    let f = features(Some(&model), &dev, &dr, false, 4);
    let fu = features(Some(&untrained), &dev, &dr, false, 4);
    let ff = features(Some(&model), &dev, &dr, true, 4);
    let masses = vec![Q48 / VOCAB as u64; f.y.len()];
    let per = |m: &[u64]| total_bits(m) / m.len() as f64;
    SelfOut {
        base: per(&masses),
        e: per(&mix(Arm::E, &f, &masses, 1).masses),
        d: per(&mix(Arm::D, &f, &masses, 1).masses),
        d_untrained: per(&mix(Arm::D, &fu, &masses, 1).masses),
        ed: per(&mix(Arm::ED, &f, &masses, 1).masses),
        e_foreign: per(&mix(Arm::E, &ff, &masses, 1).masses),
        d_foreign: per(&mix(Arm::D, &ff, &masses, 1).masses),
    }
}

fn cmd_selftest() {
    let o = selftest_run();
    println!(
        "{{\"bits_per_target\":{{\"base\":{:.4},\"E\":{:.4},\"D\":{:.4},\"D_untrained\":{:.4},\"ED\":{:.4},\"E_foreign\":{:.4},\"D_foreign\":{:.4}}}}}",
        o.base, o.e, o.d, o.d_untrained, o.ed, o.e_foreign, o.d_foreign
    );
    let (ge, gd) = (o.base - o.e, o.base - o.d);
    assert!(ge > 1.0, "E gains nothing on the planted stream");
    assert!(gd > 0.8 * ge, "trained D is far behind E on the planted stream");
    assert!(o.d < o.d_untrained - 0.5, "training did not improve D");
    assert!(o.base - o.ed >= ge.max(gd) - 0.05, "ED is behind its better part");
    assert!(o.base - o.e_foreign < 0.1 * ge && o.base - o.d_foreign < 0.1 * gd, "foreign context still gains");
    println!("selftest ok");
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let cmd = argv.get(1).map(String::as_str).unwrap_or("");
    let a = Args::parse(argv.get(2..).unwrap_or(&[]));
    match cmd {
        "train" => cmd_train(&a),
        "eval" => cmd_eval(&a),
        "selftest" => cmd_selftest(),
        _ => {
            eprintln!("usage: claude529-copy train|eval|selftest [--flags]");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suffix_match() {
        let x = [0u16, 5, 6, 7, 9, 5, 6, 7];
        // Target 8 would follow "5 6 7"; candidate 4 follows "5 6 7" too.
        let mut y = x.to_vec();
        y.push(9);
        assert_eq!(suffix_len(&y, 8, &y, 4), 3);
        assert_eq!(suffix_len(&y, 8, &y, 3), 0);
    }

    #[test]
    fn exact_vote_and_distance() {
        let rec = [0u16, 5, 6, 7, 9, 5, 6, 7, 9];
        let f = record_feats(None, 0, &rec, &rec, false);
        // Last target (t = 8, true token 9): longest match is 3 tokens, vote 9, nearest 9 at 4.
        assert_eq!((f.el[2][7], f.ec[2][7], f.nd[7]), (3, 9, 4));
        // First target has nothing before it.
        assert_eq!((f.el[2][0], f.ec[2][0], f.nd[0]), (0, NOVOTE, 0));
    }

    #[test]
    fn true_token_never_reaches_a_vote() {
        // Changing the token at position t must leave every feature of targets up to t alone.
        let tokens = planted_stream(2, 9);
        let recs = records(&tokens);
        let rec = &tokens[recs[0].0..recs[0].1];
        let model = Model::new(16, 4, 3);
        let raw = model.raw();
        let t = 300;
        let mut other = rec.to_vec();
        other[t] = other[t].wrapping_add(1) % 4096;
        let a = record_feats(Some(&raw), 0, rec, rec, false);
        let b = record_feats(Some(&raw), 0, &other, &other, false);
        for w in 0..3 {
            // Target at position p has index p - 1.
            assert_eq!(a.el[w][..t], b.el[w][..t]);
            assert_eq!(a.eb[w][..t], b.eb[w][..t]);
            assert_eq!(a.ec[w][..t], b.ec[w][..t]);
            assert_eq!(a.dc[w][..t], b.dc[w][..t]);
            assert_eq!(a.ds[w][..t], b.ds[w][..t]);
            assert_eq!(a.dm[w][..t], b.dm[w][..t]);
        }
        assert_ne!(a.y[t - 1], b.y[t - 1]);
    }

    #[test]
    fn mass_formula() {
        assert_eq!(mix_mass(Q48 / 4, 0, true), Q48 / 4);
        assert_eq!(mix_mass(Q48 / 4, 256, false), Q48 / 8);
        assert_eq!(mix_mass(Q48 / 4, 256, true), Q48 / 8 + Q48 / 2);
        assert_eq!(mix_mass(1, 511, false), 1);
    }

    #[test]
    fn weights_follow_hit_rate() {
        // One bucket (match length 1) whose vote is right 3 times in 4 on both folds.
        let mut f = Feats::default();
        for i in 0..4000u32 {
            f.y.push(if i % 4 == 0 { 8 } else { 7 });
            f.rec.push(i / 4);
            f.nd.push(1);
            for w in 0..3 {
                f.el[w].push(1);
                f.eb[w].push(0);
                f.ec[w].push(7);
                f.dc[w].push(NOVOTE);
                f.ds[w].push(0);
                f.dm[w].push(0);
            }
        }
        let masses = vec![Q48 / 4096; 4000];
        let m = mix(Arm::E, &f, &masses, 2);
        let g = m.tables[0][3].g;
        assert!((368..=400).contains(&g), "weight {g}/512 for a 75% vote");
        assert!(total_bits(&m.masses) < total_bits(&masses));
    }

    #[test]
    fn planted_stream_is_learned() {
        let o = selftest_run();
        let (ge, gd) = (o.base - o.e, o.base - o.d);
        assert!(ge > 1.0 && gd > 0.8 * ge, "E {ge} D {gd}");
        assert!(o.base - o.e_foreign < 0.1 * ge && o.base - o.d_foreign < 0.1 * gd);
    }
}
