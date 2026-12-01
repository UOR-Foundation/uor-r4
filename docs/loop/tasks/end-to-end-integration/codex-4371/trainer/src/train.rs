use crate::{
    cuda_backend::gpu::{CudaV3ButterflyEngine, INT_V3_CUBIN_BYTES},
    intake::{
        self, sha, AGGREGATE, LABELS, MASK, PAIRS, PARENT, RECEIPTS, STRIDE, TOKENS, TRANSITIONS,
    },
    stage::{self, ensure, Result, MARGIN, RIVAL_GAIN},
    store::{Store, MODEL_BYTES, PARAMS, START},
    witness::{witness, words_sha},
};
use cudarc::driver::{
    sys::CUdevice_attribute::CU_DEVICE_ATTRIBUTE_KERNEL_EXEC_TIMEOUT, CudaContext, Ptx,
};
use serde_json::{json, Value};
use std::{fs, path::Path, time::Instant};
use uor_r4_native_vector::butterfly_rotor_v3::ButterflyV3Model;

const PAIRED: &str = "889aafbd184105c1da5957ebd8050290a24d25fb0ccec1a3092ab5edd88cc0ac";
const LEGACY: &str = "9b8185fd00e3d7896569476b1160102dc0305ddc24fe29d63cb0bd231113d533";
const PAIR_GAIN: i32 = 1 << 20;

fn observe(stage: &str, values: Value) {
    eprintln!(
        "{}",
        json!({"protocol":"uor-matched-human-train-frontier/1","stage":stage,"values":values})
    );
}

fn valid_model(model: &ButterflyV3Model, original: &ButterflyV3Model) -> bool {
    model.cfg == original.cfg
        && model.vocab_perm == original.vocab_perm
        && model.vocab_inv == original.vocab_inv
        && model.param_count() == PARAMS
}

pub(crate) fn run(
    arm: &str,
    parent: &Path,
    paired: &Path,
    data: &Path,
    output: &Path,
) -> Result<()> {
    let started = Instant::now();
    let gain = match arm {
        "zero" => 0,
        "paired" => PAIR_GAIN,
        _ => return Err("unknown arm, expected zero or paired".into()),
    };
    ensure(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1"),
        "CUDA_DISABLE_PTX_JIT=1 required",
    )?;
    let pairs = intake::read(data)?;
    let parent = fs::read(parent)?;
    let cubin = fs::read(paired)?;
    ensure(
        sha(&parent) == PARENT && sha(&cubin) == PAIRED && sha(INT_V3_CUBIN_BYTES) == LEGACY,
        "parent or cubin pin mismatch",
    )?;
    let original = ButterflyV3Model::from_bytes(&parent)?;
    ensure(
        original.step == START
            && original.to_bytes() == parent
            && original.cfg.dim == 512
            && original.cfg.layers == 6
            && original.cfg.vocab == 4096
            && original.param_count() == PARAMS,
        "native model step, dimensions, or roundtrip mismatch",
    )?;
    drop(parent);
    for pair in &pairs {
        ensure(
            pair.labels.iter().zip(pair.groups).all(|(&id, group)| {
                usize::from(original.vocab_perm[usize::from(id)]) / 64 == group
            }),
            "source target group disagrees with native permutation",
        )?;
    }
    let identity = json!({
        "protocol":"uor-matched-human-train-run/1","arm":arm,"optimizer_updates":PAIRS,
        "parent_sha256":PARENT,"init":"zero moments","paired_cubin_sha256":PAIRED,"legacy_cubin_sha256":LEGACY,
        "wrapper_elf_sha256":sha(&fs::read(std::env::current_exe()?)?),
        "aggregate_sha256":AGGREGATE,"row_receipts_sha256":RECEIPTS,"tokens_sha256":TOKENS,"mask_sha256":MASK,
        "pair_margin_q15":MARGIN,"pair_gain_q15":gain,"rival_gain_q15":RIVAL_GAIN,
        "lr_q8":512,"wd_shift":19,"eps":16,"sparse_skip":true,"learn_pkm_keys":true,
        "first_step":START+1,"last_step":START+PAIRS as u64,
    });
    let store = Store::open(output, &identity)?;
    let saved = store.prior_snapshot(&pairs, arm)?;
    let mut model = original.clone();
    let mut model_sha = PARENT.to_owned();
    let mut position = 0;
    let mut labels = 0;
    let mut transitions = 0;
    if let Some(saved) = &saved {
        position = saved.index;
        model = saved.model.clone();
        model_sha = saved.model_sha.clone();
        ensure(
            valid_model(&model, &original),
            "resume model native config or permutation differs",
        )?;
        labels = pairs[..position].iter().map(|p| p.count).sum();
        transitions = pairs[..position].iter().map(|p| p.transitions).sum();
        observe(
            "resume",
            json!({"index":position,"step":model.step,"model_sha256":model_sha}),
        );
    }
    if position == PAIRS {
        println!("{}", store.endpoint(arm, &store.receipt(PAIRS)?)?);
        return Ok(());
    }

    let ctx = CudaContext::new(0)?;
    let uuid = hex::encode(ctx.uuid()?.bytes.map(|part| part as u8));
    let gpu = ctx.name()?;
    let capability = ctx.compute_capability()?;
    let timeout = ctx.attribute(CU_DEVICE_ATTRIBUTE_KERNEL_EXEC_TIMEOUT)?;
    observe(
        "device",
        json!({"gpu":gpu,"gpu_uuid":uuid,"sm":capability,"kernel_exec_timeout":timeout,"free_total_bytes":ctx.mem_get_info()?}),
    );
    ensure(
        gpu == "NVIDIA GeForce RTX 4090" && capability == (8, 9) && timeout == 0,
        "expected physical RTX 4090 SM89 without kernel timeout",
    )?;
    let mut engine = CudaV3ButterflyEngine::new(&model, &model.new_adamw_state(), 2, STRIDE - 1)?;
    ensure(
        ctx.uuid()?.bytes == engine.ctx.uuid()?.bytes,
        "engine GPU UUID mismatch",
    )?;
    if let Some(saved) = saved {
        engine.stream.memcpy_htod(&saved.m, &mut engine.d_adam_m)?;
        engine.stream.memcpy_htod(&saved.v, &mut engine.d_adam_v)?;
        ensure(
            engine.stream.clone_dtoh(&engine.d_adam_m)? == saved.m
                && engine.stream.clone_dtoh(&engine.d_adam_v)? == saved.v,
            "resumed optimizer moment upload mismatch",
        )?;
    }
    let module = engine.ctx.load_module(Ptx::from_binary(cubin))?;
    let kernel = module.load_function("bfy_v3_pair_batch_fwd_bwd_kernel")?;
    let mut eligibility = [u64::MAX; 65];
    let bos = usize::from(model.vocab_perm[0]);
    eligibility[1 + bos / 64] &= !(1_u64 << (bos % 64));

    for (offset, pair) in pairs.iter().enumerate().skip(position) {
        let index = offset + 1;
        let step = START + index as u64;
        ensure(model.step + 1 == step, "model step/next epoch mismatch")?;
        let epoch = u32::try_from(step)?;
        let tape = &pair.tape;
        let timer = Instant::now();
        observe(
            "step_start",
            json!({"arm":arm,"index":index,"step":step,"pair":pair.id,"input_model_sha256":model_sha,
            "source_components":pair.components,"row_lengths":tape.lens,"labels":pair.count}),
        );
        engine.zero_grads()?;
        let (loss, count, rival) = engine.accumulate_opening_batch(
            &tape.tokens,
            &tape.mask,
            &tape.lens,
            tape.stride,
            true,
            &tape.openings,
            &eligibility,
            MARGIN,
            [RIVAL_GAIN; 2],
        )?;
        ensure(
            count == pair.count as u64,
            "legacy prepass label exposure mismatch",
        )?;
        let legacy_grad = engine.download_grads()?;
        let ws = engine.stream.clone_dtoh(&engine.d_act_ws)?;
        let (mass, ids) = engine.eval_records(
            &tape.tokens,
            &tape.mask,
            &[0, STRIDE as u64],
            &tape.lens,
            false,
        )?;
        let (pair_rows, opening, writer_checked) = witness(&model, pair, epoch, &ws, &mass, &ids)?;
        let delta = pair_rows.iter().map(|row| row[6] - row[7]).sum::<i64>();
        let hinge = delta < i64::from(MARGIN);
        observe(
            "prepass",
            json!({"arm":arm,"index":index,"pair":pair.id,"delta_q15":delta,"hinge_below_margin":hinge,
            "rows":pair_rows,"opening":opening,"strongest_trace":rival,"elapsed_ms":timer.elapsed().as_millis()}),
        );
        engine.zero_grads()?;
        let attempt = stage::launch(
            &mut engine,
            &kernel,
            tape,
            &eligibility,
            &pair_rows,
            epoch,
            MARGIN,
            gain,
        )?;
        let trace = attempt.evidence().pair;
        observe(
            "paired_guard",
            json!({"arm":arm,"index":index,"pair":pair.id,"trace":trace,"labels":attempt.evidence().exposure.1,
            "elapsed_ms":timer.elapsed().as_millis()}),
        );
        let verified = attempt.validate(&pair_rows, (loss, count), &rival, MARGIN, gain, [0; 2])?;
        // The last activation stripe holds head derivatives. All preceding
        // words stay bit-identical even when the paired hinge is live.
        let other_ws = verified.forward_workspace()?;
        let region = (STRIDE - 1) * model.cfg.dim;
        let record = (3 * model.cfg.layers + 2) * region;
        ensure(
            other_ws.len() == ws.len()
                && ws
                    .chunks_exact(record)
                    .zip(other_ws.chunks_exact(record))
                    .all(|(a, b)| a[..record - region] == b[..record - region]),
            "paired launch changed raw forward workspace",
        )?;
        let gradient = verified.gradients()?;
        if gain == 0 || !hinge {
            ensure(
                gradient == legacy_grad && other_ws == ws,
                "inactive or zero gain differs from legacy",
            )?;
        }
        let gradient_sha = words_sha(gradient.iter().map(|word| word.to_le_bytes()));
        verified.apply()?;
        let mut updated = model.clone();
        let mut derived = model.new_adamw_state();
        engine.download_into(&mut updated, &mut derived)?;
        updated.step = step;
        ensure(
            valid_model(&updated, &original),
            "updated native shape or permutation mismatch",
        )?;
        let bytes = updated.to_bytes();
        ensure(
            bytes.len() == MODEL_BYTES,
            "serialized endpoint size mismatch",
        )?;
        let next_sha = sha(&bytes);
        let m = engine.stream.clone_dtoh(&engine.d_adam_m)?;
        let v = engine.stream.clone_dtoh(&engine.d_adam_v)?;
        labels += pair.count;
        transitions += pair.transitions;
        let receipt = json!({
            "protocol":"uor-matched-human-train-step/1","arm":arm,"index":index,"step":step,"pair":pair.id,
            "input_model_sha256":model_sha,"model_sha256":next_sha,"model_bytes":MODEL_BYTES,
            "adam_m_sha256":words_sha(m.iter().map(|word| word.to_le_bytes())),
            "adam_v_sha256":words_sha(v.iter().map(|word| word.to_le_bytes())),
            "gradient_i64le_sha256":gradient_sha,"source_components":pair.components,"family":pair.family,
            "base_loss_q15":loss.to_string(),"row_lengths":tape.lens,"opening_indices":tape.openings,
            "labels":pair.count,"writer_checked_labels":writer_checked,"supervised_labels":labels,
            "transitions":pair.transitions,"causal_transitions":transitions,
            "pair_margin_q15":MARGIN,"pair_gain_q15":gain,"delta_q15":delta,"hinge_below_margin":hinge,
            "paired_active":gain != 0 && hinge,"opening":opening,"pair_rows":pair_rows,
            "pair_trace":trace,"strongest_trace":rival,"forward_words_equal":2*(record-region),
            "training_side_pkm_slots":"outside observable ABI",
        });
        // The store compares replayed receipts before advancing. Optimizer
        // timing and device identity are kept out of deterministic receipts.
        store.commit(index, &receipt, &bytes, &m, &v)?;
        observe(
            "committed",
            json!({"arm":arm,"index":index,"step":step,"pair":pair.id,"model_sha256":next_sha,
            "supervised_labels":labels,"step_wall_ms":timer.elapsed().as_millis(),"total_wall_ms":started.elapsed().as_millis()}),
        );
        model = updated;
        model_sha = next_sha;
    }
    ensure(
        labels == LABELS && transitions == TRANSITIONS && model.step == START + PAIRS as u64,
        "endpoint exposure or step mismatch",
    )?;
    println!("{}", store.endpoint(arm, &store.receipt(PAIRS)?)?);
    Ok(())
}
