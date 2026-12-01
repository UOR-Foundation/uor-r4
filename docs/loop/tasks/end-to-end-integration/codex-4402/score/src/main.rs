use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ARMS: [&str; 3] = ["frozen", "aligned1x", "aligned4x"];
const CAP: usize = 32;
const EOS: u16 = 1;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

#[derive(Deserialize)]
struct Pin {
    sha256: String,
}

#[derive(Deserialize)]
struct ColdRelease {
    schema: String,
    projection: Pin,
    tokenizer: Pin,
    chat: Pin,
    driver: Pin,
    checkpoints: BTreeMap<String, Pin>,
}

#[derive(Deserialize)]
struct TeacherRelease {
    schema: String,
    cold_release_sha256: String,
    truth: Pin,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Projection {
    schema: String,
    tokenizer_sha256: String,
    rows: Vec<Prompt>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prompt {
    id: usize,
    messages: Vec<Turn>,
    prefix: Vec<u16>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct Truth {
    schema: String,
    projection_sha256: String,
    rows: Vec<Reference>,
}

#[derive(Deserialize)]
struct Reference {
    id: usize,
    pair: usize,
    partner_id: usize,
    cohort: String,
    domain: String,
    prefix_u16le_sha256: String,
    original: Vec<u16>,
    exchanged: Vec<u16>,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    InvalidBos,
}

#[derive(PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Output {
    id: usize,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    stop: Stop,
    state_boundaries: Vec<Boundary>,
    response_bytes: Vec<u8>,
}

#[derive(Deserialize)]
struct Teacher {
    schema: String,
    arm: String,
    release_sha256: String,
    cold_release_sha256: String,
    projection_sha256: String,
    checkpoint_sha256: String,
    truth_sha256: String,
    common_history_steps: usize,
    rows: Vec<Probe>,
}

#[derive(Deserialize)]
struct Probe {
    id: usize,
    target_id: usize,
    prefix_u16le_sha256: String,
    expected: Vec<u16>,
    predicted: Vec<u16>,
    target_in_prompt: Vec<bool>,
}

#[derive(Serialize)]
struct NaturalGrade {
    exact: bool,
    first_wrong: Option<usize>,
    early_eos_on_matching_prefix: bool,
    eos_after_lexical_error: bool,
    eos_after_correct_text: bool,
    extra_token_after_correct_text: bool,
    matching_prefix_lexical_steps: usize,
}

#[derive(Default, Serialize)]
struct NaturalTotals {
    rows: usize,
    pairs: usize,
    exact: usize,
    exact_pairs: usize,
    opening_exact: usize,
    survived_to_correct_terminal_boundary: usize,
    natural_eos: usize,
    cap: usize,
    early_eos_on_matching_prefix: usize,
    eos_after_lexical_error: usize,
    eos_after_correct_text: usize,
    extra_token_after_correct_text: usize,
    matching_prefix_lexical_steps: usize,
    first_wrong_offsets: BTreeMap<usize, usize>,
    emitted_lengths: BTreeMap<usize, usize>,
}

#[derive(Default, Serialize)]
struct TeacherTotals {
    lexical_steps: usize,
    lexical_top1: usize,
    opening_steps: usize,
    opening_top1: usize,
    continuation_steps: usize,
    continuation_top1: usize,
    lexical_absent_steps: usize,
    lexical_absent_top1: usize,
    absent_continuation_steps: usize,
    absent_continuation_top1: usize,
    eos_in_lexical_steps: usize,
    correct_eos_steps: usize,
    terminal_steps: usize,
}

fn require(ok: bool, problem: &str) -> Result<()> {
    if !ok {
        return Err(problem.into());
    }
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ids_sha(ids: &[u16]) -> String {
    sha(&ids
        .iter()
        .flat_map(|id| id.to_le_bytes())
        .collect::<Vec<_>>())
}

fn read(path: &Path) -> Result<Vec<u8>> {
    Ok(fs::read(path)?)
}

fn pinned(path: &Path, pin: &str) -> Result<Vec<u8>> {
    let bytes = read(path)?;
    require(
        sha(&bytes) == pin,
        &format!("invalid SHA-256 for {}", path.display()),
    )?;
    Ok(bytes)
}

fn lexical(id: u16) -> bool {
    (2..4096).contains(&id)
}

fn sha_shape(pin: &str) -> bool {
    pin.len() == 64
        && pin
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn decode(tokenizer: &ByteBpeTokenizer, ids: &[u16]) -> Vec<u8> {
    tokenizer.decode_bytes(&ids.iter().map(|&id| u32::from(id)).collect::<Vec<_>>())
}

fn valid_target(ids: &[u16]) -> bool {
    (2..=CAP).contains(&ids.len())
        && ids.last() == Some(&EOS)
        && ids[..ids.len() - 1].iter().all(|&id| lexical(id))
}

fn validate_output(row: &Output, prefix: &[u16], tokenizer: &ByteBpeTokenizer) -> Result<()> {
    let content = match (row.stop, row.emitted.split_last()) {
        (Stop::Eos, Some((&EOS, content))) if row.emitted.len() <= CAP => content,
        (Stop::Cap, _) if row.emitted.len() == CAP => &row.emitted,
        _ => return Err("invalid capture stop".into()),
    };
    require(
        row.prefix_u16le_sha256 == ids_sha(prefix)
            && content.iter().all(|&id| lexical(id))
            && row.response_bytes == decode(tokenizer, content)
            && row.state_boundaries.len() == content.len() + 1
            && row
                .state_boundaries
                .iter()
                .enumerate()
                .all(|(i, boundary)| {
                    boundary.tokens_seen == prefix.len() + i
                        && sha_shape(&boundary.carry_i32le_sha256)
                        && sha_shape(&boundary.shift_hist_i32le_sha256)
                }),
        "invalid capture prefix, lexical IDs, response bytes or state boundaries",
    )
}

fn natural(row: &Output, expected: &[u16]) -> NaturalGrade {
    let lexical_ids = &expected[..expected.len() - 1];
    let eos = row.stop == Stop::Eos;
    let emitted_content = &row.emitted[..row.emitted.len() - usize::from(eos)];
    let matches = lexical_ids
        .iter()
        .zip(emitted_content)
        .take_while(|(a, b)| a == b)
        .count();
    let first_wrong = expected
        .iter()
        .zip(&row.emitted)
        .position(|(a, b)| a != b)
        .or_else(|| {
            (expected.len() != row.emitted.len()).then(|| expected.len().min(row.emitted.len()))
        });
    NaturalGrade {
        exact: eos && first_wrong.is_none(),
        first_wrong,
        early_eos_on_matching_prefix: eos
            && matches == emitted_content.len()
            && matches < lexical_ids.len(),
        eos_after_lexical_error: eos
            && emitted_content != lexical_ids
            && matches != emitted_content.len(),
        eos_after_correct_text: eos && emitted_content == lexical_ids,
        extra_token_after_correct_text: matches == lexical_ids.len()
            && emitted_content.len() > matches,
        matching_prefix_lexical_steps: matches,
    }
}

impl NaturalTotals {
    fn record(&mut self, row: &Output, grade: &NaturalGrade) {
        self.rows += 1;
        self.exact += usize::from(grade.exact);
        self.opening_exact += usize::from(grade.matching_prefix_lexical_steps > 0);
        self.survived_to_correct_terminal_boundary +=
            usize::from(grade.eos_after_correct_text || grade.extra_token_after_correct_text);
        self.natural_eos += usize::from(row.stop == Stop::Eos);
        self.cap += usize::from(row.stop == Stop::Cap);
        self.early_eos_on_matching_prefix += usize::from(grade.early_eos_on_matching_prefix);
        self.eos_after_lexical_error += usize::from(grade.eos_after_lexical_error);
        self.eos_after_correct_text += usize::from(grade.eos_after_correct_text);
        self.extra_token_after_correct_text += usize::from(grade.extra_token_after_correct_text);
        self.matching_prefix_lexical_steps += grade.matching_prefix_lexical_steps;
        *self.emitted_lengths.entry(row.emitted.len()).or_insert(0) += 1;
        if let Some(offset) = grade.first_wrong {
            *self.first_wrong_offsets.entry(offset).or_insert(0) += 1;
        }
    }
}

impl TeacherTotals {
    fn record(&mut self, probe: &Probe) {
        for (offset, ((&expected, &predicted), &visible)) in probe
            .expected
            .iter()
            .zip(&probe.predicted)
            .zip(&probe.target_in_prompt)
            .enumerate()
        {
            let hit = usize::from(expected == predicted);
            if expected == EOS {
                self.terminal_steps += 1;
                self.correct_eos_steps += hit;
                continue;
            }
            self.lexical_steps += 1;
            self.lexical_top1 += hit;
            self.eos_in_lexical_steps += usize::from(predicted == EOS);
            if offset == 0 {
                self.opening_steps += 1;
                self.opening_top1 += hit;
            } else {
                self.continuation_steps += 1;
                self.continuation_top1 += hit;
            }
            if !visible {
                self.lexical_absent_steps += 1;
                self.lexical_absent_top1 += hit;
                if offset != 0 {
                    self.absent_continuation_steps += 1;
                    self.absent_continuation_top1 += hit;
                }
            }
        }
    }
}

fn validate_probe(probe: &Probe, expected: &[u16], prefix: &[u16], row: &Output) -> Result<usize> {
    require(
        probe.expected == expected
            && probe.prefix_u16le_sha256 == row.prefix_u16le_sha256
            && probe.predicted.len() == expected.len()
            && probe.predicted.iter().all(|&id| id == EOS || lexical(id))
            && probe
                .target_in_prompt
                .iter()
                .copied()
                .eq(expected.iter().map(|id| *id != EOS && prefix.contains(id))),
        "invalid teacher reference, prediction or input visibility",
    )?;
    let mut common = 0;
    for ((actual, proposed), gold) in row.emitted.iter().zip(&probe.predicted).zip(expected) {
        require(
            actual == proposed,
            "teacher prediction disagrees on identical free-running history",
        )?;
        common += 1;
        if actual != gold {
            break;
        }
    }
    Ok(common)
}

fn validate_refs<'a>(
    projection: &'a Projection,
    truth: &'a Truth,
    tokenizer: &ByteBpeTokenizer,
) -> Result<(BTreeMap<usize, &'a Prompt>, BTreeMap<usize, &'a Reference>)> {
    require(
        projection.rows.len() == 128 && truth.rows.len() == projection.rows.len(),
        "wrong panel census",
    )?;
    let refs: BTreeMap<_, _> = truth.rows.iter().map(|row| (row.id, row)).collect();
    require(
        refs.keys().copied().eq(0..128) && projection.rows.iter().map(|row| row.id).eq(0..128),
        "missing, duplicated or unsorted row IDs",
    )?;
    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
    let encoder = protocol.bind(tokenizer)?;
    let mut prompts = BTreeMap::new();
    for prompt in &projection.rows {
        let reference = refs[&prompt.id];
        let (cohort, domain) = match prompt.id {
            0..=31 => ("fit", "squad"),
            32..=63 => ("fit", "d87"),
            64..=95 => ("held", "squad"),
            _ => ("held", "d87"),
        };
        let messages: Vec<_> = prompt
            .messages
            .iter()
            .map(|turn| Message {
                role: &turn.role,
                content: &turn.content,
            })
            .collect();
        let encoded = encoder.encode_assistant_prefix(&messages);
        require(
            reference.pair == prompt.id / 2
                && reference.partner_id == prompt.id ^ 1
                && reference.cohort == cohort
                && reference.domain == domain
                && reference.prefix_u16le_sha256 == ids_sha(&prompt.prefix)
                && encoded.emitted_turns == messages.len()
                && encoded.special_token_occurrences == 0
                && encoded
                    .tokens
                    .into_iter()
                    .eq(prompt.prefix.iter().copied().map(u32::from))
                && valid_target(&reference.original)
                && valid_target(&reference.exchanged)
                && reference.original != reference.exchanged
                && refs[&reference.partner_id].original == reference.exchanged,
            "reference pairing, cohort, or role encoding mismatch",
        )?;
        prompts.insert(prompt.id, prompt);
    }
    Ok((prompts, refs))
}

fn read_capture(
    path: &Path,
    release: &ColdRelease,
    pin: &str,
    arm: &str,
    ordinary: bool,
) -> Result<(BTreeMap<usize, Output>, String)> {
    let bytes = read(&path.join(arm).join("capture.json"))?;
    let capture: Captures = serde_json::from_slice(&bytes)?;
    let (backend, binary) = if ordinary {
        ("ordinary-uor-chat", &release.chat)
    } else {
        ("physical-sm89", &release.driver)
    };
    require(
        capture.schema == "uor-r4.4390-reply-captures/1"
            && capture.release_sha256 == pin
            && capture.projection_sha256 == release.projection.sha256
            && capture.backend == backend
            && capture.backend_sha256 == binary.sha256
            && release
                .checkpoints
                .get(arm)
                .is_some_and(|pin| pin.sha256 == capture.checkpoint_sha256),
        "cold capture release or backend mismatch",
    )?;
    let n = capture.rows.len();
    let rows: BTreeMap<_, _> = capture.rows.into_iter().map(|row| (row.id, row)).collect();
    require(
        n == 128 && rows.keys().copied().eq(0..128),
        "wrong capture census",
    )?;
    Ok((rows, sha(&bytes)))
}

fn score(paths: &[&Path; 8], cold_pin: &str, teacher_pin: &str) -> Result<serde_json::Value> {
    let [tok_path, projection_path, truth_path, cold_path, teacher_path, ordinary_root, physical_root, teacher_root] =
        *paths;
    let cold: ColdRelease = serde_json::from_slice(&pinned(cold_path, cold_pin)?)?;
    let teacher_release: TeacherRelease =
        serde_json::from_slice(&pinned(teacher_path, teacher_pin)?)?;
    require(
        cold.schema == "uor-r4.4402-cold-release/1"
            && teacher_release.schema == "uor-r4.4402-teacher-release/1"
            && teacher_release.cold_release_sha256 == cold_pin
            && cold.tokenizer.sha256 == TOKENIZER
            && cold
                .checkpoints
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>()
                == ARMS.into_iter().collect(),
        "wrong terminal-weighting release",
    )?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tok_path, TOKENIZER)?)
        .ok_or("invalid tokenization bytes")?;
    let projection: Projection =
        serde_json::from_slice(&pinned(projection_path, &cold.projection.sha256)?)?;
    let truth: Truth = serde_json::from_slice(&pinned(truth_path, &teacher_release.truth.sha256)?)?;
    require(
        projection.schema == "uor-r4.4402-natural-prefixes/1"
            && projection.tokenizer_sha256 == TOKENIZER
            && truth.schema == "uor-r4.4402-natural-truth/1"
            && truth.projection_sha256 == cold.projection.sha256,
        "invalid blind or truth provenance",
    )?;
    let (prompts, refs) = validate_refs(&projection, &truth, &tokenizer)?;
    let mut arm_scores = BTreeMap::new();
    for arm in ARMS {
        let (ordinary, ordinary_sha) = read_capture(ordinary_root, &cold, cold_pin, arm, true)?;
        let (physical, physical_sha) = read_capture(physical_root, &cold, cold_pin, arm, false)?;
        require(
            ordinary == physical,
            "ordinary and independent physical capture disagree",
        )?;
        let teacher_bytes = read(&teacher_root.join(format!("{arm}.json")))?;
        let teacher: Teacher = serde_json::from_slice(&teacher_bytes)?;
        require(
            teacher.schema == "uor-r4.4402-teacher-trace/1"
                && teacher.arm == arm
                && teacher.release_sha256 == teacher_pin
                && teacher.cold_release_sha256 == cold_pin
                && teacher.checkpoint_sha256 == cold.checkpoints[arm].sha256
                && teacher.projection_sha256 == cold.projection.sha256
                && teacher.truth_sha256 == teacher_release.truth.sha256
                && teacher.rows.len() == 256,
            "teacher trace release or denominator mismatch",
        )?;
        let probes: BTreeMap<_, _> = teacher
            .rows
            .iter()
            .map(|row| ((row.id, row.target_id), row))
            .collect();
        require(probes.len() == 256, "duplicate teacher probe")?;
        let mut natural_groups = BTreeMap::<_, BTreeMap<_, BTreeMap<_, NaturalTotals>>>::new();
        let mut teacher_groups = BTreeMap::<_, BTreeMap<_, BTreeMap<_, TeacherTotals>>>::new();
        let mut outcomes = Vec::new();
        let mut common = 0;
        let mut boundaries = 0;
        for (&id, output) in &ordinary {
            validate_output(output, &prompts[&id].prefix, &tokenizer)?;
            boundaries += output.state_boundaries.len();
        }
        for (&id, output) in &ordinary {
            let reference = refs[&id];
            let prompt = prompts[&id];
            let mut outcomes_by_assignment = BTreeMap::new();
            for (assignment, target_id, gold) in [
                ("original", id, &reference.original),
                ("exchanged", reference.partner_id, &reference.exchanged),
            ] {
                let grade = natural(output, gold);
                let probe = probes.get(&(id, target_id)).ok_or("missing paired probe")?;
                common += validate_probe(probe, gold, &prompt.prefix, output)?;
                let totals = natural_groups
                    .entry(&reference.cohort)
                    .or_default()
                    .entry(&reference.domain)
                    .or_default()
                    .entry(assignment)
                    .or_default();
                totals.record(output, &grade);
                if id < reference.partner_id {
                    let peer = refs[&reference.partner_id];
                    let peer_gold = if assignment == "original" {
                        &peer.original
                    } else {
                        &peer.exchanged
                    };
                    totals.pairs += 1;
                    totals.exact_pairs +=
                        usize::from(grade.exact && natural(&ordinary[&peer.id], peer_gold).exact);
                }
                teacher_groups
                    .entry(&reference.cohort)
                    .or_default()
                    .entry(&reference.domain)
                    .or_default()
                    .entry(assignment)
                    .or_default()
                    .record(probe);
                outcomes_by_assignment.insert(assignment, grade);
            }
            outcomes.push(json!({"id": id, "pair": reference.pair, "cohort": reference.cohort,
                "domain": reference.domain, "stop": output.stop, "emitted_length": output.emitted.len(),
                "assignment": outcomes_by_assignment
            }));
        }
        require(
            common == teacher.common_history_steps,
            "same-history teacher census does not reconcile",
        )?;
        arm_scores.insert(arm, json!({
            "natural": natural_groups, "teacher": teacher_groups, "row_outcomes": outcomes,
            "state_boundaries": boundaries, "teacher_same_history_checks": common,
            "ordinary_sha256": ordinary_sha, "physical_sha256": physical_sha,
            "teacher_sha256": sha(&teacher_bytes), "checkpoint_sha256": cold.checkpoints[arm].sha256
        }));
    }
    Ok(
        json!({"schema":"uor-r4.4402-natural-grade/1", "cold_release_sha256": cold_pin,
        "teacher_release_sha256": teacher_pin, "projection_sha256": cold.projection.sha256,
        "truth_sha256": teacher_release.truth.sha256, "arms": arm_scores}),
    )
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [tok, projection, truth, cold, cold_pin, teacher, teacher_pin, ordinary, physical, probes] =
        args.as_slice()
    else {
        return Err("usage: v4-natural-reply-score TOKENIZER PROJECTION TRUTH COLD_RELEASE COLD_SHA TEACHER_RELEASE TEACHER_SHA ORDINARY_ROOT PHYSICAL_ROOT TEACHER_ROOT".into());
    };
    let paths = [
        tok, projection, truth, cold, teacher, ordinary, physical, probes,
    ]
    .map(Path::new);
    println!(
        "{}",
        serde_json::to_string_pretty(&score(&paths, cold_pin, teacher_pin)?)?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(emitted: &[u16], stop: Stop) -> Output {
        Output {
            id: 0,
            prefix_u16le_sha256: ids_sha(&[0, 12, 14]),
            emitted: emitted.to_vec(),
            stop,
            state_boundaries: Vec::new(),
            response_bytes: Vec::new(),
        }
    }

    #[test]
    fn only_eos_after_the_entire_answer_is_exact() {
        let expected = &[12, 14, 1];
        let exact = natural(&output(expected, Stop::Eos), expected);
        assert!(exact.exact && exact.eos_after_correct_text && exact.first_wrong.is_none());

        let early = natural(&output(&[12, 1], Stop::Eos), expected);
        assert!(early.early_eos_on_matching_prefix && !early.eos_after_lexical_error);
        assert_eq!(early.first_wrong, Some(1));

        let wrong = natural(&output(&[13, 1], Stop::Eos), expected);
        assert!(!wrong.early_eos_on_matching_prefix && wrong.eos_after_lexical_error);
        assert_eq!(wrong.first_wrong, Some(0));

        let long = natural(&output(&[12, 14, 13, 1], Stop::Eos), expected);
        assert!(long.extra_token_after_correct_text && long.eos_after_lexical_error);
        assert_eq!(long.first_wrong, Some(2));

        let capped = natural(&output(&[12, 14], Stop::Cap), expected);
        assert!(!capped.exact && !capped.eos_after_correct_text);
        assert_eq!(capped.first_wrong, Some(2));
    }

    #[test]
    fn partner_assignment_receives_no_credit_for_the_original_answer() {
        let actual = output(&[12, 14, 1], Stop::Eos);
        assert!(natural(&actual, &[12, 14, 1]).exact);
        assert!(!natural(&actual, &[13, 14, 1]).exact);
    }

    #[test]
    fn teacher_verifies_common_history_and_counts_absent_continuations() {
        let prompt = &[0, 12, 14];
        let free = output(&[12, 1], Stop::Eos);
        let mut probe = Probe {
            id: 0,
            target_id: 0,
            prefix_u16le_sha256: free.prefix_u16le_sha256.clone(),
            expected: vec![12, 22, 23, 1],
            predicted: vec![12, 1, 23, 1],
            target_in_prompt: vec![true, false, false, false],
        };
        assert_eq!(
            validate_probe(&probe, &[12, 22, 23, 1], prompt, &free).unwrap(),
            2
        );
        let mut totals = TeacherTotals::default();
        totals.record(&probe);
        assert_eq!(totals.lexical_top1, 2);
        assert_eq!(totals.absent_continuation_top1, 1);
        assert_eq!(totals.absent_continuation_steps, 2);
        assert_eq!(totals.eos_in_lexical_steps, 1);
        assert_eq!(totals.correct_eos_steps, 1);
        probe.target_in_prompt[3] = true;
        assert!(validate_probe(&probe, &[12, 22, 23, 1], prompt, &free).is_err());
        probe.target_in_prompt[3] = false;
        probe.predicted[1] = 22;
        assert!(validate_probe(&probe, &[12, 22, 23, 1], prompt, &free).is_err());
    }
}
