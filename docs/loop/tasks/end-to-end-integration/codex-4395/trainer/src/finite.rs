//! Finite native oracle for the unmodified production kernel.
use crate::{
    Result,
    backend::{FlatV4AdamWBuffers, gpu::CudaV4ButterflyEngine},
    plan::{EOS_SHIFT, EPSILON, LR_Q8, WEIGHT_DECAY_SHIFT, optimizer_seed, require},
};
use serde_json::{Value, json};
use uor_r4_native_vector::{
    butterfly_rotor::{HIER_COARSE, HIER_VOCAB, LossKind},
    butterfly_rotor_v4::{
        ButterflyV4AdamState, ButterflyV4Config, ButterflyV4Grad, ButterflyV4Model,
        ButterflyV4Prepared,
    },
};

const H: usize = HIER_COARSE;
const INPUTS: [u16; 2] = [11, 12];
const TARGETS: [u16; 2] = [21, 22];
const PRIOR: [[u16; 2]; 2] = [[31, 32], [33, 34]];
const DIRTY: u16 = 41;
const TARGET_SLOTS: [usize; 2] = [3 * H + 7, 4 * H + 9];
const COARSE_RIVALS: [usize; 2] = [5, 6];
const FINE_RIVALS: [usize; 2] = [3 * H + 6, 4 * H + 8];
const BOS_SLOT: usize = 3 * H + 2;

pub(crate) fn planted_model() -> Result<ButterflyV4Model> {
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
    let mut model = ButterflyV4Model::new(cfg)?;
    let mut perm: Vec<_> = (0..HIER_VOCAB as u16).collect();
    perm.swap(0, BOS_SLOT);
    perm.swap(1, 2 * H + 5);
    for (target, slot) in TARGETS.into_iter().zip(TARGET_SLOTS) {
        perm.swap(usize::from(target), slot);
    }
    model.set_vocab_perm(perm)?;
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
    write_feature(TARGETS[0], 5, 4096);
    write_feature(TARGETS[1], 6, 8192);
    write_feature(51, 7, 4096);
    model.coarse_centroids[2 * cfg.dim + 5] = 4096;
    model.readout_emb[(2 * H + 5) * cfg.dim + 5] = 4096;
    model.readout_emb[(2 * H + 5) * cfg.dim + 6] = 4096;
    model.readout_emb[BOS_SLOT * cfg.dim] = 32767;
    Ok(model)
}

const STRIDE: usize = 8;
pub(crate) const LENGTHS: [u32; 2] = [7, 8];
pub(crate) const TOKENS: [u16; 2 * STRIDE] = [
    DIRTY,
    0,
    PRIOR[0][0],
    PRIOR[0][1],
    INPUTS[0],
    TARGETS[0],
    1,
    0,
    DIRTY,
    0,
    PRIOR[1][0],
    PRIOR[1][1],
    INPUTS[1],
    TARGETS[1],
    51,
    1,
];
pub(crate) const MASK: [u8; 2 * STRIDE] = [0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1];
const STEPS: usize = 3;

struct Reference {
    loss: (u128, u64),
    carry: Vec<i32>,
    shift: Vec<i32>,
    gradient: ButterflyV4Grad,
}

fn portable_batch(model: &ButterflyV4Model, eos_shift: u32) -> Result<Reference> {
    let mut loss = (0, 0);
    let mut carry = Vec::new();
    let mut shift = Vec::new();
    let mut gradient = ButterflyV4Grad::zeros(model.cfg);
    for (lane, length) in LENGTHS.into_iter().enumerate() {
        let start = lane * STRIDE;
        let end = start + length as usize;
        let mut state = model.new_session();
        let (lane_loss, support) = model.accumulate_sequence_grad_with_state(
            &TOKENS[start..end],
            &MASK[start..end],
            &mut state.carry,
            &mut state.shift_hist,
            true,
            eos_shift,
            &mut gradient,
        )?;
        loss.0 += u128::from(lane_loss);
        loss.1 += support;
        carry.extend(state.carry.into_iter().flatten());
        shift.extend(state.shift_hist.into_iter().flatten());
    }
    Ok(Reference {
        loss,
        carry,
        shift,
        gradient,
    })
}

pub(crate) struct UpdateWitness {
    pub(crate) loss_q15: u128,
    pub(crate) support: u64,
    pub(crate) gradient: Vec<i64>,
    pub(crate) updated: FlatV4AdamWBuffers,
    pub(crate) state: (Vec<i32>, Vec<i32>),
}

// Each intervention starts a new engine at the same parameter and moment words.
pub(crate) fn witness(
    model: &ButterflyV4Model,
    tokens: &[u16],
    mask: &[u8],
    lengths: &[u32],
    eos_shift: u32,
) -> Result<UpdateWitness> {
    let mut updated = model.clone();
    let mut moments = ButterflyV4AdamState::zeros(model.cfg);
    let mut device = CudaV4ButterflyEngine::new(model, &moments, 2, STRIDE - 1)?;
    device.reset_stream_states()?;
    device.zero_grads()?;
    let (loss_q15, support) =
        device.accumulate_batch(tokens, mask, lengths, STRIDE, true, eos_shift)?;
    let gradient = device.download_grads()?;
    let state = device.download_carry_and_shift()?;
    device.apply_adamw_step(
        optimizer_seed(model.step + 1),
        LR_Q8,
        WEIGHT_DECAY_SHIFT,
        EPSILON,
        true,
        true,
    )?;
    device.download_into(&mut updated, &mut moments)?;
    Ok(UpdateWitness {
        loss_q15,
        support,
        gradient,
        updated: FlatV4AdamWBuffers::pack(&updated, &moments),
        state,
    })
}

pub(crate) fn changed<T: PartialEq>(left: &[T], right: &[T]) -> usize {
    left.iter().zip(right).filter(|(a, b)| a != b).count()
}

fn later_target_check(model: &ButterflyV4Model) -> Result<Value> {
    // Both first reply tokens and all prompt words stay fixed. Lane 1 has
    // a second content token at 6 followed by its own EOS at 7.
    let mut alternative = TOKENS;
    alternative[STRIDE + 6] = TARGETS[0];
    let full = witness(model, &TOKENS, &MASK, &LENGTHS, EOS_SHIFT)?;
    let alt = witness(model, &alternative, &MASK, &LENGTHS, EOS_SHIFT)?;
    let mut no_eos = MASK;
    no_eos[6] = 0;
    no_eos[STRIDE + 7] = 0;
    let content = witness(model, &TOKENS, &no_eos, &LENGTHS, EOS_SHIFT)?;
    let mut openings = [0; 2 * STRIDE];
    openings[5] = 1;
    openings[STRIDE + 5] = 1;
    let first = witness(model, &TOKENS, &openings, &LENGTHS, EOS_SHIFT)?;
    let first_alt = witness(model, &alternative, &openings, &LENGTHS, EOS_SHIFT)?;
    require(
        [
            full.support,
            alt.support,
            content.support,
            first.support,
            first_alt.support,
        ] == [5, 5, 3, 2, 2],
        "wrong target support under finite intervention",
    )?;
    require(
        first.gradient == first_alt.gradient
            && first.updated.weights == first_alt.updated.weights
            && first.updated.adam_m == first_alt.updated.adam_m
            && first.updated.adam_v == first_alt.updated.adam_v,
        "a masked later target changed the opening-only update",
    )?;
    require(
        full.state != alt.state && full.state == content.state,
        "causal state failed the changed-input or constant-input EOS-mask control",
    )?;
    let differences = |base: &UpdateWitness, other: &UpdateWitness| -> Result<Value> {
        let grad = changed(&base.gradient, &other.gradient);
        let weights = changed(&base.updated.weights, &other.updated.weights);
        let first_moment = changed(&base.updated.adam_m, &other.updated.adam_m);
        let second_moment = changed(&base.updated.adam_v, &other.updated.adam_v);
        require(
            grad > 0 && weights > 0 && first_moment > 0,
            "later supervision did not change gradients, applied weights and first moments",
        )?;
        Ok(json!({"gradient_words":grad, "weight_words":weights,
          "first_moment_words":first_moment, "second_moment_words":second_moment}))
    };
    // The differing ID is now a label only. Neither engine feeds it back.
    let truncated = [LENGTHS[0], LENGTHS[1] - 1];
    let target = witness(model, &TOKENS, &MASK, &truncated, EOS_SHIFT)?;
    let target_alt = witness(model, &alternative, &MASK, &truncated, EOS_SHIFT)?;
    require(
        target.support == 4 && target_alt.support == 4 && target.state == target_alt.state,
        "changed final label affected its causal history",
    )?;
    Ok(
        json!({"changed_interior":differences(&full, &alt)?, "removed_eos":differences(&full, &content)?,
        "label_only":differences(&target, &target_alt)?, "label_only_state_identical":true,
        "opening_only_identical":true, "changed_input_state_distinct":true,
        "eos_mask_only_state_identical":true}),
    )
}

pub fn run() -> Result<Value> {
    Ok(run_with_shift(EOS_SHIFT)?.0)
}

pub(crate) fn run_with_shift(eos_shift: u32) -> Result<(Value, FlatV4AdamWBuffers)> {
    let mut model = planted_model()?;
    let later_targets = later_target_check(&model)?;
    let mut adam = ButterflyV4AdamState::zeros(model.cfg);
    let mut engine = CudaV4ButterflyEngine::new(&model, &adam, 2, STRIDE - 1)?;
    require(
        engine.accumulate_batch(&TOKENS, &[0; 2 * STRIDE], &LENGTHS, STRIDE, true, eos_shift)?
            == (0, 0)
            && engine.download_grads()?.iter().all(|&g| g == 0),
        "zero-mask production kernel wrote loss or gradient",
    )?;
    let mut evidence = Vec::with_capacity(STEPS);
    for _ in 0..STEPS {
        let unboosted = portable_batch(&model, 0)?;
        let oracle = portable_batch(&model, eos_shift)?;
        let step = model.step + 1;
        let seed = optimizer_seed(step);
        engine.reset_stream_states()?;
        engine.zero_grads()?;
        let loss = engine.accumulate_batch(&TOKENS, &MASK, &LENGTHS, STRIDE, true, eos_shift)?;
        let actual = engine.download_grads()?;
        let native_gradients = FlatV4AdamWBuffers::pack_grad(&model, &oracle.gradient);
        let (carry, shift) = engine.download_carry_and_shift()?;
        require(
            loss == oracle.loss
                && loss.1 == 5
                && if eos_shift == 0 {
                    loss.0 == unboosted.loss.0
                } else {
                    loss.0 > unboosted.loss.0
                }
                && oracle.carry == carry
                && oracle.shift == shift
                && actual == native_gradients,
            "stock device loss, signed gradient, EOS boost, support or replay differs from portable V4",
        )?;
        let embedding_has_credit = |id: u16| {
            let start = usize::from(model.vocab_perm[usize::from(id)]) * model.cfg.dim;
            actual[start..start + model.cfg.dim].iter().any(|&g| g != 0)
        };
        require(
            PRIOR
                .into_iter()
                .all(|ids| ids.into_iter().any(embedding_has_credit))
                && TARGETS.into_iter().any(embedding_has_credit)
                && !embedding_has_credit(DIRTY)
                && !embedding_has_credit(1),
            "full-reply reverse credit, BOS reset or EOS-target placement failed",
        )?;
        model.apply_adamw_step(
            &oracle.gradient,
            &mut adam,
            LR_Q8,
            WEIGHT_DECAY_SHIFT,
            EPSILON,
            true,
            true,
            seed,
        );
        engine.apply_adamw_step(seed, LR_Q8, WEIGHT_DECAY_SHIFT, EPSILON, true, true)?;
        let mut device_model = model.clone();
        let mut device_adam = adam.clone();
        engine.download_into(&mut device_model, &mut device_adam)?;
        let device_flat = FlatV4AdamWBuffers::pack(&device_model, &device_adam);
        let native_flat = FlatV4AdamWBuffers::pack(&model, &adam);
        require(
            device_model == model
                && device_flat.adam_m == native_flat.adam_m
                && device_flat.adam_v == native_flat.adam_v,
            "native optimizer does not match physical parameter words and moments",
        )?;
        let cold = ButterflyV4Model::from_bytes(&device_model.to_bytes())?;
        require(
            cold == model,
            "stock checkpoint could not be reloaded exactly",
        )?;
        let prepared = ButterflyV4Prepared::from_model(&cold)?;
        let (_, physical_ids) =
            engine.eval_records(&TOKENS, &MASK, &[0, STRIDE as u64], &LENGTHS, true)?;
        let mut writer_positions = 0;
        let mut replay_boundaries = 0;
        for (lane, length) in LENGTHS.into_iter().enumerate() {
            let mut state = prepared.new_session();
            let mut reference = cold.new_session();
            let start = lane * STRIDE;
            // Skip deliberately dirty state before BOS; CUDA resets before this input.
            for at in start + 1..start + length as usize - 1 {
                let id = prepared.step_greedy(TOKENS[at], &mut state)?;
                let native = cold.step(TOKENS[at], &mut reference)?;
                require(
                    id == native.greedy_token
                        && state.carry == reference.carry
                        && state.shift_hist == reference.shift_hist
                        && state.tokens_seen == reference.tokens_seen,
                    "cold prepared writer differs from portable V4 at a causal replay boundary",
                )?;
                replay_boundaries += 1;
                if MASK[at + 1] != 0 {
                    require(id == physical_ids[at + 1], "stock writer ID parity failed")?;
                    writer_positions += 1;
                }
            }
        }
        require(writer_positions == 5, "wrong writer replay support")?;
        evidence.push(json!({
            "step": step, "rounding_key": seed, "supervised": loss.1, "eos_targets": 2,
            "loss_q15": loss.0, "unboosted_loss_q15": unboosted.loss.0,
            "gradient_words": actual.len(), "carry_words": carry.len(), "shift_words": shift.len(),
            "writer_positions": writer_positions, "cold_prepared_replay_boundaries": replay_boundaries,
        }));
    }
    let receipt = json!({
        "schema": "uor-r4.4395-physical-finite/1",
        "stock_full_gradient_and_optimizer_match": true,
        "later_target_check": later_targets,
        "stock_carry_shift_and_writer_match": true,
        "masked_prefix_reverse_credit": true,
        "eos_target_with_stock_shift": eos_shift,
        "steps": evidence,
    });
    Ok((receipt, FlatV4AdamWBuffers::pack(&model, &adam)))
}
