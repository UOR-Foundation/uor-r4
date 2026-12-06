//! claude-527: READ-MATH test T1 on the M2 v4 wording tables with counted token codes.
//! An instrument outside any model. Integer counts, sign codes, bit agreement. No softmax.
//!
//! ```text
//! claude527-census run --tokenizer T.json --tokens S.tokens.u16 [--header 64] --attrs 12..48 \
//!     --seeds 20261128,20261205,20261206 --out run.jsonl [--shuffle-stream SEED] [--window 4]
//!     [--top 256] [--n 4096] [--min-cell 2000] [--ks 8,36]
//! claude527-census selftest
//! ```
mod tables;

use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::io::Write as _;
use tables::*;

type Res<T> = Result<T, String>;

#[derive(Clone)]
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn mix(a: u64, b: u64) -> u64 {
    Rng(a ^ b.wrapping_mul(0xD6E8_FEB8_6659_FD93)).next()
}

/// A sign code of `n` bits as `n / 64` words.
type Code = Vec<u64>;

fn random_code(seed: u64, words: usize) -> Code {
    let mut r = Rng(seed);
    (0..words).map(|_| r.next()).collect()
}

fn agree(a: &Code, b: &Code) -> u32 {
    a.iter().zip(b).map(|(x, y)| (!(x ^ y)).count_ones()).sum()
}

fn add_code(acc: &mut [i64], code: &Code, w: i64) {
    for (wi, &bits) in code.iter().enumerate() {
        let base = wi * 64;
        for b in 0..64 {
            acc[base + b] += if (bits >> b) & 1 == 1 { w } else { -w };
        }
    }
}

fn sign_code(acc: &[i64], tie_seed: u64) -> Code {
    let tie = random_code(tie_seed, acc.len() / 64);
    (0..acc.len() / 64)
        .map(|wi| {
            let mut bits = 0u64;
            for b in 0..64 {
                let v = acc[wi * 64 + b];
                let one = if v == 0 { (tie[wi] >> b) & 1 == 1 } else { v > 0 };
                if one {
                    bits |= 1 << b;
                }
            }
            bits
        })
        .collect()
}

fn isqrt(v: u64) -> u64 {
    let mut x = (v as f64).sqrt() as u64;
    while x * x > v {
        x -= 1;
    }
    while (x + 1) * (x + 1) <= v {
        x += 1;
    }
    x
}

// ---------------------------------------------------------------- wordings

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Form {
    Noun(usize),
    Verb,
}

struct Wording {
    attr: usize,
    form: Form,
    /// Ask group 0..4 (noun question, verb question, noun request, verb request); 0 for statements.
    group: usize,
    text: String,
    /// Counted tokens (not among the most frequent), as indices into the target list.
    toks: Vec<usize>,
}

fn please_forms(core: &str) -> [String; 3] {
    let mut c = core.chars();
    let first = c.next().map(|f| f.to_ascii_lowercase()).unwrap_or_default();
    [format!("{core}."), format!("{core}, please."), format!("Please {first}{}.", c.as_str())]
}

fn strip_value(t: &str) -> String {
    let s = t.replace("{V}", " ");
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    s.replace(" .", ".").replace(" ,", ",")
}

fn statements(a: usize) -> Vec<(Form, String)> {
    let at = &ATTRS_V4[a];
    let mut out = Vec::new();
    for f in FACT_FRAMES_V4.iter().chain(UPDATE_FRAMES_V4) {
        for (j, n) in at.nouns.iter().enumerate() {
            out.push((Form::Noun(j), strip_value(&f.replace("{N}", n))));
        }
    }
    for f in at.facts.iter().chain(std::iter::once(&at.update)) {
        out.push((Form::Verb, strip_value(f)));
    }
    out
}

fn asks(a: usize) -> Vec<(usize, Form, String)> {
    let at = &ATTRS_V4[a];
    let mut out = Vec::new();
    for f in QUESTION_FRAMES_V4 {
        for (j, n) in at.nouns.iter().enumerate() {
            out.push((0, Form::Noun(j), f.replace("{N}", n)));
        }
    }
    for q in at.questions {
        out.push((1, Form::Verb, q.to_owned()));
    }
    for f in REQUEST_FRAMES_V4 {
        for (j, n) in at.nouns.iter().enumerate() {
            for p in please_forms(&f.replace("{N}", n)) {
                out.push((2, Form::Noun(j), p));
            }
        }
    }
    for p in please_forms(at.request) {
        out.push((3, Form::Verb, p));
    }
    out
}

// ---------------------------------------------------------------- the census

struct Setup {
    /// Target token ids (every token of every wording), sorted.
    targets: Vec<u32>,
    /// `targets[i]` is among the `top` most frequent tokens of the stream.
    frequent: Vec<bool>,
    stmts: Vec<Wording>,
    asks: Vec<Wording>,
}

fn build_setup(enc: &dyn Fn(&str) -> Vec<u32>, top: &BTreeSet<u32>) -> Setup {
    let mut raw_s = Vec::new();
    let mut raw_a = Vec::new();
    let mut ids = BTreeSet::new();
    for a in 0..ATTRS_V4.len() {
        for (form, text) in statements(a) {
            let t = enc(&text);
            ids.extend(t.iter().copied());
            raw_s.push((a, form, 0usize, text, t));
        }
        for (group, form, text) in asks(a) {
            let t = enc(&text);
            ids.extend(t.iter().copied());
            raw_a.push((a, form, group, text, t));
        }
    }
    let targets: Vec<u32> = ids.into_iter().collect();
    let index: HashMap<u32, usize> = targets.iter().enumerate().map(|(i, &t)| (t, i)).collect();
    let frequent: Vec<bool> = targets.iter().map(|t| top.contains(t)).collect();
    let conv = |v: Vec<(usize, Form, usize, String, Vec<u32>)>| -> Vec<Wording> {
        v.into_iter()
            .map(|(attr, form, group, text, t)| {
                let mut toks: Vec<usize> = t.iter().map(|x| index[x]).filter(|&i| !frequent[i]).collect();
                toks.sort_unstable();
                toks.dedup();
                Wording { attr, form, group, text, toks }
            })
            .collect()
    };
    Setup { stmts: conv(raw_s), asks: conv(raw_a), targets, frequent }
}

struct Counts {
    vocab: usize,
    unigram: Vec<u64>,
    /// `[target][side][ctx]`, side 0 = left neighbours, 1 = right.
    table: Vec<u32>,
}

fn count_stream(stream: &[u16], vocab: usize, targets: &[u32], window: usize) -> Counts {
    let mut unigram = vec![0u64; vocab];
    for &t in stream {
        unigram[t as usize] += 1;
    }
    let mut slot = vec![u32::MAX; vocab];
    for (i, &t) in targets.iter().enumerate() {
        if (t as usize) < vocab {
            slot[t as usize] = i as u32;
        }
    }
    let mut table = vec![0u32; targets.len() * 2 * vocab];
    for (p, &t) in stream.iter().enumerate() {
        let s = slot[t as usize];
        if s == u32::MAX {
            continue;
        }
        let base = s as usize * 2 * vocab;
        for d in 1..=window {
            if p >= d {
                let c = stream[p - d] as usize;
                table[base + c] = table[base + c].saturating_add(1);
            }
            if p + d < stream.len() {
                let c = stream[p + d] as usize;
                table[base + vocab + c] = table[base + vocab + c].saturating_add(1);
            }
        }
    }
    Counts { vocab, unigram, table }
}

fn top_tokens(unigram: &[u64], top: usize) -> BTreeSet<u32> {
    let mut order: Vec<u32> = (0..unigram.len() as u32).collect();
    order.sort_by(|&a, &b| unigram[b as usize].cmp(&unigram[a as usize]).then(a.cmp(&b)));
    order.into_iter().take(top).collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    K0,
    K2,
    K2w,
    K3,
}
impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::K0 => "K0",
            Kind::K2 => "K2",
            Kind::K2w => "K2w",
            Kind::K3 => "K3",
        }
    }
}

const CODE_SEED: u64 = 0x5275_2752_7527_0001;
/// A target with fewer counted neighbours than this keeps its K0 code.
const MIN_NEIGHBOURS: u64 = 16;

fn counted_codes(kind: Kind, counts: &Counts, top: &BTreeSet<u32>, targets: &[u32], words: usize) -> (Vec<Code>, usize) {
    let n = words * 64;
    let vocab = counts.vocab;
    let total: u64 = (0..vocab as u32).filter(|c| !top.contains(c)).map(|c| counts.unigram[c as usize]).sum();
    let threads = std::thread::available_parallelism().map_or(4, |p| p.get());
    let mut out: Vec<(Code, bool)> = vec![(Vec::new(), false); targets.len()];
    let chunk = targets.len().div_ceil(threads).max(1);
    std::thread::scope(|sc| {
        for (ci, part) in out.chunks_mut(chunk).enumerate() {
            let counts = &counts;
            sc.spawn(move || {
                for (off, slot) in part.iter_mut().enumerate() {
                    let ti = ci * chunk + off;
                    let mut acc = vec![0i64; n];
                    let mut seen = 0u64;
                    for side in 0..2usize {
                        let row = &counts.table[(ti * 2 + side) * vocab..(ti * 2 + side + 1) * vocab];
                        let tot: u64 = (0..vocab).filter(|&c| !top.contains(&(c as u32))).map(|c| row[c] as u64).sum();
                        seen += tot;
                        if tot == 0 || total == 0 {
                            continue;
                        }
                        for c in 0..vocab {
                            if top.contains(&(c as u32)) {
                                continue;
                            }
                            let exp = tot as f64 * counts.unigram[c] as f64 / total as f64;
                            let w: i64 = match kind {
                                Kind::K2 => row[c] as i64 - exp.round() as i64,
                                Kind::K2w => {
                                    let x = row[c] as f64 - exp;
                                    if x > 0.0 {
                                        ((x * 16.0) as u64 / isqrt((exp.max(1.0)) as u64).max(1)) as i64
                                    } else {
                                        0
                                    }
                                }
                                _ => unreachable!(),
                            };
                            if w != 0 {
                                add_code(&mut acc, &random_code(mix(CODE_SEED, (c * 2 + side) as u64 + 1), words), w);
                            }
                        }
                    }
                    *slot = if seen < MIN_NEIGHBOURS {
                        (random_code(mix(CODE_SEED ^ 0xA0, targets[ti] as u64), words), true)
                    } else {
                        (sign_code(&acc, mix(CODE_SEED ^ 0x71, targets[ti] as u64)), false)
                    };
                }
            });
        }
    });
    let fallback = out.iter().filter(|o| o.1).count();
    (out.into_iter().map(|o| o.0).collect(), fallback)
}

fn codes_for(
    kind: Kind,
    counts: &Counts,
    top: &BTreeSet<u32>,
    targets: &[u32],
    words: usize,
    text_of: &dyn Fn(u32) -> String,
) -> (Vec<Code>, usize) {
    match kind {
        Kind::K0 => (targets.iter().map(|&t| random_code(mix(CODE_SEED ^ 0xA0, t as u64), words)).collect(), 0),
        Kind::K2 | Kind::K2w => counted_codes(kind, counts, top, targets, words),
        Kind::K3 => {
            let codes = targets
                .iter()
                .map(|&t| {
                    let s: Vec<char> = format!("^{}$", text_of(t).to_lowercase().replace(' ', "_")).chars().collect();
                    let mut acc = vec![0i64; words * 64];
                    for g in s.windows(3) {
                        let h = g.iter().fold(0xC3u64, |h, &c| mix(h, c as u64));
                        add_code(&mut acc, &random_code(mix(CODE_SEED ^ 0x33, h), words), 1);
                    }
                    sign_code(&acc, mix(CODE_SEED ^ 0x34, t as u64))
                })
                .collect();
            (codes, 0)
        }
    }
}

/// Scored-set score of every (ask, statement) pair: sum over ask tokens of the best bit
/// agreement with any statement token.
fn score_matrix(setup: &Setup, codes: &[Code]) -> Vec<u32> {
    let t = setup.targets.len();
    let mut ag = vec![0u32; t * t];
    for i in 0..t {
        if setup.frequent[i] {
            continue;
        }
        for j in i..t {
            if setup.frequent[j] {
                continue;
            }
            let a = agree(&codes[i], &codes[j]);
            ag[i * t + j] = a;
            ag[j * t + i] = a;
        }
    }
    let ns = setup.stmts.len();
    let mut out = vec![0u32; setup.asks.len() * ns];
    for (qi, q) in setup.asks.iter().enumerate() {
        for (si, s) in setup.stmts.iter().enumerate() {
            let mut sum = 0u32;
            for &a in &q.toks {
                sum += s.toks.iter().map(|&b| ag[a * t + b]).max().unwrap_or(0);
            }
            out[qi * ns + si] = sum;
        }
    }
    out
}

fn shares(q: &Wording, s: &Wording) -> bool {
    q.toks.iter().any(|t| s.toks.binary_search(t).is_ok())
}

fn cell_of(q: &Wording, s: &Wording) -> &'static str {
    if shares(q, s) {
        "C1"
    } else if matches!((q.form, s.form), (Form::Noun(_), Form::Noun(_))) {
        "C2"
    } else {
        "C3"
    }
}

struct Election {
    ask: usize,
    /// Stored statements; `stored[0]` is the gold one.
    stored: Vec<usize>,
    cell: &'static str,
}

fn by_attr(items: &[Wording]) -> BTreeMap<usize, Vec<usize>> {
    let mut m: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, w) in items.iter().enumerate() {
        m.entry(w.attr).or_default().push(i);
    }
    m
}

fn draw_elections(setup: &Setup, pool: &[usize], k: usize, seed: u64, min_cell: usize, cap: usize) -> Vec<Election> {
    let s_by = by_attr(&setup.stmts);
    let a_by = by_attr(&setup.asks);
    let mut rng = Rng(mix(seed, k as u64));
    let mut out = Vec::new();
    let mut have: BTreeMap<&'static str, usize> = ["C1", "C2", "C3"].iter().map(|c| (*c, 0)).collect();
    for _ in 0..cap {
        if have.values().all(|&n| n >= min_cell) {
            break;
        }
        let mut attrs = pool.to_vec();
        for i in 0..k {
            let j = i + rng.below(attrs.len() - i);
            attrs.swap(i, j);
        }
        attrs.truncate(k);
        let stored: Vec<usize> = attrs.iter().map(|a| s_by[a][rng.below(s_by[a].len())]).collect();
        let group = rng.below(4);
        let cands: Vec<usize> = a_by[&attrs[0]].iter().copied().filter(|&i| setup.asks[i].group == group).collect();
        let ask = cands[rng.below(cands.len())];
        let cell = cell_of(&setup.asks[ask], &setup.stmts[stored[0]]);
        if have[cell] >= min_cell {
            continue;
        }
        *have.get_mut(cell).unwrap() += 1;
        out.push(Election { ask, stored, cell });
    }
    out
}

fn tally(setup: &Setup, scores: &[u32], elections: &[Election]) -> BTreeMap<&'static str, (usize, usize)> {
    let ns = setup.stmts.len();
    let mut t: BTreeMap<&'static str, (usize, usize)> = BTreeMap::new();
    for e in elections {
        let gold = scores[e.ask * ns + e.stored[0]];
        let best_other = e.stored[1..].iter().map(|&s| scores[e.ask * ns + s]).max().unwrap_or(0);
        let entry = t.entry(e.cell).or_default();
        entry.1 += 1;
        if gold > best_other {
            entry.0 += 1;
        }
    }
    t
}

// ---------------------------------------------------------------- T1 on bundled span codes

fn bundle(w: &Wording, codes: &[Code], words: usize, salt: u64) -> Code {
    let mut acc = vec![0i64; words * 64];
    for &t in &w.toks {
        add_code(&mut acc, &codes[t], 1);
    }
    sign_code(&acc, mix(salt, w.attr as u64 * 1000 + w.toks.len() as u64))
}

struct T1 {
    j: f64,
    kappa: f64,
    positive: (usize, usize),
}

/// Per-coordinate agreement rates over (ask, statement) pairs: same attribute without a
/// shared counted token, and different attribute.
fn rates(setup: &Setup, qc: &[Code], sc: &[Code], attrs: &BTreeSet<usize>, n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut same = vec![0u64; n];
    let mut diff = vec![0u64; n];
    let (mut ns, mut nd) = (0u64, 0u64);
    for (qi, q) in setup.asks.iter().enumerate() {
        if !attrs.contains(&q.attr) || q.toks.is_empty() {
            continue;
        }
        for (si, s) in setup.stmts.iter().enumerate() {
            if !attrs.contains(&s.attr) || s.toks.is_empty() {
                continue;
            }
            let is_same = q.attr == s.attr;
            if is_same && shares(q, s) {
                continue;
            }
            // Different-attribute pairs are thinned to keep the pass short.
            if !is_same && (qi * 31 + si * 17) % 8 != 0 {
                continue;
            }
            let (tab, cnt) = if is_same { (&mut same, &mut ns) } else { (&mut diff, &mut nd) };
            *cnt += 1;
            for (wi, (a, b)) in qc[qi].iter().zip(&sc[si]).enumerate() {
                let eq = !(a ^ b);
                for bit in 0..64 {
                    tab[wi * 64 + bit] += (eq >> bit) & 1;
                }
            }
        }
    }
    (
        same.iter().map(|&c| c as f64 / ns.max(1) as f64).collect(),
        diff.iter().map(|&c| c as f64 / nd.max(1) as f64).collect(),
    )
}

fn t1(setup: &Setup, codes: &[Code], pool: &[usize], words: usize, seed: u64) -> T1 {
    let n = words * 64;
    let qc: Vec<Code> = setup.asks.iter().map(|w| bundle(w, codes, words, 0x51)).collect();
    let sc: Vec<Code> = setup.stmts.iter().map(|w| bundle(w, codes, words, 0x52)).collect();
    let s_by = by_attr(&setup.stmts);
    let (mut j_sum, mut kappa_sum, mut pos, mut tot) = (0.0, 0.0, 0usize, 0usize);
    let folds = 4;
    for f in 0..folds {
        let test: BTreeSet<usize> = pool.iter().enumerate().filter(|(i, _)| i % folds == f).map(|(_, &a)| a).collect();
        let fit: BTreeSet<usize> = pool.iter().copied().filter(|a| !test.contains(a)).collect();
        let (fs, fd) = rates(setup, &qc, &sc, &fit, n);
        let (ts, td) = rates(setup, &qc, &sc, &test, n);
        let w: Vec<f64> = fs.iter().zip(&fd).map(|(a, b)| a - b).collect();
        j_sum += w.iter().zip(ts.iter().zip(&td)).map(|(w, (a, b))| w * (a - b)).sum::<f64>();
        let indep: f64 = w.iter().zip(ts.iter().zip(&td)).map(|(w, (a, b))| w * w * (a * (1.0 - a) + b * (1.0 - b))).sum();
        let score = |q: &Code, s: &Code| -> f64 {
            let mut v = 0.0;
            for (wi, (a, b)) in q.iter().zip(s).enumerate() {
                let eq = !(a ^ b);
                for bit in 0..64 {
                    if (eq >> bit) & 1 == 1 {
                        v += w[wi * 64 + bit];
                    }
                }
            }
            v
        };
        let mut rng = Rng(mix(seed, f as u64 + 77));
        let mut gaps = Vec::new();
        for (qi, q) in setup.asks.iter().enumerate() {
            if !test.contains(&q.attr) || q.toks.is_empty() {
                continue;
            }
            let golds: Vec<usize> = s_by[&q.attr].iter().copied().filter(|&s| !shares(q, &setup.stmts[s])).collect();
            if golds.is_empty() {
                continue;
            }
            let g = score(&qc[qi], &sc[golds[rng.below(golds.len())]]);
            let mut worst = f64::MIN;
            for &b in &test {
                if b == q.attr {
                    continue;
                }
                let d = score(&qc[qi], &sc[s_by[&b][rng.below(s_by[&b].len())]]);
                gaps.push(g - d);
                worst = worst.max(d);
            }
            tot += 1;
            if g > worst {
                pos += 1;
            }
        }
        let mean = gaps.iter().sum::<f64>() / gaps.len().max(1) as f64;
        let var = gaps.iter().map(|g| (g - mean) * (g - mean)).sum::<f64>() / gaps.len().max(1) as f64;
        kappa_sum += if indep > 0.0 { var / indep } else { f64::NAN };
    }
    T1 { j: j_sum / folds as f64, kappa: kappa_sum / folds as f64, positive: (pos, tot) }
}

// ---------------------------------------------------------------- driver

struct Args(HashMap<String, String>);
impl Args {
    fn parse(a: &[String]) -> Res<Self> {
        let mut m = HashMap::new();
        let mut i = 0;
        while i < a.len() {
            let k = a[i].strip_prefix("--").ok_or(format!("expected --flag, got {}", a[i]))?;
            let v = a.get(i + 1).ok_or(format!("--{k} needs a value"))?;
            m.insert(k.to_owned(), v.clone());
            i += 2;
        }
        Ok(Self(m))
    }
    fn get(&self, k: &str) -> Option<&str> {
        self.0.get(k).map(String::as_str)
    }
    fn need(&self, k: &str) -> Res<&str> {
        self.get(k).ok_or(format!("--{k} is required"))
    }
    fn num(&self, k: &str, d: usize) -> Res<usize> {
        self.get(k).map_or(Ok(d), |v| v.parse().map_err(|_| format!("--{k}: not a number")))
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

struct Config {
    window: usize,
    top: usize,
    words: usize,
    min_cell: usize,
    ks: Vec<usize>,
    seeds: Vec<u64>,
    pool: Vec<usize>,
}

fn census(
    stream: &[u16],
    vocab: usize,
    enc: &dyn Fn(&str) -> Vec<u32>,
    text_of: &dyn Fn(u32) -> String,
    cfg: &Config,
    header: &str,
    out: &mut dyn std::io::Write,
) -> Res<BTreeMap<(String, usize, &'static str), (usize, usize)>> {
    let mut unigram = vec![0u64; vocab];
    for &t in stream {
        unigram[t as usize] += 1;
    }
    let top = top_tokens(&unigram, cfg.top);
    let setup = build_setup(enc, &top);
    if let Some(bad) = setup.targets.iter().find(|&&t| t as usize >= vocab) {
        return Err(format!("wording token {bad} is outside the stream vocabulary {vocab}"));
    }
    let counts = count_stream(stream, vocab, &setup.targets, cfg.window);
    let empty_asks = setup.asks.iter().filter(|w| cfg.pool.contains(&w.attr) && w.toks.is_empty()).count();
    let w = |out: &mut dyn std::io::Write, s: String| out.write_all(s.as_bytes()).and_then(|()| out.write_all(b"\n")).map_err(|e| e.to_string());
    w(out, format!(
        "{{\"kind\":\"setup\",{header},\"stream_tokens\":{},\"vocab\":{vocab},\"targets\":{},\"frequent_targets\":{},\"statements\":{},\"asks\":{},\"asks_without_counted_tokens\":{empty_asks},\"pool\":{:?},\"window\":{},\"top\":{},\"n\":{}}}",
        stream.len(), setup.targets.len(), setup.frequent.iter().filter(|f| **f).count(), setup.stmts.len(), setup.asks.len(), cfg.pool, cfg.window, cfg.top, cfg.words * 64
    ))?;
    let mut elections = Vec::new();
    for &k in &cfg.ks {
        for &seed in &cfg.seeds {
            let e = draw_elections(&setup, &cfg.pool, k, seed, cfg.min_cell, 4_000_000);
            let mut have: BTreeMap<&str, usize> = BTreeMap::new();
            for x in &e {
                *have.entry(x.cell).or_default() += 1;
            }
            for c in ["C1", "C2", "C3"] {
                let n = have.get(c).copied().unwrap_or(0);
                if n < 200 {
                    return Err(format!("cell {c} at k={k} seed={seed} has {n} elections, under 200: not scored"));
                }
            }
            elections.push((k, seed, e));
        }
    }
    let mut pooled = BTreeMap::new();
    for kind in [Kind::K0, Kind::K3, Kind::K2, Kind::K2w] {
        let (codes, fallback) = codes_for(kind, &counts, &top, &setup.targets, cfg.words, text_of);
        let scores = score_matrix(&setup, &codes);
        for (k, seed, e) in &elections {
            for (cell, (c, n)) in tally(&setup, &scores, e) {
                w(out, format!("{{\"kind\":\"election\",\"code\":\"{}\",\"k\":{k},\"seed\":{seed},\"cell\":\"{cell}\",\"correct\":{c},\"n\":{n}}}", kind.name()))?;
                let p = pooled.entry((kind.name().to_owned(), *k, cell)).or_insert((0, 0));
                p.0 += c;
                p.1 += n;
            }
        }
        if let Some((k, _, e)) = elections.last() {
            let ns = setup.stmts.len();
            let mut shown = 0;
            for x in e.iter().filter(|x| x.cell != "C1") {
                let best = x.stored.iter().copied().max_by_key(|&s| (scores[x.ask * ns + s], s != x.stored[0])).unwrap_or(x.stored[0]);
                if best == x.stored[0] || shown == 8 {
                    continue;
                }
                shown += 1;
                w(out, format!(
                    "{{\"kind\":\"miss\",\"code\":\"{}\",\"k\":{k},\"cell\":\"{}\",\"ask\":\"{}\",\"gold\":\"{}\",\"elected\":\"{}\"}}",
                    kind.name(), x.cell, setup.asks[x.ask].text, setup.stmts[x.stored[0]].text, setup.stmts[best].text
                ))?;
            }
        }
        let t = t1(&setup, &codes, &cfg.pool, cfg.words, cfg.seeds[0]);
        eprintln!("{:4} T1: J {:.3} kappa {:.3} J_eff {:.3} positive {}/{} fallback {fallback}", kind.name(), t.j, t.kappa, t.j / t.kappa, t.positive.0, t.positive.1);
        w(out, format!(
            "{{\"kind\":\"t1\",\"code\":\"{}\",\"fallback_targets\":{fallback},\"J\":{:.4},\"kappa\":{:.4},\"J_eff\":{:.4},\"positive\":{},\"queries\":{}}}",
            kind.name(), t.j, t.kappa, t.j / t.kappa, t.positive.0, t.positive.1
        ))?;
    }
    for ((code, k, cell), (c, n)) in &pooled {
        eprintln!("{code:4} k={k:2} {cell}: {c}/{n} = {:.1}%", 100.0 * *c as f64 / *n as f64);
    }
    Ok(pooled)
}

fn parse_pool(s: &str) -> Res<Vec<usize>> {
    let (a, b) = s.split_once("..").ok_or("--attrs wants A..B")?;
    let (a, b): (usize, usize) = (a.parse().map_err(|_| "--attrs")?, b.parse().map_err(|_| "--attrs")?);
    if a >= b || b > ATTRS_V4.len() {
        return Err(format!("--attrs {s} is outside 0..{}", ATTRS_V4.len()));
    }
    Ok((a..b).collect())
}

fn cmd_run(args: &Args) -> Res<()> {
    let tok_bytes = std::fs::read(args.need("tokenizer")?).map_err(|e| e.to_string())?;
    let tok = uor_r4_tokenizer::ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).ok_or("tokenizer: not a byte-level BPE json")?;
    let raw = std::fs::read(args.need("tokens")?).map_err(|e| e.to_string())?;
    let header = args.num("header", 64)?;
    if raw.len() < header || (raw.len() - header) % 2 != 0 {
        return Err("token stream: bad length".into());
    }
    let mut stream: Vec<u16> = raw[header..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let shuffled = args.get("shuffle-stream").map(|s| s.parse::<u64>().map_err(|_| "--shuffle-stream")).transpose()?;
    if let Some(seed) = shuffled {
        let mut rng = Rng(seed);
        for i in (1..stream.len()).rev() {
            stream.swap(i, rng.below(i + 1));
        }
    }
    let vocab = tok.vocab_size().max(stream.iter().copied().max().unwrap_or(0) as usize + 1);
    let cfg = Config {
        window: args.num("window", 4)?,
        top: args.num("top", 256)?,
        words: args.num("n", 4096)? / 64,
        min_cell: args.num("min-cell", 2000)?,
        ks: args.get("ks").unwrap_or("8,36").split(',').map(|v| v.parse().map_err(|_| "--ks".to_owned())).collect::<Res<_>>()?,
        seeds: args.get("seeds").unwrap_or("20261128,20261205,20261206").split(',').map(|v| v.parse().map_err(|_| "--seeds".to_owned())).collect::<Res<_>>()?,
        pool: parse_pool(args.need("attrs")?)?,
    };
    if cfg.ks.iter().any(|&k| k < 2 || k > cfg.pool.len()) {
        return Err("--ks: each k must be between 2 and the number of attributes".into());
    }
    let head = format!(
        "\"tokenizer_sha256\":\"{}\",\"tokens_sha256\":\"{}\",\"shuffled\":{}",
        sha256_hex(&tok_bytes), sha256_hex(&raw), shuffled.map_or("null".to_owned(), |s| s.to_string())
    );
    let path = args.need("out")?;
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|e| format!("{path}: {e}"))?;
    census(&stream, vocab, &|s| tok.encode(s), &|t| tok.decode(&[t]), &cfg, &head, &mut file)?;
    file.flush().map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- self-test on a planted stream

/// Word-level ids for the self-test: each lowercased word of the wordings gets an id from 300 up.
fn word_ids() -> (HashMap<String, u32>, Vec<String>) {
    let mut words = BTreeSet::new();
    for a in 0..ATTRS_V4.len() {
        for (_, t) in statements(a) {
            words.extend(split_words(&t));
        }
        for (_, _, t) in asks(a) {
            words.extend(split_words(&t));
        }
    }
    let list: Vec<String> = words.into_iter().collect();
    (list.iter().enumerate().map(|(i, w)| (w.clone(), 300 + i as u32)).collect(), list)
}

fn split_words(t: &str) -> Vec<String> {
    t.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
}

/// A stream in which every word of an attribute's wordings (asks and statements alike) occurs
/// next to tokens of that attribute's own context set, plus frequent filler.
fn planted_stream(ids: &HashMap<String, u32>, seed: u64, len: usize) -> (Vec<u16>, usize) {
    let ctx_per = 24usize;
    let ctx_base = 300 + ids.len();
    let vocab = ctx_base + ATTRS_V4.len() * ctx_per;
    let mut per_attr: Vec<Vec<u32>> = Vec::new();
    for a in 0..ATTRS_V4.len() {
        let mut w = BTreeSet::new();
        for (_, t) in statements(a) {
            w.extend(split_words(&t).into_iter().map(|x| ids[&x]));
        }
        for (_, _, t) in asks(a) {
            w.extend(split_words(&t).into_iter().map(|x| ids[&x]));
        }
        per_attr.push(w.into_iter().collect());
    }
    let mut rng = Rng(seed);
    let mut s = Vec::with_capacity(len);
    while s.len() < len {
        let a = rng.below(ATTRS_V4.len());
        s.push(rng.below(256) as u16);
        s.push((ctx_base + a * ctx_per + rng.below(ctx_per)) as u16);
        s.push(per_attr[a][rng.below(per_attr[a].len())] as u16);
        s.push((ctx_base + a * ctx_per + rng.below(ctx_per)) as u16);
        s.push(rng.below(256) as u16);
    }
    (s, vocab)
}

fn selftest_run(shuffle: bool) -> Res<BTreeMap<(String, usize, &'static str), (usize, usize)>> {
    let (ids, list) = word_ids();
    let (mut stream, vocab) = planted_stream(&ids, 7, 3_000_000);
    if shuffle {
        let mut rng = Rng(99);
        for i in (1..stream.len()).rev() {
            stream.swap(i, rng.below(i + 1));
        }
    }
    let cfg = Config { window: 1, top: 256, words: 16, min_cell: 300, ks: vec![8], seeds: vec![7], pool: (0..12).collect() };
    let enc = |t: &str| -> Vec<u32> { split_words(t).iter().map(|w| ids[w]).collect() };
    let text_of = |t: u32| -> String { list.get(t as usize - 300).cloned().unwrap_or_default() };
    census(&stream, vocab, &enc, &text_of, &cfg, "\"selftest\":true", &mut std::io::sink())
}

fn rate(m: &BTreeMap<(String, usize, &'static str), (usize, usize)>, code: &str, cell: &'static str) -> f64 {
    let (c, n) = m[&(code.to_owned(), 8, cell)];
    c as f64 / n as f64
}

fn cmd_selftest() -> Res<()> {
    let planted = selftest_run(false)?;
    let shuffled = selftest_run(true)?;
    for cell in ["C2", "C3"] {
        let (k0, k2, sh) = (rate(&planted, "K0", cell), rate(&planted, "K2", cell), rate(&shuffled, "K2", cell));
        println!("{cell}: K0 {k0:.3}  K2 planted {k2:.3}  K2 shuffled {sh:.3}");
        if k2 < 0.9 {
            return Err(format!("planted structure not recovered on {cell}: K2 {k2:.3}"));
        }
        if sh > k0 + 0.1 {
            return Err(format!("shuffled stream still above K0 on {cell}: {sh:.3} against {k0:.3}"));
        }
    }
    println!("selftest ok");
    Ok(())
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let r = match a.first().map(String::as_str) {
        Some("run") => Args::parse(&a[1..]).and_then(|x| cmd_run(&x)),
        Some("selftest") => cmd_selftest(),
        _ => Err("usage: claude527-census run|selftest (see the head of src/main.rs)".into()),
    };
    if let Err(e) = r {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_match_source() {
        let src = include_str!("../../../claude-511/trainer/src/gate0f_data.rs");
        let copy = include_str!("tables.rs");
        let body: String = copy.lines().skip(3).collect::<Vec<_>>().join("\n");
        let undo = body
            .replace("pub struct AttrV4", "struct AttrV4")
            .replace("pub const ", "const ")
            .replace("    pub nouns:", "    nouns:")
            .replace("    pub facts:", "    facts:")
            .replace("    pub update:", "    update:")
            .replace("    pub questions:", "    questions:")
            .replace("    pub request:", "    request:");
        assert!(src.contains(undo.trim_end()), "tables.rs differs from the claude-511 source");
        assert_eq!(ATTRS_V4.len(), 48);
    }

    #[test]
    fn wording_counts() {
        assert_eq!(statements(0).len(), 21);
        assert_eq!(asks(0).len(), 12 + 2 + 72 + 3);
        assert_eq!(strip_value("I work as {V}."), "I work as.");
        assert_eq!(strip_value("{V} is my job."), "is my job.");
    }

    #[test]
    fn planted_stream_is_recovered_and_shuffle_kills_it() {
        cmd_selftest().unwrap();
    }

    #[test]
    fn identical_codes_agree_fully() {
        let c = random_code(1, 4);
        assert_eq!(agree(&c, &c), 256);
        assert_eq!(isqrt(17), 4);
    }
}
