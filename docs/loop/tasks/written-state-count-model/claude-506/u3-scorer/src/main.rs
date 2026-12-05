//! claude-500 Q0 [claude]: Butterfly V4 masses through the D87 instrument on DEV-tune.
//!
//! Subcommands (see `../PROTOCOL.md`):
//! - `disjoint`: record-hash and 64-token-window overlap of DEV-tune with training streams.
//! - `kn`: KN tables of a TRAIN stream at highest order N (CPU host oracle, in pieces), the
//!   Q48 masses of every non-BOS DEV-tune target, and the P0 tally (gate (c) and controls).
//! - `scale`: the integer score-scale grid of a V4 model on a TRAIN-only slice.
//! - `v4`: the Q48 masses of a V4 model (all 64 coarse and 64 x 64 fine scores through
//!   `scores_64_to_q24_probs`), floor and concentration counts, and the gate (b) checks.
//! - `tally`: the P0 tally of a masses tape with a complete-record block bootstrap.
//!
//! Integer only. No softmax, exponential, float or matrix product.

use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{Read, Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use uor_r4_discrete::kn_filter::KnQuery;
use uor_r4_discrete::kn_score::KnTables;
use uor_r4_discrete::ngram_count::{
    check_tokens, ngram_admitted, partition_from_triples, partition_offset, read_uort_tokens,
    NgramAssembler, NgramContext, NgramOrderDigest, NgramPartition, NgramTriple, PrimeRouteKey,
    NGRAM_BOS,
};
use uor_r4_discrete::ngram_count_oracle::oracle_partition;
use uor_r4_integer::lawful_likelihood::{bits_q12, LOG2_SCALE};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
use uor_r4_native_vector::{
    clamp_act, scores_64_to_q24_probs, LossKind, HIER_COARSE, HIER_FINE, HIER_VOCAB, Q15_ONE,
};

type R<T> = Result<T, String>;

fn er<E: std::fmt::Debug>(e: E) -> String {
    format!("{e:?}")
}

const EOS: u16 = 1;
const CLASS_NOVEL: u8 = 1;
const CLASS_BOS: u8 = 3;
const Q48_ONE: u128 = 1 << 48;

/// R* on DEV-tune (claude-422 run1 sweep-10.json), the published constants.
const RSTAR_ALL_BPB_MICRO: u128 = 1_432_318;
const RSTAR_NOVEL_BPB_MICRO: u128 = 1_747_150;

/// Gate (c): claude-422's DEV-tune sweeps at N = 1 and N = 2 (masses sha256, all bpb, novel bpb).
const PUBLISHED: [(u32, &str, u128, u128); 2] = [
    (1, "acd374cb327eb14ec288b4cff3a83c3bb71ed622fefa73dd46f2911272347c45", 2_757_974, 2_859_024),
    (2, "4593dd9308e61c981bfe6c8181440558b29dae462ebf371874c8d56d7b6d0917", 2_004_736, 2_194_312),
];

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn masses_bytes(masses: &[u64]) -> Vec<u8> {
    masses.iter().flat_map(|m| m.to_le_bytes()).collect()
}

struct Args(HashMap<String, Vec<String>>);

impl Args {
    fn parse(argv: &[String]) -> R<Self> {
        let mut m: HashMap<String, Vec<String>> = HashMap::new();
        let mut i = 0;
        while i < argv.len() {
            let k = argv[i]
                .strip_prefix("--")
                .ok_or_else(|| format!("expected --flag, got {}", argv[i]))?;
            let v = argv.get(i + 1).ok_or_else(|| format!("--{k} needs a value"))?;
            m.entry(k.to_string()).or_default().push(v.clone());
            i += 2;
        }
        Ok(Self(m))
    }
    fn get(&self, k: &str) -> R<&str> {
        self.0
            .get(k)
            .and_then(|v| v.last())
            .map(String::as_str)
            .ok_or_else(|| format!("missing --{k}"))
    }
    fn opt(&self, k: &str) -> Option<&str> {
        self.0.get(k).and_then(|v| v.last()).map(String::as_str)
    }
    fn all(&self, k: &str) -> Vec<String> {
        self.0.get(k).cloned().unwrap_or_default()
    }
    fn num<T: std::str::FromStr>(&self, k: &str, default: T) -> R<T> {
        match self.opt(k) {
            None => Ok(default),
            Some(v) => v.parse().map_err(|_| format!("--{k}: bad number {v}")),
        }
    }
}

fn read_file(path: &str) -> R<Vec<u8>> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn read_tokens(path: &str) -> R<(Vec<u16>, String)> {
    let bytes = read_file(path)?;
    let sha = sha256_hex(&bytes);
    Ok((read_uort_tokens(&bytes).map_err(er)?, sha))
}

fn write_json(path: &str, v: &serde_json::Value) -> R<()> {
    let s = serde_json::to_string_pretty(v).map_err(er)?;
    std::fs::write(path, s + "\n").map_err(|e| format!("{path}: {e}"))
}

/// Record starts: every BOS position. A stream must start with BOS.
fn record_starts(tokens: &[u16]) -> R<Vec<usize>> {
    if tokens.first() != Some(&NGRAM_BOS) {
        return Err("stream does not start with BOS".into());
    }
    Ok((0..tokens.len()).filter(|&j| tokens[j] == NGRAM_BOS).collect())
}

fn record_ranges(tokens: &[u16]) -> R<Vec<(usize, usize)>> {
    let starts = record_starts(tokens)?;
    Ok(starts
        .iter()
        .enumerate()
        .map(|(i, &s)| (s, starts.get(i + 1).copied().unwrap_or(tokens.len())))
        .collect())
}

/// A record's interior: after BOS, without a final EOS.
fn interior(rec: &[u16]) -> &[u16] {
    let body = &rec[1..];
    match body.last() {
        Some(&EOS) => &body[..body.len() - 1],
        _ => body,
    }
}

// ---------------------------------------------------------------------------------------------
// disjoint
// ---------------------------------------------------------------------------------------------

const WIN: usize = 64;
const RH_BASE: u64 = 0x100000001b3;

fn win_hash(w: &[u16]) -> u64 {
    w.iter()
        .fold(0u64, |h, &t| h.wrapping_mul(RH_BASE).wrapping_add(u64::from(t) + 1))
}

fn cmd_disjoint(a: &Args) -> R<()> {
    let (dev, dev_sha) = read_tokens(a.get("dev")?)?;
    let dev_recs = record_ranges(&dev)?;
    let mut rec_hash: HashMap<[u8; 32], usize> = HashMap::new();
    // window id -> (record, start in dev stream)
    let mut windows: Vec<(usize, usize)> = Vec::new();
    let mut by_hash: HashMap<u64, Vec<usize>> = HashMap::new();
    let mut rec_windows = vec![0usize; dev_recs.len()];
    for (r, &(s, e)) in dev_recs.iter().enumerate() {
        let it = interior(&dev[s..e]);
        let bytes: Vec<u8> = it.iter().flat_map(|t| t.to_le_bytes()).collect();
        rec_hash.insert(Sha256::digest(&bytes).into(), r);
        let base = s + 1;
        for w in 0..it.len() / WIN {
            let at = base + w * WIN;
            by_hash.entry(win_hash(&dev[at..at + WIN])).or_default().push(windows.len());
            windows.push((r, at));
            rec_windows[r] += 1;
        }
    }
    let mut pow = 1u64;
    for _ in 0..WIN - 1 {
        pow = pow.wrapping_mul(RH_BASE);
    }
    let mut streams = Vec::new();
    // Per DEV-tune record, per stream (bit i for the i-th --train): any window found.
    let mut mask = vec![0u8; dev_recs.len()];
    for (si, spec) in a.all("train").into_iter().enumerate() {
        let (name, path) = spec.split_once('=').ok_or("--train NAME=PATH")?;
        let (train, train_sha) = read_tokens(path)?;
        let recs = record_ranges(&train)?;
        let mut exact = 0u64;
        let mut exact_records = BTreeSet::new();
        for &(s, e) in &recs {
            let it = interior(&train[s..e]);
            let bytes: Vec<u8> = it.iter().flat_map(|t| t.to_le_bytes()).collect();
            let h: [u8; 32] = Sha256::digest(&bytes).into();
            if let Some(&r) = rec_hash.get(&h) {
                exact += 1;
                exact_records.insert(r);
            }
        }
        let mut found = vec![false; windows.len()];
        let mut hits_unverified = 0u64;
        if train.len() >= WIN {
            let mut h = win_hash(&train[..WIN]);
            for i in 0..=train.len() - WIN {
                if i > 0 {
                    let out = u64::from(train[i - 1]) + 1;
                    let inn = u64::from(train[i + WIN - 1]) + 1;
                    h = h
                        .wrapping_sub(out.wrapping_mul(pow))
                        .wrapping_mul(RH_BASE)
                        .wrapping_add(inn);
                }
                if let Some(ids) = by_hash.get(&h) {
                    for &id in ids {
                        let at = windows[id].1;
                        if dev[at..at + WIN] == train[i..i + WIN] {
                            found[id] = true;
                        } else {
                            hits_unverified += 1;
                        }
                    }
                }
            }
        }
        let mut rec_found = vec![0usize; dev_recs.len()];
        for (id, &f) in found.iter().enumerate() {
            if f {
                rec_found[windows[id].0] += 1;
            }
        }
        for r in 0..dev_recs.len() {
            if rec_found[r] > 0 {
                mask[r] |= 1 << si;
            }
        }
        let windows_found = found.iter().filter(|&&f| f).count();
        let any = rec_found.iter().filter(|&&c| c > 0).count();
        let half = (0..dev_recs.len())
            .filter(|&r| rec_windows[r] > 0 && 2 * rec_found[r] >= rec_windows[r])
            .count();
        let excluded = exact > 0 || half > 0;
        eprintln!(
            "{name}: records {} exact {exact} windows found {windows_found}/{} records any {any} half {half}",
            recs.len(),
            windows.len()
        );
        streams.push(serde_json::json!({
            "name": name, "path": path, "sha256": train_sha, "tokens": train.len(),
            "records": recs.len(), "exact_record_matches": exact,
            "dev_records_exactly_matched": exact_records.len(),
            "windows_found": windows_found, "windows_total": windows.len(),
            "dev_records_with_any_window_found": any,
            "dev_records_with_half_or_more_windows_found": half,
            "hash_hits_failing_verification": hits_unverified,
            "excludes_models_trained_on_it": excluded,
        }));
    }
    let mask_path = a.get("out-mask")?;
    std::fs::write(mask_path, &mask).map_err(|e| format!("{mask_path}: {e}"))?;
    write_json(
        a.get("out")?,
        &serde_json::json!({
            "unit": "claude-500", "lab": "claude", "check": "disjointness",
            "record_mask": {"path": mask_path, "sha256": sha256_hex(&mask), "bit_i": "stream i (order of --train) holds a window of the record"},
            "dev": {"sha256": dev_sha, "records": dev_recs.len(), "windows": windows.len(), "window_tokens": WIN},
            "streams": streams,
        }),
    )
}

// ---------------------------------------------------------------------------------------------
// tally (P0 scorer, copied from docs/labs/kn-reference/instrument/src/main.rs) and bootstrap
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Default, Clone, Copy)]
struct Tally {
    targets: u64,
    bits_q12: u128,
    bytes: u64,
}

impl Tally {
    fn add(&mut self, bits: u64, bytes: u8) {
        self.targets += 1;
        self.bits_q12 += u128::from(bits);
        self.bytes += u64::from(bytes);
    }
    fn bpb_micro(&self) -> Option<u128> {
        let denominator = u128::from(LOG2_SCALE) * u128::from(self.bytes);
        (denominator > 0).then(|| self.bits_q12 * 1_000_000 / denominator)
    }
    fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "targets": self.targets,
            "bits_q12": self.bits_q12.to_string(),
            "bytes": self.bytes,
            "bpb_micro": self.bpb_micro().map(|v| v.to_string()),
        })
    }
}

/// Per record: (all, novel) tallies, in record order, plus the stream totals.
fn tally_records(
    query: &[u16],
    masses: &[u64],
    id_bytes: &[u8],
    classes: &[u8],
) -> R<(Tally, Tally, Vec<(Tally, Tally)>)> {
    if classes.len() != query.len() {
        return Err(format!("classes {} vs query {}", classes.len(), query.len()));
    }
    let mut all = Tally::default();
    let mut novel = Tally::default();
    let mut per: Vec<(Tally, Tally)> = Vec::new();
    let mut next = masses.iter();
    for (j, (&token, &class)) in query.iter().zip(classes).enumerate() {
        if class > CLASS_BOS {
            return Err(format!("position {j}: class {class}"));
        }
        if (token == NGRAM_BOS) != (class == CLASS_BOS) {
            return Err(format!("position {j}: token {token} class {class}"));
        }
        if token == NGRAM_BOS {
            per.push((Tally::default(), Tally::default()));
            continue;
        }
        let mass = *next.next().ok_or_else(|| format!("no mass for target {j}"))?;
        let bits = bits_q12(mass).map_err(|e| format!("target {j}: {e:?}"))?;
        let bytes = id_bytes[usize::from(token)];
        let rec = per.last_mut().ok_or("target before the first BOS")?;
        all.add(bits, bytes);
        rec.0.add(bits, bytes);
        if class == CLASS_NOVEL {
            novel.add(bits, bytes);
            rec.1.add(bits, bytes);
        }
    }
    if next.next().is_some() {
        return Err("more masses than scored targets".into());
    }
    Ok((all, novel, per))
}

/// SplitMix64 step, as `docs/labs/kn-reference/instrument/src/pick_arms.rs`.
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

const RESAMPLES: usize = 1000;
const SEED: u64 = 4390;

/// Complete-record block bootstrap of micro-BPB: 1,000 resamples of all records with
/// replacement, splitmix64 from seed 4390; the 25th and 975th sorted values.
fn band(per: &[(u128, u64)]) -> [u128; 2] {
    let n = per.len() as u64;
    let mut state = SEED;
    let mut v: Vec<u128> = Vec::with_capacity(RESAMPLES);
    for _ in 0..RESAMPLES {
        let (mut bits, mut bytes) = (0u128, 0u128);
        for _ in 0..per.len() {
            let (b, y) = per[(splitmix64(&mut state) % n) as usize];
            bits += b;
            bytes += u128::from(y);
        }
        v.push(if bytes == 0 { 0 } else { bits * 1_000_000 / (u128::from(LOG2_SCALE) * bytes) });
    }
    v.sort_unstable();
    let k = RESAMPLES / 40;
    [v[k - 1], v[RESAMPLES - k - 1]]
}

/// Paired band of (this - other) micro-BPB over the same resampled records.
fn paired_band(x: &[(u128, u64)], y: &[(u128, u64)]) -> [i128; 2] {
    let n = x.len() as u64;
    let mut state = SEED;
    let mut v: Vec<i128> = Vec::with_capacity(RESAMPLES);
    for _ in 0..RESAMPLES {
        let (mut bx, mut by, mut bytes) = (0i128, 0i128, 0i128);
        for _ in 0..x.len() {
            let i = (splitmix64(&mut state) % n) as usize;
            bx += x[i].0 as i128;
            by += y[i].0 as i128;
            bytes += i128::from(x[i].1);
        }
        v.push(if bytes == 0 { 0 } else { (bx - by) * 1_000_000 / (i128::from(LOG2_SCALE) * bytes) });
    }
    v.sort_unstable();
    let k = RESAMPLES / 40;
    [v[k - 1], v[RESAMPLES - k - 1]]
}

fn ppm(x: u128, y: u128) -> String {
    (x * 1_000_000 / y).to_string()
}

fn cmd_tally(a: &Args) -> R<()> {
    let (query, query_sha) = read_tokens(a.get("dev")?)?;
    let classes = read_file(a.get("classes")?)?;
    let id_bytes = read_file(a.get("id-bytes")?)?;
    if id_bytes.len() != 4096 {
        return Err("id-bytes must hold 4096 entries".into());
    }
    let load = |p: &str| -> R<(Vec<u64>, String, u64)> {
        let b = read_file(p)?;
        if b.len() % 8 != 0 {
            return Err(format!("{p}: not a u64 tape"));
        }
        let m = b.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        Ok((m, sha256_hex(&b), b.len() as u64))
    };
    let (masses, msha, mlen) = load(a.get("masses")?)?;
    let (all, novel, per) = tally_records(&query, &masses, &id_bytes, &classes)?;
    let pa: Vec<(u128, u64)> = per.iter().map(|(x, _)| (x.bits_q12, x.bytes)).collect();
    let pn: Vec<(u128, u64)> = per.iter().map(|(_, y)| (y.bits_q12, y.bytes)).collect();
    let ba = band(&pa);
    let bn = band(&pn);
    let mut paired = Vec::new();
    for spec in a.all("paired") {
        let (name, path) = spec.split_once('=').ok_or("--paired NAME=PATH")?;
        let (m2, sha2, _) = load(path)?;
        let (all2, novel2, per2) = tally_records(&query, &m2, &id_bytes, &classes)?;
        let qa: Vec<(u128, u64)> = per2.iter().map(|(x, _)| (x.bits_q12, x.bytes)).collect();
        let qn: Vec<(u128, u64)> = per2.iter().map(|(_, y)| (y.bits_q12, y.bytes)).collect();
        paired.push(serde_json::json!({
            "other": name, "other_masses_sha256": sha2,
            "other_all": all2.json(), "other_novel": novel2.json(),
            "diff_all_micro_bpb_band": paired_band(&pa, &qa).map(|v| v.to_string()),
            "diff_novel_micro_bpb_band": paired_band(&pn, &qn).map(|v| v.to_string()),
        }));
    }
    // Sensitivity (PROTOCOL amendment 1): only the records no training stream holds a window of.
    let clean = match a.opt("mask") {
        None => serde_json::Value::Null,
        Some(p) => {
            let mask = read_file(p)?;
            if mask.len() != per.len() {
                return Err("mask length differs from the record count".into());
            }
            let keep: Vec<usize> = (0..per.len()).filter(|&r| mask[r] == 0).collect();
            let ca: Vec<(u128, u64)> = keep.iter().map(|&r| pa[r]).collect();
            let cn: Vec<(u128, u64)> = keep.iter().map(|&r| pn[r]).collect();
            let sum = |v: &[(u128, u64)]| {
                let (b, y) = v.iter().fold((0u128, 0u128), |(b, y), &(x, z)| (b + x, y + u128::from(z)));
                (b * 1_000_000 / (u128::from(LOG2_SCALE) * y.max(1))).to_string()
            };
            serde_json::json!({"mask_sha256": sha256_hex(&mask), "records": keep.len(),
                "all_bpb_micro": sum(&ca), "all_band_micro_bpb": band(&ca).map(|v| v.to_string()),
                "novel_bpb_micro": sum(&cn), "novel_band_micro_bpb": band(&cn).map(|v| v.to_string())})
        }
    };
    let a_bpb = all.bpb_micro().ok_or("no bytes")?;
    let n_bpb = novel.bpb_micro().ok_or("no novel bytes")?;
    let v = serde_json::json!({
        "unit": "claude-500", "lab": "claude", "name": a.get("name")?,
        "query_sha256": query_sha, "masses_sha256": msha, "masses_bytes": mlen,
        "all": all.json(), "novel": novel.json(),
        "all_band_micro_bpb": ba.map(|v| v.to_string()),
        "novel_band_micro_bpb": bn.map(|v| v.to_string()),
        "bootstrap": {"unit": "complete record", "records": per.len(), "resamples": RESAMPLES,
                      "rng": "splitmix64", "seed": SEED, "kept": "25th and 975th sorted"},
        "ratio_to_rstar_ppm": {"all": ppm(a_bpb, RSTAR_ALL_BPB_MICRO), "novel": ppm(n_bpb, RSTAR_NOVEL_BPB_MICRO),
            "all_band": ba.map(|v| ppm(v, RSTAR_ALL_BPB_MICRO)), "novel_band": bn.map(|v| ppm(v, RSTAR_NOVEL_BPB_MICRO)),
            "rstar_all_bpb_micro": RSTAR_ALL_BPB_MICRO.to_string(), "rstar_novel_bpb_micro": RSTAR_NOVEL_BPB_MICRO.to_string()},
        "paired": paired,
        "records_without_found_windows": clean,
    });
    eprintln!(
        "{}: all {a_bpb} [{} {}] novel {n_bpb} [{} {}]",
        a.get("name")?, ba[0], ba[1], bn[0], bn[1]
    );
    write_json(a.get("out")?, &v)
}

// ---------------------------------------------------------------------------------------------
// kn: the host oracle's counts in pieces (PROTOCOL clarification 2)
// ---------------------------------------------------------------------------------------------

/// `oracle_adjusted` (crates/uor-r4-discrete/src/ngram_count_oracle.rs) restricted to the
/// grams whose partition digit lies in lo..hi.
fn adjusted_piece(tokens: &[u16], order: u32, highest: u32, lo: u32, hi: u32) -> R<NgramPartition> {
    let raw = oracle_partition(tokens, order, lo, hi).map_err(er)?;
    let k = order as usize;
    let offset = partition_offset(order);
    let mut left: BTreeMap<(u128, u16), BTreeSet<u16>> = BTreeMap::new();
    if order < highest {
        for j in k + 1..tokens.len() {
            let digit = u32::from(tokens[j - offset]);
            if digit < lo || digit >= hi {
                continue;
            }
            if ngram_admitted(tokens, j, k) && ngram_admitted(tokens, j, k + 1) {
                let key = PrimeRouteKey::from_context(&tokens[j - k..j]).map_err(er)?.word();
                left.entry((key, tokens[j])).or_default().insert(tokens[j - k - 1]);
            }
        }
    }
    let mut triples = Vec::with_capacity(raw.triples.len());
    for triple in &raw.triples {
        let NgramTriple { key, next, count } = *triple;
        let document_start =
            PrimeRouteKey::from_word(key).map_err(er)?.context().first() == Some(&NGRAM_BOS);
        let adjusted = if order == highest || document_start {
            count
        } else {
            left.get(&(key, next)).map_or(0, |set| set.len() as u32)
        };
        if adjusted == 0 {
            return Err(format!("order-{order} gram with adjusted count 0"));
        }
        triples.push(NgramTriple { key, next, count: adjusted });
    }
    Ok(partition_from_triples(triples))
}

fn cmd_kn(a: &Args) -> R<()> {
    let started = std::time::Instant::now();
    let highest: u32 = a.num("highest", 2)?;
    let pieces: u32 = a.num("pieces", 64)?;
    let threads: usize = a.num("threads", 4)?;
    let (train, train_sha) = read_tokens(a.get("train")?)?;
    check_tokens(&train).map_err(er)?;
    let (query, query_sha) = read_tokens(a.get("dev")?)?;
    let classes = read_file(a.get("classes")?)?;
    let id_bytes = read_file(a.get("id-bytes")?)?;
    eprintln!("read train {} query {} in {} s", train.len(), query.len(), started.elapsed().as_secs());
    let wanted = KnQuery::from_stream(&query, highest).map_err(er)?;
    let mut orders: Vec<(NgramOrderDigest, Vec<NgramTriple>, Vec<NgramContext>)> = Vec::new();
    let mut order_json = Vec::new();
    for k in 0..=highest {
        let mut assembler = NgramAssembler::new_adjusted(k, false).map_err(er)?;
        let mut filter = wanted.filter(k).map_err(er)?;
        let ranges: Vec<(u32, u32)> = if k == 0 {
            vec![(0, 4096)]
        } else {
            let step = 4096 / pieces;
            (0..pieces).map(|p| (p * step, if p + 1 == pieces { 4096 } else { (p + 1) * step })).collect()
        };
        for batch in ranges.chunks(threads.max(1)) {
            let results: Vec<R<NgramPartition>> = std::thread::scope(|s| {
                let hs: Vec<_> = batch
                    .iter()
                    .map(|&(lo, hi)| {
                        let t = &train;
                        s.spawn(move || adjusted_piece(t, k, highest, lo, hi))
                    })
                    .collect();
                hs.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("piece panicked".into()))).collect()
            });
            for p in results {
                let p = p?;
                filter.keep(&p).map_err(er)?;
                assembler.push_owned(p).map_err(er)?;
            }
        }
        let (digest, _, _) = assembler.finish();
        let (triples, contexts) = filter.finish();
        eprintln!(
            "order {k}: grams {} contexts {}, kept triples {} contexts {}, {} s",
            digest.grams,
            digest.contexts,
            triples.len(),
            contexts.len(),
            started.elapsed().as_secs()
        );
        order_json.push(serde_json::json!({
            "order": digest.order, "targets": digest.targets, "grams": digest.grams,
            "contexts": digest.contexts, "count_of_counts": digest.count_of_counts,
            "triple_sha256": digest.triple_sha256, "context_sha256": digest.context_sha256,
            "pieces": ranges.len(), "kept_triples": triples.len(), "kept_contexts": contexts.len(),
        }));
        orders.push((digest, triples, contexts));
    }
    let tables = KnTables::new(highest, orders).map_err(er)?;
    let masses = tables.scored_masses(&query).map_err(er)?;
    let mb = masses_bytes(&masses);
    let msha = sha256_hex(&mb);
    let out_masses = a.get("out-masses")?;
    std::fs::write(out_masses, &mb).map_err(|e| format!("{out_masses}: {e}"))?;
    let (all, novel, _) = tally_records(&query, &masses, &id_bytes, &classes)?;
    let check = PUBLISHED.iter().find(|p| p.0 == highest).map(|&(_, sha, ab, nb)| {
        let ok = msha == sha && all.bpb_micro() == Some(ab) && novel.bpb_micro() == Some(nb);
        serde_json::json!({"published_masses_sha256": sha, "published_all_bpb_micro": ab.to_string(),
            "published_novel_bpb_micro": nb.to_string(), "reproduced_bit_exact": ok})
    });
    eprintln!(
        "N={highest}: masses {msha} all {:?} novel {:?} check {:?}",
        all.bpb_micro(),
        novel.bpb_micro(),
        check.as_ref().map(|c| c["reproduced_bit_exact"].clone())
    );
    write_json(
        a.get("out")?,
        &serde_json::json!({
            "unit": "claude-500", "lab": "claude", "kn_highest": highest,
            "train_sha256": train_sha, "train_tokens": train.len(), "query_sha256": query_sha,
            "orders": order_json, "masses_sha256": msha, "masses_bytes": mb.len(),
            "all": all.json(), "novel": novel.json(), "gate_c": check,
            "seconds": started.elapsed().as_secs(),
        }),
    )
}

// ---------------------------------------------------------------------------------------------
// V4 masses
// ---------------------------------------------------------------------------------------------

/// The served head dot (`ButterflyV4Model::head_dot_q15`), byte for byte; the integer sum is
/// exact, so its order does not change the value.
#[inline(always)]
fn head_dot(h: &[i32], row: &[i16], shift: u32) -> i32 {
    let mut acc = 0i64;
    for (&hv, &wv) in h.iter().zip(row) {
        acc += i64::from(hv) * i64::from(wv);
    }
    let half = 1i64 << (shift - 1);
    clamp_act(((acc + half) >> shift) as i32)
}

#[inline(always)]
fn scale(s: i32, sh: i32) -> i32 {
    let v = if sh >= 0 { i64::from(s) << sh } else { i64::from(s) >> (-sh) };
    v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// The Hui-Belkin posterior numerator of `scores_64_to_q24_probs` before its `+ 4` floor.
#[inline(always)]
fn hb_num(s: i32, k: u64) -> u64 {
    let z = s.clamp(0, Q15_ONE - 32) as u64;
    let denom = k * (Q15_ONE as u64) - (k - 1) * z;
    (z * (Q15_ONE as u64)) / denom
}

struct Head<'a> {
    model: &'a ButterflyV4Model,
    prep: &'a ButterflyV4Prepared,
    shift: u32,
    hb_k: u64,
    admissible: Vec<bool>,
}

#[derive(Default, Clone)]
struct KStats {
    bits: u128,
    targets: u64,
    floor: u64,
    coarse_zero: u64,
    fine_zero: u64,
    both_zero: u64,
    mass_one: u64,
    top1_sum: u128,
    target_is_top1: u64,
    unit_bad: u64,
    mass_bad: u64,
}

impl KStats {
    fn merge(&mut self, o: &KStats) {
        self.bits += o.bits;
        self.targets += o.targets;
        self.floor += o.floor;
        self.coarse_zero += o.coarse_zero;
        self.fine_zero += o.fine_zero;
        self.both_zero += o.both_zero;
        self.mass_one += o.mass_one;
        self.top1_sum += o.top1_sum;
        self.target_is_top1 += o.target_is_top1;
        self.unit_bad += o.unit_bad;
        self.mass_bad += o.mass_bad;
    }
    fn json(&self) -> serde_json::Value {
        let t = u128::from(self.targets.max(1));
        serde_json::json!({
            "targets": self.targets, "bits_q12": self.bits.to_string(),
            "floor_targets": self.floor, "floor_per_mille_x1000": (u128::from(self.floor) * 1_000_000 / t).to_string(),
            "coarse_numerator_zero": self.coarse_zero, "fine_numerator_zero": self.fine_zero,
            "both_numerators_zero": self.both_zero, "mass_exactly_one": self.mass_one,
            "mean_top1_mass_ppm": (self.top1_sum * 1_000_000 / (Q48_ONE * t)).to_string(),
            "target_is_top1": self.target_is_top1,
            "positions_not_summing_to_2pow48": self.unit_bad,
            "masses_outside_1_to_2pow48": self.mass_bad,
        })
    }
}

#[derive(Default, Clone)]
struct GStats {
    positions: u64,
    strict_ok: u64,
    ties: u64,
    disagree: u64,
    joint_ok: u64,
    parity_ok: u64,
    parity_bad: u64,
}

impl GStats {
    fn merge(&mut self, o: &GStats) {
        self.positions += o.positions;
        self.strict_ok += o.strict_ok;
        self.ties += o.ties;
        self.disagree += o.disagree;
        self.joint_ok += o.joint_ok;
        self.parity_ok += o.parity_ok;
        self.parity_bad += o.parity_bad;
    }
}

struct RecOut {
    stats: Vec<KStats>,
    gate: GStats,
    masses: Vec<u64>,
}

/// Scores one record `[BOS, t1, .., tn]` from a fresh session: every target t1..tn, for every
/// shift in `ks`. Masses are kept for `ks[0]`.
fn score_record(h: &Head, rec: &[u16], ks: &[i32], gate: bool) -> R<RecOut> {
    let dim = h.model.cfg.dim;
    let mut sess = h.prep.new_session();
    let mut out = RecOut { stats: vec![KStats::default(); ks.len()], gate: GStats::default(), masses: Vec::with_capacity(rec.len()) };
    let mut c_raw = [0i32; HIER_COARSE];
    let mut f_raw = vec![[0i32; HIER_FINE]; HIER_COARSE];
    for i in 0..rec.len() - 1 {
        let served = h.prep.step_greedy(rec[i], &mut sess).map_err(er)?;
        let target = rec[i + 1];
        let hc = sess.last_hidden_coarse_q15();
        let hf = sess.last_hidden_fine_q15();
        let votes = h.prep.last_copy_votes(&sess);
        for c in 0..HIER_COARSE {
            let s = head_dot(hc, &h.model.coarse_centroids[c * dim..(c + 1) * dim], h.shift);
            c_raw[c] = match &votes { Some(v) => v.mix_coarse(s, c), None => s };
        }
        for c in 0..HIER_COARSE {
            let fc = votes.as_ref().map(|v| v.fine(c));
            for f in 0..HIER_FINE {
                let slot = c * HIER_FINE + f;
                let s = head_dot(hf, &h.model.readout_emb[slot * dim..(slot + 1) * dim], h.shift);
                f_raw[c][f] = match (&votes, &fc) { (Some(v), Some(fc)) => v.mix_fine(s, fc, f), _ => s };
            }
        }
        let tslot = usize::from(h.model.vocab_perm[usize::from(target)]);
        let (tc, tf) = (tslot / HIER_FINE, tslot % HIER_FINE);
        for (ki, &sh) in ks.iter().enumerate() {
            let mut cs = [0i32; HIER_COARSE];
            for c in 0..HIER_COARSE {
                cs[c] = scale(c_raw[c], sh);
            }
            let p_c = scores_64_to_q24_probs(&cs, h.model.cfg.loss_kind);
            let mut unit_ok = p_c.iter().map(|&p| u64::from(p)).sum::<u64>() == 1 << 24;
            let mut p_f = [[0u32; HIER_FINE]; HIER_COARSE];
            let mut fs_all = [[0i32; HIER_FINE]; HIER_COARSE];
            for c in 0..HIER_COARSE {
                for f in 0..HIER_FINE {
                    fs_all[c][f] = scale(f_raw[c][f], sh);
                }
                p_f[c] = scores_64_to_q24_probs(&fs_all[c], h.model.cfg.loss_kind);
                unit_ok &= p_f[c].iter().map(|&p| u64::from(p)).sum::<u64>() == 1 << 24;
            }
            let mass = u64::from(p_c[tc]) * u64::from(p_f[tc][tf]);
            let (mut min_m, mut max_m, mut max_slot) = (u64::MAX, 0u64, 0usize);
            for c in 0..HIER_COARSE {
                let (mut mn, mut mx, mut mxf) = (u32::MAX, 0u32, 0usize);
                for f in 0..HIER_FINE {
                    let p = p_f[c][f];
                    mn = mn.min(p);
                    if p > mx {
                        mx = p;
                        mxf = f;
                    }
                }
                min_m = min_m.min(u64::from(p_c[c]) * u64::from(mn));
                let m = u64::from(p_c[c]) * u64::from(mx);
                if m > max_m {
                    max_m = m;
                    max_slot = c * HIER_FINE + mxf;
                }
            }
            let st = &mut out.stats[ki];
            st.targets += 1;
            if !unit_ok {
                st.unit_bad += 1;
            }
            if mass == 0 || u128::from(mass) > Q48_ONE {
                st.mass_bad += 1;
            }
            st.bits += u128::from(bits_q12(mass.max(1)).map_err(er)?);
            let cz = hb_num(cs[tc], h.hb_k) == 0;
            let fz = hb_num(fs_all[tc][tf], h.hb_k) == 0;
            st.floor += u64::from(mass == min_m);
            st.coarse_zero += u64::from(cz);
            st.fine_zero += u64::from(fz);
            st.both_zero += u64::from(cz && fz);
            st.mass_one += u64::from(mass == 1);
            st.top1_sum += u128::from(max_m);
            st.target_is_top1 += u64::from(max_slot == tslot);
            if ki == 0 {
                out.masses.push(mass);
                if gate {
                    let g = &mut out.gate;
                    g.positions += 1;
                    // Strict hierarchical mass argmax over admissible ids, first index on ties.
                    let mut bc: Option<usize> = None;
                    for c in 0..HIER_COARSE {
                        let adm = (0..HIER_FINE).any(|f| h.admissible[usize::from(h.model.vocab_inv[c * HIER_FINE + f])]);
                        if adm && bc.is_none_or(|b| p_c[c] > p_c[b]) {
                            bc = Some(c);
                        }
                    }
                    let bc = bc.ok_or("no admissible cell")?;
                    let mut bf: Option<usize> = None;
                    for f in 0..HIER_FINE {
                        if h.admissible[usize::from(h.model.vocab_inv[bc * HIER_FINE + f])] && bf.is_none_or(|b| p_f[bc][f] > p_f[bc][b]) {
                            bf = Some(f);
                        }
                    }
                    let bf = bf.ok_or("no admissible fine id")?;
                    let strict = h.model.vocab_inv[bc * HIER_FINE + bf];
                    g.joint_ok += u64::from(h.model.vocab_inv[max_slot] == served);
                    if strict == served {
                        g.strict_ok += 1;
                    } else {
                        let sslot = usize::from(h.model.vocab_perm[usize::from(served)]);
                        let (sc, sf) = (sslot / HIER_FINE, sslot % HIER_FINE);
                        let max_c = (0..HIER_COARSE)
                            .filter(|&c| (0..HIER_FINE).any(|f| h.admissible[usize::from(h.model.vocab_inv[c * HIER_FINE + f])]))
                            .map(|c| hb_num(cs[c], h.hb_k))
                            .max()
                            .unwrap_or(0);
                        let max_f = (0..HIER_FINE)
                            .filter(|&f| h.admissible[usize::from(h.model.vocab_inv[sc * HIER_FINE + f])])
                            .map(|f| hb_num(fs_all[sc][f], h.hb_k))
                            .max()
                            .unwrap_or(0);
                        if hb_num(cs[sc], h.hb_k) == max_c && hb_num(fs_all[sc][sf], h.hb_k) == max_f {
                            g.ties += 1;
                        } else {
                            g.disagree += 1;
                        }
                    }
                    if sh == 0 {
                        let served_mass = h
                            .prep
                            .target_q48_mass_with_votes(hc, hf, target, votes.as_ref())
                            .map_err(er)?;
                        if served_mass == mass.max(1) {
                            g.parity_ok += 1;
                        } else {
                            g.parity_bad += 1;
                        }
                    }
                }
            }
        }
    }
    Ok(out)
}

fn load_model(a: &Args) -> R<(ButterflyV4Model, serde_json::Value)> {
    if let Some(p) = a.opt("model") {
        let bytes = read_file(p)?;
        let sha = sha256_hex(&bytes);
        let m = ButterflyV4Model::from_bytes(&bytes).map_err(er)?;
        return Ok((m, serde_json::json!({"kind": "trained", "path": p, "sha256": sha})));
    }
    let p = a.get("untrained-like")?;
    let bytes = read_file(p)?;
    let src = ButterflyV4Model::from_bytes(&bytes).map_err(er)?;
    let mut m = ButterflyV4Model::new(src.cfg).map_err(er)?;
    m.set_vocab_perm(src.vocab_perm.clone()).map_err(er)?;
    let sha = sha256_hex(&m.to_bytes());
    Ok((m, serde_json::json!({"kind": "untrained", "shape_and_vocab_table_from": p,
        "shape_source_sha256": sha256_hex(&bytes), "untrained_to_bytes_sha256": sha})))
}

fn run_records(h: &Head, recs: &[Vec<u16>], ks: &[i32], gate: bool, threads: usize) -> R<Vec<RecOut>> {
    let next = AtomicUsize::new(0);
    let slots: Vec<Mutex<Option<R<RecOut>>>> = recs.iter().map(|_| Mutex::new(None)).collect();
    let done = AtomicUsize::new(0);
    let started = std::time::Instant::now();
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= recs.len() {
                    break;
                }
                let r = score_record(h, &recs[i], ks, gate);
                *slots[i].lock().unwrap() = Some(r);
                let d = done.fetch_add(1, Ordering::Relaxed) + 1;
                if d % 100 == 0 {
                    eprintln!("records {d}/{} {} s", recs.len(), started.elapsed().as_secs());
                }
            });
        }
    });
    slots
        .into_iter()
        .map(|m| m.into_inner().unwrap().unwrap_or_else(|| Err("record not scored".into())))
        .collect()
}

fn head_of<'a>(model: &'a ButterflyV4Model, prep: &'a ButterflyV4Prepared) -> R<Head<'a>> {
    let hb_k = match model.cfg.loss_kind {
        LossKind::HuiBelkinRescaledSquare { pos_weight_k } => u64::from(pos_weight_k.max(1) as u32),
        other => return Err(format!("the protocol covers Hui-Belkin models only, got {other:?}")),
    };
    let admissible = (0..HIER_VOCAB).map(|t| t < model.cfg.vocab && (model.cfg.vocab == 1 || t != 0)).collect();
    Ok(Head { model, prep, shift: ButterflyV4Model::head_dot_shift(model.cfg.dim), hb_k, admissible })
}

fn cfg_json(m: &ButterflyV4Model) -> serde_json::Value {
    let c = &m.cfg;
    serde_json::json!({"vocab": c.vocab, "dim": c.dim, "layers": c.layers, "reglu_branches": c.reglu_branches,
        "pkm_heads": c.pkm_heads, "pkm_sub_keys": c.pkm_sub_keys, "loss_kind": format!("{:?}", c.loss_kind),
        "seed": c.seed, "has_kv_read": m.kv.is_some()})
}

/// The last `want` records of a UORT stream, read from its tail only.
fn uort_tail_records(path: &str, want: usize) -> R<(Vec<Vec<u16>>, serde_json::Value)> {
    let mut f = std::fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
    let mut head = [0u8; 64];
    f.read_exact(&mut head).map_err(er)?;
    if &head[..4] != b"UORT" {
        return Err("no UORT header".into());
    }
    let count = u64::from_le_bytes(head[8..16].try_into().unwrap());
    let len = f.metadata().map_err(er)?.len();
    if len != 64 + 2 * count {
        return Err("UORT length mismatch".into());
    }
    let tail = count.min(8 << 20);
    f.seek(SeekFrom::Start(64 + 2 * (count - tail))).map_err(er)?;
    let mut buf = vec![0u8; (2 * tail) as usize];
    f.read_exact(&mut buf).map_err(er)?;
    let toks: Vec<u16> = buf.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect();
    let bos: Vec<usize> = (0..toks.len()).filter(|&j| toks[j] == NGRAM_BOS).collect();
    if bos.len() < want + 1 {
        return Err("tail holds too few records".into());
    }
    let first = bos[bos.len() - want];
    let mut recs = Vec::new();
    for (i, &s) in bos[bos.len() - want..].iter().enumerate() {
        let e = bos.get(bos.len() - want + i + 1).copied().unwrap_or(toks.len());
        recs.push(toks[s..e].to_vec());
    }
    let slice_bytes: Vec<u8> = toks[first..].iter().flat_map(|t| t.to_le_bytes()).collect();
    Ok((recs, serde_json::json!({"path": path, "stream_tokens": count,
        "slice_first_token_index": count - tail + first as u64, "slice_tokens": toks.len() - first,
        "slice_u16le_sha256": sha256_hex(&slice_bytes), "records": want})))
}

fn cmd_scale(a: &Args) -> R<()> {
    let (model, mj) = load_model(a)?;
    let prep = ButterflyV4Prepared::from_model(&model).map_err(er)?;
    let h = head_of(&model, &prep)?;
    let (recs, sj) = uort_tail_records(a.get("train")?, a.num("records", 64)?)?;
    let ks = [-2, -1, 0, 1, 2];
    let outs = run_records(&h, &recs, &ks, false, a.num("threads", 4)?)?;
    let mut tot = vec![KStats::default(); ks.len()];
    for o in &outs {
        for (t, s) in tot.iter_mut().zip(&o.stats) {
            t.merge(s);
        }
    }
    // Smallest total bits; ties to the smaller |k|, then k = 0 (k = 0 has |k| = 0).
    let pick = (0..ks.len())
        .min_by(|&x, &y| tot[x].bits.cmp(&tot[y].bits).then(ks[x].abs().cmp(&ks[y].abs())).then(ks[x].cmp(&ks[y])))
        .unwrap();
    eprintln!("pick k = {}", ks[pick]);
    write_json(
        a.get("out")?,
        &serde_json::json!({
            "unit": "claude-500", "lab": "claude", "step": "score scale on a TRAIN-only slice",
            "model": mj, "cfg": cfg_json(&model), "slice": sj,
            "grid": ks.iter().zip(&tot).map(|(k, t)| serde_json::json!({"k": k, "stats": t.json()})).collect::<Vec<_>>(),
            "picked_k": ks[pick],
        }),
    )
}

fn cmd_v4(a: &Args) -> R<()> {
    let started = std::time::Instant::now();
    let (model, mj) = load_model(a)?;
    let prep = ButterflyV4Prepared::from_model(&model).map_err(er)?;
    let h = head_of(&model, &prep)?;
    let k: i32 = a.num("k", 0)?;
    let gate = a.opt("gate") == Some("1");
    let limit: u64 = a.num("limit-targets", u64::MAX)?;
    let threads: usize = a.num("threads", 4)?;
    let (dev, dev_sha) = read_tokens(a.get("dev")?)?;
    let mut recs: Vec<Vec<u16>> = Vec::new();
    let mut left = limit;
    for (s, e) in record_ranges(&dev)? {
        if left == 0 {
            break;
        }
        let n = ((e - s - 1) as u64).min(left);
        recs.push(dev[s..s + 1 + n as usize].to_vec());
        left -= n;
    }
    let outs = run_records(&h, &recs, &[k], gate, threads)?;
    let mut st = KStats::default();
    let mut g = GStats::default();
    let mut masses: Vec<u64> = Vec::new();
    for o in &outs {
        st.merge(&o.stats[0]);
        g.merge(&o.gate);
        masses.extend_from_slice(&o.masses);
    }
    let mb = masses_bytes(&masses);
    let msha = sha256_hex(&mb);
    let out_masses = a.get("out-masses")?;
    std::fs::write(out_masses, &mb).map_err(|e| format!("{out_masses}: {e}"))?;
    let floor_pass = u128::from(st.floor) * 1000 < u128::from(st.targets);
    let pre_gate = floor_pass && st.unit_bad == 0 && st.mass_bad == 0;
    eprintln!(
        "v4 k={k}: targets {} floor {} unit_bad {} masses {msha} gate strict {} ties {} disagree {} parity_bad {} in {} s",
        st.targets, st.floor, st.unit_bad, g.strict_ok, g.ties, g.disagree, g.parity_bad, started.elapsed().as_secs()
    );
    write_json(
        a.get("out")?,
        &serde_json::json!({
            "unit": "claude-500", "lab": "claude", "model": mj, "cfg": cfg_json(&model), "k": k,
            "dev_sha256": dev_sha, "records": recs.len(), "threads": threads,
            "limit_targets": if limit == u64::MAX { serde_json::Value::Null } else { limit.into() },
            "stats": st.json(), "masses_sha256": msha, "masses_bytes": mb.len(),
            "pre_gate": {"floor_below_1_per_mille": floor_pass, "every_position_sums_to_2pow48": st.unit_bad == 0,
                         "every_mass_in_1_to_2pow48": st.mass_bad == 0, "pass": pre_gate},
            "gate_b": if gate { serde_json::json!({"positions": g.positions, "strict_mass_argmax_equals_served": g.strict_ok,
                "ties": g.ties, "disagreements": g.disagree, "joint_argmax_equals_served": g.joint_ok,
                "k0_parity_with_target_q48_mass_with_votes_ok": g.parity_ok, "k0_parity_bad": g.parity_bad,
                "pass": g.disagree == 0 && g.parity_bad == 0}) } else { serde_json::Value::Null },
            "seconds": started.elapsed().as_secs(),
        }),
    )
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let r = (|| -> R<()> {
        let cmd = argv.get(1).ok_or("usage: claude500-q0 <disjoint|kn|scale|v4|tally> --flags")?;
        let a = Args::parse(&argv[2..])?;
        match cmd.as_str() {
            "disjoint" => cmd_disjoint(&a),
            "kn" => cmd_kn(&a),
            "scale" => cmd_scale(&a),
            "v4" => cmd_v4(&a),
            "tally" => cmd_tally(&a),
            _ => Err(format!("unknown command {cmd}")),
        }
    })();
    if let Err(e) = r {
        eprintln!("error: {e}");
        let _ = std::io::stderr().flush();
        std::process::exit(1);
    }
}
