//! claude-508 collision fraction (PROTOCOL section 5).
//!
//!   claude508-collide --slice S250.tokens.u16 --dev dev-tune.tokens.u16 --out collide.json
//!
//! For each context length n in 2..=4: over the DEV-tune input positions (a position whose next
//! token is a target) that have an admitted window, the fraction whose two rows are both also the
//! row (same probe) of some training-slice window of the same length that is more frequent in
//! the slice. Counts only; nothing is tuned on it. Integer only.

use sha2::{Digest, Sha256};
use uor_r4_discrete::ngram_count::read_uort_tokens;
use uor_r4_native_vector::butterfly_context_rows::{
    row_of_code, window_code, ContextRowHistory, CONTEXT_ROWS_BLOCK_ROWS, CONTEXT_ROWS_BOS,
    CONTEXT_ROWS_MAX_ORDER, CONTEXT_ROWS_MIN_ORDER, CONTEXT_ROWS_NONE, CONTEXT_ROWS_PROBES,
};

type R<T> = Result<T, String>;

/// Codes of the admitted windows of length `n`, one per position that has one (`None` otherwise).
/// A window is admitted when it lies inside the stream and holds no start token except in its
/// oldest slot, which is the rule of `ContextRowHistory`.
fn window_codes(tokens: &[u16], n: usize) -> Vec<Option<u64>> {
    let mut held = 0usize; // tokens of the current record seen so far, this one included
    tokens
        .iter()
        .enumerate()
        .map(|(t, &tok)| {
            held = if tok == CONTEXT_ROWS_BOS { 1 } else { held + 1 };
            (held >= n).then(|| window_code(&tokens[t + 1 - n..=t]))
        })
        .collect()
}

/// Sorted distinct codes with their counts.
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

#[derive(Default, Clone, Copy)]
struct Tally {
    positions: u64,
    unseen: u64,
    probe_collided: [u64; CONTEXT_ROWS_PROBES],
    both_collided: u64,
    both_collided_unseen: u64,
}

/// The tally of length `n` and the number of distinct slice windows of that length.
fn tally(slice: &[u16], dev: &[u16], n: usize) -> (Tally, usize) {
    let counts = count_codes(window_codes(slice, n).into_iter().flatten().collect());
    let base = (n - CONTEXT_ROWS_MIN_ORDER) * CONTEXT_ROWS_BLOCK_ROWS;
    // Per probe and row: the most frequent slice window there (ties: the smallest code).
    let mut top = vec![(0u32, 0u64); CONTEXT_ROWS_PROBES * CONTEXT_ROWS_BLOCK_ROWS];
    for &(code, k) in &counts {
        for p in 0..CONTEXT_ROWS_PROBES {
            let r = row_of_code(code, n, p) as usize - base;
            let slot = &mut top[p * CONTEXT_ROWS_BLOCK_ROWS + r];
            if k > slot.0 {
                *slot = (k, code);
            }
        }
    }
    let mut out = Tally::default();
    let codes = window_codes(dev, n);
    for (t, code) in codes.iter().enumerate() {
        let is_input = dev.get(t + 1).is_some_and(|&next| next != CONTEXT_ROWS_BOS);
        let (Some(code), true) = (*code, is_input) else { continue };
        let own = counts.binary_search_by_key(&code, |&(c, _)| c).map_or(0, |i| counts[i].1);
        out.positions += 1;
        out.unseen += u64::from(own == 0);
        let mut all = true;
        for p in 0..CONTEXT_ROWS_PROBES {
            let r = row_of_code(code, n, p) as usize - base;
            let (k, holder) = top[p * CONTEXT_ROWS_BLOCK_ROWS + r];
            // `holder` is the most frequent window at the row, so a more frequent other window
            // exists exactly when the holder is another window with a larger count.
            let hit = holder != code && k > own;
            out.probe_collided[p] += u64::from(hit);
            all &= hit;
        }
        out.both_collided += u64::from(all);
        out.both_collided_unseen += u64::from(all && own == 0);
    }
    (out, counts.len())
}

/// The window rule here must be the model's: rows from these codes equal `ContextRowHistory`'s.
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

fn load(path: &str) -> R<(Vec<u16>, String)> {
    let b = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let t = read_uort_tokens(&b).map_err(|e| format!("{path}: {e}"))?;
    Ok((t, Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect()))
}

fn main() -> R<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| -> R<String> {
        a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned().ok_or(format!("missing {k}"))
    };
    let (slice_path, dev_path, out_path) = (opt("--slice")?, opt("--dev")?, opt("--out")?);
    let (slice, slice_sha) = load(&slice_path)?;
    let (dev, dev_sha) = load(&dev_path)?;
    check_rule(&dev)?;
    check_rule(&slice[..slice.len().min(2_000_000)])?;
    let mut lengths = Vec::new();
    for n in CONTEXT_ROWS_MIN_ORDER..=CONTEXT_ROWS_MAX_ORDER {
        let (t, distinct) = tally(&slice, &dev, n);
        let ppm = |x: u64| if t.positions == 0 { 0 } else { x * 1_000_000 / t.positions };
        println!(
            "n={n} positions={} unseen={} both_collided={} ({} ppm) probe0={} probe1={} distinct_slice_windows={distinct}",
            t.positions, t.unseen, t.both_collided, ppm(t.both_collided), t.probe_collided[0], t.probe_collided[1]
        );
        lengths.push(serde_json::json!({
            "n": n,
            "distinct_slice_windows": distinct,
            "rows_in_block": CONTEXT_ROWS_BLOCK_ROWS,
            "dev_input_positions_with_window": t.positions,
            "window_absent_from_slice": t.unseen,
            "probe_collided": t.probe_collided,
            "both_probes_collided": t.both_collided,
            "both_probes_collided_ppm": ppm(t.both_collided),
            "both_probes_collided_and_absent_from_slice": t.both_collided_unseen,
        }));
    }
    let doc = serde_json::json!({
        "tool": "claude508-collide",
        "slice": { "path": slice_path, "sha256": slice_sha, "tokens": slice.len() },
        "dev": { "path": dev_path, "sha256": dev_sha, "tokens": dev.len() },
        "rule": "collided at a probe: another slice window of the same length has the same row and a larger slice count",
        "lengths": lengths,
    });
    std::fs::write(&out_path, serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())? + "\n")
        .map_err(|e| format!("{out_path}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_rule_is_the_models_and_counts_are_by_hand() {
        let s: Vec<u16> = vec![0, 5, 6, 7, 0, 5, 6, 0, 0, 9, 5, 6, 7, 8];
        check_rule(&s).unwrap();
        let c2 = count_codes(window_codes(&s, 2).into_iter().flatten().collect());
        let get = |w: &[u16]| c2.iter().find(|&&(c, _)| c == window_code(w)).map_or(0, |x| x.1);
        assert_eq!(get(&[0, 5]), 2);
        assert_eq!(get(&[5, 6]), 3);
        assert_eq!(get(&[6, 7]), 2);
        assert_eq!(get(&[6, 0]), 0, "a window never ends on a start token");
        assert_eq!(get(&[0, 0]), 0);
        assert_eq!(get(&[0, 9]), 1);
        // With far fewer windows than rows nothing collides, and every dev window in the slice
        // is its row's holder; the last token of a record is not an input position.
        let dev: Vec<u16> = vec![0, 5, 6, 7, 0, 5, 4];
        let (t, _) = tally(&s, &dev, 2);
        assert_eq!(t.positions, 3); // (0,5), (5,6) of record one; (0,5) of record two
        assert_eq!((t.unseen, t.both_collided), (0, 0));
        let (t3, _) = tally(&s, &dev, 3);
        assert_eq!(t3.positions, 1); // (0,5,6); (5,6,7) and (0,5,4) end their records
    }

    #[test]
    fn a_forced_collision_is_counted_only_against_a_more_frequent_window() {
        // Find two two-token windows that share both rows by brute force over a small block
        // is unlikely; instead test the rule through `tally` with a synthetic holder: the slice
        // holds window A many times; the dev window B is absent from the slice. B collides at a
        // probe exactly when its row there is A's.
        let a = [1u16, 2];
        let slice: Vec<u16> = std::iter::repeat([0u16, 1, 2]).take(5).flatten().collect();
        let mut hits = [0u64; 2];
        let mut found = 0;
        'outer: for x in 1..4096u16 {
            for y in 1..4096u16 {
                let b = [x, y];
                if b == a { continue; }
                for p in 0..2 {
                    if row_of_code(window_code(&b), 2, p) == row_of_code(window_code(&a), 2, p) {
                        let dev = vec![0u16, 7, x, y, 3];
                        let (t, _) = tally(&slice, &dev, 2);
                        assert_eq!(t.probe_collided[p], 1, "window {b:?} probe {p}");
                        hits[p] += 1;
                        found += 1;
                        if found >= 4 { break 'outer; }
                    }
                }
            }
        }
        assert!(found >= 4 && hits[0] + hits[1] == found);
        // The holder itself never collides, however rare the dev window.
        let (t, _) = tally(&slice, &[0, 1, 2, 3], 2);
        assert_eq!(t.probe_collided, [0, 0]);
    }
}
