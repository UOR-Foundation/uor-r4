use std::{collections::BTreeSet, fs, path::Path};

use serde::Deserialize;
use serde_json::json;
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{
        instruction::{Feature, Match, Mode},
        ABSENT,
    },
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

use crate::{
    fit,
    input::{anchor_for, Delimiters},
    packet::{self, Frame, Replay, Request, Trajectory},
    sha, Result, CAP,
};

#[derive(Deserialize)]
struct Record {
    id: String,
    exit: u32,
    record: Option<Transcript>,
}
#[derive(Deserialize)]
struct Transcript {
    artifact_sha256: String,
    role_action_sha256: String,
    tokenizer_sha256: String,
    requested_turns: usize,
    completed_turns: usize,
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
pub struct Trace {
    schema: String,
    user_start: usize,
    user_end: usize,
    instruction: Option<Feature>,
    steps: Vec<TraceStep>,
    fallback: bool,
    retries: u32,
    stop: String,
    routing: Routing,
}
#[derive(Deserialize)]
struct TraceStep {
    key: TraceKey,
    words: [u32; 11],
    match_distance: Option<u32>,
    votes: Option<u32>,
}
#[derive(Deserialize)]
struct TraceKey {
    instruction: Feature,
}
#[derive(Deserialize)]
struct Routing {
    mode: Mode,
    learned_admission: bool,
    admission: Option<Match>,
    admitted: bool,
    opening: Option<Match>,
    verified_first_copy: Option<Verified>,
    release_reached: bool,
    released: Option<Match>,
}
#[derive(Deserialize, Eq, PartialEq)]
struct Verified {
    action: ActionWords,
    token: u32,
    source: u32,
    period: u32,
}
#[derive(Deserialize, Eq, PartialEq)]
struct ActionWords {
    kind: u32,
    a: u32,
    b: u32,
}

pub fn compare(
    trace: &Trace,
    observed: &Trajectory,
    frame: &Frame,
    whole: Feature,
    mode: Mode,
    learning: bool,
    reply: &[u32],
    ordinary: bool,
) -> Result<()> {
    let route = &trace.routing;
    let first = observed.verified_first.as_ref().map(|v| Verified {
        action: ActionWords {
            kind: v.action[0],
            a: v.action[1],
            b: v.action[2],
        },
        token: v.token,
        source: v.source,
        period: v.period,
    });
    let result = if observed.steps.last().is_some_and(|w| w[3] == frame.eos) {
        1
    } else if observed.steps.len() == CAP {
        3
    } else {
        2
    };
    if trace.schema != "uor-r4.role-action-trace/1"
        || trace.user_start != frame.start
        || trace.user_end != frame.end
        || trace.instruction != observed.has_declaration.then_some(whole)
        || route.mode != mode
        || route.learned_admission != learning
        || route.admitted != observed.admitted
        || route.admission != observed.admission.chosen
        || route.opening != observed.opening.chosen
        || route.released != observed.release.chosen
        || route.release_reached != observed.release_reached
        || route.verified_first_copy != first
        || trace.steps.len() != observed.steps.len()
        || observed.outcome != result
        || (ordinary && trace.fallback != observed.steps.is_empty())
        || (!trace.fallback
            && !observed
                .steps
                .iter()
                .map(|w| w[3])
                .eq(reply.iter().copied()))
    {
        return Err(
            "CUDA and served admission, opening, authentication, release or emitted IDs disagree"
                .into(),
        );
    }
    for (offset, (trace, words)) in trace.steps.iter().zip(&observed.steps).enumerate() {
        if trace.words != words[..11]
            || trace.match_distance.unwrap_or(ABSENT) != words[11]
            || trace.votes.unwrap_or(0) != words[12]
            || trace.key.instruction != observed.active_keys[offset]
        {
            return Err(
                format!("CUDA and served transition differ at emitted offset {offset}").into(),
            );
        }
    }
    Ok(())
}

pub fn verify_turn_accounting(
    requested: usize,
    completed: usize,
    endings: &[bool],
) -> Result<usize> {
    if endings.is_empty()
        || endings.len() > requested
        || endings.iter().filter(|&&eos| eos).count() != completed
        || endings[..endings.len() - 1].iter().any(|&eos| !eos)
        || (endings.len() < requested && endings.last() == Some(&true))
    {
        return Err(
            "ordinary reached/EOS/unreached turn counts do not follow client issuance".into(),
        );
    }
    Ok(requested - endings.len())
}

pub fn ordinary(
    artifact: &Path,
    codec: &Path,
    capture: &Path,
    device: &Path,
    out: &Path,
) -> Result<()> {
    let data = fs::read(artifact)?;
    let codec = fs::read(codec)?;
    let codec_sha = sha(&codec);
    let model = IntegerDiscreteModel::from_bytes(&data)?;
    let reader = model
        .role_action()
        .ok_or("ordinary artifact has no role/action reader")?;
    let policy = reader
        .instruction_policy()
        .ok_or("ordinary artifact has no trained policy carrier")?;
    let roots = model.packed_codebook_roots();
    let anchors: [_; 4] = policy
        .routes
        .iter()
        .map(|r| anchor_for(reader, r.key))
        .collect::<Result<Vec<_>>>()?
        .try_into()
        .map_err(|_| "four policy anchor keys required")?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&codec).ok_or("invalid bound codec")?;
    let protocol = DialogueProtocol::literal_roles_version(&tokenizer, 2)?;
    let delimiters = Delimiters::new(&tokenizer, &protocol)?;
    let encoder = protocol.bind(&tokenizer)?;
    if model.tokenizer_sha256() != Some(&codec_sha) {
        return Err("ordinary replay used a different codec".into());
    }

    let input = fs::read(capture)?;
    let mut ids = BTreeSet::new();
    let mut frames = Vec::new();
    let mut actual = Vec::new();
    let mut unreached = 0;
    for line in std::str::from_utf8(&input)?.lines() {
        let row: Record = serde_json::from_str(line)?;
        if row.exit != 0 || !ids.insert(row.id.clone()) {
            return Err(format!("{} repeated or failed ordinary capture", row.id).into());
        }
        let run = row.record.ok_or("missing ordinary emitted record")?;
        if run.artifact_sha256 != model.artifact_sha256()
            || Some(run.role_action_sha256.as_str()) != model.role_action_sha256()
            || run.tokenizer_sha256 != codec_sha
        {
            return Err(format!(
                "{} differs from frozen ordinary artifact or row contract",
                row.id
            )
            .into());
        }
        let endings: Vec<_> = run
            .turns
            .iter()
            .map(|turn| turn.reply_ids.last() == Some(&protocol.eos_id))
            .collect();
        unreached += verify_turn_accounting(run.requested_turns, run.completed_turns, &endings)
            .map_err(|error| format!("{}: {error}", row.id))?;
        let mut history = vec![protocol.bos_id];
        for (step, turn) in run.turns.into_iter().enumerate() {
            if step != 0 && history.last() != Some(&protocol.eos_id) {
                return Err(format!("{} issued input after unterminated reply", row.id).into());
            }
            let (suffix, range) = encoder.encode_user_prefix_with_range(&turn.user, step != 0);
            let range = range.ok_or("ordinary replay missing V2 user-content frame")?;
            let start = history.len() + range.start;
            let end = history.len() + range.end;
            history.extend(suffix.tokens);
            if history != turn.prompt_ids || turn.stop != turn.role_action_trace.stop {
                return Err(format!(
                    "{} turn {step} cannot reconstruct the exact genuine dialogue history",
                    row.id
                )
                .into());
            }
            history.extend(&turn.reply_ids);
            frames.push(delimiters.frame(turn.prompt_ids, start, end));
            actual.push((row.id.clone(), step, turn.role_action_trace, turn.reply_ids));
        }
    }
    if frames.is_empty() {
        return Err("no actual ordinary candidate turns to replay".into());
    }
    let projections = fit::geometry(&frames, &roots, reader)?;
    fs::create_dir(out)?;
    let mut receipts = Vec::new();
    let mut details = Vec::new();
    let mut steps = 0;
    let mut fallbacks = 0;
    let mut releases = 0;
    for (batch, input) in frames.chunks(512).enumerate() {
        let offset = batch * 512;
        let end = offset + input.len();
        let requests: Vec<_> = input.iter().map(Request::replay).collect();
        let (paths, receipt) = fit::replay(
            device,
            &out.join(format!("batch-{batch}")),
            &requests,
            &projections[offset..end],
            &roots,
            Replay {
                reader,
                policy,
                anchors: &anchors,
                teacher: false,
            },
        )?;
        for (i, path) in paths.iter().enumerate() {
            let (id, turn, trace, tokens) = &actual[offset + i];
            compare(
                trace,
                path,
                &input[i],
                projections[offset + i].0.whole,
                policy.mode,
                policy.learned_admission,
                tokens,
                true,
            )
            .map_err(|error| format!("{id} reached turn {}: {error}", turn + 1))?;
            steps += path.steps.len();
            fallbacks += usize::from(trace.fallback);
            releases += usize::from(path.release_reached);
            details.push(json!({"id":id,"turn":turn+1,"learned_steps":path.steps.len(),
                "admitted":path.admitted,"has_declaration":path.has_declaration,"routing":path.opening,
                "authenticated_first":path.verified_first,"release_reached":path.release_reached,"release":path.release,
                "fallback":trace.fallback,"fallback_retries":trace.retries,"ordinary_stop":trace.stop}));
        }
        receipts.push(receipt);
    }
    packet::write_new(
        &out.join("replay-rows.json"),
        &serde_json::to_vec_pretty(&details)?,
    )?;
    let receipt = json!({"schema":"uor-r4.instruction-device-ordinary-replay/1","artifact_sha256":sha(&data),
        "tokenizer_sha256":codec_sha,"trace_sha256":sha(&input),"captured":ids.len(),"reached_turns":frames.len(),
        "unreached_turns":unreached,"learned_steps":steps,"fallback_turns":fallbacks,"release_reached":releases,
        "policy_mode":policy.mode,"learned_admission":policy.learned_admission,"devices":receipts,
        "fallback_scope":"CUDA verifies zero learned steps; signed parent reply supplies literal history"});
    packet::write_new(
        &out.join("verify.json"),
        &serde_json::to_vec_pretty(&receipt)?,
    )?;
    println!("{receipt}");
    Ok(())
}

pub fn finite_trace(trace: &uor_r4_integer::role_action::Trace) -> Result<Trace> {
    Ok(serde_json::from_value(serde_json::to_value(trace)?)?)
}
