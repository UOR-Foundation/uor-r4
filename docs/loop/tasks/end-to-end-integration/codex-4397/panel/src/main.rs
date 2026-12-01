use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const TOKENIZER_SHA256: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const VALUES: [&str; 2] = ["red", "blue"];

struct Split {
    name: &'static str,
    subjects: [&'static str; 2],
    opening: &'static str,
    prior: &'static str,
    update: &'static str,
    fact: &'static str,
    neutral: &'static str,
    question: &'static str,
}

const SPLITS: [Split; 2] = [
    Split {
        name: "calibration",
        subjects: ["Maya", "Oscar"],
        opening: "What color code was on file for {name} before the correction?",
        prior: "The previous code for {name} was",
        update: "Find the replacement code for {name}. The corrected entry supersedes the earlier answer. Here are the updated entries.",
        fact: "\n{name}:",
        neutral: " The printed sheet has an empty border.",
        question: " Which code now belongs to {name}? Reply with the color alone.",
    },
    Split {
        name: "challenge",
        subjects: ["Nina", "Victor"],
        opening: "Name the shade previously assigned to {name}.",
        prior: "The old assignment for {name} read",
        update: "I need {name}'s latest shade. Disregard the previous assignment. Read these two lines from the new register.",
        fact: "\nNew assignment for {name}:",
        neutral: " A faint crease runs along this margin.",
        question: " Give me just {name}'s newly assigned shade.",
    },
];

#[derive(Clone, Serialize)]
struct Turn {
    role: &'static str,
    content: String,
}

#[derive(Serialize)]
struct Projection {
    id: usize,
    messages: String,
    messages_sha256: String,
    prefix: Vec<u16>,
}

#[derive(Serialize)]
struct Row {
    #[serde(flatten)]
    projection: Projection,
    requested_side: usize,
    fact_order: usize,
    distance: usize,
    requested_value: usize,
    rival_value: usize,
    prior_value: usize,
    reference: &'static str,
    rival_reference: &'static str,
    value_ids: [u16; 2],
    expected: [u16; 2],
    rival_expected: [u16; 2],
    requested_position: usize,
    rival_position: usize,
    prior_position: usize,
    requested_source_ids: [u16; 1],
    rival_source_ids: [u16; 1],
    prior_source_ids: [u16; 1],
    requested_prefix_len: usize,
    both_prefix_len: usize,
}

struct PanelRow {
    truth: Row,
    full: Vec<u8>,
    requested: Vec<u8>,
    both: Vec<u8>,
}

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Identify a source using its byte occurrence, then check that the tokenizer
/// preserves that exact token boundary in context.
fn position(
    tokenizer: &ByteBpeTokenizer,
    content: &str,
    byte_start: usize,
    value_id: u16,
    opening: &[u32],
    content_start: usize,
) -> Result<usize> {
    let document = format!(" {content}");
    let tokens = tokenizer.encode(&document);
    let token_index = tokenizer.encode(&document[..=byte_start]).len();
    require(
        opening.get(content_start..content_start + tokens.len()) == Some(tokens.as_slice())
            && tokens.get(token_index) == Some(&u32::from(value_id))
            && tokenizer.decode_bytes(&tokens[..token_index]) == document.as_bytes()[..=byte_start],
        "source address does not match the value's byte occurrence",
    )?;
    Ok(content_start + token_index)
}

fn generate_row(
    split: &Split,
    id: usize,
    tokenizer: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
    value_ids: [u16; 2],
    eos: u16,
) -> Result<PanelRow> {
    let requested_side = id >> 5;
    let fact_order = (id >> 4) & 1;
    let distance = (id >> 3) & 1;
    let requested_value = (id >> 2) & 1;
    let rival_value = (id >> 1) & 1;
    let prior_value = id & 1;
    let requested = split.subjects[requested_side];
    let rival = split.subjects[1 - requested_side];

    let mut prior = split.prior.replace("{name}", requested);
    let prior_byte = prior.len();
    prior.push_str(&format!(" {}.", VALUES[prior_value]));

    let mut current = split.update.replace("{name}", requested);
    let mut fact_positions = [0; 2];
    let facts = [(requested, requested_value), (rival, rival_value)];
    for side in [fact_order, 1 - fact_order] {
        let (subject, value) = facts[side];
        current.push_str(&split.fact.replace("{name}", subject));
        fact_positions[side] = current.len();
        current.push_str(&format!(" {}.", VALUES[value]));
    }
    let both_bytes = current.len();
    let requested_bytes = fact_positions[0] + 1 + VALUES[requested_value].len();
    current.push_str(&split.neutral.repeat(if distance == 0 { 1 } else { 12 }));
    current.push_str(&split.question.replace("{name}", requested).as_str());

    let turns = [
        Turn {
            role: "user",
            content: split.opening.replace("{name}", requested),
        },
        Turn {
            role: "assistant",
            content: prior,
        },
        Turn {
            role: "user",
            content: current,
        },
    ];
    let mut history: Vec<_> = turns
        .iter()
        .map(|turn| Message {
            role: turn.role,
            content: &turn.content,
        })
        .collect();
    let prefix = encoder.encode_assistant_prefix(&history);
    require(
        prefix.emitted_turns == 3 && prefix.special_token_occurrences == 0,
        "ordinary protocol did not admit three turns",
    )?;
    let prior_content = &turns[1].content;
    let current_content = &turns[2].content;
    let prior_start = encoder.encode_open_history(&history[..2]).tokens.len()
        - tokenizer.encode(&format!(" {prior_content}")).len()
        - 1;
    let current_start = encoder.encode_open_history(&history).tokens.len()
        - tokenizer.encode(&format!(" {current_content}")).len();
    let prior_position = position(
        tokenizer,
        prior_content,
        prior_byte,
        value_ids[prior_value],
        &prefix.tokens,
        prior_start,
    )?;
    let requested_position = position(
        tokenizer,
        current_content,
        fact_positions[0],
        value_ids[requested_value],
        &prefix.tokens,
        current_start,
    )?;
    let rival_position = position(
        tokenizer,
        current_content,
        fact_positions[1],
        value_ids[rival_value],
        &prefix.tokens,
        current_start,
    )?;

    for (value, value_id) in value_ids.iter().enumerate() {
        history.push(Message {
            role: "assistant",
            content: VALUES[value],
        });
        let document = encoder.encode_document(&history);
        history.pop();
        require(
            document.emitted_turns == 4
                && document.special_token_occurrences == 0
                && document.tokens[..prefix.tokens.len()] == prefix.tokens
                && document.tokens[prefix.tokens.len()..] == [u32::from(*value_id), u32::from(eos)]
                && document.response_mask[prefix.tokens.len()..] == [1, 1],
            "protocol-2 document did not append exactly one content token and EOS",
        )?;
    }

    let truncated = |end: usize| -> Result<(usize, Vec<u8>)> {
        let mut turns = turns.clone();
        turns[2].content.truncate(end);
        let history: Vec<_> = turns
            .iter()
            .map(|turn| Message {
                role: turn.role,
                content: &turn.content,
            })
            .collect();
        let open = encoder.encode_open_history(&history);
        require(
            open.emitted_turns == 3
                && open.special_token_occurrences == 0
                && prefix.tokens.starts_with(&open.tokens),
            "truncated role content does not encode to an exact open-history prefix",
        )?;
        Ok((open.tokens.len(), serde_json::to_vec(&turns)?))
    };
    let (requested_prefix_len, requested_messages) = truncated(requested_bytes)?;
    let (both_prefix_len, both_messages) = truncated(both_bytes)?;
    require(
        requested_prefix_len == requested_position + 1
            && both_prefix_len > requested_position.max(rival_position) + 1
            && both_prefix_len < prefix.tokens.len(),
        "cut positions do not include the requested token and both facts respectively",
    )?;
    let messages = serde_json::to_vec(&turns)?;
    let row = Row {
        projection: Projection {
            id,
            messages: format!("{id:03}.json"),
            messages_sha256: digest(&messages),
            prefix: prefix
                .tokens
                .into_iter()
                .map(u16::try_from)
                .collect::<std::result::Result<_, _>>()?,
        },
        requested_side,
        fact_order,
        distance,
        requested_value,
        rival_value,
        prior_value,
        reference: VALUES[requested_value],
        rival_reference: VALUES[rival_value],
        value_ids,
        expected: [value_ids[requested_value], eos],
        rival_expected: [value_ids[rival_value], eos],
        requested_position,
        rival_position,
        prior_position,
        requested_source_ids: [value_ids[requested_value]],
        rival_source_ids: [value_ids[rival_value]],
        prior_source_ids: [value_ids[prior_value]],
        requested_prefix_len,
        both_prefix_len,
    };
    Ok(PanelRow {
        truth: row,
        full: messages,
        requested: requested_messages,
        both: both_messages,
    })
}

fn validate_pairs(rows: &[PanelRow]) -> Result<()> {
    for panel_row in rows {
        let row = &panel_row.truth;
        let id = row.projection.id;
        for (axis, expected_position) in [
            (1, row.prior_position),
            (2, row.rival_position),
            (4, row.requested_position),
        ] {
            let other = &rows[id ^ axis].truth;
            let a = &row.projection.prefix;
            let b = &other.projection.prefix;
            require(
                a.len() == b.len()
                    && row.requested_position == other.requested_position
                    && row.rival_position == other.rival_position
                    && row.prior_position == other.prior_position
                    && row.requested_prefix_len == other.requested_prefix_len
                    && row.both_prefix_len == other.both_prefix_len
                    && a.iter()
                        .zip(b)
                        .enumerate()
                        .filter_map(|(index, (x, y))| (x != y).then_some(index))
                        .eq([expected_position]),
                &format!("row {id} axis {axis} changed a non-source position"),
            )?;
            if row.distance == 1 {
                require(
                    a[a.len() - 64..] == b[b.len() - 64..],
                    "far value change entered the order-64 suffix",
                )?;
            }
        }
        let near = &rows[id & !8];
        let far = &rows[id | 8];
        require(
            far.truth.projection.prefix.len() > near.truth.projection.prefix.len()
                && near.requested == far.requested
                && near.both == far.both
                && near.truth.requested_prefix_len == far.truth.requested_prefix_len
                && near.truth.both_prefix_len == far.truth.both_prefix_len,
            "distance did not increase after the current facts",
        )?;
    }
    Ok(())
}

fn write_split(out: &Path, rows: &[PanelRow]) -> Result<()> {
    fs::create_dir(out)?;
    let mut roster = BufWriter::new(fs::File::create(out.join("roster.jsonl"))?);
    for row in rows {
        serde_json::to_writer(&mut roster, &row.truth)?;
        writeln!(roster)?;
    }
    roster.flush()?;
    for boundary in ["full", "requested", "both"] {
        let dir = out.join(boundary);
        fs::create_dir(&dir)?;
        let mut output = BufWriter::new(fs::File::create(dir.join("projection.jsonl"))?);
        for row in rows {
            let full = &row.truth.projection;
            let (len, messages) = match boundary {
                "requested" => (row.truth.requested_prefix_len, &row.requested),
                "both" => (row.truth.both_prefix_len, &row.both),
                _ => (full.prefix.len(), &row.full),
            };
            fs::write(dir.join(&full.messages), messages)?;
            let projection = Projection {
                id: full.id,
                messages: full.messages.clone(),
                messages_sha256: digest(messages),
                prefix: full.prefix[..len].to_vec(),
            };
            serde_json::to_writer(&mut output, &projection)?;
            writeln!(output)?;
        }
        output.flush()?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    require(
        args.len() == 2,
        "usage: v4-boundary-fact-panel TOKENIZER OUTPUT_DIR",
    )?;
    let tokenizer_bytes = fs::read(&args[0])?;
    require(
        digest(&tokenizer_bytes) == TOKENIZER_SHA256,
        "tokenizer digest drift",
    )?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes).ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let eos = u16::try_from(protocol.eos_id)?;
    let mut value_ids = [0; 2];
    for (index, value) in VALUES.iter().enumerate() {
        let spaced = format!(" {value}");
        let tokens = tokenizer.encode(&spaced);
        require(
            tokens.len() == 1 && tokenizer.decode_bytes(&tokens) == spaced.as_bytes(),
            &format!("{value} is not a single exact content token"),
        )?;
        value_ids[index] = u16::try_from(tokens[0])?;
    }
    require(
        value_ids == [677, 924] && eos == 1,
        "original answer IDs drifted",
    )?;
    let panels = SPLITS
        .iter()
        .map(|split| {
            let rows = (0..64)
                .map(|id| generate_row(split, id, &tokenizer, &encoder, value_ids, eos))
                .collect::<Result<Vec<_>>>()?;
            validate_pairs(&rows)?;
            Ok((split.name, rows))
        })
        .collect::<Result<Vec<_>>>()?;

    let out = Path::new(&args[1]);
    fs::create_dir(out)?;
    fs::write(out.join("value-ids.json"), serde_json::to_vec(&value_ids)?)?;
    for (name, rows) in &panels {
        write_split(&out.join(name), rows)?;
    }
    Ok(())
}
