//! claude-520 [claude]: the claude-508 model-minus-table bits, split by whether the target's
//! context window holds its context rows.
//!
//!   claude520-split --slice S250.tokens.u16 --dev dev-tune.tokens.u16 --id-bytes IDB.u8
//!        --model-masses X.u64 --table2-masses KN2.u64 --table3-masses KN3.u64
//!        --name NAME --out OUT.json [--per-probe]
//!
//! For each window length n in 2..=4, every DEV-tune target is put in one class by the window of
//! the n tokens before it (the window whose rows the model reads when it predicts the target):
//!
//!   no window   the record is shorter than n tokens at that point
//!   absent      the window does not occur in the training slice
//!   holds both  it occurs, and at neither probe does another slice window with the same row
//!               have a larger slice count
//!   holds one   it occurs, and that is so at exactly one probe
//!   holds none  it occurs, and at both probes a more frequent slice window has the row
//!
//! A window that occurs in the slice also gets a share class: at each probe, its slice count as
//! a share of the summed slice counts of every slice window with that row; the class is by the
//! smaller of its two shares (under 10%, 10 to under 50%, 50 to under 90%, 90% and over).
//!
//! The collision rule is claude-508 `collide`'s, copied (private there). Per class: targets,
//! bytes, and the summed `bits_q12` of the model tape and of the two- and three-token table
//! tapes. Integer only. Nothing is tuned.

use sha2::{Digest, Sha256};
use uor_r4_discrete::ngram_count::read_uort_tokens;
use uor_r4_integer::lawful_likelihood::{bits_q12, LOG2_SCALE};
use uor_r4_native_vector::butterfly_context_rows::{
    row_of_code, window_code, ContextRowHistory, CONTEXT_ROWS_BLOCK_ROWS, CONTEXT_ROWS_BOS,
    CONTEXT_ROWS_MAX_ORDER, CONTEXT_ROWS_MIN_ORDER, CONTEXT_ROWS_NONE, CONTEXT_ROWS_PROBES,
};

type R<T> = Result<T, String>;

const CLASSES: [&str; 5] = ["no window", "absent", "holds both", "holds one", "holds none"];
/// Slice-count bins of a window that occurs in the slice: 1, 2 to 3, 4 to 15, 16 to 63, 64 and over.
const COUNTS: [&str; 5] = ["1", "2 to 3", "4 to 15", "16 to 63", "64 and over"];

/// Share bins by the smaller of the two probes' shares of the row's summed slice count.
const SHARES: [&str; 4] = ["under 10%", "10% to under 50%", "50% to under 90%", "90% and over"];

/// Exact: compares own * 100 with multiples of the row total.
fn share_bin(own: u32, row_total: u64) -> usize {
    let o = u64::from(own) * 100;
    [10u64, 50, 90].iter().filter(|&&t| o >= t * row_total).count()
}

fn count_bin(k: u32) -> usize {
    [2u32, 4, 16, 64].iter().filter(|&&t| k >= t).count()
}

/// claude-508 `collide::window_codes`, copied unchanged.
fn window_codes(tokens: &[u16], n: usize) -> Vec<Option<u64>> {
    let mut held = 0usize;
    tokens
        .iter()
        .enumerate()
        .map(|(t, &tok)| {
            held = if tok == CONTEXT_ROWS_BOS { 1 } else { held + 1 };
            (held >= n).then(|| window_code(&tokens[t + 1 - n..=t]))
        })
        .collect()
}

/// claude-508 `collide::count_codes`, copied unchanged.
fn count_codes(mut codes: Vec<u64>) -> Vec<(u64, u32)> {
    codes.sort_unstable();
    let mut out: Vec<(u64, u32)> = Vec::new();
    for c in codes {
        match out.last_mut() {
            Some((last, k)) if *last == c => *k += 1,
            _ => out.push((c, 1)),
        }
    }
    out
}

/// claude-508 `collide::check_rule`, copied unchanged.
fn check_rule(tokens: &[u16]) -> R<()> {
    let per_n: Vec<Vec<Option<u64>>> = (CONTEXT_ROWS_MIN_ORDER..=CONTEXT_ROWS_MAX_ORDER)
        .map(|n| window_codes(tokens, n))
        .collect();
    let mut h = ContextRowHistory::new();
    for (t, &tok) in tokens.iter().enumerate() {
        let rows = h.observe(tok);
        for (i, &r) in rows.iter().enumerate() {
            let (n, p) = (CONTEXT_ROWS_MIN_ORDER + i / CONTEXT_ROWS_PROBES, i % CONTEXT_ROWS_PROBES);
            let mine = per_n[n - CONTEXT_ROWS_MIN_ORDER][t].map_or(CONTEXT_ROWS_NONE, |c| row_of_code(c, n, p));
            if mine != r {
                return Err(format!("window rule differs from the model's at position {t}, slot {i}"));
            }
        }
    }
    Ok(())
}

/// Per DEV-tune target, in target order: (class, slice-count bin, absent and both probes
/// collided, share bin), and the number of distinct slice windows of length `n`.
///
/// The two probes of a length address the same block of rows, so a row's tenants are the windows
/// that reach it by either probe. `per_probe` reproduces the first version of this tool and
/// claude-508 `collide`, which kept the probes apart as if each had its own block.
fn classes(slice: &[u16], dev: &[u16], n: usize, per_probe: bool) -> (Vec<(u8, u8, bool, u8)>, usize) {
    let at = |p: usize, r: usize| if per_probe { p * CONTEXT_ROWS_BLOCK_ROWS + r } else { r };
    let counts = count_codes(window_codes(slice, n).into_iter().flatten().collect());
    let base = (n - CONTEXT_ROWS_MIN_ORDER) * CONTEXT_ROWS_BLOCK_ROWS;
    let mut top = vec![(0u32, 0u64); CONTEXT_ROWS_PROBES * CONTEXT_ROWS_BLOCK_ROWS];
    let mut row_total = vec![0u64; CONTEXT_ROWS_PROBES * CONTEXT_ROWS_BLOCK_ROWS];
    for &(code, k) in &counts {
        for p in 0..CONTEXT_ROWS_PROBES {
            let r = row_of_code(code, n, p) as usize - base;
            row_total[at(p, r)] += u64::from(k);
            let slot = &mut top[at(p, r)];
            if k > slot.0 {
                *slot = (k, code);
            }
        }
    }
    let codes = window_codes(dev, n);
    let mut out = Vec::new();
    for j in 1..dev.len() {
        if dev[j] == CONTEXT_ROWS_BOS {
            continue;
        }
        // The target is dev[j]; the model reads the rows of the window that ends at j - 1.
        let Some(code) = codes[j - 1] else {
            out.push((0u8, 0u8, false, 0u8));
            continue;
        };
        let own = counts.binary_search_by_key(&code, |&(c, _)| c).map_or(0, |i| counts[i].1);
        let mut hits = 0u8;
        let mut share = SHARES.len() - 1;
        for p in 0..CONTEXT_ROWS_PROBES {
            let r = row_of_code(code, n, p) as usize - base;
            let (k, holder) = top[at(p, r)];
            hits += u8::from(holder != code && k > own);
            share = share.min(share_bin(own, row_total[at(p, r)]));
        }
        let all = usize::from(hits) == CONTEXT_ROWS_PROBES;
        out.push(if own == 0 { (1, 0, all, 0) } else { (2 + hits.min(2), count_bin(own) as u8, false, share as u8) });
    }
    (out, counts.len())
}

#[derive(Default, Clone, Copy)]
struct Bin {
    targets: u64,
    bytes: u64,
    model: u128,
    t2: u128,
    t3: u128,
}

impl Bin {
    fn add(&mut self, bytes: u64, m: u128, t2: u128, t3: u128) {
        self.targets += 1;
        self.bytes += bytes;
        self.model += m;
        self.t2 += t2;
        self.t3 += t3;
    }
}

fn bin_json(name: &str, b: &Bin, total_bytes: u64) -> serde_json::Value {
    let den = i128::from(LOG2_SCALE) * i128::from(total_bytes);
    let own_den = i128::from(LOG2_SCALE) * i128::from(b.bytes);
    let in_bin = |x: i128| (own_den > 0).then(|| (x * 1_000_000 / own_den).to_string());
    let (m, t2, t3) = (b.model as i128, b.t2 as i128, b.t3 as i128);
    serde_json::json!({
        "bin": name, "targets": b.targets, "bytes": b.bytes,
        "model_bits_q12": b.model.to_string(), "table2_bits_q12": b.t2.to_string(), "table3_bits_q12": b.t3.to_string(),
        "model_bpb_micro_in_bin": in_bin(m), "table2_bpb_micro_in_bin": in_bin(t2), "table3_bpb_micro_in_bin": in_bin(t3),
        "d2_micro_bpb_in_bin": in_bin(m - t2), "d3_micro_bpb_in_bin": in_bin(m - t3),
        "d2_micro_bpb_of_total": ((m - t2) * 1_000_000 / den).to_string(),
        "d3_micro_bpb_of_total": ((m - t3) * 1_000_000 / den).to_string(),
    })
}

fn sha_hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

fn tokens(path: &str) -> R<(Vec<u16>, String)> {
    let b = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let t = read_uort_tokens(&b).map_err(|e| format!("{path}: {e}"))?;
    if t.first() != Some(&CONTEXT_ROWS_BOS) {
        return Err(format!("{path}: stream does not start with the start token"));
    }
    Ok((t, sha_hex(&b)))
}

/// `bits_q12` of each Q48 mass of a tape of `want` masses.
fn tape_bits(path: &str, want: usize) -> R<(Vec<u64>, String)> {
    let b = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    if b.len() != want * 8 {
        return Err(format!("{path}: {} bytes, want {} masses", b.len(), want));
    }
    let bits = b
        .chunks_exact(8)
        .map(|c| bits_q12(u64::from_le_bytes(c.try_into().unwrap())).map_err(|e| format!("{path}: {e:?}")))
        .collect::<R<Vec<u64>>>()?;
    Ok((bits, sha_hex(&b)))
}

/// The whole split as JSON. `bits` are per target, in target order: model, table 2, table 3.
fn split(slice: &[u16], dev: &[u16], idb: &[u8], bits: [&[u64]; 3], per_probe: bool) -> R<serde_json::Value> {
    let target_ids: Vec<u16> = dev.iter().copied().filter(|&t| t != CONTEXT_ROWS_BOS).collect();
    let nt = target_ids.len();
    if bits.iter().any(|b| b.len() != nt) {
        return Err("a tape does not have one mass per target".into());
    }
    let orders = CONTEXT_ROWS_MAX_ORDER - CONTEXT_ROWS_MIN_ORDER + 1;
    let mut per_n = Vec::new();
    let mut distinct = Vec::new();
    for n in CONTEXT_ROWS_MIN_ORDER..=CONTEXT_ROWS_MAX_ORDER {
        let (c, d) = classes(slice, dev, n, per_probe);
        if c.len() != nt {
            return Err("class list does not have one entry per target".into());
        }
        per_n.push(c);
        distinct.push(d);
    }
    let mut total = Bin::default();
    let mut by_class = vec![[Bin::default(); 5]; orders];
    let mut by_count = vec![[[Bin::default(); 5]; 3]; orders]; // [n][holds both, one, none][count bin]
    let mut by_share = vec![[Bin::default(); 4]; orders];
    let mut absent_both = vec![0u64; orders];
    let mut joint = [Bin::default(); 4];
    for k in 0..nt {
        let bytes = u64::from(idb[usize::from(target_ids[k])]);
        let (m, t2, t3) = (u128::from(bits[0][k]), u128::from(bits[1][k]), u128::from(bits[2][k]));
        total.add(bytes, m, t2, t3);
        for i in 0..orders {
            let (c, cb, ab, sh) = per_n[i][k];
            by_class[i][usize::from(c)].add(bytes, m, t2, t3);
            if c >= 2 {
                by_share[i][usize::from(sh)].add(bytes, m, t2, t3);
                by_count[i][usize::from(c) - 2][usize::from(cb)].add(bytes, m, t2, t3);
            }
            absent_both[i] += u64::from(ab);
        }
        // Joint class over the three lengths (a record's first positions have no long window).
        let cs: Vec<u8> = (0..orders).map(|i| per_n[i][k].0).collect();
        let j = if cs.iter().all(|&c| c == 2) {
            0
        } else if cs.contains(&1) {
            2
        } else if cs.contains(&0) {
            3
        } else {
            1
        };
        joint[j].add(bytes, m, t2, t3);
    }
    let tb = total.bytes;
    let lengths: Vec<serde_json::Value> = (0..orders)
        .map(|i| {
            let n = CONTEXT_ROWS_MIN_ORDER + i;
            let cls: Vec<_> = CLASSES.iter().zip(&by_class[i]).map(|(nm, b)| bin_json(nm, b, tb)).collect();
            let cnt: Vec<_> = ["holds both", "holds one", "holds none"]
                .iter()
                .zip(&by_count[i])
                .map(|(nm, row)| {
                    serde_json::json!({ "class": nm, "by_slice_count": COUNTS.iter().zip(row).map(|(c, b)| bin_json(c, b, tb)).collect::<Vec<_>>() })
                })
                .collect();
            serde_json::json!({
                "n": n, "distinct_slice_windows": distinct[i], "rows_in_block": CONTEXT_ROWS_BLOCK_ROWS,
                "absent_and_both_probes_collided": absent_both[i],
                "classes": cls, "present_classes_by_slice_count": cnt,
                "present_by_smaller_row_share": SHARES.iter().zip(&by_share[i]).map(|(nm, b)| bin_json(nm, b, tb)).collect::<Vec<_>>(),
            })
        })
        .collect();
    let joint_names = [
        "every length holds both rows",
        "every length present, some row lost",
        "some length absent from the slice",
        "no absent length, record too short for some length",
    ];
    Ok(serde_json::json!({
        "total": bin_json("all", &total, tb),
        "lengths": lengths,
        "joint": joint_names.iter().zip(&joint).map(|(nm, b)| bin_json(nm, b, tb)).collect::<Vec<_>>(),
    }))
}

fn main() -> R<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| -> R<String> {
        a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned().ok_or(format!("missing {k}"))
    };
    let (slice, slice_sha) = tokens(&opt("--slice")?)?;
    let (dev, dev_sha) = tokens(&opt("--dev")?)?;
    let idb = std::fs::read(opt("--id-bytes")?).map_err(|e| e.to_string())?;
    if idb.len() != 4096 {
        return Err("id-bytes is not 4096 bytes".into());
    }
    check_rule(&dev)?;
    check_rule(&slice[..slice.len().min(2_000_000)])?;
    let nt = dev.iter().filter(|&&t| t != CONTEXT_ROWS_BOS).count();
    let (m, m_sha) = tape_bits(&opt("--model-masses")?, nt)?;
    let (t2, t2_sha) = tape_bits(&opt("--table2-masses")?, nt)?;
    let (t3, t3_sha) = tape_bits(&opt("--table3-masses")?, nt)?;
    let per_probe = a.iter().any(|x| x == "--per-probe");
    let mut doc = split(&slice, &dev, &idb, [&m, &t2, &t3], per_probe)?;
    let head = serde_json::json!({
        "unit": "claude-520", "lab": "claude", "tool": "claude520-split", "name": opt("--name")?,
        "row_tenants": if per_probe { "per probe (first version; not the model's table)" } else { "both probes pooled (the model's table)" },
        "slice_sha256": slice_sha, "slice_tokens": slice.len(), "dev_sha256": dev_sha,
        "model_masses_sha256": m_sha, "table2_masses_sha256": t2_sha, "table3_masses_sha256": t3_sha,
        "note": "d2 = model minus two-token table, d3 = model minus three-token table, bits_q12; in_bin divides by 4096 * the bin's bytes, of_total by 4096 * all bytes; truncated toward zero. A target's class for length n is that of the n tokens before it. Collided at a probe: another slice window of the same length has the same row and a larger slice count.",
    });
    for (k, v) in head.as_object().unwrap() {
        doc.as_object_mut().unwrap().insert(k.clone(), v.clone());
    }
    let out = opt("--out")?;
    std::fs::write(&out, serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())? + "\n").map_err(|e| format!("{out}: {e}"))?;
    println!("total {}", doc["total"]);
    for l in doc["lengths"].as_array().unwrap() {
        for c in l["classes"].as_array().unwrap().iter().chain(l["present_by_smaller_row_share"].as_array().unwrap()) {
            println!(
                "n={} {:<17} targets={} model={} t2={} t3={} d2={} d3={}",
                l["n"], c["bin"].as_str().unwrap(), c["targets"], c["model_bpb_micro_in_bin"], c["table2_bpb_micro_in_bin"],
                c["table3_bpb_micro_in_bin"], c["d2_micro_bpb_in_bin"], c["d3_micro_bpb_in_bin"]
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_are_by_hand_on_a_small_stream() {
        // Slice windows of two tokens: (0,5) x2, (5,6) x2, (6,7) x1. Far fewer than rows: none collide.
        let slice: Vec<u16> = vec![0, 5, 6, 7, 0, 5, 6];
        // Targets: 5 (window (0) too short for n=2), 6 (window (0,5) present), 9 (window (5,6)
        // present), 4 (window (6,9) absent); then a new record: 8 (no window).
        let dev: Vec<u16> = vec![0, 5, 6, 9, 4, 0, 8];
        let (c2, d2) = classes(&slice, &dev, 2, false);
        assert_eq!(d2, 3);
        assert_eq!(c2.iter().map(|x| x.0).collect::<Vec<_>>(), vec![0, 2, 2, 1, 0]);
        assert_eq!(c2[1].1, 1, "count 2 is in the '2 to 3' bin");
        let (c3, _) = classes(&slice, &dev, 3, false);
        // n=3: target 9 has window (0,5,6), present; target 4 has (5,6,9), absent; others none.
        assert_eq!(c3.iter().map(|x| x.0).collect::<Vec<_>>(), vec![0, 0, 2, 1, 0]);
    }

    #[test]
    fn a_window_under_a_more_frequent_one_loses_that_row_and_bits_land_in_its_class() {
        // Find a two-token window B sharing a probe row with A; A occurs five times, B once.
        let a = [1u16, 2];
        let mut found = None;
        'outer: for x in 3..4096u16 {
            for y in 3..4096u16 {
                for p in 0..2 {
                    if row_of_code(window_code(&[x, y]), 2, p) == row_of_code(window_code(&a), 2, p) {
                        found = Some((x, y));
                        break 'outer;
                    }
                }
            }
        }
        let (x, y) = found.expect("a shared row exists among 16M windows and 262,144 rows");
        let mut slice: Vec<u16> = std::iter::repeat([0u16, 1, 2]).take(5).flatten().collect();
        slice.extend([0, x, y]);
        // dev: record [0, x, y, 9]: targets x (no window), y (window (0,x): present, count 1),
        // 9 (window (x,y): present, loses one row). Record [0, 1, 2, 9]: target 9 after (1,2) holds both.
        let dev: Vec<u16> = vec![0, x, y, 9, 0, 1, 2, 9];
        let (c2, _) = classes(&slice, &dev, 2, false);
        assert_eq!(c2[2].0, 3, "B holds one row");
        assert_eq!(c2[5].0, 2, "A holds both rows");
        assert_eq!(c2[5].1, 2, "count 5 is in the '4 to 15' bin");
        // A has 5 of the 6 counts on the shared row (83%) and all of its other row: smaller share 50 to 90%.
        // B has 1 of 6 on the shared row: under 50%, and at least 10%.
        assert_eq!(c2[5].3, 2);
        assert_eq!(c2[2].3, 1);
        assert_eq!((share_bin(9, 10), share_bin(89, 100), share_bin(1, 10), share_bin(99, 1000)), (3, 2, 1, 0));
        // Bits: give every target distinct bits and check the class sums and the total.
        let mut idb = vec![1u8; 4096];
        idb[9] = 3;
        let m: Vec<u64> = (0..6).map(|k| 100 + k).collect();
        let t2: Vec<u64> = (0..6).map(|k| 10 + k).collect();
        let t3: Vec<u64> = (0..6).map(|k| 1000 + k).collect();
        let doc = split(&slice, &dev, &idb, [&m, &t2, &t3], false).unwrap();
        assert_eq!(doc["total"]["targets"], 6);
        assert_eq!(doc["total"]["bytes"], 1 + 1 + 3 + 1 + 1 + 3);
        assert_eq!(doc["total"]["model_bits_q12"], (100 + 101 + 102 + 103 + 104 + 105).to_string());
        let n2 = &doc["lengths"][0]["classes"];
        assert_eq!(n2[3]["bin"], "holds one");
        assert_eq!(n2[3]["targets"], 1);
        assert_eq!(n2[3]["model_bits_q12"], "102");
        assert_eq!(n2[3]["table3_bits_q12"], "1002");
        let sum: u64 = n2.as_array().unwrap().iter().map(|c| c["targets"].as_u64().unwrap()).sum();
        assert_eq!(sum, 6, "every target is in exactly one class per length");
        let sh = &doc["lengths"][0]["present_by_smaller_row_share"];
        assert_eq!((sh[1]["targets"].as_u64(), sh[1]["model_bits_q12"].as_str()), (Some(1), Some("102")));
        let jsum: u64 = doc["joint"].as_array().unwrap().iter().map(|c| c["targets"].as_u64().unwrap()).sum();
        assert_eq!(jsum, 6);
    }

    #[test]
    fn a_tenant_that_arrives_by_the_other_probe_counts_on_the_shared_row() {
        // B's probe-0 row is A's probe-1 row: one block serves both probes, so B loses that row.
        let a = [1u16, 2];
        let mut found = None;
        'outer: for x in 3..4096u16 {
            for y in 3..4096u16 {
                if row_of_code(window_code(&[x, y]), 2, 0) == row_of_code(window_code(&a), 2, 1) {
                    found = Some((x, y));
                    break 'outer;
                }
            }
        }
        let (x, y) = found.expect("a cross-probe shared row exists");
        let mut slice: Vec<u16> = std::iter::repeat([0u16, 1, 2]).take(5).flatten().collect();
        slice.extend([0, x, y]);
        let dev: Vec<u16> = vec![0, x, y, 9];
        assert_eq!(classes(&slice, &dev, 2, false).0[2].0, 3, "pooled: B holds one row");
        assert_eq!(classes(&slice, &dev, 2, true).0[2].0, 2, "per probe: the tenant is not seen");
    }
}
