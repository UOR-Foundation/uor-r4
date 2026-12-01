//! Compare three consecutive physical paired updates to the typed integer
//! optimizer's reference update on the same CUDA head gradients.

use crate::Result;
use crate::device::{
    DIRTY, FlatV4AdamWBuffers, INPUTS, PRIOR, ROW, TARGETS, gpu::CudaV4ButterflyEngine,
    planted_model,
};
use crate::train::{EPSILON, LR_Q8, WEIGHT_DECAY_SHIFT, optimizer_seed};
use serde_json::{Value, json};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model,
};

pub(crate) const STEPS: usize = 3;

pub fn run() -> Result<Value> {
    let mut model = planted_model()?;
    let mut adam = ButterflyV4AdamState::zeros(model.cfg);
    let mut engine = CudaV4ButterflyEngine::new(&model, &adam, 2, ROW - 1)?;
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
    let mut mask = [0; 2 * ROW];
    mask[ROW - 1] = 2;
    mask[2 * ROW - 1] = 2;

    let mut steps = Vec::new();
    for _ in 0..STEPS {
        let before = FlatV4AdamWBuffers::pack(&model, &adam);
        let step = model.step + 1;
        let seed = optimizer_seed(step);
        engine.reset_stream_states()?;
        engine.zero_grads()?;
        let ((loss, count), work) =
            engine.accumulate_paired_batch(&tokens, &mask, &lengths, ROW, true, 0)?;
        if count != 2 || loss == 0 {
            return Err(
                format!("optimizer witness step {step} lacks paired loss and support").into(),
            );
        }
        let flat_gradient = engine.download_grads()?;
        let slice = |index: usize| {
            let start = before.slices.offsets[index] as usize;
            start..start + before.slices.lens[index] as usize
        };
        let fine = slice(1);
        let coarse = slice(2);
        let mut gradient = ButterflyV4Grad::zeros(model.cfg);
        gradient
            .g_readout_emb
            .copy_from_slice(&flat_gradient[fine.clone()]);
        gradient
            .g_coarse_centroids
            .copy_from_slice(&flat_gradient[coarse.clone()]);
        let mut reference_model = model.clone();
        let mut reference_adam = adam.clone();
        reference_model.apply_adamw_step(
            &gradient,
            &mut reference_adam,
            LR_Q8,
            WEIGHT_DECAY_SHIFT,
            EPSILON,
            true,
            true,
            seed,
        );
        let reference = FlatV4AdamWBuffers::pack(&reference_model, &reference_adam);

        engine.apply_adamw_step(seed, LR_Q8, WEIGHT_DECAY_SHIFT, EPSILON, true, true)?;
        engine.download_into(&mut model, &mut adam)?;
        model.step = step;
        let actual = FlatV4AdamWBuffers::pack(&model, &adam);
        let mut movements = Vec::new();
        for (head, range) in [("fine", fine), ("coarse", coarse)] {
            if actual.weights[range.clone()] != reference.weights[range.clone()]
                || actual.adam_m[range.clone()] != reference.adam_m[range.clone()]
                || actual.adam_v[range.clone()] != reference.adam_v[range.clone()]
            {
                return Err(
                    format!("optimizer witness step {step} {head} integer state mismatch").into(),
                );
            }
            let changed_weights = range
                .clone()
                .filter(|&i| before.weights[i] != actual.weights[i])
                .count();
            let changed_first_moments = range
                .clone()
                .filter(|&i| before.adam_m[i] != actual.adam_m[i])
                .count();
            let changed_second_moments = range
                .clone()
                .filter(|&i| before.adam_v[i] != actual.adam_v[i])
                .count();
            if changed_weights == 0 || changed_first_moments == 0 || changed_second_moments == 0 {
                return Err(format!(
                    "optimizer witness step {step} {head} lacked parameter or moment movement"
                )
                .into());
            }
            movements.push(json!({
                "head": head, "compared_words_per_field": range.len(),
                "changed_weights": changed_weights, "changed_first_moments": changed_first_moments,
                "changed_second_moments": changed_second_moments
            }));
        }
        let bytes = model.to_bytes();
        let readback = ButterflyV4Model::from_bytes(&bytes)?;
        if readback != model || readback.step != step {
            return Err(
                format!("optimizer witness step {step} failed integer artifact reload").into(),
            );
        }
        steps.push(json!({
            "step": step, "rounding_key": seed, "loss_q15": loss, "supervised": count,
            "paired_work": work, "head_state_changes": movements
        }));
    }
    Ok(json!({
        "schema": "uor-r4.4391-optimizer-witness/1",
        "consecutive_integer_updates": true,
        "oracle_scope": "bit-exact coarse and fine parameter words and moments using downloaded CUDA gradients and the typed V4 integer optimizer",
        "steps": steps
    }))
}
