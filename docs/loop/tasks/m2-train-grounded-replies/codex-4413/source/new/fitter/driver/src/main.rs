use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, env, fs, path::Path};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const PARENT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
const MANIFEST: &str = "da32842570930d568c26a83349baf61d96001840583041dd0adbb3de722f95a5";
const CANDIDATES: &str = "971820aa634ca3bb97858ecdd39ec10881e51dc7a9704f2952cb9951fd4a0cbd";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const STOCK: &str = "35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47";
const OMIT: &str = "c650119d7b634992d6431d5f07d966c9d55ba49c2ea1684552a5a28eb1174e04";
const DEVICE: &str = "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41";
const EPOCHS: usize = 32;
const LANES: usize = 4;

#[cfg(feature = "cuda")]
include!(concat!(env!("OUT_DIR"), "/stock.rs"));
#[cfg(feature = "cuda")]
mod device;

fn ensure(ok: bool, reason: &str) -> Result<()> {
    if !ok {
        return Err(reason.into());
    }
    Ok(())
}
fn sha(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn pinned(path: impl AsRef<Path>, pin: &str) -> Result<Vec<u8>> {
    let path = path.as_ref();
    let data = fs::read(path)?;
    ensure(
        sha(&data) == pin,
        &format!("digest mismatch for {}", path.display()),
    )?;
    Ok(data)
}

include!("reused-batch.inc");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Plan {
    Stock,
    Null,
    Asked,
    Rival,
}
impl Plan {
    const ALL: [Self; 4] = [Self::Stock, Self::Null, Self::Asked, Self::Rival];
    fn name(self) -> &'static str {
        match self {
            Self::Stock => "stock-unmasked",
            Self::Null => "zero-redirection",
            Self::Asked => "omit-asked",
            Self::Rival => "omit-rival",
        }
    }
}
#[derive(Deserialize)]
struct Prompt {
    id: usize,
    messages: [User; 1],
    prefix: Vec<u16>,
}
#[derive(Deserialize)]
struct User {
    role: String,
    content: String,
}
#[derive(Deserialize)]
struct Time {
    source_kv_t: [Vec<usize>; 2],
    target_token_t: Vec<usize>,
    next_id_input_t: Vec<usize>,
    eos_token_t: usize,
    eos_input_t: usize,
    eos_mask: Vec<u8>,
}
#[derive(Deserialize)]
struct Row {
    id: usize,
    pair_id: String,
    edition: usize,
    question_slot: usize,
    question_source_id: String,
    prompt: Prompt,
    input_ids: Vec<u16>,
    target_ids: Vec<u16>,
    response_mask: Vec<u8>,
    timing: Time,
}
#[derive(Deserialize)]
struct LaneRef {
    row_id: usize,
    asked_source_slot: usize,
    rival_source_slot: usize,
}
#[derive(Deserialize)]
struct Block {
    pair_id: String,
    edited_source_slot: usize,
    lanes: [LaneRef; LANES],
}
#[derive(Deserialize)]
struct Projection {
    blocks: Vec<Block>,
}

#[derive(Deserialize)]
struct Candidate {
    group: Source,
}
#[derive(Deserialize)]
struct Source {
    id: String,
    article: String,
    paragraph_index: usize,
    edited_slot: usize,
    passage: String,
    edited_passage: String,
    questions: [Question; 2],
}
#[derive(Deserialize)]
struct Question {
    id: String,
    question: String,
    answer: String,
    edited_answer: String,
    start: usize,
    end: usize,
    edited_start: usize,
    edited_end: usize,
}

fn verify_row(
    row: &Row,
    source: &Source,
    tok: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
) -> Result<[Vec<usize>; 2]> {
    let original = row.edition == 0;
    let passage = if original {
        &source.passage
    } else {
        &source.edited_passage
    };
    let q = source
        .questions
        .get(row.question_slot)
        .ok_or("question slot outside source")?;
    let user = format!("{passage} {}", q.question);
    let answer = if original {
        &q.answer
    } else {
        &q.edited_answer
    };
    ensure(
        row.prompt.id == row.id
            && row.question_source_id == q.id
            && row.prompt.messages[0].role == "user"
            && row.prompt.messages[0].content == user,
        "ordinary message differs from authenticated source",
    )?;
    let msg = Message {
        role: "user",
        content: &user,
    };
    let (open, range) = encoder.encode_assistant_prefix_with_user_range(&[msg]);
    let all = encoder.encode_document(&[
        Message {
            role: "user",
            content: &user,
        },
        Message {
            role: "assistant",
            content: answer,
        },
    ]);
    let n = row.prompt.prefix.len();
    let end = row.input_ids.len();
    let t = &row.timing;
    ensure(
        n > 64
            && row.target_ids.len() == 6
            && end == n + 6
            && open.emitted_turns == 1
            && all.emitted_turns == 2
            && open.special_token_occurrences == 0
            && all.special_token_occurrences == 0
            && open
                .tokens
                .into_iter()
                .eq(row.prompt.prefix.iter().copied().map(u32::from))
            && all
                .tokens
                .into_iter()
                .eq(row.input_ids.iter().copied().map(u32::from))
            && row.input_ids.starts_with(&row.prompt.prefix)
            && row.input_ids[n..] == row.target_ids
            && all.response_mask == row.response_mask
            && row.response_mask.len() == end
            && row
                .response_mask
                .iter()
                .enumerate()
                .all(|(i, &m)| m == u8::from(i >= n))
            && row.target_ids.last() == Some(&1)
            && t.target_token_t.iter().copied().eq(n..end)
            && t.next_id_input_t.iter().copied().eq(n - 1..end - 1)
            && t.eos_token_t == end - 1
            && t.eos_input_t == end - 2
            && t.eos_mask.len() == end
            && t.eos_mask
                .iter()
                .enumerate()
                .all(|(i, &m)| m == u8::from(i == end - 1)),
        "ordinary target, native IDs, response mask, or EOS timing differs",
    )?;
    let range = range.ok_or("missing original-token user range")?;
    let mut pieces = Vec::new();
    let mut joined = Vec::new();
    for t in range {
        let start = joined.len();
        joined.extend(tok.decode_bytes(&[u32::from(row.prompt.prefix[t])]));
        pieces.push((t, start..joined.len()));
    }
    ensure(
        joined == format!(" {user}").as_bytes(),
        "native user token bytes changed",
    )?;
    let mut sites = [Vec::new(), Vec::new()];
    for (slot, q) in source.questions.iter().enumerate() {
        let (start, end, text) = if original {
            (q.start, q.end, &q.answer)
        } else {
            (q.edited_start, q.edited_end, &q.edited_answer)
        };
        ensure(
            end.checked_sub(start) == Some(4)
                && passage.as_bytes().get(start..end) == Some(text.as_bytes()),
            "authenticated source slice differs from annotated value",
        )?;
        // One literal leading space is part of the user serialization.
        let (a, b) = (start + 1, end + 1);
        for (t, bytes) in &pieces {
            if bytes.start < b && a < bytes.end {
                ensure(
                    a <= bytes.start && bytes.end <= b,
                    "a source token straddles the certified source bytes",
                )?;
                sites[slot].push(*t);
            }
        }
        ensure(
            sites[slot].len() == 4
                && sites[slot][0] > 0
                && sites[slot][3] < n - 64
                && sites[slot].windows(2).all(|w| w[0] + 1 == w[1]),
            "source geometry differs",
        )?;
    }
    ensure(
        sites[0][3] < sites[1][0] && sites == row.timing.source_kv_t,
        "packet source times disagree with native byte-span reconstruction",
    )?;
    Ok(sites)
}

struct Ready {
    batch: Batch,
    id: String,
    rows: [usize; LANES],
    packet_sites: [[Vec<usize>; 2]; LANES],
    certified_sites: [[Vec<usize>; 2]; LANES],
    asked: [usize; LANES],
    rival: [usize; LANES],
}
impl Ready {
    fn omission(&self, plan: Plan) -> Result<Vec<u8>> {
        let mut mask = vec![0; self.batch.mask.len()];
        for lane in 0..LANES {
            let slot = match plan {
                Plan::Stock | Plan::Null => continue,
                Plan::Asked => self.asked[lane],
                Plan::Rival => self.rival[lane],
            };
            for &t in &self.packet_sites[lane][slot] {
                mask[lane * self.batch.stride + t] = 1;
            }
        }
        self.validate(&mask, plan)?;
        Ok(mask)
    }
    fn validate(&self, mask: &[u8], plan: Plan) -> Result<()> {
        let b = &self.batch;
        ensure(mask.len() == b.mask.len(), "omission mask length differs")?;
        for (lane, row) in mask.chunks_exact(b.stride).enumerate() {
            let n = b.lens[lane] as usize - 6;
            let expected: &[usize] = match plan {
                Plan::Stock | Plan::Null => &[],
                Plan::Asked => &self.certified_sites[lane][lane % 2],
                Plan::Rival => &self.certified_sites[lane][1 - (lane % 2)],
            };
            ensure(
                row.iter().enumerate().all(|(t, &m)| {
                    m == u8::from(expected.contains(&t)) && (m == 0 || (t > 0 && t < n - 64))
                }),
                "omission mask disagrees with independently reconstructed lane source bytes",
            )?;
        }
        Ok(())
    }
}

fn load(packet: &str, candidates: &str, token: &str) -> Result<Vec<Ready>> {
    let dir = Path::new(packet);
    pinned(dir.join("members.sha256"), MANIFEST)?;
    let rows_raw = pinned(
        dir.join("unique-histories.jsonl"),
        "e940567a2f62a62b0e0b461db5cf4cb6e8e27e522250c641557660db4d4f24e0",
    )?;
    let projection: Projection = serde_json::from_slice(&pinned(
        dir.join("treatment-projection.json"),
        "8f684c26a5908b02dac5cfc666938a3f84b0103a016c7b5f9560cc8b0fb945d0",
    )?)?;
    let receipt: Value = serde_json::from_slice(&pinned(
        dir.join("receipt.json"),
        "3b12d024e0d8acb11a3ae53e9aa10373390129a9c2495cc51b2d74ecccc32064",
    )?)?;
    ensure(
        receipt["inputs"]["candidates_sha256"] == CANDIDATES
            && receipt["inputs"]["tokenizer_sha256"] == TOKENIZER,
        "packet input identity differs",
    )?;
    let rows: Vec<Row> = lines(&rows_raw)?;
    let source: Vec<Candidate> = lines(&pinned(candidates, CANDIDATES)?)?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(token, TOKENIZER)?)
        .ok_or("invalid frozen tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tok)?;
    let encoder = protocol.bind(&tok)?;
    ensure(
        rows.len() == 12
            && projection.blocks.len() == 4
            && rows
                .iter()
                .enumerate()
                .all(|(i, r)| r.id == i && r.edition < 3 && r.question_slot < 2)
            && rows
                .iter()
                .map(|r| &r.prompt.prefix)
                .collect::<BTreeSet<_>>()
                .len()
                == 12,
        "wrong packet roster",
    )?;
    let mut certified = Vec::new();
    for row in &rows {
        let reference = &source
            .iter()
            .find(|c| c.group.id == row.pair_id)
            .ok_or("missing authenticated source pair")?
            .group;
        let slot = row.edition.saturating_sub(1);
        let matching: Vec<_> = source
            .iter()
            .map(|c| &c.group)
            .filter(|s| {
                s.article == reference.article
                    && s.paragraph_index == reference.paragraph_index
                    && s.passage == reference.passage
                    && s.edited_slot == slot
                    && s.questions.each_ref().map(|q| &q.id)
                        == reference.questions.each_ref().map(|q| &q.id)
            })
            .collect();
        let [picked] = matching.as_slice() else {
            return Err("nonunique edition source".into());
        };
        certified.push(verify_row(row, picked, &tok, &encoder)?);
    }
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    let mut refs = [0; 12];
    for block in projection.blocks {
        let s = block.edited_source_slot;
        ensure(
            s < 2 && seen.insert((block.pair_id.clone(), s)),
            "repeated directional block",
        )?;
        let mut lane_rows = Vec::new();
        for (i, lane) in block.lanes.iter().enumerate() {
            let row = rows
                .get(lane.row_id)
                .ok_or("lane id outside unique roster")?;
            ensure(
                row.pair_id == block.pair_id
                    && row.question_slot == i % 2
                    && lane.asked_source_slot == row.question_slot
                    && lane.rival_source_slot == 1 - row.question_slot
                    && row.edition == if i < 2 { 0 } else { s + 1 },
                "lane does not join its authenticated directional row and selectors",
            )?;
            refs[row.id] += 1;
            lane_rows.push(row);
        }
        let group = Group {
            group_id: format!("{}:{}", block.pair_id, s),
            lanes: std::array::from_fn(|i| Lane {
                id: lane_rows[i].id,
                input_ids: lane_rows[i].input_ids.clone(),
                response_mask: lane_rows[i].response_mask.clone(),
            }),
        };
        result.push(Ready {
            batch: Batch::pack(&group)?,
            id: group.group_id,
            rows: group.lanes.each_ref().map(|l| l.id),
            packet_sites: std::array::from_fn(|i| lane_rows[i].timing.source_kv_t.clone()),
            certified_sites: std::array::from_fn(|i| certified[lane_rows[i].id].clone()),
            asked: block.lanes.each_ref().map(|l| l.asked_source_slot),
            rival: block.lanes.each_ref().map(|l| l.rival_source_slot),
        });
    }
    ensure(
        refs.iter()
            .zip(&rows)
            .all(|(&n, r)| n == if r.edition == 0 { 2 } else { 1 }),
        "directional schedule duplicates or drops an edition",
    )?;
    Ok(result)
}

fn lines<T: serde::de::DeserializeOwned>(raw: &[u8]) -> Result<Vec<T>> {
    Ok(std::str::from_utf8(raw)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<Vec<T>, _>>()?)
}

fn host(ready: &[Ready]) -> Result<Value> {
    let mut blocks = Vec::new();
    for block in ready {
        let mut masks = Vec::new();
        for arm in Plan::ALL {
            let mask = block.omission(arm)?;
            let count: usize = mask.iter().map(|&m| usize::from(m)).sum();
            ensure(
                count
                    == if matches!(arm, Plan::Asked | Plan::Rival) {
                        16
                    } else {
                        0
                    },
                "unequal omission budget",
            )?;
            masks.push(json!({"plan":arm.name(),"mask_sha256":sha(&mask),"selected":count}));
        }
        let mut shifted = block.omission(Plan::Asked)?;
        let a = block.certified_sites[0][0][0];
        shifted[a] = 0;
        shifted[a - 1] = 1;
        ensure(
            block.validate(&shifted, Plan::Asked).is_err(),
            "same-width shifted mask accepted",
        )?;
        ensure(
            block
                .validate(&block.omission(Plan::Rival)?, Plan::Asked)
                .is_err(),
            "swapped role mask accepted",
        )?;
        let mut eos = block.omission(Plan::Null)?;
        eos[block.batch.lens[0] as usize - 1] = 1;
        ensure(
            block.validate(&eos, Plan::Null).is_err(),
            "EOS omission accepted",
        )?;
        blocks.push(
            json!({"block":block.id,"rows":block.rows,"stride":block.batch.stride,"masks":masks}),
        );
    }
    let mut schedule = Vec::new();
    for epoch in 0..EPOCHS {
        for i in 0..ready.len() {
            schedule.push(&ready[(i + epoch) % ready.len()].id);
        }
    }
    Ok(
        json!({"schema":"uor-r4.real-kv-fitter-host/1","device_execution":false,
        "packet_members_sha256":MANIFEST,"candidate_source_sha256":CANDIDATES,
        "tokenizer_sha256":TOKENIZER,"unique_ordinaries":12,"blocks":blocks,
        "sweeps":EPOCHS,"steps":schedule.len(),"schedule_sha256":sha(&serde_json::to_vec(&schedule)?),
        "supervised_ids_per_sweep":ready.iter().map(|b| b.batch.supervised).sum::<usize>(),
        "protected_optimizer_scope":"layer 4 K/V only",
        "negative_controls":["same-width shifted site","swapped source role","EOS as source"]}),
    )
}

mod compare;
mod release;

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [mode, packet, candidates, tokenizer] if mode == "host-controls" => {
            println!("{}", host(&load(packet, candidates, tokenizer)?)?);
        }
        [mode, tail @ ..] if mode == "check-release" => {
            release::verified_host(tail, false)?;
            println!("{}", json!({"release_valid":true,"device_execution":false}));
        }
        [mode, tail @ ..] if mode == "compare" => println!("{}", compare::compare(tail)?),
        #[cfg(feature = "cuda")]
        [mode, go, go_sha, fit, fit_sha, launcher, name] if mode == "fit" => {
            let own = fs::read_link("/proc/self/exe")?;
            let auth = release::authorize(
                release::FilePin {
                    path: go.into(),
                    sha256: go_sha.into(),
                },
                release::FilePin {
                    path: fit.into(),
                    sha256: fit_sha.into(),
                },
                &own,
                Path::new(launcher),
                false,
            )?;
            let plan = Plan::ALL
                .into_iter()
                .find(|p| p.name() == name)
                .ok_or("unexpected fit plan")?;
            let packet = Path::new(&auth.packet_members.path)
                .parent()
                .ok_or("packet directory missing")?;
            let ready = load(
                packet.to_str().ok_or("bad packet path")?,
                &auth.candidates.path,
                &auth.tokenizer.path,
            )?;
            host(&ready)?;
            device::run(&auth, go_sha, fit_sha, plan, &ready)?;
        }
        _ => return Err("expected host-controls, check-release, compare, or reviewed fit".into()),
    }
    Ok(())
}
