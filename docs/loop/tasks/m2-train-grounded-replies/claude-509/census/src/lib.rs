//! claude-509 session-row census: exact repeats, surprisal anchors and candidate sets over token
//! streams. Integer only; definitions are those of `../ORDER.md` ("Definitions (fixed here)"),
//! literal readings of ambiguous points are listed in `../NOTES.md`.
#![forbid(unsafe_code)]

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use uor_r4_native_vector::butterfly_lookback::{ConversationLookback, LookbackRead};

/// Anchors kept at a read time.
pub const K: usize = 4;
/// Candidate positions after each anchor's p.
pub const W: usize = 8;
/// Longest repeat run, in tokens.
pub const MAX_RUN: usize = 8;
/// Token ids are below this.
pub const VOCAB: usize = 4096;
/// Surprisal is `-log2` scaled by `2^SCALE_BITS`.
pub const SCALE_BITS: u32 = 20;
/// θ grid in bits: 4, 6, …, 40.
pub const THETA_GRID_BITS: std::ops::RangeInclusive<u64> = 4..=40;
/// θ rule: anchor recall on A3 TRAIN real items at least this percent.
pub const THETA_RECALL_PCT: u64 = 98;

pub type R<T> = Result<T, String>;

// ---------------------------------------------------------------- files and hashes

pub fn read_file(path: &str) -> R<Vec<u8>> {
    fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Writes a new file; refuses to overwrite an existing one.
pub fn write_new(path: &str, bytes: &[u8]) -> R<()> {
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("cannot create {path} (outputs are never overwritten): {e}"))?;
    f.write_all(bytes).map_err(|e| format!("cannot write {path}: {e}"))
}

pub fn write_json_new(path: &str, v: &Value) -> R<()> {
    let mut s = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    s.push('\n');
    write_new(path, s.as_bytes())
}

pub fn read_u16_stream(bytes: &[u8], path: &str) -> R<Vec<u16>> {
    if !bytes.len().is_multiple_of(2) {
        return Err(format!("{path}: odd byte length {}, not a little-endian u16 stream", bytes.len()));
    }
    Ok(bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect())
}

fn check_vocab(ids: &[u16], what: &str) -> R<()> {
    match ids.iter().position(|&t| usize::from(t) >= VOCAB) {
        Some(i) => Err(format!("{what}: token id {} at position {i} is not below {VOCAB}", ids[i])),
        None => Ok(()),
    }
}

// ---------------------------------------------------------------- unigram and surprisal

/// Counts of each token id in a stream (all tokens, BOS included).
pub fn unigram_counts(ids: &[u16]) -> R<Vec<u64>> {
    check_vocab(ids, "token stream")?;
    let mut c = vec![0u64; VOCAB];
    for &t in ids {
        c[usize::from(t)] += 1;
    }
    Ok(c)
}

pub fn unigram_bytes(c: &[u64]) -> Vec<u8> {
    c.iter().flat_map(|x| x.to_le_bytes()).collect()
}

pub fn parse_unigram(bytes: &[u8], path: &str) -> R<Vec<u64>> {
    if bytes.len() != VOCAB * 8 {
        return Err(format!("{path}: {} bytes, a unigram file is exactly {} (4,096 LE u64)", bytes.len(), VOCAB * 8));
    }
    Ok(bytes.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap_or([0; 8]))).collect())
}

/// `floor(2^20 * log2(num / den))` for `num >= den >= 1`, integer only: the integer part by bit
/// length, the 20 fraction bits by repeated squaring of a 62-fraction-bit fixed-point mantissa.
pub fn log2_ratio_scaled(num: u64, den: u64) -> u64 {
    assert!(den >= 1 && num >= den, "log2_ratio_scaled needs num >= den >= 1");
    const F: u32 = 62;
    let (n128, d128) = (u128::from(num), u128::from(den));
    let mut ip = 0u32;
    while (d128 << (ip + 1)) <= n128 {
        ip += 1;
    }
    let mut x: u128 = (n128 << F) / (d128 << ip); // in [2^62, 2^63)
    let mut r: u64 = u64::from(ip) << SCALE_BITS;
    for bit in (0..SCALE_BITS).rev() {
        x = (x * x) >> F;
        if x >= (2u128 << F) {
            x >>= 1;
            r |= 1u64 << bit;
        }
    }
    r
}

/// Surprisal table: `floor(2^20 * -log2(count/total))`; a never-seen token gets the count-1 value.
pub fn surprisal_table(counts: &[u64]) -> R<Vec<u64>> {
    let total: u64 = counts.iter().try_fold(0u64, |a, &c| a.checked_add(c)).ok_or("unigram total overflows u64")?;
    if total == 0 {
        return Err("unigram counts sum to zero".into());
    }
    Ok(counts.iter().map(|&c| log2_ratio_scaled(total, c.max(1))).collect())
}

// ---------------------------------------------------------------- repeat events and anchors

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    /// Position the run ends at.
    pub t: usize,
    /// Run length, 1..=MAX_RUN.
    pub len: usize,
    /// Latest earlier end of the same run.
    pub p: usize,
    /// Sum of the run's token surprisals (2^20-scaled).
    pub surprisal: u64,
}

fn pack(tokens: &[u16]) -> u128 {
    tokens.iter().fold(0u128, |k, &t| (k << 16) | u128::from(t))
}

/// First position of the user content (the extractor's content start, as claude-502 `data.rs`).
pub const CONTENT_START: usize = 4;

/// All repeat events of a stream, in position order. The event at t depends only on `ids[..=t]`.
pub fn repeat_events(ids: &[u16], table: &[u64]) -> Vec<Event> {
    repeat_events_seg(ids, table, &vec![Some(0); ids.len()])
}

/// Events of an item for R1-R3 (Amendment 1): only positions in `[CONTENT_START, qm]`, a run and its
/// earlier occurrence both lie wholly inside that window.
pub fn item_events(ids: &[u16], qm: usize, table: &[u64]) -> Vec<Event> {
    let seg: Vec<Option<usize>> = (0..ids.len()).map(|i| (CONTENT_START..=qm).contains(&i).then_some(0)).collect();
    repeat_events_seg(ids, table, &seg)
}

/// Repeat events where a run, and the earlier occurrence it matches, must each lie wholly inside
/// one segment (`seg[i]` = the segment of position i, `None` = outside every segment).
pub fn repeat_events_seg(ids: &[u16], table: &[u64], seg: &[Option<usize>]) -> Vec<Event> {
    assert_eq!(ids.len(), seg.len());
    let mut last_end: Vec<HashMap<u128, usize>> = (0..MAX_RUN).map(|_| HashMap::new()).collect();
    let mut out = Vec::new();
    let mut cont = 0usize; // positions ending at t inside t's segment
    for t in 0..ids.len() {
        cont = match seg[t] {
            None => 0,
            Some(_) if t > 0 && seg[t - 1] == seg[t] => cont + 1,
            Some(_) => 1,
        };
        let maxl = MAX_RUN.min(cont);
        for len in (1..=maxl).rev() {
            if let Some(&p) = last_end[len - 1].get(&pack(&ids[t + 1 - len..=t])) {
                let surprisal = ids[t + 1 - len..=t].iter().map(|&x| table[usize::from(x)]).sum();
                out.push(Event { t, len, p, surprisal });
                break;
            }
        }
        for len in 1..=maxl {
            last_end[len - 1].insert(pack(&ids[t + 1 - len..=t]), t);
        }
    }
    out
}

/// Anchors at read time `tr`: the K events at positions <= tr with surprisal >= theta, greatest
/// surprisal first, ties to the later event, an event whose p is already taken skipped.
pub fn anchors(events: &[Event], tr: usize, theta: u64) -> Vec<Event> {
    anchors_from(events, tr, theta, 0)
}

/// As `anchors`, but only events at positions >= `min_t` may become anchors (claude-510 variant Q:
/// `min_t` = the question start, so only repeats seen inside the question hold an anchor).
pub fn anchors_from(events: &[Event], tr: usize, theta: u64, min_t: usize) -> Vec<Event> {
    let mut c: Vec<Event> = events.iter().filter(|e| e.t >= min_t && e.t <= tr && e.surprisal >= theta).copied().collect();
    c.sort_by(|a, b| b.surprisal.cmp(&a.surprisal).then(b.t.cmp(&a.t)));
    let mut out: Vec<Event> = Vec::with_capacity(K);
    for e in c {
        if out.len() == K {
            break;
        }
        if out.iter().all(|o| o.p != e.p) {
            out.push(e);
        }
    }
    out
}

/// Candidate positions p+1..=p+W of each anchor, clipped to the stream `0..=tr`; sorted, unique.
pub fn candidates(anchors: &[Event], tr: usize) -> Vec<usize> {
    let mut v: Vec<usize> = anchors.iter().flat_map(|a| (a.p + 1..=a.p + W).filter(move |&q| q <= tr)).collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// Look-back read after each position: `out[i]` is the read after observing `ids[..=i]`.
pub fn lookback_reads(ids: &[u16]) -> Vec<Option<LookbackRead>> {
    let mut lb = ConversationLookback::new();
    ids.iter().map(|&t| lb.observe(t)).collect()
}

// ---------------------------------------------------------------- Wilson bound

/// Point value in parts per million (floor).
pub fn point_ppm(k: u64, n: u64) -> u64 {
    if n == 0 {
        0
    } else {
        (u128::from(k) * 1_000_000 / u128::from(n)) as u64
    }
}

/// Wilson 95% (z = 1.96) lower bound in parts per million, floored, integer only:
/// `(k + z²/2 - z*sqrt(k(n-k)/n + z²/4)) / (n + z²)`, every term at 10^10 fixed point, the square
/// root rounded up so the bound is never overstated. n = 0 gives 0.
pub fn wilson_lb_ppm(k: u64, n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    assert!(k <= n);
    let (k, n) = (u128::from(k), u128::from(n));
    const S: u128 = 10_000_000_000; // 10^10
    let a = k * S + 19_208 * 1_000_000; // k + 1.9208
    let inner_num = k * (n - k) * S * S + 9_604 * 10u128.pow(16) * n; // (k(n-k)/n + 0.9604) * 10^20 * n
    let inner = inner_num.div_ceil(n);
    let mut s = isqrt(inner);
    if s * s < inner {
        s += 1;
    }
    let b = (196 * s).div_ceil(100); // 1.96 * sqrt, 10^10 scale
    if b >= a {
        return 0;
    }
    let den = n * S + 38_416 * 1_000_000; // n + 3.8416
    ((a - b) * 1_000_000 / den) as u64
}

pub fn isqrt(v: u128) -> u128 {
    if v < 2 {
        return v;
    }
    let mut x = 1u128 << (128 - v.leading_zeros()).div_ceil(2);
    loop {
        let y = (x + v / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

pub fn stat(k: u64, n: u64) -> Value {
    json!({"k": k, "n": n, "point_ppm": point_ppm(k, n), "wilson_lb_ppm": wilson_lb_ppm(k, n)})
}

// ---------------------------------------------------------------- extractor rows

#[derive(Clone, Debug)]
pub struct Fact {
    pub name_pos: usize,
    pub name_len: usize,
    pub value_step: usize,
    pub value_tok: u16,
}

#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub real: bool,
    pub ids: Vec<u16>,
    pub qstart: usize,
    pub qm: usize,
    pub facts: Vec<Fact>,
    pub asked: Option<usize>,
    /// The row's `order` (0 = the asked actor is first written), if present.
    pub order: Option<u64>,
}

impl Item {
    pub fn t_read(&self) -> usize {
        self.ids.len() - 1
    }
    pub fn events(&self, table: &[u64]) -> Vec<Event> {
        item_events(&self.ids, self.qm, table)
    }
    pub fn name_end(&self, f: usize) -> usize {
        self.facts[f].name_pos + self.facts[f].name_len - 1
    }
}

pub struct Loaded {
    pub items: Vec<Item>,
    pub rows_without_ids: Vec<String>,
    pub hashes: Value,
}

fn field_u64(r: &Value, k: &str, id: &str) -> R<u64> {
    r[k].as_u64().ok_or_else(|| format!("row {id}: field `{k}` missing or not an unsigned integer"))
}

/// Reads `<dir>/rows.jsonl` and `<dir>/manifest.json` (for `dot_id`) as written by
/// claude-501/extract2. frames.i32le is not read.
pub fn load_dir(dir: &str) -> R<Loaded> {
    let rows_path = format!("{dir}/rows.jsonl");
    let man_path = format!("{dir}/manifest.json");
    let man_b = read_file(&man_path)?;
    let rows_b = read_file(&rows_path)?;
    let man: Value = serde_json::from_slice(&man_b).map_err(|e| format!("{man_path}: {e}"))?;
    let dot_id = man["dot_id"].as_u64().ok_or_else(|| format!("{man_path}: no integer `dot_id`"))? as u16;
    let text = std::str::from_utf8(&rows_b).map_err(|e| format!("{rows_path}: {e}"))?;
    let mut items = Vec::new();
    let mut rows_without_ids = Vec::new();
    for (ln, l) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let r: Value = serde_json::from_str(l).map_err(|e| format!("{rows_path} line {}: {e}", ln + 1))?;
        let id = r["id"].as_str().ok_or_else(|| format!("{rows_path} line {}: no `id`", ln + 1))?.to_string();
        let Some(arr) = r["ids"].as_array() else {
            rows_without_ids.push(id);
            continue;
        };
        let ids: Vec<u16> = arr
            .iter()
            .map(|x| x.as_u64().filter(|&v| v <= u64::from(u16::MAX)).map(|v| v as u16))
            .collect::<Option<_>>()
            .ok_or_else(|| format!("row {id}: `ids` holds a non-u16 value"))?;
        check_vocab(&ids, &format!("row {id}"))?;
        if ids.is_empty() {
            return Err(format!("row {id}: empty `ids`"));
        }
        let qm = field_u64(&r, "qm", &id)? as usize;
        if qm >= ids.len() {
            return Err(format!("row {id}: qm {qm} outside ids"));
        }
        let qstart = (0..qm).rev().find(|&t| ids[t] == dot_id).map_or(4, |t| t + 1); // as claude-502 data.rs
        let kind = r["kind"].as_str().unwrap_or("");
        let real = match kind {
            "real" => true,
            "nosrc" => false,
            other => return Err(format!("row {id}: kind `{other}` is neither `real` nor `nosrc`")),
        };
        let mut facts = Vec::new();
        for f in r["facts"].as_array().cloned().unwrap_or_default() {
            let fact = Fact {
                name_pos: field_u64(&f, "name_pos", &id)? as usize,
                name_len: field_u64(&f, "name_len", &id)? as usize,
                value_step: field_u64(&f, "value_step", &id)? as usize,
                value_tok: field_u64(&f, "value_tok", &id)? as u16,
            };
            if fact.name_len == 0 || fact.name_pos + fact.name_len > ids.len() || fact.value_step >= ids.len() {
                return Err(format!("row {id}: a fact's span lies outside ids"));
            }
            facts.push(fact);
        }
        let asked = r["asked_fact"].as_u64().map(|x| x as usize);
        if let Some(a) = asked {
            if a >= facts.len() {
                return Err(format!("row {id}: asked_fact {a} has no fact"));
            }
        }
        if real && asked.is_none() {
            return Err(format!("row {id}: a real item without `asked_fact`"));
        }
        let order = r["order"].as_u64();
        items.push(Item { id, real, ids, qstart, qm, facts, asked, order });
    }
    let hashes = json!({rows_path: sha256_hex(&rows_b), man_path: sha256_hex(&man_b)});
    Ok(Loaded { items, rows_without_ids, hashes })
}

pub fn find_seq(h: &[u16], n: &[u16]) -> Vec<usize> {
    if n.is_empty() || h.len() < n.len() {
        return vec![];
    }
    h.windows(n.len()).enumerate().filter_map(|(i, x)| (x == n).then_some(i)).collect()
}

// ---------------------------------------------------------------- frozen θ

pub struct Frozen {
    pub theta: u64,
    pub hash: String,
    /// claude-510: anchors only from events inside the question (`anchor_source` = "question").
    pub question_only: bool,
}

pub fn load_frozen(path: &str) -> R<Frozen> {
    let b = read_file(path)?;
    let v: Value = serde_json::from_slice(&b).map_err(|e| format!("{path}: {e}"))?;
    let theta = v["theta"].as_u64().ok_or_else(|| format!("{path}: `theta` is null or missing (no θ on the grid reached the recall rule); nothing can be counted"))?;
    if v["constants"] != constants(Some(theta)) {
        return Err(format!("{path}: its constants differ from this tool's"));
    }
    let question_only = match v.get("anchor_source").and_then(Value::as_str) {
        None | Some("all") => false,
        Some("question") => true,
        Some(o) => return Err(format!("{path}: unknown anchor_source {o}")),
    };
    Ok(Frozen { theta, hash: sha256_hex(&b), question_only })
}

pub fn constants(theta: Option<u64>) -> Value {
    json!({"K": K, "W": W, "max_run": MAX_RUN, "vocab": VOCAB, "scale_bits": SCALE_BITS,
        "theta": theta, "theta_bits": theta.map(|t| t >> SCALE_BITS)})
}

pub fn load_table(path: &str) -> R<(Vec<u64>, String)> {
    let b = read_file(path)?;
    let c = parse_unigram(&b, path)?;
    Ok((surprisal_table(&c)?, sha256_hex(&b)))
}

fn anchor_hit(it: &Item, an: &[Event]) -> bool {
    let end = it.name_end(it.asked.expect("real items carry asked_fact"));
    an.iter().any(|x| x.p == end)
}

/// `fit-theta`: the largest grid θ with anchor recall >= 98% on the real items of `dir`.
pub fn fit_theta(dir: &str, unigram: &str, out: &str) -> R<(Value, bool)> {
    fit_theta_src(dir, unigram, out, false)
}

/// `fit-theta` with the anchor source chosen: `question_only` = claude-510 variant Q.
pub fn fit_theta_src(dir: &str, unigram: &str, out: &str, question_only: bool) -> R<(Value, bool)> {
    if fs::metadata(out).is_ok() {
        return Err(format!("{out} exists; θ is fixed once and never refitted"));
    }
    let l = load_dir(dir)?;
    let (table, uh) = load_table(unigram)?;
    let real: Vec<(&Item, Vec<Event>)> = l.items.iter().filter(|i| i.real).map(|i| (i, i.events(&table))).collect();
    let n = real.len() as u64;
    let mut grid = Vec::new();
    let mut best: Option<u64> = None;
    for bits in THETA_GRID_BITS.step_by(2) {
        let theta = bits << SCALE_BITS;
        let (mut k, mut in_passage, mut in_question) = (0u64, 0u64, 0u64);
        for (i, ev) in &real {
            let an = anchors_from(ev, i.t_read(), theta, if question_only { i.qstart } else { 0 });
            k += u64::from(anchor_hit(i, &an));
            in_passage += an.iter().filter(|x| x.t < i.qstart).count() as u64;
            in_question += an.iter().filter(|x| x.t >= i.qstart).count() as u64;
        }
        let ok = n > 0 && k * 100 >= THETA_RECALL_PCT * n;
        if ok {
            best = Some(theta);
        }
        grid.push(json!({"theta_bits": bits, "theta": theta, "recall": stat(k, n), "meets_98pct": ok,
            "anchors_in_passage_t_lt_qstart": in_passage, "anchors_in_question_t_ge_qstart": in_question}));
    }
    let mut inputs = l.hashes.clone();
    inputs[unigram] = json!(uh);
    let v = json!({"tool": "claude509-census", "subcommand": "fit-theta", "inputs": inputs,
        "constants": constants(best), "theta": best, "rule": "largest grid value (4,6,..,40 bits x 2^20) with anchor recall on real items >= 98%",
        "real_items": n, "rows_without_ids": l.rows_without_ids, "grid": grid});
    let mut v = v;
    if question_only {
        v["anchor_source"] = json!("question");
    }
    write_json_new(out, &v)?;
    Ok((v, best.is_some()))
}

// ---------------------------------------------------------------- rows (R1, R2, R3)

#[derive(Default, Clone, Copy)]
struct KN(u64, u64);
impl KN {
    fn add(&mut self, hit: bool) {
        self.0 += u64::from(hit);
        self.1 += 1;
    }
    fn v(self) -> Value {
        stat(self.0, self.1)
    }
}

pub fn rows(dir: &str, unigram: &str, frozen: &str, out: &str) -> R<Value> {
    if fs::metadata(out).is_ok() {
        return Err(format!("{out} exists; outputs are never overwritten"));
    }
    let fz = load_frozen(frozen)?;
    let l = load_dir(dir)?;
    let (table, uh) = load_table(unigram)?;
    let theta = fz.theta;
    let (mut r1, mut r1_first, mut r1_later, mut r1_shared, mut r1_unshared): (KN, KN, KN, KN, KN) = Default::default();
    let (mut r2, mut r2_first, mut r2_later, mut r2_shared, mut r2_unshared): (KN, KN, KN, KN, KN) = Default::default();
    let (mut lb_src, mut lb_tok, mut r3, mut real_silent) = (KN::default(), KN::default(), KN::default(), KN::default());
    let (mut sizes, mut other_value_in_set, mut other_value_gold_in_set, mut gold_in_set) = (Vec::new(), 0u64, 0u64, 0u64);
    let (mut r1_hit_in_question, mut name_not_once, mut name_not_once_q) = (0u64, Vec::new(), Vec::<Value>::new());
    for it in &l.items {
        if it.real && it.facts.len() < 2 {
            return Err(format!("row {}: a real item with fewer than two facts ({}), an asked-only extraction", it.id, it.facts.len()));
        }
        let ev = it.events(&table);
        let tr = it.t_read();
        let an = anchors_from(&ev, tr, theta, if fz.question_only { it.qstart } else { 0 });
        if !it.real {
            r3.add(an.is_empty());
            continue;
        }
        real_silent.add(an.is_empty());
        let a = it.asked.expect("checked at load");
        let end = it.name_end(a);
        let f = &it.facts[a];
        // check 3: the asked name's tokens occur exactly once in the passage, at the facts' span
        let name = &it.ids[f.name_pos..f.name_pos + f.name_len];
        let hits = find_seq(&it.ids[..it.qstart.min(it.ids.len())], name);
        if hits != [f.name_pos] {
            name_not_once.push(json!({"id": it.id, "passage_hits": hits, "name_pos": f.name_pos}));
        }
        if it.ids[f.value_step] != f.value_tok {
            return Err(format!("row {}: value token mismatch (ids[{}] = {}, value_tok {})", it.id, f.value_step, it.ids[f.value_step], f.value_tok));
        }
        let qseg = if it.qstart <= it.qm { &it.ids[it.qstart..=it.qm] } else { &it.ids[..0] };
        if find_seq(qseg, name).len() != 1 {
            name_not_once_q.push(json!(it.id));
        }
        let first = it.order.map_or(a == 0, |o| o == 0);
        let shared = it.facts.iter().enumerate().any(|(j, _)| j != a && it.ids[it.name_end(j)] == it.ids[end]);
        let c = candidates(&an, tr);
        let h1 = an.iter().any(|x| x.p == end);
        let h2 = c.binary_search(&f.value_step).is_ok();
        r1.add(h1);
        r2.add(h2);
        r1_hit_in_question += u64::from(an.iter().any(|x| x.p == end && x.t >= it.qstart));
        gold_in_set += u64::from(h2);
        if first { r1_first.add(h1); r2_first.add(h2); } else { r1_later.add(h1); r2_later.add(h2); }
        if shared { r1_shared.add(h1); r2_shared.add(h2); } else { r1_unshared.add(h1); r2_unshared.add(h2); }
        sizes.push(c.len() as u64);
        if it.facts.iter().enumerate().any(|(j, g)| j != a && c.binary_search(&g.value_step).is_ok()) {
            other_value_in_set += 1;
            other_value_gold_in_set += u64::from(h2);
        }
        let read = lookback_reads(&it.ids)[tr];
        lb_src.add(read.is_some_and(|r| r.source as usize == f.value_step));
        lb_tok.add(read.is_some_and(|r| r.token == f.value_tok));
    }
    sizes.sort_unstable();
    let median = if sizes.is_empty() { 0 } else { sizes[(sizes.len() - 1) / 2] };
    let mut inputs = l.hashes.clone();
    inputs[unigram] = json!(uh);
    inputs[frozen] = json!(fz.hash);
    let v = json!({"tool": "claude509-census", "subcommand": "rows", "inputs": inputs, "constants": constants(Some(theta)),
        "anchor_source": if fz.question_only { "question" } else { "all" },
        "frozen_sha256": fz.hash, "items": {"real": r1.1, "nosrc": r3.1, "rows_without_ids": l.rows_without_ids},
        "r1_anchor_recall": {"all": r1.v(), "hits_whose_anchor_t_ge_qstart": r1_hit_in_question, "hits": r1.0, "asked_first_written": r1_first.v(), "asked_later": r1_later.v(),
            "final_token_shared_with_other_actor": r1_shared.v(), "final_token_not_shared": r1_unshared.v()},
        "r2_value_coverage": {"all": r2.v(), "asked_first_written": r2_first.v(), "asked_later": r2_later.v(),
            "final_token_shared_with_other_actor": r2_shared.v(), "final_token_not_shared": r2_unshared.v(),
            "set_size_median_lower": median, "set_size_max": sizes.last().copied().unwrap_or(0),
            "items_with_another_actors_value_in_set": other_value_in_set,
            "items_with_another_actors_value_in_set_and_gold_in_set": other_value_gold_in_set, "items_with_gold_in_set": gold_in_set,
            "beside_lookback_at_T_source_is_value_step": lb_src.v(), "beside_lookback_at_T_token_is_value_tok": lb_tok.v()},
        "r3_silence": {"nosrc_no_anchor_at_T": r3.v(), "real_no_anchor_at_T": real_silent.v()},
        "check3": {"asked_name_not_found_exactly_once_in_passage_at_facts_span": name_not_once,
            "asked_name_not_exactly_once_in_question_segment": {"count": name_not_once_q.len(), "ids": name_not_once_q}}});
    write_json_new(out, &v)?;
    Ok(v)
}

// ---------------------------------------------------------------- diag (claude-510, TRAIN only)

/// `diag`: why real items miss R1 with no threshold (θ = 0), K = 4, anchors from the whole item
/// (the claude-509 definition), and the recall of variant Q at θ = 0. Fit set only.
pub fn diag(dir: &str, unigram: &str, out: &str) -> R<Value> {
    if fs::metadata(out).is_ok() {
        return Err(format!("{out} exists; outputs are never overwritten"));
    }
    let l = load_dir(dir)?;
    let (table, uh) = load_table(unigram)?;
    let (mut n, mut hit, mut hit_q) = (0u64, 0u64, 0u64);
    let (mut crowded_q, mut crowded_passage_only, mut no_event_name_in_q, mut no_event_name_absent) = (0u64, 0u64, 0u64, 0u64);
    let (mut miss_first, mut miss_later, mut miss_shared, mut q_event_count) = (0u64, 0u64, 0u64, 0u64);
    let mut examples = Vec::new();
    for it in l.items.iter().filter(|i| i.real) {
        n += 1;
        let ev = it.events(&table);
        let tr = it.t_read();
        let a = it.asked.expect("checked at load");
        let end = it.name_end(a);
        let f = &it.facts[a];
        hit_q += u64::from(anchor_hit(it, &anchors_from(&ev, tr, 0, it.qstart)));
        q_event_count += ev.iter().filter(|e| e.t >= it.qstart).count() as u64;
        if anchor_hit(it, &anchors(&ev, tr, 0)) {
            hit += 1;
            continue;
        }
        let in_q = ev.iter().any(|e| e.p == end && e.t >= it.qstart);
        let in_p = ev.iter().any(|e| e.p == end && e.t < it.qstart);
        let name = &it.ids[f.name_pos..f.name_pos + f.name_len];
        let qseg = if it.qstart <= it.qm { &it.ids[it.qstart..=it.qm] } else { &it.ids[..0] };
        let cat = if in_q {
            crowded_q += 1;
            "event_in_question_crowded_out"
        } else if in_p {
            crowded_passage_only += 1;
            "event_in_passage_only"
        } else if !find_seq(qseg, name).is_empty() {
            no_event_name_in_q += 1;
            "name_in_question_but_event_points_elsewhere"
        } else {
            no_event_name_absent += 1;
            "name_tokens_not_in_question"
        };
        if it.order.map_or(a == 0, |o| o == 0) { miss_first += 1 } else { miss_later += 1 }
        miss_shared += u64::from(it.facts.iter().enumerate().any(|(j, _)| j != a && it.ids[it.name_end(j)] == it.ids[end]));
        if examples.len() < 12 {
            examples.push(json!({"id": it.id, "category": cat, "name_pos": f.name_pos, "name_len": f.name_len, "qstart": it.qstart, "qm": it.qm,
                "events_t_len_p": ev.iter().map(|e| json!([e.t, e.len, e.p, e.surprisal >> SCALE_BITS])).collect::<Vec<_>>()}));
        }
    }
    let mut inputs = l.hashes.clone();
    inputs[unigram] = json!(uh);
    let v = json!({"tool": "claude509-census", "subcommand": "diag", "inputs": inputs, "real_items": n,
        "theta": 0, "K": K, "hits_all_sources": hit, "hits_variant_q_question_only": hit_q,
        "events_in_question_total": q_event_count,
        "misses": {"event_in_question_crowded_out": crowded_q, "event_in_passage_only": crowded_passage_only,
            "name_in_question_but_event_points_elsewhere": no_event_name_in_q, "name_tokens_not_in_question": no_event_name_absent,
            "asked_first_written": miss_first, "asked_later": miss_later, "final_token_shared_with_other_actor": miss_shared},
        "examples_first_12_misses": examples});
    write_json_new(out, &v)?;
    Ok(v)
}

// ---------------------------------------------------------------- told (R4)

fn spans(v: &Value, k: &str, n: usize, line: usize) -> R<Vec<(usize, usize)>> {
    let arr = v[k].as_array().ok_or_else(|| format!("conversation line {line}: no `{k}` array"))?;
    arr.iter()
        .map(|s| {
            let a = s.as_array().filter(|a| a.len() == 2).ok_or_else(|| format!("line {line}: `{k}` entry is not [start,end]"))?;
            let (st, en) = (a[0].as_u64(), a[1].as_u64());
            match (st, en) {
                (Some(st), Some(en)) if st <= en && en as usize <= n => Ok((st as usize, en as usize)),
                _ => Err(format!("line {line}: `{k}` entry {s} is not a range inside ids")),
            }
        })
        .collect()
}

pub fn told(conv: &str, unigram: &str, frozen: &str, out: &str) -> R<Value> {
    if fs::metadata(out).is_ok() {
        return Err(format!("{out} exists; outputs are never overwritten"));
    }
    let fz = load_frozen(frozen)?;
    if fz.question_only {
        return Err(format!("{frozen}: told supports only anchor_source all"));
    }
    let (table, uh) = load_table(unigram)?;
    let cb = read_file(conv)?;
    let text = std::str::from_utf8(&cb).map_err(|e| format!("{conv}: {e}"))?;
    let (mut convs, mut reply_tokens, mut eligible, mut by_lb, mut by_c, mut by_either, mut by_both, mut neither) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    for (ln, l) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let line = ln + 1;
        let v: Value = serde_json::from_str(l).map_err(|e| format!("{conv} line {line}: {e}"))?;
        let ids: Vec<u16> = v["ids"]
            .as_array()
            .ok_or_else(|| format!("{conv} line {line}: no `ids`"))?
            .iter()
            .map(|x| x.as_u64().filter(|&t| t <= u64::from(u16::MAX)).map(|t| t as u16))
            .collect::<Option<_>>()
            .ok_or_else(|| format!("{conv} line {line}: `ids` holds a non-u16 value"))?;
        check_vocab(&ids, &format!("{conv} line {line}"))?;
        let rs = spans(&v, "reply_spans", ids.len(), line)?;
        let us = spans(&v, "user_spans", ids.len(), line)?;
        convs += 1;
        let mut seg: Vec<Option<usize>> = vec![None; ids.len()];
        for (si, &(a, b)) in us.iter().chain(rs.iter()).enumerate() {
            seg[a..b].iter_mut().for_each(|x| *x = Some(si));
        }
        let ev: Vec<Event> = repeat_events_seg(&ids, &table, &seg).into_iter().filter(|e| e.surprisal >= fz.theta).collect();
        let reads = lookback_reads(&ids);
        for &(s, e) in &rs {
            for r in s..e {
                reply_tokens += 1;
                let tok = ids[r];
                let in_user = us.iter().any(|&(a, b)| b <= s && ids[a..b].contains(&tok));
                if !in_user || ids[s..r].contains(&tok) || r == 0 {
                    continue;
                }
                eligible += 1;
                let lb = reads[r - 1].is_some_and(|x| x.token == tok);
                let tr = r - 1;
                let c = candidates(&anchors(&ev, tr, fz.theta), tr);
                let cc = c.iter().any(|&q| ids[q] == tok);
                by_lb += u64::from(lb);
                by_c += u64::from(cc);
                by_either += u64::from(lb || cc);
                by_both += u64::from(lb && cc);
                neither += u64::from(!lb && !cc);
            }
        }
    }
    let v = json!({"tool": "claude509-census", "subcommand": "told", "inputs": {conv: sha256_hex(&cb), unigram: uh, frozen: fz.hash},
        "constants": constants(Some(fz.theta)), "conversations": convs, "reply_tokens": reply_tokens,
        "r4_told_tokens": {"eligible": eligible, "lookback": stat(by_lb, eligible), "candidate_set": stat(by_c, eligible),
            "either": stat(by_either, eligible), "both": stat(by_both, eligible), "neither": stat(neither, eligible)}});
    write_json_new(out, &v)?;
    Ok(v)
}

// ---------------------------------------------------------------- base (R5)

pub fn base(stream: &str, out: &str) -> R<Value> {
    if fs::metadata(out).is_ok() {
        return Err(format!("{out} exists; outputs are never overwritten"));
    }
    let b = read_file(stream)?;
    let ids = read_u16_stream(&b, stream)?;
    let reads = lookback_reads(&ids);
    let mut fires = [0u64; 3];
    let mut correct = [0u64; 3];
    let positions = ids.len().saturating_sub(1) as u64;
    for i in 0..ids.len().saturating_sub(1) {
        if let Some(r) = reads[i] {
            let o = usize::from(r.order) - 2;
            fires[o] += 1;
            correct[o] += u64::from(r.token == ids[i + 1]);
        }
    }
    let per: Vec<Value> = (0..3)
        .map(|o| json!({"order": o + 2, "fires": stat(fires[o], positions), "token_equals_next": stat(correct[o], fires[o])}))
        .collect();
    let v = json!({"tool": "claude509-census", "subcommand": "base", "inputs": {stream: sha256_hex(&b)},
        "constants": constants(None), "positions_with_a_next_token": positions, "r5_lookback_by_order": per});
    write_json_new(out, &v)?;
    Ok(v)
}

// ---------------------------------------------------------------- decide

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Clears,
    Fails,
    Partial,
}

fn kn_of(v: &Value, row: &str, path: &str) -> R<(u64, u64)> {
    let s = &v[row]["all"];
    let s = if s.is_null() { &v[row]["nosrc_no_anchor_at_T"] } else { s };
    match (s["k"].as_u64(), s["n"].as_u64()) {
        (Some(k), Some(n)) if k <= n => Ok((k, n)),
        _ => Err(format!("{path}: no k/n for {row}")),
    }
}

/// Decision rule of the ORDER on the two `rows` outputs; returns the verdict and one line per set.
pub fn decide_values(sets: &[(&str, &Value)]) -> R<(Verdict, Vec<String>)> {
    let fz: Vec<&str> = sets.iter().map(|(_, v)| v["frozen_sha256"].as_str().unwrap_or("")).collect();
    if fz.iter().any(|h| h.is_empty() || *h != fz[0]) {
        return Err("the two rows outputs were not counted with the same frozen.json".into());
    }
    let (mut all_clear, mut any_fail, mut lines) = (true, false, Vec::new());
    for (path, v) in sets {
        if v["subcommand"] != "rows" {
            return Err(format!("{path}: not a `rows` output"));
        }
        let (k1, n1) = kn_of(v, "r1_anchor_recall", path)?;
        let (k2, n2) = kn_of(v, "r2_value_coverage", path)?;
        let (k3, n3) = kn_of(v, "r3_silence", path)?;
        let (l1, l2, l3) = (wilson_lb_ppm(k1, n1), wilson_lb_ppm(k2, n2), wilson_lb_ppm(k3, n3));
        let clear = n1 > 0 && n2 > 0 && n3 > 0 && l1 >= 950_000 && l2 >= 900_000 && l3 >= 950_000;
        let fail = n1 == 0 || n2 == 0 || k1 * 100 < 90 * n1 || k2 * 100 < 70 * n2;
        all_clear &= clear;
        any_fail |= fail;
        lines.push(format!(
            "{path}: R1 {k1}/{n1} lb {l1} ppm, R2 {k2}/{n2} lb {l2} ppm, R3 {k3}/{n3} lb {l3} ppm; clears={clear} fails={fail}"
        ));
    }
    let verdict = if any_fail {
        Verdict::Fails
    } else if all_clear {
        Verdict::Clears
    } else {
        Verdict::Partial
    };
    Ok((verdict, lines))
}

pub fn decide(val: &str, a3j: &str) -> R<(Verdict, Vec<String>)> {
    let mut vs = Vec::new();
    for p in [val, a3j] {
        let b = read_file(p)?;
        vs.push(serde_json::from_slice::<Value>(&b).map_err(|e| format!("{p}: {e}"))?);
    }
    decide_values(&[(val, &vs[0]), (a3j, &vs[1])])
}

#[cfg(test)]
mod tests;
