use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, error::Error, fs, path::Path};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const PAIRS: usize = 89;
const ROWS: usize = 2 * PAIRS;
const TAPE: &str = "04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072";
const ROLES: &str = "23ee79414e0b8dca87cd3c81df8e71e2d5077973908f2ee77afac4b8cfffc92c";
const CANDIDATES: &str = "12cd1bef84af672078cd530caa5f18da96f44cd6ef5c775d78109a2e6a53b103";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

pub struct Pair {
    pub a: Vec<u16>,
    pub b: Vec<u16>,
    pub prior_answer: bool,
}

#[derive(Deserialize)]
struct TapeRow {
    id: usize,
    pair: usize,
    side: String,
    prefix: Vec<u16>,
    expected: Vec<u16>,
}

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct RoleText {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct RoleRow {
    id: usize,
    pair: usize,
    side: String,
    role_messages: Vec<RoleText>,
    original_target: String,
    source_dialogue_id: String,
    source_turn_id: String,
}

#[derive(Deserialize)]
struct CandidateRow {
    id: usize,
    messages_sha256: String,
    prefix_ids: usize,
    prefix_u16le_sha256: String,
}

fn pinned(path: &Path, expected: &str, label: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path).map_err(|error| format!("{label} read failed: {error}"))?;
    if hex::encode(Sha256::digest(&bytes)) != expected {
        return Err(format!("{label} SHA-256 mismatch").into());
    }
    Ok(bytes)
}

fn rows<T: serde::de::DeserializeOwned>(
    path: &Path,
    expected: &str,
    label: &str,
) -> Result<Vec<T>> {
    let bytes = pinned(path, expected, label)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| format!("{label} is not UTF-8"))?;
    let rows = text
        .lines()
        .enumerate()
        .map(|(offset, line)| {
            serde_json::from_str(line).map_err(|_| format!("invalid {label} row {}", offset + 1))
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if rows.len() != ROWS {
        return Err(format!("wrong {label} row count").into());
    }
    Ok(rows)
}

fn prefix_digest(prefix: &[u16]) -> String {
    let mut digest = Sha256::new();
    for &id in prefix {
        digest.update(id.to_le_bytes());
    }
    hex::encode(digest.finalize())
}

fn validate_row(
    tape: &TapeRow,
    roles: &RoleRow,
    candidate: &CandidateRow,
    encoder: &DialogueEncoder<'_>,
    protocol: &DialogueProtocol,
    tokenizer: &ByteBpeTokenizer,
) -> Result<()> {
    let history = &roles.role_messages;
    if history.len() < 5
        || history.len().is_multiple_of(2)
        || history.iter().enumerate().any(|(index, message)| {
            let expected = if index.is_multiple_of(2) {
                "user"
            } else {
                "assistant"
            };
            message.role != expected || message.content.trim().is_empty()
        })
        || roles.original_target.trim().is_empty()
    {
        return Err(format!("invalid original roles or target at row {}", tape.id).into());
    }
    // The 4382 intake hashes compact role-then-content JSON with no trailing newline.
    let message_bytes = serde_json::to_vec(history)?;
    if hex::encode(Sha256::digest(&message_bytes)) != candidate.messages_sha256 {
        return Err(format!("original 4382 role digest mismatch at row {}", tape.id).into());
    }
    let mut messages: Vec<_> = history
        .iter()
        .map(|message| Message {
            role: &message.role,
            content: &message.content,
        })
        .collect();
    let prefix = encoder.encode_assistant_prefix(&messages);
    if prefix.emitted_turns != messages.len()
        || prefix.special_token_occurrences != 0
        || prefix.tokens.first() != Some(&protocol.bos_id)
        || prefix
            .tokens
            .iter()
            .filter(|&&id| id == protocol.eos_id)
            .count()
            != messages.len() / 2
        || !prefix
            .tokens
            .iter()
            .copied()
            .eq(tape.prefix.iter().copied().map(u32::from))
        || candidate.prefix_ids != tape.prefix.len()
        || candidate.prefix_u16le_sha256 != prefix_digest(&tape.prefix)
    {
        return Err(format!("original prefix or 4382 digest mismatch at row {}", tape.id).into());
    }

    messages.push(Message {
        role: "assistant",
        content: &roles.original_target,
    });
    let completed = encoder.encode_document(&messages);
    let target = completed
        .tokens
        .strip_prefix(prefix.tokens.as_slice())
        .ok_or_else(|| format!("target altered the original prefix at row {}", tape.id))?;
    let canonical = roles
        .original_target
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    if completed.emitted_turns != messages.len()
        || completed.special_token_occurrences != 0
        || target.len() < 2
        || target.last() != Some(&protocol.eos_id)
        || !target
            .iter()
            .copied()
            .eq(tape.expected.iter().copied().map(u32::from))
        || tokenizer.decode_bytes(&target[..target.len() - 1])
            != format!(" {}", canonical.trim()).as_bytes()
    {
        return Err(format!("original answer identity mismatch at row {}", tape.id).into());
    }
    Ok(())
}

fn repeats_prior_answer(row: &RoleRow) -> bool {
    row.role_messages
        .iter()
        .any(|message| message.role == "assistant" && message.content == row.original_target)
}

pub fn read(tape: &Path, roles: &Path, candidates: &Path, tokenizer: &Path) -> Result<Vec<Pair>> {
    let tape: Vec<TapeRow> = rows(tape, TAPE, "4381 TRAIN tape")?;
    let roles: Vec<RoleRow> = rows(roles, ROLES, "4381 TRAIN roles")?;
    let candidates: Vec<CandidateRow> = rows(candidates, CANDIDATES, "4382 TRAIN candidates")?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tokenizer, TOKENIZER, "tokenizer")?)
            .ok_or("invalid original tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    if tokenizer.vocab_size() != 4096
        || (protocol.bos_id, protocol.eos_id, protocol.unk_id) != (0, 1, 2)
    {
        return Err("original tokenizer vocabulary or special IDs mismatch".into());
    }
    let encoder = protocol.bind(&tokenizer)?;
    let mut dialogue_ids = BTreeSet::new();
    for (index, ((tape, role), candidate)) in tape.iter().zip(&roles).zip(&candidates).enumerate() {
        if tape.id != index + 1
            || tape.id != role.id
            || tape.id != candidate.id
            || tape.pair != role.pair
            || tape.side != role.side
            || role.source_dialogue_id.is_empty()
            || role.source_turn_id.is_empty()
            || !dialogue_ids.insert(&role.source_dialogue_id)
        {
            return Err(format!("original source join failed at row {}", index + 1).into());
        }
        validate_row(tape, role, candidate, &encoder, &protocol, &tokenizer)?;
    }

    let mut pair_ids = BTreeSet::new();
    let mut pairs = Vec::with_capacity(PAIRS);
    let mut tape = tape.into_iter();
    for role_pair in roles.chunks_exact(2) {
        let a = tape.next().ok_or("missing original TRAIN side A")?;
        let b = tape.next().ok_or("missing original TRAIN side B")?;
        let [role_a, role_b] = role_pair else {
            return Err("missing original TRAIN role side".into());
        };
        let (question_a, history_a) = role_a
            .role_messages
            .split_last()
            .ok_or("missing question A")?;
        let (question_b, history_b) = role_b
            .role_messages
            .split_last()
            .ok_or("missing question B")?;
        if a.pair != b.pair
            || a.side != "A"
            || b.side != "B"
            || !pair_ids.insert(a.pair)
            || question_a != question_b
            || history_a[1..] == history_b[1..]
            || a.expected.first() == b.expected.first()
        {
            return Err(format!("invalid original TRAIN pair {}", a.pair).into());
        }
        pairs.push(Pair {
            a: a.prefix,
            b: b.prefix,
            prior_answer: repeats_prior_answer(role_a) || repeats_prior_answer(role_b),
        });
    }
    Ok(pairs)
}
