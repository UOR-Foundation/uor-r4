//! claude-506 U2 [claude]: integer breakdown of saved masses, and the count tables' top-1 rate.
//!
//! `bins`: per fixed bin (ORDER U2), the summed bits of a model tape and of a table tape over the
//! same DEV-tune targets, and their signed difference. Bits are `bits_q12` of each Q48 mass, as
//! the scorer's `tally` computes them.
//!
//! `top1`: rebuilds the modified-KN tables of `claude500-q0 kn` on a TRAIN slice WITHOUT the
//! query filter (every gram kept), computes the table's mass for all 4,096 next tokens after each
//! distinct DEV-tune context, and counts the targets that are the first maximum in head-slot order
//! (the scorer's tie rule). Every target's own mass must equal the U1 tape, or the run fails.
//!
//! Copied, not imported, because they are private where they live: `adjusted_piece`
//! (claude-500 `q0/src/main.rs`) and the interpolation step (`uor-r4-discrete`
//! `kn_ceiling/runtime/interpolation.rs::interpolate_order`). The whole-tape equality check is
//! what shows the copies agree with the originals.
//!
//! Usage:
//!   claude506-u2 bins --slice S.u16 --dev DEV.u16 --id-bytes IDB.u8 --model-masses M.u64
//!        --table-masses T.u64 --name NAME --out OUT.json
//!   claude506-u2 top1 --slice S.u16 --dev DEV.u16 --highest N --tape T.u64 [--model MODEL]
//!        [--pieces 64] [--threads 4] --name NAME --out OUT.json
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use uor_r4_discrete::kn_score::KnTables;
use uor_r4_discrete::ngram_count::{
    check_tokens, ngram_admitted, partition_from_triples, partition_offset, read_uort_tokens,
    NgramAssembler, NgramContext, NgramOrderDigest, NgramPartition, NgramTriple, PrimeRouteKey,
    NGRAM_BOS,
};
use uor_r4_discrete::ngram_count_oracle::oracle_partition;
use uor_r4_integer::lawful_likelihood::{bits_q12, LOG2_SCALE};
use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Model;

type R<T> = Result<T, String>;
const V: usize = 4096;
const Q48: u128 = 1 << 48;
const BASE: u128 = Q48 / V as u128;

fn er<E: std::fmt::Debug>(e: E) -> String {
    format!("{e:?}")
}

fn sha_hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

fn args() -> (String, HashMap<String, String>) {
    let v: Vec<String> = std::env::args().skip(1).collect();
    let cmd = v.first().cloned().unwrap_or_default();
    let mut m = HashMap::new();
    let mut i = 1;
    while i + 1 < v.len() {
        m.insert(v[i].trim_start_matches("--").to_string(), v[i + 1].clone());
        i += 2;
    }
    (cmd, m)
}

fn get<'a>(a: &'a HashMap<String, String>, k: &str) -> R<&'a str> {
    a.get(k).map(String::as_str).ok_or_else(|| format!("missing --{k}"))
}

fn read(path: &str) -> R<Vec<u8>> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn tokens(path: &str) -> R<(Vec<u16>, String)> {
    let b = read(path)?;
    let t = read_uort_tokens(&b).map_err(er)?;
    check_tokens(&t).map_err(er)?;
    if t.first() != Some(&NGRAM_BOS) {
        return Err(format!("{path}: stream does not start with BOS"));
    }
    Ok((t, sha_hex(&b)))
}

fn masses(path: &str, want: usize) -> R<(Vec<u64>, String)> {
    let b = read(path)?;
    if b.len() != want * 8 {
        return Err(format!("{path}: {} bytes, want {} masses", b.len(), want));
    }
    let m = b.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    Ok((m, sha_hex(&b)))
}

// ------------------------------------------------------------------------------------------ bins

/// Count-per-million bin of a slice count: under 1, 1 to under 10, 10 to under 100, 100 to under
/// 1,000, 1,000 and over. Exact: compares count * 10^6 with multiples of the slice length.
fn freq_bin(count: u64, n: u64) -> usize {
    let c = u128::from(count) * 1_000_000;
    let n = u128::from(n);
    [1u128, 10, 100, 1000].iter().filter(|&&t| c >= t * n).count()
}

const FREQ: [&str; 5] = ["under 1", "1 to under 10", "10 to under 100", "100 to under 1000", "1000 and over"];

#[derive(Default, Clone)]
struct Bin {
    targets: u64,
    bytes: u64,
    model: u128,
    table: u128,
}

fn bins_json(names: &[&str], bins: &[Bin], total_bytes: u64) -> serde_json::Value {
    let den = i128::from(LOG2_SCALE) * i128::from(total_bytes);
    serde_json::Value::Array(
        names
            .iter()
            .zip(bins)
            .map(|(n, b)| {
                let diff = b.model as i128 - b.table as i128;
                let own = |x: u128| -> Option<String> {
                    let d = u128::from(LOG2_SCALE) * u128::from(b.bytes);
                    (d > 0).then(|| (x * 1_000_000 / d).to_string())
                };
                serde_json::json!({
                    "bin": n, "targets": b.targets, "bytes": b.bytes,
                    "model_bits_q12": b.model.to_string(), "table_bits_q12": b.table.to_string(),
                    "diff_bits_q12": diff.to_string(),
                    "diff_micro_bpb_of_total": (diff * 1_000_000 / den).to_string(),
                    "model_bpb_micro_in_bin": own(b.model), "table_bpb_micro_in_bin": own(b.table),
                })
            })
            .collect(),
    )
}

fn cmd_bins(a: &HashMap<String, String>) -> R<()> {
    let (slice, slice_sha) = tokens(get(a, "slice")?)?;
    let (dev, dev_sha) = tokens(get(a, "dev")?)?;
    let idb = read(get(a, "id-bytes")?)?;
    if idb.len() != V {
        return Err("id-bytes is not 4096 bytes".into());
    }
    let targets = dev.iter().filter(|&&t| t != NGRAM_BOS).count();
    let (mm, mm_sha) = masses(get(a, "model-masses")?, targets)?;
    let (tm, tm_sha) = masses(get(a, "table-masses")?, targets)?;
    let n = slice.len() as u64;
    let mut uni = vec![0u64; V];
    let mut pair = vec![0u64; V * V / 64];
    for (j, &t) in slice.iter().enumerate() {
        uni[usize::from(t)] += 1;
        if j > 0 {
            let p = usize::from(slice[j - 1]) * V + usize::from(t);
            pair[p / 64] |= 1 << (p % 64);
        }
    }
    let has = |x: u16, y: u16| {
        let p = usize::from(x) * V + usize::from(y);
        pair[p / 64] >> (p % 64) & 1 == 1
    };
    let mut pos_b = vec![Bin::default(); 4];
    let mut tgt_b = vec![Bin::default(); 5];
    let mut prev_b = vec![Bin::default(); 6];
    let mut pair_b = vec![Bin::default(); 2];
    let mut ctx_b = vec![Bin::default(); 3];
    let mut len_b = vec![Bin::default(); 3];
    let mut total = Bin::default();
    let (mut k, mut start) = (0usize, 0usize);
    for (j, &t) in dev.iter().enumerate() {
        if t == NGRAM_BOS {
            start = j;
            continue;
        }
        let mb = u128::from(bits_q12(mm[k]).map_err(er)?);
        let tb = u128::from(bits_q12(tm[k]).map_err(er)?);
        k += 1;
        let bytes = u64::from(idb[usize::from(t)]);
        let pos = j - start;
        let prev = dev[j - 1];
        let ix = [
            match pos { 1..=8 => 0, 9..=32 => 1, 33..=128 => 2, _ => 3 },
            freq_bin(uni[usize::from(t)], n),
            if prev == NGRAM_BOS { 0 } else { 1 + freq_bin(uni[usize::from(prev)], n) },
            usize::from(!has(prev, t)),
            if pos < 2 { 2 } else { usize::from(!has(dev[j - 2], prev)) },
            match bytes { 0 | 1 => 0, 2 | 3 => 1, _ => 2 },
        ];
        let sets: [&mut Vec<Bin>; 6] = [&mut pos_b, &mut tgt_b, &mut prev_b, &mut pair_b, &mut ctx_b, &mut len_b];
        for (set, i) in sets.into_iter().zip(ix) {
            let b = &mut set[i];
            b.targets += 1;
            b.bytes += bytes;
            b.model += mb;
            b.table += tb;
        }
        total.targets += 1;
        total.bytes += bytes;
        total.model += mb;
        total.table += tb;
    }
    let prev_names: Vec<String> = std::iter::once("BOS".to_string()).chain(FREQ.iter().map(|s| s.to_string())).collect();
    let prev_names: Vec<&str> = prev_names.iter().map(String::as_str).collect();
    let tb = total.bytes;
    let out = serde_json::json!({
        "unit": "claude-506", "lab": "claude", "name": get(a, "name")?,
        "slice_sha256": slice_sha, "slice_tokens": n, "dev_sha256": dev_sha,
        "model_masses_sha256": mm_sha, "table_masses_sha256": tm_sha,
        "note": "diff = model minus table, bits_q12; diff_micro_bpb_of_total = diff * 10^6 / (4096 * total bytes), truncated toward zero; counts per million are of all slice tokens, BOS included; a zero-byte target is in the 1-byte bin",
        "total": bins_json(&["all"], &[total], tb),
        "position_in_record": bins_json(&["1 to 8", "9 to 32", "33 to 128", "129 and later"], &pos_b, tb),
        "target_count_per_million": bins_json(&FREQ, &tgt_b, tb),
        "previous_token": bins_json(&prev_names, &prev_b, tb),
        "pair_previous_target_in_slice": bins_json(&["yes", "no"], &pair_b, tb),
        "two_token_context_in_slice": bins_json(&["yes", "no", "not applicable"], &ctx_b, tb),
        "target_byte_length": bins_json(&["1", "2 to 3", "4 or more"], &len_b, tb),
    });
    std::fs::write(get(a, "out")?, serde_json::to_string_pretty(&out).map_err(er)? + "\n").map_err(er)
}

// ------------------------------------------------------------------------------------------ top1

/// claude-500 `q0/src/main.rs::adjusted_piece`, copied unchanged.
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

/// The `kn` subcommand's table build, with every gram kept (no query filter).
fn full_tables(train: &[u16], highest: u32, pieces: u32, threads: usize) -> R<(KnTables, Vec<serde_json::Value>)> {
    let mut orders: Vec<(NgramOrderDigest, Vec<NgramTriple>, Vec<NgramContext>)> = Vec::new();
    let mut js = Vec::new();
    for k in 0..=highest {
        let mut assembler = NgramAssembler::new_adjusted(k, false).map_err(er)?;
        let (mut triples, mut contexts) = (Vec::new(), Vec::new());
        let ranges: Vec<(u32, u32)> = if k == 0 {
            vec![(0, 4096)]
        } else {
            let step = 4096 / pieces;
            (0..pieces).map(|p| (p * step, if p + 1 == pieces { 4096 } else { (p + 1) * step })).collect()
        };
        for batch in ranges.chunks(threads.max(1)) {
            let results: Vec<R<NgramPartition>> = std::thread::scope(|s| {
                let hs: Vec<_> = batch.iter().map(|&(lo, hi)| s.spawn(move || adjusted_piece(train, k, highest, lo, hi))).collect();
                hs.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("piece panicked".into()))).collect()
            });
            for p in results {
                let p = p?;
                triples.extend_from_slice(&p.triples);
                contexts.extend_from_slice(&p.contexts);
                assembler.push_owned(p).map_err(er)?;
            }
        }
        let (digest, _, _) = assembler.finish();
        js.push(serde_json::json!({"order": digest.order, "grams": digest.grams, "contexts": digest.contexts,
            "count_of_counts": digest.count_of_counts, "triple_sha256": digest.triple_sha256,
            "context_sha256": digest.context_sha256}));
        orders.push((digest, triples, contexts));
    }
    Ok((KnTables::new(highest, orders).map_err(er)?, js))
}

/// One order's interpolation over all 4,096 next tokens after `context`; `None` when the table
/// has no such context (the scorer then keeps the lower mass). The arithmetic is
/// `interpolate_order`, copied.
fn apply(tables: &KnTables, k: u32, context: &[u16], lower: &[u128]) -> R<Option<Vec<u128>>> {
    let (d, triples, contexts) = tables.order_tables(k).ok_or("no such order")?;
    let key = PrimeRouteKey::from_context(context).map_err(er)?.word();
    let Ok(at) = contexts.binary_search_by(|c| c.key.cmp(&key)) else {
        return Ok(None);
    };
    let c = contexts[at];
    let [d1, d2, d3] = d.dq.map(u128::from);
    let total = u128::from(c.total);
    let gamma = (d1 * u128::from(c.n1) + d2 * u128::from(c.n2) + d3 * u128::from(c.n3_plus)) / total;
    let mut out: Vec<u128> = lower.iter().map(|&l| gamma * l / Q48).collect();
    let from = triples.partition_point(|t| t.key < key);
    for t in triples[from..].iter().take_while(|t| t.key == key) {
        let kept = u128::from(t.count) * Q48 - u128::from(d.discount(t.count));
        out[usize::from(t.next)] = kept / total + gamma * lower[usize::from(t.next)] / Q48;
    }
    Ok(Some(out))
}

/// The table's masses for every next token after the context `ctx` (oldest first, at most
/// `highest` tokens), as `KnTables::mass` chains them.
fn vector(tables: &KnTables, ctx: &[u16]) -> R<Vec<u128>> {
    let mut m = vec![BASE; V];
    for k in 0..=ctx.len() {
        if let Some(next) = apply(tables, k as u32, &ctx[ctx.len() - k..], &m)? {
            m = next;
        }
    }
    Ok(m)
}

/// (first maximum in slot order, how many ids share the maximum).
fn first_max(m: &[u128], slot_to_id: &[u16]) -> (u16, u32) {
    let (mut best, mut id, mut ties) = (0u128, slot_to_id[0], 0u32);
    for &w in slot_to_id {
        let x = m[usize::from(w)].max(1);
        if x > best {
            best = x;
            id = w;
            ties = 1;
        } else if x == best {
            ties += 1;
        }
    }
    (id, ties)
}

#[derive(Default)]
struct Top {
    targets: u64,
    top1: u64,
    tied_max: u64,
    mismatch: u64,
}

fn top1_of(tables: &KnTables, dev: &[u16], tape: &[u64], slot_to_id: &[u16], threads: usize) -> R<(Top, u64)> {
    let h = tables.highest() as usize;
    // (context id, stream position, tape index), grouped by context.
    let mut items: Vec<(u64, u32, u32)> = Vec::new();
    let mut k = 0u32;
    for (j, &t) in dev.iter().enumerate() {
        if t == NGRAM_BOS {
            continue;
        }
        let len = h.min(j);
        let cid = dev[j - len..j].iter().fold(len as u64, |x, &c| x << 12 | u64::from(c));
        items.push((cid, j as u32, k));
        k += 1;
    }
    items.sort_unstable();
    let mut groups: Vec<(usize, usize)> = Vec::new();
    let mut s = 0;
    for i in 1..=items.len() {
        if i == items.len() || items[i].0 != items[s].0 {
            groups.push((s, i));
            s = i;
        }
    }
    let per = groups.len().div_ceil(threads.max(1)).max(1);
    let parts: Vec<R<Top>> = std::thread::scope(|sc| {
        let hs: Vec<_> = groups
            .chunks(per)
            .map(|chunk| {
                let items = &items;
                sc.spawn(move || -> R<Top> {
                    let mut top = Top::default();
                    for &(a, b) in chunk {
                        let j = items[a].1 as usize;
                        let len = h.min(j);
                        let m = vector(tables, &dev[j - len..j])?;
                        let (id, ties) = first_max(&m, slot_to_id);
                        for &(_, j, k) in &items[a..b] {
                            let t = dev[j as usize];
                            top.targets += 1;
                            top.top1 += u64::from(t == id);
                            top.tied_max += u64::from(ties > 1);
                            let mine = u64::try_from(m[usize::from(t)].max(1)).map_err(er)?;
                            top.mismatch += u64::from(mine != tape[k as usize]);
                        }
                    }
                    Ok(top)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("worker panicked".into()))).collect()
    });
    let mut top = Top::default();
    for p in parts {
        let p = p?;
        top.targets += p.targets;
        top.top1 += p.top1;
        top.tied_max += p.tied_max;
        top.mismatch += p.mismatch;
    }
    Ok((top, groups.len() as u64))
}

fn cmd_top1(a: &HashMap<String, String>) -> R<()> {
    let highest: u32 = get(a, "highest")?.parse().map_err(er)?;
    let pieces: u32 = a.get("pieces").map_or(Ok(64), |s| s.parse()).map_err(er)?;
    let threads: usize = a.get("threads").map_or(Ok(4), |s| s.parse()).map_err(er)?;
    let (slice, slice_sha) = tokens(get(a, "slice")?)?;
    let (dev, dev_sha) = tokens(get(a, "dev")?)?;
    let targets = dev.iter().filter(|&&t| t != NGRAM_BOS).count();
    let (tape, tape_sha) = masses(get(a, "tape")?, targets)?;
    let (slot_to_id, tie) = match a.get("model") {
        Some(p) => {
            let b = read(p)?;
            let m = ButterflyV4Model::from_bytes(&b).map_err(er)?;
            let mut inv = vec![0u16; V];
            for (id, &slot) in m.vocab_perm.iter().enumerate() {
                inv[usize::from(slot)] = id as u16;
            }
            (inv, serde_json::json!({"order": "head slots of the model's vocabulary table", "model_sha256": sha_hex(&b)}))
        }
        None => ((0..V as u16).collect(), serde_json::json!({"order": "token id"})),
    };
    let (tables, orders) = full_tables(&slice, highest, pieces, threads)?;
    // ORDER U2 check: the first 2,000 targets' masses, through the library scorer and through
    // this tool's vectors; then every target (the mismatch count below).
    let mut first = 0u64;
    let mut k = 0usize;
    for j in 0..dev.len() {
        if dev[j] == NGRAM_BOS {
            continue;
        }
        if k == 2000 {
            break;
        }
        let lib = tables.score_target(&dev, j).map_err(er)?;
        let len = (highest as usize).min(j);
        let mine = u64::try_from(vector(&tables, &dev[j - len..j])?[usize::from(dev[j])].max(1)).map_err(er)?;
        first += u64::from(lib != tape[k] || mine != tape[k]);
        k += 1;
    }
    let (top, contexts) = top1_of(&tables, &dev, &tape, &slot_to_id, threads)?;
    let out = serde_json::json!({
        "unit": "claude-506", "lab": "claude", "name": get(a, "name")?, "kn_highest": highest,
        "slice_sha256": slice_sha, "dev_sha256": dev_sha, "tape_sha256": tape_sha, "orders": orders,
        "tie_rule": tie, "first_2000_targets_differing_from_tape": first,
        "targets": top.targets, "targets_differing_from_tape": top.mismatch,
        "distinct_contexts": contexts, "target_is_top1": top.top1,
        "target_is_top1_ppm": (u128::from(top.top1) * 1_000_000 / u128::from(top.targets.max(1))).to_string(),
        "targets_whose_context_has_a_tied_maximum": top.tied_max,
    });
    std::fs::write(get(a, "out")?, serde_json::to_string_pretty(&out).map_err(er)? + "\n").map_err(er)?;
    if first != 0 || top.mismatch != 0 {
        return Err(format!("masses differ from the tape: first 2000 {first}, all {}", top.mismatch));
    }
    Ok(())
}

fn main() {
    let (cmd, a) = args();
    let r = match cmd.as_str() {
        "bins" => cmd_bins(&a),
        "top1" => cmd_top1(&a),
        _ => Err("usage: claude506-u2 bins|top1 ...".into()),
    };
    if let Err(e) = r {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream() -> Vec<u16> {
        // 400 records over a 40-id vocabulary (ids 1..=40), lengths 3 to 30, fixed generator.
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let mut t = Vec::new();
        for _ in 0..400 {
            t.push(NGRAM_BOS);
            let len = 3 + next() % 28;
            let mut prev = 1u64;
            for _ in 0..len {
                // Skewed and context-dependent so that orders 1 and 2 carry information.
                let r = next() % 100;
                let id = if r < 50 { 1 + (prev * 7 + r % 3) % 40 } else { 1 + next() % 40 };
                t.push(id as u16);
                prev = id;
            }
        }
        t
    }

    #[test]
    fn vectors_equal_the_library_scorer_for_every_next_token() {
        let train = stream();
        for highest in 1..=2u32 {
            let (tables, _) = full_tables(&train, highest, 64, 2).unwrap();
            let mut checked = 0;
            for j in (1..train.len()).step_by(37) {
                if train[j] == NGRAM_BOS {
                    continue;
                }
                let len = (highest as usize).min(j);
                let ctx = train[j - len..j].to_vec();
                let m = vector(&tables, &ctx).unwrap();
                for w in 1..V as u16 {
                    let mut buf = ctx.clone();
                    buf.push(w);
                    let lib = tables.score_target(&buf, len).unwrap();
                    assert_eq!(u64::try_from(m[usize::from(w)].max(1)).unwrap(), lib, "h {highest} j {j} w {w}");
                }
                checked += 1;
            }
            assert!(checked > 100);
        }
    }

    #[test]
    fn top1_counts_agree_with_a_direct_count_and_the_tape_check_bites() {
        let train = stream();
        let dev: Vec<u16> = train[..3000].to_vec();
        let ids: Vec<u16> = (0..V as u16).rev().collect(); // a non-identity slot order
        let (tables, _) = full_tables(&train, 2, 64, 2).unwrap();
        let tape = tables.scored_masses(&dev).unwrap();
        let (top, _) = top1_of(&tables, &dev, &tape, &ids, 3).unwrap();
        let mut direct = 0u64;
        for j in 0..dev.len() {
            if dev[j] == NGRAM_BOS {
                continue;
            }
            let len = 2.min(j);
            let (mut best, mut id) = (0u64, 0u16);
            for &w in &ids {
                if w == NGRAM_BOS {
                    // The library refuses a BOS target; its mass is the unseen floor, never the maximum here.
                    continue;
                }
                let mut buf = dev[j - len..j].to_vec();
                buf.push(w);
                let x = tables.score_target(&buf, len).unwrap();
                if x > best {
                    best = x;
                    id = w;
                }
            }
            direct += u64::from(id == dev[j]);
        }
        assert_eq!(top.targets as usize, tape.len());
        assert_eq!(top.mismatch, 0);
        assert_eq!(top.top1, direct);
        assert!(top.top1 > 0 && top.top1 < top.targets);
        let mut bad = tape.clone();
        bad[5] += 1;
        assert_eq!(top1_of(&tables, &dev, &bad, &ids, 3).unwrap().0.mismatch, 1);
    }

    #[test]
    fn freq_bins_are_exact_at_the_edges() {
        assert_eq!(freq_bin(0, 1_000_000), 0);
        assert_eq!(freq_bin(1, 1_000_000), 1);
        assert_eq!(freq_bin(1, 1_000_001), 0);
        assert_eq!(freq_bin(10, 1_000_000), 2);
        assert_eq!(freq_bin(999, 1_000_000), 3);
        assert_eq!(freq_bin(1000, 1_000_000), 4);
    }
}
