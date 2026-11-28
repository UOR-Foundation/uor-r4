use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

const INPUT_SHA: &str = "f8c3a39301fb7d6ebfbe28e53e387d87cbac9a804f7ce32bd49ccb0f72b936c3";
const ACTIVE_SHA: &str = "1f8196ad1e66feaa4a48df69fdb04cf94c1a25a267c85fa330a1e07519f9a7fb";
const CUBIN_SHA: &str = "8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713";

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
enum Side {
    A,
    B,
}

#[derive(Deserialize)]
struct Opening {
    pair: u16,
    passage: Side,
    history: Side,
    prefix: Vec<u16>,
    a_id: u16,
    b_id: u16,
}

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn validate_openings(rows: &[Opening]) -> Result<()> {
    let mut cells = BTreeSet::new();
    let mut prefixes = BTreeSet::new();
    let mut pairs = BTreeMap::new();
    for row in rows {
        if ![33, 120].contains(&row.pair)
            || !cells.insert((row.pair, row.passage, row.history))
            || !prefixes.insert(&row.prefix)
            || row.prefix.len() < 2
            || row.prefix[0] != 0
            || row.prefix[1..].iter().any(|id| !(1..4096).contains(id))
            || !(1..4096).contains(&row.a_id)
            || !(1..4096).contains(&row.b_id)
            || row.a_id == row.b_id
            || pairs
                .insert(row.pair, (row.a_id, row.b_id))
                .is_some_and(|ids| ids != (row.a_id, row.b_id))
        {
            return Err("invalid or repeated factorial row".into());
        }
    }
    if cells.len() != 8 {
        return Err("expected eight distinct factorial cells".into());
    }
    Ok(())
}

fn inspect_trace(model: &ButterflyV3Model, output: &Launch) -> Result<Step> {
    if output.n_emitted != 1 || output.trace.len() != trace_stride(model.cfg) {
        return Err("CUDA invalid first-opening trace length".into());
    }
    let slot = usize::try_from(output.trace[0])?;
    let greedy_token = *model
        .vocab_inv
        .get(slot)
        .ok_or("CUDA invalid opening slot")?;
    let coarse_begin = 2 + model.cfg.dim;
    let coarse_end = coarse_begin + HIER_COARSE;
    let pkm_begin = coarse_end + 2 * HIER_FINE;
    Ok(Step {
        greedy_token,
        greedy_coarse: slot / HIER_FINE,
        greedy_fine: slot % HIER_FINE,
        coarse_scores: output.trace[coarse_begin..coarse_end].to_vec(),
        pkm_slots: output.trace[pkm_begin..]
            .chunks_exact(PKM_TOP_K)
            .map(<[_]>::to_vec)
            .collect(),
        hidden_q15: output.trace[2..coarse_begin].to_vec(),
    })
}

/// The blinded transition receives an exact prefix and fixed diagnostic sentinels.
fn opening(engine: &Engine, model: &ButterflyV3Model, prefix: &[u16]) -> Result<Value> {
    let row = Row {
        prefix: prefix.to_vec(),
        expected: Vec::new(),
    };
    let before = prefill(engine, model, &row)?;
    let mut session = rust_prefill(model, &row)?;
    if before != State::from(session.clone()) {
        return Err("prefill carry, shift or token count mismatch".into());
    }
    let inputs = &prefix[prefix.len() - 1..];
    let launch = |targets| {
        engine.launch(
            model.cfg,
            &before,
            Request {
                inputs,
                rollout: true,
                steps: 1,
                targets,
                eos: [u16::MAX; 2],
            },
        )
    };
    let blind = launch([0; 2])?;
    let duplicate = launch([0; 2])?;
    let physical = inspect_trace(model, &blind)?;
    if !admissible(model, physical.greedy_token)
        || blind.trace != duplicate.trace
        || blind.mass != duplicate.mass
        || blind.state != duplicate.state
        || duplicate.n_emitted != 1
    {
        return Err("invalid emission or blinded CUDA sham mismatch".into());
    }
    let native = model.step(inputs[0], &mut session)?;
    let native_step = Step {
        greedy_token: native.greedy_token,
        greedy_coarse: native.greedy_coarse.into(),
        greedy_fine: native.greedy_fine.into(),
        coarse_scores: native.coarse_scores.to_vec(),
        pkm_slots: native
            .pkm_slots
            .iter()
            .map(|ids| ids.iter().map(|&id| id as i32).collect())
            .collect(),
        hidden_q15: native.hidden_q15,
    };
    if physical != native_step || blind.state != State::from(session) {
        return Err("CUDA/native first-opening transition mismatch".into());
    }

    // Inspect the elected group's fine scores via a second launch. Its diagnostic
    // token comes from ordinary emission, independent of either source opening.
    let elected_diagnostic = launch([physical.greedy_token; 2])?;
    if inspect_trace(model, &elected_diagnostic)? != physical
        || elected_diagnostic.state != blind.state
        || elected_diagnostic.trace[1] != blind.trace[1]
    {
        return Err("elected diagnostic changed the ordinary CUDA transition".into());
    }
    let fine_begin = 2 + model.cfg.dim + HIER_COARSE;
    let scores = &elected_diagnostic.trace[fine_begin..fine_begin + HIER_FINE];
    let first_slot = physical.greedy_coarse * HIER_FINE;
    let fine_election = (0..HIER_FINE)
        .filter(|&slot| admissible(model, model.vocab_inv[first_slot + slot]))
        .min_by_key(|&slot| (Reverse(scores[slot]), slot));
    if fine_election != Some(physical.greedy_fine)
        || scores[physical.greedy_fine] != blind.trace[1]
        || scores.iter().enumerate().any(|(slot, &score)| {
            score != rust_fine_score(model, &native_step.hidden_q15, first_slot + slot)
        })
    {
        return Err("CUDA/native elected fine score or tie order mismatch".into());
    }
    let state_bytes = serde_json::to_vec(&(&before, &physical, &blind.state))?;
    let prefix_bytes: Vec<_> = prefix.iter().flat_map(|id| id.to_le_bytes()).collect();
    Ok(json!({
        "prefix_u16le_sha256": digest(&prefix_bytes),
        "prefix_tokens": prefix.len(),
        "raw_coarse_q15": physical.coarse_scores,
        "raw_elected_fine_q15": scores,
        "elected_coarse_cell": physical.greedy_coarse,
        "elected_fine_slot": physical.greedy_fine,
        "actual_opening_id": physical.greedy_token,
        "blind_sham_match": true,
        "elected_diagnostic_transition_match": true,
        "native_transition_match": true,
        "native_transition_sha256": digest(&state_bytes),
    }))
}

fn strongest(scores: &[i32], excluded: &[usize]) -> Option<usize> {
    (0..scores.len())
        .filter(|cell| !excluded.contains(cell))
        .min_by_key(|&cell| (Reverse(scores[cell]), cell))
}

fn decorate(model: &ButterflyV3Model, row: &Opening, mut result: Value) -> Result<Value> {
    let scores: Vec<i32> = serde_json::from_value(result["raw_coarse_q15"].clone())?;
    let group = |token: u16| usize::from(model.vocab_perm[usize::from(token)]) / HIER_FINE;
    let a = group(row.a_id);
    let b = group(row.b_id);
    let winner = strongest(&scores, &[]).ok_or("empty CUDA coarse vector")?;
    if scores.len() != HIER_COARSE || result["elected_coarse_cell"] != winner || a == b {
        return Err("coarse vector or election invalid, or target groups coincide".into());
    }
    let third = strongest(&scores, &[a, b]).ok_or("no third group")?;
    let ties: Vec<_> = (0..scores.len())
        .filter(|&cell| scores[cell] == scores[winner])
        .collect();
    let third_ties: Vec<_> = (0..scores.len())
        .filter(|&cell| cell != a && cell != b && scores[cell] == scores[third])
        .collect();
    result["pair"] = json!(row.pair);
    result["passage"] = json!(row.passage);
    result["history"] = json!(row.history);
    result["checkpoint_sha256"] = json!(ACTIVE_SHA);
    result["checkpoint_step"] = json!(3334);
    result["coarse_tied_maxima"] = json!(ties);
    result["a_opening"] = json!({"token": row.a_id, "group": a, "score_q15": scores[a]});
    result["b_opening"] = json!({"token": row.b_id, "group": b, "score_q15": scores[b]});
    result["a_minus_b_q15"] = json!(i64::from(scores[a]) - i64::from(scores[b]));
    result["strongest_third"] =
        json!({"group": third, "score_q15": scores[third], "tied_groups": third_ties});
    Ok(result)
}

fn read_openings(path: &str) -> Result<Vec<Opening>> {
    let inputs = fs::read(path)?;
    if digest(&inputs) != INPUT_SHA {
        return Err("registered factorial input SHA-256 mismatch".into());
    }
    let rows = BufReader::new(inputs.as_slice())
        .lines()
        .map(|line| -> Result<_> { Ok(serde_json::from_str(&line?)?) })
        .collect::<Result<Vec<Opening>>>()?;
    validate_openings(&rows)?;
    Ok(rows)
}

pub fn check_input(path: &str) -> Result<()> {
    let rows = read_openings(path)?;
    println!(
        "{}",
        json!({"input_sha256": INPUT_SHA, "prompts": rows.len()})
    );
    Ok(())
}

pub fn factorial(input: &str, cubin: &str, active: &str, output: &str) -> Result<()> {
    let rows = read_openings(input)?;
    if std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() != Ok("1") {
        return Err("set CUDA_DISABLE_PTX_JIT=1 before dispatch".into());
    }
    let artifact = fs::read(active)?;
    let cubin = fs::read(cubin)?;
    if digest(&artifact) != ACTIVE_SHA || digest(&cubin) != CUBIN_SHA {
        return Err("active step-3334 checkpoint or serving cubin SHA-256 mismatch".into());
    }
    let model = ButterflyV3Model::from_bytes(&artifact)?;
    if model.cfg.vocab != 4096 {
        return Err("expected the full 4096-token vocabulary".into());
    }
    let engine = Engine::new(&model, &artifact, cubin)?;
    if engine.gpu_name != "NVIDIA GeForce RTX 4090" {
        return Err(format!("requires NVIDIA GeForce RTX 4090, got {}", engine.gpu_name).into());
    }
    let gpu_uuid = engine.stream.context().uuid()?.bytes.map(|part| part as u8);
    let out = Path::new(output);
    fs::create_dir(out)?;
    let mut writer = BufWriter::new(fs::File::create_new(out.join("rows.jsonl"))?);
    for row in &rows {
        let blind = opening(&engine, &model, &row.prefix)?;
        let result = decorate(&model, row, blind)?;
        serde_json::to_writer(&mut writer, &result)?;
        writeln!(writer)?;
    }
    writer.flush()?;
    let rows_sha = digest(&fs::read(out.join("rows.jsonl"))?);
    let report = json!({
        "gpu": engine.gpu_name, "gpu_cc": engine.gpu_cc, "gpu_uuid": hex::encode(gpu_uuid),
        "input_sha256": INPUT_SHA, "rows_sha256": rows_sha, "prompts": rows.len(),
        "artifact_sha256": ACTIVE_SHA, "cubin_sha256": CUBIN_SHA, "checkpoint_step": 3334,
        "native_transition_matches": rows.len(), "blind_sham_matches": rows.len(),
        "elected_diagnostic_transition_matches": rows.len(),
    });
    serde_json::to_writer_pretty(fs::File::create_new(out.join("report.json"))?, &report)?;
    Ok(())
}

#[cfg(test)]
mod factorial_tests {
    use super::*;

    #[test]
    fn strongest_excludes_targets_and_favors_lower_group_for_ties() {
        let scores = [9, 17, 17, 18, 18, -2];
        assert_eq!(strongest(&scores, &[]), Some(3));
        assert_eq!(strongest(&scores, &[3, 4]), Some(1));
        assert_eq!(strongest(&scores, &[1, 3]), Some(4));
        assert_eq!(strongest(&scores[..1], &[0]), None);
    }

    #[test]
    fn validates_crossed_membership_and_rejects_shifted_bos() {
        let mut rows = Vec::new();
        for pair in [33, 120] {
            for passage in [Side::A, Side::B] {
                for history in [Side::A, Side::B] {
                    rows.push(Opening {
                        pair,
                        passage,
                        history,
                        prefix: vec![0, 10 + rows.len() as u16],
                        a_id: 1,
                        b_id: 2,
                    });
                }
            }
        }
        assert!(validate_openings(&rows).is_ok());
        rows[0].prefix.swap(0, 1);
        assert!(validate_openings(&rows).is_err());
        rows[0].prefix.swap(0, 1);
        rows[0].a_id = 3;
        assert!(validate_openings(&rows).is_err());
    }
}
