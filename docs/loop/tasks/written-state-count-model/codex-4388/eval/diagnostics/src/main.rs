#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, io, path::Path, process::Command};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CAP: usize = 32;
const TAPE: &str = "6ffd2228957ca42705c17fa995071a8360c5f265b719674f8d0c1990e984e4ee";

#[derive(Deserialize)]
struct Reference {
    id: usize,
    expected: Vec<u16>,
}

#[derive(Deserialize)]
struct Pair {
    id: usize,
    prefix_sha256: String,
    v4: Grade,
    count: Grade,
}

#[derive(Deserialize)]
struct Grade {
    first_wrong: Option<usize>,
    emitted_at_first_wrong: Option<u16>,
    expected_at_first_wrong: Option<u16>,
    exact_ids_eos: bool,
    stop: Stop,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    Miss,
    InvalidBos,
}

#[derive(Deserialize)]
struct Trace {
    emitted_ids: Vec<u16>,
    effective_orders: Vec<usize>,
    winner_counts: Vec<u64>,
    prefix_sha256: String,
    stop: Stop,
}

#[derive(Deserialize)]
struct Complete {
    schema: String,
    pairs_sha256: String,
}

#[derive(Default, Serialize)]
struct PairedOffsets {
    count_later: usize,
    count_earlier: usize,
    same_wrong_offset: usize,
    count_exact_only: usize,
    v4_exact_only: usize,
    both_exact: usize,
}

#[derive(Default, Serialize)]
struct Arm {
    wrong_by_offset: BTreeMap<usize, usize>,
    wrong_emitted_id_at_offset_zero: BTreeMap<u16, usize>,
    no_emitted_id_at_offset_zero: usize,
    no_emitted_id_at_first_wrong: usize,
    eos_id_at_first_wrong: usize,
    exact_no_error: usize,
}

#[derive(Default, Serialize)]
struct Diagnostics {
    rows: usize,
    paired_first_wrong: PairedOffsets,
    v4: Arm,
    count: Arm,
    reference_ids_including_eos_le_cap: usize,
    reference_ids_including_eos_gt_cap: usize,
    count_at_first_wrong: CountDecision,
}

#[derive(Default, Serialize)]
struct CountDecision {
    // Sparse joint histogram indexed by physical suffix depth and retained winner support.
    depth_then_support: BTreeMap<usize, BTreeMap<u64, usize>>,
    no_emitted_id: usize,
    miss_no_emitted_id: usize,
    eos_at_first_wrong: usize,
    exact_no_error: usize,
}

fn need(ok: bool, why: &str) -> Result<()> {
    if !ok {
        return Err(why.into());
    }
    Ok(())
}

fn pin(path: &Path, hash: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    need(
        hex::encode(Sha256::digest(&bytes)) == hash,
        "checksum mismatch",
    )
    .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(bytes)
}

fn first_wrong(ids: &[u16], expected: &[u16]) -> Option<usize> {
    ids.iter()
        .zip(expected)
        .position(|(a, b)| a != b)
        .or_else(|| (ids.len() != expected.len()).then_some(ids.len().min(expected.len())))
}

impl Arm {
    fn add(&mut self, grade: &Grade, expected: &[u16]) -> Result<()> {
        need(
            grade.first_wrong.is_none() == grade.exact_ids_eos,
            "exact/no-error mismatch",
        )?;
        let Some(offset) = grade.first_wrong else {
            need(
                grade.stop == Stop::Eos
                    && grade.expected_at_first_wrong.is_none()
                    && grade.emitted_at_first_wrong.is_none(),
                "exact grade carries an invalid stop or divergence",
            )?;
            self.exact_no_error += 1;
            return Ok(());
        };
        need(
            offset <= CAP
                && grade.expected_at_first_wrong == expected.get(offset).copied()
                && grade.expected_at_first_wrong != grade.emitted_at_first_wrong
                && grade.emitted_at_first_wrong.is_none_or(|id| id < 4096),
            "invalid first-error identity",
        )?;
        *self.wrong_by_offset.entry(offset).or_default() += 1;
        match grade.emitted_at_first_wrong {
            Some(id) => {
                self.eos_id_at_first_wrong += usize::from(id == 1);
                if offset == 0 {
                    *self.wrong_emitted_id_at_offset_zero.entry(id).or_default() += 1;
                }
            }
            None => {
                self.no_emitted_id_at_first_wrong += 1;
                self.no_emitted_id_at_offset_zero += usize::from(offset == 0);
            }
        }
        Ok(())
    }
}

impl Diagnostics {
    fn add(&mut self, pair: &Pair, expected: &[u16], trace: &Trace) -> Result<()> {
        need(
            expected.len() >= 2
                && expected.last() == Some(&1)
                && expected[..expected.len() - 1]
                    .iter()
                    .all(|id| (2..4096).contains(id)),
            "bad reference EOS or content IDs",
        )?;
        let ids = &trace.emitted_ids;
        need(
            ids.len() <= CAP
                && trace.effective_orders.len() == ids.len()
                && trace.winner_counts.len() == ids.len()
                && trace
                    .effective_orders
                    .iter()
                    .all(|depth| [0, 1, 2, 4, 8, 16, 24, 32, 64].contains(depth))
                && trace.winner_counts.iter().all(|&support| support > 0)
                && trace.prefix_sha256 == pair.prefix_sha256
                && trace.stop == pair.count.stop,
            "bad physical/ordinary trace binding",
        )?;
        let content = match trace.stop {
            Stop::Eos => ids.strip_suffix(&[1]).ok_or("missing count EOS")?,
            Stop::Cap if ids.len() == CAP => ids,
            Stop::Miss if ids.len() < CAP => ids,
            _ => return Err("invalid count stop".into()),
        };
        need(
            content.iter().all(|id| (2..4096).contains(id)),
            "invalid count content IDs",
        )?;
        let actual_wrong = first_wrong(ids, expected);
        let wrong_id = actual_wrong.and_then(|offset| ids.get(offset).copied());
        need(
            pair.count.first_wrong == actual_wrong && pair.count.emitted_at_first_wrong == wrong_id,
            "count trace and released grade disagree",
        )?;
        self.v4.add(&pair.v4, expected)?;
        self.count.add(&pair.count, expected)?;
        let paired = &mut self.paired_first_wrong;
        match (pair.v4.first_wrong, actual_wrong) {
            (None, None) => paired.both_exact += 1,
            (Some(_), None) => paired.count_exact_only += 1,
            (None, Some(_)) => paired.v4_exact_only += 1,
            (Some(v4), Some(count)) => match count.cmp(&v4) {
                std::cmp::Ordering::Greater => paired.count_later += 1,
                std::cmp::Ordering::Less => paired.count_earlier += 1,
                std::cmp::Ordering::Equal => paired.same_wrong_offset += 1,
            },
        }
        let decision = &mut self.count_at_first_wrong;
        match (actual_wrong, wrong_id) {
            (None, _) => decision.exact_no_error += 1,
            (Some(_), None) => {
                decision.no_emitted_id += 1;
                decision.miss_no_emitted_id += usize::from(trace.stop == Stop::Miss);
            }
            (Some(offset), Some(id)) => {
                let depth = trace.effective_orders[offset];
                let support = trace.winner_counts[offset];
                *decision
                    .depth_then_support
                    .entry(depth)
                    .or_default()
                    .entry(support)
                    .or_default() += 1;
                decision.eos_at_first_wrong += usize::from(id == 1);
            }
        }
        self.rows += 1;
        self.reference_ids_including_eos_le_cap += usize::from(expected.len() <= CAP);
        self.reference_ids_including_eos_gt_cap += usize::from(expected.len() > CAP);
        Ok(())
    }
}

fn run(
    directory: &Path,
    complete_pin: &str,
    ledger_path: &Path,
    ledger_pin: &str,
    tape: &Path,
) -> Result<Diagnostics> {
    let complete: Complete =
        serde_json::from_slice(&pin(&directory.join("COMPLETE.json"), complete_pin)?)?;
    need(
        complete.schema == "uor-r4.4388-wick-score/1",
        "wrong score schema",
    )?;
    let pairs: Vec<Pair> =
        serde_json::from_slice(&pin(&directory.join("pairs.json"), &complete.pairs_sha256)?)?;
    need(pairs.iter().map(|r| r.id).eq(1..=222), "wrong pair ID set")?;
    let mut trace_pins = BTreeMap::new();
    let ledger = pin(ledger_path, ledger_pin)?;
    for line in std::str::from_utf8(&ledger)?.lines() {
        let (hash, member) = line
            .split_once("  ./")
            .ok_or("invalid score member record")?;
        if let Some(id) = member.strip_suffix("/count-trace.json") {
            need(
                trace_pins.insert(id.parse::<usize>()?, hash).is_none(),
                "duplicate count trace pin",
            )?;
        }
    }
    need(
        trace_pins.keys().copied().eq(1..=222),
        "wrong count trace ID set",
    )?;
    let mut references = BTreeMap::new();
    for line in std::str::from_utf8(&pin(tape, TAPE)?)?.lines() {
        let row: Reference = serde_json::from_str(line)?;
        need(
            references.insert(row.id, row.expected).is_none(),
            "duplicate reference",
        )?;
    }
    need(
        references.keys().copied().eq(1..=222),
        "wrong reference ID set",
    )?;
    let mut report = Diagnostics::default();
    for row in &pairs {
        let trace: Trace = serde_json::from_slice(&pin(
            &directory.join(format!("{:03}/count-trace.json", row.id)),
            trace_pins[&row.id],
        )?)?;
        report
            .add(row, &references[&row.id], &trace)
            .map_err(|e| format!("row {}: {e}", row.id))?;
    }
    Ok(report)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [directory, complete_pin, ledger, ledger_pin, tape] = args.as_slice() else {
        return Err("usage: v4-matched-count-diagnostics SCORE_DIR TRUSTED_SCORE_COMPLETE_SHA SCORE_MEMBERS TRUSTED_LEDGER_SHA REFERENCE_TAPE".into());
    };
    let host = Command::new("hostname").arg("-s").output()?;
    need(
        host.status.success() && host.stdout == b"wick\n",
        "diagnostics requires Wick custody",
    )?;
    let report = run(
        Path::new(directory),
        complete_pin,
        Path::new(ledger),
        ledger_pin,
        Path::new(tape),
    )?;
    serde_json::to_writer(
        io::stdout().lock(),
        &json!({"schema":"uor-r4.4388-diagnostics/1","score_complete_sha256":complete_pin,"score_members_sha256":ledger_pin,"diagnostics":report}),
    )?;
    println!();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grade(ids: &[u16], stop: Stop, expected: &[u16]) -> Grade {
        let first_wrong = first_wrong(ids, expected);
        Grade {
            first_wrong,
            emitted_at_first_wrong: first_wrong.and_then(|offset| ids.get(offset).copied()),
            expected_at_first_wrong: first_wrong.and_then(|offset| expected.get(offset).copied()),
            exact_ids_eos: first_wrong.is_none() && stop == Stop::Eos,
            stop,
        }
    }

    fn add(
        output: &mut Diagnostics,
        expected: &[u16],
        v4: (&[u16], Stop),
        count: (&[u16], Stop),
        depth: usize,
        support: u64,
    ) -> Result<()> {
        let pair = Pair {
            id: 1,
            prefix_sha256: "fixture".to_owned(),
            v4: grade(v4.0, v4.1, expected),
            count: grade(count.0, count.1, expected),
        };
        let trace = Trace {
            emitted_ids: count.0.to_vec(),
            effective_orders: vec![depth; count.0.len()],
            winner_counts: vec![support; count.0.len()],
            prefix_sha256: "fixture".to_owned(),
            stop: count.1,
        };
        output.add(&pair, expected, &trace)
    }

    #[test]
    fn partitions_paired_offsets_and_first_decisions() -> Result<()> {
        let g = &[5, 6, 1];
        let exact = (g.as_slice(), Stop::Eos);
        let open = (&[7, 1][..], Stop::Eos);
        let late = (&[5, 8, 1][..], Stop::Eos);
        let early_eos = (&[1][..], Stop::Eos);
        let miss = (&[][..], Stop::Miss);
        let mut output = Diagnostics::default();
        add(&mut output, g, open, late, 4, 2)?;
        add(&mut output, g, late, early_eos, 0, 9)?;
        add(&mut output, g, open, miss, 0, 0)?;
        add(&mut output, g, open, exact, 2, 3)?;
        add(&mut output, g, exact, open, 4, 2)?;
        add(&mut output, g, exact, exact, 8, 1)?;
        assert_eq!(
            serde_json::to_value(output.paired_first_wrong)?,
            json!({
                "count_later":1,"count_earlier":1,"same_wrong_offset":1,
                "count_exact_only":1,"v4_exact_only":1,"both_exact":1
            })
        );
        assert_eq!(output.reference_ids_including_eos_le_cap, 6);
        assert_eq!(output.v4.wrong_emitted_id_at_offset_zero[&7], 3);
        assert_eq!(output.count.wrong_emitted_id_at_offset_zero[&1], 1);
        assert_eq!(output.count.wrong_emitted_id_at_offset_zero[&7], 1);
        assert_eq!(output.count.no_emitted_id_at_offset_zero, 1);
        assert_eq!(output.count_at_first_wrong.miss_no_emitted_id, 1);
        assert_eq!(output.count_at_first_wrong.eos_at_first_wrong, 1);
        assert_eq!(output.count_at_first_wrong.exact_no_error, 2);
        assert_eq!(output.count_at_first_wrong.depth_then_support[&4][&2], 2);
        Ok(())
    }

    #[test]
    fn distinguishes_cap_censoring_from_miss_and_counts_eos_in_reference_length() -> Result<()> {
        let cap = vec![8; CAP];
        let mut at_cap = vec![8; CAP - 1];
        at_cap.push(1);
        let mut over_cap = cap.clone();
        over_cap.push(1);
        let mut output = Diagnostics::default();
        add(
            &mut output,
            &at_cap,
            (&cap, Stop::Cap),
            (&at_cap, Stop::Eos),
            64,
            1,
        )?;
        add(
            &mut output,
            &over_cap,
            (&cap, Stop::Cap),
            (&cap, Stop::Cap),
            64,
            1,
        )?;
        assert_eq!(output.reference_ids_including_eos_le_cap, 1);
        assert_eq!(output.reference_ids_including_eos_gt_cap, 1);
        assert_eq!(output.count.wrong_by_offset[&CAP], 1);
        assert_eq!(output.count_at_first_wrong.no_emitted_id, 1);
        assert_eq!(output.count_at_first_wrong.miss_no_emitted_id, 0);
        Ok(())
    }

    #[test]
    fn refuses_inconsistent_count_trace() {
        let g = [5, 1];
        let pair = Pair {
            id: 1,
            prefix_sha256: "fixture".to_owned(),
            v4: grade(&g, Stop::Eos, &g),
            count: grade(&g, Stop::Eos, &g),
        };
        let mut trace = Trace {
            emitted_ids: vec![5, 1],
            effective_orders: vec![4, 4],
            winner_counts: vec![0, 1],
            prefix_sha256: "fixture".to_owned(),
            stop: Stop::Eos,
        };
        assert!(Diagnostics::default().add(&pair, &g, &trace).is_err());
        trace.winner_counts[0] = 1;
        trace.emitted_ids[0] = 8;
        assert!(Diagnostics::default().add(&pair, &g, &trace).is_err());
    }
}
