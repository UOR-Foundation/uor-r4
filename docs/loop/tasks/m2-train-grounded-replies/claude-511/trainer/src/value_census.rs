//! `value-census` (claude-513): with no model, how often the rare-token spans of the user's
//! earlier messages (a value-side address) hold the value a reply repeats. The question takes no
//! part in the address.

use crate::gate0::{encode_dialog_training, load_tokenizer, Dialog};
use crate::gate0b::session_rows_config;
use crate::{flag_val, read_and_pin, sha256_hex, Res};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub(crate) const TAUS: [u64; 6] = [8, 10, 12, 14, 16, 18];
pub(crate) const GAPS: [usize; 2] = [0, 2];
pub(crate) const CAP: usize = 32;
const GOLD_BITS: u64 = 8;

/// Content ranges of the user messages that start before `p`: after each user marker, up to the
/// next assistant marker (or `p`).
pub(crate) fn user_ranges(toks: &[u16], p: usize, user: &[u16], asst: &[u16]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut open: Option<usize> = None;
    let mut i = 0usize;
    while i < p {
        if toks[i..p].starts_with(user) {
            if let Some(s) = open.take() {
                out.push((s, i));
            }
            i += user.len();
            open = Some(i);
        } else if toks[i..p].starts_with(asst) {
            if let Some(s) = open.take() {
                out.push((s, i));
            }
            i += asst.len();
        } else {
            i += 1;
        }
    }
    if let Some(s) = open {
        out.push((s, p));
    }
    out
}

/// The candidate runs, oldest first: in each user range, maximal stretches whose rare tokens are
/// at most `gap` non-rare tokens apart. The last sentence of the last range is left out.
pub(crate) fn runs(toks: &[u16], ranges: &[(usize, usize)], table: &[u64], tau: u64, gap: usize, stop: u16) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (k, &(s, e)) in ranges.iter().enumerate() {
        let mut e = e;
        if k + 1 == ranges.len() {
            // The question: everything after the last full stop that is not the message's end.
            e = (s..e.saturating_sub(1)).rev().find(|&j| toks[j] == stop).map_or(s, |j| j + 1);
        }
        let mut cur: Option<(usize, usize)> = None;
        for j in s..e {
            if table[toks[j] as usize] >= tau << 20 {
                cur = match cur {
                    Some((a, b)) if j - b <= gap + 1 => Some((a, j)),
                    Some(r) => {
                        out.push(r);
                        Some((j, j))
                    }
                    None => Some((j, j)),
                };
            }
        }
        out.extend(cur);
    }
    out
}

/// The most recent whole runs that fit in `CAP` positions; the flag says a run was dropped.
pub(crate) fn capped(all: &[(usize, usize)]) -> (Vec<(usize, usize)>, bool) {
    let mut kept = Vec::new();
    let mut n = 0usize;
    for &(a, b) in all.iter().rev() {
        if n + (b - a + 1) > CAP {
            return (kept, true);
        }
        n += b - a + 1;
        kept.push((a, b));
    }
    (kept, false)
}

/// The longest run of reply tokens `toks[p..e]` that also sits inside one user range before the
/// reply; the latest such occurrence. `(start, len)` in stream positions.
pub(crate) fn gold_span(toks: &[u16], p: usize, e: usize, ranges: &[(usize, usize)]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for &(s, t) in ranges {
        for a in s..t {
            for r in p..e {
                let mut l = 0usize;
                while a + l < t && r + l < e && toks[a + l] == toks[r + l] {
                    l += 1;
                }
                if l > 0 && best.map_or(true, |(ba, bl)| l > bl || (l == bl && a > ba)) {
                    best = Some((a, l));
                }
            }
        }
    }
    best
}

#[derive(Default, Clone)]
pub(crate) struct Cell {
    replies: u64,
    no_gold: u64,
    start: u64,
    whole: u64,
    sole: u64,
    dropped: u64,
    runs_sum: u64,
    runs_hist: [u64; 5],
    size_sum: u64,
    size_max: u64,
}

pub(crate) fn score(cell: &mut Cell, toks: &[u16], p: usize, e: usize, table: &[u64], tau: u64, gap: usize, stop: u16, ranges: &[(usize, usize)]) {
    cell.replies += 1;
    let gold = gold_span(toks, p, e, ranges).filter(|&(a, l)| (a..a + l).any(|j| table[toks[j] as usize] >= GOLD_BITS << 20));
    let all = runs(toks, ranges, table, tau, gap, stop);
    let size: usize = all.iter().map(|&(a, b)| b - a + 1).sum();
    let (kept, dropped) = capped(&all);
    cell.dropped += u64::from(dropped);
    cell.runs_sum += all.len() as u64;
    cell.runs_hist[all.len().min(4)] += 1;
    cell.size_sum += size as u64;
    cell.size_max = cell.size_max.max(size as u64);
    let Some((a, l)) = gold else {
        cell.no_gold += 1;
        return;
    };
    let inside = |j: usize| kept.iter().any(|&(x, y)| x <= j && j <= y);
    let start = inside(a);
    cell.start += u64::from(start);
    cell.whole += u64::from((a..a + l).all(inside));
    cell.sole += u64::from(start && kept.len() == 1 && !dropped);
}

fn cell_json(c: &Cell) -> Value {
    json!({"replies": c.replies, "no_gold": c.no_gold, "start": c.start, "whole": c.whole, "sole": c.sole,
           "cap_dropped_a_run": c.dropped, "runs_sum": c.runs_sum, "runs_hist_0_1_2_3_4plus": c.runs_hist,
           "set_size_sum": c.size_sum, "set_size_max": c.size_max})
}

pub fn cmd_value_census(args: &[String]) -> Res<()> {
    let path = PathBuf::from(flag_val(args, "--dialogs")?);
    let unigram = PathBuf::from(flag_val(args, "--unigram")?);
    let unigram_pin = flag_val(args, "--unigram-sha256")?;
    let tok = load_tokenizer(&PathBuf::from(flag_val(args, "--tokenizer")?))?;
    let out = PathBuf::from(flag_val(args, "--out")?);
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let ubytes = read_and_pin(&unigram, Some(unigram_pin.as_str()), "unigram counts")?;
    let cfg = session_rows_config(&tok, &ubytes)?;
    let bytes = std::fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
    #[derive(serde::Deserialize)]
    struct DialogFile {
        dialogs: Vec<Dialog>,
    }
    let file: DialogFile = serde_json::from_slice(&bytes).map_err(|e| format!("dialogs: {e}"))?;
    // (tau, gap) -> kind -> cell; kind "ALL" is every reply.
    let mut grid: BTreeMap<(u64, usize), BTreeMap<String, Cell>> = BTreeMap::new();
    let mut examples: Vec<Value> = Vec::new();
    for d in &file.dialogs {
        let (toks, mask) = encode_dialog_training(&tok, d)?;
        let mut i = 1usize;
        while i < toks.len() {
            if mask[i] == 1 && mask[i - 1] == 0 {
                let mut e = i;
                while e + 1 < toks.len() && mask[e + 1] == 1 {
                    e += 1;
                }
                let ranges = user_ranges(&toks, i, &cfg.user_marker, &cfg.assistant_marker);
                for &tau in &TAUS {
                    for &gap in &GAPS {
                        let kinds = grid.entry((tau, gap)).or_default();
                        for k in [d.kind.as_str(), "ALL"] {
                            score(kinds.entry(k.to_owned()).or_default(), &toks, i, e, &cfg.table, tau, gap, cfg.sentence_end, &ranges);
                        }
                    }
                }
                if examples.len() < 24 {
                    let piece = |a: usize, b: usize| tok.decode(&toks[a..b].iter().map(|&x| u32::from(x)).collect::<Vec<u32>>());
                    let gold = gold_span(&toks, i, e, &ranges);
                    let rs = runs(&toks, &ranges, &cfg.table, 12, 2, cfg.sentence_end);
                    examples.push(json!({"id": d.id, "kind": d.kind, "reply": piece(i, e),
                        "gold": gold.map(|(a, l)| piece(a, a + l)),
                        "runs_tau12_gap2": rs.iter().map(|&(a, b)| piece(a, b + 1)).collect::<Vec<String>>(),
                        "bits": toks[i..e].iter().map(|&t| cfg.table[t as usize] >> 20).collect::<Vec<u64>>()}));
                }
                i = e + 1;
            } else {
                i += 1;
            }
        }
    }
    let mut rows = Vec::new();
    for ((tau, gap), kinds) in &grid {
        let a = &kinds["ALL"];
        println!(
            "[value-census] tau {tau} gap {gap} ALL: replies {} no_gold {} start {} whole {} sole {} dropped {} runs_hist {:?} size_mean_x100 {} size_max {}",
            a.replies, a.no_gold, a.start, a.whole, a.sole, a.dropped, a.runs_hist, a.size_sum * 100 / a.replies.max(1), a.size_max
        );
        let per: Vec<String> = kinds.iter().filter(|(k, _)| k.as_str() != "ALL").map(|(k, c)| format!("{k} {}/{}", c.start, c.replies)).collect();
        println!("[value-census] tau {tau} gap {gap} start by kind: {}", per.join(", "));
        let m: serde_json::Map<String, Value> = kinds.iter().map(|(k, c)| (k.clone(), cell_json(c))).collect();
        rows.push(json!({"tau_bits": tau, "gap": gap, "kinds": m}));
    }
    let report = json!({
        "unit": "claude-513", "what": "value-census", "dialogs": path.display().to_string(),
        "dialogs_sha256": sha256_hex(&bytes), "unigram_sha256": sha256_hex(&ubytes),
        "cap": CAP, "gold_bits": GOLD_BITS, "grid": rows, "examples": examples,
    });
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    std::fs::write(&out, text + "\n").map_err(|e| format!("write {}: {e}", out.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// user marker 200, assistant marker 210, full stop 5. Tokens 100.. are rare (20 bits),
    /// the rest common (2 bits).
    fn table() -> Vec<u64> {
        (0..256u64).map(|t| if (100..200).contains(&t) { 20 << 20 } else { 2 << 20 }).collect()
    }

    #[test]
    fn the_set_is_the_stated_spans_and_never_the_question() {
        //                   0    1  2    3    4  5    6  7    8  9    10   11   12
        let toks: Vec<u16> = vec![200, 7, 101, 102, 5, 200, 8, 120, 9, 210, 101, 102, 5];
        let (p, e) = (10, 13);
        let ranges = user_ranges(&toks, p, &[200], &[210]);
        assert_eq!(ranges, vec![(1, 5), (6, 9)]);
        // The second message is one sentence: it is the question and gives no run, rare token or not.
        assert_eq!(runs(&toks, &ranges, &table(), 12, 0, 5), vec![(2, 3)]);
        assert_eq!(gold_span(&toks, p, e, &ranges), Some((2, 3)));
        let mut c = Cell::default();
        score(&mut c, &toks, p, e, &table(), 12, 0, 5, &ranges);
        assert_eq!((c.replies, c.start, c.whole, c.sole, c.no_gold), (1, 1, 0, 1, 0));
        // `whole` is 0 because the gold span ends with the common full stop, outside the run.
    }

    #[test]
    fn a_gap_joins_runs_and_the_cap_drops_the_oldest_whole_run() {
        //                   0    1    2  3  4    5  6  7  8    9
        let toks: Vec<u16> = vec![200, 101, 7, 7, 102, 5, 9, 5, 210, 102];
        let ranges = user_ranges(&toks, 9, &[200], &[210]);
        assert_eq!(runs(&toks, &ranges, &table(), 12, 0, 5), vec![(1, 1), (4, 4)]);
        assert_eq!(runs(&toks, &ranges, &table(), 12, 2, 5), vec![(1, 4)]);
        let many: Vec<(usize, usize)> = (0..5).map(|k| (k * 10, k * 10 + 9)).collect();
        let (kept, dropped) = capped(&many);
        assert!(dropped);
        assert_eq!(kept, vec![(40, 49), (30, 39), (20, 29)]);
        // Two runs, the gold start in the later one: not `sole`.
        let mut c = Cell::default();
        score(&mut c, &toks, 9, 10, &table(), 12, 0, 5, &ranges);
        assert_eq!((c.start, c.sole, c.runs_hist[2]), (1, 0, 1));
    }
}
