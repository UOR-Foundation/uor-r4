use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, path::Path};
use uor_r4_native_vector::{
    butterfly_rotor::clamp_act,
    butterfly_rotor_v3::{ButterflyV3Model, ButterflyV3Session},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn require(condition: bool, detail: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(format!("release parity mismatch: {detail}").into())
    }
}

fn reopen_state(record: &Value, model: &ButterflyV3Model) -> Result<ButterflyV3Session> {
    let carry: Vec<Vec<i32>> = serde_json::from_value(record["carry"].clone())?;
    let shift_hist: Vec<Vec<i32>> = serde_json::from_value(record["shift_hist"].clone())?;
    require(
        carry.len() == model.cfg.layers
            && carry.iter().all(|layer| layer.len() == model.cfg.dim)
            && shift_hist.len() == model.cfg.layers
            && shift_hist
                .iter()
                .all(|layer| layer.len() == 3 * model.cfg.dim),
        "state dimensions",
    )?;
    Ok(ButterflyV3Session {
        carry,
        shift_hist,
        tokens_seen: record["tokens_seen"]
            .as_u64()
            .ok_or("missing token count")?,
    })
}

fn state_hash(state: &ButterflyV3Session) -> String {
    let mut hash = Sha256::new();
    for word in state.carry.iter().chain(&state.shift_hist).flatten() {
        hash.update(word.to_le_bytes());
    }
    hash.update(state.tokens_seen.to_le_bytes());
    hex::encode(hash.finalize())
}

fn fine_score(model: &ButterflyV3Model, hidden: &[i32], slot: usize) -> i32 {
    let dim = model.cfg.dim;
    let row = &model.embeddings[slot * dim..(slot + 1) * dim];
    let dot: i64 = hidden
        .iter()
        .zip(row)
        .map(|(&hidden_word, &weight)| i64::from(hidden_word) * i64::from(weight))
        .sum();
    let shift = ButterflyV3Model::head_dot_shift(dim);
    clamp_act(((dot + (1i64 << (shift - 1))) >> shift) as i32)
}

fn verify(model: &ButterflyV3Model, device: &Value, ordinary: &Value) -> Result<Value> {
    let action = &ordinary["source_action"];
    require(action["route"] == "direct", "ordinary route")?;
    let mut prefix: Vec<u16> = serde_json::from_value(ordinary["prefix"].clone())?;
    let committed: Vec<u16> = serde_json::from_value(action["committed_ids"].clone())?;
    let emitted: Vec<u16> = serde_json::from_value(ordinary["emitted"].clone())?;
    let token = *committed.last().ok_or("missing final copied token")?;
    require(
        emitted.starts_with(&committed)
            && action["feedback_count"] == committed.len()
            && action["source_ids"] == action["committed_ids"],
        "ordinary copied token identity",
    )?;
    prefix.extend(&committed);
    require(
        device["row"]["prefix"] == json!(prefix) && action["release_position"] == prefix.len(),
        "ordinary and device release prefix",
    )?;

    let native = &device["native"];
    let mut state = reopen_state(&native["before"], model)?;
    let after_device = reopen_state(&native["after"], model)?;
    require(state.tokens_seen == prefix.len() as u64 - 1, "before count")?;
    let before_hash = state_hash(&state);
    require(
        action["state_before_release_feedback_sha256"] == before_hash,
        "ordinary before-state digest",
    )?;

    let result = model.step(token, &mut state)?;
    require(state.tokens_seen == prefix.len() as u64, "after count")?;
    require(state.carry == after_device.carry, "after carry words")?;
    require(
        state.shift_hist == after_device.shift_hist,
        "after shift words",
    )?;
    require(
        state.tokens_seen == after_device.tokens_seen,
        "device after count",
    )?;
    let after_hash = state_hash(&state);
    require(
        action["state_after_sha256"] == after_hash,
        "ordinary after-state digest",
    )?;

    let captured = &native["first"];
    require(
        json!(result.pkm_slots) == captured["pkm_slots"],
        "ordered PKM slots",
    )?;
    require(
        json!(result.hidden_q15) == captured["hidden_q15"],
        "hidden words",
    )?;
    require(
        json!(result.coarse_scores.as_slice()) == captured["coarse_scores"],
        "coarse scores",
    )?;
    require(
        result.greedy_coarse == captured["greedy_coarse"],
        "coarse election",
    )?;
    require(
        result.greedy_fine == captured["greedy_fine"],
        "fine election",
    )?;
    let score = fine_score(
        model,
        &result.hidden_q15,
        model.vocab_perm[usize::from(result.greedy_token)] as usize,
    );
    require(
        score == native["greedy_fine_score_q15"],
        "winning fine score",
    )?;
    require(
        result.greedy_token == captured["greedy_token"]
            && native["emitted"] == json!([result.greedy_token])
            && action["native_release_id"] == result.greedy_token
            && emitted.get(committed.len()) == Some(&result.greedy_token),
        "first free original ID",
    )?;

    Ok(json!({
        "final_copied_id": token,
        "before_count": prefix.len() - 1,
        "after_count": state.tokens_seen,
        "before_sha256": before_hash,
        "after_sha256": after_hash,
        "pkm_slots": result.pkm_slots,
        "coarse": result.greedy_coarse,
        "fine": result.greedy_fine,
        "fine_score_q15": score,
        "release_id": result.greedy_token,
        "carry_words": model.cfg.layers * model.cfg.dim,
        "shift_words": model.cfg.layers * 3 * model.cfg.dim,
        "hidden_words": result.hidden_q15.len(),
        "coarse_scores": result.coarse_scores.len(),
    }))
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [model_path, expected_sha256, capture] = args.as_slice() else {
        return Err("usage: release-route-parity MODEL MODEL_SHA256 CAPTURE_PANEL".into());
    };
    let bytes = fs::read(model_path)?;
    let model_sha256 = hex::encode(Sha256::digest(&bytes));
    require(
        expected_sha256 == model_sha256.as_str(),
        "reopened checkpoint SHA-256",
    )?;
    let model = ButterflyV3Model::from_bytes(&bytes)?;
    let capture = Path::new(capture);
    let device_path = if capture.join("device.json").is_file() {
        capture.join("device.json")
    } else {
        capture.join("cuda-device.json")
    };
    let device: Value = serde_json::from_slice(&fs::read(device_path)?)?;
    require(
        device["artifact_sha256"] == model_sha256,
        "CUDA checkpoint SHA-256",
    )?;
    require(
        device["cap"] == 1 && device["gpu_cc"] == json!([8, 9]),
        "CUDA release run shape",
    )?;

    let capture_bytes = fs::read(capture.join("cuda.jsonl"))?;
    let capture_sha256 = hex::encode(Sha256::digest(&capture_bytes));
    let mut rows = Vec::new();
    for (index, line) in std::str::from_utf8(&capture_bytes)?.lines().enumerate() {
        let pair: Value = serde_json::from_str(line)?;
        require(pair["pair_id"] == index + 1, "CUDA pair order")?;
        for (side, name) in ["a", "b"].into_iter().enumerate() {
            let ordinal = 2 * index + side + 1;
            let trace_bytes = fs::read(capture.join(format!("{ordinal:04}")).join("trace.json"))?;
            let ordinary: Value = serde_json::from_slice(&trace_bytes)?;
            let mut row = verify(&model, &pair[name], &ordinary)
                .map_err(|err| format!("row {ordinal}: {err}"))?;
            row["row"] = json!(ordinal);
            row["ordinary_trace_sha256"] = json!(hex::encode(Sha256::digest(&trace_bytes)));
            rows.push(row);
        }
    }
    require(!rows.is_empty(), "nonempty release panel")?;
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "schema": "uor-r4-v3-release-route-parity/1",
            "model_sha256": model_sha256,
            "cuda_capture_sha256": capture_sha256,
            "verified": rows.len(),
            "rows": rows
        }))?
    );
    Ok(())
}
