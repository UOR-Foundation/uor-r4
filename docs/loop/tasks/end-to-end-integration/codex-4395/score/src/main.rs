use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::{env, fs, path::Path};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const CAP: usize = 32;
const EOS: u16 = 1;
const ARMS: [&str; 3] = ["frozen", "true", "exchanged"];
const TOKENIZER_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

#[derive(Deserialize)]
struct Roster {
    schema: String,
    pairs: Vec<Pair>,
}

#[derive(Deserialize)]
struct Pair {
    pair: usize,
    a: Reference,
    b: Reference,
}

#[derive(Deserialize)]
struct Reference {
    id: usize,
    prefix: Vec<u16>,
    expected: Vec<u16>,
}

#[derive(Deserialize)]
struct Release {
    schema: String,
    projection_sha256: String,
    chat_sha256: String,
    physical_sha256: String,
    checkpoints: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Captures {
    schema: String,
    release_sha256: String,
    projection_sha256: String,
    checkpoint_sha256: String,
    backend: String,
    backend_sha256: String,
    rows: Vec<Output>,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    InvalidBos,
}

#[derive(PartialEq, Eq, Deserialize)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(PartialEq, Eq, Deserialize)]
struct Output {
    id: usize,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    stop: Stop,
    state_boundaries: Vec<Boundary>,
    response_bytes: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum End {
    NaturalEos,
    Capped,
    MissingEos,
    InvalidEos,
    OverCap,
    InvalidBos,
}

struct RowGrade {
    exact: bool,
    normalized: bool,
    first_wrong: Option<usize>,
}

#[derive(Default, Serialize)]
struct Summary {
    rows: usize,
    pairs: usize,
    exact: usize,
    both_exact: usize,
    normalized: usize,
    both_normalized: usize,
    normalized_only: usize,
    natural_eos: usize,
    capped: usize,
    length_equal: usize,
    prefix_suffix_echo: usize,
    first_wrong_offsets: BTreeMap<usize, usize>,
    expected_id_lengths: BTreeMap<usize, usize>,
    observed_id_lengths: BTreeMap<usize, usize>,
}

fn require(ok: bool, problem: &'static str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(problem.into())
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn prefix_sha(ids: &[u16]) -> String {
    sha(&ids
        .iter()
        .flat_map(|id| id.to_le_bytes())
        .collect::<Vec<_>>())
}

fn decode(tokenizer: &ByteBpeTokenizer, ids: &[u16]) -> Vec<u8> {
    tokenizer.decode_bytes(&ids.iter().map(|&id| u32::from(id)).collect::<Vec<_>>())
}

fn end(ids: &[u16], stop: Stop) -> End {
    if ids.len() > CAP {
        return End::OverCap;
    }
    let first_eos = ids.iter().position(|&id| id == EOS);
    match (stop, first_eos) {
        (Stop::InvalidBos, _) => End::InvalidBos,
        (Stop::Eos, Some(offset)) if offset + 1 == ids.len() => End::NaturalEos,
        (_, Some(_)) => End::InvalidEos,
        (Stop::Cap, None) if ids.len() == CAP => End::Capped,
        _ => End::MissingEos,
    }
}

fn normalize(bytes: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(bytes).ok()?;
    let text = text.trim_end();
    let text = text.trim_end_matches(['.', '!', '?']);
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    text.chars()
        .any(char::is_alphanumeric)
        .then(|| text.to_lowercase())
}

fn score(
    emitted: &[u16],
    stop: Stop,
    observed: &[u8],
    expected: &[u16],
    reference: &[u8],
) -> RowGrade {
    let natural = end(emitted, stop) == End::NaturalEos;
    let first_wrong = emitted
        .iter()
        .zip(expected)
        .position(|(a, b)| a != b)
        .or_else(|| (emitted.len() != expected.len()).then(|| emitted.len().min(expected.len())));
    let exact = natural && first_wrong.is_none() && observed == reference;
    let normalized =
        natural && normalize(observed).is_some_and(|key| Some(key) == normalize(reference));
    RowGrade {
        exact,
        normalized,
        first_wrong,
    }
}

fn read_capture(
    root: &Path,
    arm: &str,
    release: &Release,
    pin: &str,
    ordinary: bool,
) -> Result<BTreeMap<usize, Output>> {
    let capture: Captures =
        serde_json::from_slice(&fs::read(root.join(arm).join("capture.json"))?)?;
    let (backend, backend_pin) = if ordinary {
        ("ordinary-uor-chat", &release.chat_sha256)
    } else {
        ("physical-sm89", &release.physical_sha256)
    };
    require(
        capture.schema == "uor-r4.4390-reply-captures/1"
            && capture.release_sha256 == pin
            && capture.projection_sha256 == release.projection_sha256
            && release.checkpoints.get(arm) == Some(&capture.checkpoint_sha256)
            && capture.backend == backend
            && capture.backend_sha256 == *backend_pin,
        "capture provenance mismatch",
    )?;
    let count = capture.rows.len();
    let map: BTreeMap<_, _> = capture.rows.into_iter().map(|row| (row.id, row)).collect();
    require(map.len() == count, "duplicate capture ID")?;
    Ok(map)
}

fn validate_output(row: &Output, expected: &Reference, tokenizer: &ByteBpeTokenizer) -> Result<()> {
    let content = match end(&row.emitted, row.stop) {
        End::NaturalEos => &row.emitted[..row.emitted.len() - 1],
        End::Capped => &row.emitted,
        _ => return Err("invalid capture stop".into()),
    };
    require(
        row.prefix_u16le_sha256 == prefix_sha(&expected.prefix)
            && content
                .iter()
                .all(|&id| id > EOS && usize::from(id) < tokenizer.vocab_size())
            && row.response_bytes == decode(tokenizer, content)
            && row.state_boundaries.len() == content.len() + 1
            && row
                .state_boundaries
                .iter()
                .enumerate()
                .all(|(i, boundary)| {
                    boundary.tokens_seen == expected.prefix.len() + i
                        && valid_sha(&boundary.carry_i32le_sha256)
                        && valid_sha(&boundary.shift_hist_i32le_sha256)
                }),
        "invalid capture prefix, content or state boundary",
    )
}

fn valid_sha(pin: &str) -> bool {
    pin.len() == 64
        && pin
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn reference_bytes(reference: &Reference, tokenizer: &ByteBpeTokenizer) -> Vec<u8> {
    decode(
        tokenizer,
        &reference.expected[..reference.expected.len() - 1],
    )
}

fn validate_roster(roster: &Roster, tokenizer: &ByteBpeTokenizer) -> Result<()> {
    require(
        roster.schema == "uor-v4-full-reply-roster-v1" && roster.pairs.len() == 8,
        "unexpected roster",
    )?;
    let mut row_ids = BTreeSet::new();
    let mut pair_ids = BTreeSet::new();
    for pair in &roster.pairs {
        require(pair_ids.insert(pair.pair), "duplicate pair ID")?;
        for row in [&pair.a, &pair.b] {
            require(
                row_ids.insert(row.id)
                    && row.expected.len() > 1
                    && end(&row.expected, Stop::Eos) == End::NaturalEos
                    && row.expected[..row.expected.len() - 1]
                        .iter()
                        .all(|&id| id > EOS && usize::from(id) < tokenizer.vocab_size())
                    && row.prefix.first() == Some(&0)
                    && row
                        .prefix
                        .iter()
                        .all(|&id| usize::from(id) < tokenizer.vocab_size()),
                "invalid reference labels or prefix",
            )?;
        }
        require(
            pair.a.expected != pair.b.expected,
            "identical paired references",
        )?;
    }
    Ok(())
}

fn report_assignment(
    roster: &Roster,
    capture: &BTreeMap<usize, Output>,
    tokenizer: &ByteBpeTokenizer,
    swap: bool,
) -> Result<Summary> {
    let mut result = Summary::default();
    for pair in &roster.pairs {
        let references = if swap {
            [&pair.b, &pair.a]
        } else {
            [&pair.a, &pair.b]
        };
        let mut both_exact = true;
        let mut both_normalized = true;
        for (row, reference) in [&pair.a, &pair.b].into_iter().zip(references) {
            let observed = capture.get(&row.id).ok_or("missing roster row")?;
            let grade = score(
                &observed.emitted,
                observed.stop,
                &observed.response_bytes,
                &reference.expected,
                &reference_bytes(reference, tokenizer),
            );
            result.rows += 1;
            result.exact += usize::from(grade.exact);
            result.normalized += usize::from(grade.normalized);
            result.normalized_only += usize::from(grade.normalized && !grade.exact);
            result.natural_eos += usize::from(observed.stop == Stop::Eos);
            result.capped += usize::from(observed.stop == Stop::Cap);
            result.length_equal += usize::from(observed.emitted.len() == reference.expected.len());
            let content_len = observed.emitted.len() - usize::from(observed.stop == Stop::Eos);
            result.prefix_suffix_echo += usize::from(
                content_len > 0 && row.prefix.ends_with(&observed.emitted[..content_len]),
            );
            *result
                .expected_id_lengths
                .entry(reference.expected.len())
                .or_default() += 1;
            *result
                .observed_id_lengths
                .entry(observed.emitted.len())
                .or_default() += 1;
            if let Some(offset) = grade.first_wrong {
                *result.first_wrong_offsets.entry(offset).or_default() += 1;
            }
            both_exact &= grade.exact;
            both_normalized &= grade.normalized;
        }
        result.pairs += 1;
        result.both_exact += usize::from(both_exact);
        result.both_normalized += usize::from(both_normalized);
    }
    Ok(result)
}

fn replay_control(roster: &Roster, tokenizer: &ByteBpeTokenizer, swap: bool) -> Result<Summary> {
    let mut outputs = BTreeMap::new();
    for pair in &roster.pairs {
        let references = if swap {
            [&pair.b, &pair.a]
        } else {
            [&pair.a, &pair.b]
        };
        for (prompt, reference) in [&pair.a, &pair.b].into_iter().zip(references) {
            outputs.insert(
                prompt.id,
                Output {
                    id: prompt.id,
                    prefix_u16le_sha256: prefix_sha(&prompt.prefix),
                    emitted: reference.expected.clone(),
                    stop: Stop::Eos,
                    response_bytes: reference_bytes(reference, tokenizer),
                    state_boundaries: vec![],
                },
            );
        }
    }
    report_assignment(roster, &outputs, tokenizer, false)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [roster_path, roster_pin, tokenizer_path, release_path, pin, ordinary_root, physical_root] =
        args.as_slice()
    else {
        return Err("usage: v4-full-reply-score ROSTER ROSTER_SHA TOKENIZER RELEASE RELEASE_SHA ORDINARY_ROOT PHYSICAL_ROOT".into());
    };
    let roster_bytes = fs::read(roster_path)?;
    require(sha(&roster_bytes) == *roster_pin, "roster SHA-256 mismatch")?;
    let roster: Roster = serde_json::from_slice(&roster_bytes)?;
    let tokenizer_bytes = fs::read(tokenizer_path)?;
    require(
        sha(&tokenizer_bytes) == TOKENIZER_SHA,
        "tokenizer SHA-256 mismatch",
    )?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes).ok_or("invalid tokenizer")?;
    validate_roster(&roster, &tokenizer)?;

    let correct = replay_control(&roster, &tokenizer, false)?;
    let swapped = replay_control(&roster, &tokenizer, true)?;
    require(
        correct.exact == 16
            && correct.both_exact == 8
            && correct.normalized == 16
            && swapped.exact == 0
            && swapped.normalized == 0,
        "reference replay controls failed",
    )?;

    let release_bytes = fs::read(release_path)?;
    require(sha(&release_bytes) == *pin, "release SHA-256 mismatch")?;
    let release: Release = serde_json::from_slice(&release_bytes)?;
    require(
        release.schema == "uor-r4.4390-eval-release/1",
        "unexpected capture release schema",
    )?;
    let mut arms = BTreeMap::new();
    for arm in ARMS {
        let ordinary = read_capture(Path::new(ordinary_root), arm, &release, pin, true)?;
        let physical = read_capture(Path::new(physical_root), arm, &release, pin, false)?;
        for expected in roster.pairs.iter().flat_map(|pair| [&pair.a, &pair.b]) {
            let observed = ordinary.get(&expected.id).ok_or("missing ordinary row")?;
            require(
                physical.get(&expected.id) == Some(observed),
                "ordinary and physical capture mismatch",
            )?;
            validate_output(observed, expected, &tokenizer)?;
        }
        arms.insert(
            arm,
            BTreeMap::from([
                (
                    "own",
                    report_assignment(&roster, &ordinary, &tokenizer, false)?,
                ),
                (
                    "partner",
                    report_assignment(&roster, &ordinary, &tokenizer, true)?,
                ),
            ]),
        );
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "schema": "uor-r4.4395-full-reply-grade/1",
            "roster_sha256": roster_pin,
            "release_sha256": pin,
            "ordinary_physical_agreement_rows": roster.pairs.len() * 2 * ARMS.len(),
            "replay_controls": { "correct": correct, "swapped": swapped },
            "arms": arms,
        }))?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_requires_full_original_sequence_and_bytes() {
        let expected = [7, 8, EOS];
        let good = score(
            &expected,
            Stop::Eos,
            b"The answer.",
            &expected,
            b"The answer.",
        );
        assert!(good.exact && good.normalized && good.first_wrong.is_none());

        let alternative = score(
            &[9, EOS],
            Stop::Eos,
            b"  THE\tanswer !  ",
            &expected,
            b"The answer.",
        );
        assert!(!alternative.exact && alternative.normalized);
        assert_eq!(alternative.first_wrong, Some(0));

        let wrong_bytes = score(
            &expected,
            Stop::Eos,
            b"Different",
            &expected,
            b"The answer.",
        );
        assert!(!wrong_bytes.exact && !wrong_bytes.normalized);
    }

    #[test]
    fn distinguishes_natural_eos_cap_and_malformed_stops() {
        let capped = vec![42; CAP];
        let mut final_eos = capped.clone();
        final_eos[CAP - 1] = EOS;
        assert_eq!(end(&final_eos, Stop::Eos), End::NaturalEos);
        assert_eq!(end(&final_eos, Stop::Cap), End::InvalidEos);
        assert_eq!(end(&capped, Stop::Cap), End::Capped);
        assert_eq!(end(&capped, Stop::Eos), End::MissingEos);
        assert_eq!(end(&[7, EOS, 8], Stop::Eos), End::InvalidEos);
        assert_eq!(end(&[7, EOS, EOS], Stop::Eos), End::InvalidEos);
        assert_eq!(end(&[7, 0], Stop::InvalidBos), End::InvalidBos);

        let mut overcap = capped.clone();
        overcap.push(EOS);
        assert_eq!(end(&overcap, Stop::Eos), End::OverCap);
        for (emitted, stop) in [
            (&overcap[..], Stop::Eos),
            (&capped[..], Stop::Cap),
            (&[7][..], Stop::Eos),
            (&[7, EOS, 8][..], Stop::Eos),
        ] {
            let grade = score(emitted, stop, b"Exact bytes", &[7, EOS], b"Exact bytes");
            assert!(!grade.exact && !grade.normalized);
        }
    }

    #[test]
    fn first_wrong_is_zero_based_and_includes_early_or_late_end() {
        for (actual, mismatch) in [
            (&[99, 8, EOS][..], Some(0)),
            (&[7, 99, EOS][..], Some(1)),
            (&[7, EOS][..], Some(1)),
            (&[7, 8, 9, EOS][..], Some(2)),
            (&[7, 8][..], Some(2)),
            (&[7, 8, EOS][..], None),
        ] {
            assert_eq!(
                score(actual, Stop::Eos, b"answer", &[7, 8, EOS], b"answer").first_wrong,
                mismatch
            );
        }
    }

    #[test]
    fn normalization_preserves_content_and_internal_punctuation() {
        for (a, b) in [
            (&b"She did approve."[..], &b"She did not approve."[..]),
            (&b"23."[..], &b"2.3."[..]),
            (&b"re-sign"[..], &b"resign"[..]),
            (&b"Alpha Beta"[..], &b"AlphaBeta"[..]),
        ] {
            assert_ne!(normalize(a), normalize(b));
        }
        assert_eq!(normalize(b"..."), None);
        assert_eq!(normalize(&[255]), None);
    }
}
