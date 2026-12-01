use std::{
    env, fs,
    io::{BufWriter, Write},
    path::Path,
};

use cudarc::driver::{CudaFunction, LaunchConfig, Ptx, PushKernelArg};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model,
};

include!(concat!(env!("OUT_DIR"), "/stock.rs"));
use cuda_backend::{
    gpu::{CudaV4ButterflyEngine, INT_V4_CUBIN_BYTES},
    FlatV4AdamWBuffers,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const PARENT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
const DEVICE: &str = "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41";
const OBSERVER: &[u8] = include_bytes!(env!("FACT_CREDIT_CUBIN"));
const DIM: usize = 1024;
const LAYERS: usize = 6;
const LAYER: usize = 4;
const SHEARS: usize = 5120;
const PARAM_WORDS: usize = 3 * (DIM + SHEARS);
const ADJ_WORDS: usize = 10 * DIM;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Probe {
    pair_id: String,
    condition: String,
    requested_slot: String,
    input_ids: Vec<u16>,
    source_indices_a: Vec<usize>,
    source_indices_b: Vec<usize>,
    loss_index: usize,
    target_id: u16,
    rival_id: u16,
}

impl Probe {
    fn validate(&self, finite: bool) -> Result<()> {
        require(
            !self.pair_id.is_empty()
                && matches!(self.condition.as_str(), "original" | "edit_a" | "edit_b")
                && matches!(self.requested_slot.as_str(), "a" | "b"),
            "invalid probe identity",
        )?;
        require(
            (3..=512).contains(&self.input_ids.len())
                && self.loss_index + 1 == self.input_ids.len()
                && self.input_ids.first() == Some(&0)
                && self.input_ids[1..]
                    .iter()
                    .all(|&id| (2..4096).contains(&id))
                && (2..4096).contains(&self.target_id)
                && (2..4096).contains(&self.rival_id)
                && (finite || self.target_id != self.rival_id),
            "invalid original IDs, BOS or loss position",
        )?;
        for span in [&self.source_indices_a, &self.source_indices_b] {
            require(
                !span.is_empty()
                    && span.iter().all(|&i| i > 0 && i < self.loss_index)
                    && span.windows(2).all(|w| w[0] < w[1]),
                "invalid source span",
            )?;
        }
        require(
            self.source_indices_a
                .iter()
                .all(|p| !self.source_indices_b.contains(p)),
            "overlapping source spans",
        )
    }
}

fn require(condition: bool, reason: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(reason.into())
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn write_i32(path: &Path, data: &[i32]) -> Result<()> {
    let mut out = BufWriter::new(fs::File::create_new(path)?);
    for word in data {
        out.write_all(&word.to_le_bytes())?;
    }
    out.flush()?;
    Ok(())
}

fn write_i64(path: &Path, data: &[i64]) -> Result<()> {
    let mut out = BufWriter::new(fs::File::create_new(path)?);
    for word in data {
        out.write_all(&word.to_le_bytes())?;
    }
    out.flush()?;
    Ok(())
}

fn observed(
    gpu: &mut CudaV4ButterflyEngine,
    observer: &CudaFunction,
    tokens: &[u16],
    mask: &[u8],
) -> Result<(u128, u64, Vec<i32>, Vec<i64>)> {
    let positions = tokens.len() - 1;
    let len = tokens.len() as u32;
    let d_tokens = gpu.stream.clone_htod(tokens)?;
    let d_mask = gpu.stream.clone_htod(mask)?;
    let d_lens = gpu.stream.clone_htod(&[len])?;
    let mut loss = gpu.stream.alloc_zeros::<u64>(1)?;
    let mut count = gpu.stream.alloc_zeros::<u64>(1)?;
    let mut adj = gpu.stream.alloc_zeros::<i32>(positions * ADJ_WORDS)?;
    let mut params = gpu.stream.alloc_zeros::<i64>(positions * PARAM_WORDS)?;
    let (loss_code, loss_param) = gpu.cfg.loss_kind.code();
    let loss_code = u32::from(loss_code);
    let dim = gpu.cfg.dim as u32;
    let stages = dim.trailing_zeros();
    let layers = gpu.cfg.layers as u32;
    let reglu_branches = gpu.cfg.reglu_branches as u32;
    let pkm_heads = gpu.cfg.pkm_heads as u32;
    let sub_keys = gpu.cfg.pkm_sub_keys as u32;
    let pkm_head_dim = gpu.cfg.pkm_head_dim() as u32;
    let pkm_key_dim = gpu.cfg.pkm_key_dim() as u32;
    let max_seq_len = gpu.max_seq_len as u32;
    let spec = LaunchConfig {
        grid_dim: (1, 1, 1),
        block_dim: (dim.min(256), 1, 1),
        shared_mem_bytes: 0,
    };
    let mut launch = gpu.stream.launch_builder(observer);
    launch
        .arg(&gpu.d_weights)
        .arg(&gpu.d_vocab_perm)
        .arg(&d_tokens)
        .arg(&d_mask)
        .arg(&d_lens)
        .arg(&len)
        .arg(&dim)
        .arg(&stages)
        .arg(&layers)
        .arg(&reglu_branches)
        .arg(&pkm_heads)
        .arg(&sub_keys)
        .arg(&pkm_head_dim)
        .arg(&pkm_key_dim)
        .arg(&loss_code)
        .arg(&loss_param)
        .arg(&1u32)
        .arg(&0u32)
        .arg(&gpu.carry_band)
        .arg(&mut gpu.d_act_ws)
        .arg(&mut gpu.d_carry_state)
        .arg(&mut gpu.d_shift_state)
        .arg(&mut gpu.d_dh_carry_ws)
        .arg(&mut gpu.d_dshift_ws)
        .arg(&max_seq_len)
        .arg(&mut gpu.d_grads)
        .arg(&mut loss)
        .arg(&mut count)
        .arg(&mut adj)
        .arg(&mut params);
    // The ABI is the stock driver launch followed by the two sized observer outputs.
    unsafe { launch.launch(spec)? };
    Ok((
        u128::from(gpu.stream.clone_dtoh(&loss)?[0]),
        gpu.stream.clone_dtoh(&count)?[0],
        gpu.stream.clone_dtoh(&adj)?,
        gpu.stream.clone_dtoh(&params)?,
    ))
}

fn flat_bank_start(gpu: &CudaV4ButterflyEngine) -> Result<usize> {
    let table = &gpu.slices;
    let per_layer = 17 + 6 * gpu.cfg.reglu_branches;
    let start = 10 + LAYER * per_layer + 6;
    let offsets = &table.offsets[start..start + 6];
    let lens = &table.lens[start..start + 6];
    let expected_lens = [DIM, SHEARS, DIM, SHEARS, DIM, SHEARS].map(|n| n as u64);
    require(
        lens == expected_lens
            && table.is_q12[start..start + 6] == [true, false, true, false, true, false]
            && offsets
                .windows(2)
                .zip(lens)
                .all(|(pair, len)| pair[0] + len == pair[1]),
        "stock parameter pack mismatch",
    )?;
    Ok(offsets[0] as usize)
}

fn finite_probes() -> Vec<(Probe, bool)> {
    let base = Probe {
        pair_id: "adjacent".into(),
        condition: "original".into(),
        requested_slot: "b".into(),
        input_ids: vec![0, 19, 319, 73],
        source_indices_a: vec![1],
        source_indices_b: vec![2],
        loss_index: 3,
        target_id: 418,
        rival_id: 888,
    };
    let mut delayed = base.clone();
    delayed.pair_id = "delayed".into();
    delayed
        .input_ids
        .extend([177, 3000, 12, 705, 1555, 22, 256, 73]);
    delayed.loss_index = delayed.input_ids.len() - 1;
    let mut zero = delayed.clone();
    zero.pair_id = "zero".into();
    vec![(base, true), (delayed, true), (zero, false)]
}

fn counts<T: PartialEq + Default>(words: &[T], width: usize) -> Vec<usize> {
    words
        .chunks_exact(width)
        .map(|bank| bank.iter().filter(|&v| *v != T::default()).count())
        .collect()
}

fn run(mode: &str, checkpoint: &str, input: Option<&str>, out: &Path) -> Result<()> {
    let finite = mode == "finite";
    let Some(input_data) = input
        .map(fs::read)
        .transpose()?
        .or_else(|| finite.then(Vec::new))
    else {
        return Err("missing probe input".into());
    };
    let probes = if finite {
        finite_probes()
    } else {
        std::str::from_utf8(&input_data)?
            .lines()
            .map(|line| Ok((serde_json::from_str::<Probe>(line)?, true)))
            .collect::<Result<Vec<_>>>()?
    };
    require(!probes.is_empty(), "empty probe input")?;
    for (probe, _) in &probes {
        probe.validate(finite)?;
    }
    let input_max = probes
        .iter()
        .map(|(p, _)| p.input_ids.len())
        .max()
        .ok_or("empty probes")?;
    let bytes = fs::read(checkpoint)?;
    require(sha(&bytes) == PARENT, "crossed parent SHA-256 mismatch")?;
    let model = ButterflyV4Model::from_bytes(&bytes)?;
    require(bytes == model.to_bytes(), "checkpoint roundtrip mismatch")?;
    require(
        (
            model.cfg.dim,
            model.cfg.layers,
            model.cfg.reglu_branches,
            model.cfg.vocab,
        ) == (DIM, LAYERS, 4, 4096),
        "unexpected model geometry",
    )?;
    require(
        env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok(DEVICE)
            && env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1"),
        "one dedicated Wick GPU UUID and CUDA_DISABLE_PTX_JIT=1 required",
    )?;
    let adam = ButterflyV4AdamState::zeros(model.cfg);
    let mut gpu = CudaV4ButterflyEngine::new(&model, &adam, 1, input_max)?;
    let uuid = gpu.ctx.uuid()?.bytes.map(|b| b as u8);
    let physical = format!(
        "GPU-{}-{}-{}-{}-{}",
        hex(&uuid[..4]),
        hex(&uuid[4..6]),
        hex(&uuid[6..8]),
        hex(&uuid[8..10]),
        hex(&uuid[10..]),
    );
    require(
        gpu.ctx.compute_capability()? == (8, 9)
            && gpu.ctx.name()? == "NVIDIA GeForce RTX 4090"
            && physical == DEVICE,
        "unexpected CUDA physical device",
    )?;
    let module = gpu.ctx.load_module(Ptx::from_binary(OBSERVER.to_vec()))?;
    let observer = module.load_function("bfy_v4_observe_fwd_bwd_kernel")?;
    let bank_start = flat_bank_start(&gpu)?;
    fs::create_dir(out)?;
    let mut rows = BufWriter::new(fs::File::create_new(out.join("rows.jsonl"))?);
    let mut receipt_rows = Vec::new();
    let mut delayed_state = None;
    for (index, (probe, enabled)) in probes.into_iter().enumerate() {
        let mut tokens = probe.input_ids.clone();
        tokens.push(probe.target_id);
        let mut mask = vec![0; tokens.len()];
        mask[probe.loss_index + 1] = u8::from(enabled);
        gpu.zero_grads()?;
        gpu.reset_stream_states()?;
        let stock = gpu.accumulate_batch(
            &tokens,
            &mask,
            &[tokens.len() as u32],
            tokens.len(),
            true,
            0,
        )?;
        let stock_grads = gpu.download_grads()?;
        let stock_state = gpu.download_carry_and_shift()?;
        gpu.zero_grads()?;
        gpu.reset_stream_states()?;
        let (loss, supervised, adj, params) = observed(&mut gpu, &observer, &tokens, &mask)?;
        require(
            (loss, supervised) == stock,
            "observed loss or count differs from stock",
        )?;
        require(
            supervised == u64::from(enabled),
            "supervision mask count mismatch",
        )?;
        require(
            gpu.download_grads()? == stock_grads,
            "observed gradient differs from stock",
        )?;
        require(
            gpu.download_carry_and_shift()? == stock_state,
            "observed state differs from stock",
        )?;
        let mut sum = vec![0i64; PARAM_WORDS];
        for position in params.chunks_exact(PARAM_WORDS) {
            for (total, &contribution) in sum.iter_mut().zip(position) {
                *total = total.wrapping_add(contribution);
            }
        }
        require(
            sum == stock_grads[bank_start..bank_start + PARAM_WORDS],
            "per-token parameter contributions do not sum to stock",
        )?;
        for (later, earlier) in adj
            .chunks_exact(ADJ_WORDS)
            .skip(1)
            .zip(adj.chunks_exact(ADJ_WORDS))
        {
            require(
                later[6 * DIM..7 * DIM] == earlier[..DIM],
                "future carry chain differs between adjacent positions",
            )?;
        }
        require(
            adj[adj.len() - ADJ_WORDS..adj.len() - ADJ_WORDS + DIM]
                .iter()
                .all(|&x| x == 0)
                && adj[6 * DIM..7 * DIM].iter().all(|&x| x == 0),
            "future carry terminus or BOS gradient failed",
        )?;
        if !enabled {
            require(
                loss == 0
                    && stock_grads.iter().all(|&x| x == 0)
                    && adj
                        .chunks_exact(ADJ_WORDS)
                        .all(|p| p[..7 * DIM].iter().chain(&p[8 * DIM..]).all(|&x| x == 0))
                    && params.iter().all(|&x| x == 0),
                "zero-mask control contains nonzero derivatives or loss",
            )?;
        }
        let rust_gradient_differences = if finite {
            let mut grad = ButterflyV4Grad::zeros(model.cfg);
            let mut state = model.new_session();
            let expected = model.accumulate_sequence_grad_with_state(
                &tokens,
                &mask,
                &mut state.carry,
                &mut state.shift_hist,
                true,
                0,
                &mut grad,
            )?;
            require(
                (u128::from(expected.0), expected.1) == stock,
                "Rust loss/mask differs from GPU",
            )?;
            require(
                state
                    .carry
                    .into_iter()
                    .flatten()
                    .eq(stock_state.0.iter().copied())
                    && state
                        .shift_hist
                        .into_iter()
                        .flatten()
                        .eq(stock_state.1.iter().copied()),
                "Rust carry/shift differs from GPU",
            )?;
            let rust = FlatV4AdamWBuffers::pack_grad(&model, &grad);
            let diff = |range: std::ops::Range<usize>| {
                rust[range.clone()]
                    .iter()
                    .zip(&stock_grads[range])
                    .filter(|(a, b)| a != b)
                    .count()
            };
            let bank_diff = diff(bank_start..bank_start + PARAM_WORDS);
            require(
                bank_diff == 0,
                &format!("Rust layer-4 bank differs in {bank_diff} words"),
            )?;
            Some(diff(0..rust.len()))
        } else {
            None
        };
        let source = probe.source_indices_b[0];
        let source_adj = &adj[source * ADJ_WORDS..(source + 1) * ADJ_WORDS];
        let source_params = &params[source * PARAM_WORDS..(source + 1) * PARAM_WORDS];
        let source_adj_nonzero = counts(source_adj, DIM);
        let source_param_nonzero = counts(source_params, DIM + SHEARS);
        if finite {
            if enabled {
                require(loss > 0, "positive finite fixture has zero loss")?;
                require(
                    source_adj_nonzero[0] > 0 && source_adj_nonzero[3] > 0
                        && source_adj_nonzero[4] > 0 && source_adj_nonzero[5] > 0
                        && source_param_nonzero.iter().all(|&n| n > 0),
                    &format!("{} fixture did not reach all source banks: {source_adj_nonzero:?} {source_param_nonzero:?}", probe.pair_id),
                )?;
            }
            if probe.pair_id == "delayed" {
                delayed_state = Some(stock_state);
            } else if probe.pair_id == "zero" {
                require(
                    Some(stock_state) == delayed_state,
                    "mask changed forward state",
                )?;
            }
        }
        let adj_file = format!("probe-{index:04}.adj.i32le");
        let param_file = format!("probe-{index:04}.params.i64le");
        write_i32(&out.join(&adj_file), &adj)?;
        write_i64(&out.join(&param_file), &params)?;
        let record = json!({
            "row": index, "probe": probe, "mask": mask, "loss": loss,
            "supervised": supervised, "observer_matches_stock": true,
            "token_gradient_conservation": true, "adjoint_file": adj_file,
            "parameter_file": param_file,
            "rust_full_gradient_diff_words": rust_gradient_differences,
            "source_b_first_adjoint_nonzero": source_adj_nonzero,
            "source_b_first_parameter_nonzero": source_param_nonzero,
        });
        serde_json::to_writer(&mut rows, &record)?;
        writeln!(rows)?;
        receipt_rows.push(record);
    }
    rows.flush()?;
    let flat = FlatV4AdamWBuffers::pack(&model, &adam);
    require(
        gpu.stream.clone_dtoh(&gpu.d_weights)? == flat.weights,
        "device weights changed",
    )?;
    require(
        gpu.stream.clone_dtoh(&gpu.d_adam_m)? == flat.adam_m
            && gpu.stream.clone_dtoh(&gpu.d_adam_v)? == flat.adam_v,
        "device Adam moments changed",
    )?;
    let report: Value = json!({
        "schema": "uor-r4.4410-fact-credit-device/1",
        "mode": mode, "checkpoint_sha256": PARENT, "device_uuid": physical,
        "stock_cubin_sha256": sha(INT_V4_CUBIN_BYTES), "observer_cubin_sha256": sha(OBSERVER),
        "executable_sha256": sha(&fs::read(env::current_exe()?)?),
        "probe_input_sha256": (!finite).then(|| sha(&input_data)), "layer_zero_based": LAYER,
        "parameter_flat_start": bank_start, "dimension": DIM, "shears_per_bank": SHEARS,
        "stock_weights_and_optimizer_moments_unchanged": true,
        "adjoint_axes": [
            "future_carry_in", "carry_from_same_token_read", "bound_adj",
            "key_out_adj", "value_out_adj", "query_out_adj", "carry_to_previous",
            "write_gate_q15_repeated_per_quaternion", "rotation_adj", "carry_to_previous_before_bos_reset",
        ],
        "parameter_axes": ["key_out", "value_out", "query_out"], "rows": receipt_rows,
    });
    let mut summary = BufWriter::new(fs::File::create_new(out.join("summary.json"))?);
    serde_json::to_writer_pretty(&mut summary, &report)?;
    writeln!(summary)?;
    summary.flush()?;
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [mode, checkpoint, out] if mode == "finite" => run(mode, checkpoint, None, Path::new(out)),
        [mode, checkpoint, input, out] if mode == "observe" => {
            run(mode, checkpoint, Some(input), Path::new(out))
        }
        _ => Err(
            "usage: v4-fact-credit finite PARENT NEW_DIR | observe PARENT PROBES_JSONL NEW_DIR"
                .into(),
        ),
    }
}
