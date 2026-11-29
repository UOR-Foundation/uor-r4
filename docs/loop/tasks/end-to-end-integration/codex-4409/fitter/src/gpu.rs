use super::*;
use crate::cuda_backend::{
    gpu::{CudaV4ButterflyEngine, INT_V4_CUBIN_BYTES},
    FlatV4AdamWBuffers,
};
use cudarc::driver::{LaunchConfig, PushKernelArg};
use std::io::{BufWriter, Write};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Prepared,
};

const LR_Q8: i32 = 2048;
const EPSILON: u64 = 16;
const STEP_SEED: u64 = 0x4409_0000;

#[derive(Clone, Copy)]
pub enum Arm {
    Pkm,
    Head,
}

impl Arm {
    fn slices(self, count: usize) -> Vec<usize> {
        match self {
            Self::Pkm => (count - 3..count).collect(),
            Self::Head => vec![1, 2],
        }
    }

    fn byte_range(self, end: usize) -> std::ops::Range<usize> {
        match self {
            Self::Pkm => PKM_START..end - 8,
            Self::Head => HEAD_START..HEAD_END,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Pkm => "final-pkm",
            Self::Head => "head",
        }
    }
}

struct Optimizer {
    offsets: cudarc::driver::CudaSlice<u64>,
    lens: cudarc::driver::CudaSlice<u64>,
    cursors: cudarc::driver::CudaSlice<u64>,
    rates: cudarc::driver::CudaSlice<i32>,
    clamps: cudarc::driver::CudaSlice<i32>,
    flags: cudarc::driver::CudaSlice<u32>,
    ranges: Vec<std::ops::Range<usize>>,
}

impl Optimizer {
    fn new(gpu: &CudaV4ButterflyEngine, arm: Arm, rate: i32) -> Result<Self> {
        let table = &gpu.slices;
        let ids = arm.slices(table.offsets.len());
        require(
            ids.iter().all(|&idx| !table.is_q12[idx]),
            "allowlist includes a non-Q15 slice",
        )?;
        let offsets: Vec<u64> = ids.iter().map(|&idx| table.offsets[idx]).collect();
        let lens: Vec<u64> = ids.iter().map(|&idx| table.lens[idx]).collect();
        let cursors: Vec<u64> = ids.iter().map(|&idx| table.cursors[idx]).collect();
        let flags: Vec<u32> = ids
            .iter()
            .map(|&idx| (u32::from(table.is_sparse[idx]) << 1) | (u32::from(table.no_wd[idx]) << 2))
            .collect();
        let expected_lengths: &[u64] = match arm {
            Arm::Pkm => &[8192, 8192, 262144],
            Arm::Head => &[4096 * 1024, 64 * 1024],
        };
        require(lens == expected_lengths, "flat optimizer length mismatch")?;
        let ranges: Vec<_> = offsets
            .iter()
            .zip(&lens)
            .map(|(&off, &len)| off as usize..(off + len) as usize)
            .collect();
        require(
            ranges.windows(2).all(|pair| pair[0].end == pair[1].start),
            "optimizer slices are not contiguous",
        )?;
        let frozen_prefix_words = match arm {
            Arm::Pkm => (PKM_START - HEADER_AND_VOCAB) / 2,
            Arm::Head => (HEAD_START - HEADER_AND_VOCAB) / 2,
        };
        require(
            ranges[0].start == frozen_prefix_words,
            "optimizer slice start disagrees with native byte window",
        )?;
        Ok(Self {
            offsets: gpu.stream.clone_htod(&offsets)?,
            lens: gpu.stream.clone_htod(&lens)?,
            cursors: gpu.stream.clone_htod(&cursors)?,
            rates: gpu.stream.clone_htod(&vec![rate; ids.len()])?,
            clamps: gpu.stream.clone_htod(&vec![32_767i32; ids.len()])?,
            flags: gpu.stream.clone_htod(&flags)?,
            ranges,
        })
    }

    fn step(&self, gpu: &mut CudaV4ButterflyEngine, step: u64) -> Result<()> {
        let no_decay = 0u32;
        let seed = STEP_SEED ^ step;
        let mut args = gpu.stream.launch_builder(&gpu.fn_adamw);
        args.arg(&mut gpu.d_weights)
            .arg(&gpu.d_grads)
            .arg(&mut gpu.d_adam_m)
            .arg(&mut gpu.d_adam_v)
            .arg(&self.offsets)
            .arg(&self.lens)
            .arg(&self.cursors)
            .arg(&self.rates)
            .arg(&self.clamps)
            .arg(&self.flags)
            .arg(&no_decay)
            .arg(&EPSILON)
            .arg(&seed);
        let config = LaunchConfig {
            grid_dim: (self.ranges.len() as u32, 1, 1),
            block_dim: (256, 1, 1),
            shared_mem_bytes: 0,
        };
        // SAFETY: The pinned CUDA kernel receives stock-owned flat weights and moments.
        // All slice metadata are bounded stock offsets and have one entry per launch block.
        unsafe { args.launch(config)? };
        gpu.stream.synchronize()?;
        Ok(())
    }
}

fn validate_execution() -> Result<()> {
    require(
        sha(INT_V4_CUBIN_BYTES) == CUBIN,
        "loaded kernel does not match executed AOT cubin pin",
    )?;
    require(
        env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1"),
        "set CUDA_DISABLE_PTX_JIT=1",
    )?;
    let device = env::var("CUDA_VISIBLE_DEVICES")?;
    require(
        device.starts_with("GPU-") && !device.contains(','),
        "require one dedicated CUDA device UUID",
    )?;
    let context = cudarc::driver::CudaContext::new(0)?;
    require(
        context.compute_capability()? == (8, 9),
        "fitter requires SM89",
    )?;
    Ok(())
}

fn accumulate(gpu: &mut CudaV4ButterflyEngine, batch: &Batch, mask: &[u8]) -> Result<(u128, u64)> {
    gpu.zero_grads()?;
    gpu.reset_stream_states()?;
    Ok(gpu.accumulate_batch(&batch.tokens, mask, &batch.lens, batch.stride, true, 0)?)
}

fn bank_diff(input: &ButterflyV4Model, output: &ButterflyV4Model, arm: Arm) -> Result<Vec<usize>> {
    let pairs: Vec<(&[i16], &[i16])> = match arm {
        Arm::Pkm => {
            let a = &input.layers.last().ok_or("missing parent PKM")?.pkm;
            let b = &output.layers.last().ok_or("missing saved PKM")?.pkm;
            vec![
                (&a.key_a, &b.key_a),
                (&a.key_b, &b.key_b),
                (&a.values, &b.values),
            ]
        }
        Arm::Head => vec![
            (&input.readout_emb, &output.readout_emb),
            (&input.coarse_centroids, &output.coarse_centroids),
        ],
    };
    Ok(pairs
        .iter()
        .map(|(a, b)| a.iter().zip(*b).filter(|(a, b)| a != b).count())
        .collect())
}

fn check_frozen(input: &[u8], output: &[u8], arm: Arm) -> Result<()> {
    let range = arm.byte_range(input.len());
    require(input.len() == output.len(), "checkpoint length changed")?;
    require(
        input[..range.start] == output[..range.start]
            && input[range.end..input.len() - 8] == output[range.end..output.len() - 8],
        "protected checkpoint bytes changed",
    )?;
    Ok(())
}

fn validate_moments(
    adam: &ButterflyV4AdamState,
    model: &ButterflyV4Model,
    optimizer: &Optimizer,
) -> Result<()> {
    let flat = FlatV4AdamWBuffers::pack(model, adam);
    let active = optimizer.ranges[0].start..optimizer.ranges.last().ok_or("empty optimizer")?.end;
    require(
        flat.adam_m
            .iter()
            .zip(&flat.adam_v)
            .enumerate()
            .all(|(index, (&m, &v))| active.contains(&index) || (m == 0 && v == 0)),
        "protected optimizer moments changed",
    )
}

fn reopen(
    path: &Path,
    input: &[u8],
    model: &ButterflyV4Model,
    arm: Arm,
) -> Result<ButterflyV4Model> {
    let bytes = model.to_bytes();
    check_frozen(input, &bytes, arm)?;
    fs::write(path, &bytes)?;
    let disk = fs::read(path)?;
    let reopened = ButterflyV4Model::from_bytes(&disk)?;
    require(
        disk == bytes && disk == reopened.to_bytes(),
        "reopened checkpoint identity mismatch",
    )?;
    Ok(reopened)
}

fn finite_batch() -> Result<Batch> {
    Batch::new(vec![
        (vec![0, 19, 319, 73, 418, 1], 3),
        (vec![0, 177, 3000, 12, 888, 1], 2),
        (vec![0, 2222, 822, 178, 325, 1], 2),
        (vec![0, 705, 1555, 22, 256, 1], 2),
    ])
}

fn finite_gradient_parity(
    gpu: &CudaV4ButterflyEngine,
    batch: &Batch,
    model: &ButterflyV4Model,
    actual: &(u128, u64),
    optimizer: &Optimizer,
) -> Result<(Vec<i64>, usize)> {
    let mut cpu_grad = ButterflyV4Grad::zeros(model.cfg);
    let (mut loss, mut supervision) = (0u128, 0u64);
    let mut cpu_carry = Vec::new();
    let mut cpu_shift = Vec::new();
    for (lane, &length) in batch.lens.iter().enumerate() {
        let start = lane * batch.stride;
        let range = start..start + length as usize;
        let mut state = model.new_session();
        let (l, n) = model.accumulate_sequence_grad_with_state(
            &batch.tokens[range.clone()],
            &batch.mask[range],
            &mut state.carry,
            &mut state.shift_hist,
            true,
            0,
            &mut cpu_grad,
        )?;
        loss += u128::from(l);
        supervision += n;
        cpu_carry.extend(state.carry.into_iter().flatten());
        cpu_shift.extend(state.shift_hist.into_iter().flatten());
    }
    let grads = gpu.download_grads()?;
    let (carry, shift) = gpu.download_carry_and_shift()?;
    require(
        *actual == (loss, supervision),
        "finite GPU/Rust loss or supervision mismatch",
    )?;
    require(
        carry == cpu_carry && shift == cpu_shift,
        "finite GPU/Rust recurrent words differ",
    )?;
    let expected = FlatV4AdamWBuffers::pack_grad(model, &cpu_grad);
    for (bank, range) in optimizer.ranges.iter().enumerate() {
        let n = grads[range.clone()]
            .iter()
            .zip(&expected[range.clone()])
            .filter(|(a, b)| a != b)
            .count();
        require(
            n == 0,
            &format!("finite GPU/Rust bank {bank}: {n} gradient words differ"),
        )?;
    }
    Ok((grads, carry.len() + shift.len()))
}

fn finite_elections(
    gpu: &CudaV4ButterflyEngine,
    batch: &Batch,
    saved: &ButterflyV4Model,
) -> Result<usize> {
    let offsets: Vec<u64> = (0..batch.lens.len())
        .map(|lane| (lane * batch.stride) as u64)
        .collect();
    let (_, greedy) = gpu.eval_records(&batch.tokens, &batch.mask, &offsets, &batch.lens, true)?;
    let prepared = ButterflyV4Prepared::from_model(saved)?;
    let mut checked = 0;
    for (lane, &length) in batch.lens.iter().enumerate() {
        let start = lane * batch.stride;
        let mut state = prepared.new_session();
        for t in start..start + length as usize - 1 {
            let winner = prepared.step_greedy(batch.tokens[t], &mut state)?;
            if batch.mask[t + 1] == 1 {
                require(
                    winner == greedy[t + 1],
                    "cold finite original-ID election mismatch",
                )?;
                checked += 1;
            }
        }
    }
    Ok(checked)
}

pub fn finite(checkpoint: &str, out: &Path) -> Result<()> {
    let (input, mut model) = parent(checkpoint)?;
    let batch = finite_batch()?;
    validate_execution()?;
    fs::create_dir(out)?;
    let mut adam = ButterflyV4AdamState::zeros(model.cfg);
    let mut gpu = CudaV4ButterflyEngine::new(&model, &adam, batch.lens.len(), batch.stride - 1)?;
    let arm = Arm::Pkm;
    let optimizer = Optimizer::new(&gpu, arm, LR_Q8)?;

    let (_, count) = accumulate(&mut gpu, &batch, &vec![0; batch.mask.len()])?;
    require(
        count == 0 && gpu.download_grads()?.iter().all(|&g| g == 0),
        "zero-mask control generated gradients",
    )?;
    optimizer.step(&mut gpu, 0)?;
    gpu.download_into(&mut model, &mut adam)?;
    require(
        model.to_bytes() == input,
        "zero-mask control changed weights",
    )?;

    let before = ButterflyV4Model::from_bytes(&input)?;
    let stats = accumulate(&mut gpu, &batch, &batch.mask)?;
    let (grads, words) = finite_gradient_parity(&gpu, &batch, &before, &stats, &optimizer)?;
    let gradients: Vec<usize> = optimizer
        .ranges
        .iter()
        .map(|range| grads[range.clone()].iter().filter(|&&g| g != 0).count())
        .collect();
    require(
        gradients.iter().all(|&count| count > 0),
        "synthetic finite fixture has an inactive PKM gradient bank",
    )?;

    Optimizer::new(&gpu, arm, 0)?.step(&mut gpu, 0)?;
    gpu.download_into(&mut model, &mut adam)?;
    require(
        model.to_bytes() == input,
        "zero-rate control changed weights",
    )?;
    validate_moments(&adam, &model, &optimizer)?;

    optimizer.step(&mut gpu, 0)?;
    gpu.download_into(&mut model, &mut adam)?;
    validate_moments(&adam, &model, &optimizer)?;
    let saved = reopen(&out.join("checkpoint.bin"), &input, &model, arm)?;
    let changed = bank_diff(&before, &saved, arm)?;
    require(
        changed.iter().all(|&count| count > 0),
        "finite update has an unchanged PKM bank",
    )?;
    let old = FlatV4AdamWBuffers::pack(&before, &ButterflyV4AdamState::zeros(before.cfg));
    let new = FlatV4AdamWBuffers::pack(&saved, &adam);
    require(
        old.weights
            .iter()
            .zip(&new.weights)
            .zip(&grads)
            .all(|((&a, &b), &g)| a == b || g != 0),
        "finite weight delta has no supporting gradient",
    )?;

    let original_id_elections = finite_elections(&gpu, &batch, &saved)?;
    let mut replay = CudaV4ButterflyEngine::new(
        &saved,
        &ButterflyV4AdamState::zeros(saved.cfg),
        batch.lens.len(),
        batch.stride - 1,
    )?;
    let new_stats = accumulate(&mut replay, &batch, &batch.mask)?;
    let (_, cold_words) = finite_gradient_parity(&replay, &batch, &saved, &new_stats, &optimizer)?;
    require(
        finite_elections(&replay, &batch, &saved)? == original_id_elections,
        "cold device election census differs",
    )?;

    let final_pkm = &before.layers.last().ok_or("no final layer")?.pkm;
    let row_sizes = [final_pkm.key_dim, final_pkm.key_dim, final_pkm.head_dim];
    let active_gradient_rows: Vec<Vec<usize>> = optimizer
        .ranges
        .iter()
        .zip(row_sizes)
        .map(|(range, width)| {
            grads[range.clone()]
                .chunks_exact(width)
                .enumerate()
                .filter_map(|(row, g)| g.iter().any(|&value| value != 0).then_some(row))
                .collect()
        })
        .collect();
    let changed_rows: Vec<Vec<usize>> = optimizer
        .ranges
        .iter()
        .zip(row_sizes)
        .map(|(range, width)| {
            old.weights[range.clone()]
                .chunks_exact(width)
                .zip(new.weights[range.clone()].chunks_exact(width))
                .enumerate()
                .filter_map(|(row, (a, b))| (a != b).then_some(row))
                .collect()
        })
        .collect();
    fs::write(out.join("prefixes.jsonl"), {
        let mut rows = String::new();
        for (lane, &len) in batch.lens.iter().enumerate() {
            let start = lane * batch.stride;
            for end in start + 1..start + len as usize {
                if batch.mask[end] == 1 {
                    let id = rows.lines().count();
                    rows.push_str(&serde_json::to_string(
                        &json!({"id":id,"prefix":batch.tokens[start..end]}),
                    )?);
                    rows.push('\n');
                }
            }
        }
        rows
    })?;
    let result = json!({
        "schema": "uor-r4.4409-pkm-finite/1",
        "checkpoint_sha256": sha(&saved.to_bytes()),
        "parent_sha256": PARENT,
        "loaded_cubin_sha256": sha(INT_V4_CUBIN_BYTES),
        "negative_zero_mask_unchanged": true,
        "negative_zero_rate_unchanged": true,
        "finite_updates_only_on_nonzero_gradient": true,
        "nonzero_gradient_words_key_a_key_b_values": gradients,
        "effective_delta_words_key_a_key_b_values": changed,
        "nonzero_gradient_rows_key_a_key_b_values": active_gradient_rows,
        "effective_delta_rows_key_a_key_b_values": changed_rows,
        "final_bank_gpu_rust_gradient_bit_parity": true,
        "recurrent_state_gpu_rust_words": words + cold_words,
        "saved_cuda_and_prepared_original_id_elections": original_id_elections,
        "cold_reopened_cuda_and_prepared_original_id_elections": original_id_elections,
        "supervised_original_ids": stats.1,
        "frozen_serialized_bytes_and_moments": true
    });
    fs::write(
        out.join("summary.json"),
        serde_json::to_vec_pretty(&result)?,
    )?;
    print_receipt(result)
}

pub fn fit(checkpoint: &str, blind: &str, labels: &str, out: &Path, arm: Arm) -> Result<()> {
    let (input, mut model) = parent(checkpoint)?;
    let batch = Batch::read(blind, labels)?;
    validate_execution()?;
    fs::create_dir(out)?;
    let mut progress = BufWriter::new(fs::File::create(out.join("sweeps.jsonl"))?);
    let mut adam = ButterflyV4AdamState::zeros(model.cfg);
    let mut gpu = CudaV4ButterflyEngine::new(&model, &adam, batch.lens.len(), batch.stride - 1)?;
    let optimizer = Optimizer::new(&gpu, arm, LR_Q8)?;
    let mut weights = optimizer
        .ranges
        .iter()
        .map(|range| gpu.stream.clone_dtoh(&gpu.d_weights.slice(range.clone())))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut supervised_total = 0;
    for sweep in 0..SWEEPS {
        let (loss, supervised) = accumulate(&mut gpu, &batch, &batch.mask)?;
        require(
            supervised == batch.targets.len() as u64,
            "device supervised count changed",
        )?;
        let gradients = optimizer
            .ranges
            .iter()
            .map(|range| gpu.stream.clone_dtoh(&gpu.d_grads.slice(range.clone())))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        optimizer.step(&mut gpu, sweep as u64)?;
        let next = optimizer
            .ranges
            .iter()
            .map(|range| gpu.stream.clone_dtoh(&gpu.d_weights.slice(range.clone())))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let nonzero_gradients: Vec<_> = gradients
            .iter()
            .map(|words| words.iter().filter(|&&g| g != 0).count())
            .collect();
        let gradient_abs_at_least_8: Vec<_> = gradients
            .iter()
            .map(|words| words.iter().filter(|&&g| g.unsigned_abs() >= 8).count())
            .collect();
        let written_words: Vec<_> = weights
            .iter()
            .zip(&next)
            .map(|(before, after)| before.iter().zip(after).filter(|(a, b)| a != b).count())
            .collect();
        weights = next;
        supervised_total += supervised;
        serde_json::to_writer(
            &mut progress,
            &json!({
                "step": sweep + 1,
                "supervised_original_ids": supervised,
                "pre_update_loss": loss,
                "nonzero_gradients_per_slice": nonzero_gradients,
                "gradients_abs_at_least_8_per_slice": gradient_abs_at_least_8,
                "actual_changed_words_per_slice": written_words,
            }),
        )?;
        progress.write_all(b"\n")?;
        progress.flush()?;
        if sweep == 0 {
            require(
                written_words.iter().all(|&words| words > 0),
                "first actual TRAIN batch failed to update every allowed bank",
            )?;
        }
    }
    gpu.download_into(&mut model, &mut adam)?;
    validate_moments(&adam, &model, &optimizer)?;
    let saved = reopen(&out.join("checkpoint.bin"), &input, &model, arm)?;
    let before = ButterflyV4Model::from_bytes(&input)?;
    let result = json!({
        "schema": "uor-r4.4409-native-fit/1",
        "arm": arm.name(),
        "parent_sha256": PARENT,
        "checkpoint_sha256": sha(&saved.to_bytes()),
        "loaded_cubin_sha256": sha(INT_V4_CUBIN_BYTES),
        "frozen_serialized_bytes_and_moments": true,
        "match": batch.receipt(),
        "optimizer_steps": SWEEPS,
        "supervised_original_ids": supervised_total,
        "optimizer_lr_q8": LR_Q8,
        "optimizer_epsilon": EPSILON,
        "weight_decay": 0,
        "eos_weight_multiplier": 1,
        "effective_delta_words_per_slice": bank_diff(&before, &saved, arm)?
    });
    fs::write(
        out.join("summary.json"),
        serde_json::to_vec_pretty(&result)?,
    )?;
    print_receipt(result)
}
