//! Select full natural continuations from the released D87 visible-answer records.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    env, fs,
    path::{Path, PathBuf},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const INPUT: &str = "b27d4b14538639095e9ca4828ddb9219aeb521c6fd216eccabe04d1fdff022e6";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

#[derive(Deserialize, Serialize)]
struct Turn {
    role: String,
    content: String,
}
#[derive(Deserialize)]
struct DonorTurn {
    answer: String,
}
#[derive(Deserialize)]
struct Record {
    id: String,
    source: String,
    messages: Vec<Turn>,
    turns: Vec<DonorTurn>,
}
struct Case {
    source_id: String,
    source: String,
    prompt: Turn,
    answer: String,
    prefix: Vec<u32>,
    expected: Vec<u32>,
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn normalized(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}
fn check(v: bool, message: &str) -> Result<()> {
    if !v {
        return Err(message.into());
    }
    Ok(())
}
fn read(path: &Path, pin: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    check(hash(&bytes) == pin, "source identity mismatch")?;
    Ok(bytes)
}
fn write(dir: &Path, name: &str, value: &Value) -> Result<String> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    fs::write(dir.join(name), &bytes)?;
    Ok(hash(&bytes))
}
fn u16_hash(ids: &[u32]) -> String {
    hash(
        &ids.iter()
            .flat_map(|id| (*id as u16).to_le_bytes())
            .collect::<Vec<_>>(),
    )
}
fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(Into::into).collect();
    let [records, tokenizer, out] = args.as_slice() else {
        return Err("usage: RECORDS TOKENIZER NEW_OUTPUT_DIR".into());
    };
    let bytes = read(records, INPUT)?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&read(tokenizer, TOKENIZER)?)
        .ok_or("tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let mut candidates = Vec::new();
    let mut total = 0;
    for line in std::str::from_utf8(&bytes)?.lines() {
        let record: Record = serde_json::from_str(line)?;
        total += 1;
        let (Some(prompt), Some(reply)) = (record.messages.first(), record.turns.first()) else {
            continue;
        };
        if record.messages.len() != 1 || record.turns.len() != 1 || prompt.role != "user" {
            continue;
        }
        let answer = &reply.answer;
        if answer
            .split(|c: char| !c.is_ascii_alphabetic())
            .filter(|s| s.len() >= 2)
            .count()
            < 4
        {
            continue;
        }
        let mut turns = vec![Message {
            role: "user",
            content: &prompt.content,
        }];
        let prefix = encoder.encode_assistant_prefix(&turns);
        if prefix.tokens.len() > 1078
            || prefix.special_token_occurrences != 0
            || prefix.emitted_turns != 1
        {
            continue;
        }
        turns.push(Message {
            role: "assistant",
            content: answer,
        });
        let doc = encoder.encode_document(&turns);
        if doc.emitted_turns != 2 || doc.special_token_occurrences != 0 {
            continue;
        }
        check(
            doc.tokens.starts_with(&prefix.tokens)
                && doc.response_mask.starts_with(&prefix.response_mask),
            "noncanonical role boundary",
        )?;
        let expected = &doc.tokens[prefix.tokens.len()..];
        if !(2..=32).contains(&expected.len()) {
            continue;
        }
        check(
            expected.last() == Some(&1)
                && expected[..expected.len() - 1]
                    .iter()
                    .all(|&i| (2..4096).contains(&i))
                && doc.response_mask[prefix.tokens.len()..]
                    .iter()
                    .all(|&b| b == 1),
            "reference mask or coverage",
        )?;
        if !expected[1..expected.len() - 1].iter().any(|id| {
            !prefix.tokens.contains(id)
                && tokenizer
                    .decode_bytes(&[*id])
                    .iter()
                    .any(u8::is_ascii_alphabetic)
        }) {
            continue;
        }
        candidates.push((
            hash(format!("4402/donor/{}", record.id).as_bytes()),
            Case {
                source_id: record.id,
                source: record.source,
                prompt: record.messages.into_iter().next().unwrap(),
                answer: answer.clone(),
                prefix: prefix.tokens,
                expected: expected.to_vec(),
            },
        ));
    }
    check(total == 4060, "TRAIN group count changed")?;
    candidates.sort_by(|a, b| a.0.cmp(&b.0));
    let mut prompts = BTreeSet::new();
    let mut answers = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let mut by_source: BTreeMap<String, VecDeque<Case>> = BTreeMap::new();
    for (_, case) in candidates {
        let prompt = normalized(&case.prompt.content);
        let answer = normalized(&case.answer);
        if prompts.contains(&prompt) || answers.contains(&answer) {
            continue;
        }
        check(
            ids.insert(case.source_id.clone()),
            "duplicate donor identifier",
        )?;
        prompts.insert(prompt);
        answers.insert(answer);
        by_source
            .entry(case.source.clone())
            .or_default()
            .push_back(case);
    }
    let available: BTreeMap<_, _> = by_source
        .iter()
        .map(|(s, q)| (s.clone(), q.len()))
        .collect();
    eprintln!("eligible by source {available:?}");
    let mut ordered = Vec::new();
    while ordered.len() < 64 {
        let before = ordered.len();
        for queue in by_source.values_mut() {
            if let Some(case) = queue.pop_front() {
                ordered.push(case)
            }
        }
        check(
            ordered.len() > before,
            "fewer than 64 distinct eligible donor responses",
        )?;
    }
    let mut splits = [Vec::new(), Vec::new()];
    for (index, case) in ordered.into_iter().take(64).enumerate() {
        splits[index % 2].push(case)
    }
    let mut projection = Vec::new();
    let mut truth = Vec::new();
    let mut roster = Vec::new();
    let mut counts = BTreeMap::new();
    for (split, cases) in splits.iter().enumerate() {
        let cohort = ["fit", "held"][split];
        for (index, pair) in cases.chunks_exact(2).enumerate() {
            let pair_id = 16 + split * 32 + index;
            let mut batch = Vec::new();
            for side in 0..2 {
                let c = &pair[side];
                let other = &pair[1 - side];
                let id = 2 * pair_id + side;
                *counts.entry(format!("{cohort}/{}", c.source)).or_insert(0) += 1;
                projection.push(json!({"id":id,"prefix":c.prefix,"messages":[&c.prompt]}));
                truth.push(json!({"id":id,"pair":pair_id,"partner_id":2*pair_id+1-side,"cohort":cohort,"domain":"d87","prefix_u16le_sha256":u16_hash(&c.prefix),"original":c.expected,"exchanged":other.expected,"source_group":c.source_id,"source":c.source,"reference":c.answer,"history_evidence":{"entire_answer_in_prompt":normalized(&c.prompt.content).contains(&normalized(&c.answer)),"target_presence_scope":"original prompt IDs"}}));
                batch.push(json!({"id":id,"prefix":c.prefix,"expected":c.expected}));
            }
            if split == 0 {
                roster.push(json!({"pair":pair_id,"a":batch[0],"b":batch[1]}))
            }
        }
    }
    fs::create_dir(out)?;
    let projection_pin = write(
        out,
        "projection.json",
        &json!({"schema":"uor-r4.4402-natural-prefixes/1","tokenizer_sha256":TOKENIZER,"rows":projection}),
    )?;
    write(
        out,
        "truth.json",
        &json!({"schema":"uor-r4.4402-natural-truth/1","projection_sha256":projection_pin,"rows":truth}),
    )?;
    write(
        out,
        "roster.json",
        &json!({"schema":"uor-v4-full-reply-roster-v1","pairs":roster}),
    )?;
    write(
        out,
        "receipt.json",
        &json!({"source_sha256":INPUT,"source_groups":total,"eligible_by_source":available,"selected_by_split_source":counts,"selected_distinct":64,"max_prefix":1078,"cap":32}),
    )?;
    Ok(())
}
