use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::{BufWriter, Write},
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const FIT_SHA: &str = "fbfde469574bf186ce48c2c0e691bb2fb429cbb6342c4696231f0fe6672fc8f5";
const DEV_SHA: &str = "dd98e4685cb855eb70e6610698083cc3df0f21e95bc713c1663225c00b6ae718";
const GUARD_SHA: &str = "31668f0d00cde23891d0344d1202e34525c1a44bb9ac07cf74187fc200c11741";
const CAP: usize = 8;
const EOS: u16 = 1;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    InvalidBos,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Short,
    Long,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Source {
    messages_sha256: String,
    prefix_u16le_sha256: String,
    token_index: usize,
    token_id: u16,
    byte_start: usize,
    byte_end: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Capture {
    id: usize,
    pair_id: Option<usize>,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    stop: Stop,
    response_bytes: Vec<u8>,
    state_boundaries: Vec<Boundary>,
    vocabulary_proposal: u16,
    first_self_fed_next_token: Option<u16>,
    copy_source: Option<Source>,
    source_action: String,
}

#[derive(Clone, Debug, Deserialize)]
struct Truth {
    case_id: usize,
    pair_id: usize,
    mode: Mode,
    answer_text: String,
    answer_ids: Vec<u16>,
    source_token_start: usize,
    source_token_end: usize,
    source_byte_start: usize,
    source_byte_end: usize,
    opening_ids: Vec<u16>,
    descriptor_ids: Vec<u16>,
    eos_id: u16,
    relation: usize,
    instruction: usize,
    person: usize,
    reverse_fact_order: usize,
    color_assignment: usize,
}

impl Truth {
    fn factors(&self) -> [usize; 5] {
        [
            self.relation,
            self.instruction,
            self.person,
            self.reverse_fact_order,
            self.color_assignment,
        ]
    }

    fn check(&self) -> Result<()> {
        let content = match self.mode {
            Mode::Short => self.opening_ids.clone(),
            Mode::Long => [self.opening_ids.as_slice(), self.descriptor_ids.as_slice()].concat(),
        };
        require(
            matches!(self.opening_ids.as_slice(), [677] | [924])
                && !self.descriptor_ids.is_empty()
                && self.eos_id == EOS
                && self.answer_ids == [content.as_slice(), &[EOS]].concat()
                && self.answer_ids.len() <= CAP
                && self.source_token_end.checked_sub(self.source_token_start) == Some(1)
                && self.source_byte_start < self.source_byte_end
                && self.factors().iter().all(|&factor| factor <= 1),
            "invalid registered truth row",
        )
    }
}

#[derive(Deserialize)]
struct GuardTruth {
    id: usize,
    pair: usize,
    domain: String,
    reference: String,
    expected: Vec<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct FirstWrong {
    index: usize,
    expected: Option<u16>,
    actual: Option<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Outcome {
    exact: bool,
    matching_opening: bool,
    next_id_exact: Option<bool>,
    next_action_exact: Option<bool>,
    next_is_eos: Option<bool>,
    next_is_lexical: Option<bool>,
    first_wrong: Option<FirstWrong>,
}

fn require(ok: bool, detail: impl Into<String>) -> Result<()> {
    if !ok {
        return Err(detail.into().into());
    }
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn is_sha(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn load_jsonl<T: DeserializeOwned>(
    path: &Path,
    expected: Option<&str>,
) -> Result<(Vec<T>, String)> {
    let bytes = fs::read(path)?;
    let digest = sha(&bytes);
    require(
        expected.is_none_or(|value| digest == value),
        format!("digest mismatch at {}", path.display()),
    )?;
    let rows = std::str::from_utf8(&bytes)?
        .lines()
        .enumerate()
        .map(|(index, row)| {
            serde_json::from_str(row)
                .map_err(|error| format!("{}:{}: {error}", path.display(), index + 1).into())
        })
        .collect::<Result<Vec<_>>>()?;
    Ok((rows, digest))
}

fn grade(actual: &Capture, expected: &[u16]) -> Outcome {
    let observed = &actual.emitted;
    let first_wrong = (0..observed.len().max(expected.len())).find_map(|index| {
        let expected = expected.get(index).copied();
        let actual = observed.get(index).copied();
        (expected != actual).then_some(FirstWrong {
            index,
            expected,
            actual,
        })
    });
    let matching_opening = observed.first() == expected.first();
    let next = observed.get(1).copied();
    let next_is_eos = next == Some(EOS);
    let next_is_lexical = next.is_some_and(|id| id > EOS);
    Outcome {
        exact: first_wrong.is_none() && actual.stop == Stop::Eos,
        matching_opening,
        next_id_exact: matching_opening.then(|| expected.get(1) == next.as_ref()),
        next_action_exact: matching_opening.then(|| {
            if expected.get(1) == Some(&EOS) {
                next_is_eos
            } else {
                next_is_lexical
            }
        }),
        next_is_eos: matching_opening.then_some(next_is_eos),
        next_is_lexical: matching_opening.then_some(next_is_lexical),
        first_wrong,
    }
}

fn check_capture(row: &Capture, truth: Option<&Truth>, supplied: bool) -> Result<()> {
    let terminal = match row.stop {
        Stop::Eos if row.emitted.last() == Some(&EOS) => 1,
        Stop::InvalidBos if row.emitted.last() == Some(&0) => 1,
        Stop::Cap if row.emitted.len() == CAP => 0,
        _ => return Err(format!("malformed stop at case {}", row.id).into()),
    };
    let start = row
        .state_boundaries
        .first()
        .ok_or("missing prefix state")?
        .tokens_seen;
    let content = &row.emitted[..row.emitted.len() - terminal];
    require(
        !row.emitted.is_empty()
            && row.emitted.len() <= CAP
            && content.iter().all(|id| (2..4096).contains(id))
            && row.first_self_fed_next_token == row.emitted.get(1).copied()
            && row.vocabulary_proposal < 4096
            && is_sha(&row.prefix_u16le_sha256)
            && row.state_boundaries.iter().map(|b| b.tokens_seen).eq(start
                ..=start
                    .checked_add(content.len())
                    .ok_or("state boundary overflow")?)
            && row
                .state_boundaries
                .iter()
                .all(|b| is_sha(&b.carry_i32le_sha256) && is_sha(&b.shift_hist_i32le_sha256)),
        format!(
            "malformed emitted or recurrent-state tape at case {}",
            row.id
        ),
    )?;
    let copy_ok = match (supplied, truth, row.copy_source.as_ref()) {
        (true, Some(t), Some(source)) => {
            row.source_action == "copy"
                && source.prefix_u16le_sha256 == row.prefix_u16le_sha256
                && is_sha(&source.messages_sha256)
                && source.token_index == t.source_token_start
                && source.token_id == t.opening_ids[0]
                && source.byte_start == t.source_byte_start
                && source.byte_end == t.source_byte_end
                && row.emitted.first() == Some(&source.token_id)
        }
        (false, _, None) => {
            row.source_action == "absent" && row.emitted.first() == Some(&row.vocabulary_proposal)
        }
        _ => false,
    };
    require(
        copy_ok,
        format!("opening intervention drift at case {}", row.id),
    )
}

fn truth_index(rows: &[Truth], base: usize) -> Result<BTreeMap<usize, &Truth>> {
    let mut by_id = BTreeMap::new();
    let mut by_pair: BTreeMap<usize, Vec<&Truth>> = BTreeMap::new();
    for row in rows {
        row.check()?;
        require(
            by_id.insert(row.case_id, row).is_none(),
            "duplicate truth case",
        )?;
        by_pair.entry(row.pair_id).or_default().push(row);
    }
    require(
        by_id.keys().copied().eq(base..base + 64),
        "truth cases do not conserve split",
    )?;
    require(
        by_pair.keys().copied().eq(base / 2..base / 2 + 32),
        "truth pairs do not conserve split",
    )?;
    let mut cells = BTreeSet::new();
    for two in by_pair.values() {
        let [a, b] = two.as_slice() else {
            return Err("incomplete truth pair".into());
        };
        require(
            a.mode != b.mode
                && a.factors() == b.factors()
                && a.opening_ids == b.opening_ids
                && a.descriptor_ids == b.descriptor_ids
                && a.source_token_start == b.source_token_start
                && a.source_byte_start == b.source_byte_start
                && a.source_byte_end == b.source_byte_end
                && cells.insert(a.factors()),
            "paired truth does not conserve source, opening, and factorial cell",
        )?;
    }
    Ok(by_id)
}

fn paired_tapes(
    ordinary: &Path,
    physical: &Path,
    name: &str,
) -> Result<(BTreeMap<usize, Capture>, Value)> {
    let mut output = BTreeMap::new();
    let file = format!("{name}.jsonl");
    let (a, a_sha) = load_jsonl::<Capture>(&ordinary.join(&file), None)?;
    let (b, b_sha) = load_jsonl::<Capture>(&physical.join(&file), None)?;
    let mut device = BTreeMap::new();
    for row in b {
        let id = row.id;
        require(
            device.insert(id, row).is_none(),
            format!("duplicate physical case {id} in {name}"),
        )?;
    }
    for row in a {
        let id = row.id;
        require(
            device.remove(&id) == Some(row.clone()),
            format!("ordinary/physical parity mismatch in {name} case {id}"),
        )?;
        require(
            output.insert(id, row).is_none(),
            format!("duplicate ordinary case {id} in {name}"),
        )?;
    }
    require(device.is_empty(), format!("extra physical cases in {name}"))?;
    Ok((
        output,
        json!({ "ordinary_sha256": a_sha, "physical_sha256": b_sha }),
    ))
}

#[derive(Default, Serialize)]
struct Counts {
    rows: usize,
    pairs: usize,
    exact_rows: usize,
    exact_pairs: usize,
    matching_opening: usize,
    next_id_exact_given_matching_opening: usize,
    next_action_exact_given_matching_opening: usize,
    expected_eos_given_matching_opening: usize,
    emitted_eos_when_expected_given_matching_opening: usize,
    expected_continuation_given_matching_opening: usize,
    any_continuation_when_expected_given_matching_opening: usize,
    exact_continuation_when_expected_given_matching_opening: usize,
    caps: usize,
    first_wrong_index: BTreeMap<usize, usize>,
    #[serde(skip)]
    pair_hits: BTreeMap<usize, (usize, usize)>,
}

impl Counts {
    fn add(&mut self, pair: usize, expected: &[u16], actual: &Capture, outcome: Outcome) {
        self.rows += 1;
        self.exact_rows += usize::from(outcome.exact);
        self.matching_opening += usize::from(outcome.matching_opening);
        self.next_id_exact_given_matching_opening +=
            usize::from(outcome.next_id_exact == Some(true));
        self.next_action_exact_given_matching_opening +=
            usize::from(outcome.next_action_exact == Some(true));
        if outcome.matching_opening {
            match expected.get(1) {
                Some(&EOS) => {
                    self.expected_eos_given_matching_opening += 1;
                    self.emitted_eos_when_expected_given_matching_opening +=
                        usize::from(outcome.next_is_eos == Some(true));
                }
                Some(_) => {
                    self.expected_continuation_given_matching_opening += 1;
                    self.any_continuation_when_expected_given_matching_opening +=
                        usize::from(outcome.next_is_lexical == Some(true));
                    self.exact_continuation_when_expected_given_matching_opening +=
                        usize::from(outcome.next_id_exact == Some(true));
                }
                None => {}
            }
        }
        self.caps += usize::from(actual.stop == Stop::Cap);
        if let Some(wrong) = outcome.first_wrong {
            *self.first_wrong_index.entry(wrong.index).or_default() += 1;
        }
        let (seen, exact) = self.pair_hits.entry(pair).or_default();
        *seen += 1;
        *exact += usize::from(outcome.exact);
    }

    fn finish(&mut self) {
        self.pairs = self
            .pair_hits
            .values()
            .filter(|(seen, _)| *seen == 2)
            .count();
        self.exact_pairs = self
            .pair_hits
            .values()
            .filter(|(_, exact)| *exact == 2)
            .count();
    }
}

fn score_split(
    tape: &BTreeMap<usize, Capture>,
    truth: &BTreeMap<usize, &Truth>,
    supplied: bool,
    records: &mut Vec<Value>,
    name: &str,
) -> Result<Value> {
    require(
        tape.keys().eq(truth.keys()),
        format!("case conservation failed for {name}"),
    )?;
    let mut strata = BTreeMap::<String, Counts>::new();
    let mut fact_swaps = BTreeMap::<[usize; 4], (usize, usize)>::new();
    for (&id, actual) in tape {
        let target = truth[&id];
        require(
            actual.pair_id == Some(target.pair_id),
            format!("pair mismatch for {name} case {id}"),
        )?;
        check_capture(actual, Some(target), supplied)?;
        let outcome = grade(actual, &target.answer_ids);
        let mode = match target.mode {
            Mode::Short => "short",
            Mode::Long => "long",
        };
        let color = match target.opening_ids.as_slice() {
            [677] => "red",
            [924] => "blue",
            _ => return Err("unknown opening color".into()),
        };
        let assignment = target.color_assignment;
        let swap = fact_swaps
            .entry([
                target.relation,
                target.instruction,
                target.person,
                target.reverse_fact_order,
            ])
            .or_default();
        swap.0 += 1;
        swap.1 += usize::from(outcome.exact);
        let labels = [
            "all".into(),
            format!("mode/{mode}"),
            format!("color/{color}"),
            format!("assignment/{assignment}"),
            format!("color_assignment/{color}/{assignment}"),
            format!("mode_color_assignment/{mode}/{color}/{assignment}"),
            format!("relation/{}", target.relation),
            format!("instruction/{}", target.instruction),
            format!("person/{}", target.person),
            format!("reverse_fact_order/{}", target.reverse_fact_order),
        ];
        for label in labels {
            strata.entry(label).or_default().add(
                target.pair_id,
                &target.answer_ids,
                actual,
                outcome,
            );
        }
        records.push(json!({
            "tape": name,
            "capture": actual,
            "grade": outcome,
            "mode": target.mode,
            "color": color,
            "factors": target.factors(),
            "answer_text": target.answer_text,
            "answer_ids": target.answer_ids,
        }));
    }
    strata.values_mut().for_each(Counts::finish);
    require(
        fact_swaps.len() == 16 && fact_swaps.values().all(|(rows, _)| *rows == 4),
        "factual assignment switch groups do not conserve rows",
    )?;
    Ok(json!({
        "strata": strata,
        "factual_assignment_switches": fact_swaps.len(),
        "fully_exact_factual_assignment_switches": fact_swaps.values().filter(|(_, hits)| *hits == 4).count(),
    }))
}

fn score_guard(
    tape: &BTreeMap<usize, Capture>,
    truth: &BTreeMap<usize, GuardTruth>,
    records: &mut Vec<Value>,
    name: &str,
) -> Result<BTreeMap<String, Counts>> {
    require(
        tape.keys().eq(truth.keys()),
        format!("guard case conservation failed for {name}"),
    )?;
    let mut domains = BTreeMap::<String, Counts>::new();
    for (&id, actual) in tape {
        let target = &truth[&id];
        require(
            actual.pair_id.is_none(),
            "guard captures must not carry grader pair assignments",
        )?;
        check_capture(actual, None, false)?;
        let outcome = grade(actual, &target.expected);
        domains.entry(target.domain.clone()).or_default().add(
            target.pair,
            &target.expected,
            actual,
            outcome,
        );
        records.push(json!({
            "tape": name,
            "capture": actual,
            "grade": outcome,
            "domain": target.domain,
            "pair_id": target.pair,
            "answer_text": target.reference,
            "answer_ids": target.expected,
        }));
    }
    for counts in domains.values_mut() {
        counts.finish();
        require(
            counts.rows == 32 && counts.pairs == 16,
            "guard domain conservation failed",
        )?;
    }
    require(
        domains.contains_key("squad_train") && domains.contains_key("synthetic"),
        "unexpected guard domains",
    )?;
    Ok(domains)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [fit_path, dev_path, guard_path, ordinary, physical, output] = args.as_slice() else {
        return Err("usage: v4-finality-grade FIT_TRUTH DEV_TRUTH GUARD_4398_TRUTH ORDINARY_DIR PHYSICAL_DIR NEW_OUTPUT_DIR".into());
    };
    let (fit, _) = load_jsonl::<Truth>(Path::new(fit_path), Some(FIT_SHA))?;
    let (dev, _) = load_jsonl::<Truth>(Path::new(dev_path), Some(DEV_SHA))?;
    let (guard, _) = load_jsonl::<GuardTruth>(Path::new(guard_path), Some(GUARD_SHA))?;
    let fit = truth_index(&fit, 0)?;
    let dev = truth_index(&dev, 64)?;
    require(guard.len() == 64, "wrong archived guard truth count")?;
    let guard: BTreeMap<_, _> = guard.into_iter().map(|row| (row.id, row)).collect();
    require(
        guard.keys().copied().eq(0..64),
        "guard truth cases do not conserve roster",
    )?;
    let mut per_reply = Vec::new();
    let mut summary = BTreeMap::new();
    let mut prefixes = BTreeMap::new();
    for checkpoint in ["frozen", "true", "exchanged"] {
        for (cohort, truth) in [("fit", &fit), ("dev", &dev)] {
            let mut stock_openings = BTreeMap::new();
            for action in ["unassisted", "supplied"] {
                let stem = format!("{checkpoint}-{cohort}-{action}");
                let (tape, pins) = paired_tapes(Path::new(ordinary), Path::new(physical), &stem)?;
                check_prefixes(&mut prefixes, cohort, &tape)?;
                for (&id, row) in &tape {
                    let stock = (
                        row.vocabulary_proposal,
                        row.state_boundaries.first().cloned(),
                    );
                    if action == "unassisted" {
                        stock_openings.insert(id, stock);
                    } else {
                        require(
                            stock_openings.get(&id) == Some(&stock),
                            format!("supplied opening changed the stock proposal or prefix state for {stem} case {id}"),
                        )?;
                    }
                }
                let score = score_split(&tape, truth, action == "supplied", &mut per_reply, &stem)?;
                summary.insert(stem, json!({"tapes": pins, "scores": score}));
            }
        }
        let stem = format!("{checkpoint}-guard-unassisted");
        let (tape, pins) = paired_tapes(Path::new(ordinary), Path::new(physical), &stem)?;
        check_prefixes(&mut prefixes, "guard", &tape)?;
        let counts = score_guard(&tape, &guard, &mut per_reply, &stem)?;
        summary.insert(stem, json!({"tapes": pins, "domains": counts}));
    }
    require(
        summary.len() == 15 && per_reply.len() == 960,
        "final result conservation failed",
    )?;
    let output = Path::new(output);
    fs::create_dir(output)?;
    let mut file = BufWriter::new(fs::File::create_new(output.join("replies.jsonl"))?);
    for row in per_reply {
        serde_json::to_writer(&mut file, &row)?;
        writeln!(file)?;
    }
    file.flush()?;
    let summary = json!({
        "schema": "uor-r4.4401-grade/1",
        "reply_rows": 960,
        "ordinary_physical_matching_rows": 960,
        "truth_sha256": {"fit": FIT_SHA, "dev": DEV_SHA, "guard": GUARD_SHA},
        "results": summary,
    });
    let mut summary_bytes = serde_json::to_vec_pretty(&summary)?;
    summary_bytes.push(b'\n');
    fs::write(output.join("summary.json"), summary_bytes)?;
    Ok(())
}

fn check_prefixes<'a>(
    prefixes: &mut BTreeMap<(&'a str, usize), String>,
    cohort: &'a str,
    tape: &BTreeMap<usize, Capture>,
) -> Result<()> {
    for (&id, row) in tape {
        let hash = prefixes
            .entry((cohort, id))
            .or_insert_with(|| row.prefix_u16le_sha256.clone());
        require(
            hash == &row.prefix_u16le_sha256,
            format!("prefix drift at {cohort} case {id}"),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: &[u16] = &[677, EOS];
    const LONG: &[u16] = &[677, 283, 47, EOS];
    const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    fn tape(emitted: &[u16], stop: Stop) -> Capture {
        let content_len = emitted.len() - usize::from(stop != Stop::Cap);
        Capture {
            id: 0,
            pair_id: Some(0),
            prefix_u16le_sha256: HASH.into(),
            emitted: emitted.into(),
            stop,
            response_bytes: vec![],
            state_boundaries: (80..=80 + content_len)
                .map(|tokens_seen| Boundary {
                    tokens_seen,
                    carry_i32le_sha256: HASH.into(),
                    shift_hist_i32le_sha256: HASH.into(),
                })
                .collect(),
            vocabulary_proposal: emitted[0],
            first_self_fed_next_token: emitted.get(1).copied(),
            copy_source: None,
            source_action: "absent".into(),
        }
    }

    #[test]
    fn perfect_complete_pair() -> Result<()> {
        let mut counts = Counts::default();
        for expected in [SHORT, LONG] {
            let observed = tape(expected, Stop::Eos);
            check_capture(&observed, None, false)?;
            let outcome = grade(&observed, expected);
            assert!(outcome.exact);
            assert_eq!(outcome.next_id_exact, Some(true));
            assert_eq!(outcome.first_wrong, None);
            counts.add(0, expected, &observed, outcome);
        }
        counts.finish();
        assert_eq!(
            (
                counts.rows,
                counts.pairs,
                counts.exact_rows,
                counts.exact_pairs
            ),
            (2, 1, 2, 1)
        );
        assert_eq!(counts.emitted_eos_when_expected_given_matching_opening, 1);
        assert_eq!(
            counts.exact_continuation_when_expected_given_matching_opening,
            1
        );
        Ok(())
    }

    #[test]
    fn swapped_pair_has_correct_openings_and_wrong_actions() {
        let mut counts = Counts::default();
        for (observed, expected) in [(LONG, SHORT), (SHORT, LONG)] {
            let observed = tape(observed, Stop::Eos);
            let outcome = grade(&observed, expected);
            assert!(!outcome.exact);
            assert!(outcome.matching_opening);
            assert_eq!(outcome.next_id_exact, Some(false));
            assert_eq!(outcome.next_action_exact, Some(false));
            assert_eq!(outcome.first_wrong.map(|wrong| wrong.index), Some(1));
            counts.add(0, expected, &observed, outcome);
        }
        counts.finish();
        assert_eq!(
            (
                counts.matching_opening,
                counts.exact_rows,
                counts.exact_pairs
            ),
            (2, 0, 0)
        );
    }

    #[test]
    fn wrong_descriptor_is_only_a_coarse_continuation_win() {
        let observed = tape(&[677, 893, 47, EOS], Stop::Eos);
        let outcome = grade(&observed, LONG);
        assert!(!outcome.exact);
        assert_eq!(outcome.next_id_exact, Some(false));
        assert_eq!(outcome.next_action_exact, Some(true));
        assert_eq!(
            outcome.first_wrong,
            Some(FirstWrong {
                index: 1,
                expected: Some(283),
                actual: Some(893)
            })
        );
    }

    #[test]
    fn cap_keeps_correct_successor_but_loses_exact_answer() -> Result<()> {
        let observed = tape(&[677, 283, 47, 47, 47, 47, 47, 47], Stop::Cap);
        check_capture(&observed, None, false)?;
        let outcome = grade(&observed, LONG);
        assert!(!outcome.exact);
        assert_eq!(outcome.next_id_exact, Some(true));
        assert_eq!(
            outcome.first_wrong,
            Some(FirstWrong {
                index: 3,
                expected: Some(EOS),
                actual: Some(47)
            })
        );
        assert!(check_capture(&tape(LONG, Stop::Cap), None, false).is_err());
        Ok(())
    }

    #[test]
    fn invalid_bos_after_opening_is_neither_eos_nor_continuation() -> Result<()> {
        let observed = tape(&[677, 0], Stop::InvalidBos);
        check_capture(&observed, None, false)?;
        let outcome = grade(&observed, LONG);
        assert_eq!(outcome.next_id_exact, Some(false));
        assert_eq!(outcome.next_action_exact, Some(false));
        assert_eq!(outcome.next_is_eos, Some(false));
        assert_eq!(outcome.next_is_lexical, Some(false));
        Ok(())
    }

    #[test]
    fn intervention_cannot_enter_an_unassisted_tape() {
        let mut observed = tape(LONG, Stop::Eos);
        observed.source_action = "copy".into();
        assert!(check_capture(&observed, None, false).is_err());
    }
}
