use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn require(condition: bool, message: &str) -> Result<()> {
    if !condition {
        return Err(message.into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn read(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn token_pieces(tokenizer: &ByteBpeTokenizer, tokenizer_pin: &str) -> Value {
    let pieces: Vec<_> = (0..4096).map(|id| tokenizer.decode_bytes(&[id])).collect();
    let aliases: Vec<_> = (2..pieces.len())
        .filter(|&id| pieces[id] == pieces[1])
        .collect();
    json!({"tokenizer_sha256":tokenizer_pin, "eos_id":1, "eos_text_alias_ids":aliases,
        "pieces":pieces.iter().map(|p|String::from_utf8_lossy(p)).collect::<Vec<_>>(),
        "piece_bytes":pieces})
}

fn check_transcript(
    tokenizer: &ByteBpeTokenizer,
    tokenizer_pin: &str,
    projection: &Path,
    ordinary: &Path,
    checkpoint: &str,
) -> Result<Value> {
    let projection = read(projection)?;
    let prompts = projection["rows"]
        .as_array()
        .ok_or("missing prompt roster")?;
    let manifest_bytes = fs::read(ordinary.join("manifest.json"))?;
    let manifest: Value = serde_json::from_slice(&manifest_bytes)?;
    let manifest_pin = digest(&manifest_bytes);
    require(
        manifest["checkpoint_sha256"] == checkpoint
            && manifest["tokenizer_sha256"] == tokenizer_pin
            && manifest["bos_id"] == 0
            && manifest["eos_id"] == 1,
        "ordinary manifest identity mismatch",
    )?;
    let capture_bytes = fs::read(ordinary.join("capture.jsonl"))?;
    let captures: Vec<Value> = std::str::from_utf8(&capture_bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    require(
        prompts.len() == 88 && captures.len() == prompts.len(),
        "incomplete ordinary roster",
    )?;
    let eos_surface = tokenizer.decode_bytes(&[1]);
    let mut boundary_count = 0;
    let mut eos_text_count = 0;
    for (id, (capture, prompt)) in captures.iter().zip(prompts).enumerate() {
        let trace = read(&ordinary.join(format!("{id}.trace.json")))?;
        let messages = read(&ordinary.join(format!("{id}.messages.json")))?;
        require(
            capture["id"] == id
                && prompt["id"] == id
                && messages == prompt["messages"]
                && trace["prefix"] == prompt["prefix"]
                && trace["checkpoint_sha256"] == checkpoint
                && trace["tokenizer_sha256"] == tokenizer_pin
                && trace["manifest_sha256"] == manifest_pin
                && trace["max_tokens"] == 32
                && trace["learned_source"].is_null(),
            &format!("ordinary prompt or trace provenance mismatch at row {id}"),
        )?;
        for key in ["prefix_u16le_sha256", "emitted", "stop", "state_boundaries"] {
            require(
                trace[key] == capture[key],
                &format!("trace row {id}: {key}"),
            )?;
        }
        let boundaries = capture["state_boundaries"]
            .as_array()
            .ok_or("missing boundaries")?;
        for boundary in boundaries {
            for field in ["carry_i32le_sha256", "shift_hist_i32le_sha256"] {
                require(
                    boundary[field]
                        .as_str()
                        .is_some_and(|h| h.len() == 64 && h.bytes().all(|c| c.is_ascii_hexdigit())),
                    &format!("malformed row {id} state digest: {field}"),
                )?;
            }
        }
        boundary_count += boundaries.len();
        let emitted: Vec<u32> = serde_json::from_value(capture["emitted"].clone())?;
        let content: Vec<_> = emitted.into_iter().take_while(|&id| id > 1).collect();
        let recorded: Vec<u8> = serde_json::from_value(capture["response_bytes"].clone())?;
        require(
            tokenizer.decode_bytes(&content) == recorded,
            &format!("decoded response byte mismatch at row {id}"),
        )?;
        eos_text_count += usize::from(
            recorded
                .windows(eos_surface.len())
                .any(|window| window == eos_surface.as_slice()),
        );
    }
    Ok(
        json!({"rows":captures.len(), "state_boundaries":boundary_count,
        "checkpoint_sha256":checkpoint, "capture_sha256":digest(&capture_bytes),
        "manifest_sha256":manifest_pin, "all_original_transcripts_match":true,
        "replies_containing_literal_eos_text":eos_text_count}),
    )
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [mode, tokenizer_path, tokenizer_pin, rest @ ..] = args.as_slice() else {
        return Err("usage: v4-pkm-reply-readback MODE TOKENIZER TOKENIZER_SHA [PROJECTION ORDINARY CHECKPOINT_SHA]".into());
    };
    let bytes = fs::read(tokenizer_path)?;
    require(
        digest(&bytes) == *tokenizer_pin,
        "tokenizer identity mismatch",
    )?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("invalid tokenizer")?;
    require(
        tokenizer.vocab_size() == 4096 && tokenizer.decode_bytes(&[1]) == b"<|eos|>",
        "unexpected vocabulary or EOS identity",
    )?;
    let result = match (mode.as_str(), rest) {
        ("tokens", []) => token_pieces(&tokenizer, tokenizer_pin),
        ("check", [projection, ordinary, checkpoint]) => check_transcript(
            &tokenizer,
            tokenizer_pin,
            Path::new(projection),
            Path::new(ordinary),
            checkpoint,
        )?,
        _ => return Err("use tokens or check mode".into()),
    };
    println!("{}", serde_json::to_string(&result)?);
    Ok(())
}
