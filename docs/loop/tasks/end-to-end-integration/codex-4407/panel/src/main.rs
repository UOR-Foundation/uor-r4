mod grade;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, io::Write, path::Path};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TRAIN: &str = "fdf550806d80059cfcc203bf9b3570f113bab35fad07d95957825a826d1268e4";
const GUARD_PROJECTION: &str = "2ec14326d958501331b8dad49534fdb96307043ccc1c8097cb2cd01a25a92e57";
const GUARD_TRUTH: &str = "39f6fd93db3e803d7f69955d6443cf369c44f2790bf59cf9c46c0e8ad13199cd";

struct Slot {
    name: &'static str,
    passage: &'static str,
    answer: &'static str,
    target: &'static [u16],
}
const SLOTS: [Slot; 4] = [
    Slot {
        name: "city_rank",
        passage: "rank",
        answer: "first",
        target: &[1180, 1],
    },
    Slot {
        name: "education_rank",
        passage: "rank",
        answer: "second",
        target: &[459, 1257, 264, 1],
    },
    Slot {
        name: "founding_year",
        passage: "date",
        answer: "1891",
        target: &[223, 19, 26, 27, 19, 1],
    },
    Slot {
        name: "degree_year",
        passage: "date",
        answer: "1873",
        target: &[223, 19, 26, 25, 21, 1],
    },
];

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ids_sha(ids: &[u16]) -> String {
    let mut hash = Sha256::new();
    for id in ids {
        hash.update(id.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn authenticated(path: &Path, hash: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(
        sha(&bytes) == hash,
        &format!("input digest mismatch for {}", path.display()),
    )?;
    Ok(bytes)
}

fn read(path: &Path, hash: &str) -> Result<Value> {
    Ok(serde_json::from_slice(&authenticated(path, hash)?)?)
}

fn text(value: &Value) -> Result<&str> {
    value
        .as_str()
        .ok_or_else(|| "expected editorial or role text".into())
}

fn ensure_prefix(prefix: &[u16]) -> Result<()> {
    require(
        prefix.first() == Some(&0)
            && prefix.len() <= 3968
            && prefix[1..].iter().all(|i| (1..4096).contains(i)),
        "invalid bounded original-ID prefix",
    )
}

fn validate_question(question: &str) -> Result<()> {
    require(
        question.ends_with('?')
            && question.trim() == question
            && !question.contains('\n')
            && question
                .split(|c: char| !c.is_ascii_alphanumeric())
                .all(|part| {
                    SLOTS
                        .iter()
                        .all(|slot| !part.eq_ignore_ascii_case(slot.answer))
                }),
        "malformed question or literal answer leakage",
    )
}

fn boundary(encoder: &DialogueEncoder<'_>, message: &str, target: &Slot) -> Result<Vec<u16>> {
    let user = || Message {
        role: "user",
        content: message,
    };
    let pre = encoder.encode_assistant_prefix(&[user()]);
    let complete = encoder.encode_document(&[
        user(),
        Message {
            role: "assistant",
            content: target.answer,
        },
    ]);
    let suffix = complete
        .tokens
        .strip_prefix(pre.tokens.as_slice())
        .ok_or("answer changed causal prefix")?;
    require(
        pre.emitted_turns == 1
            && complete.emitted_turns == 2
            && pre.special_token_occurrences == 0
            && complete.special_token_occurrences == 0
            && suffix
                .iter()
                .copied()
                .eq(target.target.iter().map(|&i| u32::from(i))),
        "role segmentation or complete answer tape differs from authenticated expected IDs",
    )?;
    let prefix = pre
        .tokens
        .into_iter()
        .map(u16::try_from)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    ensure_prefix(&prefix)?;
    Ok(prefix)
}

fn lines(rows: &[Value]) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    for row in rows {
        serde_json::to_writer(&mut bytes, row)?;
        bytes.write_all(b"\n")?;
    }
    Ok(bytes)
}

fn document(value: &Value) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn write_packet(out: &Path, files: &[(&str, Vec<u8>)]) -> Result<()> {
    fs::create_dir(out)?;
    let mut manifest = String::new();
    for (file, bytes) in files {
        fs::write(out.join(file), bytes)?;
        manifest.push_str(&format!("{}  {file}\n", sha(bytes)));
    }
    fs::write(out.join("members.sha256"), &manifest)?;
    fs::write(
        out.join("SEALED"),
        format!("{}  members.sha256\n", sha(manifest.as_bytes())),
    )?;
    Ok(())
}

#[derive(Default)]
struct Tape {
    seen: BTreeMap<Vec<u16>, usize>,
    blind: Vec<Value>,
    labels: Vec<Value>,
    joins: Vec<Value>,
}

impl Tape {
    fn add(&mut self, prefix: &[u16], target: &[u16], row: usize) -> Result<()> {
        for (offset, &label) in target.iter().enumerate() {
            let sequence = [prefix, &target[..offset]].concat();
            require(
                !self.seen.contains_key(&sequence),
                "distinct canonical question boundaries collide exactly",
            )?;
            let id = self.blind.len();
            self.seen.insert(sequence.clone(), id);
            self.blind.push(json!({"id":id,"prefix":sequence}));
            self.labels.push(json!({"id":id,"target":label}));
            self.joins
                .push(json!({"request":id,"id":row,"offset":offset,"target":label}));
        }
        Ok(())
    }
}

fn train(
    encoder: &DialogueEncoder<'_>,
    editorial: &Value,
) -> Result<(Tape, Vec<(&'static str, Vec<u8>)>)> {
    let mut tape = Tape::default();
    for round in 0..3 {
        for (s, slot) in SLOTS.iter().enumerate() {
            let question = text(&editorial["questions"][slot.name][round])?;
            validate_question(question)?;
            let passage = text(&editorial["passages"][slot.passage])?;
            let prefix = boundary(encoder, &format!("{passage} {question}"), slot)?;
            tape.add(&prefix, slot.target, round * 4 + s)?;
        }
    }
    require(tape.labels.len() == 54, "unexpected training exposure")?;
    let repeated: Vec<_> = (0..3)
        .flat_map(|_| tape.labels[..18].iter().cloned())
        .collect();
    require(
        repeated
            .iter()
            .zip(&tape.labels)
            .all(|(a, b)| a["target"] == b["target"]),
        "training arms differ in target order",
    )?;
    let files = vec![
        ("blind.jsonl", lines(&tape.blind)?),
        ("diverse.jsonl", lines(&tape.labels)?),
        ("repeated.jsonl", lines(&repeated)?),
        ("joins.jsonl", lines(&tape.joins)?),
    ];
    Ok((tape, files))
}

fn reversal(original: &str, a: &str, b: &str) -> Result<String> {
    require(
        original.matches(a).count() == 1 && original.matches(b).count() == 1,
        "fact span is not unique",
    )?;
    let left = original.find(a).ok_or("missing first fact slot")?;
    let right = original.find(b).ok_or("missing second fact slot")?;
    require(
        left + a.len() <= right,
        "fact spans overlap or reverse order",
    )?;
    Ok(format!(
        "{}{b}{}{a}{}",
        &original[..left],
        &original[left + a.len()..right],
        &original[right + b.len()..]
    ))
}

fn eval(
    encoder: &DialogueEncoder<'_>,
    editorial: &Value,
    train_tape: &Tape,
    held: &Value,
    previous: &Path,
    out: &Path,
) -> Result<()> {
    let mut wordings = std::collections::BTreeSet::new();
    for (source, count) in [(editorial, 3), (held, 2)] {
        for slot in &SLOTS {
            let questions = source["questions"][slot.name]
                .as_array()
                .ok_or("missing wording family")?;
            require(questions.len() == count, "unexpected wording family count")?;
            for question in questions {
                let normalized: String = text(question)?
                    .chars()
                    .filter(|c| c.is_alphanumeric())
                    .flat_map(char::to_lowercase)
                    .collect();
                require(
                    wordings.insert(normalized),
                    "duplicate normalized wording across families or slots",
                )?;
            }
        }
    }
    for i in [0, 2] {
        let slot = &SLOTS[i];
        let original = text(&editorial["passages"][slot.passage])?;
        require(
            text(&held["passages"][slot.passage]["original"])? == original
                && text(&held["passages"][slot.passage]["swapped"])?
                    == reversal(original, slot.answer, SLOTS[i + 1].answer)?,
            "held editor changed canonical bytes outside the two fact slots",
        )?;
    }
    let mut rows = Vec::new();
    let mut truth = Vec::new();
    let mut tape = Tape::default();
    for (facts, family, cohort, source, index) in [
        ("original", "canonical", "fit_baseline", editorial, 0),
        ("original", "held1", "held_wording", held, 0),
        ("original", "held2", "held_wording", held, 1),
        ("swapped", "canonical", "fact_reversal", editorial, 0),
        ("swapped", "held1", "fact_reversal", held, 0),
        ("swapped", "held2", "fact_reversal", held, 1),
        ("original", "training1", "fit_seen_variants", editorial, 1),
        ("original", "training2", "fit_seen_variants", editorial, 2),
    ] {
        let fit = matches!(cohort, "fit_baseline" | "fit_seen_variants");
        for (i, slot) in SLOTS.iter().enumerate() {
            let other = &SLOTS[i ^ 1];
            let (target, opposite) = if facts == "original" {
                (slot, other)
            } else {
                (other, slot)
            };
            let passage = text(&held["passages"][slot.passage][facts])?;
            let question = text(&source["questions"][slot.name][index])?;
            validate_question(question)?;
            let message = format!("{passage} {question}");
            let prefix = boundary(encoder, &message, target)?;
            let id = rows.len();
            let begin = tape.blind.len();
            tape.add(&prefix, target.target, id)?;
            for (offset, r) in tape.blind[begin..].iter().enumerate() {
                let seq: Vec<u16> = serde_json::from_value(r["prefix"].clone())?;
                let origin = train_tape.seen.get(&seq);
                require(
                    origin.is_some() == fit,
                    "held/training teacher prefix collision or missing fit prefix",
                )?;
                if let Some(&position) = origin {
                    require(
                        train_tape.labels[position]["target"] == target.target[offset],
                        "fit replay changed an exact target",
                    )?;
                }
            }
            rows.push(
                json!({"id":id,"messages":[{"role":"user","content":message}],"prefix":prefix}),
            );
            truth.push(json!({"id":id,"cohort":cohort,"passage":slot.passage,"slot":slot.name,
                "family":family,"facts":facts,"target":target.target,"opposite_target":opposite.target,
                "prefix_u16le_sha256":ids_sha(&prefix)}));
        }
    }
    require(
        rows.len() == 32 && tape.blind.len() == 144,
        "unexpected fact and teacher census",
    )?;
    let prev_proj = read(&previous.join("projection.json"), GUARD_PROJECTION)?;
    let prev_truth = read(&previous.join("truth.json"), GUARD_TRUTH)?;
    require(
        prev_proj["tokenizer_sha256"] == TOKENIZER
            && prev_truth["projection_sha256"] == GUARD_PROJECTION,
        "guard receipts are not bound to the same tokenizer and projection",
    )?;
    let guard = prev_truth["rows"]
        .as_array()
        .ok_or("missing held guard records")?
        .iter()
        .filter(|r| r["cohort"] == "guard");
    for reference in guard {
        let original_id = reference["id"].as_u64().ok_or("invalid guard ID")? as usize;
        let old = &prev_proj["rows"][original_id];
        require(old["id"] == original_id, "invalid guard join")?;
        let prefix: Vec<u16> = serde_json::from_value(old["prefix"].clone())?;
        ensure_prefix(&prefix)?;
        let target: Vec<u16> = serde_json::from_value(reference["original"].clone())?;
        let hash = ids_sha(&prefix);
        require(
            reference["prefix_u16le_sha256"] == hash
                && !tape.seen.contains_key(&prefix)
                && !train_tape.seen.contains_key(&prefix)
                && target.last() == Some(&1)
                && target[..target.len() - 1]
                    .iter()
                    .all(|i| (2..4096).contains(i)),
            "invalid or colliding guard reference",
        )?;
        let messages = old["messages"]
            .as_array()
            .ok_or("missing guard roles")?
            .iter()
            .map(|r| {
                Ok(Message {
                    role: text(&r["role"])?,
                    content: text(&r["content"])?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let encoded = encoder.encode_assistant_prefix(&messages);
        require(
            encoded.emitted_turns == messages.len()
                && encoded.special_token_occurrences == 0
                && encoded
                    .tokens
                    .iter()
                    .copied()
                    .eq(prefix.iter().map(|&i| u32::from(i))),
            "ordinary guard prefix differs from stock role encoder",
        )?;
        let id = rows.len();
        rows.push(json!({"id":id,"messages":old["messages"],"prefix":prefix}));
        truth.push(
            json!({"id":id,"cohort":"guard","passage":null,"slot":null,"family":null,
            "facts":null,"target":target,"opposite_target":null,"prefix_u16le_sha256":hash}),
        );
    }
    require(rows.len() == 64, "expected 32 ordinary guard records")?;
    let projection = document(&json!({"schema":"uor-r4.4402-natural-prefixes/1",
        "tokenizer_sha256":TOKENIZER,"rows":rows}))?;
    let truth = document(&json!({"schema":"uor-r4.4407-wording-fact-truth/1",
        "projection_sha256":sha(&projection),"rows":truth}))?;
    write_packet(
        out,
        &[
            ("projection.json", projection),
            ("truth.json", truth),
            ("blind.jsonl", lines(&tape.blind)?),
            ("labels.jsonl", lines(&tape.labels)?),
            ("joins.jsonl", lines(&tape.joins)?),
            ("empty.jsonl", vec![]),
        ],
    )
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [mode, packet, cap, frozen, repeated, diverse, output] = args.as_slice() {
        if mode == "grade" {
            grade::run(
                Path::new(packet),
                cap.parse()?,
                [Path::new(frozen), Path::new(repeated), Path::new(diverse)],
                Path::new(output),
            );
            return Ok(());
        }
    }
    let [mode, tokenizer_path, editorial_path, rest @ ..] = args.as_slice() else {
        return Err("usage: train TOK TRAIN_EDITORIAL NEW | eval TOK TRAIN_EDITORIAL TRAIN_PANEL HELD HELD_SHA PREVIOUS_EVAL NEW | grade PACKET CAP FROZEN REPEATED DIVERSE NEW_GRADE".into());
    };
    let tok_bytes = authenticated(Path::new(tokenizer_path), TOKENIZER)?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let editorial = read(Path::new(editorial_path), TRAIN)?;
    let (tape, files) = train(&encoder, &editorial)?;
    match (mode.as_str(), rest) {
        ("train", [output]) => write_packet(Path::new(output), &files),
        ("eval", [train_panel, held_path, held_sha, previous, output]) => {
            let train_panel = Path::new(train_panel);
            let manifest = fs::read(train_panel.join("members.sha256"))?;
            let seal = fs::read(train_panel.join("SEALED"))?;
            require(
                seal == format!("{}  members.sha256\n", sha(&manifest)).as_bytes(),
                "unsealed training artifact",
            )?;
            for (name, bytes) in files {
                require(
                    fs::read(train_panel.join(name))? == bytes,
                    "sealed training output differs from its independently frozen source",
                )?;
                require(
                    std::str::from_utf8(&manifest)?
                        .lines()
                        .any(|line| line == format!("{}  {name}", sha(&bytes))),
                    "training seal did not bind expected file",
                )?;
            }
            let held = read(Path::new(held_path), held_sha)?;
            eval(
                &encoder,
                &editorial,
                &tape,
                &held,
                Path::new(previous),
                Path::new(output),
            )
        }
        _ => Err("invalid panel command".into()),
    }
}
