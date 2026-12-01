use super::*;
use crate::cuda_backend::{
    gpu::{CudaV4ButterflyEngine as Engine, INT_V4_CUBIN_BYTES},
    FlatV4AdamWBuffers as Flat,
};
use cudarc::driver::{LaunchConfig, PushKernelArg};
use std::{io::Write, ops::Range, path::Path};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState as Adam, ButterflyV4Grad as Grad, ButterflyV4Model as Model,
    ButterflyV4Prepared,
};

fn layers(model: &Model) -> Vec<&[i16]> {
    let l = &model.layers[4];
    [&l.key_out, &l.value_out, &l.query_out]
        .into_iter()
        .flat_map(|x| [x.diag_q12.as_slice(), x.b_out.shears.as_slice()])
        .collect()
}
struct Update {
    indices: Range<usize>,
    words: Range<usize>,
    typed: Range<usize>,
}
impl Update {
    fn identify(model: &Model, adam: &Adam, arm: &str) -> Result<Self> {
        let flat = Flat::pack(model, adam);
        let typed = match arm {
            "write" => 0..4,
            "query" => 4..6,
            "joint" => 0..6,
            _ => return Err("unknown update arm".into()),
        };
        let slices = layers(model);
        let all: Vec<_> = slices.iter().flat_map(|s| s.iter().copied()).collect();
        let table = &flat.slices;
        let matches: Vec<_> = table
            .offsets
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                flat.weights.get(**o as usize..**o as usize + all.len()) == Some(&all[..])
            })
            .collect();
        ensure(matches.len() == 1, "ambiguous typed slices")?;
        let first = matches[0].0;
        for (i, s) in slices.iter().enumerate() {
            let ix = first + i;
            ensure(
                table.lens[ix] as usize == s.len()
                    && table.is_q12[ix] == (i % 2 == 0)
                    && !table.is_sparse[ix]
                    && !table.no_wd[ix],
                "unexpected stock slice type",
            )?;
            if i > 0 {
                ensure(
                    table.offsets[ix] == table.offsets[ix - 1] + table.lens[ix - 1],
                    "nonadjacent recurrent slices",
                )?;
            }
        }
        let indices = first + typed.start..first + typed.end;
        let words = table.offsets[indices.start] as usize
            ..(table.offsets[indices.end - 1] + table.lens[indices.end - 1]) as usize;
        Ok(Self {
            indices,
            words,
            typed,
        })
    }

    fn step(&self, gpu: &mut Engine, seed: u64, lr: i32) -> Result<()> {
        let t = &gpu.slices;
        let rates: Vec<_> = t
            .is_q12
            .iter()
            .enumerate()
            .map(|(i, &q)| {
                if !self.indices.contains(&i) {
                    0
                } else if q {
                    lr / 8
                } else {
                    lr
                }
            })
            .collect();
        let clamps: Vec<i32> = t
            .is_q12
            .iter()
            .map(|q| if *q { 16384 } else { 32767 })
            .collect();
        let flags: Vec<_> = t
            .is_q12
            .iter()
            .zip(&t.no_wd)
            .map(|(&q, &n)| u32::from(q) | (u32::from(n) << 2))
            .collect();
        let dr = gpu.stream.clone_htod(&rates)?;
        let dc = gpu.stream.clone_htod(&clamps)?;
        let df = gpu.stream.clone_htod(&flags)?;
        let wd = 0u32;
        let eps = 16u64;
        let mut call = gpu.stream.launch_builder(&gpu.fn_adamw);
        call.arg(&mut gpu.d_weights)
            .arg(&gpu.d_grads)
            .arg(&mut gpu.d_adam_m)
            .arg(&mut gpu.d_adam_v)
            .arg(&gpu.d_slice_offsets)
            .arg(&gpu.d_slice_lens)
            .arg(&gpu.d_slice_cursors)
            .arg(&dr)
            .arg(&dc)
            .arg(&df)
            .arg(&wd)
            .arg(&eps)
            .arg(&seed);
        // The stock kernel takes one block per stock slice. Zero rates return before any write.
        unsafe {
            call.launch(LaunchConfig {
                grid_dim: (rates.len() as u32, 1, 1),
                block_dim: (256, 1, 1),
                shared_mem_bytes: 0,
            })?;
        }
        gpu.stream.synchronize()?;
        Ok(())
    }
}
fn verify_mask(parent: &Model, saved: &Model, adam: &Adam, update: &Update) -> Result<Vec<usize>> {
    let mut expected = parent.clone();
    let dst = &mut expected.layers[4];
    let src = &saved.layers[4];
    if update.typed.contains(&0) {
        dst.key_out = src.key_out.clone();
        dst.value_out = src.value_out.clone();
    }
    if update.typed.contains(&4) {
        dst.query_out = src.query_out.clone();
    }
    ensure(
        expected.to_bytes() == saved.to_bytes(),
        "protected checkpoint bytes changed",
    )?;
    let flat = Flat::pack(saved, adam);
    ensure(
        flat.adam_m
            .iter()
            .zip(&flat.adam_v)
            .enumerate()
            .all(|(i, (&m, &v))| update.words.contains(&i) || (m == 0 && v == 0)),
        "protected optimizer moments changed",
    )?;
    Ok(layers(parent)
        .iter()
        .zip(layers(saved))
        .map(|(a, b)| a.iter().zip(b).filter(|(x, y)| x != y).count())
        .collect())
}
fn synthetic() -> Group {
    Group {
        group_id: "finite".into(),
        lanes: std::array::from_fn(|i| Lane {
            id: i,
            input_ids: vec![0, 2222, 51 + i as u16, 178, 325, 1],
            response_mask: vec![0, 0, 0, 1, 1, 1],
        }),
    }
}
fn gradient_check(gpu: &Engine, model: &Model, b: &Batch, actual: (u128, u64)) -> Result<()> {
    let mut grad = Grad::zeros(model.cfg);
    let mut expected = (0u128, 0u64);
    let (mut carry, mut shift) = (Vec::new(), Vec::new());
    for (i, &len) in b.lens.iter().enumerate() {
        let r = i * b.stride..i * b.stride + len as usize;
        let mut state = model.new_session();
        let (l, n) = model.accumulate_sequence_grad_with_state(
            &b.tokens[r.clone()],
            &b.mask[r],
            &mut state.carry,
            &mut state.shift_hist,
            true,
            0,
            &mut grad,
        )?;
        expected.0 += l as u128;
        expected.1 += n;
        carry.extend(state.carry.into_iter().flatten());
        shift.extend(state.shift_hist.into_iter().flatten());
    }
    ensure(
        expected == actual
            && gpu.download_grads()? == Flat::pack_grad(model, &grad)
            && gpu.download_carry_and_shift()? == (carry, shift),
        "finite native gradients, carry or loss diverged",
    )
}
fn elections(gpu: &mut Engine, saved: &Model, b: &Batch) -> Result<usize> {
    let offsets: Vec<_> = (0..b.lens.len()).map(|i| (i * b.stride) as u64).collect();
    let (_, ids) = gpu.eval_records(&b.tokens, &b.mask, &offsets, &b.lens, true)?;
    let prepared = ButterflyV4Prepared::from_model(saved)?;
    let mut n = 0;
    for (i, len) in b.lens.iter().copied().enumerate() {
        let mut state = prepared.new_session();
        for t in i * b.stride..i * b.stride + len as usize - 1 {
            let id = prepared.step_greedy(b.tokens[t], &mut state)?;
            if b.mask[t + 1] == 1 {
                ensure(id == ids[t + 1], "finite served original ID mismatch")?;
                n += 1;
            }
        }
    }
    Ok(n)
}
pub fn run(cp: &str, arm: &str, groups: Option<Vec<Group>>, out: &str) -> Result<()> {
    ensure(
        env::var("CUDA_VISIBLE_DEVICES")? == "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41"
            && env::var("CUDA_DISABLE_PTX_JIT")? == "1",
        "incorrect Wick device or JIT mode",
    )?;
    ensure(
        sha(INT_V4_CUBIN_BYTES)
            == "35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47",
        "stock AOT changed",
    )?;
    let raw = pinned(cp, PARENT)?;
    let model = Model::from_bytes(&raw)?;
    ensure(model.to_bytes() == raw, "parent failed native round trip")?;
    let mut saved = model.clone();
    let mut adam = Adam::zeros(model.cfg);
    let finite = groups.is_none();
    let groups = groups.unwrap_or_else(|| vec![synthetic()]);
    let batches = groups.iter().map(Batch::pack).collect::<Result<Vec<_>>>()?;
    let epochs = if finite { 1 } else { EPOCHS };
    let mut gpu = Engine::new(
        &model,
        &adam,
        4,
        batches
            .iter()
            .map(|b| b.stride - 1)
            .max()
            .ok_or("empty roster")?,
    )?;
    let update = Update::identify(&model, &adam, arm)?;
    let out = Path::new(out);
    fs::create_dir(out)?;
    let mut log = fs::File::create(out.join("steps.jsonl"))?;
    let mut total = 0;
    for epoch in 0..epochs {
        for row in 0..batches.len() {
            let i = (row + epoch) % batches.len();
            let b = &batches[i];
            let step = epoch * batches.len() + row;
            gpu.zero_grads()?;
            gpu.reset_stream_states()?;
            if finite {
                let zero = vec![0; b.mask.len()];
                let null = gpu.accumulate_batch(&b.tokens, &zero, &b.lens, b.stride, true, 0)?;
                ensure(
                    null == (0, 0) && gpu.download_grads()?.iter().all(|&g| g == 0),
                    "masked fixture changed loss or gradient",
                )?;
                update.step(&mut gpu, 0, 2048)?;
                gpu.download_into(&mut saved, &mut adam)?;
                ensure(
                    saved.to_bytes() == raw
                        && Flat::pack(&saved, &adam).adam_m.iter().all(|&x| x == 0)
                        && Flat::pack(&saved, &adam).adam_v.iter().all(|&x| x == 0),
                    "zero mask changed native state",
                )?;
                gpu.zero_grads()?;
                gpu.reset_stream_states()?;
            }
            let measured = gpu.accumulate_batch(&b.tokens, &b.mask, &b.lens, b.stride, true, 0)?;
            ensure(
                measured.1 == b.supervised as u64,
                "device label count mismatch",
            )?;
            if finite {
                gradient_check(&gpu, &model, b, measured)?;
                ensure(measured.0 > 0, "synthetic positive has zero loss")?;
                update.step(&mut gpu, 0, 0)?;
                gpu.download_into(&mut saved, &mut adam)?;
                ensure(
                    saved.to_bytes() == raw
                        && Flat::pack(&saved, &adam).adam_m.iter().all(|&x| x == 0)
                        && Flat::pack(&saved, &adam).adam_v.iter().all(|&x| x == 0),
                    "zero rate changed state",
                )?;
            }
            update.step(&mut gpu, 0x4411_0000 ^ step as u64, 2048)?;
            total += measured.1;
            writeln!(
                log,
                "{}",
                json!({"step":step+1,"group":groups[i].group_id,"loss":measured.0,"supervised_ids":measured.1})
            )?;
        }
        log.flush()?;
    }
    gpu.download_into(&mut saved, &mut adam)?;
    let changed = verify_mask(&model, &saved, &adam, &update)?;
    ensure(
        update.typed.clone().all(|ix| changed[ix] > 0),
        "selected bank failed to change",
    )?;
    let path = out.join("checkpoint.bin");
    fs::write(&path, saved.to_bytes())?;
    let bytes = fs::read(&path)?;
    let reopened = Model::from_bytes(&bytes)?;
    ensure(
        bytes == reopened.to_bytes() && bytes == saved.to_bytes(),
        "reopened checkpoint differs",
    )?;
    let checked = if finite {
        Some(elections(&mut gpu, &reopened, &batches[0])?)
    } else {
        None
    };
    let receipt = json!({"finite":finite,"arm":arm,"parent_sha256":PARENT,"checkpoint_sha256":sha(&bytes),"artifact_bytes":bytes.len(),"allowed_words":update.words.len(),"steps":epochs*batches.len(),"supervised_ids":total,"changed_key_value_query_diag_shear":changed,"finite_original_id_comparisons":checked,"protected_bytes_and_moments_verified":true});
    fs::write(
        out.join("summary.json"),
        serde_json::to_vec_pretty(&receipt)?,
    )?;
    println!("{receipt}");
    Ok(())
}
