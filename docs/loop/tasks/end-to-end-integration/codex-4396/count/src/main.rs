//! Read the unchanged deployed count endpoint from its ordinary and physical entry points.
#[path = "../../../../written-state-count-model/codex-4389/audit/src/keys.rs"]
mod keys;

use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use uor_r4_tokenizer::ByteBpeTokenizer;
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const PROJECTION: &str = "5c8e1657f30948f84e0d67e75a9bca7210e8500e3032ff513281b85be5f35efb";
const TABLE: &str = "fbe3670529636748146dde95f1bd5323ba73ed71dd496038b505bb924b88c06f";
const MANIFEST: &str = "eac3aaab57b8a815fa0accd3d6e7d957d45a93f51cc4998b68914e19a144835d";
const TOK: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const CHAT: &str = "f8050e288c6b3f5df34b12d3ce97d3f3167090a1b707f88d2c0df7001e74bc98";
const GPU: &str = "cb4b46c6ed1825ab9b0452a2d64fa908a6fbbf64b678a457a6d63f511bd3e5b0";
fn check(ok: bool, msg: &str) -> Result<()> {
    if !ok {
        return Err(msg.into());
    }
    Ok(())
}
fn digest(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn pin(p: &Path, h: &str) -> Result<Vec<u8>> {
    let b = fs::read(p)?;
    check(
        digest(&b) == h,
        &format!("digest mismatch: {}", p.display()),
    )?;
    Ok(b)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    id: usize,
    prefix: Vec<u16>,
    messages: String,
    messages_sha256: String,
}
fn device_trace(s: &str) -> Result<Value> {
    let mut ids = Vec::<u16>::new();
    let mut orders = Vec::<usize>::new();
    let mut counts = Vec::<u64>::new();
    let mut stop = None;
    for line in s.lines() {
        check(stop.is_none(), "data after physical stop")?;
        let fields = line.split('\t').collect::<Vec<_>>();
        match fields.as_slice() {
            ["stop", end] => {
                check(["miss", "eos", "cap"].contains(end), "unknown stop")?;
                stop = Some(*end);
            }
            [i, k, id, n] => {
                check(
                    i.parse::<usize>()? == ids.len() && ids.len() < 8,
                    "invalid step",
                )?;
                ids.push(id.parse()?);
                orders.push(k.parse()?);
                counts.push(n.parse()?);
            }
            _ => return Err("malformed count response".into()),
        }
    }
    let end = stop.ok_or("missing stop")?;
    check(
        ids.iter().all(|&v| v > 0 && v < 4096)
            && ids.iter().position(|&v| v == 1)
                == (end == "eos").then(|| ids.len().saturating_sub(1))
            && (end != "cap" || ids.len() == 8)
            && counts.iter().all(|&n| n > 0),
        "invalid stop or IDs",
    )?;
    Ok(json!({"emitted_ids":ids,"effective_orders":orders,"winner_counts":counts,"stop":end}))
}
fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [mode, go, go_pin, panel, package, chat, replay, out] = args.as_slice() else {
        return Err("preflight|run GO GO_SHA PANEL PACKAGE CHAT REPLAY NEW_OUT".into());
    };
    let release: Value = serde_json::from_slice(&pin(Path::new(go), go_pin)?)?;
    check(
        release["schema"] == "uor-r4.4396-eval/1"
            && release["count_sha256"] == digest(&fs::read(env::current_exe()?)?)
            && release["projection_sha256"] == PROJECTION
            && matches!(mode.as_str(), "preflight" | "run"),
        "invalid count release",
    )?;
    let package = Path::new(package);
    let panel = Path::new(panel);
    let table = pin(&package.join("table.bin"), TABLE)?;
    let tokenizer = pin(&package.join("tokenizer.json"), TOK)?;
    let bytes =
        table.len() + tokenizer.len() + pin(&package.join("manifest.json"), MANIFEST)?.len();
    check(bytes == 20661285, "package size drift")?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer).ok_or("invalid tokenizer")?;
    let table_keys = keys::open(&table)?;
    pin(Path::new(chat), CHAT)?;
    pin(Path::new(replay), GPU)?;
    let projection = pin(&panel.join("projection.jsonl"), PROJECTION)?;
    let rows = std::str::from_utf8(&projection)?
        .lines()
        .map(serde_json::from_str::<Row>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    check(rows.len() == 64, "expected 64 unique rows")?;
    for (index, row) in rows.iter().enumerate() {
        check(
            row.id == index && row.messages == format!("{index:03}.json"),
            "invalid original row identity",
        )?;
        pin(&panel.join(&row.messages), &row.messages_sha256)?;
    }
    if mode == "preflight" {
        println!(
            "verified {} projected rows and {bytes} deployment bytes",
            rows.len()
        );
        return Ok(());
    }
    let uuid = release["gpu_uuid"].as_str().ok_or("missing released GPU")?;
    check(
        env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok(uuid)
            && env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1")
            && env::var("CUDA_DISABLE_JIT").as_deref() == Ok("1")
            && env::var_os("CUDA_FORCE_JIT").is_none()
            && env::var_os("CUDA_FORCE_PTX_JIT").is_none(),
        "wrong device/JIT policy",
    )?;
    let physical = Command::new("nvidia-smi")
        .args([
            "--id",
            uuid,
            "--query-gpu=uuid,compute_cap",
            "--format=csv,noheader,nounits",
        ])
        .output()?;
    check(
        physical.status.success()
            && std::str::from_utf8(&physical.stdout)?.trim() == format!("{uuid}, 8.9"),
        "wrong physical device",
    )?;
    let out = PathBuf::from(out);
    fs::create_dir(&out)?;
    let mut captures = Vec::new();
    for row in &rows {
        let trace = out.join(format!("{}.json", row.id));
        let args = row
            .prefix
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let dev = Command::new(replay)
            .arg("read")
            .arg(package.join("table.bin"))
            .args(["8", "1", &args])
            .output()?;
        check(
            dev.status.success(),
            &format!(
                "physical count read failed: {}",
                String::from_utf8_lossy(&dev.stderr)
            ),
        )?;
        let expected = device_trace(std::str::from_utf8(&dev.stdout)?)?;
        let client = Command::new(chat)
            .arg("--exact-suffix")
            .arg(package)
            .arg("--messages")
            .arg(panel.join(&row.messages))
            .args([
                "--manifest-sha256",
                MANIFEST,
                "--max-tokens",
                "8",
                "--trace-file",
            ])
            .arg(&trace)
            .output()?;
        check(
            client.status.success(),
            &format!(
                "ordinary count read failed: {}",
                String::from_utf8_lossy(&client.stderr)
            ),
        )?;
        let observed: Value = serde_json::from_slice(&fs::read(trace)?)?;
        for key in ["emitted_ids", "effective_orders", "winner_counts", "stop"] {
            check(
                observed[key] == expected[key],
                "physical/client count mismatch",
            )?;
        }
        let pref = digest(
            &row.prefix
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .collect::<Vec<_>>(),
        );
        check(
            observed["prefix_sha256"] == pref && observed["prefix_tokens"] == row.prefix.len(),
            "ordinary count prefix differs",
        )?;
        let emitted: Vec<u32> = serde_json::from_value(expected["emitted_ids"].clone())?;
        let content = emitted
            .iter()
            .copied()
            .take_while(|id| *id != 1)
            .collect::<Vec<_>>();
        check(
            tok.decode_bytes(&content) == client.stdout,
            "ordinary count decoded bytes differ",
        )?;
        captures.push(json!({"id":row.id,"prefix_sha256":pref,"trace":expected,"response_bytes":client.stdout}));
    }
    // All unordered prefix pairs. The grader selects factorial edges by their labels later.
    let mut certificates = Vec::new();
    for (i, a) in rows.iter().enumerate() {
        for b in &rows[i + 1..] {
            let result = table_keys.classify(&a.prefix, &b.prefix);
            certificates.push(json!({"a":a.id,"b":b.id,"same_entry":result.same_entry,"all_continuations":result.all_continuations,"shared_suffix":result.shared,"depths":[result.depth_a,result.depth_b]}));
        }
    }
    fs::write(
        out.join("result.json"),
        serde_json::to_vec(
            &json!({"rows":captures,"certificates":certificates,"bytes":bytes,"release_sha256":go_pin}),
        )?,
    )?;
    Ok(())
}
