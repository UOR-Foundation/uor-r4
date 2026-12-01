//! Compare terminal weights without changing the 4395 batch or optimizer path.
use crate::{
    Result,
    backend::FlatV4AdamWBuffers,
    finite::{self, LENGTHS, MASK, TOKENS, UpdateWitness, changed},
    plan::{EOS, EOS_SHIFT, Prepared, require, sha},
    train::{admitted, check_finite_seal, mkdir, run_arm, save, seal, weights_changed},
};
use serde_json::{Value, json};
use std::path::Path;
use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4AdamState;

const UNIT: u32 = 4402;

fn comparison(one: &UpdateWitness, four: &UpdateWitness) -> Result<Value> {
    require(
        one.support == four.support
            && one.state == four.state
            && one.gradient.len() == four.gradient.len()
            && one.updated.weights.len() == four.updated.weights.len()
            && one.updated.adam_m.len() == four.updated.adam_m.len()
            && one.updated.adam_v.len() == four.updated.adam_v.len(),
        "terminal weighting changed support, causal carry/shift, or update layout",
    )?;
    Ok(json!({
        "support": one.support, "carry_shift_equal": true,
        "loss_q15_one": one.loss_q15, "loss_q15_four": four.loss_q15,
        "gradient_words": changed(&one.gradient, &four.gradient),
        "weight_words": changed(&one.updated.weights, &four.updated.weights),
        "first_moment_words": changed(&one.updated.adam_m, &four.updated.adam_m),
        "second_moment_words": changed(&one.updated.adam_v, &four.updated.adam_v)
    }))
}

fn valid_weighting(evidence: &Value) -> bool {
    let eos = &evidence["eos_only"];
    let lexical = &evidence["lexical_only"];
    let mixed = &evidence["mixed"];
    [(eos, 2), (lexical, 3), (mixed, 5)]
        .into_iter()
        .all(|(arm, support)| arm["support"] == support && arm["carry_shift_equal"] == true)
        && eos["loss_q15_one"]
            .as_u64()
            .is_some_and(|loss| loss > 0 && loss.checked_mul(4) == eos["loss_q15_four"].as_u64())
        && lexical["loss_q15_one"].as_u64().is_some()
        && lexical["loss_q15_one"] == lexical["loss_q15_four"]
        && [
            "gradient_words",
            "first_moment_words",
            "second_moment_words",
        ]
        .into_iter()
        .all(|field| {
            [eos, mixed]
                .into_iter()
                .all(|arm| arm[field].as_u64().is_some_and(|n| n > 0))
        })
        && mixed["weight_words"].as_u64().is_some()
        && evidence["mixed_weight_words_after_three_steps"]
            .as_u64()
            .is_some_and(|n| n > 0)
        && [
            "gradient_words",
            "weight_words",
            "first_moment_words",
            "second_moment_words",
        ]
        .into_iter()
        .all(|field| lexical[field] == 0)
}

pub fn finite(out: &Path, path: &Path, pin: &Path) -> Result<Value> {
    let (go, go_bytes) = admitted("finite", path, pin, None, UNIT)?;
    mkdir(out)?;
    let go_sha = save(&out.join("GO.json"), &go_bytes)?;
    let model = finite::planted_model()?;
    let eos_mask =
        std::array::from_fn::<_, { MASK.len() }, _>(|i| MASK[i] * u8::from(TOKENS[i] == EOS));
    let lexical_mask = std::array::from_fn::<_, { MASK.len() }, _>(|i| MASK[i] - eos_mask[i]);
    let paired = |mask| -> Result<Value> {
        let one = finite::witness(&model, &TOKENS, mask, &LENGTHS, 0)?;
        let four = finite::witness(&model, &TOKENS, mask, &LENGTHS, EOS_SHIFT)?;
        comparison(&one, &four)
    };
    let eos = paired(&eos_mask)?;
    let lexical = paired(&lexical_mask)?;
    let old_gate_pass = eos["support"] == 2
        && lexical["support"] == 3
        && ["gradient_words", "weight_words", "first_moment_words"]
            .into_iter()
            .all(|field| eos[field].as_u64().is_some_and(|n| n > 0))
        && [
            "gradient_words",
            "weight_words",
            "first_moment_words",
            "second_moment_words",
        ]
        .into_iter()
        .all(|field| lexical[field] == 0);
    let mut evidence = json!({
        "old_gate_pass": old_gate_pass,
        "eos_only": eos,
        "lexical_only": lexical,
        "mixed": paired(&MASK)?,
    });
    // Preserve the numeric witness even when this attempt rejects the intervention.
    eprintln!("{evidence}");
    let (stock_one, one) = finite::run_with_shift(0)?;
    let (stock_four, four) = finite::run_with_shift(EOS_SHIFT)?;
    evidence["mixed_weight_words_after_three_steps"] = changed(&one.weights, &four.weights).into();
    eprintln!("{evidence}");
    require(
        valid_weighting(&evidence),
        "terminal weighting or lexical invariance failed",
    )?;
    let receipt = json!({
        "schema": "uor-r4.4402-finite/2", "go_sha256": go_sha, "fit_sha256": go.fit_sha256,
        "executable_sha256": go.executable_sha256, "gpu_uuid": go.gpu_uuid,
        "compute_cap": go.compute_cap, "cubin_sha256": go.cubin_sha256, "source_sha256": go.source_sha256,
        "stock_replay": {"one": stock_one, "four": stock_four}, "weighting": evidence,
        "eos_shifts": {"one": 0, "four": EOS_SHIFT}
    });
    let receipt_sha = save(&out.join("COMPLETE.json"), &serde_json::to_vec(&receipt)?)?;
    let seal_sha = seal(
        out,
        &[("GO.json", go_sha), ("COMPLETE.json", receipt_sha.clone())],
    )?;
    Ok(json!({"receipt_sha256": receipt_sha, "seal_sha256": seal_sha}))
}

pub fn fit(
    prepared: Prepared,
    finite: &Path,
    out: &Path,
    path: &Path,
    pin: &Path,
) -> Result<Value> {
    let (go, go_bytes) = admitted("train", path, pin, Some(&prepared), UNIT)?;
    let finite_pin = go.finite_sha256.as_deref().ok_or("missing finite pin")?;
    let (finite_bytes, finite_members_sha256) = check_finite_seal(finite, finite_pin, &go, UNIT)?;
    let finite: Value = serde_json::from_slice(&finite_bytes)?;
    require(
        finite["schema"] == "uor-r4.4402-finite/2"
            && finite["executable_sha256"] == go.executable_sha256
            && finite["gpu_uuid"] == go.gpu_uuid
            && finite["compute_cap"] == go.compute_cap
            && finite["cubin_sha256"] == go.cubin_sha256
            && finite["source_sha256"] == json!(go.source_sha256)
            && ["one", "four"].into_iter().all(|arm| {
                let replay = &finite["stock_replay"][arm];
                replay["stock_full_gradient_and_optimizer_match"] == true
                    && replay["stock_carry_shift_and_writer_match"] == true
                    && replay["steps"]
                        .as_array()
                        .is_some_and(|steps| steps.len() == 3)
            })
            && valid_weighting(&finite["weighting"]),
        "missing paired physical finite evidence",
    )?;
    mkdir(out)?;
    let go_sha = save(&out.join("GO.json"), &go_bytes)?;
    let finite_sha = save(&out.join("finite.json"), &finite_bytes)?;
    let plan = &prepared.receipt;
    let plan_sha = save(&out.join("plan.json"), &serde_json::to_vec(plan)?)?;
    require(plan_sha == prepared.sha256, "written plan digest differs")?;

    let baseline = FlatV4AdamWBuffers::pack(
        &prepared.parent,
        &ButterflyV4AdamState::zeros(prepared.parent.cfg),
    );
    let passes = 4;
    let (four, four_flat) = run_arm("four", &prepared, out, &baseline, EOS_SHIFT, passes)?;
    let (one, one_flat) = run_arm("one", &prepared, out, &baseline, 0, passes)?;
    for arm in [&one, &four] {
        require(
            arm["updates"] == plan["pair_batches_per_fit"]
                && arm["supervised_reply_ids"] == plan["supervised_reply_ids_per_fit"]
                && arm["original_prefix_ids"] == plan["original_prefix_ids_per_fit"]
                && arm["causal_input_ids"] == plan["causal_ids_per_fit"]
                && arm["eos_targets"] == plan["eos_targets_per_fit"]
                && arm["batch_schedule_sha256"] == plan["batch_schedule_sha256"]["true"],
            "weighting changed the registered original-assignment schedule",
        )?;
    }
    require(
        one["target_histogram_u64le_sha256"] == four["target_histogram_u64le_sha256"],
        "weighting arms received different target multiplicities",
    )?;
    let receipt = json!({
        "schema": "uor-r4.4402-train/1", "go_sha256": go_sha, "fit_sha256": go.fit_sha256,
        "finite_sha256": finite_sha, "finite_members_sha256": finite_members_sha256,
        "executable_sha256": go.executable_sha256, "cubin_sha256": go.cubin_sha256,
        "gpu_uuid": go.gpu_uuid, "compute_cap": go.compute_cap,
        "inputs": plan["inputs"], "plan_sha256": plan_sha,
        "eos_shifts": {"one": 0, "four": EOS_SHIFT},
        "arms": {"one": one, "four": four},
        "one_vs_four_weights": weights_changed(&four_flat, &one_flat)
    });
    let receipt_sha = save(&out.join("COMPLETE.json"), &serde_json::to_vec(&receipt)?)?;
    let seal_sha = seal(
        out,
        &[
            ("GO.json", go_sha),
            ("finite.json", finite_sha),
            ("plan.json", plan_sha),
            ("COMPLETE.json", receipt_sha.clone()),
            ("one/SEALED", sha(&std::fs::read(out.join("one/SEALED"))?)),
            ("four/SEALED", sha(&std::fs::read(out.join("four/SEALED"))?)),
        ],
    )?;
    Ok(json!({"receipt_sha256": receipt_sha, "seal_sha256": seal_sha}))
}
