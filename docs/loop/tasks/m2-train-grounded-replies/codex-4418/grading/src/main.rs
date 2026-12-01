#![forbid(unsafe_code)]

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CAP: usize = 32;
const FIT_PAIRS: [usize; 2] = [2, 7];
const SEEDS: [u64; 2] = [441600, 441601];
const FROZEN_SEED: u64 = SEEDS[0];
const EOS: u16 = 1;
const VOCAB: u16 = 4096;
const ARTIFACT_SHA256: &str = "e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776";
const ARTIFACT_BYTES: usize = 3_987_940_843;
const TOKENIZER_BYTES: usize = 265_393;
const BUNDLE_BYTES: usize = 66_160;
const TOKENIZER_SHA256: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct RoleMessage {
    role: String,
    content: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    id: String,
    messages: Vec<RoleMessage>,
    prefix_ids: Vec<u16>,
    prefix_sha256: String,
    user_bounds: [usize; 2],
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
enum Variant {
    Original,
    ConstructedEdit,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Truth {
    id: String,
    case_id: String,
    variant: Variant,
    pair: usize,
    supported: bool,
    target_ids: Vec<u16>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
enum Arm {
    Frozen,
    Masked,
    Exposed,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case", tag = "kind", deny_unknown_fields)]
enum Route {
    Source {
        position: usize,
        original_id: u16,
        same_id_ordinal: usize,
    },
    NoSource,
    Inconclusive,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct ClientRequest {
    messages: Vec<RoleMessage>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Capture {
    id: String,
    seed: u64,
    arm: Arm,
    request: ClientRequest,
    prefix_ids: Vec<u16>,
    prefix_sha256: String,
    route: Route,
    source_carry_code: Option<u16>,
    steps: Vec<Step>,
    generated_ids: Vec<u16>,
    stop: Stop,
    reply: String,
}

#[derive(Serialize)]
struct FirstDifference {
    offset: usize,
    expected_id: Option<u16>,
    emitted_id: Option<u16>,
}

fn require(ok: bool, message: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn prefix_digest(ids: &[u16]) -> String {
    let bytes: Vec<_> = ids
        .iter()
        .flat_map(|&id| u32::from(id).to_le_bytes())
        .collect();
    digest(&bytes)
}

fn read_jsonl<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    BufReader::new(fs::File::open(path)?)
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let line = line?;
            serde_json::from_str(&line)
                .map_err(|err| format!("{}:{}: {err}", path.display(), i + 1).into())
        })
        .collect()
}

fn write_jsonl<T: Serialize>(path: &Path, records: &[T]) -> Result<()> {
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    let mut writer = BufWriter::new(file);
    for record in records {
        serde_json::to_writer(&mut writer, record)?;
        writer.write_all(b"\n")?;
    }
    writer.flush()?;
    Ok(())
}

fn indexed<T, K: Ord>(rows: &[T], key: impl Fn(&T) -> K) -> Result<BTreeMap<K, &T>> {
    let map: BTreeMap<_, _> = rows.iter().map(|row| (key(row), row)).collect();
    require(map.len() == rows.len(), "duplicate row identity")?;
    Ok(map)
}

fn check_target(ids: &[u16]) -> bool {
    ids.len() > 1
        && ids.len() <= CAP
        && ids.last() == Some(&EOS)
        && ids[..ids.len() - 1]
            .iter()
            .all(|id| (3..VOCAB).contains(id))
}

fn check_address(route: Route, input: &Input) -> Result<()> {
    if let Route::Source {
        position,
        original_id,
        same_id_ordinal,
    } = route
    {
        require(
            (input.user_bounds[0]..input.user_bounds[1]).contains(&position)
                && input.prefix_ids.get(position) == Some(&original_id)
                && (2..VOCAB).contains(&original_id)
                && input.prefix_ids[input.user_bounds[0]..position]
                    .iter().filter(|&&id| id == original_id).count() == same_id_ordinal,
            "source address is outside the user turn or does not equal the ID at its physical position",
        )?;
    }
    Ok(())
}

fn check_trace(row: &Capture, input: &Input) -> Result<()> {
    require(
        row.request.messages == input.messages
            && row.prefix_ids == input.prefix_ids
            && row.prefix_sha256 == input.prefix_sha256
            && row.prefix_sha256 == prefix_digest(&row.prefix_ids),
        "capture does not authenticate the message-only ordinary prefix",
    )?;
    require(
        !row.generated_ids.is_empty()
            && row.generated_ids.len() <= CAP
            && row.generated_ids.iter().all(|id| (1..VOCAB).contains(id))
            && !row.generated_ids[..row.generated_ids.len() - 1].contains(&EOS),
        "invalid emitted ID stream or embedded EOS",
    )?;
    require(
        match row.stop {
            Stop::Eos => row.generated_ids.last() == Some(&EOS),
            Stop::Cap => row.generated_ids.len() == CAP && !row.generated_ids.contains(&EOS),
        },
        "stop does not correspond to natural EOS or the exact cap",
    )?;
    let tail_ids = row
        .prefix_ids
        .last()
        .copied()
        .into_iter()
        .chain(row.generated_ids.iter().copied())
        .take(row.generated_ids.len());
    require(
        row.steps.len() == row.generated_ids.len()
            && row
                .steps
                .iter()
                .zip(tail_ids.zip(&row.generated_ids))
                .enumerate()
                .all(|(i, (step, (tail, &winner)))| {
                    step.input_tail_id == tail
                        && step.committed_id == winner
                        && step.input_token_count == row.prefix_ids.len() + i
                        && step.route == row.route
                }),
        "step lacks its self-fed predecessor, committed winner, or stationary route",
    )?;
    require(
        row.steps.iter().all(|step| {
            let is_unconditioned =
                row.arm != Arm::Exposed || !matches!(row.route, Route::Source { .. });
            (!is_unconditioned || step.current_carry_code == step.effective_carry_code)
                && (row.arm != Arm::Frozen || step.prior_id == step.committed_id)
        }),
        "masked or no-address carry changed, or frozen writer differs from the same-step P4 prior",
    )?;
    check_address(row.route, input)?;
    Ok(())
}

fn first_difference(expected: &[u16], emitted: &[u16]) -> Option<FirstDifference> {
    (0..expected.len().max(emitted.len())).find_map(|offset| {
        let expected_id = expected.get(offset).copied();
        let emitted_id = emitted.get(offset).copied();
        (expected_id != emitted_id).then_some(FirstDifference {
            offset,
            expected_id,
            emitted_id,
        })
    })
}

#[derive(Serialize)]
struct RowGrade<'a> {
    seed: u64,
    arm: Arm,
    id: &'a str,
    case_id: &'a str,
    pair: usize,
    split: Split,
    variant: Variant,
    supported: bool,
    stop: Stop,
    emitted_ids: &'a [u16],
    route: Route,
    source_carry_code: Option<u16>,
    transport_changed_steps: usize,
    exact_through_eos: bool,
    first_difference: Option<FirstDifference>,
    blind_ticket: String,
}

#[derive(Serialize)]
struct ProseRow<'a> {
    ticket: String,
    messages: &'a [RoleMessage],
    reply: &'a str,
}

#[derive(Serialize)]
struct PairGrade {
    pair: usize,
    supported_answers_change_correctly: bool,
    qualified_answers_stay_correctly_identical: bool,
    complete_article_win: bool,
    supported_output_changed: bool,
    qualified_output_unchanged: bool,
    supported_source_at_both_positions: bool,
    supported_source_id_changed: Option<bool>,
    supported_source_position_changed: Option<bool>,
    qualified_explicit_no_source_both: bool,
}

fn pair_grade(
    pair: usize,
    original: &RowGrade<'_>,
    edit: &RowGrade<'_>,
    qualified_original: &RowGrade<'_>,
    qualified_edit: &RowGrade<'_>,
) -> PairGrade {
    let supported_output_changed = original.emitted_ids != edit.emitted_ids;
    let qualified_output_unchanged = qualified_original.emitted_ids == qualified_edit.emitted_ids;
    let supported_answers_change_correctly =
        original.exact_through_eos && edit.exact_through_eos && supported_output_changed;
    let qualified_answers_stay_correctly_identical = qualified_original.exact_through_eos
        && qualified_edit.exact_through_eos
        && qualified_output_unchanged;
    let (source_id_changed, source_position_changed) = match (original.route, edit.route) {
        (
            Route::Source {
                position: p0,
                original_id: id0,
                ..
            },
            Route::Source {
                position: p1,
                original_id: id1,
                ..
            },
        ) => (Some(id0 != id1), Some(p0 != p1)),
        _ => (None, None),
    };
    PairGrade {
        pair,
        supported_answers_change_correctly,
        qualified_answers_stay_correctly_identical,
        complete_article_win: supported_answers_change_correctly
            && qualified_answers_stay_correctly_identical,
        supported_output_changed,
        qualified_output_unchanged,
        supported_source_at_both_positions: source_id_changed.is_some(),
        supported_source_id_changed: source_id_changed,
        supported_source_position_changed: source_position_changed,
        qualified_explicit_no_source_both: qualified_original.route == Route::NoSource
            && qualified_edit.route == Route::NoSource,
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Masked,
    Exposed,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RunIdentity {
    seed: u64,
    arm: Arm,
    p4_state_sha256: String,
    writer_sha256: String,
    mode: Mode,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CaptureEnvelope {
    id: String,
    seed: u64,
    arm: Arm,
    messages: Vec<RoleMessage>,
    ordinary: Ordinary,
}

#[derive(Debug, Deserialize)]
struct Ordinary {
    schema: String,
    protocol: String,
    artifact_sha256: String,
    tokenizer_sha256: String,
    p4_state_sha256: String,
    prompt_ids: Vec<u16>,
    generated_ids: Vec<u16>,
    #[serde(rename = "text")]
    reply: String,
    stop: String,
    p4_source_writer: WriterCapture,
    p4_steps: Vec<OrdinaryStep>,
}

#[derive(Debug, Deserialize)]
struct WriterCapture {
    sha256: String,
    bytes: usize,
    mode: Mode,
    route: OrdinaryRoute,
}

#[derive(Debug, Deserialize)]
struct OrdinaryStep {
    token: u16,
    prior_winner: PriorWinner,
    source_writer: SourceWriterStep,
}

#[derive(Debug, Deserialize)]
struct PriorWinner {
    token: u16,
}

#[derive(Debug, Deserialize)]
struct SourceWriterStep {
    current_carry_code: u16,
    effective_carry_code: u16,
    applied_source_carry_code: Option<u16>,
    input_token_count: usize,
    input_tail_token_id: u16,
    route: OrdinaryRoute,
}

#[derive(Debug, Deserialize)]
struct OrdinaryRoute {
    kind: RouteKind,
    address: Option<Address>,
    source_carry_code: Option<u16>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum RouteKind {
    Source,
    NoSource,
    Inconclusive,
}

#[derive(Debug, Deserialize)]
struct Address {
    position: usize,
    token_id: u16,
    same_id_ordinal: usize,
}

#[derive(Clone, Debug, Deserialize)]
struct Step {
    input_token_count: usize,
    input_tail_id: u16,
    committed_id: u16,
    prior_id: u16,
    current_carry_code: u16,
    effective_carry_code: u16,
    route: Route,
}

impl OrdinaryRoute {
    fn checked(&self) -> Result<Route> {
        match (self.kind, &self.address, self.source_carry_code) {
            (RouteKind::Source, Some(a), Some(_)) => Ok(Route::Source {
                position: a.position,
                original_id: a.token_id,
                same_id_ordinal: a.same_id_ordinal,
            }),
            (RouteKind::NoSource, None, None) => Ok(Route::NoSource),
            (RouteKind::Inconclusive, None, None) => Ok(Route::Inconclusive),
            _ => Err("malformed typed route or absent source carry".into()),
        }
    }
}

impl CaptureEnvelope {
    fn checked(self, run: &RunIdentity) -> Result<Capture> {
        let obs = self.ordinary;
        require(
            obs.schema == "uor-r4.uor-chat-discrete-text/1"
                && obs.protocol == "uor-r4.literal-role-dialogue/2"
                && obs.tokenizer_sha256 == TOKENIZER_SHA256
                && obs.artifact_sha256 == ARTIFACT_SHA256
                && obs.p4_state_sha256 == run.p4_state_sha256
                && obs.p4_source_writer.sha256 == run.writer_sha256
                && obs.p4_source_writer.mode == run.mode
                && obs.p4_source_writer.bytes == BUNDLE_BYTES,
            "ordinary capture differs from the preregistered state, tokenizer, or mode",
        )?;
        let stop = match obs.stop.as_str() {
            "eos" => Stop::Eos,
            "max_tokens" => Stop::Cap,
            _ => return Err("unknown ordinary stop".into()),
        };
        let route = obs.p4_source_writer.route.checked()?;
        let steps = obs
            .p4_steps
            .into_iter()
            .map(|step| {
                let applied = if run.mode == Mode::Exposed {
                    obs.p4_source_writer.route.source_carry_code
                } else {
                    None
                };
                require(
                    step.source_writer.applied_source_carry_code == applied,
                    "the transported source carry was not applied according to the registered mode",
                )?;
                require(
                    step.source_writer.route.source_carry_code
                        == obs.p4_source_writer.route.source_carry_code,
                    "selected source carry changed within one reply",
                )?;
                Ok(Step {
                    input_token_count: step.source_writer.input_token_count,
                    input_tail_id: step.source_writer.input_tail_token_id,
                    committed_id: step.token,
                    prior_id: step.prior_winner.token,
                    current_carry_code: step.source_writer.current_carry_code,
                    effective_carry_code: step.source_writer.effective_carry_code,
                    route: step.source_writer.route.checked()?,
                })
            })
            .collect::<Result<_>>()?;
        Ok(Capture {
            id: self.id,
            seed: self.seed,
            arm: self.arm,
            request: ClientRequest {
                messages: self.messages,
            },
            prefix_sha256: prefix_digest(&obs.prompt_ids),
            prefix_ids: obs.prompt_ids,
            route,
            source_carry_code: obs.p4_source_writer.route.source_carry_code,
            steps,
            generated_ids: obs.generated_ids,
            stop,
            reply: obs.reply,
        })
    }
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn check_runs(runs: &[RunIdentity]) -> Result<()> {
    let keyed = indexed(runs, |row| (row.seed, row.arm))?;
    let expected = [
        (FROZEN_SEED, Arm::Frozen),
        (SEEDS[0], Arm::Masked),
        (SEEDS[0], Arm::Exposed),
        (SEEDS[1], Arm::Masked),
        (SEEDS[1], Arm::Exposed),
    ];
    require(
        keyed.keys().copied().collect::<BTreeSet<_>>() == expected.into_iter().collect()
            && runs.iter().all(|row| {
                valid_digest(&row.p4_state_sha256)
                    && valid_digest(&row.writer_sha256)
                    && match row.arm {
                        Arm::Frozen | Arm::Masked => row.mode == Mode::Masked,
                        Arm::Exposed => row.mode == Mode::Exposed,
                    }
            }),
        "expected one frozen and one matched masked/exposed pair for each registered seed",
    )?;
    let states: BTreeSet<_> = runs
        .iter()
        .map(|row| row.p4_state_sha256.as_str())
        .collect();
    require(states.len() == 1, "base P4 bytes differ across arms")
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
enum Split {
    Fit,
    Internal,
}

struct Cohort {
    split: Split,
    inputs: Vec<Input>,
    truth: Vec<Truth>,
}

fn selected_fit(inputs: Vec<Input>, truth: Vec<Truth>) -> Result<Cohort> {
    let labels = indexed(&truth, |row| row.id.clone())?;
    let prompts = indexed(&inputs, |row| row.id.clone())?;
    require(
        truth.len() == 36 && labels.keys().eq(prompts.keys()),
        "full fit packet does not authenticate all 36 input/truth row identities",
    )?;
    let truth: Vec<_> = truth
        .into_iter()
        .filter(|row| FIT_PAIRS.contains(&row.pair))
        .collect();
    let ids: BTreeSet<_> = truth.iter().map(|row| row.id.as_str()).collect();
    let inputs = inputs
        .into_iter()
        .filter(|row| ids.contains(row.id.as_str()))
        .collect();
    Ok(Cohort {
        split: Split::Fit,
        inputs,
        truth,
    })
}

fn truth_shape(rows: &[Truth]) -> Result<BTreeSet<usize>> {
    let cases: BTreeMap<_, _> = rows
        .iter()
        .map(|row| ((row.pair, row.supported, row.variant), row))
        .collect();
    let pairs: BTreeSet<_> = rows.iter().map(|row| row.pair).collect();
    require(
        rows.len() == 8 && cases.len() == 8 && pairs.len() == 2,
        "internal truth must contain two whole four-turn articles",
    )?;
    for &pair in &pairs {
        for supported in [true, false] {
            let original = cases
                .get(&(pair, supported, Variant::Original))
                .ok_or("missing original variant")?;
            let edit = cases
                .get(&(pair, supported, Variant::ConstructedEdit))
                .ok_or("missing edit variant")?;
            require(
                original.case_id == edit.case_id
                    && (original.target_ids != edit.target_ids) == supported
                    && check_target(&original.target_ids)
                    && check_target(&edit.target_ids),
                "counterfactual truth lacks signed EOS, support change, or qualified invariance",
            )?;
        }
    }
    Ok(pairs)
}

fn check_input(row: &Input, tok: &ByteBpeTokenizer) -> Result<()> {
    let [message] = row.messages.as_slice() else {
        return Err("expected a single ordinary user message".into());
    };
    require(
        message.role == "user" && !message.content.is_empty(),
        "unexpected admitted user turn",
    )?;
    let protocol = DialogueProtocol::literal_roles_v2(tok)?;
    let encoder = protocol.bind(tok)?;
    let opening = encoder
        .encode_single_user_opening(&message.content)
        .ok_or("ordinary prompt is not encodable")?;
    let full = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: &message.content,
    }]);
    let bounds = opening.user_range();
    require(
        valid_digest(&row.id)
            && prefix_digest(&row.prefix_ids) == row.prefix_sha256
            && opening
                .tokens()
                .iter()
                .copied()
                .eq(row.prefix_ids.iter().map(|&id| u32::from(id)))
            && full.tokens == opening.tokens()
            && row.user_bounds == [bounds.start, bounds.end]
            && row.prefix_ids.len() + CAP <= 2048,
        "admitted message, prefix IDs, digest or physical user bounds disagree",
    )
}

fn check_reply_text(row: &Capture, tok: &ByteBpeTokenizer) -> Result<()> {
    let body = row
        .generated_ids
        .strip_suffix(&[EOS])
        .unwrap_or(&row.generated_ids);
    let body: Vec<u32> = body.iter().map(|&id| u32::from(id)).collect();
    require(
        tok.decode(&body) == row.reply,
        "ordinary reply bytes disagree with emitted IDs",
    )
}

fn summarize(rows: &[RowGrade<'_>], pairs: &[PairGrade]) -> Value {
    let mut offsets = BTreeMap::new();
    for row in rows {
        if let Some(diff) = &row.first_difference {
            *offsets.entry(diff.offset).or_insert(0usize) += 1;
        }
    }
    json!({
        "rows":rows.len(),
        "natural_eos":rows.iter().filter(|row| row.stop==Stop::Eos).count(),
        "cap_stops":rows.iter().filter(|row| row.stop==Stop::Cap).count(),
        "exact_through_eos":rows.iter().filter(|row| row.exact_through_eos).count(),
        "exact_supported":rows.iter().filter(|row| row.supported && row.exact_through_eos).count(),
        "exact_qualified":rows.iter().filter(|row| !row.supported && row.exact_through_eos).count(),
        "first_difference_offsets":offsets,
        "transport_changed_steps":rows.iter().map(|row| row.transport_changed_steps).sum::<usize>(),
        "source_count":rows.iter().filter(|row| matches!(row.route, Route::Source{..})).count(),
        "no_source_count":rows.iter().filter(|row| row.route==Route::NoSource).count(),
        "inconclusive_count":rows.iter().filter(|row| row.route==Route::Inconclusive).count(),
        "unsupported_source_count":rows.iter().filter(|row| !row.supported && matches!(row.route, Route::Source{..})).count(),
        "unsupported_no_source_count":rows.iter().filter(|row| !row.supported && row.route==Route::NoSource).count(),
        "unsupported_inconclusive_count":rows.iter().filter(|row| !row.supported && row.route==Route::Inconclusive).count(),
        "supported_switch_pairs":pairs.iter().filter(|pair| pair.supported_answers_change_correctly).count(),
        "qualified_invariance_pairs":pairs.iter().filter(|pair| pair.qualified_answers_stay_correctly_identical).count(),
        "complete_articles":pairs.iter().filter(|pair| pair.complete_article_win).count(),
        "pairs":pairs
    })
}

fn grade(
    cohorts: &[Cohort],
    runs: &[RunIdentity],
    captures: &[Capture],
    tok: &ByteBpeTokenizer,
    output: &Path,
) -> Result<()> {
    let observations = indexed(captures, |row| (row.seed, row.arm, row.id.clone()))?;
    require(
        observations.len() == 80,
        "expected all 16 released turns for all five arms",
    )?;
    let mut all_grades = Vec::new();
    let mut prose = Vec::new();
    let mut summaries = Vec::new();
    let mut contrasts = Vec::new();
    let mut case_contrasts = Vec::new();
    let mut all_ids = BTreeSet::new();
    for cohort in cohorts {
        let articles = truth_shape(&cohort.truth)?;
        let prompts = indexed(&cohort.inputs, |row| row.id.clone())?;
        let labels = indexed(&cohort.truth, |row| row.id.clone())?;
        require(
            prompts.keys().eq(labels.keys()) && prompts.keys().all(|id| all_ids.insert(id.clone())),
            "blind input and detached truth identities differ or cross cohorts",
        )?;
        for input in &cohort.inputs {
            check_input(input, tok)?;
        }
        let mut article_grades = BTreeMap::new();
        for run in runs {
            let seed = run.seed;
            let arm = run.arm;
            let mut grades = Vec::new();
            for (id, &label) in &labels {
                let row = observations
                    .get(&(seed, arm, id.clone()))
                    .ok_or("missing released row, arm, or seed")?;
                let input = prompts[id];
                check_trace(row, input)?;
                check_reply_text(row, tok)?;
                if arm == Arm::Exposed {
                    let masked = observations
                        .get(&(seed, Arm::Masked, id.clone()))
                        .ok_or("missing matched masked capture")?;
                    require(
                        masked.route == row.route
                            && masked.source_carry_code == row.source_carry_code,
                        "frozen reader changed its typed route across matched arms",
                    )?;
                }
                let difference = first_difference(&label.target_ids, &row.generated_ids);
                // Domain-separated presentation order; administrative join is stored separately.
                let blind_ticket = digest(&serde_json::to_vec(&(
                    "uor-r4.4418-prose/1",
                    seed,
                    arm,
                    id,
                ))?);
                prose.push(ProseRow {
                    ticket: blind_ticket.clone(),
                    messages: &input.messages,
                    reply: &row.reply,
                });
                grades.push(RowGrade {
                    seed,
                    arm,
                    id: &label.id,
                    case_id: &label.case_id,
                    pair: label.pair,
                    split: cohort.split,
                    variant: label.variant,
                    supported: label.supported,
                    stop: row.stop,
                    emitted_ids: &row.generated_ids,
                    route: row.route,
                    source_carry_code: row.source_carry_code,
                    transport_changed_steps: row
                        .steps
                        .iter()
                        .filter(|step| step.effective_carry_code != step.current_carry_code)
                        .count(),
                    exact_through_eos: difference.is_none() && row.stop == Stop::Eos,
                    first_difference: difference,
                    blind_ticket,
                });
            }
            let by_pair = indexed(&grades, |row| (row.pair, row.supported, row.variant))?;
            let pairs = articles
                .iter()
                .map(|&pair| {
                    pair_grade(
                        pair,
                        by_pair[&(pair, true, Variant::Original)],
                        by_pair[&(pair, true, Variant::ConstructedEdit)],
                        by_pair[&(pair, false, Variant::Original)],
                        by_pair[&(pair, false, Variant::ConstructedEdit)],
                    )
                })
                .collect::<Vec<_>>();
            summaries.push(json!({"seed":seed,"arm":arm,"split":cohort.split,"summary":summarize(&grades, &pairs)}));
            article_grades.insert((seed, arm), pairs);
            all_grades.extend(grades);
        }
        for seed in SEEDS {
            for comparator in [Arm::Masked, Arm::Frozen] {
                let comparator_seed = if comparator == Arm::Frozen {
                    FROZEN_SEED
                } else {
                    seed
                };
                let comparison = article_grades[&(seed, Arm::Exposed)]
                    .iter()
                    .zip(&article_grades[&(comparator_seed, comparator)]);
                let mut exposed_only = Vec::new();
                let mut comparator_only = Vec::new();
                let mut both = Vec::new();
                for (exposed, baseline) in comparison {
                    match (exposed.complete_article_win, baseline.complete_article_win) {
                        (true, false) => exposed_only.push(exposed.pair),
                        (false, true) => comparator_only.push(exposed.pair),
                        (true, true) => both.push(exposed.pair),
                        (false, false) => {}
                    }
                }
                let rows: Vec<_> = labels.keys().map(|id| {
                    let exposed = observations[&(seed, Arm::Exposed, id.clone())];
                    let baseline = observations[&(comparator_seed, comparator, id.clone())];
                    let target = &labels[id].target_ids;
                    json!({"id":id,"seed":seed,"split":cohort.split,"comparator":comparator,
                        "changed":exposed.generated_ids!=baseline.generated_ids,
                        "became_exact":&exposed.generated_ids==target && &baseline.generated_ids!=target,
                        "lost_exact":&exposed.generated_ids!=target && &baseline.generated_ids==target})
                }).collect();
                contrasts.push(json!({"seed":seed,"comparator":comparator,"split":cohort.split,
                    "exposed_only_articles":exposed_only,"comparator_only_articles":comparator_only,
                    "both_articles":both,
                    "changed_turns":rows.iter().filter(|row| row["changed"]==true).count(),
                    "newly_exact_turns":rows.iter().filter(|row| row["became_exact"]==true).count(),
                    "regressed_exact_turns":rows.iter().filter(|row| row["lost_exact"]==true).count()}));
                case_contrasts.extend(rows);
            }
        }
    }
    require(prose.len() == 80, "unexpected grader population")?;
    prose.sort_by(|left, right| left.ticket.cmp(&right.ticket));
    fs::create_dir(output)?;
    write_jsonl(&output.join("grades.private.jsonl"), &all_grades)?;
    write_jsonl(&output.join("prose-blind.private.jsonl"), &prose)?;
    write_jsonl(
        &output.join("case-contrasts.private.jsonl"),
        &case_contrasts,
    )?;
    let summary = json!({
        "schema":"uor-r4.4418-detached-writer-grade/1",
        "scope":"previously opened internal articles and selected fit articles",
        "seed_count":SEEDS.len(),
        "articles_per_split":2,
        "emission_cap_including_eos":CAP,
        "frozen_same_step_prior_parity_turns":16,
        "bundle_identities":runs,
        "physical_files": {
            "p4_artifact_sha256":ARTIFACT_SHA256,
            "p4_artifact_bytes":ARTIFACT_BYTES,
            "attached_reader_and_writer_bytes":BUNDLE_BYTES,
            "tokenizer_sha256":TOKENIZER_SHA256,
            "tokenizer_bytes":TOKENIZER_BYTES,
            "deployment_bytes_including_tokenizer":ARTIFACT_BYTES+BUNDLE_BYTES+TOKENIZER_BYTES
        },
        "no_gold_source_address_in_writer_truth":true,
        "arm_summaries":summaries,
        "paired_article_contrasts":contrasts,
        "prose_adjudication":"NOT_RUN"
    });
    let mut aggregate = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output.join("summary.json"))?;
    serde_json::to_writer_pretty(&mut aggregate, &summary)?;
    aggregate.write_all(b"\n")?;
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Unbundled {
    id: String,
    messages: Vec<RoleMessage>,
    ordinary: UnbundledOutput,
}

#[derive(Deserialize)]
struct UnbundledOutput {
    schema: String,
    protocol: String,
    artifact_sha256: String,
    p4_state_sha256: String,
    tokenizer_sha256: String,
    prompt_ids: Vec<u16>,
    generated_ids: Vec<u16>,
    stop: String,
    text: String,
    p4_source_writer: Option<Value>,
}

fn check_unbundled(rows: &[Unbundled], frozen: &RunIdentity, captures: &[Capture]) -> Result<()> {
    let selected = indexed(rows, |row| row.id.as_str().to_owned())?;
    require(
        selected.len() == 16,
        "expected all 16 detached unbundled ordinary captures",
    )?;
    for capture in captures.iter().filter(|row| row.arm == Arm::Frozen) {
        let row = selected
            .get(&capture.id)
            .ok_or("frozen baseline has no unbundled match")?;
        let obs = &row.ordinary;
        require(
            obs.schema == "uor-r4.uor-chat-discrete-text/1"
                && obs.protocol == "uor-r4.literal-role-dialogue/2"
                && obs.p4_state_sha256 == frozen.p4_state_sha256
                && obs.tokenizer_sha256 == TOKENIZER_SHA256
                && obs.artifact_sha256 == ARTIFACT_SHA256
                && obs.p4_source_writer.is_none()
                && row.messages == capture.request.messages
                && obs.prompt_ids == capture.prefix_ids
                && obs.generated_ids == capture.generated_ids
                && obs.text == capture.reply
                && obs.stop
                    == match capture.stop {
                        Stop::Eos => "eos",
                        Stop::Cap => "max_tokens",
                    },
            "frozen masked zero-writer capture disagrees with independently captured unbundled P4",
        )?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [tokenizer, fit_input, fit_truth, internal_input, internal_truth, run_plan, capture, baseline, output] =
        args.as_slice()
    else {
        return Err("expected TOKENIZER FIT_INPUT FIT_TRUTH INTERNAL_INPUT INTERNAL_TRUTH RUN_PLAN CAPTURE UNBUNDLED_BASELINE NEW_OUTPUT_DIR".into());
    };
    let bytes = fs::read(tokenizer)?;
    require(
        bytes.len() == TOKENIZER_BYTES && digest(&bytes) == TOKENIZER_SHA256,
        "unexpected pinned tokenizer bytes",
    )?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("invalid tokenizer")?;
    require(
        tok.vocab_size() == usize::from(VOCAB),
        "unexpected vocabulary size",
    )?;
    let cohorts = [
        selected_fit(read_jsonl(fit_input)?, read_jsonl(fit_truth)?)?,
        Cohort {
            split: Split::Internal,
            inputs: read_jsonl(internal_input)?,
            truth: read_jsonl(internal_truth)?,
        },
    ];
    let runs: Vec<RunIdentity> = serde_json::from_reader(fs::File::open(run_plan)?)?;
    check_runs(&runs)?;
    let identities = indexed(&runs, |row| (row.seed, row.arm))?;
    let captures = read_jsonl::<CaptureEnvelope>(capture)?
        .into_iter()
        .map(|envelope| {
            let run = identities
                .get(&(envelope.seed, envelope.arm))
                .ok_or("unknown capture identity")?;
            envelope.checked(run)
        })
        .collect::<Result<Vec<_>>>()?;
    let unbundled = read_jsonl(baseline)?;
    check_unbundled(
        &unbundled,
        identities[&(FROZEN_SEED, Arm::Frozen)],
        &captures,
    )?;
    grade(&cohorts, &runs, &captures, &tok, output)
}

#[cfg(test)]
mod checks;
