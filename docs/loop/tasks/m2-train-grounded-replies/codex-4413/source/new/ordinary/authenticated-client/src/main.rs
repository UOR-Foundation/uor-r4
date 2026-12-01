mod device;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fs,
    io::{BufRead, BufReader, BufWriter, Write},
    path::Path,
    process::Command,
};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const BOS: u16 = 0;
const EOS: u16 = 1;
const VOCAB: usize = 4096;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const CONTROL: &str = "e0100cc7b03bbeb7a39f9080816f03221ec13f87740ff7c0a5b32f18f8f5e871";
const BANDED: &str = "ae25575d9375a1c05a7c203d02c1c06a264368e3358702733f3f91aeffdcb1ad";
const GUARD: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";
const WICK_GPU: &str = "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Projection {
    schema: String,
    tokenizer_sha256: String,
    rows: Vec<Prompt>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prompt {
    id: usize,
    prefix: Vec<u16>,
    messages: Vec<Turn>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    InvalidBos,
    Cap,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Capture {
    emitted: Vec<u16>,
    stop: Stop,
    state_boundaries: Vec<Boundary>,
}

#[derive(Deserialize)]
struct ClientTrace {
    prefix: Vec<u16>,
    prefix_u16le_sha256: String,
    max_tokens: usize,
    checkpoint_sha256: String,
    tokenizer_sha256: String,
    manifest_sha256: String,
    learned_source: Option<serde_json::Value>,
    #[serde(flatten)]
    capture: Capture,
}

#[derive(Deserialize, Serialize)]
struct Row {
    id: usize,
    prefix_u16le_sha256: String,
    response_bytes: Vec<u8>,
    #[serde(flatten)]
    capture: Capture,
}

fn require(condition: bool, message: &str) -> Result<()> {
    if !condition {
        return Err(message.into());
    }
    Ok(())
}

fn state_hash<const N: usize>(words: impl IntoIterator<Item = [u8; N]>) -> String {
    let mut hash = Sha256::new();
    for word in words {
        hash.update(word);
    }
    format!("{:x}", hash.finalize())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn pinned(path: &str, hash: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if digest(&bytes) != hash {
        return Err(format!("SHA-256 mismatch for {path}").into());
    }
    Ok(bytes)
}

fn validate_prefix(prefix: &[u16]) -> Result<()> {
    require(
        prefix.first() == Some(&BOS)
            && prefix.len() <= 4096
            && prefix[1..]
                .iter()
                .all(|&id| id != BOS && usize::from(id) < VOCAB),
        "invalid literal role prefix",
    )
}

fn validate(row: &Row, prompt: &Prompt, cap: usize, tokenizer: &ByteBpeTokenizer) -> Result<()> {
    let emitted = &row.capture.emitted;
    let content: Vec<_> = emitted
        .iter()
        .copied()
        .take_while(|&id| id > EOS)
        .map(u32::from)
        .collect();
    let stop = match emitted.get(content.len()) {
        Some(&EOS) => Stop::Eos,
        Some(&BOS) => Stop::InvalidBos,
        _ => Stop::Cap,
    };
    require(
        row.id == prompt.id
            && row.prefix_u16le_sha256
                == state_hash(prompt.prefix.iter().map(|id| id.to_le_bytes()))
            && row.capture.stop == stop
            && emitted.iter().all(|&id| usize::from(id) < VOCAB)
            && emitted.len() <= cap
            && emitted.len() == content.len() + usize::from(stop != Stop::Cap)
            && (stop != Stop::Cap || content.len() == cap)
            && row.capture.state_boundaries.len() == content.len() + 1
            && row
                .capture
                .state_boundaries
                .iter()
                .enumerate()
                .all(|(i, s)| s.tokens_seen == prompt.prefix.len() + i)
            && row.response_bytes == tokenizer.decode_bytes(&content),
        "ordinary trace or literal response mismatch",
    )
}

fn ordinary(
    chat: &str,
    model: &str,
    model_pin: &str,
    tokenizer: &str,
    prompts: &[Prompt],
    cap: usize,
    output: &Path,
    tok: &ByteBpeTokenizer,
) -> Result<()> {
    fs::create_dir(output)?;
    let manifest = output.join("manifest.json");
    let bytes = serde_json::to_vec(&serde_json::json!({
        "schema": "uor-r4.butterfly-v4-chat/1", "checkpoint_sha256": model_pin,
        "tokenizer_sha256": TOKENIZER, "dialogue_protocol": 2,
        "vocab_size": VOCAB, "bos_id": BOS, "eos_id": EOS,
    }))?;
    let manifest_pin = digest(&bytes);
    fs::write(&manifest, bytes)?;
    let mut rows = BufWriter::new(fs::File::create(output.join("capture.jsonl"))?);
    for prompt in prompts {
        let messages = output.join(format!("{}.messages.json", prompt.id));
        fs::write(&messages, serde_json::to_vec(&prompt.messages)?)?;
        let trace_path = output.join(format!("{}.trace.json", prompt.id));
        let result = Command::new(chat)
            .arg("--butterfly-v4")
            .arg(&manifest)
            .args([&manifest_pin, model, tokenizer])
            .arg(messages)
            .arg(cap.to_string())
            .arg("--trace")
            .arg(&trace_path)
            .output()?;
        let status = match (result.status.code(), result.stderr.as_slice()) {
            (Some(0), b"stop=eos\n") => Stop::Eos,
            (Some(0), b"stop=cap\n") => Stop::Cap,
            (Some(1), b"stop=invalid_bos\n") => Stop::InvalidBos,
            _ => {
                return Err(format!(
                    "ordinary process failed at row {}: {}",
                    prompt.id,
                    String::from_utf8_lossy(&result.stderr)
                )
                .into())
            }
        };
        let trace: ClientTrace = serde_json::from_slice(&fs::read(trace_path)?)?;
        require(
            trace.prefix == prompt.prefix
                && trace.max_tokens == cap
                && trace.checkpoint_sha256 == model_pin
                && trace.tokenizer_sha256 == TOKENIZER
                && trace.manifest_sha256 == manifest_pin
                && trace.capture.stop == status
                && trace.learned_source.is_none(),
            "ordinary CLI provenance mismatch",
        )?;
        let row = Row {
            id: prompt.id,
            prefix_u16le_sha256: trace.prefix_u16le_sha256,
            response_bytes: result.stdout,
            capture: trace.capture,
        };
        validate(&row, prompt, cap, tok)?;
        serde_json::to_writer(&mut rows, &row)?;
        writeln!(rows)?;
    }
    rows.flush()?;
    Ok(())
}

fn read_rows(
    path: &str,
    prompts: &[Prompt],
    cap: usize,
    tok: &ByteBpeTokenizer,
) -> Result<Vec<Row>> {
    let rows = BufReader::new(fs::File::open(path)?)
        .lines()
        .map(|line| -> Result<Row> { Ok(serde_json::from_str(&line?)?) })
        .collect::<Result<Vec<_>>>()?;
    require(rows.len() == prompts.len(), "ordinary roster incomplete")?;
    for (row, prompt) in rows.iter().zip(prompts) {
        validate(row, prompt, cap, tok)?;
    }
    Ok(rows)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [mode, model, model_pin, tokenizer_path, projection, projection_pin, cap, rest @ ..] =
        args.as_slice()
    else {
        return Err("usage: v4-carry-client MODE MODEL MODEL_SHA TOKENIZER PROJECTION PROJECTION_SHA CAP MODE_ARGS; ordinary|guard: CHAT NEW_DIRECTORY; parity: CUBIN CUBIN_SHA CAPTURE_JSONL".into());
    };
    require(
        matches!(model_pin.as_str(), CONTROL | BANDED)
            || (mode == "guard" && model_pin == GUARD)
            || std::env::var("UOR_4406_VERIFIED_CHECKPOINT").as_deref() == Ok(model_pin.as_str()),
        "unregistered model",
    )?;
    let cap: usize = cap.parse()?;
    require((1..=1024).contains(&cap), "invalid cap")?;
    let artifact = pinned(model, model_pin)?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tokenizer_path, TOKENIZER)?)
            .ok_or("invalid tokenizer")?;
    let mut packet: Projection = serde_json::from_slice(&pinned(projection, projection_pin)?)?;
    require(
        packet.schema == "uor-r4.4402-natural-prefixes/1"
            && packet.tokenizer_sha256 == TOKENIZER
            && packet.rows.len() >= 2
            && packet.rows.iter().enumerate().all(|(i, row)| row.id == i),
        "incorrect frozen 4402 roster",
    )?;
    for prompt in &packet.rows {
        validate_prefix(&prompt.prefix)?;
    }
    match (mode.as_str(), rest) {
        ("guard", [chat, output]) => {
            require(model_pin == GUARD, "guard requires historical model")?;
            packet.rows.truncate(2);
            ordinary(
                chat,
                model,
                model_pin,
                tokenizer_path,
                &packet.rows,
                cap,
                Path::new(output),
                &tokenizer,
            )?;
        }
        ("ordinary", [chat, output]) => ordinary(
            chat,
            model,
            model_pin,
            tokenizer_path,
            &packet.rows,
            cap,
            Path::new(output),
            &tokenizer,
        )?,
        ("parity", [cubin, cubin_pin, captures]) => {
            require(
                std::env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok(WICK_GPU),
                "Wick GPU required",
            )?;
            let bytes = pinned(cubin, cubin_pin)?;
            let rows = read_rows(captures, &packet.rows, cap, &tokenizer)?;
            let mut boundaries = 0;
            for (prompts, ordinary) in packet.rows.chunks(32).zip(rows.chunks(32)) {
                let records: Vec<_> = prompts.iter().map(|p| (p.prefix.as_slice(), cap)).collect();
                let physical = device::evaluate(&artifact, &bytes, &records, true)?;
                require(physical.len() == ordinary.len(), "device roster incomplete")?;
                for (actual, expected) in physical.iter().zip(ordinary) {
                    if *actual != expected.capture {
                        let first_boundary_difference = actual
                            .state_boundaries
                            .iter()
                            .zip(&expected.capture.state_boundaries)
                            .position(|(a, b)| a != b);
                        return Err(format!("stock CUDA parity differs at row {}, first state difference {:?}, emitted IDs match {}, stop matches {}",
                            expected.id, first_boundary_difference, actual.emitted == expected.capture.emitted,
                            actual.stop == expected.capture.stop).into());
                    }
                    boundaries += actual.state_boundaries.len();
                }
            }
            println!(
                "{}",
                serde_json::json!({"rows": rows.len(), "state_boundaries": boundaries,
                "checkpoint_sha256": model_pin, "stock_cubin_sha256": cubin_pin,
                "projection_sha256": projection_pin, "ordinary_capture_sha256": digest(&fs::read(captures)?),
                "stock_self_fed_cuda_matches": true})
            );
        }
        _ => return Err("invalid mode or mode arguments".into()),
    }
    Ok(())
}
