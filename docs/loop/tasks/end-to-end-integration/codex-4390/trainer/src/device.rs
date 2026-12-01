//! Physical opening-loss witness over the pinned V4 CUDA engine.

#[allow(dead_code)]
#[path = "../../../antigravity-7/butterfly-v4/src/cuda_backend.rs"]
mod upstream;
pub use upstream::{FlatV4AdamWBuffers, gpu};

use cudarc::driver::{LaunchConfig, Ptx, PushKernelArg};
use gpu::CudaV4ButterflyEngine;
use serde_json::{Value, json};
use uor_r4_native_vector::butterfly_rotor::{ACT_CLAMP, HIER_COARSE, HIER_VOCAB, LossKind};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4Config, ButterflyV4Grad, ButterflyV4Model,
    ButterflyV4Prepared, ButterflyV4StepOutput,
};

const H: usize = HIER_COARSE;
const MARGIN: i64 = 256;
const GAIN: i32 = 32768;
const BOS_SLOT: usize = 3 * H + 2;

fn error(value: impl std::fmt::Display) -> String {
    value.to_string()
}

fn check(condition: bool, message: impl Into<String>) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

struct Case {
    name: &'static str,
    args: [u32; 4],
    scores: [i32; H],
    rival: usize,
    loss: u64,
    gradient: [i32; H],
}

impl Case {
    fn new(name: &'static str, mask: u32, slot: usize, fine: bool) -> Self {
        Self {
            name,
            args: [mask, slot as u32, BOS_SLOT as u32, u32::from(fine)],
            scores: [0; H],
            rival: H,
            loss: 0,
            gradient: [0; H],
        }
    }
}

fn head_cases() -> Vec<Case> {
    let mut coarse = Case::new("coarse_third_rival_tie", 2, 3 * H + 7, false);
    coarse.scores.fill(-500);
    coarse.scores[3] = -200;
    coarse.scores[4] = -90; // The partner's group loses to a third group.
    coarse.scores[5] = -40;
    coarse.scores[6] = -40;
    coarse.rival = 5;
    coarse.loss = 416;
    coarse.gradient[3] = -GAIN;
    coarse.gradient[5] = GAIN;

    let mut fine = Case::new("fine_bos_at_permuted_slot", 2, 3 * H + 7, true);
    fine.scores[2] = 20_000;
    fine.scores[6] = 100;
    fine.scores[7] = 100; // Native tie goes to the earlier admissible slot.
    fine.scores[8] = 100;
    fine.rival = 6;
    fine.loss = 256;
    fine.gradient[7] = -GAIN;
    fine.gradient[6] = GAIN;

    let mut other_cell = Case::new("fine_same_index_as_bos_in_other_cell", 2, 4 * H + 9, true);
    other_cell.scores[2] = 400;
    other_cell.scores[9] = 600; // Already ahead, but by less than the margin.
    other_cell.rival = 2;
    other_cell.loss = 56;
    other_cell.gradient[9] = -GAIN;
    other_cell.gradient[2] = GAIN;

    let mut exact_margin = Case::new("zero_hinge_at_margin", 2, 3 * H + 7, true);
    exact_margin.scores[2] = 32_000;
    exact_margin.scores[7] = 256;
    exact_margin.rival = 0;

    let mut inactive = Case::new("inactive_beyond_margin", 2, 4 * H + 9, false);
    inactive.scores[4] = 257;
    inactive.rival = 0;

    let mut masked = Case::new("mask_zero_skips_active_candidate", 0, 3 * H + 7, true);
    masked.scores[7] = -400;

    let mut stock = Case::new("mask_one_preserves_hb64", 1, 3 * H + 7, false);
    stock.scores[3] = 32512;
    stock.scores[5] = 64;
    stock.gradient[3] = -16384;
    stock.gradient[5] = 64;
    stock.loss = 64;

    vec![
        coarse,
        fine,
        other_cell,
        exact_margin,
        inactive,
        masked,
        stock,
    ]
}

fn check_head_cases(engine: &CudaV4ButterflyEngine) -> Result<Vec<Value>, String> {
    let cases = head_cases();
    let scores: Vec<_> = cases.iter().flat_map(|case| case.scores).collect();
    let args: Vec<_> = cases.iter().flat_map(|case| case.args).collect();
    let module = engine
        .ctx
        .load_module(Ptx::from_binary(gpu::INT_V4_CUBIN_BYTES.to_vec()))
        .map_err(error)?;
    let function = module
        .load_function("bfy_v4_opening_witness")
        .map_err(error)?;
    let stream = &engine.stream;
    let d_scores = stream.clone_htod(&scores).map_err(error)?;
    let d_args = stream.clone_htod(&args).map_err(error)?;
    let mut d_witness = stream
        .alloc_zeros::<i32>((H + 1) * cases.len())
        .map_err(error)?;
    let mut d_loss = stream.alloc_zeros::<u64>(cases.len()).map_err(error)?;
    let mut launch = stream.launch_builder(&function);
    launch
        .arg(&d_scores)
        .arg(&d_args)
        .arg(&mut d_witness)
        .arg(&mut d_loss);
    // One thread per case. The kernel writes exactly H gradient words and
    // one rival and loss for each block into the buffers allocated above.
    unsafe {
        launch.launch(LaunchConfig {
            grid_dim: (cases.len() as u32, 1, 1),
            block_dim: (1, 1, 1),
            shared_mem_bytes: 0,
        })
    }
    .map_err(error)?;
    let witness = stream.clone_dtoh(&d_witness).map_err(error)?;
    let losses = stream.clone_dtoh(&d_loss).map_err(error)?;

    let mut report = Vec::with_capacity(cases.len());
    for (i, case) in cases.iter().enumerate() {
        let gradient = &witness[i * H..(i + 1) * H];
        let rival = witness[cases.len() * H + i] as usize;
        check(
            gradient == case.gradient && rival == case.rival && losses[i] == case.loss,
            format!(
                "physical {}: loss {}, rival {rival}, gradient {gradient:?}",
                case.name, losses[i]
            ),
        )?;
        let slot = case.args[1] as usize;
        let head = if case.args[3] == 0 { "coarse" } else { "fine" };
        report.push(json!({
            "case": case.name, "mask": case.args[0], "head": head,
            "target_slot": slot, "bos_slot": case.args[2],
            "target_row": if head == "coarse" { slot / H } else { slot % H },
            "rival_row": (rival < H).then_some(rival),
            "scores_q15": case.scores.as_slice(), "loss_q15": losses[i],
            "signed_gradients_q15": gradient,
        }));
    }
    Ok(report)
}

const INPUTS: [u16; 2] = [11, 12];
const TARGETS: [u16; 2] = [21, 22];
const PRIOR: [[u16; 2]; 2] = [[31, 32], [33, 34]];
const DIRTY: u16 = 41;
const ROW: usize = 6;
const LR_Q8: i32 = 128;
const EPS: u64 = 1;
const TARGET_SLOTS: [usize; 2] = [3 * H + 7, 4 * H + 9];
const COARSE_RIVALS: [usize; 2] = [5, 6];
const FINE_RIVALS: [usize; 2] = [3 * H + 6, 4 * H + 8];

fn planted_model() -> Result<ButterflyV4Model, String> {
    let cfg = ButterflyV4Config {
        vocab: HIER_VOCAB,
        dim: 32,
        layers: 2,
        reglu_branches: 2,
        pkm_heads: 4,
        pkm_sub_keys: 4,
        loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
        seed: 4390,
    };
    let mut model = ButterflyV4Model::new(cfg).map_err(error)?;
    let mut perm: Vec<_> = (0..HIER_VOCAB as u16).collect();
    perm.swap(0, BOS_SLOT);
    for (target, slot) in TARGETS.into_iter().zip(TARGET_SLOTS) {
        perm.swap(usize::from(target), slot);
    }
    model.set_vocab_perm(perm).map_err(error)?;
    model.embeddings.fill(0);
    model.readout_emb.fill(0);
    model.coarse_centroids.fill(0);
    model.head_proj_coarse.diag_q12.fill(0);
    model.head_proj_fine.diag_q12.fill(0);
    for layer in &mut model.layers {
        layer.attn_b_in.shears.fill(0);
        layer.rotor_out.diag_q12.fill(0);
        layer.key_out.diag_q12.fill(0);
        layer.query_out.diag_q12.fill(0);
        layer.value_out.diag_q12.fill(512);
        layer.value_out.b_out.shears.fill(0);
        for projection in &mut layer.ffn_out {
            projection.diag_q12.fill(0);
        }
        layer.pkm.values.fill(0);
    }
    let mut write_feature = |token: u16, feature: usize, magnitude: i16| {
        let slot = usize::from(model.vocab_perm[usize::from(token)]);
        // The Walsh transform maps this signed pattern to a single coordinate.
        for d in 0..cfg.dim {
            let sign = if (d & feature).count_ones().is_multiple_of(2) {
                1
            } else {
                -1
            };
            model.embeddings[slot * cfg.dim + d] = sign * magnitude;
        }
    };
    write_feature(DIRTY, 4, 4096);
    for (side, input) in INPUTS.into_iter().enumerate() {
        write_feature(input, side, 16384);
        write_feature(PRIOR[side][0], side + 2, 4096);
        write_feature(PRIOR[side][1], side + 2, 8192);
        model.coarse_centroids[COARSE_RIVALS[side] * cfg.dim + side] = 65;
        model.coarse_centroids[COARSE_RIVALS[side] * cfg.dim + side + 2] = 1024;
        model.readout_emb[FINE_RIVALS[side] * cfg.dim + side] = 65;
        model.readout_emb[FINE_RIVALS[side] * cfg.dim + side + 2] = 1024;
    }
    model.readout_emb[BOS_SLOT * cfg.dim] = 32767;
    Ok(model)
}

fn reference_prefix(
    model: &ButterflyV4Model,
    prefix: &[u16],
) -> Result<
    (
        ButterflyV4StepOutput,
        uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Session,
    ),
    String,
> {
    let (&last, previous) = prefix.split_last().ok_or("empty finite prefix")?;
    let mut state = model.new_session();
    for &id in previous {
        if id == 0 {
            state.reset();
        }
        model.step(id, &mut state).map_err(error)?;
    }
    Ok((model.step(last, &mut state).map_err(error)?, state))
}

fn score(hidden: &[i32], weights: &[i16]) -> i32 {
    let shift = ButterflyV4Model::head_dot_shift(hidden.len());
    let sum: i64 = hidden
        .iter()
        .zip(weights)
        .map(|(&h, &w)| i64::from(h) * i64::from(w))
        .sum();
    (((sum + (1i64 << (shift - 1))) >> shift) as i32).clamp(-ACT_CLAMP, ACT_CLAMP)
}

fn planted_margin(
    model: &ButterflyV4Model,
    output: &ButterflyV4StepOutput,
    side: usize,
) -> [i32; 2] {
    let dim = model.cfg.dim;
    let row = |slot: usize| &model.readout_emb[slot * dim..(slot + 1) * dim];
    let fine = &output.hidden_fine_q15;
    [
        output.coarse_scores[TARGET_SLOTS[side] / H] - output.coarse_scores[COARSE_RIVALS[side]],
        score(fine, row(TARGET_SLOTS[side])) - score(fine, row(FINE_RIVALS[side])),
    ]
}

fn check_full_update(
    engine: &mut CudaV4ButterflyEngine,
    mut model: ButterflyV4Model,
) -> Result<Value, String> {
    let tokens = [
        DIRTY,
        0,
        PRIOR[0][0],
        PRIOR[0][1],
        INPUTS[0],
        TARGETS[0],
        DIRTY,
        0,
        PRIOR[1][0],
        PRIOR[1][1],
        INPUTS[1],
        TARGETS[1],
    ];
    let lengths = [ROW as u32; 2];
    let mut stock_mask = [0; 2 * ROW];
    let mut opening_mask = [0; 2 * ROW];
    for index in [ROW - 1, 2 * ROW - 1] {
        stock_mask[index] = 1;
        opening_mask[index] = 2;
    }
    let dims = model.cfg.dim;
    let mut adam = ButterflyV4AdamState::zeros(model.cfg);
    let base = FlatV4AdamWBuffers::pack(&model, &adam);
    engine.zero_grads()?;
    engine.reset_stream_states()?;
    check(
        engine.accumulate_batch(&tokens, &[0; 2 * ROW], &lengths, ROW, true, 0)? == (0, 0)
            && engine.download_grads()?.iter().all(|&x| x == 0),
        "mask-zero training wrote a gradient",
    )?;

    engine.reset_stream_states()?;
    let stock = engine.accumulate_batch(&tokens, &stock_mask, &lengths, ROW, true, 0)?;
    let mut stock_grad = ButterflyV4Grad::zeros(model.cfg);
    let mut stock_loss = 0u128;
    for row in tokens.chunks_exact(ROW) {
        let mut state = model.new_session();
        let (loss, count) = model
            .accumulate_sequence_grad_with_state(
                row,
                &stock_mask[..ROW],
                &mut state.carry,
                &mut state.shift_hist,
                true,
                0,
                &mut stock_grad,
            )
            .map_err(error)?;
        check(count == 1, "portable mask-one supervision miss")?;
        stock_loss += u128::from(loss);
    }
    check(
        stock == (stock_loss, 2)
            && engine.download_grads()? == FlatV4AdamWBuffers::pack_grad(&model, &stock_grad),
        "mask-one physical gradient differs from stock portable V4",
    )?;

    let mut expected_carry = Vec::new();
    let mut expected_shift = Vec::new();
    let mut expected = ButterflyV4Grad::zeros(model.cfg);
    let mut before = Vec::new();
    let mut expected_loss = 0u128;
    for (side, row) in tokens.chunks_exact(ROW).enumerate() {
        let (output, state) = reference_prefix(&model, &row[..ROW - 1])?;
        let (short_output, _) = reference_prefix(&model, &[0, INPUTS[side]])?;
        check(
            state.carry.iter().flatten().any(|&x| x != 0)
                && state.shift_hist.iter().flatten().any(|&x| x != 0)
                && output.hidden_coarse_q15 != short_output.hidden_coarse_q15,
            "real masked prior tokens failed to influence the planted opening state",
        )?;
        expected_carry.extend(state.carry.into_iter().flatten());
        expected_shift.extend(state.shift_hist.into_iter().flatten());
        let margins = planted_margin(&model, &output, side);
        check(
            output.hidden_coarse_q15.iter().enumerate().all(|(d, &h)| {
                if d == side || d == side + 2 {
                    h > 0
                } else {
                    h == 0
                }
            }) && output.hidden_coarse_q15 == output.hidden_fine_q15
                && margins.iter().all(|&margin| margin < 0),
            "planted features or active rivals were lost",
        )?;
        let shift = ButterflyV4Model::head_dot_shift(dims);
        for (field, h, target, rival) in [
            (
                &mut expected.g_coarse_centroids,
                &output.hidden_coarse_q15,
                TARGET_SLOTS[side] / H,
                COARSE_RIVALS[side],
            ),
            (
                &mut expected.g_readout_emb,
                &output.hidden_fine_q15,
                TARGET_SLOTS[side],
                FINE_RIVALS[side],
            ),
        ] {
            for (row, gradient) in [(target, -GAIN), (rival, GAIN)] {
                for (coordinate, &hidden) in h.iter().enumerate() {
                    field[row * dims + coordinate] =
                        (i64::from(hidden) * i64::from(gradient) + (1i64 << (shift - 1))) >> shift;
                }
            }
        }
        expected_loss += margins
            .iter()
            .map(|&m| (MARGIN - i64::from(m)) as u128)
            .sum::<u128>();
        before.push(margins);
    }

    engine.zero_grads()?;
    engine.reset_stream_states()?;
    let loss = engine.accumulate_batch(&tokens, &opening_mask, &lengths, ROW, true, 0)?;
    check(
        loss == (expected_loss, 2),
        format!("active physical loss/support {loss:?} expected ({expected_loss}, 2)"),
    )?;
    let actual = engine.download_grads()?;
    let oracle = FlatV4AdamWBuffers::pack_grad(&model, &expected);
    let (carry, shift) = engine.download_carry_and_shift()?;
    check(
        carry == expected_carry && shift == expected_shift,
        "planted carry/history differs from portable V4",
    )?;
    for head in [1, 2] {
        // Untied readout embeddings and coarse centroids.
        let start = base.slices.offsets[head] as usize;
        let end = start + base.slices.lens[head] as usize;
        check(
            actual[start..end] == oracle[start..end],
            format!("signed physical gradient mismatch in head slice {head}"),
        )?;
    }

    let embedding_delta = |id: u16| {
        let slot = usize::from(model.vocab_perm[usize::from(id)]);
        actual[slot * dims..(slot + 1) * dims]
            .iter()
            .filter(|&&v| v != 0)
            .count()
    };
    let prior_embedding_words = PRIOR.map(|ids| ids.map(embedding_delta));
    check(
        prior_embedding_words.iter().flatten().all(|&n| n > 0)
            && embedding_delta(DIRTY) == 0
            && TARGETS.map(embedding_delta) == [0, 0],
        format!(
            "early transition or BOS gradient cut failed: prior {prior_embedding_words:?}, dirty {}, target {:?}",
            embedding_delta(DIRTY),
            TARGETS.map(embedding_delta)
        ),
    )?;

    let mut exchanged = tokens;
    exchanged.swap(ROW - 1, 2 * ROW - 1);
    engine.zero_grads()?;
    engine.reset_stream_states()?;
    check(
        engine
            .accumulate_batch(&exchanged, &opening_mask, &lengths, ROW, true, 0)?
            .1
            == 2
            && engine.download_carry_and_shift()? == (carry.clone(), shift.clone())
            && engine.download_grads()? != actual,
        "target exchange touched causal state or failed to change the training gradient",
    )?;

    engine.reset_stream_states()?;
    check(
        engine.accumulate_batch(&tokens, &[0; 2 * ROW], &lengths, ROW, false, 0)? == (0, 0)
            && engine.download_carry_and_shift()? != (carry, shift),
        "dirty prelude failed to distinguish the explicit BOS reset",
    )?;

    engine.zero_grads()?;
    engine.reset_stream_states()?;
    check(
        engine.accumulate_batch(&tokens, &opening_mask, &lengths, ROW, true, 0)? == loss
            && engine.download_grads()? == actual,
        "restaged opening gradient changed",
    )?;

    engine.apply_adamw_step(4390, LR_Q8, 0, EPS, true, true)?;
    engine.download_into(&mut model, &mut adam)?;
    model.step = model.step.checked_add(1).ok_or("finite step overflow")?;
    let changed = FlatV4AdamWBuffers::pack(&model, &adam);
    let moved = changed
        .weights
        .iter()
        .zip(&base.weights)
        .filter(|(a, b)| a != b)
        .count();
    let cold = ButterflyV4Model::from_bytes(&model.to_bytes()).map_err(error)?;
    check(
        cold == model && cold.step == 1 && cold.vocab_perm[0] as usize == BOS_SLOT,
        "physical artifact failed exact reload or changed permutation",
    )?;
    let prepared = ButterflyV4Prepared::from_model(&cold).map_err(error)?;
    let (_, physical) =
        engine.eval_records(&tokens, &stock_mask, &[0, ROW as u64], &lengths, true)?;
    let mut sides = Vec::new();
    for (side, row) in tokens.chunks_exact(ROW).enumerate() {
        let input = INPUTS[side];
        let (output, _) = reference_prefix(&cold, &row[..ROW - 1])?;
        let mut state = prepared.new_session();
        let mut prepared_id = 0;
        for &token in &row[1..ROW - 1] {
            prepared_id = prepared.step_greedy(token, &mut state).map_err(error)?;
        }
        check(
            output.greedy_token == prepared_id && prepared_id == physical[(side + 1) * ROW - 1],
            format!("side {side} cold prepared/physical writer mismatch"),
        )?;
        let after = planted_margin(&cold, &output, side);
        check(
            after.iter().zip(before[side]).all(|(&a, b)| a > b),
            format!(
                "side {side} did not improve both margins: {:?} -> {after:?}",
                before[side]
            ),
        )?;
        let mut movements = Vec::new();
        for (head, target, rival) in [
            (1, TARGET_SLOTS[side], FINE_RIVALS[side]),
            (2, TARGET_SLOTS[side] / H, COARSE_RIVALS[side]),
        ] {
            let start = base.slices.offsets[head] as usize;
            let target = start + target * dims + side;
            let rival = start + rival * dims + side;
            check(
                changed.weights[target] >= base.weights[target]
                    && changed.weights[rival] <= base.weights[rival]
                    && changed.adam_m[target] < 0
                    && changed.adam_m[rival] > 0
                    && changed.adam_v[target] > 0
                    && changed.adam_v[rival] > 0,
                format!("side {side} optimizer movement incorrect in head slice {head}"),
            )?;
            movements.push(json!({
                "head": if head == 1 { "fine" } else { "coarse" },
                "target_gradient": actual[target], "rival_gradient": actual[rival],
                "target_weights": [base.weights[target], changed.weights[target]],
                "rival_weights": [base.weights[rival], changed.weights[rival]],
                "target_moment": changed.adam_m[target], "rival_moment": changed.adam_m[rival],
            }));
        }
        sides.push(json!({"input_id": input, "target_id": TARGETS[side], "native_first_id": prepared_id,
            "coarse_fine_margin_before": before[side], "coarse_fine_margin_after": after, "movement": movements}));
    }
    Ok(
        json!({"supervised": loss.1, "loss_q15": loss.0, "step": cold.step, "changed_weights": moved,
        "full_head_gradient_match": true, "carry_shift_replay_match": true, "cold_writer_match": true,
        "masked_gradient_zero": true, "stock_gradient_match": true,
        "registered_optimizer": {"lr_q8": LR_Q8, "epsilon": EPS, "rounding_key": 4390},
        "prefix_causality": {"prior_embedding_gradient_words": prior_embedding_words, "dirty_embedding_gradient_words": 0,
            "supervised_tail_embedding_gradient_words": [0, 0], "dirty_prelude_changes_unreset_state": true,
            "exchanged_labels_preserve_carry_and_shift": true, "exchanged_labels_change_gradient": true}, "sides": sides}),
    )
}

pub fn finite() -> Result<Value, String> {
    let model = planted_model()?;
    let adam = ButterflyV4AdamState::zeros(model.cfg);
    let mut engine = CudaV4ButterflyEngine::new(&model, &adam, 2, ROW - 1)?;
    let cases = check_head_cases(&engine)?;
    let update = check_full_update(&mut engine, model)?;
    Ok(
        json!({"schema": "uor-r4.4390-physical-finite/1", "margin_q15": MARGIN,
        "gain_q15": GAIN, "head_cases": cases, "optimizer_and_replay": update}),
    )
}
