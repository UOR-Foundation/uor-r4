use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    env, fs,
    io::{BufRead, BufReader, Read},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ARMS: [&str; 2] = ["band0", "band1"];

#[derive(Deserialize)]
struct Projection {
    rows: Vec<Prompt>,
}

#[derive(Deserialize)]
struct Prompt {
    id: usize,
    messages: Vec<Message>,
}

#[derive(Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct Truth {
    projection_sha256: String,
    rows: Vec<Label>,
}

#[derive(Deserialize)]
struct Label {
    id: usize,
    domain: String,
    cohort: String,
    source_group: Option<String>,
    prefix_u16le_sha256: String,
}

#[derive(Deserialize)]
struct Capture {
    id: usize,
    prefix_u16le_sha256: String,
    response_bytes: Vec<u8>,
    stop: String,
    emitted: Vec<u16>,
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn read_tape(path: &Path) -> Result<(Vec<Capture>, String)> {
    let bytes = fs::read(path)?;
    let rows = BufReader::new(bytes.as_slice())
        .lines()
        .map(|line| -> Result<Capture> { Ok(serde_json::from_str(&line?)?) })
        .collect::<Result<_>>()?;
    Ok((rows, sha(&bytes)))
}

fn valid_stop(row: &Capture) -> bool {
    let content = match row.stop.as_str() {
        "cap" if row.emitted.len() == 32 => Some(row.emitted.as_slice()),
        "eos" if row.emitted.len() <= 32 => row.emitted.strip_suffix(&[1]),
        "invalid_bos" if row.emitted.len() <= 32 => row.emitted.strip_suffix(&[0]),
        _ => None,
    };
    content.is_some_and(|ids| {
        ids.iter().all(|&id| id > 1) && ids.is_empty() == row.response_bytes.is_empty()
    })
}

fn write(path: &Path, data: &Value) -> Result<()> {
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    serde_json::to_writer_pretty(file, data)?;
    Ok(())
}

fn summary(rows: &[&Capture]) -> Value {
    let lengths: Vec<_> = rows.iter().map(|row| row.response_bytes.len()).collect();
    let tokens: Vec<_> = rows
        .iter()
        .map(|row| row.emitted.len() - usize::from(row.stop != "cap"))
        .collect();
    let unique: BTreeSet<_> = rows
        .iter()
        .map(|row| row.response_bytes.as_slice())
        .collect();
    let histogram = |values: &[usize]| {
        let mut counts = std::collections::BTreeMap::new();
        for value in values {
            *counts.entry(*value).or_insert(0) += 1;
        }
        json!(counts)
    };
    json!({
        "rows": rows.len(),
        "unique_raw_replies_including_empty": unique.len(),
        "empty_raw_replies": lengths.iter().filter(|&&n| n == 0).count(),
        "blank_display_replies_including_empty": rows.iter().filter(|r| String::from_utf8_lossy(&r.response_bytes).trim().is_empty()).count(),
        "invalid_utf8_replies": rows.iter().filter(|r| std::str::from_utf8(&r.response_bytes).is_err()).count(),
        "natural_eos": rows.iter().filter(|r| r.stop == "eos").count(),
        "invalid_bos": rows.iter().filter(|r| r.stop == "invalid_bos").count(),
        "cap": rows.iter().filter(|r| r.stop == "cap").count(),
        "reply_bytes_histogram": histogram(&lengths),
        "content_tokens_histogram": histogram(&tokens),
    })
}

fn render(
    projection: &Projection,
    truth: &Truth,
    tapes: [&[Capture]; 2],
    seed: &[u8; 32],
) -> Result<(Value, Value, Value)> {
    if projection.rows.len() != 128
        || truth.rows.len() != 128
        || tapes.iter().any(|tape| tape.len() != 128)
    {
        return Err("incomplete primary roster".into());
    }
    let mut cases = Vec::new();
    let mut key = Vec::new();
    let mut selected = [Vec::new(), Vec::new()];
    let mut prompts = BTreeSet::new();
    let mut groups = BTreeSet::new();
    let mut identical_raw_pairs = 0;
    let mut identical_display_pairs = 0;
    for (id, (prompt, label)) in projection.rows.iter().zip(&truth.rows).enumerate() {
        if prompt.id != id
            || label.id != id
            || tapes.iter().any(|tape| {
                let row = &tape[id];
                row.id != id
                    || row.prefix_u16le_sha256 != label.prefix_u16le_sha256
                    || !valid_stop(row)
            })
        {
            return Err(format!("invalid capture lineage or stop at row {id}").into());
        }
        if label.domain != "d87" || label.cohort != "held" {
            continue;
        }
        let [message] = prompt.messages.as_slice() else {
            return Err("expected one user message".into());
        };
        let prompt_text = message.content.trim();
        if message.role != "user"
            || prompt_text.is_empty()
            || !prompts.insert(prompt_text)
            || !label
                .source_group
                .as_deref()
                .is_some_and(|group| !group.is_empty() && groups.insert(group))
        {
            return Err("invalid or duplicated held user prompt".into());
        }
        let case = cases.len() + 1;
        let replies = [&tapes[0][id], &tapes[1][id]];
        let displayed = replies.map(|row| String::from_utf8_lossy(&row.response_bytes));
        let identical_raw = replies[0].response_bytes == replies[1].response_bytes;
        let identical_display = displayed[0] == displayed[1];
        identical_raw_pairs += usize::from(identical_raw);
        identical_display_pairs += usize::from(identical_display);
        selected[0].push(replies[0]);
        selected[1].push(replies[1]);
        let mut hash = Sha256::new();
        hash.update(seed);
        hash.update((id as u64).to_le_bytes());
        let left = usize::from(hash.finalize()[0] & 1);
        let entries = [left, 1 - left]
            .into_iter()
            .zip(["A", "B"])
            .map(|(arm, label)| {
                key.push(json!({
                    "case": case, "source_row": id, "label": label, "checkpoint": ARMS[arm],
                    "raw_response_sha256": sha(&replies[arm].response_bytes)
                }));
                json!({
                    "label": label, "reply": displayed[arm], "addresses_request": null,
                    "factually_supported": null, "coherent_and_readable": null,
                    "complete": null, "notes": ""
                })
            })
            .collect::<Vec<_>>();
        cases.push(json!({
            "case": case, "prompt": message.content, "replies": entries,
            "identical_display_replies": identical_display
        }));
    }
    if cases.len() != 32 {
        return Err("incomplete held D87 roster".into());
    }
    Ok((
        json!({
            "instructions": "Read the user prompt and rate both replies independently on each criterion. Use 0 for fails, 1 for partial, 2 for meets, and null when you cannot judge. Leave a short reason. Assign equal ratings to identical replies and retain both labels. A blank reply is shown as captured. The replacement character may indicate invalid UTF-8 output.",
            "cases": cases
        }),
        json!(key),
        json!({
            "cohort": "D87 held development",
            "rows_per_arm": cases.len(),
            "identical_raw_pairs": identical_raw_pairs,
            "identical_display_pairs": identical_display_pairs,
            "human_ratings_status": "NOT_RUN",
            "band0": summary(&selected[0]),
            "band1": summary(&selected[1]),
        }),
    ))
}

fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(Into::into).collect();
    let [projection_path, truth_path, band0, band1, output] = args.as_slice() else {
        return Err(
            "usage: PROJECTION TRUTH BAND0_CAPTURE BAND1_CAPTURE NEW_PRIVATE_DIRECTORY".into(),
        );
    };
    let projection_bytes = fs::read(projection_path)?;
    let truth_bytes = fs::read(truth_path)?;
    let truth: Truth = serde_json::from_slice(&truth_bytes)?;
    if truth.projection_sha256 != sha(&projection_bytes) {
        return Err("projection hash mismatch".into());
    }
    let (band0, band0_sha) = read_tape(band0)?;
    let (band1, band1_sha) = read_tape(band1)?;
    let mut seed = [0; 32];
    fs::File::open("/dev/urandom")?.read_exact(&mut seed)?;
    let (ballot, key, mut metrics) = render(
        &serde_json::from_slice(&projection_bytes)?,
        &truth,
        [&band0, &band1],
        &seed,
    )?;
    metrics["inputs_sha256"] = json!({
        "projection": truth.projection_sha256, "truth": sha(&truth_bytes),
        "band0": band0_sha, "band1": band1_sha
    });
    fs::DirBuilder::new().mode(0o700).create(output)?;
    write(&output.join("ballot.json"), &ballot)?;
    write(&output.join("private-key.json"), &key)?;
    write(&output.join("metrics.json"), &metrics)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planted_tie_and_distinct_reply_preserve_blinding() {
        let projection = Projection {
            rows: (0..128)
                .map(|id| Prompt {
                    id,
                    messages: vec![Message {
                        role: "user".into(),
                        content: format!("Prompt {id}"),
                    }],
                })
                .collect(),
        };
        let truth = Truth {
            projection_sha256: String::new(),
            rows: (0..128)
                .map(|id| Label {
                    id,
                    domain: "d87".into(),
                    cohort: if id < 96 { "fit" } else { "held" }.into(),
                    source_group: Some(id.to_string()),
                    prefix_u16le_sha256: id.to_string(),
                })
                .collect(),
        };
        let tape = || {
            (0..128)
                .map(|id| Capture {
                    id,
                    prefix_u16le_sha256: id.to_string(),
                    response_bytes: b"same".to_vec(),
                    stop: "eos".into(),
                    emitted: vec![2, 1],
                })
                .collect::<Vec<_>>()
        };
        let band0 = tape();
        let mut band1 = tape();
        band1[96].response_bytes = "different 🦀".as_bytes().to_vec();
        band1[97].response_bytes.clear();
        band1[97].emitted = vec![1];
        let (ballot, key, metrics) = render(&projection, &truth, [&band0, &band1], &[4; 32])
            .expect("valid planted captures");
        let ballot_cases = ballot["cases"].as_array().expect("cases");
        assert_eq!(ballot_cases.len(), 32);
        assert_eq!(ballot_cases[0]["prompt"], "Prompt 96");
        assert_eq!(ballot_cases[0]["identical_display_replies"], false);
        assert_eq!(ballot_cases[2]["identical_display_replies"], true);
        assert_eq!(metrics["identical_raw_pairs"], 30);
        assert_eq!(metrics["band1"]["unique_raw_replies_including_empty"], 3);
        assert_eq!(metrics["band1"]["empty_raw_replies"], 1);
        assert_eq!(metrics["band1"]["natural_eos"], 32);
        assert_eq!(key.as_array().expect("key").len(), 64);
        assert_ne!(key[0]["checkpoint"], key[1]["checkpoint"]);
        for entry in key.as_array().expect("key") {
            let case = entry["case"].as_u64().expect("case") as usize;
            let row = entry["source_row"].as_u64().expect("source row") as usize;
            let arm = if entry["checkpoint"] == "band0" {
                &band0
            } else {
                &band1
            };
            let side = usize::from(entry["label"] == "B");
            let reply = &ballot_cases[case - 1]["replies"][side];
            assert_eq!(
                reply["reply"],
                String::from_utf8_lossy(&arm[row].response_bytes).as_ref()
            );
            assert!(reply["complete"].is_null());
            assert!(reply.get("checkpoint").is_none());
        }
        band1[96].emitted[1] = 0;
        assert!(render(&projection, &truth, [&band0, &band1], &[4; 32]).is_err());
        assert!(render(&projection, &truth, [&band0, &band1[..127]], &[4; 32]).is_err());
    }
}
