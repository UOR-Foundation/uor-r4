#![forbid(unsafe_code)]

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, path::Path, process::Command, time::Instant};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CAP: usize = 32;
const TABLE_BYTES: usize = 20_395_534;
const PROJECTION: &str = "4887b374e2cdf7105def8f816ee65b768b1515678a389dde4e25ae1c631de1e2";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TAPE: &str = "6ffd2228957ca42705c17fa995071a8360c5f265b719674f8d0c1990e984e4ee";
const MESSAGES: &str = "4f073db55a86ecf713a5156d3f8cb76b45f90fb10f92e31a243a07f6000333d7";
const MANIFEST: &str = "6318212581f3fe18f187662088454b75d7b366f4fb43685b893a24408640baaa";
const CHECKPOINT: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";
const V4: &str = "1a097df6d077d1f93aba07f7c7ab0abd8528fa61b902f1668f4899b87ddcfeed";
const V4_DEVICE: &str = "20c8d9cdaf79db1b8c29ff4b1090f152d25ef5ce1c18d9b00bb94af130d8966d";
const V4_GRADE: &str = "8b722a43dac2f7844e0d27a08dd262a98a9b3247b1a4fe7c63b9f2c6d0f136d6";
const ORDERS: &[usize] = &[0, 1, 2, 4, 8, 16, 24, 32, 64];
const EXPOSURE_COMPLETE: &str = "ad51b85af61f174e439addebf88d279db6dd4ff039ff66f984c4b24a5d1a5850";
const EXPOSURE_INVENTORY: &str = "6e3a84cd956c697089248d184e7ee3976e14dee8e57456858645751e02a18f71";

fn need(ok: bool, why: impl Into<String>) -> Result<()> {
    if !ok {
        return Err(why.into().into());
    }
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn pin(path: impl AsRef<Path>, digest: &str) -> Result<Vec<u8>> {
    let path = path.as_ref();
    let bytes = fs::read(path)?;
    need(
        sha(&bytes) == digest,
        format!("digest mismatch: {}", path.display()),
    )?;
    Ok(bytes)
}

fn field<'a>(record: &'a Value, key: &str) -> Result<&'a str> {
    record[key]
        .as_str()
        .ok_or_else(|| format!("missing {key}").into())
}

fn write(path: impl AsRef<Path>, value: &impl Serialize) -> Result<()> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    fs::write(path, bytes)?;
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prefix {
    id: usize,
    prefix: Vec<u16>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Projection {
    rows: Vec<Prefix>,
    tokenizer_sha256: String,
    tape_sha256: String,
    messages_sha256: String,
}

fn projection(path: &str) -> Result<Vec<Prefix>> {
    let input: Projection = serde_json::from_slice(&pin(path, PROJECTION)?)?;
    need(
        input.tokenizer_sha256 == TOKENIZER
            && input.tape_sha256 == TAPE
            && input.messages_sha256 == MESSAGES,
        "projection source mismatch",
    )?;
    need(
        input.rows.iter().map(|r| r.id).eq(1..=222),
        "projection IDs must be 1–222",
    )?;
    for row in &input.rows {
        need(
            row.prefix.first() == Some(&0)
                && row.prefix.iter().skip(1).all(|&id| (1..4096).contains(&id))
                && row.prefix.iter().filter(|&&id| id == 1).count() == 2,
            "invalid role prefix",
        )?;
    }
    Ok(input.rows)
}

fn prefix_sha(ids: &[u16]) -> String {
    sha(&ids
        .iter()
        .flat_map(|id| id.to_le_bytes())
        .collect::<Vec<_>>())
}

fn rows<T: DeserializeOwned>(
    bytes: &[u8],
    key: impl Fn(&T) -> usize,
) -> Result<BTreeMap<usize, T>> {
    let mut rows = BTreeMap::new();
    for line in std::str::from_utf8(bytes)?.lines() {
        let row = serde_json::from_str(line)?;
        need(rows.insert(key(&row), row).is_none(), "duplicate row")?;
    }
    need(rows.keys().copied().eq(1..=222), "row IDs must be 1–222")?;
    Ok(rows)
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    Miss,
    InvalidBos,
}

fn content(ids: &[u16], stop: Stop) -> Result<&[u16]> {
    let body = match stop {
        Stop::Eos if ids.last() == Some(&1) => &ids[..ids.len() - 1],
        Stop::InvalidBos if ids.last() == Some(&0) => &ids[..ids.len() - 1],
        Stop::Miss if ids.len() < CAP => ids,
        Stop::Cap if ids.len() == CAP => ids,
        _ => return Err("invalid terminal ID or length".into()),
    };
    need(
        ids.len() <= CAP && body.iter().all(|id| (2..4096).contains(id)),
        "invalid emitted IDs",
    )?;
    Ok(body)
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
struct CountTrace {
    emitted_ids: Vec<u16>,
    effective_orders: Vec<usize>,
    winner_counts: Vec<u64>,
    stop: Stop,
}

fn parse_trace(bytes: &[u8], prefix_len: usize) -> Result<CountTrace> {
    let mut trace = CountTrace {
        emitted_ids: vec![],
        effective_orders: vec![],
        winner_counts: vec![],
        stop: Stop::Miss,
    };
    let mut lines = std::str::from_utf8(bytes)?.lines().peekable();
    loop {
        let row = lines.next().ok_or("missing terminal row")?;
        match row.split('\t').collect::<Vec<_>>().as_slice() {
            ["stop", stop] if lines.peek().is_none() => {
                trace.stop = match *stop {
                    "eos" => Stop::Eos,
                    "cap" => Stop::Cap,
                    "miss" => Stop::Miss,
                    _ => return Err("unexpected count stop".into()),
                };
                content(&trace.emitted_ids, trace.stop)?;
                return Ok(trace);
            }
            [step, order, id, count] => {
                let index = trace.emitted_ids.len();
                let order = order.parse()?;
                let count = count.parse()?;
                need(
                    index < CAP
                        && step.parse::<usize>()? == index
                        && ORDERS.contains(&order)
                        && order <= prefix_len + index
                        && count > 0,
                    "invalid retained decision",
                )?;
                trace.emitted_ids.push(id.parse()?);
                trace.effective_orders.push(order);
                trace.winner_counts.push(count);
            }
            _ => return Err("bad count trace record".into()),
        }
    }
}

fn execute(command: &mut Command, out: &Path, accept: &[i32]) -> Result<(Vec<u8>, u128)> {
    let start = Instant::now();
    let output = command.output()?;
    let elapsed = start.elapsed().as_nanos();
    fs::write(out.with_extension("stdout"), &output.stdout)?;
    fs::write(out.with_extension("stderr"), &output.stderr)?;
    write(
        out.with_extension("process.json"),
        &json!({"exit":output.status.code(),"wall_ns":elapsed}),
    )?;
    need(
        output
            .status
            .code()
            .is_some_and(|code| accept.contains(&code)),
        format!("unsuccessful child: {}", out.display()),
    )?;
    Ok((output.stdout, elapsed))
}

fn read_count(binary: &str, table: &Path, r: &Prefix, out: &Path) -> Result<(Vec<u8>, u128)> {
    let prefix = r
        .prefix
        .iter()
        .map(u16::to_string)
        .collect::<Vec<_>>()
        .join(",");
    execute(
        Command::new(binary)
            .arg("read")
            .arg(table)
            .args(["32", "1", &prefix]),
        out,
        &[0],
    )
}

fn release(mode: &str, go: &str, digest: &str, fit: &str, sheet: &str) -> Result<Value> {
    let bytes = pin(go, digest)?;
    let record: Value = serde_json::from_slice(&bytes)?;
    need(
        record["schema"] == "uor-r4.4388-eval-go/1"
            && record["phase"] == mode
            && record["lab"] == "codex"
            && record["unit"] == 4388
            && record["rows"] == 222
            && record["cap"] == CAP
            && record["projection_sha256"] == PROJECTION,
        "wrong GO scope",
    )?;
    pin(fit, field(&record, "fit_sha256")?)?;
    pin(sheet, field(&record, "sheet_sha256")?)?;
    pin(std::env::current_exe()?, field(&record, "harness_sha256")?)?;
    Ok(record)
}

fn fit_members(bytes: &[u8], record: &Value) -> Result<()> {
    let mut members = BTreeMap::new();
    for line in std::str::from_utf8(bytes)?.lines() {
        let (digest, path) = line.split_once("  ./").ok_or("unrecognized fit member")?;
        need(
            digest.len() == 64
                && digest
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                && !path.is_empty()
                && !path.contains('/')
                && members.insert(path, digest).is_none(),
            "invalid or duplicate fit member",
        )?;
    }
    for (name, digest) in [
        ("table.bin", field(record, "table_sha256")?),
        ("manifest.json", field(record, "manifest_sha256")?),
        ("tokenizer.json", TOKENIZER),
        ("COMPLETE.json", EXPOSURE_COMPLETE),
        ("shards.tsv", EXPOSURE_INVENTORY),
    ] {
        need(
            members.get(name) == Some(&digest),
            format!("sealed fit member mismatch: {name}"),
        )?;
    }
    for name in [
        "GO",
        "identity",
        "finite.sha256",
        "pack.audit",
        "global.mass",
        "assets.txt",
        "s1.cold",
        "s1.cuda",
        "s2.cold",
        "s2.cuda",
        "s3.cold",
        "s3.cuda",
    ] {
        need(
            members.contains_key(name),
            format!("sealed fit member absent: {name}"),
        )?;
    }
    for (cold, cuda) in [
        ("s1.cold", "s1.cuda"),
        ("s2.cold", "s2.cuda"),
        ("s3.cold", "s3.cuda"),
    ] {
        need(
            members[cold] == members[cuda],
            format!("sealed fit {cold}/{cuda} parity failed"),
        )?;
    }
    Ok(())
}

fn sealed_fit(seal: &str, ledger: &str, record: &Value) -> Result<()> {
    let expected = field(record, "fit_seal")?;
    need(
        fs::read(seal)? == format!("{expected}\n").as_bytes(),
        "published fit seal mismatch",
    )?;
    fit_members(&pin(ledger, expected)?, record)
}

fn fitted_table(path: impl AsRef<Path>, record: &Value) -> Result<usize> {
    let bytes = pin(path, field(record, "table_sha256")?)?;
    need(
        bytes.len() == TABLE_BYTES && bytes.starts_with(b"UORESC01"),
        "fitted table format or exact byte budget mismatch",
    )?;
    Ok(bytes.len())
}

fn device(args: &[String]) -> Result<()> {
    let [go, go_sha, fit, sheet, seal, ledger, reader, table, project, out] = args else {
        return Err(
            "device GO GO_SHA FIT SHEET FIT_SEAL FIT_MEMBERS REPLAY TABLE PROJECTION NEW_OUTPUT"
                .into(),
        );
    };
    let record = release("device", go, go_sha, fit, sheet)?;
    sealed_fit(seal, ledger, &record)?;
    let expected_gpu = field(&record, "gpu_uuid")?;
    need(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1")
            && std::env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok(expected_gpu),
        "required CUDA environment absent",
    )?;
    let query = Command::new("nvidia-smi")
        .args([
            "--id",
            expected_gpu,
            "--query-gpu=uuid,compute_cap,driver_version",
            "--format=csv,noheader",
        ])
        .output()?;
    let csv = std::str::from_utf8(&query.stdout)?;
    let mut fields = csv.trim().split(',').map(str::trim);
    need(
        query.status.success()
            && fields.next() == Some(expected_gpu)
            && fields.next() == Some("8.9")
            && fields.next().is_some_and(|driver| !driver.is_empty())
            && fields.next().is_none(),
        "physical GPU identity mismatch",
    )?;
    pin(reader, field(&record, "replay_sha256")?)?;
    fitted_table(table, &record)?;
    let prompts = projection(project)?;
    let out = Path::new(out);
    fs::create_dir(out)?;
    fs::write(out.join("device.csv"), &query.stdout)?;
    let mut captures = Vec::new();
    for row in &prompts {
        let (bytes, _) = read_count(
            reader,
            Path::new(table),
            row,
            &out.join(format!("{:03}-physical", row.id)),
        )?;
        parse_trace(&bytes, row.prefix.len())?;
        captures.push(json!({"id":row.id,"prefix_sha256":prefix_sha(&row.prefix),"trace_tsv":std::str::from_utf8(&bytes)?}));
    }
    write(out.join("rows.json"), &captures)?;
    write(
        out.join("COMPLETE.json"),
        &json!({"schema":"uor-r4.4388-device/1","go_sha256":go_sha,"rows_sha256":sha(&fs::read(out.join("rows.json"))?),"projection_sha256":PROJECTION,"table_sha256":record["table_sha256"],"fit_seal":record["fit_seal"],"device_csv_sha256":sha(&query.stdout),"gpu_uuid":expected_gpu,"cuda_disable_ptx_jit":true}),
    )?;
    Ok(())
}

#[derive(Deserialize)]
struct TapeRow {
    id: usize,
    prefix: Vec<u16>,
    expected: Vec<u16>,
}

#[derive(Deserialize, Serialize)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct History {
    id: usize,
    messages: Vec<Turn>,
}

#[derive(Deserialize)]
struct V4Trace {
    prefix: Vec<u16>,
    prefix_u16le_sha256: String,
    checkpoint_sha256: String,
    tokenizer_sha256: String,
    max_tokens: usize,
    emitted: Vec<u16>,
    stop: Stop,
}

#[derive(Deserialize)]
struct ReleasedV4 {
    id: usize,
    response_bytes: Vec<u8>,
    #[serde(flatten)]
    trace: V4Trace,
}

#[derive(Deserialize)]
struct Physical {
    id: usize,
    prefix_sha256: String,
    trace_tsv: String,
}

#[derive(Deserialize)]
struct ClientCount {
    prefix_sha256: String,
    prefix_tokens: usize,
    binding_ns: u128,
    prefill_ns: u128,
    decode_ns: u128,
    #[serde(flatten)]
    trace: CountTrace,
}

fn decode(tok: &ByteBpeTokenizer, ids: &[u16]) -> Vec<u8> {
    tok.decode_bytes(&ids.iter().copied().map(u32::from).collect::<Vec<_>>())
}

fn first_content(tok: &ByteBpeTokenizer, ids: &[u16]) -> Option<u16> {
    ids.iter().copied().find(|&id| {
        decode(tok, &[id])
            .iter()
            .any(|byte| !byte.is_ascii_whitespace())
    })
}

fn word(bytes: &[u8]) -> Option<&[u8]> {
    bytes
        .split(|byte| byte.is_ascii_whitespace())
        .find(|word| !word.is_empty())
}

fn complete_word(bytes: &[u8], stop: Stop) -> Option<&[u8]> {
    // On a non-EOS stop, the final whitespace segment has no observed word boundary.
    let bounded = if stop == Stop::Eos {
        bytes
    } else {
        let end = bytes.iter().rposition(u8::is_ascii_whitespace)?;
        &bytes[..end]
    };
    word(bounded)
}

fn first_wrong(ids: &[u16], expected: &[u16]) -> Option<usize> {
    ids.iter()
        .zip(expected)
        .position(|(a, b)| a != b)
        .or_else(|| (ids.len() != expected.len()).then_some(ids.len().min(expected.len())))
}

fn grade(
    tok: &ByteBpeTokenizer,
    ids: &[u16],
    stop: Stop,
    expected: &[u16],
    stdout: &[u8],
) -> Result<Value> {
    let body = content(ids, stop)?;
    let gold = expected.strip_suffix(&[1]).ok_or("reference missing EOS")?;
    need(
        !gold.is_empty() && gold.iter().all(|id| (2..4096).contains(id)),
        "invalid reference",
    )?;
    need(
        decode(tok, body) == stdout,
        "rendered bytes differ from emitted IDs",
    )?;
    let expected_bytes = decode(tok, gold);
    let first_gold = first_content(tok, gold);
    let wrong = first_wrong(ids, expected);
    Ok(json!({
        "first_emitted_id": ids.first().is_some() && ids.first() == expected.first(),
        "first_content_id": first_gold.is_some() && first_gold == first_content(tok,body),
        "first_word": word(&expected_bytes).is_some() && word(&expected_bytes) == word(stdout),
        "first_complete_word": word(&expected_bytes).is_some() && word(&expected_bytes) == complete_word(stdout, stop),
        "first_wrong": wrong,
        "expected_at_first_wrong": wrong.and_then(|i| expected.get(i)),
        "emitted_at_first_wrong": wrong.and_then(|i| ids.get(i)),
        "exact_ids_eos": stop == Stop::Eos && ids == expected,
        "exact_bytes_eos": stop == Stop::Eos && stdout == expected_bytes,
        "stop": stop
    }))
}

fn same_prefix(trace: &V4Trace, prompt: &Prefix) -> bool {
    trace.prefix == prompt.prefix
        && trace.prefix_u16le_sha256 == prefix_sha(&prompt.prefix)
        && trace.checkpoint_sha256 == CHECKPOINT
        && trace.tokenizer_sha256 == TOKENIZER
        && trace.max_tokens == CAP
}

fn same_count(ordinary: &ClientCount, physical: &CountTrace, prompt: &Prefix) -> bool {
    ordinary.prefix_sha256 == prefix_sha(&prompt.prefix)
        && ordinary.prefix_tokens == prompt.prefix.len()
        && ordinary.trace == *physical
}

fn capture_release(history: &Path, out: &Path) -> Result<Vec<u8>> {
    let source = history.join("custody");
    let prior = history.join("client-out-01");
    let grading = history.join("client-inputs/butterfly-historical-grade");
    let frozen = source.join("frozen.rows.jsonl");
    let counts = source.join("counts.rows.jsonl");
    let released = prior.join("v4.rows.jsonl");
    pin(
        grading.as_path(),
        "18fc9c6f2a8d9f5371db41932818f02aad60ddd43bd24b48f4ed5724afe5d504",
    )?;
    pin(
        &frozen,
        "4233d0dc6c558b035991b9ded72cc58e90a88d5cd100c127cfaf300df6adb65f",
    )?;
    pin(
        &counts,
        "9168fae2471046b67925c92ca5a3884f9d4fa004be308de49d2c7fa5e5f41ee7",
    )?;
    let released = pin(&released, V4)?;
    let (report, _) = execute(
        Command::new(grading).args([
            source.join("tokenizer.json"),
            source.join("held.jsonl"),
            source.join("held-messages.jsonl"),
            source.join("coqa-train-v1.0.json"),
            prior.join("v4.rows.jsonl"),
            frozen,
            counts,
        ]),
        &out.join("source-grade"),
        &[0],
    )?;
    need(
        sha(&report) == V4_GRADE,
        "4386 original source regrade differs from the released grade",
    )?;
    Ok(released)
}

const METRICS: &[&str] = &[
    "first_emitted_id",
    "first_content_id",
    "first_word",
    "first_complete_word",
    "exact_ids_eos",
    "exact_bytes_eos",
    "eos",
    "cap",
    "miss",
    "invalid_bos",
];

fn metric(grade: &Value, key: &str) -> bool {
    grade[key].as_bool().unwrap_or(grade["stop"] == key)
}

fn time_distribution(mut ns: Vec<u64>) -> Value {
    ns.sort_unstable();
    json!({"n":ns.len(),"sum":ns.iter().map(|&ns|u128::from(ns)).sum::<u128>(),
           "min":ns.first(),"median_upper":ns.get(ns.len()/2),"max":ns.last()})
}

fn summarize(pairs: &[Value]) -> Value {
    let mut counts = BTreeMap::new();
    let mut offsets = [BTreeMap::<usize, usize>::new(), BTreeMap::new()];
    for &metric_name in METRICS {
        let mut joint = [0; 4];
        for row in pairs {
            let v4 = metric(&row["v4"], metric_name);
            let count = metric(&row["count"], metric_name);
            joint[2 * usize::from(v4) + usize::from(count)] += 1;
        }
        let [neither, count_only, v4_only, both] = joint;
        counts.insert(metric_name,json!({"v4":v4_only+both,"count":count_only+both,"count_only":count_only,"v4_only":v4_only,"both":both,"neither":neither}));
    }
    let mut timing = [Vec::new(), Vec::new()];
    for row in pairs {
        for ((by_offset, times), arm) in offsets.iter_mut().zip(&mut timing).zip(["v4", "count"]) {
            if let Some(offset) = row[arm]["first_wrong"].as_u64() {
                *by_offset.entry(offset as usize).or_default() += 1;
            }
            if let Some(ns) = row[arm]["wall_ns"].as_u64() {
                times.push(ns);
            }
        }
    }
    let [v4_offsets, count_offsets] = offsets;
    let timing = timing.map(time_distribution);
    let phases = ["binding_ns", "prefill_ns", "decode_ns"]
        .map(|phase| {
            (
                phase,
                time_distribution(
                    pairs
                        .iter()
                        .filter_map(|row| row["count"]["timing"][phase].as_u64())
                        .collect(),
                ),
            )
        })
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    json!({"rows":pairs.len(),"paired":counts,"first_wrong_histogram":{"v4":v4_offsets,"count":count_offsets},
           "cold_launch_to_exit_ns":{"v4":timing[0],"count":timing[1]},"count_phase_ns":phases})
}

fn compare_scores(args: &[String]) -> Result<()> {
    let [go, go_sha, fit, sheet, seal, ledger, history, device_dir, deployed, ordinary, numeric, out] =
        args
    else {
        return Err("score GO GO_SHA FIT SHEET FIT_SEAL FIT_MEMBERS WICK_4386_ROOT DEVICE_OUTPUT DEPLOYED ORDINARY_COUNT NUMERIC_COUNT NEW_OUTPUT".into());
    };
    need(
        Command::new("hostname").arg("-s").output()?.stdout == b"wick\n",
        "score custody requires Wick",
    )?;
    let record = release("wick-score", go, go_sha, fit, sheet)?;
    sealed_fit(seal, ledger, &record)?;
    let history = Path::new(history);
    let source = history.join("custody");
    let deployed = Path::new(deployed);
    let device_dir = Path::new(device_dir);
    let device_receipt: Value = serde_json::from_slice(&pin(
        device_dir.join("COMPLETE.json"),
        field(&record, "device_complete_sha256")?,
    )?)?;
    need(
        device_receipt["schema"] == "uor-r4.4388-device/1"
            && device_receipt["projection_sha256"] == PROJECTION
            && device_receipt["go_sha256"] == record["device_go_sha256"]
            && device_receipt["table_sha256"] == record["table_sha256"]
            && device_receipt["fit_seal"] == record["fit_seal"]
            && device_receipt["gpu_uuid"] == record["gpu_uuid"]
            && device_receipt["cuda_disable_ptx_jit"] == true,
        "device receipt binding mismatch",
    )?;
    pin(
        device_dir.join("device.csv"),
        field(&device_receipt, "device_csv_sha256")?,
    )?;
    let device: Vec<Physical> = serde_json::from_slice(&pin(
        device_dir.join("rows.json"),
        field(&device_receipt, "rows_sha256")?,
    )?)?;
    need(
        device.iter().map(|row| row.id).eq(1..=222),
        "device IDs must be 1–222",
    )?;
    let v4_cli = history.join("client-inputs/uor-chat");
    let manifest = history.join("client-inputs/chat-manifest.json");
    let checkpoint = history.join("client-inputs/checkpoint.uorbfy04");
    let tok_path = source.join("tokenizer.json");
    pin(
        &v4_cli,
        "bb3839f32347277a5ce7b19ad015421b94146f4fd531217a84be473b65997241",
    )?;
    pin(&manifest, MANIFEST)?;
    pin(&checkpoint, CHECKPOINT)?;
    pin(ordinary, field(&record, "ordinary_sha256")?)?;
    pin(numeric, field(&record, "numeric_sha256")?)?;
    let manifest_pin = field(&record, "manifest_sha256")?;
    let table = deployed.join("table.bin");
    let count_bytes = fitted_table(&table, &record)?
        + pin(deployed.join("manifest.json"), manifest_pin)?.len()
        + pin(deployed.join("tokenizer.json"), TOKENIZER)?.len();
    need(count_bytes == 20_661_285, "wrong deployed byte budget")?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pin(&tok_path, TOKENIZER)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tok)?;
    let encoder = protocol.bind(&tok)?;
    let prompts = projection(
        history
            .join("projected/projection.json")
            .to_str()
            .ok_or("non UTF-8 projection path")?,
    )?;
    let articles = rows(&pin(source.join("held.jsonl"), TAPE)?, |row: &TapeRow| {
        row.id
    })?;
    let histories = rows(
        &pin(source.join("held-messages.jsonl"), MESSAGES)?,
        |row: &History| row.id,
    )?;
    let v4_physical = rows(
        &pin(
            history.join("retained-rental.B6TPVMAy/device/measured/historical.rows.jsonl"),
            V4_DEVICE,
        )?,
        |row: &ReleasedV4| row.id,
    )?;
    let out = Path::new(out);
    fs::create_dir(out)?;
    let released = rows(&capture_release(history, out)?, |row: &ReleasedV4| row.id)?;
    let released_grade: Value = serde_json::from_slice(&pin(
        history.join("client-out-01/historical-grade.json"),
        V4_GRADE,
    )?)?;
    let mut pairs = Vec::new();
    for (prompt, physical) in prompts.iter().zip(&device) {
        let id = prompt.id;
        let row = &articles[&id];
        let turns = &histories[&id].messages;
        let messages = turns
            .iter()
            .map(|turn| Message {
                role: &turn.role,
                content: &turn.content,
            })
            .collect::<Vec<_>>();
        let encoded = encoder.encode_assistant_prefix(&messages);
        need(
            encoded.emitted_turns == 5
                && encoded.special_token_occurrences == 0
                && encoded
                    .tokens
                    .iter()
                    .copied()
                    .eq(prompt.prefix.iter().copied().map(u32::from))
                && row.prefix == prompt.prefix
                && physical.prefix_sha256 == prefix_sha(&prompt.prefix),
            format!("row {id}: role prefix changed"),
        )?;
        let raw = physical.trace_tsv.as_bytes();
        let physical = parse_trace(raw, prompt.prefix.len())?;
        let prior = &released[&id];
        let v4_gpu = &v4_physical[&id];
        need(
            same_prefix(&prior.trace, prompt)
                && same_prefix(&v4_gpu.trace, prompt)
                && prior.trace.emitted == v4_gpu.trace.emitted
                && prior.trace.stop == v4_gpu.trace.stop
                && prior.response_bytes == v4_gpu.response_bytes,
            format!("row {id}: released V4 parity failed"),
        )?;
        let dir = out.join(format!("{id:03}"));
        fs::create_dir(&dir)?;
        let message_path = dir.join("messages.json");
        let count_trace = dir.join("count-trace.json");
        let v4_trace = dir.join("v4-trace.json");
        write(&message_path, turns)?;
        let (numeric_raw, _) = read_count(numeric, &table, prompt, &dir.join("numeric"))?;
        need(
            numeric_raw == raw,
            format!("row {id}: physical and numeric count traces differ"),
        )?;
        let (v4_bytes, v4_wall) = execute(
            Command::new(&v4_cli)
                .arg("--butterfly-v4")
                .arg(&manifest)
                .arg(MANIFEST)
                .arg(&checkpoint)
                .arg(&tok_path)
                .arg(&message_path)
                .args(["32", "--trace"])
                .arg(&v4_trace),
            &dir.join("v4"),
            &[i32::from(prior.trace.stop == Stop::InvalidBos)],
        )?;
        let v4: V4Trace = serde_json::from_slice(&fs::read(v4_trace)?)?;
        need(
            same_prefix(&v4, prompt)
                && v4.emitted == prior.trace.emitted
                && v4.stop == prior.trace.stop
                && v4_bytes == prior.response_bytes,
            format!("row {id}: ordinary V4 parity failed"),
        )?;
        let (count_bytes, count_wall) = execute(
            Command::new(ordinary)
                .arg("--exact-suffix")
                .arg(deployed)
                .arg("--messages")
                .arg(&message_path)
                .args([
                    "--manifest-sha256",
                    manifest_pin,
                    "--max-tokens",
                    "32",
                    "--trace-file",
                ])
                .arg(&count_trace),
            &dir.join("count"),
            &[0],
        )?;
        let count: ClientCount = serde_json::from_slice(&fs::read(count_trace)?)?;
        need(
            same_count(&count, &physical, prompt),
            format!("row {id}: ordinary count parity failed"),
        )?;
        need(
            [count.binding_ns, count.prefill_ns, count.decode_ns]
                .into_iter()
                .all(|ns| ns <= count_wall),
            "invalid count timing",
        )?;
        let mut v4_grade = grade(&tok, &v4.emitted, v4.stop, &row.expected, &v4_bytes)
            .map_err(|e| format!("row {id}, V4: {e}"))?;
        let previous = &released_grade["grades_by_id"][id.to_string()][0];
        for (field, value) in v4_grade
            .as_object()
            .ok_or("grade object missing")?
            .iter()
            .filter(|(field, _)| *field != "first_complete_word")
        {
            need(
                previous[field] == *value,
                format!("row {id}: released V4 {field} differs"),
            )?;
        }
        v4_grade["wall_ns"] = json!(v4_wall);
        let mut count_grade = grade(
            &tok,
            &physical.emitted_ids,
            physical.stop,
            &row.expected,
            &count_bytes,
        )
        .map_err(|e| format!("row {id}, count: {e}"))?;
        count_grade["wall_ns"] = json!(count_wall);
        count_grade["timing"] = json!({"binding_ns":count.binding_ns,"prefill_ns":count.prefill_ns,"decode_ns":count.decode_ns});
        pairs.push(json!({"id":id,"prefix_sha256":prefix_sha(&prompt.prefix),"v4":v4_grade,"count":count_grade}));
    }
    write(out.join("pairs.json"), &pairs)?;
    write(out.join("summary.json"), &summarize(&pairs))?;
    write(
        out.join("COMPLETE.json"),
        &json!({"schema":"uor-r4.4388-wick-score/1","go_sha256":go_sha,"fit_seal":record["fit_seal"],"device_complete_sha256":record["device_complete_sha256"],
        "pairs_sha256":sha(&fs::read(out.join("pairs.json"))?),"summary_sha256":sha(&fs::read(out.join("summary.json"))?)}),
    )
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.split_first().map(|(mode, args)| (mode.as_str(), args)) {
        Some(("device", args)) => device(args),
        Some(("score", args)) => compare_scores(args),
        _ => Err("expected device or score mode".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trace_requires_ordered_bounded_steps_and_explicit_stop() -> Result<()> {
        let trace = parse_trace(b"0\t4\t19\t3\n1\t4\t1\t2\nstop\teos\n", 4)?;
        assert_eq!(trace.emitted_ids, [19, 1]);
        assert_eq!(trace.effective_orders, [4, 4]);
        assert_eq!(trace.winner_counts, [3, 2]);
        assert_eq!(trace.stop, Stop::Eos);
        assert_eq!(parse_trace(b"stop\tmiss\n", 4)?.stop, Stop::Miss);
        for bad in [
            b"0\t4\t19\t0\nstop\tmiss\n".as_slice(),
            b"1\t4\t19\t1\nstop\tmiss\n",
            b"0\t8\t19\t1\nstop\tmiss\n",
            b"0\t4\t1\t1\nstop\tmiss\n",
            b"0\t4\t19\t1\nstop\tcap\n",
            b"stop\tmiss\nextra\n",
        ] {
            assert!(parse_trace(bad, 4).is_err());
        }
        Ok(())
    }

    #[test]
    fn first_wrong_includes_early_eos_miss_and_overrun() {
        assert_eq!(first_wrong(&[7, 1], &[7, 8, 1]), Some(1));
        assert_eq!(first_wrong(&[7], &[7, 1]), Some(1));
        assert_eq!(first_wrong(&[7, 8, 1], &[7, 1]), Some(1));
        assert_eq!(first_wrong(&[7, 1], &[7, 1]), None);
        assert_eq!(word(b" \tYorkshire\n"), Some(b"Yorkshire".as_slice()));
        assert_ne!(word(b"York"), word(b"Yorkshire"));
    }

    #[test]
    fn retains_disjoint_paired_changes() {
        let row =
            |v4, count| json!({"v4":{"first_emitted_id":v4},"count":{"first_emitted_id":count}});
        let report = summarize(&[
            row(true, false),
            row(false, true),
            row(false, true),
            row(true, true),
            row(false, false),
        ]);
        assert_eq!(
            report["paired"]["first_emitted_id"],
            json!({"v4":2,"count":3,"count_only":2,"v4_only":1,"both":1,"neither":1})
        );
    }

    #[test]
    fn complete_word_requires_delimiter_or_natural_eos() {
        for stop in [Stop::Cap, Stop::Miss, Stop::InvalidBos] {
            assert_eq!(word(b"  York"), Some(b"York".as_slice()));
            assert_eq!(complete_word(b"  York", stop), None);
            assert_eq!(
                complete_word(b"  York next", stop),
                Some(b"York".as_slice())
            );
        }
        assert_eq!(
            complete_word(b"  York", Stop::Eos),
            Some(b"York".as_slice())
        );
        assert_eq!(complete_word(b"   ", Stop::Eos), None);
    }

    #[test]
    fn count_timing_records_denominator_and_distribution() {
        let row = |ns| json!({"count":{"timing":{"binding_ns":ns,"prefill_ns":ns,"decode_ns":ns}}});
        let result = summarize(&[row(5), row(2), row(3)]);
        for phase in ["binding_ns", "prefill_ns", "decode_ns"] {
            assert_eq!(
                result["count_phase_ns"][phase],
                json!({"n":3,"sum":10,"min":2,"median_upper":3,"max":5})
            );
        }
    }

    #[test]
    fn fit_receipt_binds_deployment_and_exposure() -> Result<()> {
        let table = sha(b"fitted table");
        let manifest = sha(b"manifest");
        let record = json!({"table_sha256":table,"manifest_sha256":manifest});
        let mut ledger = String::new();
        for (name, digest) in [
            ("table.bin", table.as_str()),
            ("manifest.json", manifest.as_str()),
            ("tokenizer.json", TOKENIZER),
            ("COMPLETE.json", EXPOSURE_COMPLETE),
            ("shards.tsv", EXPOSURE_INVENTORY),
        ] {
            ledger.push_str(&format!("{digest}  ./{name}\n"));
        }
        for name in [
            "GO",
            "identity",
            "finite.sha256",
            "pack.audit",
            "global.mass",
            "assets.txt",
            "s1.cold",
            "s1.cuda",
            "s2.cold",
            "s2.cuda",
            "s3.cold",
            "s3.cuda",
        ] {
            ledger.push_str(&format!("{table}  ./{name}\n"));
        }
        fit_members(ledger.as_bytes(), &record)?;
        assert!(fit_members(
            ledger.as_bytes(),
            &json!({"table_sha256":manifest,"manifest_sha256":manifest})
        )
        .is_err());
        let unequal = ledger.replace(
            &format!("{table}  ./s1.cuda"),
            &format!("{manifest}  ./s1.cuda"),
        );
        assert!(fit_members(unequal.as_bytes(), &record).is_err());
        assert!(fit_members(
            format!("{ledger}{table}  ./table.bin\n").as_bytes(),
            &record
        )
        .is_err());
        Ok(())
    }

    #[test]
    fn physical_parity_binds_prefix_stop_and_retrieval() -> Result<()> {
        let prompt = Prefix {
            id: 1,
            prefix: vec![0, 8, 9],
        };
        let physical = parse_trace(b"0\t2\t19\t3\nstop\tmiss\n", 3)?;
        let mut ordinary = ClientCount {
            prefix_sha256: prefix_sha(&prompt.prefix),
            prefix_tokens: 3,
            binding_ns: 1,
            prefill_ns: 1,
            decode_ns: 1,
            trace: parse_trace(b"0\t2\t19\t3\nstop\tmiss\n", 3)?,
        };
        assert!(same_count(&ordinary, &physical, &prompt));
        ordinary.trace.winner_counts[0] = 4;
        assert!(!same_count(&ordinary, &physical, &prompt));
        ordinary.trace.winner_counts[0] = 3;
        ordinary.trace.stop = Stop::Cap;
        assert!(!same_count(&ordinary, &physical, &prompt));
        ordinary.trace.stop = Stop::Miss;
        ordinary.prefix_sha256 = prefix_sha(&[0, 8, 10]);
        assert!(!same_count(&ordinary, &physical, &prompt));
        Ok(())
    }
}
