use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, env, fs, io::Write, path::Path};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const TOKENIZER_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const COLORS: [&str; 2] = ["red", "blue"];

struct Split {
    name: &'static str,
    people: [&'static str; 2],
    descriptors: [&'static str; 2],
    relations: [&'static str; 2],
    questions: [[&'static str; 2]; 2],
}

const FIT: Split = Split {
    name: "fit",
    people: ["Mira", "Owen"],
    descriptors: ["muted", "glossy"],
    relations: [
        "{person}'s card reads {value}.",
        "{person} registered a swatch labeled {value}.",
    ],
    questions: [
        [
            "For {person}, reply with just the color.",
            "For {person}, reply with the color and its following descriptor verbatim.",
        ],
        [
            "Copy the color word from {person}'s label using the original spelling. Return this single word by itself.",
            "Copy {person}'s color and following descriptor.",
        ],
    ],
};

const DEV: Split = Split {
    name: "dev",
    people: ["Nora", "Felix"],
    descriptors: ["glossy", "muted"],
    relations: [
        "The tag assigned to {person} says {value}.",
        "On the inventory sheet, {person} has the entry {value}.",
    ],
    questions: [
        [
            "Give the color in {person}'s entry and stop there.",
            "Transcribe the color in {person}'s entry plus the descriptor directly after it.",
        ],
        [
            "What single color word starts the label associated with {person}? Give the original word on its own, with nothing after it.",
            "What color and descriptor start the label associated with {person}?",
        ],
    ],
};

#[derive(Clone, Serialize)]
struct Turn {
    role: &'static str,
    content: String,
}

#[derive(Serialize)]
struct Blind {
    pair_id: usize,
    case_id: usize,
    messages: Vec<Turn>,
}

#[derive(Serialize)]
struct Truth {
    pair_id: usize,
    case_id: usize,
    mode: &'static str,
    answer_text: String,
    answer_ids: Vec<u32>,
    source_message: usize,
    source_byte_start: usize,
    source_byte_end: usize,
    opening_byte_start: usize,
    opening_byte_end: usize,
    source_token_start: usize,
    source_token_end: usize,
    opening_ids: Vec<u32>,
    descriptor_ids: Vec<u32>,
    eos_id: u32,
    relation: usize,
    instruction: usize,
    person: usize,
    reverse_fact_order: usize,
    color_assignment: usize,
}

#[derive(Serialize)]
struct Example {
    id: usize,
    prefix: Vec<u32>,
    expected: Vec<u32>,
}

fn ensure(ok: bool, error: &str) -> Result<()> {
    if !ok {
        return Err(error.into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn jsonl<T: Serialize>(path: &Path, rows: impl Iterator<Item = T>) -> Result<()> {
    let mut file = fs::File::create_new(path)?;
    for row in rows {
        serde_json::to_writer(&mut file, &row)?;
        writeln!(file)?;
    }
    Ok(())
}

fn render(template: &str, person: &str, value: &str) -> String {
    template
        .replace("{person}", person)
        .replace("{value}", value)
}

fn order(split: &str, domain: &str, count: usize) -> Vec<usize> {
    let mut indices: Vec<_> = (0..count).collect();
    indices.sort_by_key(|i| digest(format!("4401/{split}/{domain}/{i}").as_bytes()));
    indices
}

fn build_split(
    split: &Split,
    split_base: usize,
    output: &Path,
    tokenizer: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
    eos: u32,
) -> Result<serde_json::Value> {
    let pair_ids = order(split.name, "pairs", 32);
    let case_ids = order(split.name, "cases", 64);
    let mut rows = Vec::new();
    let mut fit = Vec::new();
    let mut heads = BTreeSet::new();
    let mut next_ids = BTreeSet::new();
    let mut max_prefix = 0;
    let mut max_reply = 0;
    let mut short_prompt_is_longer = 0;
    for cell in 0..32 {
        let relation = cell & 1;
        let instruction = (cell >> 1) & 1;
        let person = (cell >> 2) & 1;
        let reverse_fact_order = (cell >> 3) & 1;
        let color_assignment = (cell >> 4) & 1;
        let pair_id = split_base / 2 + pair_ids[cell];
        let name = split.people[person];
        let color = COLORS[person ^ color_assignment];
        let descriptor = split.descriptors[person];
        let full_answer = format!("{color} {descriptor}");
        let opening_surface = format!(" {color}");
        let descriptor_surface = format!(" {descriptor}");
        let long_surface = format!(" {full_answer}");
        let opening_ids = tokenizer.encode(&opening_surface);
        let descriptor_ids = tokenizer.encode(&descriptor_surface);
        let long_ids = tokenizer.encode(&long_surface);
        ensure(
            opening_ids.len() == 1
                && !descriptor_ids.is_empty()
                && long_ids == [opening_ids.as_slice(), descriptor_ids.as_slice()].concat()
                && tokenizer.decode_bytes(&long_ids) == long_surface.as_bytes()
                && !long_ids.contains(&eos),
            "expected one shared opening BPE ID and separate descriptor BPE IDs",
        )?;
        heads.insert(opening_ids[0]);
        next_ids.insert(descriptor_ids[0]);

        let record = [reverse_fact_order, reverse_fact_order ^ 1]
            .map(|subject| {
                let value = format!(
                    "{} {}",
                    COLORS[subject ^ color_assignment],
                    split.descriptors[subject]
                );
                render(split.relations[relation], split.people[subject], &value)
            })
            .join(" ");
        let mut matches = record.match_indices(&full_answer);
        let (source_byte_start, _) = matches.next().ok_or("missing source opening")?;
        ensure(matches.next().is_none(), "source is ambiguous")?;
        let source_byte_end = source_byte_start + color.len();
        let physical_byte_start = source_byte_start
            .checked_sub(1)
            .ok_or("opening must be internal to the original user turn")?;
        ensure(
            record.as_bytes().get(physical_byte_start..source_byte_end)
                == Some(opening_surface.as_bytes()),
            "original token byte span must include its raw leading whitespace",
        )?;

        let mut examples = Vec::new();
        let mut shared_span = None;
        for mode in 0..2 {
            let case_id = split_base + case_ids[2 * cell + mode];
            let instruction_text = render(split.questions[instruction][mode], name, "");
            let turns = vec![
                Turn {
                    role: "user",
                    content: "I have a record to check.".into(),
                },
                Turn {
                    role: "assistant",
                    content: "Please provide the record.".into(),
                },
                Turn {
                    role: "user",
                    content: format!("{record} {instruction_text}"),
                },
            ];
            let messages: Vec<_> = turns
                .iter()
                .map(|turn| Message {
                    role: turn.role,
                    content: &turn.content,
                })
                .collect();
            let (encoded, user_range) = encoder.encode_assistant_prefix_with_user_range(&messages);
            let user_range = user_range.ok_or("missing current user range")?;
            ensure(
                encoded.emitted_turns == turns.len() && encoded.special_token_occurrences == 0,
                "V2 role history or special-token drift",
            )?;
            let body = format!(" {}", turns[2].content);
            let user_ids = &encoded.tokens[user_range.clone()];
            ensure(
                tokenizer.decode_bytes(user_ids) == body.as_bytes(),
                "current user's decoded V2 bytes differ from original",
            )?;
            let mut cursor = 0;
            let mut absolute_opening = None;
            for (i, id) in user_ids.iter().copied().enumerate() {
                let token_bytes = tokenizer.decode_bytes(&[id]);
                if cursor == source_byte_start
                    && token_bytes == opening_surface.as_bytes()
                    && id == opening_ids[0]
                {
                    absolute_opening = Some(user_range.start + i);
                }
                cursor += token_bytes.len();
            }
            let source_token_start =
                absolute_opening.ok_or("original opening address is not copyable")?;
            ensure(cursor == body.len(), "V2 body byte accounting drift")?;
            let source_token_end = source_token_start + opening_ids.len();
            let source_long_end = source_token_start + long_ids.len();
            ensure(
                source_long_end <= user_range.end
                    && encoded.tokens[source_token_start..source_long_end] == long_ids,
                "original source descriptor differs from expected IDs",
            )?;
            let source_prefix = &encoded.tokens[..source_long_end];
            match &shared_span {
                None => shared_span = Some((source_token_start, source_prefix.to_vec())),
                Some((start, ids)) => ensure(
                    *start == source_token_start && ids == source_prefix,
                    "matched finality pair changed original source coordinates or IDs",
                )?,
            }

            let mut answer_ids = if mode == 0 {
                opening_ids.clone()
            } else {
                long_ids.clone()
            };
            answer_ids.push(eos);
            let answer_text = if mode == 0 {
                color.to_owned()
            } else {
                full_answer.clone()
            };
            let mut completed = messages;
            completed.push(Message {
                role: "assistant",
                content: &answer_text,
            });
            let document = encoder.encode_document(&completed);
            ensure(
                document.tokens == [encoded.tokens.as_slice(), answer_ids.as_slice()].concat(),
                "complete V2 message does not reproduce prefix plus canonical answer and EOS",
            )?;
            max_prefix = max_prefix.max(encoded.tokens.len());
            max_reply = max_reply.max(answer_ids.len());
            examples.push(Example {
                id: case_id,
                prefix: encoded.tokens,
                expected: answer_ids.clone(),
            });
            rows.push((
                Blind {
                    pair_id,
                    case_id,
                    messages: turns,
                },
                Truth {
                    pair_id,
                    case_id,
                    mode: ["short", "long"][mode],
                    answer_text,
                    answer_ids,
                    source_message: 2,
                    source_byte_start: physical_byte_start,
                    source_byte_end,
                    opening_byte_start: source_byte_start,
                    opening_byte_end: source_byte_end,
                    source_token_start,
                    source_token_end,
                    opening_ids: opening_ids.clone(),
                    descriptor_ids: descriptor_ids.clone(),
                    eos_id: eos,
                    relation,
                    instruction,
                    person,
                    reverse_fact_order,
                    color_assignment,
                },
            ));
        }
        let [a, b]: [Example; 2] = examples
            .try_into()
            .map_err(|_| "expected two paired arms")?;
        ensure(
            a.prefix != b.prefix,
            "paired wordings yield identical prefix IDs",
        )?;
        short_prompt_is_longer += usize::from(a.prefix.len() > b.prefix.len());
        if split.name == "fit" {
            fit.push(json!({ "pair": pair_id, "a": a, "b": b }));
        }
    }
    ensure(
        short_prompt_is_longer == 16,
        "prompt length direction is not balanced",
    )?;
    rows.sort_by_key(|(blind, _)| blind.case_id);
    ensure(
        heads.len() == 2 && next_ids.len() == 2,
        "opening or descriptor alternatives collide",
    )?;
    for bit in 0..6 {
        let short = rows
            .iter()
            .filter(|(_, truth)| truth.mode == "short" && truth.case_id & (1 << bit) != 0)
            .count();
        ensure(
            (8..=24).contains(&short),
            "case ID bit is materially confounded with arm",
        )?;
    }

    let case_dir = output.join(format!("case-{}", split.name));
    fs::create_dir(&case_dir)?;
    for (row, _) in &rows {
        let bytes = serde_json::to_vec(&row.messages)?;
        fs::write(case_dir.join(format!("{}.json", row.case_id)), bytes)?;
    }
    jsonl(
        &output.join(format!("blind-{}.jsonl", split.name)),
        rows.iter().map(|row| &row.0),
    )?;
    jsonl(
        &output.join(format!("truth-{}.jsonl", split.name)),
        rows.iter().map(|row| &row.1),
    )?;
    if split.name == "fit" {
        fit.sort_by_key(|row| row["pair"].as_u64());
        let packet = json!({ "schema": "uor-v4-finality-fit-v1", "pairs": fit });
        fs::write(
            output.join("trainer-fit.json"),
            serde_json::to_vec(&packet)?,
        )?;
    }
    Ok(json!({
        "pairs": 32,
        "rows": rows.len(),
        "max_prefix_ids": max_prefix,
        "max_reply_ids_with_eos": max_reply,
        "short_prompt_longer_pairs": short_prompt_is_longer,
        "opening_ids": heads,
        "descriptor_first_ids": next_ids,
    }))
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [tokenizer_path, output] = args.as_slice() else {
        return Err("usage: v4-finality-panel TOKENIZER_JSON NEW_OUTPUT_DIR".into());
    };
    let bytes = fs::read(tokenizer_path)?;
    ensure(
        digest(&bytes) == TOKENIZER_SHA,
        "unexpected tokenizer SHA-256",
    )?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("invalid tokenizer JSON")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    ensure(
        protocol.eos_id == 1 && protocol.bos_id == 0,
        "unexpected control IDs",
    )?;
    let encoder = protocol.bind(&tokenizer)?;
    let output = Path::new(output);
    fs::create_dir(output)?;
    let fit = build_split(&FIT, 0, output, &tokenizer, &encoder, protocol.eos_id)?;
    let dev = build_split(&DEV, 64, output, &tokenizer, &encoder, protocol.eos_id)?;
    fs::write(
        output.join("receipt.json"),
        serde_json::to_vec_pretty(&json!({
            "schema": "uor-v4-finality-panel-v1",
            "tokenizer_sha256": TOKENIZER_SHA,
            "protocol": protocol,
            "fit": fit,
            "dev": dev,
        }))?,
    )?;
    Ok(())
}
