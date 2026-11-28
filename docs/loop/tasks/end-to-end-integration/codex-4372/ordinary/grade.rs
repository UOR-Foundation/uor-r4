use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, io, path::Path};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn file(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
        .unwrap()
}

fn read_rows(path: &Path, id: &str) -> BTreeMap<u64, Value> {
    let mut rows = BTreeMap::new();
    for line in fs::read_to_string(path).unwrap().lines() {
        let value: Value = serde_json::from_str(line).unwrap();
        assert!(rows.insert(value[id].as_u64().unwrap(), value).is_none());
    }
    rows
}

fn hash(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn ids(value: &Value) -> Vec<u32> {
    serde_json::from_value(value.clone()).unwrap()
}

fn state_hash(state: &Value) -> String {
    let mut hasher = Sha256::new();
    for field in ["carry", "shift_hist"] {
        let words: Vec<Vec<i32>> = serde_json::from_value(state[field].clone()).unwrap();
        for word in words.into_iter().flatten() {
            hasher.update(word.to_le_bytes());
        }
    }
    hasher.update(state["tokens_seen"].as_u64().unwrap().to_le_bytes());
    hex::encode(hasher.finalize())
}

fn mismatch(actual: &[u32], expected: &[u32]) -> Option<usize> {
    actual
        .iter()
        .zip(expected)
        .position(|(a, b)| a != b)
        .or_else(|| (actual.len() > expected.len()).then_some(expected.len()))
}

fn check(errors: &mut Vec<&'static str>, condition: bool, error: &'static str) {
    if !condition {
        errors.push(error);
    }
}

fn release_parity(
    gpu: &Value,
    action: &Value,
    expected_prefix: &[u32],
    released: Option<u32>,
) -> bool {
    let Some(id) = released else { return false };
    let native = &gpu["native"];
    let pre = &native["before"];
    let post = &native["after"];
    gpu["row"]["prefix"] == json!(expected_prefix)
        && gpu["row"]["expected"] == json!([1])
        && pre["tokens_seen"] == expected_prefix.len() - 1
        && post["tokens_seen"] == expected_prefix.len()
        && action["state_before_release_feedback_sha256"] == state_hash(pre).as_str()
        && action["state_after_sha256"] == state_hash(post).as_str()
        && native["emitted"] == json!([id])
        && native["first"]["greedy_token"] == id
        && native["stop_reason"]
            == match id {
                1 => "eos",
                0 => "invalid_bos",
                _ => "cap",
            }
}

fn feedback_at_boundary(action: &Value, prefix: usize, copied: usize) -> bool {
    action["feedback_count"] == copied && action["release_position"] == prefix + copied
}

fn collect_endpoint(
    endpoint: &str,
    cases: &BTreeMap<u64, Value>,
    capture: &Path,
    train: &Path,
    cuda: &Path,
    tokenizer: &ByteBpeTokenizer,
) -> (Value, usize) {
    let stock = train.join(endpoint).join("cold");
    let stock_report = file(&stock.join("report.json"));
    assert_eq!(stock_report["cap"], 128);
    assert_eq!(stock_report["checked"], 178);
    let stock_index: BTreeMap<_, _> = stock_report["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["id"].as_u64().unwrap(), row))
        .collect();
    let cuda = read_rows(&cuda.join(format!("{endpoint}.rows.jsonl")), "pair_id");
    assert_eq!(
        (cases.len(), stock_index.len(), cuda.len()),
        (178, 178, 177)
    );
    let mut counts = BTreeMap::new();
    let mut failed = 0;
    let mut pair_scores = BTreeMap::new();
    let mut release_ids = BTreeMap::new();
    let mut override_first = BTreeMap::new();
    let mut first_wrong = BTreeMap::new();
    for (&id, case) in cases {
        let previous = stock_index[&id];
        let root = capture.join(endpoint).join(format!("{id:04}"));
        let archived_trace = stock.join(format!("{id:04}.trace.json"));
        let bytes = fs::read(&archived_trace).unwrap();
        let baseline: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(previous["trace_sha256"], hash(&bytes).as_str());
        assert_eq!(previous["causal_messages_sha256"], case["messages_sha256"]);
        assert_eq!(previous["pair"], case["pair"]);
        assert_eq!(baseline["prefix_u16le_sha256"], case["prefix_sha256"]);
        let expected = ids(&case["expected"]);
        let prefix = ids(&baseline["prefix"]);
        let mut conditions = vec!["baseline", "true", "missing", "mismatch", "coherent_wrong"];
        if id == 1 || id == 6 {
            conditions.extend(["cap_before_release", "cap_at_release"]);
        }
        for condition in conditions {
            let dir = root.join(condition);
            let path = dir.join("trace.json");
            let mut errors = Vec::new();
            if !path.is_file() {
                failed += 1;
                println!(
                    "{}",
                    json!({"endpoint":endpoint,"id":id,"condition":condition,"errors":["missing_trace"]})
                );
                continue;
            }
            let trace = file(&path);
            let status: u8 = fs::read_to_string(dir.join("status"))
                .unwrap()
                .trim()
                .parse()
                .unwrap();
            let actual = ids(&trace["emitted"]);
            let action = &trace["source_action"];
            let stop = trace["stop"].as_str().unwrap();
            let response = fs::read(dir.join("response.bytes")).unwrap();
            let stderr = fs::read_to_string(dir.join("stderr")).unwrap();
            let rendered_ids = match stop {
                "eos" | "invalid_bos" => {
                    let terminal = u32::from(stop == "eos");
                    check(
                        &mut errors,
                        actual.last() == Some(&terminal),
                        "terminal_marker",
                    );
                    &actual[..actual.len().saturating_sub(1)]
                }
                "cap" => &actual[..],
                _ => {
                    errors.push("unknown_stop_reason");
                    &actual[..]
                }
            };
            check(
                &mut errors,
                response == tokenizer.decode_bytes(rendered_ids),
                "response_rendering",
            );
            check(
                &mut errors,
                stderr.trim() == format!("stop={stop}"),
                "stderr_stop_reason",
            );
            let mut equality = None;
            let mut parity = None;
            let mut released = None;
            let mut terminal_source_id = None;
            let mut final_source_ends_in_period = None;
            let mut source_copy_count = 0;
            let mut overrides = 0;
            let mut first_override = None;
            let mut proposals_aligned = 0;
            let mut cap_control = None;
            check(
                &mut errors,
                status == u8::from(stop == "invalid_bos"),
                "exit_status",
            );
            check(
                &mut errors,
                trace["prefix"] == baseline["prefix"]
                    && trace["prefix_u16le_sha256"] == baseline["prefix_u16le_sha256"],
                "prompt_identity",
            );
            let selected = condition == "coherent_wrong"
                || condition == "true" && case["true"]["route"] != "abstain";
            if condition.starts_with("cap_") {
                let planned = ids(&case["true"]["emitted_ids"]);
                let capped = planned.len() - usize::from(condition == "cap_before_release");
                let source_range: [usize; 2] =
                    serde_json::from_value(case["true"]["source_range"].clone()).unwrap();
                let matched = action["route"] == case["true"]["route"]
                    && action["reason"].is_null()
                    && action["raw_bytes"] == case["true"]["raw_bytes"]
                    && action["source_tokens_absolute"] == case["true"]["source_range"]
                    && action["source_ids"] == json!(&prefix[source_range[0]..source_range[1]])
                    && stop == "cap"
                    && actual == planned[..capped]
                    && action["planned_emitted_ids"] == json!(planned)
                    && action["committed_ids"] == json!(&planned[..capped])
                    && action["feedback_count"] == capped - 1
                    && action["release_position"].is_null()
                    && action["native_release_id"].is_null()
                    && action["state_before_release_feedback_sha256"].is_null()
                    && action["native_proposal_ids"]
                        .as_array()
                        .is_some_and(|ids| ids.len() == capped);
                check(&mut errors, matched, "cap_control");
                cap_control = Some(matched);
            } else if selected {
                let spec = &case[condition];
                let copied = ids(&spec["emitted_ids"]);
                source_copy_count = copied.len();
                if let Some(proposals) = action["native_proposal_ids"].as_array() {
                    proposals_aligned = proposals.len();
                    let differing: Vec<_> = proposals
                        .iter()
                        .zip(&copied)
                        .enumerate()
                        .filter_map(|(offset, (native, committed))| {
                            (native != *committed).then_some(offset)
                        })
                        .collect();
                    overrides = differing.len();
                    first_override = differing.first().copied();
                }
                check(
                    &mut errors,
                    proposals_aligned == copied.len(),
                    "proposal_alignment",
                );
                let source_range: [usize; 2] =
                    serde_json::from_value(spec["source_range"].clone()).unwrap();
                let route = if condition == "coherent_wrong" {
                    "direct"
                } else {
                    spec["route"].as_str().unwrap()
                };
                check(
                    &mut errors,
                    action["route"] == route && action["reason"].is_null(),
                    "route",
                );
                check(
                    &mut errors,
                    action["raw_bytes"] == spec["raw_bytes"]
                        && action["source_tokens_absolute"] == spec["source_range"]
                        && action["source_ids"] == json!(&prefix[source_range[0]..source_range[1]]),
                    "source_address",
                );
                check(
                    &mut errors,
                    action["planned_emitted_ids"] == spec["emitted_ids"]
                        && action["committed_ids"] == spec["emitted_ids"]
                        && actual.starts_with(&copied),
                    "source_ids",
                );
                check(
                    &mut errors,
                    feedback_at_boundary(action, prefix.len(), copied.len()),
                    "feedback_and_release_boundary",
                );
                terminal_source_id = copied.last().copied();
                final_source_ends_in_period =
                    Some(tokenizer.decode_bytes(&copied).last() == Some(&b'.'));
                released = actual.get(copied.len()).copied();
                check(
                    &mut errors,
                    released.is_some() && action["native_release_id"] == json!(released),
                    "release_identity",
                );
                if released == Some(1) {
                    check(
                        &mut errors,
                        stop == "eos" && actual.len() == copied.len() + 1,
                        "native_eos_stop",
                    );
                }
                if condition == "true" {
                    let gpu = &cuda[&id]["a"];
                    let mut expected_prefix = prefix.clone();
                    expected_prefix.extend_from_slice(&copied);
                    let agreement = release_parity(gpu, action, &expected_prefix, released);
                    check(&mut errors, agreement, "native_cuda_release_parity");
                    parity = Some(agreement);
                }
            } else {
                equality = Some(
                    trace["emitted"] == baseline["emitted"] && trace["stop"] == baseline["stop"],
                );
                check(
                    &mut errors,
                    equality == Some(true),
                    "archived_stock_id_or_stop_mismatch",
                );
                check(
                    &mut errors,
                    hash(&response) == previous["stdout_sha256"],
                    "archived_stdout_mismatch",
                );
                if condition == "baseline" {
                    check(&mut errors, action.is_null(), "stock_source_action");
                } else {
                    let reason = match condition {
                        "true" => "source_boundary_cut",
                        "missing" => "missing_authority",
                        "mismatch" => "claim_mismatch",
                        _ => unreachable!(),
                    };
                    check(
                        &mut errors,
                        action["route"] == "abstain"
                            && action["reason"] == reason
                            && action["committed_ids"] == json!([])
                            && action["feedback_count"] == 0
                            && action["release_position"].is_null()
                            && action["native_release_id"].is_null()
                            && action["state_before_sha256"] == action["state_after_sha256"],
                        "fallback_control",
                    );
                }
            }
            let wrong = mismatch(&actual, &expected);
            if condition == "coherent_wrong" {
                check(
                    &mut errors,
                    wrong == Some(0),
                    "wrong_source_did_not_diverge_at_first_id",
                );
            }
            let censored = wrong.is_none() && stop == "cap" && actual.len() < expected.len();
            let exact = actual == expected && stop == "eos" && errors.is_empty();
            if !condition.starts_with("cap_") {
                let pair = case["pair"].as_u64().unwrap();
                let tally = pair_scores
                    .entry((condition, pair))
                    .or_insert((0usize, 0usize));
                tally.0 += 1;
                tally.1 += usize::from(exact);
            }
            if condition == "true" {
                if let Some(id) = released {
                    *release_ids.entry(id).or_insert(0usize) += 1;
                }
                if let Some(position) = wrong {
                    *first_wrong.entry(position).or_insert(0usize) += 1;
                }
                if let Some(position) = first_override {
                    *override_first.entry(position).or_insert(0usize) += 1;
                }
            }
            let row = json!({
                "endpoint":endpoint,"id":id,"pair":case["pair"],"side":case["side"],"condition":condition,
                "errors":errors,"origin":case.get(condition),"stop_reason":stop,"exact_through_eos":exact,"censored":censored,
                "first_wrong_index":wrong,"first_wrong_actual":wrong.and_then(|i|actual.get(i)),
                "first_wrong_expected":wrong.and_then(|i|expected.get(i)),
                "source_copy_count":source_copy_count,"actual_source_range":action["source_tokens_absolute"],
                "proposal_count":proposals_aligned,"override_count":overrides,"first_override_index":first_override,
                "cap_control_passed":cap_control,
                "source_last_id":terminal_source_id,"source_ends_in_period":final_source_ends_in_period,
                "release_position":action["release_position"],"release_id":released,
                "native_cuda_parity":parity,"archived_stock_equal":equality
            });
            println!("{row}");
            failed += usize::from(!errors.is_empty());
            if selected {
                let route = action["route"].as_str().unwrap_or("unknown");
                *counts
                    .entry(format!("{condition}.{route}.proposal_count"))
                    .or_default() += proposals_aligned;
                *counts
                    .entry(format!("{condition}.{route}.override_count"))
                    .or_default() += overrides;
                *counts
                    .entry(format!("{condition}.{route}.overridden_rows"))
                    .or_default() += usize::from(overrides > 0);
            }
            for (name, yes) in [
                ("rows", true),
                ("cap_control_passed", cap_control == Some(true)),
                ("error_free", errors.is_empty()),
                ("exact", exact),
                ("censored", censored),
                ("eos_stop", stop == "eos"),
                ("archived_stock_equal", equality == Some(true)),
                ("native_cuda_parity", parity == Some(true)),
                ("native_eos_at_release", released == Some(1)),
                ("source_copy", selected),
                ("period_final", final_source_ends_in_period == Some(true)),
            ] {
                if yes {
                    *counts
                        .entry(format!("{condition}.{name}"))
                        .or_insert(0usize) += 1;
                }
            }
        }
    }
    let mut pairs = BTreeMap::<&str, BTreeMap<&str, usize>>::new();
    for ((condition, _), (checked, exact)) in pair_scores {
        let tally = pairs.entry(condition).or_default();
        *tally.entry("pairs_checked").or_default() += usize::from(checked == 2);
        *tally.entry("exact_both_sides").or_default() += usize::from(checked == 2 && exact == 2);
        *tally.entry("exact_one_side").or_default() += usize::from(checked == 2 && exact == 1);
        *tally.entry("exact_neither_side").or_default() += usize::from(checked == 2 && exact == 0);
    }
    (
        json!({"counts":counts,"pairs":pairs,
       "true_release_id_counts":release_ids, "true_first_wrong_index_counts":first_wrong,
       "true_first_override_index_counts":override_first}),
        failed,
    )
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    assert_eq!(
        args.len(),
        6,
        "usage: CASES CAPTURE TRAIN_ARCHIVE CUDA TOKENIZER SUMMARY"
    );
    let cases = read_rows(&Path::new(&args[0]).join("cases.jsonl"), "id");
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(&args[4]).unwrap()).unwrap();
    let mut summary = BTreeMap::new();
    let mut failures = 0;
    for endpoint in ["zero", "paired"] {
        let (counts, failed) = collect_endpoint(
            endpoint,
            &cases,
            Path::new(&args[1]),
            Path::new(&args[2]),
            Path::new(&args[3]),
            &tokenizer,
        );
        summary.insert(endpoint, counts);
        failures += failed;
    }
    serde_json::to_writer(io::BufWriter::new(fs::File::create(&args[5]).unwrap()), &json!({"schema":"uor-r4.v3-ordinary-release-grade/1","endpoints":summary,"failed_rows":failures})).unwrap();
    if failures > 0 {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planted_duplicate_feedback_mismatch_and_cap_fail() {
        let prefix = [0, 42, 23];
        let pre = json!({"carry":[[1,-3]],"shift_hist":[[4,-1]],"tokens_seen":2});
        let post = json!({"carry":[[-5,1]],"shift_hist":[[-1,5]],"tokens_seen":3});
        let mut gpu = json!({"row":{"prefix":prefix,"expected":[1]}, "native":{
            "before":pre,"after":post, "first":{"greedy_token":1}, "emitted":[1], "stop_reason":"eos"
        }});
        let mut action = json!({"feedback_count":1,"release_position":3,
            "state_before_release_feedback_sha256":state_hash(&pre),
            "state_after_sha256":state_hash(&post)
        });
        assert!(feedback_at_boundary(&action, 2, 1));
        assert!(release_parity(&gpu, &action, &prefix, Some(1)));
        assert!(!release_parity(&gpu, &action, &prefix, None));
        assert!(!release_parity(&gpu, &action, &[0, 42, 24], Some(1)));
        assert_eq!(mismatch(&[23, 1], &[24, 1]), Some(0));
        assert_eq!(mismatch(&[23], &[23, 1]), None);
        action["feedback_count"] = json!(2);
        assert!(!feedback_at_boundary(&action, 2, 1));
        gpu["native"]["stop_reason"] = json!("cap");
        assert!(!release_parity(&gpu, &action, &prefix, Some(1)));
        gpu["native"]["stop_reason"] = json!("eos");
        gpu["native"]["after"]["carry"][0][0] = json!(-4);
        assert!(!release_parity(&gpu, &action, &prefix, Some(1)));
    }
}
