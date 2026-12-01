use super::*;
use crate::cuda_backend::{
    gpu::{CudaV4ButterflyEngine as Engine, INT_V4_CUBIN_BYTES},
    FlatV4AdamWBuffers as Flat,
};
use cudarc::driver::{CudaFunction, LaunchConfig, Ptx, PushKernelArg};
use std::{io::Write, ops::Range};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState as Adam, ButterflyV4Model as Model,
};

const OMISSION: &[u8] = include_bytes!(env!("OMISSION_CUBIN"));
const DIM: usize = 1024;
const SHEARS: usize = 5120;
const BANK: usize = DIM + SHEARS;

include!("reused-launch.inc");
include!("reused-optimizer.inc");

fn arithmetic_check(stock: &[i64], got: &[i64], sink: &[i64], kv: &Range<usize>) -> bool {
    stock.len() == got.len()
        && kv.end <= stock.len()
        && kv.len() == 2 * BANK
        && sink.len() == LANES * kv.len()
        && stock[..kv.start] == got[..kv.start]
        && stock[kv.end..] == got[kv.end..]
        && stock[kv.clone()]
            .iter()
            .zip(&got[kv.clone()])
            .enumerate()
            .all(|(word, (&a, &b))| {
                (0..LANES).fold(a, |w, lane| w.wrapping_sub(sink[lane * kv.len() + word])) == b
            })
}

pub fn run(
    auth: &release::Go,
    go_sha: &str,
    fit_sha: &str,
    plan: Plan,
    ready: &[Ready],
) -> Result<()> {
    ensure(
        env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok(DEVICE)
            && env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1"),
        "expected dedicated Wick UUID and disabled PTX JIT",
    )?;
    ensure(
        sha(INT_V4_CUBIN_BYTES) == STOCK && sha(OMISSION) == OMIT,
        "embedded SM89 code differs",
    )?;
    let raw = pinned(&auth.parent.path, PARENT)?;
    let model = Model::from_bytes(&raw)?;
    ensure(
        model.to_bytes() == raw
            && model.cfg.dim == DIM
            && model.cfg.layers == 6
            && model.cfg.vocab == 4096,
        "parent native config differs",
    )?;
    let mut saved = model.clone();
    let mut adam = Adam::zeros(model.cfg);
    let update = Update::identify(&model, &adam, "write")?;
    let flat = Flat::pack(&model, &adam);
    let expected_slice = 10 + 4 * (17 + 6 * model.cfg.reglu_branches) + 6;
    ensure(
        update.typed == (0..4)
            && update.indices == (expected_slice..expected_slice + 4)
            && update.words.start == flat.slices.offsets[expected_slice] as usize
            && update.words.len() == 2 * BANK,
        "K/V-only update mapping differs from omission mapping",
    )?;
    let out = Path::new(&auth.out).join(plan.name());
    fs::create_dir(&out)?;
    let mut log = fs::File::create(out.join("steps.jsonl"))?;
    let mut gpu = Engine::new(
        &model,
        &adam,
        LANES,
        ready
            .iter()
            .map(|b| b.batch.stride - 1)
            .max()
            .ok_or("empty roster")?,
    )?;
    let uuid = gpu.ctx.uuid()?.bytes.map(|b| b as u8);
    let physical = format!(
        "GPU-{}-{}-{}-{}-{}",
        sha_uuid(&uuid[..4]),
        sha_uuid(&uuid[4..6]),
        sha_uuid(&uuid[6..8]),
        sha_uuid(&uuid[8..10]),
        sha_uuid(&uuid[10..])
    );
    ensure(
        physical == DEVICE && gpu.ctx.compute_capability()? == (8, 9),
        "wrong physical GPU",
    )?;
    let module = gpu.ctx.load_module(Ptx::from_binary(OMISSION.to_vec()))?;
    let kernel = module.load_function("bfy_v4_omit_kv_fwd_bwd_kernel")?;
    let mut supervised = 0;
    let init = packed_state(&flat, &update.words);
    for epoch in 0..EPOCHS {
        for order in 0..ready.len() {
            let block = &ready[(order + epoch) % ready.len()];
            let batch = &block.batch;
            let step = epoch * ready.len() + order;
            let seed = 0x4411_0000 ^ step as u64;
            let mask = block.omission(plan)?;
            reset(&mut gpu)?;
            let (loss, count) = gpu.accumulate_batch(
                &batch.tokens,
                &batch.mask,
                &batch.lens,
                batch.stride,
                true,
                0,
            )?;
            ensure(
                count == batch.supervised as u64,
                "stock target count differs",
            )?;
            let stock = gpu.download_grads()?;
            let mut row = compare::Step {
                step: step + 1,
                sweep: epoch + 1,
                block: block.id.clone(),
                rows: block.rows,
                plan: plan.name().into(),
                seed,
                supervised_ids: count,
                loss,
                mask_sha256: sha(&mask),
                stock_gradient_sha256: digest(&stock, i64::to_le_bytes),
                applied_gradient_sha256: digest(&stock, i64::to_le_bytes),
                sink_nonzero_k_v_by_lane: [[0; 2]; 4],
                sink_sha256_by_lane: None,
                applied_delta_k_v: [0; 2],
                state: init.clone(),
            };
            if plan != Plan::Stock {
                let state = gpu.download_carry_and_shift()?;
                reset(&mut gpu)?;
                let (lane_loss, lane_count, sink) =
                    launch_omission(&mut gpu, &kernel, batch, &mask)?;
                let got = gpu.download_grads()?;
                ensure(
                    lane_loss.iter().copied().map(u128::from).sum::<u128>() == loss
                        && lane_count == [6; LANES]
                        && gpu.download_carry_and_shift()? == state,
                    "redirection disturbed native loss, count, carry, or shift",
                )?;
                ensure(
                    arithmetic_check(&stock, &got, &sink, &update.words)
                        && (plan != Plan::Null || sink.iter().all(|&w| w == 0)),
                    "complete signed flat differs from stock minus per-lane K/V sinks",
                )?;
                row.sink_nonzero_k_v_by_lane = std::array::from_fn(|lane| {
                    std::array::from_fn(|k| {
                        let start = lane * 2 * BANK + k * BANK;
                        sink[start..start + BANK]
                            .iter()
                            .filter(|&&n| n != 0)
                            .count()
                    })
                });
                row.sink_sha256_by_lane = Some(std::array::from_fn(|lane| {
                    digest(
                        &sink[lane * 2 * BANK..(lane + 1) * 2 * BANK],
                        i64::to_le_bytes,
                    )
                }));
                row.applied_delta_k_v = std::array::from_fn(|k| {
                    let start = update.words.start + k * BANK;
                    stock[start..start + BANK]
                        .iter()
                        .zip(&got[start..start + BANK])
                        .filter(|(a, b)| a != b)
                        .count()
                });
                row.applied_gradient_sha256 = digest(&got, i64::to_le_bytes);
            }
            update.step(&mut gpu, seed, 2048)?;
            row.state = live_state(&gpu, &update.words)?;
            supervised += count;
            writeln!(log, "{}", serde_json::to_string(&row)?)?;
            log.flush()?;
        }
    }
    gpu.download_into(&mut saved, &mut adam)?;
    let changed = verify_mask(&model, &saved, &adam, &update)?;
    let bytes = saved.to_bytes();
    fs::write(out.join("checkpoint.bin"), &bytes)?;
    let readback = fs::read(out.join("checkpoint.bin"))?;
    ensure(
        readback == bytes && Model::from_bytes(&readback)?.to_bytes() == bytes,
        "native checkpoint failed exact readback",
    )?;
    let final_flat = Flat::pack(&saved, &adam);
    let final_state = packed_state(&final_flat, &update.words);
    let kv = &update.words;
    let protected_weights_sha256 = outside(&final_flat.weights, kv, i16::to_le_bytes);
    let protected_m_sha256 = outside(&final_flat.adam_m, kv, i32::to_le_bytes);
    let protected_v_sha256 = outside(&final_flat.adam_v, kv, u64::to_le_bytes);
    ensure(
        protected_weights_sha256 == outside(&flat.weights, kv, i16::to_le_bytes)
            && protected_m_sha256 == outside(&flat.adam_m, kv, i32::to_le_bytes)
            && protected_v_sha256 == outside(&flat.adam_v, kv, u64::to_le_bytes),
        "complete protected weight or moment digest changed",
    )?;
    let receipt = compare::Summary {
        schema: "uor-r4.real-kv-fitter/2".into(),
        go_sha256: go_sha.into(),
        fit_sha256: fit_sha.into(),
        binary_sha256: auth.binary.sha256.clone(),
        parent_sha256: PARENT.into(),
        device_uuid: physical,
        plan: plan.name().into(),
        optimizer: "write".into(),
        packet_members_sha256: MANIFEST.into(),
        steps: EPOCHS * ready.len(),
        supervised_ids: supervised,
        backward_passes: EPOCHS * ready.len() * if plan == Plan::Stock { 1 } else { 2 },
        changed_key_value_query_diag_shear: changed,
        protected_weights_sha256,
        protected_m_sha256,
        protected_v_sha256,
        init,
        final_state,
        checkpoint_sha256: sha(&bytes),
        step_ledger_sha256: sha(&fs::read(out.join("steps.jsonl"))?),
    };
    fs::write(
        out.join("summary.json"),
        serde_json::to_vec_pretty(&receipt)?,
    )?;
    Ok(())
}
fn sha_uuid(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_signed_wrapping_lane_sinks_and_protects_other_words() {
        let kv = 1..1 + 2 * BANK;
        let mut stock = vec![0; kv.end + 1];
        stock[1] = i64::MIN;
        let mut sink = vec![0; LANES * kv.len()];
        sink[0] = 2;
        sink[kv.len()] = -1;
        let mut got = stock.clone();
        got[1] = i64::MAX;
        assert!(arithmetic_check(&stock, &got, &sink, &kv));
        got[0] = 1;
        assert!(!arithmetic_check(&stock, &got, &sink, &kv));
        got[0] = 0;
        sink[0] = -2;
        assert!(!arithmetic_check(&stock, &got, &sink, &kv));
        assert!(!arithmetic_check(&stock, &got, &sink[1..], &kv));
    }
}

fn digest<T: Copy, const N: usize>(words: &[T], encode: fn(T) -> [u8; N]) -> String {
    let mut state = Sha256::new();
    for &w in words {
        state.update(encode(w));
    }
    format!("{:x}", state.finalize())
}
fn outside<T: Copy, const N: usize>(
    words: &[T],
    kv: &Range<usize>,
    encode: fn(T) -> [u8; N],
) -> String {
    let mut state = Sha256::new();
    for &w in words[..kv.start].iter().chain(&words[kv.end..]) {
        state.update(encode(w));
    }
    format!("{:x}", state.finalize())
}
fn split<T: Copy, const N: usize>(pair: &[T], encode: fn(T) -> [u8; N]) -> [String; 2] {
    [digest(&pair[..BANK], encode), digest(&pair[BANK..], encode)]
}
fn packed_state(flat: &Flat, kv: &Range<usize>) -> compare::State {
    compare::State {
        weight: split(&flat.weights[kv.clone()], i16::to_le_bytes),
        m: split(&flat.adam_m[kv.clone()], i32::to_le_bytes),
        v: split(&flat.adam_v[kv.clone()], u64::to_le_bytes),
    }
}
fn live_state(gpu: &Engine, kv: &Range<usize>) -> Result<compare::State> {
    Ok(compare::State {
        weight: split(
            &gpu.stream.clone_dtoh(&gpu.d_weights.slice(kv.clone()))?,
            i16::to_le_bytes,
        ),
        m: split(
            &gpu.stream.clone_dtoh(&gpu.d_adam_m.slice(kv.clone()))?,
            i32::to_le_bytes,
        ),
        v: split(
            &gpu.stream.clone_dtoh(&gpu.d_adam_v.slice(kv.clone()))?,
            u64::to_le_bytes,
        ),
    })
}
