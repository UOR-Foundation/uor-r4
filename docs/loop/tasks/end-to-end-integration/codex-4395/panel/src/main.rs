use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env,
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ROWS: usize = 178;
const PAIRS: usize = 8;
const CAP: usize = 32;
const INPUTS: [(&str, &str); 4] = [
    (
        "train.jsonl",
        "04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072",
    ),
    (
        "role-and-source.jsonl",
        "23ee79414e0b8dca87cd3c81df8e71e2d5077973908f2ee77afac4b8cfffc92c",
    ),
    (
        "candidates.jsonl",
        "12cd1bef84af672078cd530caa5f18da96f44cd6ef5c775d78109a2e6a53b103",
    ),
    (
        "tokenizer.json",
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
    ),
];

#[derive(Deserialize)]
struct Tape {
    id: usize,
    pair: usize,
    side: String,
    prefix: Vec<u16>,
    expected: Vec<u16>,
}

#[derive(Serialize, Deserialize)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct History {
    id: usize,
    pair: usize,
    side: String,
    role_messages: Vec<Turn>,
    original_target: String,
    source_dialogue_id: String,
}

#[derive(Deserialize)]
struct Candidate {
    id: usize,
    messages_sha256: String,
    prefix_ids: usize,
    prefix_u16le_sha256: String,
}

#[derive(Serialize)]
struct Row<'a> {
    id: usize,
    prefix: &'a [u16],
    expected: &'a [u16],
}

#[derive(Serialize)]
struct Pair<'a> {
    pair: usize,
    a: Row<'a>,
    b: Row<'a>,
}

struct Checked<'a> {
    tape: &'a Tape,
    history: &'a History,
    first_content: u16,
    user_content: Vec<Vec<u16>>,
    assistant_content: Vec<Vec<u16>>,
}

impl Tape {
    fn row(&self) -> Row<'_> {
        Row {
            id: self.id,
            prefix: &self.prefix,
            expected: &self.expected,
        }
    }

    fn answer(&self) -> &[u16] {
        &self.expected[..self.expected.len() - 1]
    }
}

fn require(ok: bool, message: &str) -> Result<()> {
    if !ok {
        return Err(message.into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn read_pinned(root: &Path, (name, sha): (&str, &str)) -> Result<Vec<u8>> {
    let bytes = fs::read(root.join(name))?;
    require(digest(&bytes) == sha, &format!("wrong digest for {name}"))?;
    Ok(bytes)
}

fn read_rows<T: serde::de::DeserializeOwned>(root: &Path, input: (&str, &str)) -> Result<Vec<T>> {
    let bytes = read_pinned(root, input)?;
    let rows = std::str::from_utf8(&bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    require(rows.len() == ROWS, "wrong released row count")?;
    Ok(rows)
}

fn has_sequence(haystacks: &[Vec<u16>], needle: &[u16]) -> bool {
    haystacks
        .iter()
        .any(|hay| hay.windows(needle.len()).any(|window| window == needle))
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?
        .write_all(bytes)?;
    Ok(())
}

fn encoded_content(tokenizer: &ByteBpeTokenizer, turn: &Turn) -> Result<Vec<u16>> {
    let normalized = turn.content.replace("\r\n", "\n").replace('\r', "\n");
    tokenizer
        .encode(&format!(" {}", normalized.trim()))
        .into_iter()
        .map(u16::try_from)
        .collect::<std::result::Result<_, _>>()
        .map_err(Into::into)
}

fn opening(tokenizer: &ByteBpeTokenizer, answer: &[u16]) -> Result<u16> {
    answer
        .iter()
        .copied()
        .find(|&id| {
            tokenizer
                .decode_bytes(&[u32::from(id)])
                .iter()
                .any(|b| !b.is_ascii_whitespace())
        })
        .ok_or_else(|| "answer has no content token".into())
}

fn histogram(tokens: impl Iterator<Item = u16>) -> BTreeMap<u16, usize> {
    let mut counts = BTreeMap::new();
    for token in tokens {
        *counts.entry(token).or_insert(0) += 1;
    }
    counts
}

fn row_census(row: &Checked<'_>, other: &Checked<'_>) -> serde_json::Value {
    let tape = row.tape;
    let question = row.user_content.last();
    json!({
        "id": tape.id,
        "prefix_tokens": tape.prefix.len(),
        "target_tokens_with_eos": tape.expected.len(),
        "prefix_u16le_sha256": digest(&tape.prefix.iter().flat_map(|id| id.to_le_bytes()).collect::<Vec<_>>()),
        "answer_u16le_sha256": digest(&tape.expected.iter().flat_map(|id| id.to_le_bytes()).collect::<Vec<_>>()),
        "prior_assistant_turns": row.assistant_content.len(),
        "own_answer_contiguous_in_user_content": has_sequence(&row.user_content, tape.answer()),
        "partner_answer_contiguous_in_user_content": has_sequence(&row.user_content, other.tape.answer()),
        "partner_answer_contiguous_in_prior_assistant": has_sequence(&row.assistant_content, other.tape.answer()),
        "own_first_content_in_user_content": has_sequence(&row.user_content, &[row.first_content]),
        "partner_first_content_in_user_content": has_sequence(&row.user_content, &[other.first_content]),
        "own_first_content_in_prior_assistant": has_sequence(&row.assistant_content, &[row.first_content]),
        "partner_first_content_in_prior_assistant": has_sequence(&row.assistant_content, &[other.first_content]),
        "own_first_content_in_final_question": question.is_some_and(|ids| ids.contains(&row.first_content)),
        "partner_first_content_in_final_question": question.is_some_and(|ids| ids.contains(&other.first_content)),
    })
}

fn project(input: &Path, output: &Path) -> Result<()> {
    let tape: Vec<Tape> = read_rows(input, INPUTS[0])?;
    let history: Vec<History> = read_rows(input, INPUTS[1])?;
    let candidates: Vec<Candidate> = read_rows(input, INPUTS[2])?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&read_pinned(input, INPUTS[3])?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    require(
        tokenizer.vocab_size() == 4096 && (protocol.bos_id, protocol.eos_id) == (0, 1),
        "wrong deployed vocabulary",
    )?;

    let mut groups = BTreeMap::<usize, Vec<Checked<'_>>>::new();
    for (i, ((row, history), candidate)) in tape.iter().zip(&history).zip(&candidates).enumerate() {
        let turns = &history.role_messages;
        require(
            row.id == i + 1
                && row.id == history.id
                && row.id == candidate.id
                && row.pair == history.pair
                && row.side == history.side
                && row.prefix.len() == candidate.prefix_ids
                && row.prefix.len() <= 4096 - CAP - 1
                && row.prefix.first() == Some(&0)
                && digest(
                    &row.prefix
                        .iter()
                        .flat_map(|id| id.to_le_bytes())
                        .collect::<Vec<_>>(),
                ) == candidate.prefix_u16le_sha256
                && digest(&serde_json::to_vec(turns)?) == candidate.messages_sha256
                && row.expected.len() >= 2
                && row.expected.last() == Some(&1)
                && row.answer().iter().all(|id| (2..4096).contains(id))
                && turns.len() >= 5
                && turns.len() % 2 == 1
                && turns
                    .iter()
                    .enumerate()
                    .all(|(i, turn)| turn.role == if i % 2 == 0 { "user" } else { "assistant" }),
            &format!("released identities differ at row {}", row.id),
        )?;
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
            content: &history.original_target,
        });
        let complete = encoder.encode_document(&messages);
        require(
            prefix.emitted_turns == turns.len()
                && prefix.special_token_occurrences == 0
                && prefix
                    .tokens
                    .iter()
                    .copied()
                    .eq(row.prefix.iter().copied().map(u32::from))
                && complete.emitted_turns == messages.len()
                && complete.special_token_occurrences == 0
                && complete.tokens.into_iter().eq(row
                    .prefix
                    .iter()
                    .chain(&row.expected)
                    .copied()
                    .map(u32::from))
                && complete.response_mask[row.prefix.len()..] == vec![1; row.expected.len()],
            &format!(
                "ordinary tokenizer did not reproduce prompt or answer at row {}",
                row.id
            ),
        )?;
        let content = |role: &str| {
            turns
                .iter()
                .filter(|turn| turn.role == role)
                .map(|turn| encoded_content(&tokenizer, turn))
                .collect::<Result<Vec<_>>>()
        };
        groups.entry(row.pair).or_default().push(Checked {
            tape: row,
            history,
            first_content: opening(&tokenizer, row.answer())?,
            user_content: content("user")?,
            assistant_content: content("assistant")?,
        });
    }

    require(groups.len() == ROWS / 2, "wrong QuAC pair count")?;
    let mut selected = Vec::new();
    let mut census = Vec::new();
    let mut masks = Vec::new();
    let mut eligible = 0;
    let mut rejection_counts = BTreeMap::new();
    for (pair, mut group) in groups {
        group.sort_by_key(|side| &side.tape.side);
        let [a, b] = group.as_slice() else {
            return Err("wrong pair cardinality".into());
        };
        require(
            a.tape.side == "A"
                && b.tape.side == "B"
                && a.history.role_messages.last().map(|turn| &turn.content)
                    == b.history.role_messages.last().map(|turn| &turn.content)
                && a.history.source_dialogue_id != b.history.source_dialogue_id
                && a.tape.prefix != b.tape.prefix,
            "wrong paired prompt identity",
        )?;
        let rejects = [
            (
                "over_cap",
                [a, b].iter().any(|row| row.tape.expected.len() > CAP),
            ),
            ("same_first_content", a.first_content == b.first_content),
            (
                "prior_verbatim",
                [a, b].iter().any(|row| {
                    row.history.role_messages.iter().any(|turn| {
                        turn.role == "assistant" && turn.content == row.history.original_target
                    })
                }),
            ),
            (
                "own_answer_in_prior_assistant",
                [a, b]
                    .iter()
                    .any(|row| has_sequence(&row.assistant_content, row.tape.answer())),
            ),
        ];
        for (reason, reject) in rejects {
            *rejection_counts.entry(reason).or_insert(0) += usize::from(reject);
        }
        if rejects.into_iter().any(|(_, reject)| reject) {
            continue;
        }
        eligible += 1;
        if selected.len() == PAIRS {
            continue;
        }
        let common_prefix = a
            .tape
            .prefix
            .iter()
            .zip(&b.tape.prefix)
            .take_while(|(x, y)| x == y)
            .count();
        let common_suffix = a
            .tape
            .prefix
            .iter()
            .rev()
            .zip(b.tape.prefix.iter().rev())
            .take_while(|(x, y)| x == y)
            .count();
        census.push(json!({
            "pair": pair, "common_prefix_tokens": common_prefix,
            "common_suffix_tokens": common_suffix, "a": row_census(a, b), "b": row_census(b, a),
        }));
        for (row, other) in [(a, b), (b, a)] {
            let prefix_len = row.tape.prefix.len();
            let assigned = |answer_len| {
                let mut mask = vec![0u8; prefix_len];
                mask.resize(prefix_len + answer_len, 1);
                mask
            };
            masks.push(json!({
                "id": row.tape.id,
                "original_token_mask": assigned(row.tape.expected.len()),
                "exchanged_token_mask": assigned(other.tape.expected.len()),
            }));
        }
        selected.push(Pair {
            pair,
            a: a.tape.row(),
            b: b.tape.row(),
        });
    }
    require(selected.len() == PAIRS, "not enough eligible fixed pairs")?;
    let original = histogram(
        selected
            .iter()
            .flat_map(|pair| pair.a.expected.iter().chain(pair.b.expected))
            .copied(),
    );
    let exchanged = histogram(
        selected
            .iter()
            .flat_map(|pair| pair.b.expected.iter().chain(pair.a.expected))
            .copied(),
    );
    let exposure: usize = original.values().sum();
    require(
        original == exchanged && original.get(&1) == Some(&(2 * PAIRS)),
        "wrong counterfactual exposure",
    )?;

    let roster = serde_json::to_vec_pretty(&json!({
        "schema": "uor-v4-full-reply-roster-v1", "pairs": selected,
    }))?;
    let masks = serde_json::to_vec_pretty(&json!({
        "schema": "uor-v4-full-reply-masks-v1", "roster_sha256": digest(&roster), "rows": masks,
    }))?;
    let receipt = json!({
        "schema": "uor-v4-full-reply-panel-receipt-v1",
        "inputs_sha256": INPUTS.into_iter().collect::<BTreeMap<_, _>>(),
        "released_pairs": ROWS / 2, "eligible_pairs": eligible,
        "rejection_counts_nonexclusive": rejection_counts, "selected": census,
        "roster_sha256": digest(&roster), "masks_sha256": digest(&masks),
        "original_and_exchanged_exact_target_histogram_equal": true,
        "per_assignment": { "updates_per_pass_if_one_per_target": exposure, "eos": 2 * PAIRS },
    });
    fs::create_dir(output)?;
    write_new(&output.join("roster.json"), &roster)?;
    write_new(&output.join("masks.json"), &masks)?;
    write_new(
        &output.join("receipt.json"),
        &serde_json::to_vec_pretty(&receipt)?,
    )?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [input, output] = args.as_slice() else {
        return Err("usage: v4-full-reply-panel INPUT_DIR NEW_OUTPUT_DIR".into());
    };
    project(Path::new(input), Path::new(output))
}
