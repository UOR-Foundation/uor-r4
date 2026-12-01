use crate::{
    Result,
    backend::{FlatV4AdamWBuffers, gpu::CudaV4ButterflyEngine},
    finite,
    plan::{
        EOS, EOS_SHIFT, EPSILON, LR_Q8, PAIRS, PARENT, PASSES, Prepared, STRIDE,
        WEIGHT_DECAY_SHIFT, optimizer_seed, pinned, record_batch, require, sha,
    },
    target,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{BufWriter, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
    process::Command,
    time::Instant,
};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4AdamState, ButterflyV4Model};

const CHECKPOINT: &str = "model.uorbfy04";
const OPTIMIZER: &str = "optimizer.bin";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Go {
    schema: String,
    lab: String,
    unit: u32,
    mode: String,
    fit_sha256: String,
    executable_sha256: String,
    cubin_sha256: String,
    gpu_uuid: String,
    compute_cap: String,
    plan_sha256: Option<String>,
    finite_sha256: Option<String>,
}

fn digest_pin(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn valid_later_target_check(check: &Value) -> bool {
    [
        "opening_only_identical",
        "changed_input_state_distinct",
        "eos_mask_only_state_identical",
        "label_only_state_identical",
    ]
    .iter()
    .all(|key| check[key] == true)
        && ["changed_interior", "removed_eos", "label_only"]
            .iter()
            .all(|arm| {
                ["gradient_words", "weight_words", "first_moment_words"]
                    .iter()
                    .all(|word| check[arm][word].as_u64().is_some_and(|count| count > 0))
            })
}

fn admitted(mode: &str, path: &Path, pin: &Path, plan: &Prepared) -> Result<(Go, Vec<u8>)> {
    let pin = pin
        .to_str()
        .filter(|s| digest_pin(s))
        .ok_or("invalid GO digest")?;
    let bytes = pinned(path, pin, "4401 GO")?;
    let go: Go = serde_json::from_slice(&bytes)?;
    require(
        go.schema == "uor-r4.4401-go/1"
            && go.lab == "codex"
            && go.unit == 4401
            && go.mode == mode
            && digest_pin(&go.fit_sha256)
            && digest_pin(&go.executable_sha256)
            && sha(crate::backend::gpu::INT_V4_CUBIN_BYTES) == go.cubin_sha256
            && go.plan_sha256.as_deref() == Some(plan.sha256.as_str())
            && match mode {
                "finite" => go.finite_sha256.is_none(),
                "train" => go.finite_sha256.as_deref().is_some_and(digest_pin),
                _ => false,
            },
        "GO does not authorize this phase, plan or finite prerequisite",
    )?;
    let binary = fs::read(env::current_exe()?)?;
    require(
        sha(&binary) == go.executable_sha256,
        "GO executable identity mismatch",
    )?;

    let compiled_cap = concat!(env!("BFY_V4_CAP_MAJOR"), ".", env!("BFY_V4_CAP_MINOR"));
    require(
        compiled_cap == "8.9"
            && go.compute_cap == compiled_cap
            && go.gpu_uuid.strip_prefix("GPU-").is_some_and(|id| {
                id.len() == 36 && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
            })
            && env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok(go.gpu_uuid.as_str())
            && env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1")
            && env::var("CUDA_DISABLE_JIT").as_deref() == Ok("1")
            && env::var_os("CUDA_FORCE_PTX_JIT").is_none()
            && env::var_os("CUDA_FORCE_JIT").is_none(),
        "require the released single CUDA device, compiled SASS capability and disabled PTX JIT",
    )?;
    let output = Command::new("nvidia-smi")
        .args([
            "--id",
            &go.gpu_uuid,
            "--query-gpu=uuid,compute_cap",
            "--format=csv,noheader,nounits",
        ])
        .output()?;
    let gpu = format!("{}, {}", go.gpu_uuid, go.compute_cap);
    require(
        output.status.success() && std::str::from_utf8(&output.stdout)?.trim() == gpu,
        "released physical GPU was not found at the bound capability",
    )?;
    Ok((go, bytes))
}

fn mkdir(path: &Path) -> Result<()> {
    fs::DirBuilder::new().mode(0o700).create(path)?;
    Ok(())
}

fn create(path: &Path) -> Result<fs::File> {
    Ok(fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?)
}

fn save(path: &Path, bytes: &[u8]) -> Result<String> {
    let mut file = create(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    let hash = sha(bytes);
    require(
        sha(&fs::read(path)?) == hash,
        "saved member hash differs on readback",
    )?;
    Ok(hash)
}

fn seal(dir: &Path, members: &[(&str, String)]) -> Result<String> {
    let mut ledger = String::new();
    for (name, digest) in members {
        ledger.push_str(&format!("{digest}  {name}\n"));
    }
    let hash = save(&dir.join("members.sha256"), ledger.as_bytes())?;
    fs::File::open(dir)?.sync_all()?;
    save(&dir.join("SEALED"), format!("{hash}\n").as_bytes())?;
    fs::File::open(dir)?.sync_all()?;
    Ok(hash)
}

pub fn finite(prepared: &Prepared, out: &Path, path: &Path, pin: &Path) -> Result<Value> {
    let (go, go_bytes) = admitted("finite", path, pin, prepared)?;
    mkdir(out)?;
    let go_sha = save(&out.join("GO.json"), &go_bytes)?;
    let evidence = finite::run()?;
    let target_only = target::run(prepared)?;
    let receipt = json!({
        "schema": "uor-r4.4401-finite/1", "go_sha256": go_sha, "fit_sha256": go.fit_sha256,
        "executable_sha256": go.executable_sha256, "gpu_uuid": go.gpu_uuid,
        "compute_cap": go.compute_cap, "cubin_sha256":go.cubin_sha256, "evidence": evidence,
        "target_only": target_only, "plan_sha256": prepared.sha256
    });
    let receipt_sha = save(&out.join("COMPLETE.json"), &serde_json::to_vec(&receipt)?)?;
    let seal_sha = seal(
        out,
        &[("GO.json", go_sha), ("COMPLETE.json", receipt_sha.clone())],
    )?;
    Ok(json!({ "receipt_sha256": receipt_sha, "seal_sha256": seal_sha }))
}

fn check_finite_seal(path: &Path, finite_pin: &str, fit: &Go) -> Result<(Vec<u8>, String)> {
    require(
        path.file_name().is_some_and(|name| name == "COMPLETE.json"),
        "expected the sealed finite directory's COMPLETE.json",
    )?;
    let root = path.parent().ok_or("missing finite result directory")?;
    let bytes = pinned(path, finite_pin, "physical finite receipt")?;
    let receipt: Value = serde_json::from_slice(&bytes)?;
    let go_sha = receipt["go_sha256"]
        .as_str()
        .filter(|pin| digest_pin(pin))
        .ok_or("invalid finite GO digest")?;
    let expected_ledger = format!("{go_sha}  GO.json\n{finite_pin}  COMPLETE.json\n");
    let ledger = fs::read(root.join("members.sha256"))?;
    let seal_sha = sha(&ledger);
    require(
        ledger == expected_ledger.as_bytes()
            && fs::read(root.join("SEALED"))? == format!("{seal_sha}\n").as_bytes(),
        "physical finite member ledger or seal mismatch",
    )?;
    let go: Go = serde_json::from_slice(&pinned(&root.join("GO.json"), go_sha, "finite GO")?)?;
    require(
        go.schema == "uor-r4.4401-go/1"
            && go.lab == "codex"
            && go.unit == 4401
            && go.mode == "finite"
            && go.plan_sha256 == fit.plan_sha256
            && go.finite_sha256.is_none()
            && go.fit_sha256 == fit.fit_sha256
            && go.executable_sha256 == fit.executable_sha256
            && go.cubin_sha256 == fit.cubin_sha256
            && go.gpu_uuid == fit.gpu_uuid
            && go.compute_cap == fit.compute_cap
            && receipt["fit_sha256"] == fit.fit_sha256,
        "finite plan and training release do not bind the same FIT, executable and GPU",
    )?;
    Ok((bytes, seal_sha))
}

#[cfg(test)]
#[test]
fn host_rejects_unsealed_finite_and_cross_fit_releases() -> Result<()> {
    let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
    let dir = env::temp_dir().join(format!(
        "4401-finite-seal-{}-{}",
        std::process::id(),
        timestamp.as_nanos()
    ));
    mkdir(&dir)?;
    let registered_go = json!({
        "schema": "uor-r4.4401-go/1", "lab": "codex", "unit": 4401, "mode": "finite",
        "fit_sha256": "a".repeat(64), "executable_sha256": "b".repeat(64), "cubin_sha256":"c".repeat(64),
        "gpu_uuid": "GPU-00000000-0000-0000-0000-000000000000", "compute_cap": "8.9"
    });
    let go_sha = save(&dir.join("GO.json"), &serde_json::to_vec(&registered_go)?)?;
    let complete = dir.join("COMPLETE.json");
    let receipt = json!({ "go_sha256": go_sha, "fit_sha256": registered_go["fit_sha256"] });
    let receipt_sha = save(&complete, &serde_json::to_vec(&receipt)?)?;
    let mut bound: Go = serde_json::from_value(registered_go)?;
    bound.mode = "train".into();
    assert!(check_finite_seal(&complete, &receipt_sha, &bound).is_err());
    seal(
        &dir,
        &[("GO.json", go_sha), ("COMPLETE.json", receipt_sha.clone())],
    )?;
    assert!(check_finite_seal(&complete, &receipt_sha, &bound).is_ok());
    bound.fit_sha256 = "c".repeat(64);
    assert!(check_finite_seal(&complete, &receipt_sha, &bound).is_err());
    Ok(())
}

fn words_changed(baseline: &[i16], current: &[i16]) -> Value {
    let mut changed = 0usize;
    let mut max_delta = 0u16;
    for (left, right) in baseline.iter().zip(current) {
        changed += usize::from(left != right);
        max_delta = max_delta.max(left.abs_diff(*right));
    }
    json!({ "words": current.len(), "changed": changed, "max_abs_delta": max_delta })
}

fn weights_changed(baseline: &FlatV4AdamWBuffers, current: &FlatV4AdamWBuffers) -> Value {
    let boundaries = &baseline.slices.offsets;
    let groups = [
        ("input_embeddings", 0, 1),
        ("fine_readout", 1, 2),
        ("coarse_centroids", 2, 3),
        ("final_norm", 3, 4),
        ("coarse_projection", 4, 7),
        ("fine_projection", 7, 10),
        ("trunk_layers", 10, boundaries.len()),
    ];
    let mut detail = serde_json::Map::new();
    for (name, from, to) in groups {
        let start = boundaries[from] as usize;
        let end = boundaries
            .get(to)
            .map_or(current.weights.len(), |v| *v as usize);
        detail.insert(
            name.into(),
            words_changed(&baseline.weights[start..end], &current.weights[start..end]),
        );
    }
    json!({ "total": words_changed(&baseline.weights, &current.weights), "groups": detail })
}

fn save_optimizer(path: &Path, state: &FlatV4AdamWBuffers, step: u64) -> Result<String> {
    let mut file = BufWriter::new(create(path)?);
    file.write_all(b"UORV4AD1")?;
    file.write_all(&(state.weights.len() as u64).to_le_bytes())?;
    file.write_all(&step.to_le_bytes())?;
    for &moment in &state.adam_m {
        file.write_all(&moment.to_le_bytes())?;
    }
    for &moment in &state.adam_v {
        file.write_all(&moment.to_le_bytes())?;
    }
    file.flush()?;
    file.get_ref().sync_all()?;
    require(
        file.get_ref().metadata()?.len() == 24 + 12 * state.weights.len() as u64,
        "optimizer snapshot size disagrees with native field widths",
    )?;
    Ok(sha(&fs::read(path)?))
}

fn save_state(path: &Path, words: &[i32]) -> Result<String> {
    let bytes = words
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .collect::<Vec<_>>();
    save(path, &bytes)
}

fn run_arm(
    name: &str,
    prepared: &Prepared,
    out: &Path,
    baseline: &FlatV4AdamWBuffers,
) -> Result<(Value, FlatV4AdamWBuffers)> {
    let arm = out.join(name);
    mkdir(&arm)?;
    let mut model = prepared.parent.clone();
    let mut adam = ButterflyV4AdamState::zeros(model.cfg);
    let mut members = Vec::new();
    let mut supervision = 0u64;
    let mut loss_q15 = 0u128;
    let mut causal_ids = 0usize;
    let mut prior_ids = 0usize;
    let mut updates = 0usize;
    let mut target_counts = [0u64; 4096];
    let mut batch_digest = Sha256::new();
    let mut steps = BufWriter::new(create(&arm.join("steps.jsonl"))?);
    let elapsed = Instant::now();

    if name != "frozen" {
        let mut device = CudaV4ButterflyEngine::new(&model, &adam, 2, STRIDE - 1)?;
        let mut tokens = vec![0u16; 2 * STRIDE];
        let mut mask = vec![0u8; 2 * STRIDE];
        for (index, pair) in prepared
            .pairs
            .iter()
            .cycle()
            .take(PASSES * PAIRS)
            .enumerate()
        {
            let exchanged = name == "exchanged";
            let lengths = pair.pack(exchanged, &mut tokens, &mut mask);
            let step = prepared.parent.step + index as u64 + 1;
            let seed = optimizer_seed(step);
            record_batch(&mut batch_digest, pair.pair, step, lengths, &tokens, &mask);
            let support = mask.iter().filter(|&&value| value == 1).count();
            let mut eos = 0;
            for (&token, &active) in tokens.iter().zip(&mask) {
                if active == 1 {
                    target_counts[usize::from(token)] += 1;
                    eos += usize::from(token == EOS);
                }
            }
            device.reset_stream_states()?;
            device.zero_grads()?;
            let (loss, count) =
                device.accumulate_batch(&tokens, &mask, &lengths, STRIDE, true, EOS_SHIFT)?;
            require(
                count == support as u64 && eos == 2,
                "device support or scheduled EOS count differs from full-reply mask",
            )?;
            device.apply_adamw_step(seed, LR_Q8, WEIGHT_DECAY_SHIFT, EPSILON, true, true)?;
            supervision += count;
            loss_q15 += loss;
            let active = lengths
                .into_iter()
                .map(|len| len as usize - 1)
                .sum::<usize>();
            let prefixes = pair.rows().map(|row| row.prefix.len());
            prior_ids += prefixes.iter().sum::<usize>();
            causal_ids += active;
            updates += 1;
            serde_json::to_writer(
                &mut steps,
                &json!({
                    "pair": pair.pair, "pass": index / PAIRS + 1, "step": step, "rounding_key": seed,
                    "prefix_lengths": prefixes, "record_lengths": lengths, "causal_ids": active,
                    "supervised_reply_ids": count, "eos_targets": eos, "loss_q15": loss
                }),
            )?;
            steps.write_all(b"\n")?;
            steps.flush()?;
            if updates.is_multiple_of(PAIRS) {
                eprintln!("{name} pass {}/{PASSES}", updates / PAIRS);
            }
        }
        device.download_into(&mut model, &mut adam)?;
        model.step = prepared.parent.step + updates as u64;
        let (carry, shift) = device.download_carry_and_shift()?;
        members.push(("carry.i32le", save_state(&arm.join("carry.i32le"), &carry)?));
        members.push(("shift.i32le", save_state(&arm.join("shift.i32le"), &shift)?));
    }

    let elapsed_ms = elapsed.elapsed().as_millis();
    steps.flush()?;
    steps.get_ref().sync_all()?;
    members.push(("steps.jsonl", sha(&fs::read(arm.join("steps.jsonl"))?)));
    require(
        model.vocab_perm == prepared.parent.vocab_perm
            && model.vocab_inv == prepared.parent.vocab_inv,
        "fit changed the original token permutation",
    )?;
    let bytes = model.to_bytes();
    let restored = ButterflyV4Model::from_bytes(&bytes)?;
    require(
        restored == model && restored.to_bytes() == bytes,
        "checkpoint could not be reloaded exactly",
    )?;
    let checkpoint_sha256 = save(&arm.join(CHECKPOINT), &bytes)?;
    members.push((CHECKPOINT, checkpoint_sha256.clone()));
    let flat = FlatV4AdamWBuffers::pack(&model, &adam);
    let optimizer_sha256 = save_optimizer(&arm.join(OPTIMIZER), &flat, model.step)?;
    members.push((OPTIMIZER, optimizer_sha256.clone()));
    let histogram = target_counts
        .iter()
        .flat_map(|count| count.to_le_bytes())
        .collect::<Vec<_>>();
    let mut receipt = json!({
        "arm": name, "checkpoint": format!("{name}/{CHECKPOINT}"), "checkpoint_sha256": checkpoint_sha256,
        "optimizer": format!("{name}/{OPTIMIZER}"), "optimizer_sha256": optimizer_sha256,
        "initial_step": prepared.parent.step, "final_step": model.step,
        "updates": updates, "mask_bytes": updates * 2 * STRIDE,
        "token_bytes": updates * 2 * STRIDE * size_of::<u16>(),
        "record_length_bytes": updates * 2 * size_of::<u32>(), "supervised_reply_ids": supervision, "eos_targets": target_counts[usize::from(EOS)],
        "original_prefix_ids": prior_ids, "causal_input_ids": causal_ids, "loss_q15": loss_q15, "elapsed_ms": elapsed_ms,
        "batch_schedule_sha256": hex::encode(batch_digest.finalize()),
        "target_histogram_u64le_sha256": sha(&histogram),
        "weights_vs_parent": weights_changed(baseline, &flat),
        "nonzero_first_moments": flat.adam_m.iter().filter(|&&value| value != 0).count(),
        "nonzero_second_moments": flat.adam_v.iter().filter(|&&value| value != 0).count(),
        "verified_original_id_permutation": true
    });
    let fit_sha = save(&arm.join("fit.json"), &serde_json::to_vec(&receipt)?)?;
    members.push(("fit.json", fit_sha));
    receipt["seal_sha256"] = seal(&arm, &members)?.into();
    Ok((receipt, flat))
}

pub fn fit(
    prepared: Prepared,
    finite: &Path,
    out: &Path,
    path: &Path,
    pin: &Path,
) -> Result<Value> {
    let (go, go_bytes) = admitted("train", path, pin, &prepared)?;
    let finite_pin = go.finite_sha256.as_deref().ok_or("missing finite pin")?;
    let (finite_bytes, finite_members_sha256) = check_finite_seal(finite, finite_pin, &go)?;
    let finite: Value = serde_json::from_slice(&finite_bytes)?;
    let evidence = &finite["evidence"];
    let target_only = &finite["target_only"];
    let first_pair = &prepared.pairs[0];
    require(
        finite["schema"] == "uor-r4.4401-finite/1"
            && finite["plan_sha256"] == prepared.sha256
            && target_only["schema"] == "uor-r4.4401-target-only/1"
            && target_only["plan_sha256"] == prepared.sha256
            && target_only["pair"] == first_pair.pair
            && target_only["opening_original_id"] == first_pair.a.expected[0]
            && target_only["target_original_ids"] == json!([EOS, first_pair.b.expected[1]])
            && target_only["row_ids"] == json!(first_pair.rows().map(|row| row.id))
            && target_only["causal_lengths"]
                == json!(first_pair.rows().map(|row| row.prefix.len() + 1))
            && target_only["carry_shift_identical"] == true
            && target_only["supervised_targets_per_intervention"] == 2
            && [
                "gradient_words",
                "weight_words",
                "first_moment_words",
                "second_moment_words",
            ]
            .iter()
            .all(|key| target_only[key].as_u64().is_some_and(|n| n > 0))
            && finite["gpu_uuid"] == go.gpu_uuid
            && finite["compute_cap"] == go.compute_cap
            && finite["executable_sha256"] == go.executable_sha256
            && finite["cubin_sha256"] == go.cubin_sha256
            && evidence["schema"] == "uor-r4.4395-physical-finite/1"
            && evidence["stock_full_gradient_and_optimizer_match"] == true
            && evidence["stock_carry_shift_and_writer_match"] == true
            && evidence["masked_prefix_reverse_credit"] == true
            && valid_later_target_check(&evidence["later_target_check"])
            && evidence["eos_target_with_stock_shift"] == EOS_SHIFT
            && evidence["steps"]
                .as_array()
                .is_some_and(|steps| steps.len() == 3),
        "finite receipt missing stock full-reply gradient, optimizer and replay evidence",
    )?;
    mkdir(out)?;
    let go_sha = save(&out.join("GO.json"), &go_bytes)?;
    let finite_sha = save(&out.join("finite.json"), &finite_bytes)?;
    let plan_sha = save(
        &out.join("plan.json"),
        &serde_json::to_vec(&prepared.receipt)?,
    )?;
    require(plan_sha == prepared.sha256, "written plan digest differs")?;

    let zero = ButterflyV4AdamState::zeros(prepared.parent.cfg);
    let baseline = FlatV4AdamWBuffers::pack(&prepared.parent, &zero);
    drop(zero);
    let (frozen, frozen_flat) = run_arm("frozen", &prepared, out, &baseline)?;
    require(
        frozen["checkpoint_sha256"] == PARENT
            && frozen_flat.adam_m.iter().all(|&word| word == 0)
            && frozen_flat.adam_v.iter().all(|&word| word == 0),
        "frozen checkpoint or initial moments changed",
    )?;
    drop(frozen_flat);
    let (truth, true_flat) = run_arm("true", &prepared, out, &baseline)?;
    let (exchanged, exchanged_flat) = run_arm("exchanged", &prepared, out, &baseline)?;
    let plan = &prepared.receipt;
    for (name, arm) in [("true", &truth), ("exchanged", &exchanged)] {
        require(
            arm["updates"] == plan["pair_batches_per_fit"]
                && arm["mask_bytes"] == plan["mask_bytes_per_fit"]
                && arm["token_bytes"] == plan["token_bytes_per_fit"]
                && arm["record_length_bytes"] == plan["record_length_bytes_per_fit"]
                && arm["supervised_reply_ids"] == plan["supervised_reply_ids_per_fit"]
                && arm["original_prefix_ids"] == plan["original_prefix_ids_per_fit"]
                && arm["causal_input_ids"] == plan["causal_ids_per_fit"]
                && arm["eos_targets"] == plan["eos_targets_per_fit"]
                && arm["batch_schedule_sha256"] == plan["batch_schedule_sha256"][name],
            "full-reply fit arm disagrees with the admitted schedule",
        )?;
    }
    require(
        truth["target_histogram_u64le_sha256"] == exchanged["target_histogram_u64le_sha256"],
        "paired fit arms received different target multiplicities",
    )?;

    let receipt = json!({
        "schema": "uor-r4.4401-train/1", "go_sha256": go_sha, "fit_sha256": go.fit_sha256,
        "finite_sha256": finite_sha, "finite_members_sha256": finite_members_sha256,
        "executable_sha256": go.executable_sha256, "cubin_sha256":go.cubin_sha256, "gpu_uuid": go.gpu_uuid, "compute_cap": go.compute_cap,
        "inputs": plan["inputs"], "plan_sha256": plan_sha,
        "arms": { "frozen": frozen, "true": truth, "exchanged": exchanged },
        "true_vs_exchanged_weights": weights_changed(&true_flat, &exchanged_flat)
    });
    let receipt_sha = save(&out.join("COMPLETE.json"), &serde_json::to_vec(&receipt)?)?;
    let mut members = vec![
        ("GO.json", go_sha),
        ("finite.json", finite_sha),
        ("plan.json", plan_sha),
        ("COMPLETE.json", receipt_sha.clone()),
    ];
    for (arm, member) in [
        ("frozen", "frozen/SEALED"),
        ("true", "true/SEALED"),
        ("exchanged", "exchanged/SEALED"),
    ] {
        let digest = receipt["arms"][arm]["seal_sha256"]
            .as_str()
            .ok_or("missing arm seal")?;
        members.push((member, sha(format!("{digest}\n").as_bytes())));
    }
    let seal_sha = seal(out, &members)?;
    Ok(json!({ "receipt_sha256": receipt_sha, "seal_sha256": seal_sha }))
}
