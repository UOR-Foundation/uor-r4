// Offline grader. All model outputs must already exist under their capture seal.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, BufRead},
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn check(ok: bool, why: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(why.to_owned().into())
    }
}
fn read(path: &str) -> Result<Value> {
    Ok(serde_json::from_reader(fs::File::open(path)?)?)
}
fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(|| "array expected".into())
}
fn ids(v: &Value) -> Result<Vec<u16>> {
    array(v)?
        .iter()
        .map(|x| {
            x.as_u64()
                .filter(|x| *x < 4096)
                .map(|x| x as u16)
                .ok_or_else(|| "invalid token ID".into())
        })
        .collect()
}
fn hash_text(id: &str) -> String {
    hex::encode(Sha256::digest(id.as_bytes()))
}
fn address(v: &Value) -> Value {
    if v.is_null() {
        Value::Null
    } else {
        json!([v["position"], v["token_id"], v["same_id_ordinal"]])
    }
}
fn validate(record: &Value, prompt: &[u16], cap: usize) -> Result<Vec<u16>> {
    check(
        record["schema"] == "uor-r4.uor-chat-discrete-text/1"
            && record["protocol"] == "uor-r4.literal-role-dialogue/2",
        "ordinary schema/protocol",
    )?;
    check(
        record["artifact_sha256"]
            == "e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776"
            && record["tokenizer_sha256"]
                == "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
            && record["p4_state_sha256"]
                == "368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778",
        "incorrect native inputs",
    )?;
    check(
        ids(&record["prompt_ids"])? == prompt,
        "encoded prompt mismatch",
    )?;
    let generated = ids(&record["generated_ids"])?;
    let steps = array(&record["p4_steps"])?;
    check(
        !generated.is_empty() && generated.len() <= cap && generated.len() == steps.len(),
        "output/trace lengths",
    )?;
    let eos = generated.last() == Some(&1);
    check(
        generated.iter().all(|id| *id != 0) && !generated[..generated.len() - 1].contains(&1),
        "invalid generated control token",
    )?;
    check(
        (eos && record["stop"] == "eos")
            || (!eos && generated.len() == cap && record["stop"] == "max_tokens"),
        "stop condition",
    )?;
    let mut prefix = Sha256::new();
    for id in prompt {
        prefix.update(id.to_le_bytes());
    }
    for (offset, (&token, step)) in generated.iter().zip(steps).enumerate() {
        check(
            step["token"].as_u64() == Some(u64::from(token))
                && step["context_tokens"].as_u64() == Some((prompt.len() + offset) as u64)
                && step["prefix_sha256"] == hex::encode(prefix.clone().finalize()),
            "emitted ID or self-fed prefix",
        )?;
        check(
            offset == 0 || step.get("source_entry").is_none(),
            "source override after opening",
        )?;
        prefix.update(token.to_le_bytes());
    }
    Ok(generated)
}
fn grade(meta: &Value, raw: &Value, frozen: &Value, physical: &Value, head: &str) -> Result<Value> {
    let prompt = ids(&meta["prefix_ids"])?;
    let got = validate(raw, &prompt, 32)?;
    let baseline = validate(frozen, &prompt, 32)?;
    let step = &raw["p4_steps"][0];
    let base_step = &frozen["p4_steps"][0];
    check(
        frozen.get("p4_source_entry_sha256").is_none() && base_step.get("source_entry").is_none(),
        "frozen has source overlay",
    )?;
    let source = &step["source_entry"];
    if head == "frozen" {
        check(raw == frozen && physical.is_null(), "frozen record changed")?;
    } else {
        check(
            raw["p4_source_entry_sha256"] == head
                && raw["p4_source_entry_bytes"] == 65640
                && physical["case_id"] == meta["case_id"]
                && physical["prefix_sha256"] == meta["prefix_sha256"],
            "head/row identity",
        )?;
        for k in ["decision", "best_index", "best_score", "top_ties"] {
            check(
                source[k] == physical[k],
                "physical and ordinary elections differ",
            )?;
        }
        let candidates = array(&physical["candidates"])?;
        let sentinel = candidates.last().ok_or("empty device field")?;
        check(
            sentinel["address"].is_null()
                && source["candidate_count"].as_u64() == Some(candidates.len() as u64)
                && source["no_source_score"] == sentinel["score"],
            "NoSource score or candidate count",
        )?;
        let mut original = step.clone();
        let obj = original.as_object_mut().ok_or("invalid trace")?;
        obj.remove("source_entry");
        if source["decision"] == "source" {
            check(
                address(&source["selected_original_address"]) == physical["best_address"]
                    && physical["best_address"][1].as_u64() == Some(got[0].into()),
                "original occurrence/emitted ID",
            )?;
            let prior = obj.remove("prior_winner").ok_or("missing prior")?;
            for k in ["token", "mass_q48", "top_ties"] {
                obj.insert(k.into(), prior[k].clone());
            }
        } else {
            check(
                source["selected_original_address"].is_null() && got[0] == baseline[0],
                "fallback changed opening",
            )?;
        }
        check(
            original == *base_step,
            "frozen first-step prior geometry changed",
        )?;
        if source["decision"] != "source" || got[0] == baseline[0] {
            check(
                got == baseline
                    && raw["stop"] == frozen["stop"]
                    && raw["p4_steps"].as_array().unwrap()[1..]
                        == frozen["p4_steps"].as_array().unwrap()[1..],
                "same first emission changed frozen continuation",
            )?;
        }
    }
    let answer = if meta["expected_ids"].is_null() {
        None
    } else {
        Some(ids(&meta["expected_ids"])?)
    };
    let first = answer
        .as_ref()
        .and_then(|target| (0..got.len().max(target.len())).find(|&i| got.get(i) != target.get(i)));
    let exact = answer.as_ref().map(|x| x == &got && raw["stop"] == "eos");
    Ok(
        json!({"case_id":meta["case_id"],"group_id":meta["group_id"],"split":meta["split"],"supported":answer.is_some(),"action":source["decision"],"address":address(&source["selected_original_address"]),"expected_address":meta["address"],"first_wrong":first,"expected_id":first.and_then(|i|answer.as_ref()?.get(i).copied()),"observed_id":first.and_then(|i|got.get(i).copied()),"exact_through_eos":exact,"stop":raw["stop"],"length":got.len(),"generated_ids":got}),
    )
}
fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("key") if args.len() == 2 => {
            for line in io::stdin().lock().lines() {
                let mut row: Value = serde_json::from_str(&line?)?;
                let original = row["case_id"].as_str().ok_or("case_id required")?;
                row["case_id"] = hash_text(original).into();
                println!("{row}");
            }
        }
        Some("row") if args.len() == 7 => {
            let device = if args[5] == "-" {
                Value::Null
            } else {
                read(&args[5])?
            };
            println!(
                "{}",
                grade(
                    &read(&args[2])?,
                    &read(&args[3])?,
                    &read(&args[4])?,
                    &device,
                    &args[6]
                )?
            );
        }
        _ => {
            return Err(format!(
                "Usage: {} key | row META ORDINARY FROZEN PHYSICAL_OR_DASH HEAD_SHA_OR_FROZEN",
                Path::new(&args[0]).display()
            )
            .into());
        }
    }
    Ok(())
}
