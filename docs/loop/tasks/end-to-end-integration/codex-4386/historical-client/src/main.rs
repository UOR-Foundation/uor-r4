#![forbid(unsafe_code)]

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    error::Error,
    fs::{self, DirBuilder, File},
    io::{BufWriter, Write},
    os::unix::fs::DirBuilderExt,
    path::Path,
    process::Command,
    time::Instant,
};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const ROWS: u64 = 222;
const CAP: usize = 32;
const TAPE: &str = "6ffd2228957ca42705c17fa995071a8360c5f265b719674f8d0c1990e984e4ee";
const MESSAGES: &str = "4f073db55a86ecf713a5156d3f8cb76b45f90fb10f92e31a243a07f6000333d7";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const CHECKPOINT: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";
const CUBIN: &str = "1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5";
const MANIFEST: &str = "6318212581f3fe18f187662088454b75d7b366f4fb43685b893a24408640baaa";
const FROZEN: &str = "4233d0dc6c558b035991b9ded72cc58e90a88d5cd100c127cfaf300df6adb65f";
const COUNTS: &str = "9168fae2471046b67925c92ca5a3884f9d4fa004be308de49d2c7fa5e5f41ee7";
const ARMS: [&str; 4] = ["frozen_v4", "frozen_v3", "unigram", "successor"];
const COQA: &str = "b0fdb2bc1bd38dd3ca2ce5fa2ac3e02c6288ac914f241ac409a655ffb6619fa6";

#[derive(Deserialize)]
struct Go {
    lab: String,
    unit: u64,
    decision: String,
    rows: u64,
    cap: usize,
    client_sha256: String,
    capture_sha256: String,
    grade_sha256: String,
    physical_rows_sha256: String,
    physical_complete_sha256: String,
    device_go_sha256: String,
    projection_sha256: String,
    gpu_uuid: String,
    blind_seed_sha256: String,
    frozen_sha256: String,
    counts_sha256: String,
}

#[derive(Deserialize)]
struct TapeRow {
    id: u64,
    prefix: Vec<u32>,
    expected: Vec<u32>,
}

#[derive(Deserialize)]
struct History {
    id: u64,
    messages: Vec<Message>,
}

#[derive(Deserialize, Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    InvalidBos,
    Cap,
}

#[derive(Deserialize)]
struct Output {
    emitted: Vec<u32>,
    stop: Stop,
}

#[derive(Deserialize)]
struct Sequence {
    prefix: Vec<u32>,
    prefix_u16le_sha256: String,
    checkpoint_sha256: String,
    tokenizer_sha256: String,
    max_tokens: usize,
    #[serde(flatten)]
    output: Output,
}

#[derive(Deserialize)]
struct PhysicalRow {
    id: u64,
    #[serde(flatten)]
    sequence: Sequence,
    cubin_sha256: String,
    tape_sha256: String,
    response_bytes: Vec<u8>,
    projection_sha256: String,
}

#[derive(Deserialize)]
struct Frozen {
    id: u64,
    native: Output,
}

#[derive(Deserialize)]
struct Counts {
    id: u64,
    unigram: Vec<u32>,
    successor: Vec<u32>,
}

fn check(condition: bool, reason: &str) -> Result<()> {
    if !condition {
        return Err(reason.into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn pinned(path: impl AsRef<Path>, sha: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path.as_ref())?;
    if digest(&bytes) != sha {
        return Err(format!("SHA-256 mismatch at {}", path.as_ref().display()).into());
    }
    Ok(bytes)
}

fn rows<T: DeserializeOwned>(bytes: &[u8], id: impl Fn(&T) -> u64) -> Result<BTreeMap<u64, T>> {
    let mut rows = BTreeMap::new();
    for line in bytes
        .strip_suffix(b"\n")
        .unwrap_or(bytes)
        .split(|&byte| byte == b'\n')
    {
        let row = serde_json::from_slice(line)?;
        check(rows.insert(id(&row), row).is_none(), "duplicate row ID")?;
    }
    Ok(rows)
}

fn prefix_digest(ids: &[u32]) -> Result<String> {
    let mut hash = Sha256::new();
    for &id in ids {
        hash.update(u16::try_from(id)?.to_le_bytes());
    }
    Ok(hex::encode(hash.finalize()))
}

fn check_sequence(trace: &Sequence, prefix: &[u32]) -> Result<()> {
    exact_sequence("prefix IDs", &trace.prefix, prefix)?;
    check(
        trace.prefix_u16le_sha256 == prefix_digest(prefix)?,
        "prefix SHA-256 mismatch",
    )?;
    check(
        trace.checkpoint_sha256 == CHECKPOINT,
        "checkpoint identity mismatch",
    )?;
    check(
        trace.tokenizer_sha256 == TOKENIZER,
        "tokenizer identity mismatch",
    )?;
    check(trace.max_tokens == CAP, "token cap mismatch")
}

fn exact_sequence<T: PartialEq>(field: &str, actual: &[T], expected: &[T]) -> Result<()> {
    for index in 0..actual.len().max(expected.len()) {
        if actual.get(index) != expected.get(index) {
            return Err(format!("{field}: first mismatch at index {index}").into());
        }
    }
    Ok(())
}

fn physical_bytes(path: &Path, go: &Go) -> Result<Vec<u8>> {
    const MEMBERS: [&str; 7] = [
        "GO.json",
        "device.csv",
        "cuda-environment.txt",
        "fixtures.json",
        "fixtures.stderr",
        "historical.rows.jsonl",
        "historical.stderr",
    ];
    check(
        path.file_name()
            .is_some_and(|name| name == "historical.rows.jsonl"),
        "wrong physical rows filename",
    )?;
    let parent = path.parent().ok_or("physical receipt directory missing")?;
    let complete = pinned(parent.join("COMPLETE"), &go.physical_complete_sha256)?;
    let manifest = fs::read(parent.join("members.sha256"))?;
    check(
        complete == format!("{}  members.sha256\n", digest(&manifest)).as_bytes(),
        "physical member manifest mismatch",
    )?;
    let mut members = BTreeMap::new();
    for line in std::str::from_utf8(&manifest)?.lines() {
        let (sha, name) = line
            .split_once("  ")
            .ok_or("invalid physical member manifest entry")?;
        check(MEMBERS.contains(&name), "unexpected physical member")?;
        let member = parent.join(name);
        check(
            member.symlink_metadata()?.is_file(),
            "physical member is not a regular file",
        )?;
        check(
            members.insert(name, pinned(member, sha)?).is_none(),
            "duplicate physical member",
        )?;
    }
    check(members.len() == MEMBERS.len(), "missing physical member")?;
    let device_go: Value = serde_json::from_slice(&members["GO.json"])?;
    check(
        digest(&members["GO.json"]) == go.device_go_sha256
            && device_go["lab"] == "codex"
            && device_go["unit"] == 4386
            && device_go["decision"] == "v4-historical-device"
            && device_go["gpu_uuid"] == go.gpu_uuid
            && device_go["projection_sha256"] == go.projection_sha256,
        "physical GO binding mismatch",
    )?;
    let device = std::str::from_utf8(&members["device.csv"])?;
    let fields: Vec<_> = device.trim_end().split(',').map(str::trim).collect();
    check(
        !device.trim_end().contains('\n')
            && fields.len() == 5
            && fields[0] == "NVIDIA GeForce RTX 4090"
            && fields[1] == go.gpu_uuid
            && fields[2] == "8.9",
        "physical GPU identity mismatch",
    )?;
    let environment = format!(
        "CUDA_VISIBLE_DEVICES={}\nCUDA_DISABLE_PTX_JIT=1\nCUDA_DISABLE_JIT=1\n",
        go.gpu_uuid
    );
    check(
        members["cuda-environment.txt"] == environment.as_bytes(),
        "physical CUDA environment mismatch",
    )?;
    let fixtures: Value = serde_json::from_slice(&members["fixtures.json"])?;
    check(
        fixtures["checkpoint_sha256"] == CHECKPOINT
            && fixtures["tokenizer_sha256"] == TOKENIZER
            && fixtures["cubin_sha256"] == CUBIN
            && fixtures["engineering_traces_sha256"]
                == "657ff50a3bd1a63e52070e3acbed7d6ef38bb4ed6c2d83fa3846f1e6390269cd"
            && fixtures["device_executions"] == 12
            && fixtures["state_boundaries_compared"] == 66
            && fixtures["batch_orders"] == json!([[0, 1, 2, 3], [3, 2, 1, 0], [0], [1], [2], [3]]),
        "physical fixture parity receipt mismatch",
    )?;
    let rows = members
        .remove("historical.rows.jsonl")
        .ok_or("missing physical rows")?;
    check(
        digest(&rows) == go.physical_rows_sha256,
        "physical rows release digest mismatch",
    )?;
    Ok(rows)
}

fn compare(
    client: &Sequence,
    physical: &PhysicalRow,
    prefix: &[u32],
    stdout: &[u8],
    exit: Option<i32>,
) -> Result<()> {
    check_sequence(client, prefix)?;
    check(
        exit == Some(i32::from(client.output.stop == Stop::InvalidBos)),
        "client exit status disagrees with its stop",
    )?;
    exact_sequence(
        "emitted IDs",
        &client.output.emitted,
        &physical.sequence.output.emitted,
    )?;
    check(
        client.output.stop == physical.sequence.output.stop,
        "stop mismatch",
    )?;
    exact_sequence("stdout bytes", stdout, &physical.response_bytes)
}

fn write_json_line(mut output: impl Write, value: &impl Serialize) -> Result<()> {
    serde_json::to_writer(&mut output, value)?;
    writeln!(output)?;
    Ok(())
}

fn blind_order(seed: &[u8; 32], id: u64) -> [usize; 4] {
    let mut order = [0, 1, 2, 3];
    order.sort_by_cached_key(|&arm| {
        let mut hash = Sha256::new();
        hash.update(b"codex-4386-blind/1");
        hash.update(seed);
        hash.update(id.to_le_bytes());
        hash.update([arm as u8]);
        <[u8; 32]>::from(hash.finalize())
    });
    order
}

fn blind_row(
    seed: &[u8; 32],
    id: u64,
    history: &History,
    answers: [&[u8]; 4],
) -> Result<(Value, Value)> {
    let order = blind_order(seed, id);
    let labels = ['A', 'B', 'C', 'D'];
    let replies = labels
        .into_iter()
        .zip(order)
        .map(|(slot, index)| (slot, String::from_utf8_lossy(answers[index])))
        .collect::<BTreeMap<_, _>>();
    let key = labels
        .into_iter()
        .zip(order)
        .map(|(slot, index)| (slot, ARMS[index]))
        .collect::<BTreeMap<_, _>>();
    Ok((
        json!({"id": id, "messages": history.messages, "replies": replies}),
        json!({"id": id, "arms": key}),
    ))
}

fn evaluation_form(ids: impl Iterator<Item = u64>) -> String {
    let mut csv = String::from("id,slot,accuracy,relevance,readability,notes\n");
    for id in ids {
        for slot in ['A', 'B', 'C', 'D'] {
            csv.push_str(&format!("{id},{slot},,,,\n"));
        }
    }
    csv
}

fn decode(tokenizer: &ByteBpeTokenizer, ids: &[u32]) -> Vec<u8> {
    let content = if matches!(ids.last(), Some(0 | 1)) {
        &ids[..ids.len() - 1]
    } else {
        ids
    };
    tokenizer.decode_bytes(content)
}

#[derive(Default)]
struct ArmDiagnostics {
    streams: BTreeMap<Vec<u32>, usize>,
    first_emitted: BTreeMap<u32, usize>,
    first_content: BTreeMap<u32, usize>,
    wrong_first_content: BTreeMap<u32, usize>,
    leading_whitespace: BTreeMap<u32, usize>,
    no_first_content: usize,
}

impl ArmDiagnostics {
    fn record(&mut self, tokenizer: &ByteBpeTokenizer, emitted: &[u32], expected: &[u32]) {
        *self.streams.entry(emitted.to_vec()).or_default() += 1;
        let first_content = |ids: &[u32]| {
            ids.iter().copied().take_while(|&id| id > 1).find(|&id| {
                tokenizer
                    .decode_bytes(&[id])
                    .iter()
                    .any(|byte| !byte.is_ascii_whitespace())
            })
        };
        let expected_first = first_content(expected);
        if let Some(&id) = emitted.first() {
            *self.first_emitted.entry(id).or_default() += 1;
            if id > 1
                && tokenizer
                    .decode_bytes(&[id])
                    .iter()
                    .all(u8::is_ascii_whitespace)
            {
                *self.leading_whitespace.entry(id).or_default() += 1;
            }
        }
        match first_content(emitted) {
            Some(id) => {
                *self.first_content.entry(id).or_default() += 1;
                if Some(id) != expected_first {
                    *self.wrong_first_content.entry(id).or_default() += 1;
                }
            }
            None => self.no_first_content += 1,
        }
    }

    fn summary(self) -> Value {
        let mut histogram = BTreeMap::<usize, usize>::new();
        for &count in self.streams.values() {
            *histogram.entry(count).or_default() += 1;
        }
        json!({
            "rows": self.streams.values().sum::<usize>(),
            "first_emitted_id_occurrences": self.first_emitted,
            "first_content_id_occurrences": self.first_content,
            "whitespace_only_first_emitted_id_occurrences": self.leading_whitespace,
            "distinct_streams_including_stop_ids": self.streams.len(),
            "streams_by_multiplicity": histogram,
            "wrong_first_content_id_occurrences": self.wrong_first_content,
            "no_first_content": self.no_first_content,
        })
    }
}

fn paired_grades(grade: &Value) -> Result<Value> {
    let mut endpoints = BTreeMap::from([
        ("exact_ids_eos", [0usize; 4]),
        ("exact_bytes_eos", [0; 4]),
        ("first_content_id", [0; 4]),
        ("first_word", [0; 4]),
    ]);
    let rows = grade["grades_by_id"]
        .as_object()
        .ok_or("missing paired grade rows")?;
    check(rows.len() == ROWS as usize, "missing paired grade IDs")?;
    for id in 1..=ROWS {
        let arms = &rows
            .get(&id.to_string())
            .ok_or("paired grade is missing an ID")?;
        for (endpoint, counts) in &mut endpoints {
            let v4 = arms[0][endpoint].as_bool().ok_or("missing V4 endpoint")?;
            let v3 = arms[1][endpoint].as_bool().ok_or("missing V3 endpoint")?;
            counts[2 * usize::from(v4) + usize::from(v3)] += 1;
        }
    }
    let tallies = endpoints
        .into_iter()
        .map(|(endpoint, [neither, losses, gains, both])| {
            (
                endpoint,
                json!({"both": both, "neither": neither, "v4_gain": gains, "v4_loss": losses}),
            )
        })
        .collect::<BTreeMap<_, _>>();
    Ok(json!({"rows": ROWS, "endpoints": tallies}))
}

fn run(args: &[String]) -> Result<()> {
    let [go_path, go_pin, client, grade, manifest, checkpoint, tokenizer_path, tape_path, messages_path, coqa_path, physical_path, physical_pin, frozen_path, frozen_pin, counts_path, counts_pin, seed_path, out] =
        args
    else {
        return Err("butterfly-historical-client GO GO_SHA256 CLIENT GRADER MANIFEST CHECKPOINT TOKENIZER TAPE MESSAGES COQA PHYSICAL_ROWS PHYSICAL_SHA256 FROZEN_ROWS FROZEN_SHA256 COUNT_ROWS COUNT_SHA256 PRIVATE_BLIND_SEED FRESH_OUT".into());
    };
    let go: Go = serde_json::from_slice(&pinned(go_path, go_pin)?)?;
    check(
        go.lab == "codex"
            && go.unit == 4386
            && go.decision == "v4-historical-222"
            && go.rows == ROWS
            && go.cap == CAP,
        "historical release mismatch",
    )?;
    check(
        go.physical_rows_sha256 == *physical_pin
            && go.frozen_sha256 == *frozen_pin
            && go.counts_sha256 == *counts_pin
            && frozen_pin == FROZEN
            && counts_pin == COUNTS,
        "release input digests differ",
    )?;
    pinned(std::env::current_exe()?, &go.capture_sha256)?;
    let seed: [u8; 32] = pinned(seed_path, &go.blind_seed_sha256)?
        .try_into()
        .map_err(|_| "blind seed must contain exactly 32 bytes")?;
    let client = fs::canonicalize(client)?;
    let grade = fs::canonicalize(grade)?;
    pinned(&client, &go.client_sha256)?;
    pinned(&grade, &go.grade_sha256)?;
    pinned(manifest, MANIFEST)?;
    pinned(checkpoint, CHECKPOINT)?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tokenizer_path, TOKENIZER)?)
            .ok_or("invalid tokenizer")?;
    pinned(coqa_path, COQA)?;
    let articles = rows(&pinned(tape_path, TAPE)?, |row: &TapeRow| row.id)?;
    let histories = rows(&pinned(messages_path, MESSAGES)?, |row: &History| row.id)?;
    let physical = rows(
        &physical_bytes(Path::new(physical_path), &go)?,
        |row: &PhysicalRow| row.id,
    )?;
    let frozen_bytes = pinned(frozen_path, frozen_pin)?;
    let count_bytes = pinned(counts_path, counts_pin)?;
    let frozen = rows(&frozen_bytes, |row: &Frozen| row.id)?;
    let counts = rows(&count_bytes, |row: &Counts| row.id)?;
    check(
        articles.keys().copied().eq(1..=ROWS)
            && histories.keys().eq(articles.keys())
            && physical.keys().eq(articles.keys())
            && frozen.keys().eq(articles.keys())
            && counts.keys().eq(articles.keys()),
        "historical row ID sets differ",
    )?;
    for (&id, article) in &articles {
        let device = &physical[&id];
        check_sequence(&device.sequence, &article.prefix)?;
        check(
            device.cubin_sha256 == CUBIN
                && device.tape_sha256 == TAPE
                && device.projection_sha256 == go.projection_sha256,
            "physical row identity mismatch",
        )?;
        let history = &histories[&id].messages;
        check(
            history.len() == 5
                && history
                    .iter()
                    .zip(["user", "assistant", "user", "assistant", "user"])
                    .all(|(message, role)| {
                        message.role == role && !message.content.trim().is_empty()
                    }),
            "invalid role history",
        )?;
    }
    let out = Path::new(out);
    DirBuilder::new().mode(0o700).create(out)?;
    let captures = out.join("v4.rows.jsonl");
    let mut writer = BufWriter::new(File::create(&captures)?);
    let mut ordinary_stdout = BTreeMap::new();

    for (&id, article) in &articles {
        let folder = out.join(format!("{id:03}"));
        fs::create_dir(&folder)?;
        let messages_file = folder.join("messages.json");
        let trace_file = folder.join("ordinary.json");
        write_json_line(File::create(&messages_file)?, &histories[&id].messages)?;
        let start = Instant::now();
        let output = Command::new(&client)
            .args([
                "--butterfly-v4",
                manifest,
                MANIFEST,
                checkpoint,
                tokenizer_path,
            ])
            .arg(messages_file)
            .arg(CAP.to_string())
            .arg("--trace")
            .arg(&trace_file)
            .output()?;
        let elapsed_ns = start.elapsed().as_nanos();
        write_json_line(File::create(folder.join("wall-ns.json"))?, &elapsed_ns)?;
        fs::write(folder.join("stdout.bytes"), &output.stdout)?;
        fs::write(folder.join("stderr.bytes"), &output.stderr)?;
        write_json_line(
            File::create(folder.join("exit.json"))?,
            &output.status.code(),
        )?;
        let bytes = fs::read(trace_file)?;
        let sequence = serde_json::from_slice(&bytes)?;
        compare(
            &sequence,
            &physical[&id],
            &article.prefix,
            &output.stdout,
            output.status.code(),
        )
        .map_err(|err| format!("row {id}: {err}"))?;
        let mut trace: serde_json::Map<String, Value> = serde_json::from_slice(&bytes)?;
        check(
            trace.get("manifest_sha256") == Some(&json!(MANIFEST)),
            "client manifest identity mismatch",
        )?;
        trace.insert("id".into(), json!(id));
        trace.insert("tape_sha256".into(), json!(TAPE));
        trace.insert("response_bytes".into(), json!(&output.stdout));
        write_json_line(&mut writer, &trace)?;
        ordinary_stdout.insert(id, output.stdout);
    }
    writer.flush()?;
    let report = Command::new(grade)
        .args([tokenizer_path, tape_path, messages_path, coqa_path])
        .arg(&captures)
        .args([frozen_path, counts_path])
        .output()?;
    fs::write(out.join("grade.stderr"), &report.stderr)?;
    check(
        report.status.success(),
        "historical grader refused captures",
    )?;
    let summary: Value = serde_json::from_slice(&report.stdout)?;
    let captured_sha = digest(&fs::read(&captures)?);
    check(
        summary["captures_sha256"]
            == json!({"frozen_v4": captured_sha, "frozen_v3": frozen_pin, "counts": counts_pin}),
        "grader used different capture bytes",
    )?;
    fs::write(out.join("historical-grade.json"), &report.stdout)?;
    let mut diagnostics = std::array::from_fn::<_, 4, _>(|_| ArmDiagnostics::default());
    for (&id, article) in &articles {
        let outputs = [
            &physical[&id].sequence.output.emitted,
            &frozen[&id].native.emitted,
            &counts[&id].unigram,
            &counts[&id].successor,
        ];
        for (arm, ids) in diagnostics.iter_mut().zip(outputs) {
            arm.record(&tokenizer, ids, &article.expected);
        }
    }
    let diagnostics: BTreeMap<_, _> = ARMS
        .into_iter()
        .zip(diagnostics.map(ArmDiagnostics::summary))
        .collect();
    let diagnostic_path = out.join("stream-diagnostics.json");
    write_json_line(
        File::create(&diagnostic_path)?,
        &json!({
            "arms": diagnostics,
            "v4_vs_v3_paired_reference": paired_grades(&summary)?,
        }),
    )?;

    let booklet = out.join("booklet");
    fs::create_dir(&booklet)?;
    let mut blind = BufWriter::new(File::create(booklet.join("blind.jsonl"))?);
    let mut key = BufWriter::new(File::create(out.join("blind-key.jsonl"))?);
    for (&id, history) in &histories {
        let (item, assignment) = blind_row(
            &seed,
            id,
            history,
            [
                &ordinary_stdout[&id],
                &decode(&tokenizer, &frozen[&id].native.emitted),
                &decode(&tokenizer, &counts[&id].unigram),
                &decode(&tokenizer, &counts[&id].successor),
            ],
        )?;
        write_json_line(&mut blind, &item)?;
        write_json_line(&mut key, &assignment)?;
    }
    fs::write(
        booklet.join("blank-evaluation.csv"),
        evaluation_form(histories.keys().copied()),
    )?;
    fs::write(booklet.join("RUBRIC.md"), include_str!("../RUBRIC.md"))?;
    blind.flush()?;
    key.flush()?;
    write_json_line(
        File::create(out.join("COMPLETE.json"))?,
        &json!({
            "rows": ROWS, "cap": CAP, "go_sha256": go_pin, "physical_rows_sha256": physical_pin,
        "physical_complete_sha256": go.physical_complete_sha256,
        "stream_diagnostics_sha256": digest(&fs::read(diagnostic_path)?),
        "form_sha256": digest(&fs::read(booklet.join("blank-evaluation.csv"))?),
        "rubric_sha256": digest(&fs::read(booklet.join("RUBRIC.md"))?),
            "client_rows_sha256": captured_sha, "historical_grade_sha256": digest(&report.stdout),
            "blind_sha256": digest(&fs::read(booklet.join("blind.jsonl"))?),
            "blind_key_sha256": digest(&fs::read(out.join("blind-key.jsonl"))?),
            "human_grading": "unmeasured"
        }),
    )
}

fn main() -> Result<()> {
    run(&std::env::args().skip(1).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace(emitted: &[u32], stop: Stop) -> Sequence {
        Sequence {
            prefix: vec![0, 11, 1, 42],
            prefix_u16le_sha256: prefix_digest(&[0, 11, 1, 42]).unwrap(),
            checkpoint_sha256: CHECKPOINT.into(),
            tokenizer_sha256: TOKENIZER.into(),
            max_tokens: CAP,
            output: Output {
                emitted: emitted.to_vec(),
                stop,
            },
        }
    }

    #[test]
    fn compares_cold_outputs_and_records_first_mismatch() {
        let physical = PhysicalRow {
            id: 1,
            sequence: trace(&[7, 0], Stop::InvalidBos),
            cubin_sha256: CUBIN.into(),
            tape_sha256: TAPE.into(),
            response_bytes: b" x\n".to_vec(),
            projection_sha256: "fixture".into(),
        };
        let ordinary = trace(&[7, 0], Stop::InvalidBos);
        let check = |client: &Sequence, prefix: &[u32], bytes: &[u8], status| {
            compare(client, &physical, prefix, bytes, status)
        };
        assert!(check(&ordinary, &ordinary.prefix, b" x\n", Some(1)).is_ok());
        assert!(check(&ordinary, &ordinary.prefix, b" x\n", Some(0)).is_err());
        assert!(check(&ordinary, &[0, 11, 1], b" x\n", Some(1))
            .unwrap_err()
            .to_string()
            .contains("prefix IDs: first mismatch at index 3"));
        assert!(check(&ordinary, &ordinary.prefix, b" x", Some(1))
            .unwrap_err()
            .to_string()
            .contains("stdout bytes: first mismatch at index 2"));
        assert!(check(
            &trace(&[7, 1], Stop::Eos),
            &ordinary.prefix,
            b" x\n",
            Some(0)
        )
        .unwrap_err()
        .to_string()
        .contains("emitted IDs: first mismatch at index 1"));
        assert!(check(
            &trace(&[7, 0], Stop::Eos),
            &ordinary.prefix,
            b" x\n",
            Some(0)
        )
        .unwrap_err()
        .to_string()
        .contains("stop mismatch"));
    }

    #[test]
    fn parses_physical_schema_and_refuses_duplicate_ids() {
        let row = json!({
            "id": 1, "prefix": [0, 11, 1, 42], "prefix_u16le_sha256": "fixture",
            "emitted": [7, 1], "stop": "eos", "max_tokens": 32, "checkpoint_sha256": CHECKPOINT,
            "tokenizer_sha256": TOKENIZER, "tape_sha256": TAPE, "cubin_sha256": CUBIN,
            "response_bytes": [32, 120, 10], "projection_sha256": "fixture"
        });
        let parse = |bytes: &[u8]| rows(bytes, |row: &PhysicalRow| row.id);
        assert_eq!(
            parse(format!("{row}\n").as_bytes()).unwrap()[&1].response_bytes,
            b" x\n"
        );
        assert!(parse(format!("{row}\n{row}\n").as_bytes()).is_err());
    }

    #[test]
    fn physical_receipt_binds_the_exact_rows() {
        let parent =
            std::env::temp_dir().join(format!("historical-client-receipt-{}", std::process::id()));
        fs::create_dir(&parent).unwrap();
        let path = parent.join("historical.rows.jsonl");
        let rows_bytes = b"{fixture}\n";
        let mut go = Go {
            lab: "codex".into(),
            unit: 4386,
            decision: "v4-historical-222".into(),
            rows: ROWS,
            cap: CAP,
            client_sha256: String::new(),
            capture_sha256: String::new(),
            grade_sha256: String::new(),
            physical_rows_sha256: digest(rows_bytes),
            physical_complete_sha256: String::new(),
            device_go_sha256: String::new(),
            projection_sha256: "fixture".into(),
            gpu_uuid: "GPU-00000000-1111-2222-3333-444444444444".into(),
            blind_seed_sha256: String::new(),
            frozen_sha256: String::new(),
            counts_sha256: String::new(),
        };
        let device_go = serde_json::to_vec(
            &json!({"lab": "codex", "unit": 4386, "decision": "v4-historical-device",
            "projection_sha256": go.projection_sha256, "gpu_uuid": go.gpu_uuid}),
        )
        .unwrap();
        go.device_go_sha256 = digest(&device_go);
        let fixture = serde_json::to_vec(&json!({
            "checkpoint_sha256": CHECKPOINT, "tokenizer_sha256": TOKENIZER, "cubin_sha256": CUBIN,
            "engineering_traces_sha256": "657ff50a3bd1a63e52070e3acbed7d6ef38bb4ed6c2d83fa3846f1e6390269cd",
            "device_executions": 12, "state_boundaries_compared": 66,
            "batch_orders": [[0,1,2,3],[3,2,1,0],[0],[1],[2],[3]],
        })).unwrap();
        let device = format!("NVIDIA GeForce RTX 4090, {}, 8.9, 0, 580.00\n", go.gpu_uuid);
        let cuda = format!(
            "CUDA_VISIBLE_DEVICES={}\nCUDA_DISABLE_PTX_JIT=1\nCUDA_DISABLE_JIT=1\n",
            go.gpu_uuid
        );
        let input = [
            ("GO.json", device_go.as_slice()),
            ("device.csv", device.as_bytes()),
            ("cuda-environment.txt", cuda.as_bytes()),
            ("fixtures.json", fixture.as_slice()),
            ("fixtures.stderr", b""),
            ("historical.rows.jsonl", rows_bytes),
            ("historical.stderr", b""),
        ];
        let mut manifest = String::new();
        for (name, bytes) in input {
            fs::write(parent.join(name), bytes).unwrap();
            manifest.push_str(&format!("{}  {name}\n", digest(bytes)));
        }
        fs::write(parent.join("members.sha256"), &manifest).unwrap();
        let complete = format!("{}  members.sha256\n", digest(manifest.as_bytes()));
        fs::write(parent.join("COMPLETE"), complete.as_bytes()).unwrap();
        go.physical_complete_sha256 = digest(complete.as_bytes());
        assert_eq!(physical_bytes(&path, &go).unwrap(), rows_bytes);
        let mut wrong_gpu = go.gpu_uuid.clone();
        wrong_gpu.push('0');
        std::mem::swap(&mut go.gpu_uuid, &mut wrong_gpu);
        assert!(physical_bytes(&path, &go).is_err());
        std::mem::swap(&mut go.gpu_uuid, &mut wrong_gpu);
        let mut wrong_projection = "other".to_owned();
        std::mem::swap(&mut go.projection_sha256, &mut wrong_projection);
        assert!(physical_bytes(&path, &go).is_err());
        std::mem::swap(&mut go.projection_sha256, &mut wrong_projection);
        fs::write(parent.join("fixtures.json"), b"altered").unwrap();
        assert!(physical_bytes(&path, &go).is_err());
        fs::write(parent.join("fixtures.json"), fixture).unwrap();
        fs::write(&path, b"modified\n").unwrap();
        assert!(physical_bytes(&path, &go).is_err());
        fs::remove_dir_all(&parent).unwrap();
    }

    #[test]
    fn paired_grade_keeps_both_gains_and_losses() {
        let verdict = |correct| {
            json!({"exact_ids_eos": correct, "exact_bytes_eos": correct,
                   "first_content_id": correct, "first_word": correct})
        };
        let grades = (1..=ROWS)
            .map(|id| {
                (
                    id.to_string(),
                    json!([verdict(id % 2 == 0), verdict(id % 3 == 0)]),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        let report = paired_grades(&json!({"grades_by_id": grades})).unwrap();
        assert_eq!(report["rows"], 222);
        assert_eq!(
            report["endpoints"]["exact_ids_eos"],
            json!({
                "both": 37, "neither": 74, "v4_gain": 74, "v4_loss": 37,
            })
        );
    }

    #[test]
    fn blind_slots_are_deterministic_and_keyed_privately() {
        let seed = [123; 32];
        let history = History {
            id: 17,
            messages: vec![Message {
                role: "user".into(),
                content: "A question".into(),
            }],
        };
        let answers = [b"model 0", b"model 1", b"model 2", b"model 3"];
        let answers = answers.map(|reply| reply.as_slice());
        let (item, key) = blind_row(&seed, history.id, &history, answers).unwrap();
        assert_eq!(
            blind_row(&seed, history.id, &history, answers).unwrap(),
            (item.clone(), key.clone())
        );
        assert_eq!(item.as_object().unwrap().len(), 3);
        let order = blind_order(&seed, history.id);
        let mut candidates = order;
        candidates.sort();
        assert_eq!(candidates, [0, 1, 2, 3]);
        assert!((1..=32).any(|id| blind_order(&seed, id) != order));
        for (index, slot) in ["A", "B", "C", "D"].into_iter().enumerate() {
            assert_eq!(item["replies"][slot], format!("model {}", order[index]));
            assert_eq!(
                key["arms"][slot],
                ["frozen_v4", "frozen_v3", "unigram", "successor"][order[index]]
            );
        }
        assert_eq!(evaluation_form([17].into_iter()).lines().count(), 5);
    }
}
