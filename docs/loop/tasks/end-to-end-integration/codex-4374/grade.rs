use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{error::Error, fs, path::Path};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn require(condition: bool, name: &str) -> Result<()> {
    if !condition {
        return Err(format!("capture mismatch: {name}").into());
    }
    Ok(())
}

fn object(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn records(path: &Path) -> Result<Vec<Value>> {
    fs::read_to_string(path)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}

fn ids(value: &Value) -> Result<Vec<u16>> {
    Ok(serde_json::from_value(value.clone())?)
}

fn words(state: &Value, key: &str) -> Result<Vec<Vec<i32>>> {
    Ok(serde_json::from_value(state[key].clone())?)
}

fn digest_state(state: &Value, count: usize) -> Result<(String, String)> {
    require(state["tokens_seen"] == count, "CUDA token count")?;
    let carry = words(state, "carry")?;
    let shifts = words(state, "shift_hist")?;
    require(
        !carry.is_empty()
            && carry.len() == shifts.len()
            && carry
                .iter()
                .zip(&shifts)
                .all(|(a, b)| !a.is_empty() && b.len() == a.len() * 3),
        "CUDA state shape",
    )?;
    let mut digest = Sha256::new();
    for word in carry.into_iter().chain(shifts).flatten() {
        digest.update(word.to_le_bytes());
    }
    let words_only = hex::encode(digest.clone().finalize());

    digest.update((count as u64).to_le_bytes());
    Ok((hex::encode(digest.finalize()), words_only))
}

fn digest_ids(ids: &[u16]) -> String {
    let mut digest = Sha256::new();
    for id in ids {
        digest.update(id.to_le_bytes());
    }
    hex::encode(digest.finalize())
}

fn first_error(actual: &[u16], expected: &[u16]) -> Value {
    let offset = (0..actual.len().max(expected.len()))
        .find(|&index| actual.get(index) != expected.get(index));
    match offset {
        Some(index) => json!({
            "offset": index, "actual_id": actual.get(index), "expected_id": expected.get(index)
        }),
        None => Value::Null,
    }
}

fn reference(
    tokenizer: &ByteBpeTokenizer,
    case: &Value,
    expected: &[u16],
    copied: &[u16],
) -> Result<()> {
    let instruction = case["instruction"].as_str().ok_or("missing instruction")?;
    let first = case["first_span"].as_str().ok_or("missing first span")?;
    let second = case["second_span"].as_str().ok_or("missing second span")?;
    let answer = match instruction {
        "Copy the first sentence and end your reply." | "Quote sentence one and finish there." => {
            first.to_owned()
        }
        "Copy the first sentence and then copy the second sentence."
        | "Quote sentence one and follow it with a quote of sentence two." => {
            format!("{first} {second}")
        }
        _ => return Err("unknown registered instruction".into()),
    };
    let decode = |ids: &[u16]| {
        let ids: Vec<u32> = ids.iter().map(|&id| u32::from(id)).collect();
        tokenizer.decode_bytes(&ids)
    };
    let content_ids = expected.strip_suffix(&[1]).ok_or("reference missing EOS")?;
    require(
        expected.len() < 48
            && expected.len() > copied.len()
            && expected.starts_with(copied)
            && case["expected_reply"] == answer
            && decode(content_ids) == format!(" {answer}").as_bytes()
            && decode(copied) == format!(" {first}").as_bytes()
            && case["expected_release_id"] == expected[copied.len()]
            && (expected[copied.len()] == 1) == (answer == first),
        "independent reconstruction of reference from instruction and source spans",
    )
}

fn grade(tokenizer: &Path, cases_file: &Path, endpoint: &Path, id: usize) -> Result<Value> {
    let cases = records(cases_file)?;
    require((1..=16).contains(&id) && cases.len() == 16, "case roster")?;
    let case = &cases[id - 1];
    let mate = &cases[(id - 1) ^ 1];
    let stopping = id % 2 == 1;
    let pair = (id + 1) / 2;
    require(
        case["id"] == id
            && case["pair"] == pair
            && mate["pair"] == pair
            && case["condition"] == if stopping { "stop" } else { "continue" },
        "case identity",
    )?;
    let prompt = ids(&case["prompt_ids"])?;
    let copied = ids(&case["emitted_ids"])?;
    let expected = ids(&case["expected_ids"])?;
    let swapped = ids(&mate["expected_ids"])?;
    let n = copied.len();
    require(
        !prompt.is_empty()
            && !copied.is_empty()
            && copied == ids(&mate["emitted_ids"])?
            && prompt != ids(&mate["prompt_ids"])?
            && [expected.as_slice(), swapped.as_slice()].iter().all(|seq| {
                seq.len() > n
                    && seq.len() <= 48
                    && seq.starts_with(&copied)
                    && seq.last() == Some(&1)
                    && seq[..seq.len() - 1].iter().all(|id| *id > 1)
            })
            && expected[n] != swapped[n]
            && if stopping {
                expected[n] == 1
            } else {
                swapped[n] == 1
            },
        "correct/swapped scripted reference",
    )?;
    let mut release_prefix = prompt.clone();
    release_prefix.extend_from_slice(&copied);
    require(
        case["release_prefix_sha256"] == digest_ids(&release_prefix),
        "release prefix pin",
    )?;
    let cuda_rows = records(&endpoint.join("cuda.jsonl"))?;
    require(
        cuda_rows.len() == 8 && cuda_rows[pair - 1]["pair_id"] == pair,
        "CUDA row roster",
    )?;
    let device = &cuda_rows[pair - 1][if stopping { "a" } else { "b" }];
    let native = &device["native"];
    require(
        device["row"]["prefix"] == json!(release_prefix)
            && device["row"]["expected"] == json!(&expected[n..])
            && native["own"]["token"] == expected[n]
            && native["other"]["token"] == swapped[n],
        "CUDA tape binding",
    )?;

    let capture = endpoint.join(format!("{id:04}"));
    let trace = object(&capture.join("trace.json"))?;
    let source = &trace["source_action"];
    let actual = ids(&trace["emitted"])?;
    require(
        actual.starts_with(&copied) && actual.len() > n && actual.len() <= 48,
        "emission length/copy",
    )?;
    let release = actual[n];
    let stop = trace["stop"].as_str().ok_or("trace lacks stop cause")?;
    let rendered = match (stop, actual.last()) {
        ("eos", Some(1)) | ("invalid_bos", Some(0)) => &actual[..actual.len() - 1],
        ("cap", Some(last)) if *last > 1 && actual.len() == 48 => &actual[..],
        _ => return Err("inconsistent ordinary stop cause".into()),
    };
    require(
        rendered.iter().all(|&id| id > 1 && id < 4096),
        "ordinary emitted ID range",
    )?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?)
        .ok_or("invalid tokenizer bytes")?;
    let rendered_ids: Vec<u32> = rendered.iter().map(|&id| u32::from(id)).collect();
    require(
        fs::read(capture.join("response.bytes"))? == tokenizer.decode_bytes(&rendered_ids)
            && fs::read_to_string(capture.join("stderr"))?.trim() == format!("stop={stop}")
            && fs::read_to_string(capture.join("status"))?
                .trim()
                .parse::<u8>()?
                == u8::from(stop == "invalid_bos"),
        "response bytes, stderr or process status",
    )?;
    let [source_start, source_end]: [usize; 2] =
        serde_json::from_value(case["source_range"].clone())?;
    let source_ids = prompt
        .get(source_start..source_end)
        .ok_or("source range outside prompt")?;
    require(
        trace["prefix"] == json!(prompt)
            && trace["prefix_u16le_sha256"] == digest_ids(&prompt)
            && source["route"] == case["route"]
            && source["reason"].is_null()
            && source["raw_bytes"] == case["raw_bytes"]
            && source["source_tokens_absolute"] == case["source_range"]
            && source["source_ids"] == json!(source_ids)
            && source["planned_emitted_ids"] == json!(copied)
            && source["committed_ids"] == json!(copied)
            && ids(&source["native_proposal_ids"])?.len() == n
            && source["feedback_count"] == n
            && source["release_position"] == release_prefix.len()
            && source["native_release_id"] == release,
        "ordinary prompt, source or release identity",
    )?;
    let (before, before_words) = digest_state(&native["before"], release_prefix.len() - 1)?;
    let (after, after_words) = digest_state(&native["after"], release_prefix.len())?;
    let cuda_stop = match release {
        0 => "invalid_bos",
        1 => "eos",
        _ => "cap",
    };
    require(
        (release > 1 || actual.len() == n + 1)
            && native["before"] == device["before"]
            && source["state_before_release_feedback_sha256"] == before
            && source["state_after_sha256"] == after
            && native["emitted"] == json!([release])
            && native["first"]["greedy_token"] == release
            && native["stop_reason"] == cuda_stop
            && native["hit_eos"] == (release == 1)
            && native["eos_token"] == if release == 1 { json!(1) } else { Value::Null },
        "ordinary/CUDA release parity",
    )?;

    Ok(json!({
        "id": id, "pair": pair, "condition": case["condition"],
        "native": {
            "release_id": release, "expected_release_id": expected[n],
            "first_free_match": release == expected[n], "stop": stop, "emitted_count": actual.len(),
            "first_wrong": first_error(&actual, &expected), "exact_through_eos": stop == "eos" && actual == expected
        },
        "scripted_reference": {
            "execution": "comparison_only",
            "correct": {"release_id": expected[n], "first_free_match": true, "first_wrong": null, "exact_with_eos_marker": true},
            "swapped": {"release_id": swapped[n], "first_free_match": false,
                        "first_wrong": first_error(&swapped, &expected), "exact_with_eos_marker": false}
        },
        "release_parity": true,
        "release_offset": n, "release_position": release_prefix.len(),
        "state_before_release_feedback_sha256": before, "state_after_release_feedback_sha256": after,
        "state_before_words_sha256": before_words, "state_after_words_sha256": after_words,
        "tokens_seen_before": release_prefix.len() - 1, "tokens_seen_after": release_prefix.len()
    }))
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [flag, tokenizer, cases] = args.as_slice() {
        require(flag == "--references", "grader mode")?;
        let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?)
            .ok_or("invalid tokenizer bytes")?;
        let cases = records(Path::new(cases))?;
        require(cases.len() == 16, "reference roster")?;
        for case in &cases {
            reference(
                &tokenizer,
                case,
                &ids(&case["expected_ids"])?,
                &ids(&case["emitted_ids"])?,
            )?;
        }
        println!(
            "{}",
            json!({"reference_reconstruction":"PASS","rows":cases.len()})
        );
        return Ok(());
    }

    let [tokenizer, cases, endpoint, id] = args.as_slice() else {
        return Err("usage: GRADER TOKENIZER CASES_JSONL ENDPOINT_DIRECTORY ROW_ID".into());
    };
    println!(
        "{}",
        grade(
            Path::new(tokenizer),
            Path::new(cases),
            Path::new(endpoint),
            id.parse()?
        )?
    );
    Ok(())
}
