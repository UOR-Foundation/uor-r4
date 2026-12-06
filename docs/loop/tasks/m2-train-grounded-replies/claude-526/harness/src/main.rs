//! claude-526: stage 2 of the read harness, second run (pair rows, counted codes, DIALOG-X). Questions name a stated fact in other words.
//! Integer only. No softmax, no dense layer, no matrix product. See ../ORDER.md.
use std::collections::HashMap;

const NEG: usize = 8;
const PAIR_BITS: u32 = 14;
const K2_WINDOW: usize = 8;
const RARE: i64 = 64;
const FRAME: i32 = 4; // a token is "frame" once its counter is at or under -FRAME
const FP: i32 = 256; // trained rows are fixed point, 8 fractional bits
const SEP: u16 = 1;
const QO: u16 = 2;
const QC: u16 = 3;
const NT: u16 = 4;
const VOCAB: usize = 4096;
const FUNC_LO: u16 = 16; // 64 function words
const ST_LO: u16 = 80; // statement topic words: 8 topics x 4
const SR_LO: u16 = 112; // statement relation words
const QT_LO: u16 = 144; // question topic words
const QR_LO: u16 = 176; // question relation words
const CONTENT_LO: u16 = 208;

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
        ((self.next() >> 32) * n as u64 >> 32) as u32
    }
    fn content(&mut self) -> u16 {
        CONTENT_LO + self.below(VOCAB as u32 - CONTENT_LO as u32) as u16
    }
    fn func(&mut self) -> u16 {
        FUNC_LO + self.below(64) as u16
    }
}

#[derive(Clone)]
struct Question {
    qc_pos: usize, // index of QC in the stream
    gold: Vec<u16>, // empty = not told
    held_q: bool,
    held_f: bool,
    restated: bool,
    comp: bool, // the same name has a stored fact with the same topic and another relation
    key: (usize, usize),
}
struct Episode {
    toks: Vec<u16>,
    qs: Vec<Question>,
}

fn shuffle(v: &mut Vec<u16>, rng: &mut Rng) {
    for i in (1..v.len()).rev() {
        let j = rng.below(i as u32 + 1) as usize;
        v.swap(i, j);
    }
}

fn gen(len: usize, rng: &mut Rng, train: bool, xmode: bool) -> Episode {
    let n_names = match len {
        64 => 1,
        512 => 2,
        _ => 4,
    };
    let mut names: Vec<u16> = Vec::new();
    while names.len() < n_names {
        let c = rng.content();
        if !names.contains(&c) {
            names.push(c);
        }
    }
    // (name idx, slot) -> (value, times stated, statement pair held out)
    let mut state: HashMap<(usize, usize), (Vec<u16>, u32, bool)> = HashMap::new();
    let mut keys: Vec<(usize, usize)> = Vec::new();
    let mut toks: Vec<u16> = Vec::new();
    let mut qs = Vec::new();
    while toks.len() < len {
        let r = rng.below(100);
        let want_q = r >= 75;
        if r < 40 || (want_q && keys.is_empty()) {
            // fact
            let key = if !keys.is_empty() && rng.below(4) == 0 {
                keys[rng.below(keys.len() as u32) as usize]
            } else {
                (rng.below(n_names as u32) as usize, rng.below(64) as usize)
            };
            let (topic, rel) = (key.1 / 8, key.1 % 8);
            let (a, b) = loop {
                let a = rng.below(4) as usize;
                let b = rng.below(4) as usize;
                if !(train && (a + b + key.1) % 4 == 1) {
                    break (a, b);
                }
            };
            let held_f = (a + b + key.1) % 4 == 1;
            let mut frame = vec![ST_LO + (topic * 4 + a) as u16, SR_LO + (rel * 4 + b) as u16];
            for _ in 0..rng.below(3) {
                frame.push(rng.func());
            }
            shuffle(&mut frame, rng);
            // the name goes anywhere except last (never directly before the value)
            let at = rng.below(frame.len() as u32) as usize;
            frame.insert(at, names[key.0]);
            let vlen = 1 + rng.below(3) as usize;
            let value: Vec<u16> = (0..vlen).map(|_| rng.content()).collect();
            toks.extend_from_slice(&frame);
            toks.extend_from_slice(&value);
            toks.push(SEP);
            let e = state.entry(key).or_insert((Vec::new(), 0, false));
            if e.1 == 0 {
                keys.push(key);
            }
            *e = (value, e.1 + 1, held_f);
        } else if r < 75 {
            // filler
            for _ in 0..4 + rng.below(6) {
                let k = rng.below(10);
                let t = if k < 6 {
                    rng.content()
                } else if k < 8 {
                    rng.func()
                } else {
                    ST_LO + rng.below(128) as u16
                };
                toks.push(t);
            }
            toks.push(SEP);
        } else {
            // question
            let told = rng.below(100) >= 30;
            let key = if told {
                keys[rng.below(keys.len() as u32) as usize]
            } else {
                let mut k;
                loop {
                    k = (rng.below(n_names as u32) as usize, rng.below(64) as usize);
                    if !state.contains_key(&k) {
                        break;
                    }
                }
                k
            };
            let (topic, rel) = (key.1 / 8, key.1 % 8);
            let (a, b) = loop {
                let a = rng.below(4) as usize;
                let b = rng.below(4) as usize;
                if !(train && (a + b + key.1) % 4 == 0) {
                    break (a, b);
                }
            };
            let held_q = (a + b + key.1) % 4 == 0;
            // DIALOG-X: the relation question word of class c, used with topic t, means relation (c + t) mod 8
            let qclass = if xmode { (rel + 8 - topic) % 8 } else { rel };
            let mut q = vec![names[key.0], QT_LO + (topic * 4 + a) as u16, QR_LO + (qclass * 4 + b) as u16];
            for _ in 0..rng.below(3) {
                q.push(rng.func());
            }
            shuffle(&mut q, rng);
            toks.push(QO);
            toks.extend_from_slice(&q);
            toks.push(QC);
            let (gold, restated, held_f) = match state.get(&key) {
                Some((v, n, hf)) => (v.clone(), *n > 1, *hf),
                None => (Vec::new(), false, false),
            };
            let comp = keys.iter().any(|k| k.0 == key.0 && k.1 / 8 == key.1 / 8 && k.1 != key.1);
            qs.push(Question { qc_pos: toks.len() - 1, gold: gold.clone(), held_q, held_f, restated, comp, key });
            if gold.is_empty() {
                toks.push(NT);
            } else {
                toks.extend_from_slice(&gold);
            }
            toks.push(SEP);
        }
    }
    Episode { toks, qs }
}

struct Consts {
    d: usize,
    own: i32,
    margin: i64,
    step: i64,
}

struct Sent {
    toks: Vec<u16>,
    key: Vec<i32>,
    bits: Vec<u64>,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Learn,
    IdOnly,
    Shuffle,
    Oracle,
    K2,
}

struct Reader {
    c: Consts,
    mode: Mode,
    code: Vec<i8>, // VOCAB x d, +1/-1
    rows: Vec<i32>, // VOCAB x d
    cnt: Vec<i32>, // per token: >= 0 "not frame"
    pass_no: u64,
    pairs: bool,
    use_pairs: bool, // pair rows are read and trained (second stage)
    pair_only: bool, // margin steps move pair rows only; token rows are frozen
    pair_tag: Vec<u32>, // tagged pair rows: 0 = free, else pair id + 1
    freq_pass: bool,
    qfreq: Vec<i64>, // how often a token occurred inside a training question
    tfreq: Vec<i64>, // how often a token occurred in the training stream (K2)
    c2: Vec<i32>, // K2 counted codes, fixed point
    calib: Option<Calib>,
    nseen: Vec<i64>,
    sumkey: Vec<i32>, // sum of the keys stored in this episode
    counting: bool,
    damp: i64,
    gain: i64,
    theta: i64,
    theta_h: i32,
    sents: Vec<Sent>,
    rng: Rng,
}

#[derive(Default)]
struct Calib {
    gold_dot: Vec<i64>,
    neg_dot: Vec<i64>,
    gold_ham: Vec<i64>,
    neg_ham: Vec<i64>,
}

fn midpoint(gold: &mut Vec<i64>, neg: &mut Vec<i64>) -> i64 {
    gold.sort();
    neg.sort();
    if gold.is_empty() || neg.is_empty() {
        return 0;
    }
    let g = gold[gold.len() / 100];
    let n = neg[neg.len() - 1 - neg.len() / 100];
    (g + n) / 2
}

struct Elect {
    dot: Option<usize>,
    ham: Option<usize>,
}

impl Reader {
    fn new(c: Consts, mode: Mode, pairs: bool, seed: u64) -> Self {
        let d = c.d;
        let mut code = vec![0i8; VOCAB * d];
        for t in 0..VOCAB {
            for j in 0..d {
                let w = mix(seed ^ ((t as u64) << 20) ^ (j as u64 / 64));
                code[t * d + j] = if (w >> (j % 64)) & 1 == 1 { 1 } else { -1 };
            }
        }
        let nrows = VOCAB + if pairs { 1usize << PAIR_BITS } else { 0 };
        let mut rows = vec![0i32; nrows * d];
        if mode == Mode::Oracle {
            // rows set by hand: a question word carries the codes of its class's statement words;
            // a function word cancels its own code
            for class in 0..16usize {
                for a in 0..4 {
                    let qw = QT_LO as usize + class * 4 + a;
                    for j in 0..d {
                        rows[qw * d + j] -= FP * c.own * code[qw * d + j] as i32;
                    }
                    for b in 0..4 {
                        let sw = ST_LO as usize + class * 4 + b;
                        for j in 0..d {
                            rows[qw * d + j] += FP * c.own * code[sw * d + j] as i32;
                        }
                    }
                }
            }
        }
        Reader { pass_no: 0, pairs, use_pairs: false, pair_only: false, pair_tag: vec![0; if pairs { 1 << PAIR_BITS } else { 0 }], freq_pass: false, qfreq: vec![0; VOCAB], tfreq: vec![0; VOCAB], c2: if mode == Mode::K2 { vec![0; VOCAB * d] } else { Vec::new() }, calib: None, nseen: vec![0; nrows], sumkey: vec![0; d], counting: false, damp: 1, gain: 0, rows, cnt: vec![0; VOCAB], theta: 0, theta_h: 0, sents: Vec::new(), rng: Rng(seed ^ 0xABCD), code, c, mode }
    }
    /// Row indices a question addresses: one per token, and (with pair rows) one per unordered
    /// pair of its frequent question tokens.
    fn feats(&self, q: &[u16]) -> Vec<usize> {
        // a token seen in fewer than RARE training questions has no row (its own code still matches)
        let mut f: Vec<usize> = q.iter().map(|&t| t as usize).filter(|&t| self.qfreq[t] >= RARE || self.mode == Mode::Oracle).collect();
        if self.use_pairs {
            for id in self.pair_ids(q) {
                if let Some(slot) = self.pair_slot(id) {
                    if self.pair_tag[slot] == id + 1 {
                        f.push(VOCAB + slot);
                    }
                }
            }
        }
        f
    }
    /// Pairs are formed among a question's frequent tokens that the counter does not call frame.
    fn pair_ids(&self, q: &[u16]) -> Vec<u32> {
        let fq: Vec<u16> = q.iter().copied().filter(|&t| self.qfreq[t as usize] >= RARE && self.cnt[t as usize] > -FRAME).collect();
        let mut v = Vec::new();
        for i in 0..fq.len() {
            for j in i + 1..fq.len() {
                v.push((fq[i].min(fq[j]) as u32) << 12 | fq[i].max(fq[j]) as u32);
            }
        }
        v
    }
    /// The pair's row (its own, or the first free one within 16 probes).
    fn pair_slot(&self, id: u32) -> Option<usize> {
        let mask = (1usize << PAIR_BITS) - 1;
        let h = (mix(id as u64) >> 20) as usize;
        (0..16).map(|k| (h + k) & mask).find(|&s| self.pair_tag[s] == id + 1 || self.pair_tag[s] == 0)
    }
    fn intern_pairs(&mut self, q: &[u16]) {
        for id in self.pair_ids(q) {
            if let Some(slot) = self.pair_slot(id) {
                self.pair_tag[slot] = id + 1;
            }
        }
    }
    /// The code a token contributes to a stored key.
    fn key_add(&self, key: &mut [i32], t: usize) {
        let d = self.c.d;
        if self.mode == Mode::K2 {
            let idw = if self.tfreq[t] < RARE { FP * self.c.own } else { 0 };
            for j in 0..d {
                key[j] += self.c2[t * d + j] + idw * self.code[t * d + j] as i32;
            }
        } else {
            for j in 0..d {
                key[j] += self.code[t * d + j] as i32;
            }
        }
    }
    fn value_start(&self, toks: &[u16]) -> usize {
        let mut i = toks.len();
        while i > 0 && self.cnt[toks[i - 1] as usize] >= 0 {
            i -= 1;
        }
        i
    }
    fn store(&mut self, toks: &[u16]) {
        let d = self.c.d;
        let vs = self.value_start(toks);
        let mut key = vec![0i32; d];
        for &t in &toks[..vs] {
            self.key_add(&mut key, t as usize);
        }
        let first = toks.first().map(|&t| t as usize).unwrap_or(0);
        let mut bits = vec![0u64; d / 64];
        for j in 0..d {
            let pos = if key[j] != 0 { key[j] > 0 } else { self.code[first * d + j] > 0 };
            if pos {
                bits[j / 64] |= 1 << (j % 64);
            }
        }
        for j in 0..d {
            self.sumkey[j] += key[j];
        }
        self.sents.push(Sent { toks: toks.to_vec(), key, bits });
    }
    fn qvec(&self, q: &[u16]) -> Vec<i32> {
        let d = self.c.d;
        let mut v = vec![0i32; d];
        if self.mode == Mode::K2 {
            for &t in q {
                self.key_add(&mut v, t as usize);
            }
            return v;
        }
        for &t in q {
            let t = t as usize;
            let idw = if self.cnt[t] > -FRAME { FP * self.c.own } else { 0 };
            for j in 0..d {
                v[j] += idw * self.code[t * d + j] as i32;
            }
        }
        for f in self.feats(q) {
            for j in 0..d {
                v[j] += self.rows[f * d + j];
            }
        }
        v
    }
    fn scores(&self, qv: &[i32]) -> (Vec<i64>, Vec<i32>) {
        let d = self.c.d;
        let mut qb = vec![0u64; d / 64];
        for j in 0..d {
            if qv[j] > 0 {
                qb[j / 64] |= 1 << (j % 64);
            }
        }
        let mut dots = Vec::with_capacity(self.sents.len());
        let mut hams = Vec::with_capacity(self.sents.len());
        for s in &self.sents {
            let mut acc = 0i64;
            for j in 0..d {
                acc += qv[j] as i64 * s.key[j] as i64;
            }
            dots.push(if self.mode == Mode::K2 { acc / (FP as i64 * FP as i64) } else { acc / FP as i64 });
            let mut h = 0u32;
            for w in 0..d / 64 {
                h += (qb[w] ^ s.bits[w]).count_ones();
            }
            hams.push(d as i32 - 2 * h as i32);
        }
        (dots, hams)
    }
    fn elect(&self, q: &[u16]) -> Elect {
        let (dots, hams) = self.scores(&self.qvec(q));
        Elect { dot: (0..dots.len()).rev().find(|&i| dots[i] >= self.theta), ham: (0..hams.len()).rev().find(|&i| hams[i] >= self.theta_h) }
    }
    fn answer(&self, idx: Option<usize>) -> Vec<u16> {
        match idx {
            None => Vec::new(),
            Some(i) => {
                let t = &self.sents[i].toks;
                t[self.value_start(t)..].to_vec()
            }
        }
    }
    /// Move the score of sentence `si` by `need` (signed) in one step: the smallest change of the
    /// question tokens' rows and of the threshold that does it. Integer division only.
    /// H-oracle on DIALOG-X: the pair row of (topic question word, relation question word)
    /// holds the codes of the slot's statement words. Needs qfreq and cnt (one training pass).
    fn set_oracle_x(&mut self) {
        let d = self.c.d;
        self.rows.iter_mut().for_each(|x| *x = 0);
        self.use_pairs = true;
        let mut shared = 0;
        let mut seen = std::collections::HashSet::new();
        for topic in 0..8usize {
            for class in 0..8usize {
                let rel = (class + topic) % 8;
                for a in 0..4 {
                    for b in 0..4 {
                        let q = [QT_LO + (topic * 4 + a) as u16, QR_LO + (class * 4 + b) as u16];
                        self.intern_pairs(&q);
                        let f = self.feats(&q);
                        if f.len() != 3 {
                            continue;
                        }
                        if !seen.insert(f[2]) {
                            shared += 1;
                        }
                        for x in 0..4 {
                            for sw in [ST_LO as usize + topic * 4 + x, SR_LO as usize + rel * 4 + x] {
                                for j in 0..d {
                                    self.rows[f[2] * d + j] += FP * self.c.own * self.code[sw * d + j] as i32;
                                }
                            }
                        }
                    }
                }
            }
        }
        eprintln!("oracle-x: {} of 1024 question pairs share a row", shared);
    }
    fn finish_count(&mut self) {
        let d = self.c.d;
        if self.mode != Mode::Learn && self.mode != Mode::Shuffle {
            return;
        }
        for t in 0..self.nseen.len() {
            let n = self.nseen[t] + self.c.step; // step = count smoothing: rarely seen tokens shrink to zero
            for j in 0..d {
                self.rows[t * d + j] = (self.gain * self.rows[t * d + j] as i64 / n) as i32;
            }
        }
    }
    fn bump(&mut self, q: &[u16], si: usize, need: i64, learn_rows: bool) {
        let d = self.c.d;
        let knorm: i64 = self.sents[si].key.iter().map(|&k| k as i64 * k as i64).sum();
        let bias = d as i64;
        let mut feats = self.feats(q);
        if self.pair_only {
            feats.retain(|&f| f >= VOCAB);
        }
        let norm = if learn_rows { feats.len() as i64 * knorm + bias } else { bias };
        let tau = need * FP as i64 / (norm.max(1) * self.damp); // fixed point
        if learn_rows {
            for t in feats {
                for j in 0..d {
                    self.rows[t * d + j] += (tau * self.sents[si].key[j] as i64) as i32;
                }
            }
        }
        self.theta -= tau * bias / FP as i64;
    }
    fn learn(&mut self, q: &[u16], ans: &[u16]) {
        if self.freq_pass {
            for &t in q {
                self.qfreq[t as usize] += 1;
            }
            return;
        }
        if self.use_pairs && self.calib.is_none() {
            self.intern_pairs(q);
        }
        let told = ans != [NT];
        // pointer label: the latest stated sentence that ends with the gold answer
        let label = if told { (0..self.sents.len()).rev().find(|&i| { let t = &self.sents[i].toks; t.len() > ans.len() && t[t.len() - ans.len()..] == *ans }) } else { None };
        if told && label.is_none() {
            return;
        }
        if let Some(g) = label {
            let toks = self.sents[g].toks.clone();
            let cut = toks.len() - ans.len();
            for &t in &toks[cut..] {
                self.cnt[t as usize] += 1;
            }
            for &t in &toks[..cut] {
                if !q.contains(&t) {
                    self.cnt[t as usize] -= 1;
                }
            }
        }
        let n = self.sents.len();
        let g = match (label, self.mode) {
            (Some(g), Mode::Shuffle) if n > 1 => {
                let mut r = self.rng.below(n as u32 - 1) as usize;
                if r >= g {
                    r += 1;
                }
                Some(r)
            }
            (l, _) => l,
        };
        if self.counting {
            // count phase: each question token's row accumulates the labelled key minus the mean
            // of the other stored keys (what any sentence would have given)
            if let (Some(g), true) = (g, n > 1 && (self.mode == Mode::Learn || self.mode == Mode::Shuffle)) {
                let d = self.c.d;
                // tokens the question repeats are matched by their own code, not by association:
                // take them out of the key that is counted
                let mut kres: Vec<i32> = self.sents[g].key.clone();
                let vs = self.value_start(&self.sents[g].toks);
                for &st in &self.sents[g].toks[..vs] {
                    if q.contains(&st) {
                        for j in 0..d {
                            kres[j] -= self.code[st as usize * d + j] as i32;
                        }
                    }
                }
                for t in self.feats(q) {
                    self.nseen[t] += 1;
                    for j in 0..d {
                        let kg = self.sents[g].key[j];
                        self.rows[t * d + j] += FP * kres[j] - FP * (self.sumkey[j] - kg) / (n as i32 - 1);
                    }
                }
            }
            return;
        }
        let (dots, hams) = self.scores(&self.qvec(q));
        let lo = match g {
            Some(g) => g + 1,
            None => 0,
        };
        if let Some(c) = self.calib.as_mut() {
            // calibration: nothing changes; record the labelled score and the highest score that
            // must stay under the threshold
            if let Some(g) = g {
                c.gold_dot.push(dots[g]);
                c.gold_ham.push(hams[g] as i64);
            }
            if let Some(m) = (lo..n).map(|i| dots[i]).max() {
                c.neg_dot.push(m);
            }
            if let Some(m) = (lo..n).map(|i| hams[i] as i64).max() {
                c.neg_ham.push(m);
            }
            return;
        }
        let learn_rows = self.mode == Mode::Learn || self.mode == Mode::Shuffle;
        if !learn_rows {
            return;
        }
        if let Some(g) = g {
            if dots[g] < self.theta + self.c.margin {
                self.bump(q, g, self.theta + self.c.margin - dots[g], learn_rows);
            }
        }
        // push down the sentences that must stay under the threshold: every later one for a told
        // question, every one for a not-told question; the NEG highest violators, highest first
        let mut viol: Vec<usize> = (lo..n).filter(|&i| dots[i] > self.theta - self.c.margin).collect();
        viol.sort_by_key(|&i| std::cmp::Reverse(dots[i]));
        viol.truncate(NEG);
        let theta0 = self.theta;
        for w in viol {
            self.bump(q, w, theta0 - self.c.margin - dots[w], learn_rows);
        }
    }
    /// K2: add the codes of the tokens within K2_WINDOW positions to each token's counter.
    fn k2_count(&mut self, toks: &[u16], acc: &mut [i32]) {
        let d = self.c.d;
        let ok = |t: u16| t >= FUNC_LO;
        for i in 0..toks.len() {
            if !ok(toks[i]) {
                continue;
            }
            let t = toks[i] as usize;
            self.tfreq[t] += 1;
            let lo = i.saturating_sub(K2_WINDOW);
            let hi = (i + K2_WINDOW + 1).min(toks.len());
            for u in lo..hi {
                if u == i || !ok(toks[u]) {
                    continue;
                }
                let c = &self.code[toks[u] as usize * d..(toks[u] as usize + 1) * d];
                let a = &mut acc[t * d..(t + 1) * d];
                for j in 0..d {
                    a[j] += c[j] as i32;
                }
            }
        }
    }
    fn k2_finish(&mut self, acc: &[i32]) {
        let d = self.c.d;
        let mut mean = vec![0i64; d];
        let mut m = 0i64;
        for t in 0..VOCAB {
            if self.tfreq[t] >= RARE {
                m += 1;
                let w = (2 * K2_WINDOW) as i64 * self.tfreq[t];
                for j in 0..d {
                    let v = FP as i64 * self.c.own as i64 * acc[t * d + j] as i64 * 16 / w;
                    self.c2[t * d + j] = v as i32;
                    mean[j] += v;
                }
            }
        }
        for t in 0..VOCAB {
            if self.tfreq[t] >= RARE {
                for j in 0..d {
                    self.c2[t * d + j] -= (mean[j] / m.max(1)) as i32;
                }
            }
        }
    }
}

#[derive(Default, Clone)]
struct Cell {
    n: u64,
    dot: u64,
    ham: u64,
}
const NCAT: usize = 10;
const CATS: [&str; NCAT] = ["told_seen", "held_q", "held_f", "held_both", "multi", "restated", "not_told", "told_all", "comp_told_seenq", "comp_nt_seenq"];
#[derive(Default)]
struct Tally {
    cat: [Cell; NCAT],
    elect_dot: u64,
    elect_ham: u64,
    swap_n: u64,
    swap_hit: u64,
    swap_hit_ham: u64,
    blind: u64,
    max_reads: usize,
}

fn cats_of(q: &Question) -> Vec<usize> {
    if q.gold.is_empty() {
        return if q.comp && !q.held_q { vec![6, 9] } else { vec![6] };
    }
    let mut v = vec![7];
    v.push(match (q.held_q, q.held_f) {
        (false, false) => 0,
        (true, false) => 1,
        (false, true) => 2,
        (true, true) => 3,
    });
    if q.gold.len() > 1 {
        v.push(4);
    }
    if q.restated {
        v.push(5);
    }
    if q.comp && !q.held_q {
        v.push(8);
    }
    v
}

fn run(r: &mut Reader, ep: &Episode, train: bool, t: &mut Tally) {
    r.sents.clear();
    r.sumkey.iter_mut().for_each(|x| *x = 0);
    let mut cur: Vec<u16> = Vec::new();
    let mut qi = 0;
    let mut i = 0;
    let mut prev_q: Option<(Vec<u16>, (usize, usize))> = None;
    while i < ep.toks.len() {
        let tok = ep.toks[i];
        if tok == QO {
            let mut q = Vec::new();
            i += 1;
            while ep.toks[i] != QC {
                q.push(ep.toks[i]);
                i += 1;
            }
            // i is at QC; the answer runs to the next SEP
            let mut ans = Vec::new();
            let mut k = i + 1;
            while ep.toks[k] != SEP {
                ans.push(ep.toks[k]);
                k += 1;
            }
            let meta = &ep.qs[qi];
            debug_assert_eq!(meta.qc_pos, i);
            qi += 1;
            if train {
                r.learn(&q, &ans);
            } else {
                let e = r.elect(&q);
                let (ad, ah) = (r.answer(e.dot), r.answer(e.ham));
                t.max_reads = t.max_reads.max(r.sents.len());
                for c in cats_of(meta) {
                    t.cat[c].n += 1;
                    t.cat[c].dot += (ad == meta.gold) as u64;
                    t.cat[c].ham += (ah == meta.gold) as u64;
                }
                if !meta.gold.is_empty() {
                    let g = (0..r.sents.len()).rev().find(|&s| { let st = &r.sents[s].toks; st.len() > meta.gold.len() && st[st.len() - meta.gold.len()..] == meta.gold[..] });
                    t.elect_dot += (e.dot == g && g.is_some()) as u64;
                    t.elect_ham += (e.ham == g && g.is_some()) as u64;
                    t.blind += (g.is_some() && g == r.sents.len().checked_sub(1)) as u64;
                    if let Some((pq, pk)) = &prev_q {
                        if *pk != meta.key {
                            t.swap_n += 1;
                            let se = r.elect(pq);
                            t.swap_hit += (se.dot == g && g.is_some()) as u64;
                            t.swap_hit_ham += (se.ham == g && g.is_some()) as u64;
                        }
                    }
                    prev_q = Some((q.clone(), meta.key));
                }
            }
            i = k + 1; // past the answer's SEP; the answer is not stored as a sentence
            continue;
        }
        if tok == SEP {
            if !cur.is_empty() {
                r.store(&cur);
                cur.clear();
            }
        } else {
            cur.push(tok);
        }
        i += 1;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let get = |name: &str, def: i64| -> i64 { args.iter().position(|a| a == name).map(|p| args[p + 1].parse().unwrap()).unwrap_or(def) };
    let d = get("--d", 4096) as usize;
    let own = get("--own", 4) as i32;
    let margin = get("--margin", 4096);
    let step = get("--step", 64);
    let min_cat = get("--min-cat", 200) as u64;
    let passes = get("--passes", 6);
    let gain = get("--gain", 16);
    let anneal = get("--anneal", 4);
    let pair_passes = get("--pair-passes", 16);
    let seeds: Vec<u64> = match args.iter().position(|a| a == "--seeds") {
        Some(p) => args[p + 1].split(',').map(|s| s.parse().unwrap()).collect(),
        None => vec![20261128, 20261205, 20261206],
    };
    let only = |flag: &str| -> Option<Vec<String>> { args.iter().position(|a| a == flag).map(|p| args[p + 1].split(',').map(|x| x.to_string()).collect()) };
    let (only_tasks, only_readers) = (only("--tasks"), only("--readers"));
    let lens = [64usize, 512, 4096];
    let mut jobs = Vec::new();
    for (task, xmode) in [("DIALOG", false), ("DIALOG-X", true)] {
        for &seed in &seeds {
            for (mode, pairs, name) in [(Mode::Learn, false, "H-dot"), (Mode::Learn, true, "H2"), (Mode::K2, false, "K2"), (Mode::IdOnly, false, "H-id"), (Mode::Shuffle, true, "H-shuf"), (Mode::Oracle, false, "H-oracle")] {
                let pairs = pairs || (mode == Mode::Oracle && xmode);
                if only_tasks.as_ref().map_or(false, |v| !v.iter().any(|x| x == task)) || only_readers.as_ref().map_or(false, |v| !v.iter().any(|x| x == name)) {
                    continue;
                }
                jobs.push((task, xmode, seed, mode, pairs, name));
            }
        }
    }
    let handles: Vec<_> = jobs
        .into_iter()
        .map(|(task, xmode, seed, mode, pairs, name)| {
            std::thread::spawn(move || {
                let mut out = Vec::new();
                let mut r = Reader::new(Consts { d, own, margin, step }, mode, pairs, seed);
                let mut sink = Tally::default();
                r.gain = gain;
                let train_pass = |r: &mut Reader, sink: &mut Tally, k2acc: Option<&mut Vec<i32>>| {
                    // calibration reads a fresh draw from the training distribution
                    let mut rng = Rng(mix(seed ^ if r.calib.is_some() { 0xCA11B } else if r.freq_pass { 0x7121 } else { 0x7121 + 0x1000 * r.pass_no }));
                    r.pass_no += 1;
                    let mut k2acc = k2acc;
                    for (len, n) in [(64usize, 2000), (512, 200), (4096, 20)] {
                        for _ in 0..n {
                            let ep = gen(len, &mut rng, true, xmode);
                            match k2acc.as_mut() {
                                Some(acc) => r.k2_count(&ep.toks, acc),
                                None => run(r, &ep, true, sink),
                            }
                        }
                    }
                };
                let learns = mode == Mode::Learn || mode == Mode::Shuffle;
                if learns || pairs {
                    r.freq_pass = true;
                    train_pass(&mut r, &mut sink, None);
                    r.freq_pass = false;
                }
                if mode == Mode::K2 {
                    let mut acc = vec![0i32; VOCAB * d];
                    train_pass(&mut r, &mut sink, Some(&mut acc));
                    r.k2_finish(&acc);
                }
                for pass in 0..if learns { passes } else { 1 } {
                    r.counting = pass == 0;
                    r.damp = if pass + 2 >= passes && passes > 3 { anneal } else { 1 };
                    if pass == 1 {
                        r.finish_count();
                    }
                    train_pass(&mut r, &mut sink, None);
                }
                if pairs && learns {
                    // second stage: token rows frozen, pair rows learn what is still violated
                    r.use_pairs = true;
                    r.pair_only = true;
                    for pass in 0..pair_passes {
                        r.damp = if pass + 2 >= pair_passes { anneal } else { 1 };
                        train_pass(&mut r, &mut sink, None);
                    }
                }
                if mode == Mode::Oracle && xmode {
                    r.set_oracle_x();
                }
                // calibration: thresholds from recorded scores, nothing else changes
                r.counting = false;
                r.calib = Some(Calib::default());
                train_pass(&mut r, &mut sink, None);
                let mut c = r.calib.take().unwrap();
                r.theta = midpoint(&mut c.gold_dot, &mut c.neg_dot);
                r.theta_h = midpoint(&mut c.gold_ham, &mut c.neg_ham) as i32;
                for len in lens {
                    // the test draw is fixed before any reader is scored: episodes are added
                    // until every category has min_cat questions
                    let mut rng = Rng(mix(seed ^ 0x7E57 ^ len as u64));
                    let base = match len {
                        64 => 400,
                        512 => 100,
                        _ => 16,
                    };
                    let mut eps = Vec::new();
                    let mut counts = [0u64; NCAT];
                    while eps.len() < base || counts.iter().any(|&c| c < min_cat) {
                        let ep = gen(len, &mut rng, false, xmode);
                        for q in &ep.qs {
                            for c in cats_of(q) {
                                counts[c] += 1;
                            }
                        }
                        eps.push(ep);
                    }
                    let mut t = Tally::default();
                    for ep in &eps {
                        run(&mut r, ep, false, &mut t);
                    }
                    let told = t.cat[7].n.max(1);
                    for (ci, cname) in CATS.iter().enumerate() {
                        out.push(format!(
                            "{{\"task\":\"{}\",\"reader\":\"{}\",\"seed\":{},\"len\":{},\"cat\":\"{}\",\"n\":{},\"dot\":{},\"ham\":{},\"episodes\":{}}}",
                            task, name, seed, len, cname, t.cat[ci].n, t.cat[ci].dot, t.cat[ci].ham, eps.len()
                        ));
                    }
                    out.push(format!(
                        "{{\"task\":\"{}\",\"reader\":\"{}\",\"seed\":{},\"len\":{},\"cat\":\"_summary\",\"told\":{},\"elect_dot\":{},\"elect_ham\":{},\"swap_n\":{},\"swap_hit\":{},\"swap_hit_ham\":{},\"blind\":{},\"max_reads\":{},\"theta\":{},\"theta_h\":{},\"d\":{},\"own\":{},\"margin\":{},\"step\":{}}}",
                        task, name, seed, len, told, t.elect_dot, t.elect_ham, t.swap_n, t.swap_hit, t.swap_hit_ham, t.blind, t.max_reads, r.theta, r.theta_h, d, own, margin, step
                    ));
                }
                out
            })
        })
        .collect();
    for h in handles {
        for line in h.join().unwrap() {
            println!("{}", line);
        }
    }
}
