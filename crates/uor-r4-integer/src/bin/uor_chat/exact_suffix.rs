//! Cold ordinary dialogue through the frozen exact suffix count artifact.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::Path,
    time::Instant,
};
use uor_r4_integer::ordinary_p4::{encode_discrete_messages, MAX_MESSAGE_BYTES};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

#[path = "../../../../uor-r4-discrete/src/exact_suffix_table.rs"]
mod packed;
use packed::{History, Table, MAX_ORDER};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ENVELOPE: usize = 30_535_687;
const MAX_PROMPT_TOKENS: usize = 32_768;
const MAX_OUTPUT_TOKENS: usize = 1_024;
const BOS: u16 = 0;
const EOS: u16 = 1;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: String,
    table: String,
    table_sha256: String,
    tokenizer: String,
    tokenizer_sha256: String,
    train_manifest_sha256: String,
    eos_id: u16,
    order_limit: usize,
}

fn digest_pin(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(format!("{} must be a regular file", path.display()).into());
    }
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(format!("{} must be a regular file", path.display()).into());
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(format!("{} exceeds {limit} bytes", path.display()).into());
    }
    Ok(bytes)
}

fn verify_hash(bytes: &[u8], pin: &str, label: &str) -> Result<()> {
    if hex::encode(Sha256::digest(bytes)) != pin {
        return Err(format!("{label} SHA-256 mismatches the bound digest").into());
    }
    Ok(())
}

fn bind(dir: &Path, manifest_pin: &str) -> Result<(Vec<u8>, ByteBpeTokenizer)> {
    let manifest_bytes = read_bounded(&dir.join("manifest.json"), 4096)?;
    verify_hash(&manifest_bytes, manifest_pin, "manifest")?;
    let manifest: Manifest = serde_json::from_slice(&manifest_bytes)?;
    if manifest.format != "UORESC01"
        || manifest.table != "table.bin"
        || manifest.tokenizer != "tokenizer.json"
        || !digest_pin(&manifest.train_manifest_sha256)
        || manifest.eos_id != EOS
        || manifest.order_limit != MAX_ORDER
    {
        return Err("unsupported exact suffix manifest".into());
    }
    let remaining = ENVELOPE - manifest_bytes.len();
    let tokenizer_bytes = read_bounded(&dir.join("tokenizer.json"), remaining)?;
    verify_hash(&tokenizer_bytes, &manifest.tokenizer_sha256, "tokenizer")?;
    let table = read_bounded(&dir.join("table.bin"), remaining - tokenizer_bytes.len())?;
    verify_hash(&table, &manifest.table_sha256, "table")?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes)
        .ok_or("invalid tokenizer JSON")?;
    if tokenizer.vocab_size() > usize::from(u16::MAX) + 1
        || tokenizer.token_id("<|bos|>") != Some(u32::from(BOS))
        || tokenizer.token_id("<|eos|>") != Some(u32::from(EOS))
    {
        return Err("tokenizer does not match original u16 IDs or special tokens".into());
    }
    Ok((table, tokenizer))
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    Miss,
}

#[derive(Serialize)]
struct Trace {
    emitted_ids: Vec<u16>,
    stop: Stop,
    effective_orders: Vec<usize>,
    winner_counts: Vec<u64>,
    prefix_tokens: usize,
    prefix_sha256: String,
    binding_ns: u128,
    prefill_ns: u128,
    decode_ns: u128,
}

fn run(args: &[OsString]) -> Result<()> {
    let [dir, messages_flag, messages, manifest_flag, manifest_pin, cap_flag, cap, trace_flag, trace_path] =
        args
    else {
        return Err("expected deployment, messages, manifest SHA-256, output cap and trace".into());
    };
    if messages_flag != "--messages"
        || manifest_flag != "--manifest-sha256"
        || cap_flag != "--max-tokens"
        || trace_flag != "--trace-file"
    {
        return Err("expected --messages, --manifest-sha256, --max-tokens and --trace-file".into());
    }
    let manifest_pin = manifest_pin
        .to_str()
        .filter(|pin| digest_pin(pin))
        .ok_or("expected lowercase manifest SHA-256")?;
    let cap: usize = cap.to_str().ok_or("invalid --max-tokens")?.parse()?;
    if !(1..=MAX_OUTPUT_TOKENS).contains(&cap) {
        return Err("output cap outside 1..=1024".into());
    }
    let binding = Instant::now();
    let (bytes, tokenizer) = bind(Path::new(dir), manifest_pin)?;
    let table = Table::open(&bytes, Some(tokenizer.vocab_size()))?;
    let binding_ns = binding.elapsed().as_nanos();

    let messages = read_bounded(Path::new(messages), MAX_MESSAGE_BYTES)?;
    let prefill = Instant::now();
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let prompt = encode_discrete_messages(&messages, &encoder, &protocol)?;
    if prompt.len() > MAX_PROMPT_TOKENS {
        return Err("prompt exceeds the exact suffix client token limit".into());
    }
    let mut history = History::new();
    for &token in &prompt {
        if token as usize >= tokenizer.vocab_size() {
            return Err("prompt token outside the bound vocabulary".into());
        }
        history.push(token as u16);
    }
    let prefill_ns = prefill.elapsed().as_nanos();
    let mut prefix = Sha256::new();
    for &token in &prompt {
        prefix.update((token as u16).to_le_bytes());
    }
    let mut trace = Trace {
        emitted_ids: Vec::with_capacity(cap),
        stop: Stop::Cap,
        effective_orders: Vec::with_capacity(cap),
        winner_counts: Vec::with_capacity(cap),
        prefix_tokens: prompt.len(),
        prefix_sha256: hex::encode(prefix.finalize()),
        binding_ns,
        prefill_ns,
        decode_ns: 0,
    };

    let decode = Instant::now();
    for _ in 0..cap {
        let Some((order, (id, count))) = table.lookup(&history) else {
            trace.stop = Stop::Miss;
            break;
        };
        trace.emitted_ids.push(id);
        trace.effective_orders.push(order);
        trace.winner_counts.push(count);
        history.push(id);
        if id == EOS {
            trace.stop = Stop::Eos;
            break;
        }
    }
    trace.decode_ns = decode.elapsed().as_nanos();

    let mut trace_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(trace_path)?;
    serde_json::to_writer(&mut trace_file, &trace)?;
    writeln!(trace_file)?;
    let reply: Vec<u32> = trace
        .emitted_ids
        .iter()
        .take_while(|&&id| id != EOS)
        .copied()
        .map(u32::from)
        .collect();
    io::stdout()
        .lock()
        .write_all(&tokenizer.decode_bytes(&reply))?;
    Ok(())
}

pub(super) fn usage() {
    eprintln!("Usage: uor-chat --exact-suffix DIR --messages FILE --manifest-sha256 SHA --max-tokens N --trace-file FILE");
}

pub(super) fn try_main() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--exact-suffix")) {
        return false;
    }
    let args = args.collect::<Vec<_>>();
    if args.len() == 1 && args[0] == "--help" {
        usage();
        return true;
    }
    if let Err(error) = run(&args) {
        eprintln!("Exact suffix: {error}");
        std::process::exit(1);
    }
    true
}
