use crate::{
    Result,
    backend::{FlatV4AdamWBuffers, gpu::CudaV4ButterflyEngine},
    plan::{
        EOS, EOS_SHIFT, EPSILON, LR_Q8, Prepared, STRIDE, WEIGHT_DECAY_SHIFT, optimizer_seed,
        require, sha,
    },
};
use serde_json::{Value, json};
use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4AdamState;

struct Witness {
    loss: u128,
    gradient: Vec<i64>,
    state: (Vec<i32>, Vec<i32>),
    updated: FlatV4AdamWBuffers,
}

fn measure(prepared: &Prepared, target: u16) -> Result<Witness> {
    let model = &prepared.parent;
    let mut updated = model.clone();
    let mut adam = ButterflyV4AdamState::zeros(model.cfg);
    let mut device = CudaV4ButterflyEngine::new(model, &adam, 2, STRIDE - 1)?;
    let pair = &prepared.pairs[0];
    let mut tokens = vec![0; 2 * STRIDE];
    let mut mask = vec![0; 2 * STRIDE];
    let lengths = std::array::from_fn::<_, 2, _>(|lane| {
        let row = pair.rows()[lane];
        let offset = lane * STRIDE;
        let opening = offset + row.prefix.len();
        tokens[offset..opening].copy_from_slice(&row.prefix);
        tokens[opening] = row.expected[0];
        tokens[opening + 1] = target;
        mask[opening + 1] = 1;
        (row.prefix.len() + 2) as u32
    });

    device.reset_stream_states()?;
    device.zero_grads()?;
    let (loss, support) =
        device.accumulate_batch(&tokens, &mask, &lengths, STRIDE, true, EOS_SHIFT)?;
    require(
        support == 2,
        "terminal-only finality target support differs",
    )?;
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
    device.download_into(&mut updated, &mut adam)?;
    Ok(Witness {
        loss,
        gradient,
        state,
        updated: FlatV4AdamWBuffers::pack(&updated, &adam),
    })
}

fn changed<T: PartialEq>(left: &[T], right: &[T]) -> usize {
    left.iter().zip(right).filter(|(a, b)| a != b).count()
}

pub fn run(prepared: &Prepared) -> Result<Value> {
    let pair = &prepared.pairs[0];
    let descriptor = pair.b.expected[1];
    let stop = measure(prepared, EOS)?;
    let continue_reply = measure(prepared, descriptor)?;
    let differences = [
        changed(&stop.gradient, &continue_reply.gradient),
        changed(&stop.updated.weights, &continue_reply.updated.weights),
        changed(&stop.updated.adam_m, &continue_reply.updated.adam_m),
        changed(&stop.updated.adam_v, &continue_reply.updated.adam_v),
    ];
    require(
        stop.state == continue_reply.state && differences.iter().all(|&n| n > 0),
        "terminal-only target swap failed the causal-state or update intervention",
    )?;
    let digest = |words: &[i32]| {
        sha(&words
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .collect::<Vec<_>>())
    };
    Ok(json!({
        "schema": "uor-r4.4401-target-only/1",
        "plan_sha256": prepared.sha256,
        "pair": pair.pair,
        "row_ids": pair.rows().map(|row| row.id),
        "causal_lengths": pair.rows().map(|row| row.prefix.len() + 1),
        "opening_original_id": pair.a.expected[0],
        "target_original_ids": [EOS, descriptor],
        "supervised_targets_per_intervention": 2,
        "loss_q15": [stop.loss, continue_reply.loss],
        "carry_shift_identical": true,
        "carry_i32le_sha256": digest(&stop.state.0),
        "shift_i32le_sha256": digest(&stop.state.1),
        "gradient_words": differences[0],
        "weight_words": differences[1],
        "first_moment_words": differences[2],
        "second_moment_words": differences[3],
    }))
}
