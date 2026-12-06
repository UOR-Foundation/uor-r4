//! claude-528: word codes trained by a margin on pointer pairs of the training stream, judged
//! by the claude-527 census (READ-MATH test T1 on the M2 v4 wording tables). The census part
//! of this file is claude-527's, unchanged in what it measures; added: `train`, `leak`, and
//! `run --vectors NAME=FILE[,NAME=FILE]` (codes from real vectors, by sign of a random projection).
//! The unit is the word (a run of letters, digits and apostrophes in the decoded stream,
//! lowercased).
//!
//! ```text
//! claude528-codes train --tokenizer T.json --tokens S.tokens.u16 --out-vectors V.txt
//!     [--dim 256] [--epochs 1] [--seed 528] [--threads 8] [--min-count 16] [--content 2048]
//! claude528-codes leak --tokenizer T.json --tokens S.tokens.u16
//! claude528-codes boot --in run.jsonl [--seed 528]
//! claude528-codes run --tokenizer T.json --tokens S.tokens.u16 [--header 64] --attrs 12..48 \
//!     --seeds 20261128,20261205,20261206 --out run.jsonl [--shuffle-stream SEED] [--window 4]
//!     [--top 256] [--n 4096] [--min-cell 2000] [--ks 8,36]
//! claude528-codes selftest
//! ```
mod tables;
mod train;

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

fn add_code(acc: &mut [f64], code: &Code, w: f64) {
    for (wi, &bits) in code.iter().enumerate() {
        let base = wi * 64;
        for b in 0..64 {
            acc[base + b] += if (bits >> b) & 1 == 1 { w } else { -w };
        }
    }
}

fn sign_code(acc: &[f64], tie_seed: u64) -> Code {
    let tie = random_code(tie_seed, acc.len() / 64);
    (0..acc.len() / 64)
        .map(|wi| {
            let mut bits = 0u64;
            for b in 0..64 {
                let v = acc[wi * 64 + b];
                let one = if v == 0.0 { (tie[wi] >> b) & 1 == 1 } else { v > 0.0 };
                if one {
                    bits |= 1 << b;
                }
            }
            bits
        })
        .collect()
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'\'' || b >= 0x80
}

fn word_hash(w: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in w {
        h = (h ^ b.to_ascii_lowercase() as u64).wrapping_mul(0x0000_0100_0000_01B3);
    }
    mix(h, 0x527)
}

/// The words of a text: runs of letters, digits and apostrophes, lowercased.
fn split_words(t: &str) -> Vec<String> {
    t.as_bytes().split(|b| !is_word_byte(*b)).filter(|w| !w.is_empty()).map(|w| String::from_utf8_lossy(w).to_lowercase()).collect()
}

/// The word-hash stream of a byte stream.
#[cfg(test)]
fn hash_words(bytes: impl Iterator<Item = u8>) -> Vec<u64> {
    hash_words_dict(bytes, None)
}

/// As `hash_words`; with `dict`, also records the lowercased spelling of every hash.
fn hash_words_dict(bytes: impl Iterator<Item = u8>, mut dict: Option<&mut HashMap<u64, String>>) -> Vec<u64> {
    let mut out = Vec::new();
    let mut cur: Vec<u8> = Vec::new();
    let mut flush = |cur: &mut Vec<u8>, out: &mut Vec<u64>| {
        if cur.is_empty() {
            return;
        }
        let h = word_hash(cur);
        if let Some(d) = dict.as_deref_mut() {
            d.entry(h).or_insert_with(|| String::from_utf8_lossy(cur).to_lowercase());
        }
        out.push(h);
        cur.clear();
    };
    for b in bytes {
        if is_word_byte(b) {
            cur.push(b);
        } else {
            flush(&mut cur, &mut out);
        }
    }
    flush(&mut cur, &mut out);
    out
}

// ---------------------------------------------------------------- wordings

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Form {
    Noun,
    Verb,
}

struct Wording {
    attr: usize,
    form: Form,
    /// Ask group 0..4 (noun question, verb question, noun request, verb request); 0 for statements.
    group: usize,
    /// Position inside the attribute's list: the same frame has the same position everywhere.
    pos: usize,
    text: String,
    /// Words that occur in the wordings of fewer than half the attributes (target indices, sorted).
    all: Vec<usize>,
    /// Words that occur in the wordings of fewer than four attributes.
    core: Vec<usize>,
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
        for n in at.nouns {
            out.push((Form::Noun, strip_value(&f.replace("{N}", n))));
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
        for n in at.nouns {
            out.push((0, Form::Noun, f.replace("{N}", n)));
        }
    }
    for q in at.questions {
        out.push((1, Form::Verb, q.to_owned()));
    }
    for f in REQUEST_FRAMES_V4 {
        for n in at.nouns {
            for p in please_forms(&f.replace("{N}", n)) {
                out.push((2, Form::Noun, p));
            }
        }
    }
    for p in please_forms(at.request) {
        out.push((3, Form::Verb, p));
    }
    out
}

struct Setup {
    /// Every word of every wording, sorted.
    words: Vec<String>,
    stmts: Vec<Wording>,
    asks: Vec<Wording>,
}

fn build_setup() -> Setup {
    let mut raw_s = Vec::new();
    let mut raw_a = Vec::new();
    for a in 0..ATTRS_V4.len() {
        for (pos, (form, text)) in statements(a).into_iter().enumerate() {
            raw_s.push((a, form, 0usize, pos, text));
        }
        for (pos, (group, form, text)) in asks(a).into_iter().enumerate() {
            raw_a.push((a, form, group, pos, text));
        }
    }
    let mut attrs_of: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for (a, _, _, _, text) in raw_s.iter().chain(&raw_a) {
        for w in split_words(text) {
            attrs_of.entry(w).or_default().insert(*a);
        }
    }
    let words: Vec<String> = attrs_of.keys().cloned().collect();
    let index: HashMap<&str, usize> = words.iter().enumerate().map(|(i, w)| (w.as_str(), i)).collect();
    let conv = |v: Vec<(usize, Form, usize, usize, String)>| -> Vec<Wording> {
        v.into_iter()
            .map(|(attr, form, group, pos, text)| {
                let mut all: Vec<usize> =
                    split_words(&text).iter().filter(|w| attrs_of[*w].len() * 2 < ATTRS_V4.len()).map(|w| index[w.as_str()]).collect();
                all.sort_unstable();
                all.dedup();
                let core = all.iter().copied().filter(|&i| attrs_of[&words[i]].len() < 4).collect();
                Wording { attr, form, group, pos, text, all, core }
            })
            .collect()
    };
    Setup { stmts: conv(raw_s), asks: conv(raw_a), words }
}

// ---------------------------------------------------------------- counts and codes

struct Counts {
    unigram: HashMap<u64, u64>,
    /// `[target][side]`: neighbour word hash -> count; side 0 = left, 1 = right.
    table: Vec<[HashMap<u64, u32>; 2]>,
    top: BTreeSet<u64>,
}

fn count_stream(stream: &[u64], targets: &[String], window: usize, top: usize) -> Counts {
    let mut unigram: HashMap<u64, u64> = HashMap::new();
    for &h in stream {
        *unigram.entry(h).or_default() += 1;
    }
    let slot: HashMap<u64, usize> = targets.iter().enumerate().map(|(i, w)| (word_hash(w.as_bytes()), i)).collect();
    let mut table: Vec<[HashMap<u64, u32>; 2]> = (0..targets.len()).map(|_| [HashMap::new(), HashMap::new()]).collect();
    for (p, h) in stream.iter().enumerate() {
        let Some(&s) = slot.get(h) else { continue };
        for d in 1..=window {
            if p >= d {
                *table[s][0].entry(stream[p - d]).or_default() += 1;
            }
            if p + d < stream.len() {
                *table[s][1].entry(stream[p + d]).or_default() += 1;
            }
        }
    }
    let mut order: Vec<(u64, u64)> = unigram.iter().map(|(h, c)| (*c, *h)).collect();
    order.sort_unstable_by(|a, b| b.cmp(a));
    let top = order.into_iter().take(top).map(|(_, h)| h).collect();
    Counts { unigram, table, top }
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

fn k0_code(word: &str, words: usize) -> Code {
    random_code(mix(CODE_SEED ^ 0xA0, word_hash(word.as_bytes())), words)
}

fn ctx_code(h: u64, side: usize, words: usize) -> Code {
    random_code(mix(CODE_SEED, h.wrapping_mul(2).wrapping_add(side as u64)), words)
}

/// K2: counts minus the count expected from frequencies. K2w: the positive part of that
/// excess over the square root of the expected count. Both: scaled to unit length, the mean
/// over counted targets removed, then the sign.
fn counted_codes(kind: Kind, counts: &Counts, targets: &[String], words: usize) -> (Vec<Code>, usize) {
    let n = words * 64;
    let total: f64 = counts.unigram.iter().filter(|(h, _)| !counts.top.contains(h)).map(|(_, c)| *c as f64).sum::<f64>().max(1.0);
    // The neighbour vector expected of a word with no preferences, per side.
    let mut mean_ctx = [vec![0.0f64; n], vec![0.0f64; n]];
    if kind == Kind::K2 {
        for (h, c) in &counts.unigram {
            if counts.top.contains(h) {
                continue;
            }
            for (side, m) in mean_ctx.iter_mut().enumerate() {
                add_code(m, &ctx_code(*h, side, words), *c as f64 / total);
            }
        }
    }
    let threads = std::thread::available_parallelism().map_or(4, |p| p.get());
    let mut out: Vec<(Vec<f64>, bool)> = vec![(Vec::new(), false); targets.len()];
    let chunk = targets.len().div_ceil(threads).max(1);
    std::thread::scope(|sc| {
        for (ci, part) in out.chunks_mut(chunk).enumerate() {
            let mean_ctx = &mean_ctx;
            sc.spawn(move || {
                for (off, slot) in part.iter_mut().enumerate() {
                    let ti = ci * chunk + off;
                    let mut acc = vec![0.0f64; n];
                    let mut seen = 0u64;
                    for side in 0..2usize {
                        let row = &counts.table[ti][side];
                        let tot: u64 = row.iter().filter(|(h, _)| !counts.top.contains(h)).map(|(_, c)| *c as u64).sum();
                        seen += tot;
                        for (h, c) in row {
                            if counts.top.contains(h) {
                                continue;
                            }
                            let w = match kind {
                                Kind::K2 => *c as f64,
                                _ => {
                                    let exp = tot as f64 * counts.unigram[h] as f64 / total;
                                    let x = *c as f64 - exp;
                                    if x > 0.0 { x / exp.max(1.0).sqrt() } else { 0.0 }
                                }
                            };
                            if w != 0.0 {
                                add_code(&mut acc, &ctx_code(*h, side, words), w);
                            }
                        }
                        if kind == Kind::K2 {
                            for (a, m) in acc.iter_mut().zip(&mean_ctx[side]) {
                                *a -= tot as f64 * m;
                            }
                        }
                    }
                    *slot = (acc, seen < MIN_NEIGHBOURS);
                }
            });
        }
    });
    let fallback = out.iter().filter(|o| o.1).count();
    let unit: Vec<Vec<f64>> = out
        .iter()
        .map(|(acc, _)| {
            let norm = acc.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
            acc.iter().map(|v| v / norm).collect()
        })
        .collect();
    let live = (targets.len() - fallback).max(1) as f64;
    let mut mean = vec![0.0f64; n];
    for (u, (_, fb)) in unit.iter().zip(&out) {
        if !fb {
            for (m, v) in mean.iter_mut().zip(u) {
                *m += v / live;
            }
        }
    }
    let codes = unit
        .iter()
        .zip(&out)
        .enumerate()
        .map(|(ti, (u, (_, fb)))| {
            if *fb {
                k0_code(&targets[ti], words)
            } else {
                let c: Vec<f64> = u.iter().zip(&mean).map(|(v, m)| v - m).collect();
                sign_code(&c, mix(CODE_SEED ^ 0x71, ti as u64))
            }
        })
        .collect();
    (codes, fallback)
}

fn codes_for(kind: Kind, counts: &Counts, targets: &[String], words: usize) -> (Vec<Code>, usize) {
    match kind {
        Kind::K0 => (targets.iter().map(|t| k0_code(t, words)).collect(), 0),
        Kind::K2 | Kind::K2w => counted_codes(kind, counts, targets, words),
        Kind::K3 => {
            let codes = targets
                .iter()
                .map(|t| {
                    let s: Vec<char> = format!("^{t}$").chars().collect();
                    let mut acc = vec![0.0f64; words * 64];
                    for g in s.windows(3) {
                        let h = g.iter().fold(0xC3u64, |h, &c| mix(h, c as u64));
                        add_code(&mut acc, &random_code(mix(CODE_SEED ^ 0x33, h), words), 1.0);
                    }
                    sign_code(&acc, mix(CODE_SEED ^ 0x34, word_hash(t.as_bytes())))
                })
                .collect();
            (codes, 0)
        }
    }
}

/// Codes from real vectors (a reference table or trained vectors): the mean over the target
/// words present is removed, then each bit is the sign of a fixed random +-1 projection.
/// A target word without a vector keeps its K0 code.
fn external_codes(vectors: &HashMap<String, Vec<f32>>, targets: &[String], words: usize) -> (Vec<Code>, usize) {
    let dim = vectors.values().next().map_or(0, Vec::len);
    let present: Vec<&Vec<f32>> = targets.iter().filter_map(|t| vectors.get(t)).collect();
    let mut mean = vec![0.0f64; dim];
    for v in &present {
        let norm = v.iter().map(|x| (*x as f64) * (*x as f64)).sum::<f64>().sqrt().max(1e-12);
        for (m, x) in mean.iter_mut().zip(v.iter()) {
            *m += *x as f64 / norm / present.len() as f64;
        }
    }
    // One random code of `dim` bits per output bit.
    let proj: Vec<Code> = (0..words * 64).map(|i| random_code(mix(CODE_SEED ^ 0xE7, i as u64), dim.div_ceil(64))).collect();
    let mut fallback = 0;
    let codes = targets
        .iter()
        .map(|t| match vectors.get(t) {
            None => {
                fallback += 1;
                k0_code(t, words)
            }
            Some(v) => {
                let norm = v.iter().map(|x| (*x as f64) * (*x as f64)).sum::<f64>().sqrt().max(1e-12);
                let c: Vec<f64> = v.iter().zip(&mean).map(|(x, m)| *x as f64 / norm - m).collect();
                let acc: Vec<f64> = proj
                    .iter()
                    .map(|r| c.iter().enumerate().map(|(d, x)| if (r[d / 64] >> (d % 64)) & 1 == 1 { *x } else { -*x }).sum())
                    .collect();
                sign_code(&acc, mix(CODE_SEED ^ 0xE8, word_hash(t.as_bytes())))
            }
        })
        .collect();
    (codes, fallback)
}

/// Reads `word v1 v2 ...` lines, keeping only the wanted words.
fn read_vectors(path: &str, wanted: &BTreeSet<String>) -> Res<HashMap<String, Vec<f32>>> {
    use std::io::BufRead;
    let file = std::fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
    let mut out: HashMap<String, Vec<f32>> = HashMap::new();
    for line in std::io::BufReader::new(file).lines() {
        let line = line.map_err(|e| format!("{path}: {e}"))?;
        let mut it = line.split_ascii_whitespace();
        let Some(word) = it.next() else { continue };
        if !wanted.contains(word) {
            continue;
        }
        let v: Vec<f32> = it.map(|x| x.parse::<f32>().map_err(|_| format!("{path}: bad number for {word}"))).collect::<Res<_>>()?;
        if let Some(first) = out.values().next() {
            if first.len() != v.len() {
                return Err(format!("{path}: {word} has {} numbers, others {}", v.len(), first.len()));
            }
        }
        out.insert(word.to_owned(), v);
    }
    if out.is_empty() {
        return Err(format!("{path}: no vector for any census word"));
    }
    Ok(out)
}

// ---------------------------------------------------------------- elections

/// Scored-set score of every (ask, statement) pair: sum over the ask's words of the best bit
/// agreement with any word of the statement. `core` picks the word set.
fn score_matrix(setup: &Setup, codes: &[Code], core: bool) -> Vec<u32> {
    let t = setup.words.len();
    let mut ag = vec![0u32; t * t];
    for i in 0..t {
        for j in i..t {
            let a = agree(&codes[i], &codes[j]);
            ag[i * t + j] = a;
            ag[j * t + i] = a;
        }
    }
    let pick = |w: &'_ Wording| -> Vec<usize> { if core { w.core.clone() } else { w.all.clone() } };
    let st: Vec<Vec<usize>> = setup.stmts.iter().map(pick).collect();
    let ns = setup.stmts.len();
    let mut out = vec![0u32; setup.asks.len() * ns];
    for (qi, q) in setup.asks.iter().enumerate() {
        let qt = pick(q);
        for (si, s) in st.iter().enumerate() {
            out[qi * ns + si] = qt.iter().map(|&a| s.iter().map(|&b| ag[a * t + b]).max().unwrap_or(0)).sum();
        }
    }
    out
}

/// A word in common (among words used by fewer than half the attributes).
fn shares(q: &Wording, s: &Wording) -> bool {
    q.all.iter().any(|t| s.all.binary_search(t).is_ok())
}

/// Two words alike in their first four letters (settle and settled).
fn shares_stem(setup: &Setup, q: &Wording, s: &Wording) -> bool {
    let stem = |i: usize| -> Option<String> {
        let w = &setup.words[i];
        (w.chars().count() >= 4).then(|| w.chars().take(4).collect())
    };
    q.all.iter().filter_map(|&a| stem(a)).any(|a| s.all.iter().filter_map(|&b| stem(b)).any(|b| a == b))
}

fn cell_of(setup: &Setup, q: &Wording, s: &Wording) -> usize {
    if shares(q, s) {
        0
    } else if shares_stem(setup, q, s) {
        3
    } else if q.form == Form::Noun && s.form == Form::Noun {
        1
    } else {
        2
    }
}

/// Clean cells (no stored distractor shares a word or stem with the ask), then the same four
/// with such a distractor present. Only C1, C2 and C3 are gated.
const CELLS: [&str; 8] = ["C1", "C2", "C3", "S", "C1d", "C2d", "C3d", "Sd"];
const GATED: [usize; 3] = [0, 1, 2];

struct Election {
    ask: usize,
    /// Stored statements; `stored[0]` is the gold one.
    stored: Vec<usize>,
    cell: usize,
}

fn by_attr(items: &[Wording]) -> BTreeMap<usize, Vec<usize>> {
    let mut m: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, w) in items.iter().enumerate() {
        m.entry(w.attr).or_default().push(i);
    }
    m
}

/// Returns the elections and the number of draws left out because the ask or the gold
/// statement has no core word.
fn draw_elections(setup: &Setup, pool: &[usize], k: usize, seed: u64, min_cell: usize, cap: usize) -> (Vec<Election>, usize) {
    let s_by = by_attr(&setup.stmts);
    let a_by = by_attr(&setup.asks);
    let mut rng = Rng(mix(seed, k as u64));
    let mut out = Vec::new();
    let mut have = [0usize; 8];
    let mut empty = 0;
    for _ in 0..cap {
        if GATED.iter().all(|&c| have[c] >= min_cell) {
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
        let (q, g) = (&setup.asks[ask], &setup.stmts[stored[0]]);
        if q.core.is_empty() || g.core.is_empty() {
            empty += 1;
            continue;
        }
        let mut cell = cell_of(setup, q, g);
        if stored[1..].iter().any(|&s| shares(q, &setup.stmts[s]) || shares_stem(setup, q, &setup.stmts[s])) {
            cell += 4;
        }
        if have[cell] >= min_cell {
            continue;
        }
        have[cell] += 1;
        out.push(Election { ask, stored, cell });
    }
    (out, empty)
}

/// Correct and scored per (cell, attribute). With `blind`, the score of a statement is the
/// same for every ask (a reader that never sees the question).
fn tally(setup: &Setup, scores: &[u32], elections: &[Election], blind: Option<&[u64]>) -> BTreeMap<(usize, usize), (usize, usize)> {
    let ns = setup.stmts.len();
    let mut t: BTreeMap<(usize, usize), (usize, usize)> = BTreeMap::new();
    for e in elections {
        let sc = |s: usize| -> u64 { blind.map_or(scores[e.ask * ns + s] as u64, |b| b[s]) };
        let gold = sc(e.stored[0]);
        let best_other = e.stored[1..].iter().map(|&s| sc(s)).max().unwrap_or(0);
        let entry = t.entry((e.cell, setup.asks[e.ask].attr)).or_default();
        entry.1 += 1;
        if gold > best_other {
            entry.0 += 1;
        }
    }
    t
}

// ---------------------------------------------------------------- T1 on bundled span codes

fn bundle(w: &Wording, codes: &[Code], words: usize, salt: u64) -> Code {
    let mut acc = vec![0.0f64; words * 64];
    for &t in &w.core {
        add_code(&mut acc, &codes[t], 1.0);
    }
    sign_code(&acc, mix(salt, (w.attr * 1000 + w.pos) as u64))
}

struct T1 {
    j: f64,
    kappa: f64,
    positive: (usize, usize),
}

/// Per-coordinate agreement rates over (ask, statement) pairs with no shared word or stem:
/// same attribute, and different attribute. Only wordings whose position has the given parity.
fn rates(setup: &Setup, qc: &[Code], sc: &[Code], attrs: &BTreeSet<usize>, parity: usize, n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut same = vec![0u64; n];
    let mut diff = vec![0u64; n];
    let (mut ns, mut nd) = (0u64, 0u64);
    for (qi, q) in setup.asks.iter().enumerate() {
        if !attrs.contains(&q.attr) || q.core.is_empty() || q.pos % 2 != parity {
            continue;
        }
        for (si, s) in setup.stmts.iter().enumerate() {
            if !attrs.contains(&s.attr) || s.core.is_empty() || s.pos % 2 != parity {
                continue;
            }
            if shares(q, s) || shares_stem(setup, q, s) {
                continue;
            }
            let is_same = q.attr == s.attr;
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

/// Fit on even-position wordings of the fit attributes; test on odd-position wordings of the
/// test attributes (attributes and frames both unseen).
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
        let (fs, fd) = rates(setup, &qc, &sc, &fit, 0, n);
        let (ts, td) = rates(setup, &qc, &sc, &test, 1, n);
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
            if !test.contains(&q.attr) || q.core.is_empty() || q.pos % 2 != 1 {
                continue;
            }
            let ok = |s: &usize| -> bool {
                let st = &setup.stmts[*s];
                st.pos % 2 == 1 && !st.core.is_empty() && !shares(q, st) && !shares_stem(setup, q, st)
            };
            let golds: Vec<usize> = s_by[&q.attr].iter().copied().filter(ok).collect();
            if golds.is_empty() {
                continue;
            }
            let g = score(&qc[qi], &sc[golds[rng.below(golds.len())]]);
            let mut worst = f64::MIN;
            for &b in &test {
                let others: Vec<usize> = s_by[&b].iter().copied().filter(ok).collect();
                if b == q.attr || others.is_empty() {
                    continue;
                }
                let d = score(&qc[qi], &sc[others[rng.below(others.len())]]);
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

/// Pooled over seeds: (reader, k, cell name) -> (correct, scored).
type Pooled = BTreeMap<(String, usize, &'static str), (usize, usize)>;

type External = Vec<(String, HashMap<String, Vec<f32>>)>;

fn census(stream: &[u64], cfg: &Config, header: &str, external: &External, out: &mut dyn std::io::Write) -> Res<Pooled> {
    let setup = build_setup();
    let counts = count_stream(stream, &setup.words, cfg.window, cfg.top);
    let w = |out: &mut dyn std::io::Write, s: String| out.write_all(s.as_bytes()).and_then(|()| out.write_all(b"\n")).map_err(|e| e.to_string());
    let unseen = setup.words.iter().filter(|t| !counts.unigram.contains_key(&word_hash(t.as_bytes()))).count();
    w(out, format!(
        "{{\"kind\":\"setup\",{header},\"stream_words\":{},\"distinct_words\":{},\"target_words\":{},\"targets_absent_from_stream\":{unseen},\"statements\":{},\"asks\":{},\"pool\":{:?},\"window\":{},\"top\":{},\"n\":{}}}",
        stream.len(), counts.unigram.len(), setup.words.len(), setup.stmts.len(), setup.asks.len(), cfg.pool, cfg.window, cfg.top, cfg.words * 64
    ))?;
    let mut elections = Vec::new();
    for &k in &cfg.ks {
        for &seed in &cfg.seeds {
            let (e, empty) = draw_elections(&setup, &cfg.pool, k, seed, cfg.min_cell, 4_000_000);
            let mut have = [0usize; 8];
            for x in &e {
                have[x.cell] += 1;
            }
            w(out, format!("{{\"kind\":\"draw\",\"k\":{k},\"seed\":{seed},\"cells\":{:?},\"counts\":{have:?},\"left_out_no_core_word\":{empty}}}", CELLS))?;
            elections.push((k, seed, e, have));
        }
    }
    let ns = setup.stmts.len();
    let pool_asks: Vec<usize> = setup.asks.iter().enumerate().filter(|(_, q)| cfg.pool.contains(&q.attr)).map(|(i, _)| i).collect();
    let mut pooled: Pooled = BTreeMap::new();
    let mut per_attr: BTreeMap<(String, usize, &'static str, usize), (usize, usize)> = BTreeMap::new();
    let mut code_sets: Vec<(String, Vec<Code>, usize)> = Vec::new();
    for kind in [Kind::K0, Kind::K3, Kind::K2, Kind::K2w] {
        let (codes, fallback) = codes_for(kind, &counts, &setup.words, cfg.words);
        code_sets.push((kind.name().to_owned(), codes, fallback));
    }
    for (name, vectors) in external {
        let (codes, fallback) = external_codes(vectors, &setup.words, cfg.words);
        code_sets.push((name.clone(), codes, fallback));
    }
    for (code_name, codes, fallback) in &code_sets {
        let fallback = *fallback;
        for core in [true, false] {
            let scores = score_matrix(&setup, codes, core);
            let name = format!("{code_name}{}", if core { "" } else { "-all" });
            // Controls on the core score: a reader that never sees the ask, and one that
            // picks the statement with the most core words.
            let blind: Vec<u64> = (0..ns).map(|s| pool_asks.iter().map(|&q| scores[q * ns + s] as u64).sum()).collect();
            let length: Vec<u64> = setup.stmts.iter().map(|s| s.core.len() as u64).collect();
            let mut readers: Vec<(String, Option<&[u64]>)> = vec![(name.clone(), None)];
            if core {
                readers.push((format!("{name}-blind"), Some(&blind)));
                if code_name == "K0" {
                    readers.push(("LEN".to_owned(), Some(&length)));
                }
            }
            for (reader, b) in &readers {
                for (k, seed, e, have) in &elections {
                    let mut cells: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
                    for ((cell, attr), (c, n)) in tally(&setup, &scores, e, *b) {
                        // A gated cell with fewer than 200 elections is not scored.
                        if have[cell] < 200 && GATED.contains(&cell) {
                            continue;
                        }
                        let x = cells.entry(cell).or_default();
                        x.0 += c;
                        x.1 += n;
                        let x = per_attr.entry((reader.clone(), *k, CELLS[cell], attr)).or_default();
                        x.0 += c;
                        x.1 += n;
                    }
                    for (cell, (c, n)) in cells {
                        w(out, format!("{{\"kind\":\"election\",\"reader\":\"{reader}\",\"k\":{k},\"seed\":{seed},\"cell\":\"{}\",\"correct\":{c},\"n\":{n}}}", CELLS[cell]))?;
                        let p = pooled.entry((reader.clone(), *k, CELLS[cell])).or_default();
                        p.0 += c;
                        p.1 += n;
                    }
                }
            }
            if core {
                if let Some((k, _, e, _)) = elections.last() {
                    let mut shown = 0;
                    for x in e.iter().filter(|x| x.cell == 1 || x.cell == 2) {
                        let best = x.stored.iter().copied().max_by_key(|&s| (scores[x.ask * ns + s], s != x.stored[0])).unwrap_or(x.stored[0]);
                        if best == x.stored[0] || shown == 8 {
                            continue;
                        }
                        shown += 1;
                        w(out, format!(
                            "{{\"kind\":\"miss\",\"reader\":\"{name}\",\"k\":{k},\"cell\":\"{}\",\"ask\":\"{}\",\"gold\":\"{}\",\"elected\":\"{}\"}}",
                            CELLS[x.cell], setup.asks[x.ask].text, setup.stmts[x.stored[0]].text, setup.stmts[best].text
                        ))?;
                    }
                }
            }
        }
        let t = t1(&setup, codes, &cfg.pool, cfg.words, cfg.seeds[0]);
        w(out, format!(
            "{{\"kind\":\"t1\",\"code\":\"{code_name}\",\"fallback_targets\":{fallback},\"J\":{:.4},\"kappa\":{:.4},\"J_eff\":{:.4},\"positive\":{},\"queries\":{}}}",
            t.j, t.kappa, t.j / t.kappa, t.positive.0, t.positive.1
        ))?;
        eprintln!("{code_name:4} T1: J {:.3} kappa {:.3} J_eff {:.3} positive {}/{} fallback {fallback}", t.j, t.kappa, t.j / t.kappa, t.positive.0, t.positive.1);
    }
    for ((reader, k, cell, attr), (c, n)) in &per_attr {
        w(out, format!("{{\"kind\":\"attr\",\"reader\":\"{reader}\",\"k\":{k},\"cell\":\"{cell}\",\"attr\":{attr},\"correct\":{c},\"n\":{n}}}"))?;
    }
    for ((reader, k, cell), (c, n)) in &pooled {
        eprintln!("{reader:10} k={k:2} {cell:3}: {c}/{n} = {:.1}%", 100.0 * *c as f64 / *n as f64);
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

fn shuffle(stream: &mut [u64], seed: u64) {
    let mut rng = Rng(seed);
    for i in (1..stream.len()).rev() {
        stream.swap(i, rng.below(i + 1));
    }
}

/// The word-hash stream of the token file, and the JSON head naming both inputs by sha256.
fn load_stream(args: &Args, dict: Option<&mut HashMap<u64, String>>) -> Res<(Vec<u64>, String)> {
    let tok_bytes = std::fs::read(args.need("tokenizer")?).map_err(|e| e.to_string())?;
    let tok = uor_r4_tokenizer::ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).ok_or("tokenizer: not a byte-level BPE json")?;
    let raw = std::fs::read(args.need("tokens")?).map_err(|e| e.to_string())?;
    let header = args.num("header", 64)?;
    if raw.len() < header || (raw.len() - header) % 2 != 0 {
        return Err("token stream: bad length".into());
    }
    let pieces: Vec<Vec<u8>> = (0..tok.vocab_size() as u32).map(|id| tok.decode_bytes(&[id])).collect();
    let ids = raw[header..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as usize);
    if let Some(bad) = ids.clone().find(|&i| i >= pieces.len()) {
        return Err(format!("stream token {bad} is outside the tokenizer vocabulary {}", pieces.len()));
    }
    let stream = hash_words_dict(ids.flat_map(|i| pieces[i].iter().copied()), dict);
    Ok((stream, format!("\"tokenizer_sha256\":\"{}\",\"tokens_sha256\":\"{}\"", sha256_hex(&tok_bytes), sha256_hex(&raw))))
}

fn cmd_run(args: &Args) -> Res<()> {
    let (mut stream, head) = load_stream(args, None)?;
    let wanted: BTreeSet<String> = build_setup().words.into_iter().collect();
    let mut external: External = Vec::new();
    for spec in args.get("vectors").unwrap_or("").split(',').filter(|s| !s.is_empty()) {
        let (name, path) = spec.split_once('=').ok_or("--vectors wants NAME=FILE[,NAME=FILE]")?;
        let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        eprintln!("vectors {name}: {path} sha256 {}", sha256_hex(&bytes));
        drop(bytes);
        external.push((name.to_owned(), read_vectors(path, &wanted)?));
    }
    let shuffled = args.get("shuffle-stream").map(|s| s.parse::<u64>().map_err(|_| "--shuffle-stream")).transpose()?;
    if let Some(seed) = shuffled {
        shuffle(&mut stream, seed);
    }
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
    let head = format!("{head},\"shuffled\":{}", shuffled.map_or("null".to_owned(), |s| s.to_string()));
    let path = args.need("out")?;
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|e| format!("{path}: {e}"))?;
    census(&stream, &cfg, &head, &external, &mut file)?;
    file.flush().map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- self-test on a planted stream

/// A word stream in which every core word of an attribute occurs between two words of that
/// attribute's own context set, with frequent filler around.
fn planted_stream(seed: u64, len: usize) -> Vec<u64> {
    let setup = build_setup();
    let mut per_attr: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); ATTRS_V4.len()];
    for w in setup.stmts.iter().chain(&setup.asks) {
        per_attr[w.attr].extend(w.core.iter().copied());
    }
    let per_attr: Vec<Vec<usize>> = per_attr.into_iter().map(|s| s.into_iter().collect()).collect();
    let h = |s: String| word_hash(s.as_bytes());
    let mut rng = Rng(seed);
    let mut s = Vec::with_capacity(len);
    while s.len() < len {
        let a = rng.below(ATTRS_V4.len());
        if per_attr[a].is_empty() {
            continue;
        }
        s.push(h(format!("filler{}", rng.below(256))));
        s.push(h(format!("ctx{a}x{}", rng.below(24))));
        s.push(h(setup.words[per_attr[a][rng.below(per_attr[a].len())]].clone()));
        s.push(h(format!("ctx{a}x{}", rng.below(24))));
        s.push(h(format!("filler{}", rng.below(256))));
    }
    s
}

fn selftest_run(shuffled: bool) -> Res<Pooled> {
    let mut stream = planted_stream(7, 3_000_000);
    if shuffled {
        shuffle(&mut stream, 99);
    }
    let cfg = Config { window: 1, top: 256, words: 16, min_cell: 300, ks: vec![8], seeds: vec![7], pool: (0..12).collect() };
    census(&stream, &cfg, "\"selftest\":true", &Vec::new(), &mut std::io::sink())
}

fn rate(m: &Pooled, reader: &str, cell: &'static str) -> f64 {
    let (c, n) = m[&(reader.to_owned(), 8, cell)];
    c as f64 / n as f64
}

fn cmd_selftest() -> Res<()> {
    let planted = selftest_run(false)?;
    let shuffled = selftest_run(true)?;
    for cell in ["C2", "C3"] {
        let k0 = rate(&planted, "K0", cell);
        for code in ["K2", "K2w"] {
            let (p, sh) = (rate(&planted, code, cell), rate(&shuffled, code, cell));
            println!("{cell}: K0 {k0:.3}  {code} planted {p:.3}  {code} shuffled {sh:.3}");
            if p < 0.9 {
                return Err(format!("planted structure not recovered on {cell}: {code} {p:.3}"));
            }
            if sh > k0 + 0.1 {
                return Err(format!("shuffled stream still above K0 on {cell}: {code} {sh:.3} against {k0:.3}"));
            }
        }
        let blind = rate(&planted, "K2-blind", cell);
        if blind > 0.3 {
            return Err(format!("a reader that never sees the ask wins {blind:.3} on {cell}"));
        }
    }
    println!("selftest ok");
    Ok(())
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let r = match a.first().map(String::as_str) {
        Some("run") => Args::parse(&a[1..]).and_then(|x| cmd_run(&x)),
        Some("selftest") => cmd_selftest().and_then(|()| train::selftest()),
        Some("train") => Args::parse(&a[1..]).and_then(|x| train::cmd_train(&x)),
        Some("leak") => Args::parse(&a[1..]).and_then(|x| train::cmd_leak(&x)),
        Some("boot") => Args::parse(&a[1..]).and_then(|x| train::cmd_boot(&x)),
        _ => Err("usage: claude528-codes run|train|leak|boot|selftest (see the head of src/main.rs)".into()),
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
    fn wording_counts_and_words() {
        assert_eq!(statements(0).len(), 21);
        assert_eq!(asks(0).len(), 12 + 2 + 72 + 3);
        assert_eq!(strip_value("{V} is my job."), "is my job.");
        assert_eq!(split_words("What's my cat's name?"), vec!["what's", "my", "cat's", "name"]);
        assert_eq!(hash_words("My JOB, my job.".bytes()), vec![word_hash(b"my"), word_hash(b"job"), word_hash(b"my"), word_hash(b"job")]);
    }

    #[test]
    fn frame_words_are_not_core_and_cells_see_shared_words() {
        let s = build_setup();
        let idx = |w: &str| s.words.iter().position(|x| x == w).unwrap();
        let q = s.asks.iter().find(|w| w.attr == 0 && w.text == "What is my job?").unwrap();
        assert_eq!(q.core, vec![idx("job")]);
        let same = s.stmts.iter().find(|w| w.attr == 0 && w.text == "My job is.").unwrap();
        let other = s.stmts.iter().find(|w| w.attr == 0 && w.text == "My career is.").unwrap();
        assert_eq!(cell_of(&s, q, same), 0);
        assert_eq!(cell_of(&s, q, other), 1);
    }

    #[test]
    fn planted_stream_is_recovered_and_shuffle_kills_it() {
        cmd_selftest().unwrap();
    }

    #[test]
    fn pairing_is_learned_where_counting_sees_nothing() {
        train::selftest().unwrap();
    }
}
