use cudarc::driver::{CudaFunction, LaunchConfig, Ptx, PushKernelArg};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs, ops::Range};
use uor_r4_native_vector::{
    butterfly_rotor::LossKind,
    butterfly_rotor_v4::{
        ButterflyV4AdamState as Adam, ButterflyV4Config, ButterflyV4Model as Model,
        CARRY_BAND_OCTAVE,
    },
};

include!(concat!(env!("OUT_DIR"), "/stock.rs"));
use cuda_backend::{
    gpu::{CudaV4ButterflyEngine, INT_V4_CUBIN_BYTES},
    FlatV4AdamWBuffers as Flat,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Engine = CudaV4ButterflyEngine;
type State = (Vec<i32>, Vec<i32>);
use self::require as ensure;
const DEVICE: &str = "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41";
const OBSERVER: &[u8] = include_bytes!(env!("FACT_CREDIT_CUBIN"));
const OMISSION: &[u8] = include_bytes!(env!("OMISSION_CUBIN"));
const DIM: usize = 1024;
const LAYERS: usize = 6;
const LAYER: usize = 4;
const SHEARS: usize = 5120;
const BANK: usize = DIM + SHEARS;
const PARAM_WORDS: usize = 3 * BANK;
const ADJ_WORDS: usize = 10 * DIM;
const LANES: usize = 4;
const STRIDE: usize = 24;
const A: Range<usize> = 1..5;
const B: Range<usize> = 9..13;
const DECOY: Range<usize> = 5..9;
const SEED: u64 = 0x4411_8a07;
const STEP_SEED: u64 = 0x4411_0000;
const STEP_LR: i32 = 2048;

include!("reused-observer.inc");
include!("reused-optimizer.inc");

struct Batch {
    tokens: [u16; LANES * STRIDE],
    response: [u8; LANES * STRIDE],
    lens: [u32; LANES],
}

#[derive(Clone, Copy)]
enum Plan {
    Null,
    Asked,
    Rival,
    Decoy,
}

impl Plan {
    fn name(self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Asked => "asked",
            Self::Rival => "rival",
            Self::Decoy => "explicit_synthetic_decoy",
        }
    }

    fn site(self, lane: usize) -> Range<usize> {
        match self {
            Self::Null => 0..0,
            Self::Asked if lane % 2 == 0 => A,
            Self::Asked => B,
            Self::Rival if lane % 2 == 0 => B,
            Self::Rival => A,
            Self::Decoy => DECOY,
        }
    }

    fn mask(self) -> [u8; LANES * STRIDE] {
        let mut mask = [0; LANES * STRIDE];
        for lane in 0..LANES {
            for t in self.site(lane) {
                mask[lane * STRIDE + t] = 1;
            }
        }
        mask
    }
}

impl Batch {
    fn synthetic() -> Self {
        let mut data = Self {
            tokens: [0; LANES * STRIDE],
            response: [0; LANES * STRIDE],
            lens: [21, 22, 21, 20],
        };
        for (i, &len) in data.lens.iter().enumerate() {
            let input = &mut data.tokens[i * STRIDE..i * STRIDE + len as usize];
            let prefix = input.len() - 6;
            input[..13]
                .copy_from_slice(&[0, 19, 319, 73, 177, 3000, 12, 705, 1555, 22, 256, 73, 818]);
            input[2] += u16::from(i >= 2);
            for (j, token) in input[13..prefix].iter_mut().enumerate() {
                *token = 800 + (i % 2 * 71 + j) as u16;
            }
            input[prefix..].copy_from_slice(&[20, 21, 22, 23, 90 + i as u16, 1]);
            data.response[i * STRIDE + prefix..i * STRIDE + len as usize].fill(1);
        }
        data
    }

    fn validate(&self, mask: &[u8], plan: Plan) -> Result<()> {
        require(mask.len() == LANES * STRIDE, "bad flat mask shape")?;
        require(mask.iter().all(|&m| m <= 1), "nonbinary omission mask")?;
        for (lane, &len) in self.lens.iter().enumerate() {
            let len = len as usize;
            require((20..STRIDE).contains(&len), "bad lane length")?;
            let base = lane * STRIDE;
            let input = &self.tokens[base..base + len];
            require(
                input[0] == 0
                    && input[len - 1] == 1
                    && input[1..len - 1].iter().all(|&id| (2..4096).contains(&id))
                    && self.tokens[base + len..base + STRIDE]
                        .iter()
                        .all(|&id| id == 0),
                "bad lane input IDs, EOS or padding",
            )?;
            let prefix = len - 6;
            require(
                self.response[base..base + STRIDE]
                    .iter()
                    .enumerate()
                    .all(|(t, &m)| m == u8::from((prefix..len).contains(&t))),
                "bad response mask",
            )?;
            require(mask[base] == 0, "BOS omission")?;
            require(
                mask[base + len - 1..base + STRIDE].iter().all(|&m| m == 0),
                "terminal or padded omission time",
            )?;
            require(
                mask[base + prefix..base + len - 1].iter().all(|&m| m == 0),
                "answer continuation omission",
            )?;
            require(
                mask[base..base + STRIDE]
                    .iter()
                    .enumerate()
                    .all(|(t, &m)| m == u8::from(plan.site(lane).contains(&t))),
                "source positions do not match the requested plan",
            )?;
        }
        Ok(())
    }
}

fn host_controls(batch: &Batch) -> Result<()> {
    for plan in [Plan::Null, Plan::Asked, Plan::Rival, Plan::Decoy] {
        batch.validate(&plan.mask(), plan)?;
    }
    let mut mask = Plan::Asked.mask();
    mask[A.start] = 2;
    require(
        batch.validate(&mask, Plan::Asked).is_err(),
        "nonbinary bits accepted",
    )?;
    let mut mask = Plan::Asked.mask();
    mask[3 * STRIDE + batch.lens[3] as usize] = 1;
    require(
        batch.validate(&mask, Plan::Asked).is_err(),
        "padding bit accepted",
    )?;
    let mut mask = Plan::Asked.mask();
    mask[batch.lens[0] as usize - 1] = 1;
    require(
        batch.validate(&mask, Plan::Asked).is_err(),
        "EOS position accepted",
    )?;
    require(
        batch
            .validate(&mask[..mask.len() - 1], Plan::Asked)
            .is_err(),
        "truncated mask accepted",
    )?;
    require(
        batch.validate(&Plan::Decoy.mask(), Plan::Asked).is_err(),
        "same-width wrong site accepted",
    )?;
    for wrong_type in [r#"["1"]"#, "[true]", "[-1]", "[256]", "[1.5]", "{}"] {
        require(
            serde_json::from_str::<Vec<u8>>(wrong_type).is_err(),
            "bad byte type accepted",
        )?;
    }
    Ok(())
}

fn launch_omission(
    gpu: &mut Engine,
    function: &CudaFunction,
    batch: &Batch,
    plan: Plan,
) -> Result<(Vec<u64>, Vec<u64>, Vec<i64>)> {
    let omission = plan.mask();
    batch.validate(&omission, plan)?;
    let d_tokens = gpu.stream.clone_htod(&batch.tokens)?;
    let d_response = gpu.stream.clone_htod(&batch.response)?;
    let d_lens = gpu.stream.clone_htod(&batch.lens)?;
    let d_omission = gpu.stream.clone_htod(&omission)?;
    let mut loss = gpu.stream.alloc_zeros::<u64>(LANES)?;
    let mut count = gpu.stream.alloc_zeros::<u64>(LANES)?;
    let mut sinks = gpu.stream.alloc_zeros::<i64>(LANES * 2 * BANK)?;
    let stride = STRIDE as u32;
    let (loss_code, loss_param) = gpu.cfg.loss_kind.code();
    let loss_code = u32::from(loss_code);
    let dim = gpu.cfg.dim as u32;
    let stages = dim.trailing_zeros();
    let layers = gpu.cfg.layers as u32;
    let reglu_branches = gpu.cfg.reglu_branches as u32;
    let heads = gpu.cfg.pkm_heads as u32;
    let sub_keys = gpu.cfg.pkm_sub_keys as u32;
    let head_dim = gpu.cfg.pkm_head_dim() as u32;
    let key_dim = gpu.cfg.pkm_key_dim() as u32;
    let workspace = gpu.max_seq_len as u32;
    let mut launch = gpu.stream.launch_builder(function);
    launch
        .arg(&gpu.d_weights)
        .arg(&gpu.d_vocab_perm)
        .arg(&d_tokens)
        .arg(&d_response)
        .arg(&d_lens)
        .arg(&stride)
        .arg(&dim)
        .arg(&stages)
        .arg(&layers)
        .arg(&reglu_branches)
        .arg(&heads)
        .arg(&sub_keys)
        .arg(&head_dim)
        .arg(&key_dim)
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
        .arg(&workspace)
        .arg(&mut gpu.d_grads)
        .arg(&mut loss)
        .arg(&mut count)
        .arg(&d_omission)
        .arg(&mut sinks);
    let config = LaunchConfig {
        grid_dim: (LANES as u32, 1, 1),
        block_dim: (dim.min(256), 1, 1),
        shared_mem_bytes: 0,
    };
    unsafe { launch.launch(config)? };
    Ok((
        gpu.stream.clone_dtoh(&loss)?,
        gpu.stream.clone_dtoh(&count)?,
        gpu.stream.clone_dtoh(&sinks)?,
    ))
}

fn reset(gpu: &mut Engine) -> Result<()> {
    gpu.zero_grads()?;
    gpu.reset_stream_states()?;
    Ok(())
}

fn add_words(sum: &mut [i64], words: &[i64]) -> Result<()> {
    require(sum.len() == words.len(), "gradient width mismatch")?;
    for (a, &b) in sum.iter_mut().zip(words) {
        *a = a.wrapping_add(b);
    }
    Ok(())
}

fn span_sums(lane: &[i64], sites: Range<usize>, width: usize) -> Result<Vec<i64>> {
    let mut sum = vec![0; width];
    for t in sites {
        let per_time = lane
            .get(t * PARAM_WORDS..t * PARAM_WORDS + width)
            .ok_or("observer position outside original lane")?;
        add_words(&mut sum, per_time)?;
    }
    Ok(sum)
}

fn moments(gpu: &Engine) -> Result<(Vec<i16>, Vec<i32>, Vec<u64>)> {
    Ok((
        gpu.stream.clone_dtoh(&gpu.d_weights)?,
        gpu.stream.clone_dtoh(&gpu.d_adam_m)?,
        gpu.stream.clone_dtoh(&gpu.d_adam_v)?,
    ))
}

fn restore(gpu: &mut Engine, start: &Flat) -> Result<()> {
    gpu.stream.memcpy_htod(&start.weights, &mut gpu.d_weights)?;
    gpu.stream.memcpy_htod(&start.adam_m, &mut gpu.d_adam_m)?;
    gpu.stream.memcpy_htod(&start.adam_v, &mut gpu.d_adam_v)?;
    gpu.stream.synchronize()?;
    Ok(())
}

fn device(batch: &Batch) -> Result<()> {
    // Host checks and explicit future device authority precede GPU construction.
    require(
        env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok(DEVICE)
            && env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1"),
        "dedicated Wick UUID and PTX JIT disabled required",
    )?;
    let mut model = Model::new(ButterflyV4Config {
        vocab: 4096,
        dim: DIM,
        layers: LAYERS,
        reglu_branches: 4,
        pkm_heads: 8,
        pkm_sub_keys: 16,
        loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 1 },
        seed: SEED,
    })?;
    model.carry_band_code = CARRY_BAND_OCTAVE;
    let adam = Adam::zeros(model.cfg);
    let initial = Flat::pack(&model, &adam);
    let update = Update::identify(&model, &adam, "joint")?;
    require(
        update.typed == (0..6),
        "joint optimizer selects the wrong typed banks",
    )?;
    let mut gpu = Engine::new(&model, &adam, LANES, STRIDE - 1)?;
    let uuid = gpu.ctx.uuid()?.bytes.map(|b| b as u8);
    let physical = format!(
        "GPU-{}-{}-{}-{}-{}",
        hex(&uuid[..4]),
        hex(&uuid[4..6]),
        hex(&uuid[6..8]),
        hex(&uuid[8..10]),
        hex(&uuid[10..])
    );
    require(
        gpu.ctx.compute_capability()? == (8, 9)
            && gpu.ctx.name()? == "NVIDIA GeForce RTX 4090"
            && physical == DEVICE,
        "wrong physical CUDA device",
    )?;
    let obs_module = gpu.ctx.load_module(Ptx::from_binary(OBSERVER.to_vec()))?;
    let observer = obs_module.load_function("bfy_v4_observe_fwd_bwd_kernel")?;
    let omit_module = gpu.ctx.load_module(Ptx::from_binary(OMISSION.to_vec()))?;
    let omission = omit_module.load_function("bfy_v4_omit_kv_fwd_bwd_kernel")?;
    let bank = flat_bank_start(&gpu)?;
    require(
        update.words == (bank..bank + PARAM_WORDS),
        "observer and optimizer flat ranges differ",
    )?;
    reset(&mut gpu)?;
    let stock_total =
        gpu.accumulate_batch(&batch.tokens, &batch.response, &batch.lens, STRIDE, true, 0)?;
    let stock_group = gpu.download_grads()?;
    let stock_state = gpu.download_carry_and_shift()?;
    let mut full_sum = vec![0; stock_group.len()];
    let mut per_loss = Vec::new();
    let mut per_count = Vec::new();
    let mut tapes = Vec::new();
    let mut merged_state: State = (Vec::new(), Vec::new());
    let c_width = stock_state.0.len() / LANES;
    let s_width = stock_state.1.len() / LANES;
    for (lane, &len) in batch.lens.iter().enumerate() {
        let range = lane * STRIDE..lane * STRIDE + len as usize;
        let tokens = &batch.tokens[range.clone()];
        let response = &batch.response[range];
        reset(&mut gpu)?;
        let isolated = gpu.accumulate_batch(tokens, response, &[len], len as usize, true, 0)?;
        let grad = gpu.download_grads()?;
        let state = gpu.download_carry_and_shift()?;
        require(
            state.0[c_width..]
                .iter()
                .chain(&state.1[s_width..])
                .all(|&n| n == 0),
            "one-block stock changed inactive state lanes",
        )?;
        merged_state.0.extend_from_slice(&state.0[..c_width]);
        merged_state.1.extend_from_slice(&state.1[..s_width]);
        reset(&mut gpu)?;
        let (loss, count, _adj, words) = observed(&mut gpu, &observer, tokens, response)?;
        require(
            (loss, count) == isolated && count == 6 && loss > 0,
            "observer loss/target count differs",
        )?;
        require(
            gpu.download_grads()? == grad && gpu.download_carry_and_shift()? == state,
            "observer isolated flat/state differs",
        )?;
        require(
            words.len() == (len as usize - 1) * PARAM_WORDS,
            "observer tape has wrong shape",
        )?;
        require(
            span_sums(&words, 0..len as usize - 1, PARAM_WORDS)? == grad[bank..bank + PARAM_WORDS],
            "per-position observer sum misses isolated stock",
        )?;
        for sites in [A, B, DECOY] {
            let span = span_sums(&words, sites, 2 * BANK)?;
            require(
                span[..BANK].iter().any(|&n| n != 0) && span[BANK..].iter().any(|&n| n != 0),
                "planted source/decoy premise lacks nonzero K and V",
            )?;
        }
        add_words(&mut full_sum, &grad)?;
        per_loss.push(u64::try_from(loss)?);
        per_count.push(count);
        tapes.push(words);
    }
    require(
        full_sum == stock_group
            && merged_state == stock_state
            && stock_total
                == (
                    per_loss.iter().map(|&n| u128::from(n)).sum(),
                    per_count.iter().sum(),
                ),
        "isolated total does not recover stock four-block flat, carry/shift, loss/count",
    )?;
    let mut arm_results = Vec::new();
    let mut previous = Vec::new();
    let mut previous_kv = Vec::new();
    for plan in [Plan::Null, Plan::Asked, Plan::Rival, Plan::Decoy] {
        restore(&mut gpu, &initial)?;
        reset(&mut gpu)?;
        let (loss, count, sinks) = launch_omission(&mut gpu, &omission, batch, plan)?;
        let got = gpu.download_grads()?;
        require(
            loss == per_loss
                && count == per_count
                && gpu.download_carry_and_shift()? == stock_state,
            "omission disturbed trajectory, loss or target mask",
        )?;
        let mut expected = stock_group.clone();
        let mut expected_sinks = Vec::new();
        for (lane, tape) in tapes.iter().enumerate() {
            let per_lane = span_sums(tape, plan.site(lane), 2 * BANK)?;
            for (word, removed) in expected[bank..bank + 2 * BANK].iter_mut().zip(&per_lane) {
                *word = word.wrapping_sub(*removed);
            }
            expected_sinks.extend(per_lane);
        }
        require(
            sinks == expected_sinks,
            "isolated per-lane reference and device sink differ",
        )?;
        require(
            got == expected,
            "complete redirected flat differs from stock minus selected K/V",
        )?;
        require(
            moments(&gpu)?
                == (
                    initial.weights.clone(),
                    initial.adam_m.clone(),
                    initial.adam_v.clone(),
                ),
            "omission changed weights or moments before optimizer",
        )?;
        update.step(&mut gpu, STEP_SEED, STEP_LR)?;
        let actual_update = moments(&gpu)?;
        restore(&mut gpu, &initial)?;
        gpu.stream.memcpy_htod(&expected, &mut gpu.d_grads)?;
        update.step(&mut gpu, STEP_SEED, STEP_LR)?;
        require(
            actual_update == moments(&gpu)?,
            "stock joint optimizer differs from reference-gradient optimizer",
        )?;
        require(
            actual_update.0[..bank] == initial.weights[..bank]
                && actual_update.0[bank + PARAM_WORDS..] == initial.weights[bank + PARAM_WORDS..]
                && actual_update.1[..bank] == initial.adam_m[..bank]
                && actual_update.1[bank + PARAM_WORDS..] == initial.adam_m[bank + PARAM_WORDS..]
                && actual_update.2[..bank] == initial.adam_v[..bank]
                && actual_update.2[bank + PARAM_WORDS..] == initial.adam_v[bank + PARAM_WORDS..],
            "joint optimizer changed a protected bank",
        )?;
        require(
            !previous.contains(&sinks),
            "fixture arms aliased in per-lane sinks",
        )?;
        arm_results.push(json!({"arm":plan.name(),"sink_nonzero":sinks.iter().filter(|&&n| n!=0).count(),
           "full_signed_flat_parity":true,"carry_shift_loss_count_parity":true,"joint_weights_and_moments_parity":true}));
        previous.push(sinks);
        let group_kv = got[bank..bank + 2 * BANK].to_vec();
        require(!previous_kv.contains(&group_kv), "fixture arms aliased in group K/V gradient")?;
        previous_kv.push(group_kv);
    }
    println!(
        "{}",
        json!({
            "schema":"uor-r4.synthetic-kv-omission-device/1","device":physical,"lane_lengths":batch.lens,
            "stride":STRIDE,"source_a":[1,2,3,4],"source_b":[9,10,11,12],"decoy":[5,6,7,8],
            "stock_cubin":sha(INT_V4_CUBIN_BYTES),"observer_cubin":sha(OBSERVER),"omission_cubin":sha(OMISSION),
            "driver_sha256":sha(&fs::read(env::current_exe()?)?),
            "stock_group_words":stock_group.len(),"stock_supervised":stock_total.1,"arms":arm_results
        })
    );
    Ok(())
}

fn main() -> Result<()> {
    let batch = Batch::synthetic();
    host_controls(&batch)?;
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [mode] if mode == "host-controls" => {
            println!(
                "{}",
                json!({"mode":"host-controls","lanes":LANES,"stride":STRIDE,
                "lane_lengths":batch.lens,"wrong_mask_byte_rejected":true,"wrong_type_rejected":true,
                "terminal_padding_oob_rejected":true,"same_width_wrong_source_rejected":true})
            );
            Ok(())
        }
        [mode] if mode == "synthetic-device" => device(&batch),
        _ => Err("expected host-controls or synthetic-device".into()),
    }
}
