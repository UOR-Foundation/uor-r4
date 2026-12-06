//! claude-524: synthetic mechanism harness for the long-range read.
//! Integer only. No softmax, no dense layer, no matrix product.
//! Tasks: COPY, INDUCT, RECALL, ALIAS at context lengths 64, 512, 4096.
//! Candidates: R1 session rows, R2 sign-keyed superposition (two sizes), R3 recurrent state rows.

use std::collections::HashMap;

const SEP: u16 = 1;
const QM: u16 = 2;
const VOCAB: u32 = 4096;
const KEY_LO: u32 = 16;
const ALIAS_KEYS: u32 = 1024; // keys KEY_LO..KEY_LO+1024, aliases follow
const ALIAS_LO: u32 = KEY_LO + ALIAS_KEYS; // 1040
const VAL_LO: u32 = ALIAS_LO + ALIAS_KEYS; // 2064

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0)
    }
    fn below(&mut self, n: u32) -> u32 {
        (self.next() % n as u64) as u32
    }
    fn range(&mut self, lo: u32, hi: u32) -> u16 {
        (lo + self.below(hi - lo)) as u16
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Task {
    Copy,
    Induct,
    Recall,
    Alias,
}
impl Task {
    fn name(self) -> &'static str {
        match self {
            Task::Copy => "COPY",
            Task::Induct => "INDUCT",
            Task::Recall => "RECALL",
            Task::Alias => "ALIAS",
        }
    }
}

/// score[t]: 0 not scored, 1 scored, 2 scored in the held-out alias class.
struct Episode {
    toks: Vec<u16>,
    score: Vec<u8>,
}

fn distinct(rng: &mut Rng, n: usize, lo: u32, hi: u32) -> Vec<u16> {
    let mut all: Vec<u16> = (lo..hi).map(|x| x as u16).collect();
    for i in 0..n {
        let j = i + rng.below((all.len() - i) as u32) as usize;
        all.swap(i, j);
    }
    all.truncate(n);
    all
}

/// perm: the run's alias bijection (index key-KEY_LO -> alias offset). heldout[i]: alias never queried in training.
fn gen(task: Task, len: usize, rng: &mut Rng, perm: &[u16], heldout: &[bool], train: bool) -> Episode {
    let mut toks = Vec::with_capacity(len);
    let mut score = Vec::with_capacity(len);
    match task {
        Task::Copy => {
            let n = (len - 1) / 2;
            let xs: Vec<u16> = (0..n).map(|_| rng.range(KEY_LO, VOCAB)).collect();
            for &x in &xs {
                toks.push(x);
                score.push(0);
            }
            toks.push(SEP);
            score.push(0);
            for (i, &x) in xs.iter().enumerate() {
                toks.push(x);
                score.push(if i >= 2 { 1 } else { 0 });
            }
        }
        Task::Induct => {
            let m = (len / 8).max(4);
            let a = distinct(rng, m, KEY_LO, ALIAS_LO);
            let b: Vec<u16> = (0..m).map(|_| rng.range(VAL_LO, VOCAB)).collect();
            let mut seen = vec![false; m];
            while toks.len() + 2 <= len {
                let i = rng.below(m as u32) as usize;
                toks.push(a[i]);
                score.push(0);
                toks.push(b[i]);
                score.push(if seen[i] { 1 } else { 0 });
                seen[i] = true;
                let noise = rng.below(3);
                for _ in 0..noise {
                    if toks.len() < len {
                        toks.push(rng.range(ALIAS_LO, VAL_LO));
                        score.push(0);
                    }
                }
            }
        }
        Task::Recall | Task::Alias => {
            let alias = task == Task::Alias;
            let (klo, khi) = if alias { (KEY_LO, ALIAS_LO) } else { (KEY_LO, VAL_LO) };
            let p = if alias { (len / 4).min(768) } else { len / 4 };
            let keys = distinct(rng, p, klo, khi);
            let vals: Vec<u16> = (0..p).map(|_| rng.range(VAL_LO, VOCAB)).collect();
            for i in 0..p {
                toks.push(keys[i]);
                score.push(0);
                toks.push(vals[i]);
                score.push(0);
            }
            toks.push(QM);
            score.push(0);
            let mut guard = 0;
            let mut asked = vec![false; p];
            while toks.len() + 2 <= len && guard < 100 * len {
                guard += 1;
                let i = rng.below(p as u32) as usize;
                let kidx = (keys[i] as u32 - KEY_LO) as usize;
                if alias {
                    let ho = heldout[kidx];
                    if train && ho {
                        continue;
                    }
                    toks.push((ALIAS_LO + perm[kidx] as u32) as u16);
                    score.push(0);
                    toks.push(vals[i]);
                    // a repeated alias in one episode is answerable by plain induction: only its first query is scored
                    score.push(if asked[i] { 0 } else if ho { 2 } else { 1 });
                    asked[i] = true;
                } else {
                    toks.push(keys[i]);
                    score.push(0);
                    toks.push(vals[i]);
                    score.push(1);
                }
            }
        }
    }
    Episode { toks, score }
}

/// Trained canonical-key row: token -> key token, Boyer-Moore majority, learned with a computed label.
struct Canon {
    key: Vec<u16>,
    cnt: Vec<i32>,
}
impl Canon {
    fn new() -> Self {
        Canon { key: vec![0; VOCAB as usize], cnt: vec![0; VOCAB as usize] }
    }
    fn vote(&mut self, tok: u16, key: u16) {
        let i = tok as usize;
        if self.cnt[i] == 0 {
            self.key[i] = key;
            self.cnt[i] = 1;
        } else if self.key[i] == key {
            self.cnt[i] += 1;
        } else {
            self.cnt[i] -= 1;
        }
    }
    fn get(&self, tok: u16) -> Option<u16> {
        let i = tok as usize;
        if self.cnt[i] >= 2 && self.key[i] != tok {
            Some(self.key[i])
        } else {
            None
        }
    }
}

trait Reader {
    fn name(&self) -> String;
    fn cells(&self) -> usize;
    fn reset(&mut self);
    /// Predict the next token from the history; returns (token, memory reads used).
    fn predict(&mut self, hist: &[u16], canon: &Canon) -> (Option<u16>, u32);
    /// The token hist[len-1] has just been seen; write memory. gold-trained parts update only when train.
    fn observe(&mut self, hist: &[u16], train: bool, scored: bool);
}

fn ctx_key(hist: &[u16], k: usize, last: Option<u16>) -> u64 {
    let n = hist.len();
    let mut h = 0xC0FFEE ^ (k as u64);
    for (j, &t) in hist[n - k..].iter().enumerate() {
        let t = if j == k - 1 { last.unwrap_or(t) } else { t };
        h = mix(h ^ (t as u64).wrapping_mul(0x1_0000_0001));
    }
    h
}

// ---------- R1: session rows, hierarchical computed address ----------
const R1_BITS: u32 = 16;
struct R1 {
    tag: Vec<u32>,
    val: Vec<u16>,
    used: Vec<bool>,
}
impl R1 {
    fn new() -> Self {
        let n = 4 * 2 * (1usize << R1_BITS);
        R1 { tag: vec![0; n], val: vec![0; n], used: vec![false; n] }
    }
    fn slot(k: usize, h: u64, way: usize) -> usize {
        let idx = if way == 0 { h } else { mix(h) } & ((1 << R1_BITS) - 1);
        ((k - 1) * 2 + way) * (1usize << R1_BITS) + idx as usize
    }
    fn look(&self, k: usize, h: u64, reads: &mut u32) -> Option<u16> {
        let tag = (h >> 32) as u32;
        for way in 0..2 {
            *reads += 1;
            let s = Self::slot(k, h, way);
            if self.used[s] && self.tag[s] == tag {
                return Some(self.val[s]);
            }
        }
        None
    }
}
impl Reader for R1 {
    fn name(&self) -> String {
        "R1 session rows".into()
    }
    fn cells(&self) -> usize {
        self.tag.len()
    }
    fn reset(&mut self) {
        self.used.iter_mut().for_each(|u| *u = false);
    }
    fn predict(&mut self, hist: &[u16], canon: &Canon) -> (Option<u16>, u32) {
        let mut reads = 0;
        for k in (1..=4usize).rev() {
            if hist.len() >= k {
                if let Some(v) = self.look(k, ctx_key(hist, k, None), &mut reads) {
                    return (Some(v), reads);
                }
            }
        }
        if let Some(&cur) = hist.last() {
            reads += 1;
            if let Some(c) = canon.get(cur) {
                if let Some(v) = self.look(1, ctx_key(hist, 1, Some(c)), &mut reads) {
                    return (Some(v), reads);
                }
            }
        }
        (None, reads)
    }
    fn observe(&mut self, hist: &[u16], _train: bool, _scored: bool) {
        let n = hist.len();
        let cur = hist[n - 1];
        for k in 1..=4usize {
            if n > k {
                let h = ctx_key(&hist[..n - 1], k, None);
                let tag = (h >> 32) as u32;
                let s0 = Self::slot(k, h, 0);
                let s1 = Self::slot(k, h, 1);
                let s = if self.used[s0] && self.tag[s0] == tag {
                    s0
                } else if self.used[s1] && self.tag[s1] == tag {
                    s1
                } else if !self.used[s0] {
                    s0
                } else if !self.used[s1] {
                    s1
                } else {
                    s0
                };
                self.used[s] = true;
                self.tag[s] = tag;
                self.val[s] = cur;
            }
        }
    }
}

// ---------- R2: sign-keyed superposition memory (count-sketch form) ----------
const R2_HASHES: usize = 8;
struct R2 {
    bits: u32,
    cell: Vec<i16>, // 4 orders x 2^bits cells x 12 value bits
}
impl R2 {
    fn new(bits: u32) -> Self {
        R2 { bits, cell: vec![0; 4 * (1usize << bits) * 12] }
    }
    fn at(&self, k: usize, h: u64, j: usize) -> (usize, i32) {
        let g = mix(h ^ (j as u64).wrapping_mul(0xABCD_EF12_3456));
        let idx = (g & ((1u64 << self.bits) - 1)) as usize;
        let sign = if (g >> 63) & 1 == 1 { -1 } else { 1 };
        (((k - 1) * (1usize << self.bits) + idx) * 12, sign)
    }
    fn read(&self, k: usize, h: u64, reads: &mut u32) -> (u16, i32) {
        let mut sums = [0i32; 12];
        for j in 0..R2_HASHES {
            *reads += 1;
            let (base, sign) = self.at(k, h, j);
            for b in 0..12 {
                sums[b] += sign * self.cell[base + b] as i32;
            }
        }
        let mut tok = 0u16;
        let mut conf = i32::MAX;
        for b in 0..12 {
            if sums[b] > 0 {
                tok |= 1 << b;
            }
            conf = conf.min(sums[b].abs());
        }
        (tok, conf)
    }
}
impl Reader for R2 {
    fn name(&self) -> String {
        format!("R2 sign-keyed 2^{}", self.bits)
    }
    fn cells(&self) -> usize {
        self.cell.len()
    }
    fn reset(&mut self) {
        self.cell.iter_mut().for_each(|c| *c = 0);
    }
    fn predict(&mut self, hist: &[u16], canon: &Canon) -> (Option<u16>, u32) {
        let mut reads = 0;
        for k in (2..=4usize).rev() {
            if hist.len() >= k {
                let (tok, conf) = self.read(k, ctx_key(hist, k, None), &mut reads);
                if conf >= 6 {
                    return (Some(tok), reads);
                }
            }
        }
        if hist.is_empty() {
            return (None, reads);
        }
        let (tok, conf) = self.read(1, ctx_key(hist, 1, None), &mut reads);
        if conf >= 6 {
            return (Some(tok), reads);
        }
        reads += 1;
        if let Some(c) = canon.get(hist[hist.len() - 1]) {
            let (tok2, _) = self.read(1, ctx_key(hist, 1, Some(c)), &mut reads);
            return (Some(tok2), reads);
        }
        (Some(tok), reads)
    }
    fn observe(&mut self, hist: &[u16], _train: bool, _scored: bool) {
        let n = hist.len();
        let cur = hist[n - 1];
        for k in 1..=4usize {
            if n > k {
                let h = ctx_key(&hist[..n - 1], k, None);
                for j in 0..R2_HASHES {
                    let (base, sign) = self.at(k, h, j);
                    for b in 0..12 {
                        let bit = if (cur >> b) & 1 == 1 { 1 } else { -1 };
                        let c = &mut self.cell[base + b];
                        *c = c.saturating_add((sign * bit) as i16);
                    }
                }
            }
        }
    }
}

// ---------- R3: recurrent state read through trained state rows ----------
const R3_TRACES: usize = 6;
const R3_DIM: usize = 64;
const R3_ADDR_BITS: usize = 18;
struct R3 {
    tr: Vec<i32>,
    addr_before: usize,
    row_tok: Vec<u16>,
    row_cnt: Vec<i32>,
}
impl R3 {
    fn new() -> Self {
        R3 {
            tr: vec![0; R3_TRACES * R3_DIM],
            addr_before: 0,
            row_tok: vec![0; 1 << R3_ADDR_BITS],
            row_cnt: vec![0; 1 << R3_ADDR_BITS],
        }
    }
    fn addr(&self) -> usize {
        let mut a = 0usize;
        for j in 0..R3_ADDR_BITS {
            let mut s = 0i64;
            for (d, &x) in self.tr.iter().enumerate() {
                let g = mix((j as u64) << 32 | d as u64);
                s += if g & 1 == 1 { x as i64 } else { -(x as i64) };
            }
            if s > 0 {
                a |= 1 << j;
            }
        }
        a
    }
    fn step(&mut self, tok: u16) {
        for k in 0..R3_TRACES {
            for d in 0..R3_DIM {
                let g = mix(((tok as u64) << 20) | (d as u64) | 0x5EED_0000_0000);
                let code = if g & 1 == 1 { 64 } else { -64 };
                let x = &mut self.tr[k * R3_DIM + d];
                *x = *x - (*x >> k) + code;
            }
        }
    }
}
impl Reader for R3 {
    fn name(&self) -> String {
        "R3 recurrent state rows".into()
    }
    fn cells(&self) -> usize {
        self.row_tok.len() + self.tr.len()
    }
    fn reset(&mut self) {
        self.tr.iter_mut().for_each(|x| *x = 0);
        self.addr_before = 0;
    }
    fn predict(&mut self, _hist: &[u16], _canon: &Canon) -> (Option<u16>, u32) {
        let a = self.addr();
        self.addr_before = a;
        if self.row_cnt[a] > 0 {
            (Some(self.row_tok[a]), 1)
        } else {
            (None, 1)
        }
    }
    fn observe(&mut self, hist: &[u16], train: bool, scored: bool) {
        let cur = hist[hist.len() - 1];
        if train && scored {
            let a = self.addr_before;
            if self.row_cnt[a] == 0 {
                self.row_tok[a] = cur;
                self.row_cnt[a] = 1;
            } else if self.row_tok[a] == cur {
                self.row_cnt[a] += 1;
            } else {
                self.row_cnt[a] -= 1;
            }
        }
        self.step(cur);
    }
}

#[derive(Default, Clone, Copy)]
struct Tally {
    ok: u64,
    of: u64,
    ok_held: u64,
    of_held: u64,
    max_reads: u32,
}

fn run_episode(r: &mut dyn Reader, ep: &Episode, canon: &mut Canon, train: bool, t: &mut Tally) {
    r.reset();
    // computed label for the canonical-key row: earliest earlier position whose next token equals the gold token
    let mut first_prev: HashMap<u16, u16> = HashMap::new();
    for i in 0..ep.toks.len() {
        let sc = ep.score[i];
        if i > 0 {
            let (pred, reads) = r.predict(&ep.toks[..i], canon);
            if sc != 0 {
                t.max_reads = t.max_reads.max(reads);
                let ok = pred == Some(ep.toks[i]);
                if sc == 1 {
                    t.of += 1;
                    t.ok += ok as u64;
                } else {
                    t.of_held += 1;
                    t.ok_held += ok as u64;
                }
                if train {
                    if let Some(&k) = first_prev.get(&ep.toks[i]) {
                        canon.vote(ep.toks[i - 1], k);
                    }
                }
            }
            first_prev.entry(ep.toks[i]).or_insert(ep.toks[i - 1]);
        }
        r.observe(&ep.toks[..=i], train, sc != 0);
    }
}

fn main() {
    let seeds = [20261128u64, 20261205, 20261206];
    let lens = [64usize, 512, 4096];
    let train_n = [2000usize, 200, 20];
    let test_n = [200usize, 50, 8];
    let tasks = [Task::Copy, Task::Induct, Task::Recall, Task::Alias];
    let mut handles = Vec::new();
    for &seed in &seeds {
        handles.push(std::thread::spawn(move || {
            let mut out = Vec::new();
            for &task in &tasks {
                // the run's alias bijection and held-out set
                let mut prng = Rng(mix(seed ^ 0xA11A5));
                let perm = distinct(&mut prng, ALIAS_KEYS as usize, 0, ALIAS_KEYS);
                let heldout: Vec<bool> = (0..ALIAS_KEYS).map(|_| prng.below(10) == 0).collect();
                let mk: Vec<Box<dyn Fn() -> Box<dyn Reader>>> = vec![
                    Box::new(|| Box::new(R1::new())),
                    Box::new(|| Box::new(R2::new(12))),
                    Box::new(|| Box::new(R2::new(16))),
                    Box::new(|| Box::new(R3::new())),
                ];
                for make in &mk {
                    let mut r = make();
                    let mut canon = Canon::new();
                    let mut trng = Rng(mix(seed ^ (task as u64) << 8 ^ 0x7A1Au64));
                    let mut dump = Tally::default();
                    for (li, &len) in lens.iter().enumerate() {
                        for _ in 0..train_n[li] {
                            let ep = gen(task, len, &mut trng, &perm, &heldout, true);
                            run_episode(r.as_mut(), &ep, &mut canon, true, &mut dump);
                        }
                    }
                    let mut erng = Rng(mix(seed ^ (task as u64) << 8 ^ 0x7E57));
                    for (li, &len) in lens.iter().enumerate() {
                        let mut t = Tally::default();
                        for _ in 0..test_n[li] {
                            let ep = gen(task, len, &mut erng, &perm, &heldout, false);
                            run_episode(r.as_mut(), &ep, &mut canon, false, &mut t);
                        }
                        out.push(format!(
                            "{{\"seed\":{},\"task\":\"{}\",\"len\":{},\"reader\":\"{}\",\"ok\":{},\"of\":{},\"ok_heldout\":{},\"of_heldout\":{},\"max_reads\":{},\"cells\":{}}}",
                            seed, task.name(), len, r.name(), t.ok, t.of, t.ok_held, t.of_held, t.max_reads, r.cells()
                        ));
                    }
                }
            }
            out
        }));
    }
    for h in handles {
        for line in h.join().unwrap() {
            println!("{line}");
        }
    }
}
