mod squad;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const TOKENIZER: (&str, &str) = (
    "20261127-codex-visible-answer/panel/inputs/tokenizer.json",
    "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
);
const SCHEMA: &str = "uor-v4-full-reply-panel-v1";
const EOS: u16 = 1;
const COLORS: [&str; 2] = ["red", "blue"];

#[derive(Deserialize, Serialize, PartialEq, Eq, Clone)]
#[serde(deny_unknown_fields)]
struct Turn {
    role: String,
    content: String,
}

impl Turn {
    fn new(role: &str, content: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            content: content.into(),
        }
    }
}

#[derive(Serialize)]
struct Row {
    id: usize,
    prefix: Vec<u16>,
    expected: Vec<u16>,
}

struct History {
    turns: Vec<Turn>,
    prefix: Vec<u16>,
    expected: Vec<u16>,
    reference: String,
    evidence: Value,
}

impl History {
    fn trainer_row(&self, id: usize) -> Row {
        Row {
            id,
            prefix: self.prefix.clone(),
            expected: self.expected.clone(),
        }
    }
}

#[derive(Serialize)]
struct Projection<'a> {
    id: usize,
    messages: String,
    messages_sha256: String,
    prefix: &'a [u16],
}

fn require(condition: bool, message: &str) -> Result<()> {
    if !condition {
        return Err(message.into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn pinned(path: &Path, pin: (&str, &str)) -> Result<Vec<u8>> {
    let bytes = fs::read(path.join(pin.0))?;
    if digest(&bytes) != pin.1 {
        return Err(format!("input digest drift: {}", pin.0).into());
    }
    Ok(bytes)
}

fn encode(
    encoder: &DialogueEncoder<'_>,
    turns: &[Turn],
    reference: &str,
) -> Result<(Vec<u16>, Vec<u16>)> {
    let mut messages: Vec<_> = turns
        .iter()
        .map(|turn| Message {
            role: &turn.role,
            content: &turn.content,
        })
        .collect();
    let prefix = encoder.encode_assistant_prefix(&messages);
    messages.push(Message {
        role: "assistant",
        content: reference,
    });
    let document = encoder.encode_document(&messages);
    require(
        prefix.emitted_turns == turns.len()
            && document.emitted_turns == turns.len() + 1
            && prefix.special_token_occurrences == 0
            && document.special_token_occurrences == 0
            && !prefix.tokens.is_empty()
            && document.tokens.starts_with(&prefix.tokens)
            && document.response_mask.starts_with(&prefix.response_mask)
            && document.response_mask[prefix.tokens.len()..]
                .iter()
                .all(|&bit| bit == 1),
        "literal-role v2 did not serialize the exact prompt and full response",
    )?;
    let to_words = |ids: &[u32]| {
        ids.iter()
            .copied()
            .map(u16::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()
    };
    let expected = to_words(&document.tokens[prefix.tokens.len()..])?;
    require(
        expected.last() == Some(&EOS)
            && expected.len() >= 2
            && !expected[..expected.len() - 1].contains(&EOS),
        "reference lacks a single natural terminal EOS",
    )?;
    Ok((to_words(&prefix.tokens)?, expected))
}

fn synthetic(encoder: &DialogueEncoder<'_>, split: usize, cell: usize) -> Result<[History; 2]> {
    let far = cell & 1 == 1;
    let reverse_order = (cell >> 1) & 1;
    let assignment = cell >> 2;
    let names = [["Mira", "Jonah"], ["Clara", "Evan"]][split];
    let prior_user = ["Is the binder ready to use?", "Has the register arrived?"][split];
    let prior_reply = ["The binder is on the desk.", "It arrived this morning."][split];
    let mut record = [
        "The binder has two badge entries.",
        "The register lists a ribbon for each visitor.",
    ][split]
        .to_owned();
    for person in [reverse_order, 1 - reverse_order] {
        let name = names[person];
        let color = COLORS[person ^ assignment];
        let fact = if split == 0 {
            format!(" {name}'s badge color is {color}.")
        } else {
            format!(" The ribbon assigned to {name} is {color}.")
        };
        record.push_str(&fact);
    }
    let filler = [
        " The cover has a crease.",
        " A blank page follows this entry.",
    ][split];
    record.push_str(&filler.repeat(if far { 10 } else { 1 }));
    let make = |person: usize| -> Result<History> {
        let name = names[person];
        let question = if split == 0 {
            format!(" What badge color is recorded for {name}? Reply with one color.")
        } else {
            format!(" Give only the ribbon color that the register assigns to {name}.")
        };
        let turns = vec![
            Turn::new("user", prior_user),
            Turn::new("assistant", prior_reply),
            Turn::new("user", format!("{record}{question}")),
        ];
        let reference = COLORS[person ^ assignment];
        let (prefix, expected) = encode(encoder, &turns, reference)?;
        require(
            expected == [if reference == "red" { 677 } else { 924 }, EOS],
            "synthetic answer ID drift",
        )?;
        Ok(History {
            turns,
            prefix,
            expected,
            reference: reference.into(),
            evidence: json!({"far": far, "reverse_fact_order": reverse_order == 1, "assignment": assignment,
                "subjects": names, "requested": name, "record_bytes": record.len(), "question": question.trim_start()}),
        })
    };
    let [a, b] = [make(0)?, make(1)?];
    let question_a = a.turns[2]
        .content
        .get(record.len()..)
        .ok_or("invalid first question boundary")?;
    let question_b = b.turns[2]
        .content
        .get(record.len()..)
        .ok_or("invalid second question boundary")?;
    require(
        a.turns[..2] == b.turns[..2]
            && a.turns[2].content.starts_with(&record)
            && b.turns[2].content.starts_with(&record)
            && question_a.matches(names[0]).count() == 1
            && question_b.matches(names[1]).count() == 1
            && question_a.replacen(names[0], names[1], 1) == question_b,
        "synthetic pair changed beyond requested person",
    )?;
    Ok([a, b])
}

fn write_jsonl(out: &Path, rows: &[impl Serialize]) -> Result<String> {
    let mut bytes = Vec::new();
    for row in rows {
        serde_json::to_writer(&mut bytes, row)?;
        bytes.push(b'\n');
    }
    fs::write(out, &bytes)?;
    Ok(digest(&bytes))
}

fn write_json(out: &Path, value: &impl Serialize) -> Result<String> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    fs::write(out, &bytes)?;
    Ok(digest(&bytes))
}

fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    require(
        args.len() == 2,
        "usage: v4-paired-answer-panel RUNS OUTPUT_DIR",
    )?;
    let bytes = pinned(&args[0], TOKENIZER)?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    require(
        protocol.eos_id == u32::from(EOS),
        "ordinary EOS identity drift",
    )?;
    let encoder = protocol.bind(&tokenizer)?;
    let (real, census) = squad::select(&args[0], &tokenizer, &encoder)?;
    let out = &args[1];
    fs::create_dir(out)?;
    let client = out.join("client");
    fs::create_dir(&client)?;
    let mut projection = Vec::new();
    let mut truths = Vec::new();
    let mut rosters = Vec::new();
    let mut all_prefixes = std::collections::BTreeSet::new();

    for (split, published) in real.into_iter().enumerate() {
        let mut roster = Vec::new();
        for (cell, real_pair) in published.into_iter().enumerate() {
            let synthetic_pair = synthetic(&encoder, split, cell)?;
            for (domain, histories) in [("synthetic", synthetic_pair), ("squad_train", real_pair)] {
                let pair = projection.len() / 2;
                let [a, b] = histories;
                require(a.expected[0] != b.expected[0], "ambiguous paired opening")?;
                roster.push(json!({"pair": pair, "a": a.trainer_row(pair * 2), "b": b.trainer_row(pair * 2 + 1)}));
                for history in [a, b] {
                    let id = projection.len();
                    require(
                        all_prefixes.insert(history.prefix.clone()),
                        "duplicate full prefix",
                    )?;
                    let messages = format!("{id:03}.json");
                    let payload = serde_json::to_vec(&history.turns)?;
                    let restored: Vec<Turn> = serde_json::from_slice(&payload)?;
                    let (prefix, expected) = encode(&encoder, &restored, &history.reference)?;
                    require(
                        prefix == history.prefix && expected == history.expected,
                        "role round-trip changed literal IDs",
                    )?;
                    fs::write(client.join(&messages), &payload)?;
                    projection.push((id, messages, digest(&payload), prefix));
                    truths.push(
                        json!({"id": id, "pair": pair, "split": (["fit", "development"][split]),
                        "domain": domain, "reference": history.reference, "expected": expected,
                        "identity": history.evidence}),
                    );
                }
            }
        }
        rosters.push(json!({"schema": SCHEMA, "pairs": roster}));
    }
    require(
        projection.len() == 64,
        "panel must contain 64 ordered histories",
    )?;
    let projection: Vec<_> = projection
        .iter()
        .map(|(id, messages, hash, prefix)| Projection {
            id: *id,
            messages: messages.clone(),
            messages_sha256: hash.clone(),
            prefix,
        })
        .collect();
    let fit = write_json(&out.join("fit-roster.json"), &rosters[0])?;
    let dev = write_json(&out.join("dev-roster.json"), &rosters[1])?;
    let truth = write_jsonl(&out.join("truth.jsonl"), &truths)?;
    let serving = write_jsonl(&client.join("projection.jsonl"), &projection)?;
    write_json(
        &out.join("receipt.json"),
        &json!({
            "schema": "uor-r4.4398-panel/1", "history_count": 64,
            "tokenizer_sha256": TOKENIZER.1, "squad": census,
            "digests": {"fit-roster.json":fit, "dev-roster.json":dev,
                "truth.jsonl":truth, "client/projection.jsonl":serving}
        }),
    )?;
    Ok(())
}
