
    let mut proof = Vec::new();
    let mut steps_total = 0;
    for (stage_index, (phase, _, eos_sh, plan)) in stage_plans.iter().enumerate() {
        let stage = stage_index + 1;
        let frozen = &report["stages"][stage];
        let mut observed = inspect_stage(plan, batch_size, seq_len);
        let targets = observed["supervised_targets"].as_u64().unwrap();
        let eos = observed["eos_targets"].as_u64().unwrap();
        steps_total += plan.steps;
        let checks = [
            ("stage", json!(stage)),
            ("phase", json!(phase)),
            ("steps_in_stage", json!(plan.steps)),
            ("steps_total", json!(steps_total)),
            ("dialogues_in_stage", json!(plan.total_dialogues)),
            ("tokens_seen", json!(plan.total_tokens)),
            ("supervised_targets", json!(targets)),
        ];
        for (key, actual) in checks {
            if actual != frozen[key] {
                return Err(format!("stage {stage} {key}: got {actual}, expected {}", frozen[key]));
            }
            observed[key] = actual;
        }
        observed["eos_emphasis_shift"] = json!(eos_sh);
        observed["nominal_weighted_target_count"] = json!(targets + eos * ((1 << eos_sh.min(&4)) - 1));
        proof.push(observed);
    }
    let output = json!({
        "trainer_commit": PIN,
        "scope": "TRAIN-only original loader, scheduler, and packed optimizer input windows",
        "train_tokens_file_sha256": PIN_TRAIN_TOK_SHA256,
        "train_mask_file_sha256": PIN_TRAIN_MASK_SHA256,
        "steps_window_tokens": seq_len + 1,
        "seed": seed,
        "batch_size": batch_size,
        "stages": proof,
    });
    println!("{}", serde_json::to_string_pretty(&output).map_err(|e| e.to_string())?);
    Ok(())
}

fn token_hash(tokens: &[u16]) -> String {
    let bytes: Vec<_> = tokens.iter().flat_map(|id| id.to_le_bytes()).collect();
    hex::encode(Sha256::digest(bytes))
}

fn inspect_stage(plan: &CarryStreamPlan, batch_size: usize, seq_len: usize) -> Value {
    let stride = seq_len + 1;
    let mut b_toks = vec![0u16; batch_size * stride];
    let mut b_mask = vec![0u8; batch_size * stride];
    let mut token_digests = vec![Sha256::new(); batch_size];
    let mut mask_digests = vec![Sha256::new(); batch_size];
    let mut prev = vec![(0u16, 0u8); batch_size];
    let mut token_bytes = Vec::with_capacity(2 * stride);
    let mut supervised = 0u64;
    let mut eos = 0u64;
    let mut bos_window_start = 0u64;
    let mut bos_inside_window = 0u64;
    let mut non_reset_window_starts_after_first = 0u64;
    let mut supervised_window_end_targets = 0u64;
