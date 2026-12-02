//! Compare the unmodified Claude-468 ordinary client with every S23 DEV output of a hash-bound checkpoint.
//! Usage: client_parity SURFACE_JSONL ACTIVE_JSONL TOKENIZER CHECKPOINT CLIENT NEW_OUT_DIR [TRAIN_RECEIPT TRUSTED_RECEIPT_SHA]
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, io::Write, path::Path, process::Command};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}
fn sha(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}
fn rows(p: &Path) -> Result<Vec<Value>> {
    fs::read_to_string(p)?
        .lines()
        .map(|l| Ok(serde_json::from_str(l)?))
        .collect()
}
fn wanted(rows: &[Value], event: &str) -> Result<BTreeMap<String, Value>> {
    let mut map = BTreeMap::new();
    for row in rows
        .iter()
        .filter(|r| r["event"] == event && r["split"] == "dev")
    {
        let label = row["id"].as_str().ok_or("missing id")?;
        if map.insert(label.to_string(), row.clone()).is_some() {
            return Err("duplicate case id".into());
        }
    }
    Ok(map)
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [surfaces, active, tokenizer, checkpoint, client, directory, training @ ..] =
        args.as_slice()
    else {
        return Err(
            "expected SURFACE_JSONL ACTIVE_JSONL TOKENIZER CHECKPOINT CLIENT NEW_OUT_DIR".into(),
        );
    };
    let directory = Path::new(directory);
    let surface = rows(Path::new(surfaces))?;
    let active = rows(Path::new(active))?;
    let cp_sha = sha(&fs::read(checkpoint)?);
    let tok_sha = sha(&fs::read(tokenizer)?);
    let bin_sha = sha(&fs::read(client)?);
    if tok_sha != "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
        || bin_sha != "b7c0f0274e075f9c40340beba3356039d80b1852cf65b4f80c053d4d9c317136"
    {
        return Err("unregistered tokenizer or ordinary client".into());
    }
    let original = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    let head = active.first().ok_or("missing identity")?;
    let (expected_rows, source) = match training {
        [] => {
            if cp_sha != original
                && cp_sha != "2770e0d00d5ed5dc7b1f1d1e42e667069941ca4a463abc7025e076b7ffb4b66d"
            {
                return Err("unregistered frozen checkpoint".into());
            }
            (192, Value::Null)
        }
        [path, pin] => {
            let data = fs::read(path)?;
            let pin = pin.to_str().ok_or("invalid trusted training receipt SHA")?;
            if sha(&data) != pin {
                return Err("wrong training receipt SHA".into());
            }
            let doc: Value = serde_json::from_slice(&data)?;
            let name = Path::new(checkpoint)
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or("invalid model filename")?;
            let records = doc["models"].as_array().ok_or("no training endpoints")?;
            let found: Vec<_> = records
                .iter()
                .filter(|r| r["filename"] == name && r["checkpoint_sha"] == cp_sha)
                .collect();
            if doc["base_sha"] != original
                || doc["tokenizer_sha"] != tok_sha
                || records.len() != 14
                || found.len() != 1
            {
                return Err("unexpected trainer custody, checkpoint or tokenizer".into());
            }
            let arm = found[0]["arm"].as_str().ok_or("missing learned arm")?;
            let seed = found[0]["seed"].as_u64().ok_or("missing schedule")?;
            if !matches!(
                arm,
                "local"
                    | "trunk"
                    | "odd"
                    | "local_exchanged"
                    | "trunk_exchanged"
                    | "zero"
                    | "frozen"
            ) || !matches!(seed, 11 | 29)
            {
                return Err("unregistered training arm or schedule".into());
            }
            (
                48,
                json!({"receipt_sha":pin,"base_sha":original,"arm":arm,"seed":seed,"filename":name}),
            )
        }
        _ => return Err("expected optional TRAIN_RECEIPT and TRUSTED_RECEIPT_SHA together".into()),
    };
    let tail = active.last().ok_or("missing complete")?;
    if head["checkpoint_sha"] != cp_sha
        || head["tokenizer_sha"] != tok_sha
        || head["output_cap"] != 32
        || tail["event"] != "complete"
        || head["registered_training"] != source
        || tail["active"] != expected_rows
    {
        return Err("incomplete or wrong native scored file".into());
    }
    let mut cases = wanted(&surface, "surface")?;
    if !source.is_null() {
        cases.retain(|_, r| r["task"] == "actor" && r["load"] == 2);
    }
    let active = wanted(&active, "row")?;
    if cases.len() != expected_rows || active.keys().ne(cases.keys()) {
        return Err("missing DEV rows".into());
    }
    fs::create_dir(directory)?;
    let man = serde_json::to_vec(
        &json!({"schema":"uor-r4.butterfly-v4-chat/1","checkpoint_sha256":cp_sha,
        "tokenizer_sha256":tok_sha,"dialogue_protocol":2,"vocab_size":4096,"bos_id":0,"eos_id":1}),
    )?;
    let man_path = directory.join("manifest.json");
    fs::write(&man_path, &man)?;
    let man_sha = sha(&man);
    let mut log = fs::File::create_new(directory.join("parity.jsonl"))?;
    let mut mismatches = 0;
    for (i, (id, s)) in cases.iter().enumerate() {
        let a = &active[id];
        let turns = s["turns"].as_array().ok_or("missing turns")?;
        let msgs: Vec<_> = turns
            .iter()
            .map(|t| json!({"role":"user","content":t}))
            .collect();
        let messages = directory.join(format!("messages-{i}.json"));
        let trace = directory.join(format!("trace-{i}.json"));
        fs::write(&messages, serde_json::to_vec(&msgs)?)?;
        let output = Command::new(client)
            .arg("--butterfly-v4")
            .arg(&man_path)
            .arg(&man_sha)
            .arg(checkpoint)
            .arg(tokenizer)
            .arg(&messages)
            .arg("32")
            .arg("--trace")
            .arg(&trace)
            .output()?;
        let stderr = std::str::from_utf8(&output.stderr)?;
        let stop = stderr
            .lines()
            .find_map(|s| s.strip_prefix("stop="))
            .ok_or_else(|| format!("no stop {id}: {stderr}"))?;
        if !output.status.success() && stop != "invalid_bos" {
            return Err(format!("client error {id}: {stderr}").into());
        }
        let t: Value = serde_json::from_slice(&fs::read(&trace)?)?;
        let mut expected = a["ids"].as_array().ok_or("missing native IDs")?.clone();
        match a["stop"].as_str() {
            Some("eos") => expected.push(1.into()),
            Some("invalid_bos") => expected.push(0.into()),
            Some("cap") => {}
            _ => return Err("unknown stop".into()),
        }
        let clean = t["prefix"] == s["tokens"]
            && t["prefix_u16le_sha256"] == a["prefix_sha"]
            && t["emitted"] == json!(expected)
            && t["stop"] == stop
            && a["stop"] == stop
            && a["bytes_hex"] == hex(&output.stdout);
        mismatches += usize::from(!clean);
        let row = json!({"id":id,"matches":clean,"prefix_sha":t["prefix_u16le_sha256"],"stop":stop,
            "output_bytes_sha":sha(&output.stdout),"emitted_ids_sha":sha(&serde_json::to_vec(&t["emitted"])?),
            "trace_sha":sha(&fs::read(trace)?)});
        serde_json::to_writer(&mut log, &row)?;
        writeln!(log)?;
    }
    log.sync_all()?;
    let mut receipt = json!({"schema":"s23-ordinary-client-parity/v1","checkpoint_sha":cp_sha,"tokenizer_sha":tok_sha,
        "client_binary_sha":bin_sha,"manifest_sha":man_sha,"rows":cases.len(),"mismatches":mismatches,
        "parity_sha":sha(&fs::read(directory.join("parity.jsonl"))?)});
    if !source.is_null() {
        receipt["registered_training"] = source;
    }
    fs::write(
        directory.join("receipt.json"),
        serde_json::to_vec_pretty(&receipt)?,
    )?;
    println!("{receipt}");
    if mismatches > 0 {
        return Err("ordinary-client comparison differs".into());
    }
    Ok(())
}
