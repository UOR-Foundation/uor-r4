//! Shared bounded input and literal role framing for the Butterfly chat clients.

use sha2::{Digest, Sha256};
use std::error::Error;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use uor_r4_integer::ordinary_p4::{
    encode_discrete_messages_with_source, encode_discrete_per_turn_messages_with_source,
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

pub(super) type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub(super) const BOS: u16 = 0;
pub(super) const EOS: u16 = 1;
pub(super) const MAX_ARTIFACT_BYTES: usize = 128 * 1024 * 1024;
pub(super) const MAX_TOKENIZER_BYTES: usize = 16 * 1024 * 1024;
pub(super) const MAX_OUTPUT_TOKENS: usize = 1_024;
const MAX_PROMPT_TOKENS: usize = 32_768;

pub(super) fn verify_hash(bytes: &[u8], pin: &str, label: &str) -> Result<()> {
    let actual = hex::encode(Sha256::digest(bytes));
    if actual != pin {
        return Err(format!("{label} SHA-256 mismatches its trusted pin").into());
    }
    Ok(())
}

pub(super) fn read_bounded(path: &Path, max_bytes: usize, label: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(max_bytes as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > max_bytes {
        return Err(format!("{label} exceeds {max_bytes} bytes").into());
    }
    Ok(bytes)
}

pub(super) fn bound_tokenizer(
    bytes: &[u8],
    sha256: &str,
    vocab_size: usize,
) -> Result<ByteBpeTokenizer> {
    verify_hash(bytes, sha256, "tokenizer")?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(bytes).ok_or("invalid tokenizer JSON")?;
    if tokenizer.vocab_size() != vocab_size
        || tokenizer.token_id("<|bos|>") != Some(u32::from(BOS))
        || tokenizer.token_id("<|eos|>") != Some(u32::from(EOS))
    {
        return Err("tokenizer does not match manifest vocabulary or special IDs".into());
    }
    Ok(tokenizer)
}

pub(super) fn prompt_ids(
    messages: &[u8],
    tokenizer: &ByteBpeTokenizer,
    client: &str,
) -> Result<Vec<u16>> {
    prompt_with_source(messages, tokenizer, client).map(|(prefix, _)| prefix)
}

pub(super) fn prompt_with_source(
    messages: &[u8],
    tokenizer: &ByteBpeTokenizer,
    client: &str,
) -> Result<(Vec<u16>, Option<std::ops::Range<usize>>)> {
    prompt_with_source_checked(messages, tokenizer, client, false)
}

/// The `per-turn/v1` client form (Butterfly V4): consecutive user turns are allowed.
pub(super) fn prompt_ids_per_turn(
    messages: &[u8],
    tokenizer: &ByteBpeTokenizer,
    client: &str,
) -> Result<Vec<u16>> {
    prompt_with_source_checked(messages, tokenizer, client, true).map(|(prefix, _)| prefix)
}

pub(super) fn prompt_with_source_per_turn(
    messages: &[u8],
    tokenizer: &ByteBpeTokenizer,
    client: &str,
) -> Result<(Vec<u16>, Option<std::ops::Range<usize>>)> {
    prompt_with_source_checked(messages, tokenizer, client, true)
}

fn prompt_with_source_checked(
    messages: &[u8],
    tokenizer: &ByteBpeTokenizer,
    client: &str,
    per_turn: bool,
) -> Result<(Vec<u16>, Option<std::ops::Range<usize>>)> {
    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
    let encoder = protocol.bind(tokenizer)?;
    let (ids, source) = if per_turn {
        encode_discrete_per_turn_messages_with_source(messages, &encoder, &protocol)?
    } else {
        encode_discrete_messages_with_source(messages, &encoder, &protocol)?
    };
    if ids.len() > MAX_PROMPT_TOKENS {
        return Err(format!("prompt exceeds the {client} client token limit").into());
    }
    let ids = ids
        .into_iter()
        .map(|id| {
            if (id as usize) < tokenizer.vocab_size() {
                Ok(id as u16)
            } else {
                Err("prompt token outside the bound vocabulary".into())
            }
        })
        .collect::<Result<Vec<_>>>()?;
    Ok((ids, source))
}

pub(super) fn prefix_hash(ids: &[u16]) -> String {
    let mut hash = Sha256::new();
    for id in ids {
        hash.update(id.to_le_bytes());
    }
    hex::encode(hash.finalize())
}

#[cfg(test)]
pub(super) fn fixture_tokenizer() -> Vec<u8> {
    use serde_json::json;

    let mut vocab = serde_json::Map::new();
    let specials = ["<|bos|>", "<|eos|>", "<|unk|>"];
    for (id, token) in specials.iter().enumerate() {
        vocab.insert((*token).into(), json!(id));
    }
    let mut spilled = 0u32;
    for byte in 0..=255u32 {
        let scalar = if (33..=126).contains(&byte)
            || (161..=172).contains(&byte)
            || (174..=255).contains(&byte)
        {
            byte
        } else {
            let scalar = 256 + spilled;
            spilled += 1;
            scalar
        };
        vocab.insert(char::from_u32(scalar).unwrap().to_string(), json!(byte + 3));
    }
    json!({
        "pre_tokenizer": {"type": "ByteLevel", "add_prefix_space": false},
        "added_tokens": specials.iter().enumerate().map(|(id, token)| json!({
            "id": id, "content": token
        })).collect::<Vec<_>>(),
        "model": {"type": "BPE", "vocab": vocab, "merges": []}
    })
    .to_string()
    .into_bytes()
}
