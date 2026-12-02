//! Label-blind clause framing for the inherited physical writer differential.
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::ExitCode};
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{clause_relation::Attachment, window_pair, window_policy::Entry, ABSENT},
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const CAP: usize = 48;
const BATCH: usize = 512;
fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

#[allow(dead_code)]
mod input {
    include!("../../../codex-4267/learner/src/input.rs");
}
#[allow(dead_code)]
mod packet {
    include!("../../../codex-4267/learner/src/packet.rs");
}
#[allow(dead_code)]
mod fit {
    include!("../../../codex-4267/learner/src/fit.rs");
}
#[allow(dead_code)]
mod verify {
    include!("../../../codex-4267/learner/src/verify.rs");
}

#[derive(Deserialize)]
struct Record {
    id: String,
    exit: u32,
    record: Option<Client>,
}
#[derive(Deserialize)]
struct Client {
    turns: Vec<Turn>,
}
#[derive(Deserialize)]
struct Turn {
    user: String,
    prompt_ids: Vec<u32>,
    reply_ids: Vec<u32>,
    role_action_trace: Trace,
}
#[derive(Deserialize)]
struct Trace {
    routing: Route,
    fallback: bool,
}
#[derive(Deserialize)]
struct Route {
    admission_slot: Option<u32>,
    opening_slot: Option<u32>,
    clause: Clause,
}
#[derive(Deserialize)]
struct Clause {
    attachment: Attachment,
    candidates: u32,
    score: Option<Value>,
}

struct Item {
    id: String,
    turn: usize,
    frame: packet::Frame,
    trace: Trace,
    reply_count: usize,
}

fn frames(codec: &ByteBpeTokenizer, capture: &Path) -> Result<Vec<Item>> {
    let protocol = DialogueProtocol::literal_roles_version(codec, 2)?;
    let encoder = protocol.bind(codec)?;
    let delimiters = input::Delimiters::new(codec, &protocol)?;
    let mut items = Vec::new();
    for line in fs::read_to_string(capture)?.lines() {
        let record: Record = serde_json::from_str(line)?;
        let client = record
            .record
            .filter(|_| record.exit == 0)
            .ok_or("ordinary process failed")?;
        let mut history = vec![protocol.bos_id];
        for (turn, actual) in client.turns.into_iter().enumerate() {
            let (suffix, user) = encoder.encode_user_prefix_with_range(&actual.user, turn > 0);
            let user = user.ok_or("ordinary turn has no current user content")?;
            let start = history.len() + user.start;
            let end = history.len() + user.end;
            history.extend(suffix.tokens);
            if history != actual.prompt_ids {
                return Err(
                    format!("{} turn {turn}: exact prompt history mismatch", record.id).into(),
                );
            }
            history.extend(&actual.reply_ids);
            items.push(Item {
                id: record.id.clone(),
                turn,
                frame: delimiters.frame(actual.prompt_ids, start, end),
                trace: actual.role_action_trace,
                reply_count: actual.reply_ids.len(),
            });
        }
    }
    Ok(items)
}

fn split_reader<'a>(
    bytes: &'a [u8],
    magic: &[u8],
    tail_len: usize,
) -> Result<(&'a [u8], &'a [u8])> {
    let packed = bytes.strip_prefix(magic).ok_or("incorrect reader magic")?;
    let len = u32::from_le_bytes(
        packed
            .get(..4)
            .ok_or("truncated reader length")?
            .try_into()?,
    ) as usize;
    let (body, tail) = packed
        .get(4..)
        .and_then(|data| data.split_at_checked(len))
        .filter(|(_, tail)| tail.len() == tail_len)
        .ok_or("invalid reader body or extension length")?;
    Ok((body, tail))
}

#[derive(Default)]
struct Counts {
    no_binding: usize,
    tie: usize,
    defer: usize,
    take: usize,
    parent_tokens: usize,
}

fn write_inputs(
    directory: &Path,
    model: &IntegerDiscreteModel,
    items: &[Item],
    tokenizer: &ByteBpeTokenizer,
    attachment: Attachment,
) -> Result<Vec<usize>> {
    fs::create_dir(directory)?;
    let reader = model.role_action().ok_or("missing role-action reader")?;
    let bytes = reader.to_bytes();
    let (core, clauses) = split_reader(&bytes, b"UORACT04", 276)?;
    let (_, original) = split_reader(core, b"UORACT03", 552)?;
    packet::write_new(&directory.join("window.words"), original)?;
    packet::write_new(&directory.join("clause.words"), clauses)?;
    let roots = model.packed_codebook_roots();
    let mut counts = Vec::with_capacity(items.len());
    for (batch, chunk) in items.chunks(BATCH).enumerate() {
        let mut bytes = b"UORRPL01".to_vec();
        packet::put_u32(&mut bytes, [chunk.len() as u32, attachment as u32]);
        for item in chunk {
            let candidates =
                reader.clause_candidates(&item.frame.turn(), &roots, tokenizer, attachment)?;
            let candidates = candidates.entries();
            counts.push(candidates.len());
            packet::put_u32(&mut bytes, [candidates.len() as u32]);
            for candidate in candidates {
                packet::put_u32(&mut bytes, [candidate.slot.try_into()?]);
                for word in candidate.pair.first.iter().chain(&candidate.pair.second) {
                    bytes.extend(word.to_le_bytes());
                }
            }
        }
        packet::write_new(&directory.join(format!("batch-{batch}.clause")), &bytes)?;
    }
    Ok(counts)
}

fn read_clause(words: &mut packet::Words<'_>) -> Result<(u32, window_pair::Score)> {
    let count = words.word()?;
    let [target, distance, slot, votes] =
        [words.word()?, words.word()?, words.word()?, words.word()?];
    Ok((
        count,
        window_pair::Score {
            selected: (target != ABSENT).then_some(window_pair::Match {
                target,
                distance,
                slot,
                votes,
            }),
            distances: [words.word()?, words.word()?],
            slots: [words.word()?, words.word()?],
        },
    ))
}

fn receipt(
    model: &IntegerDiscreteModel,
    items: &[Item],
    counts: &[usize],
    attachment: Attachment,
    out: &Path,
) -> Result<()> {
    let reader = model.role_action().ok_or("missing role-action reader")?;
    let policy = reader
        .instruction_policy()
        .ok_or("missing original route policy")?;
    let windows = reader
        .window_policy()
        .ok_or("missing original window policy")?;
    if windows.entry != Entry::Ordered {
        return Err("relation replay requires original directed window fallback".into());
    }
    let anchors = policy
        .routes
        .iter()
        .map(|route| input::anchor_for(reader, route.key))
        .collect::<Result<Vec<_>>>()?;
    let roots = model.packed_codebook_roots();
    let mut totals = Counts::default();
    let mut details = Vec::with_capacity(items.len());
    for (batch, chunk) in items.chunks(BATCH).enumerate() {
        let work = out.join("writer").join(format!("batch-{batch}"));
        let clause = fs::read(work.join("device.words.clause-reads"))?;
        let slots = fs::read(work.join("device.words.window-slots"))?;
        let writer = fs::read(work.join("device.words"))?;
        let mut clause = packet::Words::new(&clause);
        let mut slots = packet::Words::new(&slots);
        let mut writer = packet::Words::new(&writer);
        for (i, actual) in chunk.iter().enumerate() {
            let (count, rank) = read_clause(&mut clause)?;
            let [admission, opening] = [slots.word()?, slots.word()?];
            let ending = [slots.word()?, slots.word()?, slots.word()?, slots.word()?];
            let path = packet::Trajectory::read(&mut writer)?;
            let expected = &actual.trace.routing;
            let context = || format!("{} reached turn {}", actual.id, actual.turn + 1);
            if count as usize != counts[batch * BATCH + i]
                || expected.clause.attachment != attachment
                || expected.clause.candidates != count
                || (count > 0).then(|| json!(rank)) != expected.clause.score
                || admission != expected.admission_slot.unwrap_or(ABSENT)
                || opening != expected.opening_slot.unwrap_or(ABSENT)
            {
                return Err(format!(
                    "{}: physical clause target, class distances, slots or attachment differ",
                    context()
                )
                .into());
            }
            let features = actual
                .frame
                .turn()
                .instruction_features(&roots, reader.signatures())?;
            let class_distances = |score: window_pair::Score| {
                [score.distances[0], score.distances[1], ABSENT, ABSENT]
            };
            let admission_distances = if count > 0 {
                class_distances(rank)
            } else {
                class_distances(
                    windows
                        .admission
                        .score(features.windows(1), window_pair::Mode::Ordered),
                )
            };
            let opening_distances = if path.admitted && path.has_declaration {
                let score = windows
                    .role
                    .score(features.windows(1), window_pair::Mode::Ordered);
                [score.distances[0], ABSENT, score.distances[1], ABSENT]
            } else {
                [ABSENT; 4]
            };
            if path.admission.distances != admission_distances
                || path.opening.distances != opening_distances
            {
                return Err(format!(
                    "{}: effective admission or original opening distances differ",
                    context()
                )
                .into());
            }

            let mut ending_distances = [ABSENT; 4];
            let mut ending_slots = [ABSENT; 4];
            if path.release_reached {
                let first = path
                    .verified_first
                    .as_ref()
                    .ok_or("release without authenticated first copy")?;
                let phase = policy
                    .released
                    .iter()
                    .find(|p| anchors[p.opening as usize].first == first.action)
                    .ok_or("release has no original signed phase")?;
                for target in 0..4 {
                    if let Some(hit) = windows
                        .ending
                        .nearest(&phase.bank, &features, target as u32)
                    {
                        ending_distances[target] = hit.distance;
                        ending_slots[target] = hit.offset;
                    }
                }
            }
            if path.release.distances != ending_distances || ending != ending_slots {
                return Err(
                    format!("{}: original release slot or distance differs", context()).into(),
                );
            }

            let status = match (count, rank.selected) {
                (0, None) if rank.distances == [ABSENT; 2] && rank.slots == [ABSENT; 2] => {
                    totals.no_binding += 1;
                    "no_binding"
                }
                (n, None)
                    if n > 0
                        && rank.distances[0] == rank.distances[1]
                        && rank.distances[0] != ABSENT =>
                {
                    totals.tie += 1;
                    "supported_tie"
                }
                (n, Some(choice)) if n > 0 && choice.target == 0 => {
                    totals.defer += 1;
                    "explicit_defer"
                }
                (n, Some(choice)) if n > 0 && choice.target == 1 => {
                    totals.take += 1;
                    "admit"
                }
                _ => return Err(format!("{}: inconsistent support or class", context()).into()),
            };
            if actual.trace.fallback {
                totals.parent_tokens += actual.reply_count;
            }
            details.push(json!({"id":actual.id,"turn":actual.turn+1,"status":status,
                "count":count,"relation_score":rank,"effective_admission":path.admission.chosen,
                "fallback":actual.trace.fallback,"parent_reply_tokens":if actual.trace.fallback {actual.reply_count} else {0},
                "learned_steps":path.steps.len(),"release_reached":path.release_reached,
                "admission_slot":admission,"opening_slot":opening,"ending_slots":ending}));
        }
        writer.finish()?;
        slots.finish()?;
        clause.finish()?;
    }
    packet::write_new(
        &out.join("clause-rows.json"),
        &serde_json::to_vec_pretty(&details)?,
    )?;
    let summary = json!({"attachment":attachment,"turns":items.len(),"no_binding":totals.no_binding,
        "supported_tie":totals.tie,"explicit_defer":totals.defer,"admit":totals.take,
        "ordinary_parent_reply_tokens":totals.parent_tokens,"integer_distance_and_slot_match":true,
        "clause_endpoint_source":"shared Rust typed candidate reader",
        "fallback_token_source":"original ordinary signed parent; CUDA checks the learned writer's abstention"});
    packet::write_new(
        &out.join("clause-parity.json"),
        &serde_json::to_vec_pretty(&summary)?,
    )?;
    println!("{summary}");
    Ok(())
}

fn run() -> Result<()> {
    let [artifact, codec, capture, device, out] = std::env::args_os()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "usage: clause-replay ARTIFACT TOKENIZER ORDINARY_JSONL DEVICE NEW_OUT")?;
    let (artifact, codec, capture, device, out) = (
        Path::new(&artifact),
        Path::new(&codec),
        Path::new(&capture),
        Path::new(&device),
        Path::new(&out),
    );
    let model = IntegerDiscreteModel::from_bytes(&fs::read(artifact)?)?;
    let attachment = model
        .role_action()
        .and_then(|r| r.clause_relation())
        .ok_or("artifact has no UORACT04 clause bank")?
        .attachment;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(codec)?)
        .ok_or("invalid bound tokenizer")?;
    let items = frames(&tokenizer, capture)?;
    if items.is_empty() {
        return Err("no reached ordinary relation turns to replay".into());
    }
    fs::create_dir(out)?;
    let directory = out.join("inputs");
    let counts = write_inputs(&directory, &model, &items, &tokenizer, attachment)?;
    std::env::set_var("UOR_WINDOW_WORDS", directory.join("window.words"));
    std::env::set_var("UOR_RELATION_WORDS", directory.join("clause.words"));
    std::env::set_var("UOR_RELATION_ROWS", directory);
    verify::ordinary(artifact, codec, capture, device, &out.join("writer"))?;
    receipt(&model, &items, &counts, attachment, out)
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
