use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    error::Error,
    fs,
    io::{BufRead, Write},
    path::Path,
    process::Command,
};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CLI: &str = "15d5856ebf19200021700f77166a4caa641896c5f54ef0dbec279e0cc70a77e2";
const ACTIVE: &str = "1f8196ad1e66feaa4a48df69fdb04cf94c1a25a267c85fa330a1e07519f9a7fb";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const PROMPTS: &str = "f8c3a39301fb7d6ebfbe28e53e387d87cbac9a804f7ce32bd49ccb0f72b936c3";
const CUBIN: &str = "8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713";
const MANIFEST: &str = "2625a45989889dbc00d0e0c78a24cdb62042f073816511be38c6eadda7b499cf";

const MARKER: [u16; 7] = [33, 201, 35, 560, 652, 714, 28];
const EOS: u32 = 1;

#[derive(Deserialize)]
struct Prompt {
    pair: u16,
    passage: String,
    history: String,
    prefix: Vec<u16>,
    messages: Vec<Value>,
}

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn pinned(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if digest(&bytes) != expected {
        return Err(format!("SHA-256 mismatch: {}", path.display()).into());
    }
    Ok(bytes)
}

fn jsonl<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    bytes
        .lines()
        .map(|line| Ok(serde_json::from_str(&line?)?))
        .collect()
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [
        verifier_sha,
        cli,
        tokenizer,
        active,
        prompts,
        gpu,
        gpu_rows_sha,
        output,
    ] = args.as_slice()
    else {
        return Err("usage: factorial-cold VERIFIER_SHA ORIGINAL_CLI TOKENIZER ACTIVE PROMPTS GPU_OUTPUT GPU_ROWS_SHA NEW_COLD_OUTPUT".into());
    };
    pinned(&std::env::current_exe()?, verifier_sha)?;
    pinned(Path::new(cli), CLI)?;
    pinned(Path::new(active), ACTIVE)?;
    let tok =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(Path::new(tokenizer), TOKENIZER)?)
            .ok_or("invalid pinned tokenizer")?;
    let prompts: Vec<Prompt> = jsonl(&pinned(Path::new(prompts), PROMPTS)?)?;
    let gpu = Path::new(gpu);
    let gpu_rows: Vec<Value> = jsonl(&pinned(&gpu.join("rows.jsonl"), gpu_rows_sha)?)?;
    let gpu_report_bytes = fs::read(gpu.join("report.json"))?;
    let gpu_report: Value = serde_json::from_slice(&gpu_report_bytes)?;
    if prompts.len() != 8
        || gpu_rows.len() != 8
        || gpu_report["rows_sha256"] != gpu_rows_sha.as_str()
        || gpu_report["input_sha256"] != PROMPTS
        || gpu_report["artifact_sha256"] != ACTIVE
        || gpu_report["cubin_sha256"] != CUBIN
        || gpu_report["prompts"] != 8
        || gpu_report["native_transition_matches"] != 8
        || gpu_report["gpu"] != "NVIDIA GeForce RTX 4090"
        || gpu_report["gpu_cc"] != json!([8, 9])
    {
        return Err("unexpected registered-input or physical-result identity".into());
    }
    let mut seen = BTreeSet::new();
    let mut jobs = Vec::new();
    for (prompt, gpu_row) in prompts.iter().zip(&gpu_rows) {
        let name = format!("{}-{}{}", prompt.pair, prompt.passage, prompt.history);
        let prefix_bytes: Vec<_> = prompt
            .prefix
            .iter()
            .flat_map(|id| id.to_le_bytes())
            .collect();
        let prefix_sha = digest(&prefix_bytes);
        let token = gpu_row["actual_opening_id"]
            .as_u64()
            .filter(|id| (1..4096).contains(id))
            .ok_or("invalid physical opening ID")? as u32;
        if ![33, 120].contains(&prompt.pair)
            || !["A", "B"].contains(&prompt.passage.as_str())
            || !["A", "B"].contains(&prompt.history.as_str())
            || !seen.insert(name.clone())
            || !prompt.prefix.ends_with(&MARKER)
            || prompt.messages.len() != 5
            || prompt
                .messages
                .iter()
                .zip(["user", "assistant", "user", "assistant", "user"])
                .any(|(m, role)| {
                    m.as_object().is_none_or(|fields| fields.len() != 2)
                        || m["role"] != role
                        || m["content"].as_str().is_none()
                })
            || gpu_row["pair"] != prompt.pair
            || gpu_row["passage"] != prompt.passage
            || gpu_row["history"] != prompt.history
            || gpu_row["prefix_u16le_sha256"] != prefix_sha
            || gpu_row["checkpoint_sha256"] != ACTIVE
            || gpu_row["checkpoint_step"] != 3334
            || gpu_row["native_transition_match"] != true
        {
            return Err(format!("cold/physical registered row mismatch: {name}").into());
        }
        jobs.push((name, prompt, prefix_sha, token));
    }

    let out = Path::new(output);
    fs::create_dir(out)?;
    let manifest = serde_json::to_vec(&json!({
        "schema":"uor-r4.butterfly-v3-chat/1", "checkpoint_sha256":ACTIVE,
        "tokenizer_sha256":TOKENIZER, "dialogue_protocol":2, "vocab_size":4096,
        "bos_id":0, "eos_id":EOS,
    }))?;
    let manifest_sha = digest(&manifest);
    if manifest_sha != MANIFEST {
        return Err("frozen bundle manifest SHA-256 mismatch".into());
    }

    let manifest_path = out.join("manifest.json");
    write_new(&manifest_path, &manifest)?;
    let mut summaries = Vec::new();
    for (name, prompt, prefix_sha, token) in jobs {
        let messages_path = out.join(format!("{name}.messages.json"));
        let trace_path = out.join(format!("{name}.trace.json"));
        let messages = serde_json::to_vec(&prompt.messages)?;
        write_new(&messages_path, &messages)?;
        let result = Command::new(cli)
            .arg("--butterfly-v3")
            .arg(&manifest_path)
            .args([&manifest_sha, active, tokenizer])
            .arg(&messages_path)
            .args(["1", "--trace"])
            .arg(&trace_path)
            .output()?;
        write_new(&out.join(format!("{name}.response.bytes")), &result.stdout)?;
        write_new(&out.join(format!("{name}.stderr")), &result.stderr)?;
        if !result.status.success() {
            return Err(format!("ordinary CLI failed: {name}").into());
        }
        let trace_bytes = fs::read(trace_path)?;
        let trace: Value = serde_json::from_slice(&trace_bytes)?;
        let (stop, expected_stdout) = if token == EOS {
            ("eos", vec![])
        } else {
            ("cap", tok.decode_bytes(&[token]))
        };
        if trace["prefix"] != json!(prompt.prefix)
            || trace["prefix_u16le_sha256"] != prefix_sha
            || trace["emitted"] != json!([token])
            || trace["stop"] != stop
            || result.stdout != expected_stdout
        {
            return Err(format!("ordinary cold parity mismatch: {name}").into());
        }
        summaries.push(json!({
            "pair":prompt.pair, "passage":prompt.passage, "history":prompt.history,
            "prefix_u16le_sha256":prefix_sha, "trace_sha256":digest(&trace_bytes),
            "messages_sha256":digest(&messages), "actual_opening_id":token, "stop":stop,
            "response_bytes_sha256":digest(&result.stdout),
            "prefix_ids_equal":true, "opening_id_equal":true, "stop_equal":true, "stdout_equal":true,
        }));
    }
    let report = json!({
        "schema":"uor-crossed-opening-ordinary-cold/1", "verdict":"COMPLETE", "cap":1,
        "checked":summaries.len(), "artifact_sha256":ACTIVE, "tokenizer_sha256":TOKENIZER,
        "prompt_sha256":PROMPTS, "cli_sha256":CLI, "verifier_sha256":verifier_sha,
        "manifest_sha256":manifest_sha, "gpu_rows_sha256":gpu_rows_sha,
        "gpu_report_sha256":digest(&gpu_report_bytes), "rows":summaries,
    });
    write_new(
        &out.join("report.json"),
        &serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}
