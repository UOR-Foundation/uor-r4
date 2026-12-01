use super::{require, Result, Row, VOCAB};
use crate::backend::{CudaV3ButterflyEngine as Engine, FlatV3AdamWBuffers};
use uor_r4_native_vector::{
    butterfly_rotor::LossKind,
    butterfly_rotor_v3::{ButterflyV3AdamWState, ButterflyV3Config, ButterflyV3Model},
};

const DIM: usize = 512;
pub(crate) const LR_Q8: i32 = 512;
pub(crate) const WD_SHIFT: u32 = 19;
pub(crate) const EPS: u64 = 16;

pub(crate) fn update(engine: &mut Engine, step: u64) -> Result<()> {
    engine.apply_adamw_step(step, LR_Q8, WD_SHIFT, EPS, true, true)?;
    Ok(())
}

fn accumulate(engine: &mut Engine, row: &Row, mask: &[u8]) -> Result<(u128, u64)> {
    let len = u32::try_from(row.tokens.len())?;
    engine.zero_grads()?;
    Ok(engine.accumulate_batch(&row.tokens, mask, &[len], row.tokens.len(), true)?)
}

pub(crate) fn download(
    engine: &Engine,
    model: &ButterflyV3Model,
    step: u64,
) -> Result<(ButterflyV3Model, ButterflyV3AdamWState)> {
    let mut model = model.clone();
    let mut adam = model.new_adamw_state();
    engine.download_into(&mut model, &mut adam)?;
    model.step = step;
    Ok((model, adam))
}

fn synthetic_model() -> Result<ButterflyV3Model> {
    Ok(ButterflyV3Model::new(ButterflyV3Config {
        vocab: usize::from(VOCAB),
        dim: DIM,
        layers: 6,
        ffn_branches: 4,
        pkm_sub_keys: 64,
        pkm_key_dim: 32,
        loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
        seed: 4375,
    })?)
}

pub(crate) fn run(rows: &[Row; 2]) -> Result<()> {
    require(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1"),
        "requires CUDA_DISABLE_PTX_JIT=1",
    )?;
    let model = synthetic_model()?;
    let capacity = rows
        .iter()
        .map(|row| row.release)
        .max()
        .ok_or("empty rows")?;
    let mut device = Engine::new(&model, &model.new_adamw_state(), 1, capacity)?;
    require(
        device.ctx.name()? == "NVIDIA GeForce RTX 4090"
            && device.ctx.compute_capability()? == (8, 9),
        "requires Wick's physical RTX 4090 SM89",
    )?;

    for row in rows {
        row.check_mask(&row.mask)?;
        let measured = accumulate(&mut device, row, &row.mask)?;
        let mut reference = model.zero_grad();
        let expected =
            model.accumulate_sequence_grad(&row.tokens, &row.mask, &mut reference, true)?;
        require(
            measured == expected && measured.1 == 1,
            "release loss or label count mismatch",
        )?;
        require(
            device.download_grads()? == FlatV3AdamWBuffers::pack_grad(&model, &reference),
            "full release gradient differs from exact native reference",
        )?;
        let target = usize::from(model.vocab_perm[usize::from(row.tokens[row.release])]);
        let coarse = target / 64;
        require(
            reference.g_coarse[coarse * DIM..(coarse + 1) * DIM]
                .iter()
                .any(|&x| x != 0),
            "gold coarse row has no derivative",
        )?;
        let mut session = model.new_session();
        for &token in &row.tokens[..row.release] {
            model.step(token, &mut session)?;
        }
        // Fine rows not consumed via the input tape cannot acquire an input-embedding derivative.
        require(
            (coarse * 64..(coarse + 1) * 64).any(|slot| {
                !row.tokens[..row.release].contains(&model.vocab_inv[slot])
                    && reference.g_embeddings[slot * DIM..(slot + 1) * DIM]
                        .iter()
                        .any(|&x| x != 0)
            }),
            "gold-cell output-only fine row has no derivative",
        )?;
        require(
            accumulate(&mut device, row, &vec![0; row.mask.len()])? == (0, 0)
                && device.download_grads()?.iter().all(|&value| value == 0),
            "fully masked device negative contributed gradients",
        )?;
    }

    // Two synthetic finite transitions, with an exact restart between them.
    let first = &rows[0];
    accumulate(&mut device, first, &first.mask)?;
    let mut expected = model.clone();
    let mut expected_adam = model.new_adamw_state();
    let mut reference = model.zero_grad();
    model.accumulate_sequence_grad(&first.tokens, &first.mask, &mut reference, true)?;
    expected.apply_adamw_step(
        &reference,
        &mut expected_adam,
        LR_Q8,
        WD_SHIFT,
        EPS,
        true,
        true,
    );
    update(&mut device, expected.step)?;
    let (saved, saved_adam) = download(&device, &model, expected.step)?;
    let packed = FlatV3AdamWBuffers::pack(&saved, &saved_adam);
    let expected_flat = FlatV3AdamWBuffers::pack(&expected, &expected_adam);
    require(
        saved.to_bytes() == expected.to_bytes()
            && packed.adam_m == expected_flat.adam_m
            && packed.adam_v == expected_flat.adam_v,
        "finite AdamW transition differs from exact native reference",
    )?;
    let checkpoint = saved.to_bytes();
    let loaded = ButterflyV3Model::from_bytes(&checkpoint)?;
    require(
        loaded.to_bytes() == checkpoint,
        "checkpoint integer serialization changed bytes",
    )?;
    let mut resumed = Engine::new(&loaded, &saved_adam, 1, capacity)?;
    let second = &rows[1];
    let next = loaded
        .step
        .checked_add(1)
        .ok_or("optimizer step overflow")?;
    require(
        accumulate(&mut device, second, &second.mask)?
            == accumulate(&mut resumed, second, &second.mask)?,
        "resumed release loss differs from uninterrupted loss",
    )?;
    update(&mut device, next)?;
    update(&mut resumed, next)?;
    let (direct, direct_adam) = download(&device, &loaded, next)?;
    let (restored, restored_adam) = download(&resumed, &loaded, next)?;
    let direct_flat = FlatV3AdamWBuffers::pack(&direct, &direct_adam);
    let restored_flat = FlatV3AdamWBuffers::pack(&restored, &restored_adam);
    require(
        direct.to_bytes() == restored.to_bytes()
            && direct_flat.adam_m == restored_flat.adam_m
            && direct_flat.adam_v == restored_flat.adam_v,
        "resumed model or optimizer words differ from uninterrupted transition",
    )?;
    for row in rows {
        let reader = ButterflyV3Model::from_bytes(&restored.to_bytes())?;
        let (mass, greedy) = resumed.eval_records(
            &row.tokens,
            &row.mask,
            &[0],
            &[u32::try_from(row.tokens.len())?],
            false,
        )?;
        let mut session = reader.new_session();
        let mut output = None;
        for &token in &row.tokens[..row.release] {
            output = Some(reader.step(token, &mut session)?);
        }
        let out = output.ok_or("empty prefix")?;
        require(
            greedy[row.release] == out.greedy_token
                && mass[row.release]
                    == reader
                        .target_q48_mass_from_hidden(&out.hidden_q15, row.tokens[row.release])?,
            "ordinary native reader and CUDA release diverged after reload",
        )?;
    }
    println!(
        "{}",
        serde_json::json!({
            "finite":"PASS", "data":"authenticated historical fixture, synthetic model",
            "release_labels":2, "masked_out_rejected":true, "off_by_one_rejected":true,
            "masked_device_gradients_zero":true, "base_eos_accepted":true,
            "coarse_and_fine_gradient_parity":true, "resumed_optimizer_words_match":true,
            "ordinary_native_release_ids_and_masses_match":2
        })
    );
    Ok(())
}

// The repeated synthetic tape establishes capacity, independent of real source-family fit.
pub(crate) fn capacity(rows: &[Row; 2]) -> Result<()> {
    const LENGTH: usize = 4096;
    require(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1"),
        "requires CUDA_DISABLE_PTX_JIT=1",
    )?;
    let model = synthetic_model()?;
    let mut engine = Engine::new(&model, &model.new_adamw_state(), 2, LENGTH)?;
    require(
        engine.ctx.name()? == "NVIDIA GeForce RTX 4090"
            && engine.ctx.compute_capability()? == (8, 9),
        "requires Wick's physical RTX 4090 SM89",
    )?;
    let stride = LENGTH + 1;
    let offsets = [0, stride as u64];
    let lens = [u32::try_from(stride)?; 2];
    let mut tokens = Vec::with_capacity(stride * 2);
    let mut mask = vec![0; stride * 2];
    for row in rows {
        tokens.push(0);
        let repeat = LENGTH - row.release;
        tokens.extend(
            row.tokens[1..row.release]
                .iter()
                .cycle()
                .take(repeat)
                .copied(),
        );
        tokens.extend_from_slice(&row.tokens[1..]);
        mask[tokens.len() - 1] = 1;
    }
    let (masses, greedy) = engine.eval_records(&tokens, &mask, &offsets, &lens, false)?;
    for (index, tape) in tokens.chunks_exact(stride).enumerate() {
        let mut session = model.new_session();
        let mut output = None;
        for &token in &tape[..LENGTH] {
            output = Some(model.step(token, &mut session)?);
        }
        let result = output.ok_or("empty long synthetic tape")?;
        let target = LENGTH + index * stride;
        require(
            greedy[target] == result.greedy_token
                && masses[target]
                    == model.target_q48_mass_from_hidden(&result.hidden_q15, tape[LENGTH])?,
            "long tape release ID or target mass differs between ordinary native and CUDA paths",
        )?;
    }
    engine.zero_grads()?;
    let (_, labels) = engine.accumulate_batch(&tokens, &mask, &lens, stride, true)?;
    require(
        labels == 2,
        "backward did not visit both long tape release labels",
    )?;
    println!(
        "{}",
        serde_json::json!({
            "finite_capacity":"PASS","transitions_per_row":LENGTH,"rows":2,
            "ordinary_native_release_ids_and_masses_match":2,
            "device_backward_release_labels":labels,"optimizer_updates":0
        })
    );
    Ok(())
}
