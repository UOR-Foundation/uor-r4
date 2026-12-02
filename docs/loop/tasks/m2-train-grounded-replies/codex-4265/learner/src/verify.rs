use std::{collections::BTreeSet, fs, path::Path};

use serde::Deserialize;
use serde_json::json;
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{Action, Reader, State, ABSENT},
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

use crate::{
    device_packet::{self, Case, DeviceReplay, DeviceRow, Frame, Tape},
    sha, Result, CAP, EOS,
};

#[derive(Deserialize)]
struct Row {
    id: String,
    exit: u32,
    record: Option<Transcript>,
}

#[derive(Deserialize)]
struct Transcript {
    artifact_sha256: String,
    role_action_sha256: String,
    tokenizer_sha256: String,
    turns: Vec<OrdinaryTurn>,
}

#[derive(Deserialize)]
struct OrdinaryTurn {
    user: String,
    prompt_ids: Vec<u32>,
    reply_ids: Vec<u32>,
    stop: String,
    role_action_trace: Trace,
}

#[derive(Deserialize)]
struct Trace {
    schema: String,
    user_start: usize,
    user_end: usize,
    instruction: Option<[i16; 32]>,
    steps: Vec<TraceStep>,
    fallback: bool,
    retries: u32,
    stop: String,
}

#[derive(Deserialize)]
struct TraceStep {
    words: [u32; 11],
    match_distance: Option<u32>,
    votes: Option<u32>,
}

struct Observation {
    id: String,
    arm: usize,
    number: usize,
    ordinary_stop: String,
    fallback: bool,
    retries: u32,
    tape: Tape,
    instruction: [i16; 32],
    expected: DeviceReplay,
}

fn punctuation(tokenizer: &ByteBpeTokenizer, text: &str) -> Result<u32> {
    let ids = tokenizer.encode(text);
    match ids.as_slice() {
        [id] if tokenizer.decode_bytes(&ids) == text.as_bytes() => Ok(*id),
        _ => Err(format!("{text:?} is not an atomic bound delimiter").into()),
    }
}

fn observe(
    arm: usize,
    file: &[u8],
    model: &IntegerDiscreteModel,
    tokenizer: &ByteBpeTokenizer,
    codec_digest: &str,
) -> Result<Vec<Observation>> {
    let protocol = DialogueProtocol::literal_roles_version(tokenizer, 2)?;
    if protocol.eos_id != EOS || model.tokenizer_sha256() != Some(codec_digest) {
        return Err("ordinary replay needs the same encoded EOS and bound tokenizer".into());
    }
    let encoder = protocol.bind(tokenizer)?;
    let period = punctuation(tokenizer, ".")?;
    let other_sentence_ends = [punctuation(tokenizer, "?")?, punctuation(tokenizer, "!")?];
    let signatures = model
        .role_action()
        .ok_or("artifact lacks role/action reader")?
        .signatures();
    let roots = model.packed_codebook_roots();
    let mut ids = BTreeSet::new();
    let mut observed = Vec::new();
    for line in std::str::from_utf8(file)?.lines() {
        let row: Row = serde_json::from_str(line)?;
        if row.exit != 0 || !ids.insert(row.id.clone()) {
            return Err(format!("{} failed ordinary execution or repeated", row.id).into());
        }
        let transcript = row.record.ok_or("absent ordinary transcript")?;
        if transcript.artifact_sha256 != model.artifact_sha256()
            || Some(transcript.role_action_sha256.as_str()) != model.role_action_sha256()
            || transcript.tokenizer_sha256 != codec_digest
            || transcript.turns.is_empty()
        {
            return Err(format!(
                "{} has unexpected ordinary carrier, tokenizer or turn count",
                row.id
            )
            .into());
        }
        let mut history = vec![protocol.bos_id];
        let mut previous_closed = true;
        for (number, record) in transcript.turns.into_iter().enumerate() {
            if !previous_closed {
                return Err(
                    format!("{} appended history after an unterminated reply", row.id).into(),
                );
            }
            let (suffix, range) = encoder.encode_user_prefix_with_range(&record.user, number != 0);
            let user = range.map_or(0..0, |range| {
                (history.len() + range.start)..(history.len() + range.end)
            });
            history.extend(suffix.tokens);
            let trace = record.role_action_trace;
            if history != record.prompt_ids
                || user.start != trace.user_start
                || user.end != trace.user_end
                || trace.schema != "uor-r4.role-action-trace/1"
                || trace.stop != record.stop
            {
                return Err(format!(
                    "{} turn {number} does not reproduce the literal dialog tape",
                    row.id
                )
                .into());
            }
            previous_closed = record.reply_ids.last() == Some(&EOS);
            history.extend(&record.reply_ids);
            let tape = Tape {
                ids: record.prompt_ids,
                frame: Frame {
                    user_start: user.start,
                    user_end: user.end,
                    period,
                    other_sentence_ends,
                },
                eos: EOS,
            };
            tape.check(model.shape().vocabulary)?;
            let turn = tape.turn();
            let instruction = turn.instruction(&roots, signatures)?;
            let declaration = signatures
                .iter()
                .any(|&signature| turn.resolve(Action::copy(signature)).is_some());
            if trace.instruction != declaration.then_some(instruction) {
                return Err(format!(
                    "{} turn {number} changed the shared projected instruction",
                    row.id
                )
                .into());
            }
            let steps: Vec<[u32; 13]> = trace
                .steps
                .iter()
                .map(|step| {
                    let mut words = [0u32; 13];
                    words[..11].copy_from_slice(&step.words);
                    words[11] = step.match_distance.unwrap_or(ABSENT);
                    words[12] = step.votes.unwrap_or(0);
                    words
                })
                .collect();
            if trace.fallback != steps.is_empty()
                || (!trace.fallback && steps.iter().map(|step| step[3]).ne(record.reply_ids))
            {
                return Err(format!(
                    "{} turn {number} learned words do not match emitted IDs",
                    row.id
                )
                .into());
            }
            let outcome = if steps.last().is_some_and(|step| step[3] == EOS) {
                1
            } else if steps.len() == CAP {
                3
            } else {
                2
            };
            observed.push(Observation {
                id: row.id.clone(),
                arm,
                number,
                ordinary_stop: trace.stop,
                fallback: trace.fallback,
                retries: trace.retries,
                tape,
                instruction,
                expected: DeviceReplay { outcome, steps },
            });
        }
    }
    if observed.is_empty() {
        return Err("no ordinary captures to replay".into());
    }
    Ok(observed)
}

pub fn shared_rows(token: &Reader, joint: &Reader) -> Result<Vec<DeviceRow>> {
    if token.vocabulary() != joint.vocabulary()
        || token.signatures() != joint.signatures()
        || token.rows().len() != joint.rows().len()
    {
        return Err("comparison arms changed candidate inventory".into());
    }
    token
        .rows()
        .iter()
        .zip(joint.rows())
        .map(|(left, right)| {
            if left.key != right.key || left.action != right.action || left.votes < right.votes {
                return Err(
                    "comparison arms changed candidate layout or lost credit ordering".into(),
                );
            }
            Ok(DeviceRow {
                key: left.key,
                action: left.action,
                votes: [left.votes, right.votes],
            })
        })
        .collect()
}

pub fn compare(expected: &DeviceReplay, actual: &DeviceReplay, label: &str) -> Result<()> {
    if expected.steps != actual.steps || expected.outcome != actual.outcome {
        let offset = expected
            .steps
            .iter()
            .zip(&actual.steps)
            .position(|(left, right)| left != right)
            .unwrap_or(expected.steps.len().min(actual.steps.len()));
        return Err(format!("{label} device replay diverged at {offset}: ordinary {:?} vs CUDA {:?}, outcomes {} vs {}",
            expected.steps.get(offset), actual.steps.get(offset), expected.outcome, actual.outcome).into());
    }
    Ok(())
}

pub fn verify(
    token: &Path,
    joint: &Path,
    tokenizer: &Path,
    token_rows: &Path,
    joint_rows: &Path,
    device: &Path,
    out: &Path,
) -> Result<()> {
    let start = std::time::Instant::now();
    let token_bytes = fs::read(token)?;
    let joint_bytes = fs::read(joint)?;
    if token_bytes.len() != joint_bytes.len() || token_bytes == joint_bytes {
        return Err("replay needs distinct equal-byte D11 artifacts".into());
    }
    let token_model = IntegerDiscreteModel::from_bytes(&token_bytes)?;
    let joint_model = IntegerDiscreteModel::from_bytes(&joint_bytes)?;
    let token_reader = token_model
        .role_action()
        .ok_or("token artifact lacks role/action table")?;
    let joint_reader = joint_model
        .role_action()
        .ok_or("joint artifact lacks role/action table")?;
    let rows = shared_rows(token_reader, joint_reader)?;
    let roots = token_model.packed_codebook_roots();
    if roots != joint_model.packed_codebook_roots()
        || serde_json::to_vec(&token_model.role_action_binding())?
            != serde_json::to_vec(&joint_model.role_action_binding())?
    {
        return Err("comparison arms changed signed geometry or fit configuration".into());
    }
    let codec_bytes = fs::read(tokenizer)?;
    let codec_digest = sha(&codec_bytes);
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&codec_bytes).ok_or("bad D11 tokenizer")?;
    let captures = [fs::read(token_rows)?, fs::read(joint_rows)?];
    let mut observed = observe(0, &captures[0], &token_model, &tokenizer, &codec_digest)?;
    let joint = observe(1, &captures[1], &joint_model, &tokenizer, &codec_digest)?;
    let ids = |rows: &[Observation]| {
        rows.iter()
            .filter(|row| row.number == 0)
            .map(|row| row.id.clone())
            .collect::<BTreeSet<_>>()
    };
    if ids(&observed) != ids(&joint) {
        return Err("ordinary replay arms have different script IDs".into());
    }
    observed.extend(joint);
    let cases: Vec<_> = observed
        .iter()
        .map(|row| Case {
            tape: &row.tape,
            key: State::default().key(row.instruction),
            target: None,
        })
        .collect();
    let request =
        device_packet::replay_request(&rows, &cases, CAP, &roots, token_reader.signatures())?;
    fs::create_dir(out)?;
    let request_path = out.join("replay.request");
    device_packet::write_new(&request_path, &request)?;
    let (words, device_us, projection) =
        device_packet::run(device, &request_path, &out.join("replay.words"))?;
    let replays = device_packet::replays(&words, cases.len(), CAP)?;
    let mut comparable = Vec::new();
    let mut learned_steps = [0usize; 2];
    let mut learned_eos = [0usize; 2];
    let mut addressed = [0usize; 2];
    let mut fallback = [0usize; 2];
    let mut exhausted = [0usize; 2];
    let mut capped = [0usize; 2];
    let mut retries = [0usize; 2];
    for (row, actual) in observed.iter().zip(replays) {
        let actual = &actual[row.arm];
        compare(
            &row.expected,
            actual,
            &format!("{} arm {} turn {}", row.id, row.arm, row.number),
        )?;
        learned_steps[row.arm] += actual.steps.len();
        learned_eos[row.arm] += usize::from(actual.outcome == 1);
        addressed[row.arm] += actual.steps.iter().filter(|step| step[4] != ABSENT).count();
        fallback[row.arm] += usize::from(row.fallback);
        exhausted[row.arm] += usize::from(actual.outcome == 2 && !row.fallback);
        capped[row.arm] += usize::from(actual.outcome == 3);
        retries[row.arm] += row.retries as usize;
        serde_json::to_writer(
            &mut comparable,
            &json!({"id": row.id, "arm": row.arm,
            "turn": row.number, "fallback": row.fallback, "retry_count": row.retries,
            "ordinary_stop": row.ordinary_stop, "learned_outcome": actual.outcome,
            "steps": actual.steps}),
        )?;
        comparable.push(b'\n');
    }
    device_packet::write_new(&out.join("comparable.jsonl"), &comparable)?;
    let report = json!({"schema": "uor-r4.role-action-ordinary-replay/1",
        "artifact_sha256": [sha(&token_bytes), sha(&joint_bytes)],
        "ordinary_capture_sha256": [sha(&captures[0]), sha(&captures[1])],
        "request_sha256": sha(&request), "device_words_sha256": sha(&words), "projected_words_sha256": projection,
        "comparable_sha256": sha(&comparable), "cases": cases.len(), "row_count": rows.len(),
        "learned_steps": learned_steps, "learned_eos": learned_eos, "learned_capped": capped,
        "learned_exhausted": exhausted, "physical_steps": addressed, "parent_fallbacks": fallback,
        "parent_retries": retries, "device_invocation_elapsed_us": device_us,
        "elapsed_us": start.elapsed().as_micros() });
    device_packet::write_new(
        &out.join("replay.json"),
        &serde_json::to_vec_pretty(&report)?,
    )?;
    println!("{report}");
    Ok(())
}
