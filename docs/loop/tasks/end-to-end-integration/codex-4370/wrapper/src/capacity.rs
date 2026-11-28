use crate::{
    cuda_backend::gpu::{CudaV3ButterflyEngine, INT_V3_CUBIN_BYTES},
    intake::{
        self, sha, GROUPS, LABELS, MASK, OPENINGS, PARENT, RECEIPT, STRIDE, TOKENS, TRANSITIONS,
    },
    stage::{self, ensure, PairRows, Result, Tape, MARGIN, RIVAL_GAIN},
};
use cudarc::driver::{
    sys::CUdevice_attribute::CU_DEVICE_ATTRIBUTE_KERNEL_EXEC_TIMEOUT, CudaContext, Ptx,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, time::Instant};
use uor_r4_native_vector::butterfly_rotor_v3::{rmsnorm_forward_fast_q15, ButterflyV3Model};

const PAIRED: &str = "889aafbd184105c1da5957ebd8050290a24d25fb0ccec1a3092ab5edd88cc0ac";
const LEGACY: &str = "9b8185fd00e3d7896569476b1160102dc0305ddc24fe29d63cb0bd231113d533";
const EPOCH: u32 = 4370;

fn observe(stage: &str, values: Value) {
    eprintln!(
        "{}",
        json!({"protocol":"uor-paired-human-capacity-frontier/1","stage":stage,"values":values})
    );
}

fn memory(ctx: &CudaContext) -> Result<Value> {
    let (free, total) = ctx.mem_get_info()?;
    Ok(json!({"free_bytes":free,"total_bytes":total}))
}

fn words_sha<const N: usize>(words: impl Iterator<Item = [u8; N]>) -> String {
    let mut digest = Sha256::new();
    for word in words {
        digest.update(word);
    }
    hex::encode(digest.finalize())
}

fn witness(
    model: &ButterflyV3Model,
    tape: &Tape,
    ws: &[i32],
    masses: &[u64],
    gpu_ids: &[u16],
) -> Result<(PairRows, Vec<Value>, usize)> {
    let dim = model.cfg.dim;
    let layers = model.cfg.layers;
    let layer_words = (STRIDE - 1) * dim;
    let row_words = (3 * layers + 2) * layer_words;
    ensure(
        ws.len() == 2 * row_words
            && masses.len() == tape.tokens.len()
            && gpu_ids.len() == tape.tokens.len(),
        "physical readback extent mismatch",
    )?;
    let mut pair_rows = [[0; 8]; 2];
    let mut opening_report = Vec::with_capacity(2);
    let mut supervised = 0;
    for (row, pair_record) in pair_rows.iter_mut().enumerate() {
        let base = row * STRIDE;
        let opening = OPENINGS[row] as usize;
        let mut state = model.new_session();
        for t in 0..(tape.lens[row] as usize - 1) {
            let row_offset = row * row_words;
            for layer in 0..layers {
                let carry_start = row_offset + (2 * layers + layer) * layer_words + t * dim;
                ensure(
                    ws[carry_start..carry_start + dim] == state.carry[layer],
                    "physical/Rust raw carry mismatch",
                )?;
                for tap in 1..=3 {
                    let current = &state.shift_hist[layer][(tap - 1) * dim..tap * dim];
                    if let Some(previous) = t.checked_sub(tap) {
                        let start = row_offset + (layers + layer) * layer_words + previous * dim;
                        ensure(
                            ws[start..start + dim] == *current,
                            "physical/Rust raw shift mismatch",
                        )?;
                    } else {
                        ensure(
                            current.iter().all(|&value| value == 0),
                            "nonzero initial shift",
                        )?;
                    }
                }
            }
            let ordinary = model.step(tape.tokens[base + t], &mut state)?;
            let pos = base + t + 1;
            if tape.mask[pos] == 1 {
                ensure(
                    ordinary.greedy_token == gpu_ids[pos]
                        && model
                            .target_q48_mass_from_hidden(&ordinary.hidden_q15, tape.tokens[pos])?
                            == masses[pos],
                    "physical/Rust writer or target mass mismatch",
                )?;
                supervised += 1;
            }
            if t + 1 == opening {
                let start = row_offset + 3 * layers * layer_words + t * dim;
                let (normalized, _) =
                    rmsnorm_forward_fast_q15(&ws[start..start + dim], &model.final_norm_q12);
                let hidden = model.head_proj.forward(&normalized)?.0;
                ensure(
                    hidden == ordinary.hidden_q15,
                    "physical prehead differs from ordinary hidden",
                )?;
                let own = GROUPS[row];
                let opposite = GROUPS[1 - row];
                let own_score = ordinary.coarse_scores[own];
                let opposite_score = ordinary.coarse_scores[opposite];
                *pair_record = [
                    row as i64,
                    i64::from(EPOCH),
                    opening as i64,
                    i64::from(LABELS[row]),
                    own as i64,
                    opposite as i64,
                    i64::from(own_score),
                    i64::from(opposite_score),
                ];
                opening_report.push(json!({
                    "row":row, "label_index":opening, "target_id":LABELS[row], "target_group":own,
                    "partner_group":opposite, "own_score_q15":own_score, "partner_score_q15":opposite_score,
                    "elected_group":ordinary.greedy_coarse, "elected_fine_slot":ordinary.greedy_fine,
                    "emitted_id":ordinary.greedy_token, "physical_writer_id":gpu_ids[pos],
                    "hidden_u32le_sha256":words_sha(hidden.iter().map(|word| word.to_le_bytes())),
                    "coarse_u32le_sha256":words_sha(ordinary.coarse_scores.iter().map(|word| word.to_le_bytes())),
                }));
            }
        }
    }
    ensure(
        supervised == 60 && opening_report.len() == 2,
        "wrong writer coverage",
    )?;
    Ok((pair_rows, opening_report, supervised))
}

pub(crate) fn run(
    parent: &Path,
    paired: &Path,
    receipt: &Path,
    tokens: &Path,
    mask: &Path,
) -> Result<()> {
    let started = Instant::now();
    ensure(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1"),
        "CUDA_DISABLE_PTX_JIT=1 required",
    )?;
    let tape = intake::read(receipt, tokens, mask)?;
    let parent = fs::read(parent)?;
    let paired = fs::read(paired)?;
    ensure(
        sha(&parent) == PARENT && sha(&paired) == PAIRED && sha(INT_V3_CUBIN_BYTES) == LEGACY,
        "parent or cubin pin mismatch",
    )?;
    let model = ButterflyV3Model::from_bytes(&parent)?;
    ensure(
        model.step == 3333
            && model.cfg.dim == 512
            && model.cfg.layers == 6
            && model.cfg.vocab == 4096
            && model.cfg.ffn_branches == 4
            && model.cfg.pkm_sub_keys == 64
            && model.cfg.pkm_key_dim == 32
            && model.param_count() == 15_130_880
            && model.to_bytes() == parent
            && LABELS
                .iter()
                .zip(GROUPS)
                .all(|(&id, group)| usize::from(model.vocab_perm[usize::from(id)]) / 64 == group),
        "parent shape, roundtrip or target group mismatch",
    )?;

    let ctx = CudaContext::new(0)?;
    let gpu = ctx.name()?;
    let uuid = hex::encode(ctx.uuid()?.bytes.map(|byte| byte as u8));
    let sm = ctx.compute_capability()?;
    let timeout = ctx.attribute(CU_DEVICE_ATTRIBUTE_KERNEL_EXEC_TIMEOUT)?;
    let before_allocation = memory(&ctx)?;
    observe(
        "device",
        json!({"gpu":gpu,"gpu_uuid":uuid,"compute_capability":sm,"kernel_exec_timeout":timeout,"memory":before_allocation}),
    );
    ensure(
        gpu == "NVIDIA GeForce RTX 4090" && sm == (8, 9) && timeout == 0,
        "expected RTX 4090 SM89 without driver kernel timeout",
    )?;
    let moments = model.new_adamw_state();
    let mut engine = CudaV3ButterflyEngine::new(&model, &moments, 2, STRIDE - 1)?;
    ensure(
        ctx.uuid()?.bytes == engine.ctx.uuid()?.bytes,
        "engine device UUID mismatch",
    )?;
    let module = engine.ctx.load_module(Ptx::from_binary(paired))?;
    let kernel = module.load_function("bfy_v3_pair_batch_fwd_bwd_kernel")?;
    let allocated = memory(&ctx)?;
    let original_m = engine.stream.clone_dtoh(&engine.d_adam_m)?;
    let original_v = engine.stream.clone_dtoh(&engine.d_adam_v)?;
    let mut eligible = [u64::MAX; 65];
    let bos = usize::from(model.vocab_perm[0]);
    eligible[1 + bos / 64] &= !(1_u64 << (bos % 64));

    observe(
        "legacy_start",
        json!({"stride":tape.stride,"row_lengths":tape.lens,"opening_indices":tape.openings,"memory":allocated}),
    );
    let mark = Instant::now();
    let (loss, labels, rival) = engine.accumulate_opening_batch(
        &tape.tokens,
        &tape.mask,
        &tape.lens,
        tape.stride,
        true,
        &tape.openings,
        &eligible,
        MARGIN,
        [RIVAL_GAIN; 2],
    )?;
    engine.stream.synchronize()?;
    let baseline_ms = mark.elapsed().as_millis();
    ensure(labels == 60, "legacy exposure mismatch")?;
    let reference_grad = engine.download_grads()?;
    let reference_ws = engine.stream.clone_dtoh(&engine.d_act_ws)?;
    let reference_carry = engine.stream.clone_dtoh(&engine.d_carry_ws)?;
    let reference_shift = engine.stream.clone_dtoh(&engine.d_shift_ws)?;
    observe(
        "legacy_end",
        json!({"wall_ms":baseline_ms,"base_loss_q15":loss.to_string(),"labels":labels,"strongest_trace":rival}),
    );

    let mark = Instant::now();
    let (masses, gpu_ids) = engine.eval_records(
        &tape.tokens,
        &tape.mask,
        &[0, STRIDE as u64],
        &tape.lens,
        false,
    )?;
    let (pair_rows, opening, writer_labels) =
        witness(&model, &tape, &reference_ws, &masses, &gpu_ids)?;
    let writer_and_replay_ms = mark.elapsed().as_millis();
    observe(
        "writer",
        json!({"labels":writer_labels,"opening":opening,"wall_ms":writer_and_replay_ms}),
    );
    engine.zero_grads()?;
    engine.stream.synchronize()?;

    observe("paired_start", json!({"gain":0,"pair_rows":pair_rows}));
    let mark = Instant::now();
    let attempt = stage::launch(
        &mut engine,
        &kernel,
        &tape,
        &eligible,
        &pair_rows,
        EPOCH,
        MARGIN,
        0,
    )?;
    let paired_ms = mark.elapsed().as_millis();
    let staged = memory(&ctx)?;
    observe(
        "paired_end",
        json!({"wall_ms":paired_ms,"pair_trace":attempt.evidence().pair,"strongest_trace":attempt.evidence().strongest,
        "base_loss_q15":attempt.evidence().exposure.0.to_string(),"labels":attempt.evidence().exposure.1,"memory":staged}),
    );
    let verified = attempt.validate(&pair_rows, (loss, labels), &rival, MARGIN, 0, [0; 2])?;
    let pair_trace = verified.evidence().pair;
    let gradient = verified.gradients()?;
    let workspace = verified.forward_workspace()?;
    ensure(
        workspace == reference_ws,
        "full activation workspace differs at zero pair gain",
    )?;
    ensure(
        gradient == reference_grad,
        "full gradient differs at zero pair gain",
    )?;
    drop(verified);
    ensure(
        engine.stream.clone_dtoh(&engine.d_carry_ws)? == reference_carry
            && engine.stream.clone_dtoh(&engine.d_shift_ws)? == reference_shift
            && engine.download_grads()?.iter().all(|&word| word == 0),
        "carry/shift scratch or committed gradient parity mismatch",
    )?;
    let mut observed_model = model.clone();
    let mut observed_moments = model.new_adamw_state();
    engine.download_into(&mut observed_model, &mut observed_moments)?;
    ensure(
        observed_model == model
            && engine.stream.clone_dtoh(&engine.d_adam_m)? == original_m
            && engine.stream.clone_dtoh(&engine.d_adam_v)? == original_v,
        "original weights or optimizer moments changed",
    )?;
    let discarded = memory(&ctx)?;
    println!(
        "{}",
        json!({
            "protocol":"uor-paired-human-capacity/1", "verdict":"PASS", "pair":89,
            "gpu":gpu, "gpu_uuid":uuid, "compute_capability":sm, "kernel_exec_timeout":timeout,
            "parent_sha256":PARENT,"paired_cubin_sha256":PAIRED,"legacy_cubin_sha256":LEGACY,
            "receipt_sha256":RECEIPT,"tokens_sha256":TOKENS,"mask_sha256":MASK,
            "row_lengths":tape.lens,"stride":tape.stride,"opening_indices":tape.openings,
            "causal_transitions":TRANSITIONS,"labels_per_launch":labels,"writer_parity_labels":writer_labels,
            "memory":{"before_allocation":before_allocation,"engine_allocated":allocated,"staged":staged,"discarded":discarded},
            "milliseconds":{"baseline_wall":baseline_ms,"paired_wall":paired_ms,"writer_and_replay_wall":writer_and_replay_ms,"total_wall":started.elapsed().as_millis()},
            "backward_launches":2,"optimizer_updates":0,"weights_and_moments_unchanged":true,
            "pair_gain_q15":0,"rival_gain_q15":RIVAL_GAIN,"margin_q15":MARGIN,
            "base_loss_q15":loss.to_string(),"pair_rows":pair_rows,"opening":opening,"pair_trace":pair_trace,"strongest_trace":rival,
            "equal_activation_words":workspace.len(),"equal_carry_words":reference_carry.len(),"equal_shift_words":reference_shift.len(),
            "equal_gradient_words":gradient.len(),
            "gradient_i64le_sha256":words_sha(gradient.iter().map(|word| word.to_le_bytes())),
            "activation_i32le_sha256":words_sha(workspace.iter().map(|word| word.to_le_bytes())),
            "pkm_slots":"training-side PKM slot identities are outside this ABI",
        })
    );
    Ok(())
}
