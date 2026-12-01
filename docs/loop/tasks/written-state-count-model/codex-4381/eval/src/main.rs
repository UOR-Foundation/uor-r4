use sha2::{Digest, Sha256};
use std::{error::Error, fs, io::Write, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CAP: usize = 128;
const EOS: u16 = 1;
const CONTEXT: usize = 2048;
const TRAIN_TAPE: &str = "04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072";
const TRAIN_ROLES: &str = "23ee79414e0b8dca87cd3c81df8e71e2d5077973908f2ee77afac4b8cfffc92c";
const TRAIN_ROSTER: &str = "a268cd3fed9f327b3f7c1a105a3341b0a08513d1328ab72d5e3ec44d0896bbd7";
const HELD_ROSTER: &str = "200eca22293a617a16d95873ee9cd60bc21614b267089c2fbc471c614de6c929";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
fn require(condition: bool, why: impl Into<String>) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(why.into().into())
    }
}
fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
fn pinned(path: impl AsRef<Path>, pin: &str) -> Result<Vec<u8>> {
    let data = fs::read(path.as_ref())?;
    require(
        sha(&data) == pin,
        format!("SHA-256 mismatch for {}", path.as_ref().display()),
    )?;
    Ok(data)
}
fn json_lines<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(bytes)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}
fn private_dir(path: &Path) -> Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().mode(0o700).create(path)?;
    Ok(())
}
#[path = "../../../../end-to-end-integration/codex-4363/pairs/src/dialogue.rs"]
#[allow(dead_code)]
mod dialogue;
#[path = "../../../../end-to-end-integration/codex-4371/eval/src/intake.rs"]
#[allow(dead_code)]
mod intake;

use intake::{Example, Intake};
use serde_json::{json, Value};
use std::{collections::BTreeMap, process::Command, time::Instant};
use uor_r4_integer::ordinary_p4::encode_discrete_messages;
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];

fn prefix_digest(ids: &[u16]) -> String {
    sha(&ids
        .iter()
        .flat_map(|id| id.to_le_bytes())
        .collect::<Vec<_>>())
}

fn encode(bytes: &[u8], tok: &ByteBpeTokenizer) -> Result<Vec<u16>> {
    let protocol = DialogueProtocol::literal_roles_v2(tok)?;
    let encoder = protocol.bind(tok)?;
    Ok(encode_discrete_messages(bytes, &encoder, &protocol)?
        .into_iter()
        .map(u16::try_from)
        .collect::<std::result::Result<_, _>>()?)
}

fn decode(tok: &ByteBpeTokenizer, ids: &[u16]) -> Vec<u8> {
    tok.decode_bytes(&ids.iter().copied().map(u32::from).collect::<Vec<_>>())
}

fn checked_messages(example: &Example, tok: &ByteBpeTokenizer) -> Result<(Vec<u8>, Vec<u16>)> {
    let bytes = serde_json::to_vec(&example.messages)?;
    let prefix = encode(&bytes, tok)?;
    require(
        prefix == example.tape.prefix,
        format!("original prompt IDs differ at row {}", example.tape.id),
    )?;
    let original = decode(
        tok,
        &example.tape.expected[..example.tape.expected.len() - 1],
    );
    require(
        original == intake::supported_target(example)?.as_bytes(),
        format!("original target bytes differ at row {}", example.tape.id),
    )?;
    Ok((bytes, prefix))
}

fn classify(emitted: &[u16], expected: &[u16], stop: &str) -> Value {
    let mismatch = emitted
        .iter()
        .zip(expected)
        .position(|(actual, gold)| actual != gold)
        .or_else(|| (emitted.len() > expected.len()).then_some(expected.len()));
    let exact = stop == "eos" && emitted == expected && expected.last() == Some(&EOS);
    let kind = mismatch.map(|i| match (emitted.get(i), expected.get(i)) {
        (Some(&EOS), Some(_)) => "early_eos",
        (Some(_), Some(&EOS)) => "late_or_missing_eos",
        (Some(_), None) => "extra_token",
        _ => "wrong_id",
    });
    json!({
        "exact_through_eos": exact, "first_wrong_index": mismatch, "first_wrong_kind": kind,
        "expected_id_at_first_wrong": mismatch.and_then(|i| expected.get(i)),
        "emitted_id_at_first_wrong": mismatch.and_then(|i| emitted.get(i)),
        "censored": !exact && mismatch.is_none(), "natural_eos": stop == "eos"
    })
}

struct Replay {
    ids: Vec<u16>,
    orders: Vec<usize>,
    counts: Vec<u64>,
    stop: String,
}

fn check_stop(ids: &[u16], stop: &str) -> Result<()> {
    require(
        (1..=CAP).contains(&ids.len()) && ids.iter().all(|id| (1..4096).contains(id)),
        "malformed serving IDs",
    )?;
    match stop {
        "eos" => require(
            ids.last() == Some(&EOS) && !ids[..ids.len() - 1].contains(&EOS),
            "bad EOS stop",
        ),
        "cap" => require(ids.len() == CAP && !ids.contains(&EOS), "bad cap stop"),
        _ => Err("fitted reader failed to produce EOS or reach the cap".into()),
    }
}

fn read_trace(bytes: &[u8], prefix_len: usize) -> Result<Replay> {
    let mut ids = Vec::new();
    let mut orders = Vec::new();
    let mut counts = Vec::new();
    let mut lines = std::str::from_utf8(bytes)?.lines().peekable();
    let stop = loop {
        match lines
            .next()
            .ok_or("missing terminal row")?
            .split('\t')
            .collect::<Vec<_>>()
            .as_slice()
        {
            ["stop", stop] if lines.peek().is_none() => break (*stop).to_owned(),
            [step, order, token, count] => {
                let order = order.parse()?;
                let count = count.parse()?;
                require(
                    step.parse::<usize>()? == ids.len()
                        && ORDERS.contains(&order)
                        && order <= prefix_len + ids.len()
                        && count > 0,
                    "bad retained decision",
                )?;
                orders.push(order);
                counts.push(count);
                ids.push(token.parse()?);
            }
            _ => return Err("bad trace record".into()),
        }
    };
    check_stop(&ids, &stop)?;
    Ok(Replay {
        ids,
        orders,
        counts,
        stop,
    })
}

fn byte_and_id_grade(
    example: &Example,
    emitted: &[u16],
    stop: &str,
    stdout: &[u8],
    tok: &ByteBpeTokenizer,
) -> Result<Value> {
    check_stop(emitted, stop)?;
    let visible = &emitted[..emitted.len() - usize::from(stop == "eos")];
    require(
        decode(tok, visible) == stdout,
        format!(
            "ordinary response bytes disagree at row {}",
            example.tape.id
        ),
    )?;
    let expected_bytes = intake::supported_target(example)?;
    let byte_exact = stdout == expected_bytes.as_bytes();
    let grade = classify(emitted, &example.tape.expected, stop);
    require(
        grade["exact_through_eos"] != true || byte_exact,
        "exact ID grade disagrees with original bytes",
    )?;
    Ok(json!({
        "id": example.tape.id, "pair": example.tape.pair, "side": example.tape.side,
        "family": example.family, "top_family": example.top_family,
        "gold_opening_id": example.tape.expected[0], "actual_opening_id": emitted[0],
        "first_id_match": emitted[0] == example.tape.expected[0],
        "prefix_tokens": example.tape.prefix.len(), "prefix_u16le_sha256": prefix_digest(&example.tape.prefix),
        "expected": example.tape.expected, "emitted": emitted, "stop": stop,
        "response_sha256": sha(stdout), "target_text_bytes_equal": byte_exact, "grade": grade
    }))
}

fn invoke_reader(binary: &str, table: &str, prefix: &[u16], out: &Path) -> Result<(Vec<u8>, u128)> {
    let prompt_csv = prefix
        .iter()
        .map(u16::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let args = ["read", table, "128", "1", &prompt_csv];
    write_new(
        &out.with_extension("argv.json"),
        &serde_json::to_vec(&json!([binary, args]))?,
    )?;
    let started = Instant::now();
    let result = Command::new(binary).args(args).output()?;
    let elapsed = started.elapsed().as_nanos();
    write_new(&out.with_extension("stderr"), &result.stderr)?;
    write_new(
        &out.with_extension("elapsed-ns"),
        elapsed.to_string().as_bytes(),
    )?;
    write_new(&out.with_extension("raw"), &result.stdout)?;
    require(
        result.status.success(),
        format!("reader failed at {}", out.display()),
    )?;
    Ok((result.stdout, elapsed))
}

struct SuffixReader<'a> {
    gpu: &'a str,
    numeric: &'a str,
    ordinary: &'a str,
    deployed: &'a str,
    manifest_pin: &'a str,
}

impl SuffixReader<'_> {
    fn grade(&self, input: &Intake, tok: &ByteBpeTokenizer, out: &Path) -> Result<Vec<Value>> {
        private_dir(out)?;
        let table = Path::new(self.deployed).join("table.bin");
        let table = table.to_str().ok_or("non UTF-8 artifact path")?;
        let mut rows = Vec::with_capacity(input.examples.len());
        for example in &input.examples {
            let dir = out.join(format!("{:04}", example.tape.id));
            private_dir(&dir)?;
            // Give only original role bytes to the ordinary client and only the encoded prefix
            // to numeric readers. The authored answer never enters a generation command.
            let (messages, prefix) = checked_messages(example, tok)?;
            let messages_path = dir.join("messages.json");
            let trace_path = dir.join("ordinary.trace.json");
            write_new(&messages_path, &messages)?;
            let args = [
                "--exact-suffix",
                self.deployed,
                "--messages",
                messages_path.to_str().ok_or("non UTF-8 message path")?,
                "--manifest-sha256",
                self.manifest_pin,
                "--max-tokens",
                "128",
                "--trace-file",
                trace_path.to_str().ok_or("non UTF-8 trace path")?,
            ];
            write_new(
                &dir.join("ordinary.argv.json"),
                &serde_json::to_vec(&json!([self.ordinary, args]))?,
            )?;
            let (gpu_bytes, gpu_ns) = invoke_reader(self.gpu, table, &prefix, &dir.join("gpu"))?;
            let (numeric_bytes, numeric_ns) =
                invoke_reader(self.numeric, table, &prefix, &dir.join("numeric"))?;
            require(
                gpu_bytes == numeric_bytes,
                format!(
                    "physical and numeric retained traces differ at {}",
                    example.tape.id
                ),
            )?;
            let Replay {
                ids,
                orders,
                counts,
                stop,
            } = read_trace(&gpu_bytes, prefix.len())?;
            let started = Instant::now();
            let result = Command::new(self.ordinary).args(args).output()?;
            let cold_ns = started.elapsed().as_nanos();
            write_new(&dir.join("ordinary.stderr"), &result.stderr)?;
            write_new(&dir.join("response.bytes"), &result.stdout)?;
            require(
                result.status.success(),
                format!("ordinary count client failed at {}", example.tape.id),
            )?;
            let trace: Value = serde_json::from_slice(&fs::read(trace_path)?)?;
            require(
                trace["prefix_sha256"] == prefix_digest(&prefix)
                    && trace["prefix_tokens"] == prefix.len()
                    && trace["emitted_ids"] == json!(ids)
                    && trace["stop"] == stop
                    && trace["effective_orders"] == json!(orders)
                    && trace["winner_counts"] == json!(counts),
                format!(
                    "physical and ordinary count client disagree at {}",
                    example.tape.id
                ),
            )?;
            let mut row = byte_and_id_grade(example, &ids, &stop, &result.stdout, tok)?;
            row["effective_orders"] = json!(orders);
            row["winner_counts"] = json!(counts);
            row["causal_messages_sha256"] = json!(sha(&messages));
            row["gpu_launch_to_exit_ns"] = json!(gpu_ns);
            row["numeric_launch_to_exit_ns"] = json!(numeric_ns);
            row["client_launch_to_exit_ns"] = json!(cold_ns);
            row["gpu_numeric_raw_trace_sha256"] = json!(sha(&gpu_bytes));
            for phase in ["binding_ns", "prefill_ns", "decode_ns"] {
                let ns = trace[phase]
                    .as_u64()
                    .ok_or_else(|| format!("ordinary client lacks {phase}"))?;
                require(
                    ns > 0 && u128::from(ns) <= cold_ns,
                    format!("invalid ordinary {phase}"),
                )?;
                row["ordinary_timing"][phase] = json!(ns);
            }
            rows.push(row);
        }
        Ok(rows)
    }
}

fn v3(
    input: &Intake,
    tok: &ByteBpeTokenizer,
    gpu: &Path,
    cold: &Path,
    model_pin: &str,
) -> Result<Vec<Value>> {
    let report: Value = serde_json::from_slice(&fs::read(gpu.join("report.json"))?)?;
    let receipt: Value = serde_json::from_slice(&fs::read(cold.join("report.json"))?)?;
    let rows_pin = report["rows_sha256"]
        .as_str()
        .ok_or("absent physical rows digest")?;
    let device: Vec<Value> = json_lines(&pinned(gpu.join("rows.jsonl"), rows_pin)?)?;
    require(
        report["split"] == "train"
            && report["step"] == 3422
            && report["artifact_sha256"] == model_pin
            && report["gpu_cc"] == json!([8, 9])
            && receipt["checkpoint_sha256"] == model_pin
            && receipt["checked"] == input.examples.len()
            && receipt["rows_sha256"] == rows_pin
            && device.len() == input.examples.len(),
        "frozen comparand report or cold receipt does not cover the exact TRAIN roster",
    )?;
    let mut rows = Vec::with_capacity(device.len());
    for (example, physical) in input.examples.iter().zip(device) {
        let stem = format!("{:04}", example.tape.id);
        let messages = fs::read(cold.join(format!("{stem}.messages.json")))?;
        let (expected_messages, prefix) = checked_messages(example, tok)?;
        let cold_trace: Value =
            serde_json::from_slice(&fs::read(cold.join(format!("{stem}.trace.json")))?)?;
        let response = fs::read(cold.join(format!("{stem}.response.bytes")))?;
        require(
            messages == expected_messages
                && physical["id"] == example.tape.id
                && physical["pair"] == example.tape.pair
                && physical["side"] == example.tape.side
                && physical["family_sha256"] == example.family
                && physical["gold_opening_id"] == example.tape.expected[0]
                && physical["prefix_u16le_sha256"] == prefix_digest(&prefix)
                && physical["native_full_tokens_equal"] == true
                && physical["blind_sham_equal"] == true
                && physical["physical_diagnostics_invariant"] == true
                && cold_trace["prefix"] == json!(prefix)
                && cold_trace["emitted"] == physical["emitted"]
                && cold_trace["stop"] == physical["stop"],
            format!(
                "frozen physical/cold trajectories differ at {}",
                example.tape.id
            ),
        )?;
        let ids: Vec<u16> = serde_json::from_value(physical["emitted"].clone())?;
        let stop = physical["stop"].as_str().ok_or("missing V3 stop")?;
        let mut row = byte_and_id_grade(example, &ids, stop, &response, tok)?;
        require(
            row["grade"] == physical["grade"],
            format!("frozen grade differs at {}", example.tape.id),
        )?;
        row["causal_messages_sha256"] = json!(sha(&messages));
        row["gold_pair_stage"] = physical["pair_stage"].clone();
        rows.push(row);
    }
    Ok(rows)
}

fn distribution<K: Ord + ToString>(values: impl IntoIterator<Item = K>) -> Value {
    let mut counts = BTreeMap::new();
    for value in values {
        *counts.entry(value).or_insert(0usize) += 1;
    }
    json!(counts
        .into_iter()
        .map(|(value, count)| (value.to_string(), count))
        .collect::<BTreeMap<_, _>>())
}

fn totals(rows: &[&Value]) -> Value {
    let first = |row: &Value| row["first_id_match"] == true;
    let exact = |row: &Value| row["grade"]["exact_through_eos"] == true;
    let pairs = rows
        .chunks_exact(2)
        .filter(|pair| pair[0]["pair"] == pair[1]["pair"]);
    json!({
        "replies": rows.len(), "pairs": rows.len()/2,
        "first_id_correct": rows.iter().filter(|row| first(row)).count(),
        "exact_through_eos": rows.iter().filter(|row| exact(row)).count(),
        "exact_response_bytes": rows.iter().filter(|row| row["target_text_bytes_equal"] == true).count(),
        "both_openings_correct": pairs.clone().filter(|pair| first(pair[0]) && first(pair[1])).count(),
        "one_opening_correct": pairs.clone().filter(|pair| first(pair[0]) != first(pair[1])).count(),
        "both_exact_through_eos": pairs.clone().filter(|pair| exact(pair[0]) && exact(pair[1])).count(),
        "different_openings": pairs.clone().filter(|pair| pair[0]["actual_opening_id"] != pair[1]["actual_opening_id"]).count(),
        "different_trajectories": pairs.filter(|pair| pair[0]["emitted"] != pair[1]["emitted"]).count(),
        "opening_id_distribution": distribution(rows.iter().filter_map(|row| row["actual_opening_id"].as_u64())),
        "first_error_position_distribution": distribution(rows.iter().filter_map(|row| row["grade"]["first_wrong_index"].as_u64())),
        "first_error_type_distribution": distribution(rows.iter().filter_map(|row| row["grade"]["first_wrong_kind"].as_str())),
        "stop_distribution": distribution(rows.iter().filter_map(|row| row["stop"].as_str())),
        "first_suffix_order_distribution": distribution(rows.iter().filter_map(|row| row["effective_orders"][0].as_u64())),
        "all_suffix_order_distribution": distribution(rows.iter().filter_map(|row| row["effective_orders"].as_array()).flatten().filter_map(Value::as_u64)),
        "emitted_ids": rows.iter().filter_map(|row| row["emitted"].as_array()).map(Vec::len).sum::<usize>(),
        "prefix_ids": rows.iter().filter_map(|row| row["prefix_tokens"].as_u64()).sum::<u64>()
    })
}

fn summary(rows: &[Value], stage: &[Value]) -> Result<Value> {
    require(
        rows.len() == stage.len(),
        "subgroup reference length differs",
    )?;
    let mut families = BTreeMap::<_, Vec<_>>::new();
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    let mut top = Vec::new();
    let mut other = Vec::new();
    for (row, group) in rows.iter().zip(stage) {
        require(
            row["id"] == group["id"],
            "subgroup reference changed ordering",
        )?;
        families
            .entry(row["family"].as_str().ok_or("missing family")?)
            .or_default()
            .push(row);
        groups
            .entry(
                group["gold_pair_stage"]
                    .as_str()
                    .ok_or("missing pair stage")?,
            )
            .or_default()
            .push(row);
        if row["top_family"] == true {
            top.push(row);
        } else {
            other.push(row);
        }
    }
    let sum_by = |map: BTreeMap<&str, Vec<&Value>>| {
        map.into_iter()
            .map(|(name, subset)| (name.to_owned(), totals(&subset)))
            .collect::<BTreeMap<_, _>>()
    };
    let phase_total = |phase| {
        rows.iter()
            .filter_map(|row| row["ordinary_timing"][phase].as_u64())
            .reduce(|a, b| a + b)
    };
    Ok(json!({
        "overall": totals(&rows.iter().collect::<Vec<_>>()), "largest_family": totals(&top), "other_families": totals(&other),
        "by_family": sum_by(families), "by_zero_endpoint_gold_pair_stage": sum_by(groups),
        "timing_ns": {
            "ordinary_binding_sum": phase_total("binding_ns"),
            "ordinary_prefill_sum": phase_total("prefill_ns"),
            "ordinary_decode_sum": phase_total("decode_ns"),
            "gpu_reader_process_sum": rows.iter().filter_map(|row| row["gpu_launch_to_exit_ns"].as_u64()).reduce(|a,b| a+b),
            "numeric_reader_process_sum": rows.iter().filter_map(|row| row["numeric_launch_to_exit_ns"].as_u64()).reduce(|a,b| a+b),
            "cold_reader_process_sum": rows.iter().filter_map(|row| row["client_launch_to_exit_ns"].as_u64()).reduce(|a,b| a+b)
        }
    }))
}

fn transitions(baseline: &[Value], fitted: &[Value]) -> Result<Value> {
    require(
        baseline.len() == fitted.len() && baseline.len() % 2 == 0,
        "unpaired transition rows",
    )?;
    let mut positions = Vec::with_capacity(baseline.len());
    let mut openings = Vec::with_capacity(baseline.len());
    let mut pairs = Vec::with_capacity(baseline.len() / 2);
    let mut exact_pairs = Vec::with_capacity(baseline.len() / 2);
    let outcome = |before, after| match (before, after) {
        (true, true) => "both",
        (true, false) => "baseline_only",
        (false, true) => "fitted_only",
        (false, false) => "neither",
    };
    for (i, (prior, next)) in baseline.iter().zip(fitted).enumerate() {
        require(
            prior["id"] == next["id"]
                && prior["pair"] == next["pair"]
                && prior["side"] == next["side"],
            "between-arm pair or row identities differ",
        )?;
        openings.push(outcome(
            prior["first_id_match"] == true,
            next["first_id_match"] == true,
        ));
        let before = &prior["grade"];
        let after = &next["grade"];
        positions.push(
            match (
                before["first_wrong_index"].as_u64(),
                after["first_wrong_index"].as_u64(),
            ) {
                (Some(a), Some(b)) => match b.cmp(&a) {
                    std::cmp::Ordering::Less => "earlier",
                    std::cmp::Ordering::Equal => "same",
                    std::cmp::Ordering::Greater => "later",
                },
                _ if before["censored"] == true || after["censored"] == true => {
                    "at_least_one_censored"
                }
                (None, Some(_)) => "baseline_exact_only",
                (Some(_), None) => "fitted_exact_only",
                (None, None) => "both_exact",
            },
        );
        if i % 2 == 1 {
            pairs.push(outcome(
                baseline[i - 1]["first_id_match"] == true && prior["first_id_match"] == true,
                fitted[i - 1]["first_id_match"] == true && next["first_id_match"] == true,
            ));
            exact_pairs.push(outcome(
                baseline[i - 1]["grade"]["exact_through_eos"] == true
                    && before["exact_through_eos"] == true,
                fitted[i - 1]["grade"]["exact_through_eos"] == true
                    && after["exact_through_eos"] == true,
            ));
        }
    }
    Ok(
        json!({"first_wrong_position":distribution(positions), "opening":distribution(openings),
        "both_pair_openings":distribution(pairs), "both_pair_exact_through_eos":distribution(exact_pairs)}),
    )
}

fn write_rows(dir: &Path, rows: &[Value]) -> Result<()> {
    let mut bytes = Vec::new();
    let mut openings = String::from("id\tactual_opening_id\teffective_order\twinner_support\n");
    for row in rows {
        serde_json::to_writer(&mut bytes, row)?;
        bytes.push(b'\n');
        if row["effective_orders"].is_array() {
            openings.push_str(&format!(
                "{}\t{}\t{}\t{}\n",
                row["id"],
                row["actual_opening_id"],
                row["effective_orders"][0],
                row["winner_counts"][0]
            ));
        }
    }
    write_new(&dir.join("rows.jsonl"), &bytes)?;
    if rows
        .first()
        .is_some_and(|row| row["effective_orders"].is_array())
    {
        write_new(&dir.join("openings.tsv"), openings.as_bytes())?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["check-train", tape, roles, tok] => {
            let input = intake::train(tape, roles)?;
            let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tok, TOKENIZER)?).ok_or("invalid pinned tokenizer")?;
            for example in &input.examples {
                checked_messages(example, &tokenizer)?;
            }
            let sample = &input.examples[0];
            let mut tagged = serde_json::to_value(&sample.messages)?;
            tagged[0]["original_target"] = json!(sample.target);
            require(encode(&serde_json::to_vec(&tagged)?, &tokenizer).is_err(),
                "role encoder accepted a grading field")?;
            let mut appended = serde_json::to_value(&sample.messages)?;
            appended.as_array_mut().ok_or("roles must serialize as an array")?
                .push(json!({"role":"assistant","content":sample.target}));
            require(encode(&serde_json::to_vec(&appended)?, &tokenizer).is_err(),
                "role encoder accepted a final assistant answer")?;
            let mut altered = sample.messages.clone();
            altered.last_mut().ok_or("missing final user message")?.content.push_str(" Please explain.");
            require(encode(&serde_json::to_vec(&altered)?, &tokenizer)? != sample.tape.prefix,
                "role encoder ignored an altered final user message")?;
            println!("{}", json!({"leak_fields_refused":2, "changed_question_changes_ids":true, "tape_sha256":TRAIN_TAPE, "roles_sha256":TRAIN_ROLES,
                "tokenizer_sha256":TOKENIZER, "checked":input.examples.len(), "cap":CAP, "eos":[EOS, EOS]}));
            Ok(())
        }
        ["score", tape, roles, release, table_pin, manifest_pin, gpu, cold, ordinary, zero_dir, zero_pin, paired_dir, paired_pin, out] => {
            let input = intake::train(tape, roles)?;
            let root = Path::new(out);
            let release = Path::new(release);
            let table = release.join("table.bin");
            let manifest = pinned(release.join("manifest.json"), manifest_pin)?;
            let table_bytes = pinned(&table, table_pin)?.len();
            let tokenizer_bytes = pinned(release.join("tokenizer.json"), TOKENIZER)?;
            let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes).ok_or("invalid pinned tokenizer")?;
            let total_bytes = table_bytes + manifest.len() + tokenizer_bytes.len();
            require(total_bytes <= 30_535_687, "deployment budget exceeded")?;
            let [zero, paired] = [(zero_dir, zero_pin), (paired_dir, paired_pin)].map(|(dir, pin)| {
                let dir = Path::new(dir);
                v3(&input, &tokenizer, &dir.join("gpu"), &dir.join("cold"), pin)
            });
            let zero = zero?;
            let paired = paired?;
            private_dir(root)?;
            let reader = SuffixReader {gpu, numeric: cold, ordinary, deployed: release.to_str().ok_or("non UTF-8 deployment path")?, manifest_pin};
            let suffix_rows = reader.grade(&input, &tokenizer, &root.join("suffix"))?;
            for (name, rows) in [("v3-zero", &zero), ("v3-paired", &paired), ("suffix", &suffix_rows)] {
                let dir = root.join(name);
                if name != "suffix" { private_dir(&dir)?; }
                write_rows(&dir, rows)?;
            }
            let summary = json!({
                "schema": "uor-r4.fullfit-training-reply-comparison/1",
                "scope":"released human TRAIN pairs included in fitted exposure",
                "cap": CAP, "eos":[EOS, EOS], "table_bytes": table_bytes,
                "tokenizer_bytes": tokenizer_bytes.len(), "manifest_bytes": manifest.len(),
                "deployed_bytes": total_bytes, "v3_deployed_bytes":30_535_687,
                "deployed_bytes_delta": total_bytes as i64 - 30_535_687,
                "table_sha256": table_pin, "manifest_sha256": manifest_pin,
                "tape_sha256": TRAIN_TAPE, "role_source_sha256": TRAIN_ROLES, "tokenizer_sha256": TOKENIZER,
                "v3_zero_sha256": zero_pin, "v3_paired_sha256":paired_pin,
                "suffix":summary(&suffix_rows, &zero)?,
                "v3_zero_to_fitted":transitions(&zero, &suffix_rows)?,
                "v3_paired_to_fitted":transitions(&paired, &suffix_rows)?,
                "v3_zero":summary(&zero, &zero)?, "v3_paired":summary(&paired, &zero)?
            });
            write_new(&root.join("comparison.json"), &serde_json::to_vec_pretty(&summary)?)
        }
        _ => Err("usage: check-train TAPE ROLES TOKENIZER | score TAPE ROLES RELEASE TABLE_SHA MANIFEST_SHA GPU_REPLAY NUMERIC_TABLE ORDINARY_COUNT_CLIENT ZERO_DIR ZERO_SHA PAIRED_DIR PAIRED_SHA NEW_SCORE_DIR".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_mutation_early_late_and_censored_controls() {
        let expected = [221, 333, EOS];
        assert_eq!(
            classify(&expected, &expected, "eos")["exact_through_eos"],
            true
        );
        assert_eq!(
            classify(&[222, 333, EOS], &expected, "eos")["first_wrong_index"],
            0
        );
        assert_eq!(
            classify(&[221, 332, EOS], &expected, "eos")["emitted_id_at_first_wrong"],
            332
        );
        assert_eq!(
            classify(&[221, EOS], &expected, "eos")["first_wrong_kind"],
            "early_eos"
        );
        assert_eq!(
            classify(&[221, 333, 444, EOS], &expected, "eos")["first_wrong_kind"],
            "late_or_missing_eos"
        );
        assert_eq!(classify(&[221, 333], &expected, "cap")["censored"], true);
    }

    #[test]
    fn collapsed_pair_cannot_pass_both_openings() -> Result<()> {
        let row = |id, side, opening, target| {
            json!({
                "id":id, "pair":7, "side":side, "actual_opening_id":opening,
                "first_id_match":opening == target, "emitted":[opening, EOS],
                "grade":classify(&[opening, EOS], &[target, EOS], "eos")
            })
        };
        let correct = [row(1, "A", 221, 221), row(2, "B", 222, 222)];
        let collapsed = [row(1, "A", 221, 221), row(2, "B", 221, 222)];
        let collapsed_totals = totals(&collapsed.iter().collect::<Vec<_>>());
        assert_eq!(collapsed_totals["first_id_correct"], 1);
        assert_eq!(collapsed_totals["both_openings_correct"], 0);
        assert_eq!(collapsed_totals["different_openings"], 0);
        assert_eq!(
            transitions(&correct, &collapsed)?["both_pair_openings"]["baseline_only"],
            1
        );
        Ok(())
    }

    #[test]
    fn refuses_corrupt_or_false_replay_termination() -> Result<()> {
        let valid = read_trace(b"0\t64\t221\t2\n1\t4\t1\t3\nstop\teos\n", 64)?;
        assert_eq!(valid.ids, [221, EOS]);
        assert_eq!(valid.orders, [64, 4]);
        assert_eq!(valid.counts, [2, 3]);
        assert!(read_trace(b"0\t64\t221\t2\n1\t4\t1\t3\nstop\teos\n", 63).is_err());
        assert!(read_trace(b"0\t4\t1\t3\n1\t4\t221\t2\nstop\teos\n", 64).is_err());
        assert!(read_trace(b"0\t4\t0\t3\n1\t4\t1\t2\nstop\teos\n", 64).is_err());
        assert!(read_trace(b"0\t4\t1\t3\nstop\tcap\n", 64).is_err());
        assert!(read_trace(b"0\t4\t1\t3\nstop\teos\nunexpected\n", 64).is_err());
        Ok(())
    }
}
