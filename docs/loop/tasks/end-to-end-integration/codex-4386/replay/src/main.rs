#[path = "../../../antigravity-7/butterfly-v4/src/cuda_backend.rs"]
mod published_layout;

use cudarc::driver::{CudaContext, LaunchConfig, Ptx, PushKernelArg};
use published_layout::FlatV4AdamWBuffers;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{error::Error, fs, path::Path};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4Model, SHIFT_MIX_TAPS_V4,
};

const ARTIFACT_SHA256: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";
const EOS: u16 = 1;
const MAX_PREFIX: usize = 4096;
const MAX_CAP: usize = 256;

#[derive(Serialize)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(Serialize)]
struct Trace {
    prefix: Vec<u16>,
    emitted: Vec<u16>,
    stop: &'static str,
    state_boundaries: Vec<Boundary>,
    artifact_sha256: String,
    cubin_sha256: String,
}

fn hash_words(words: &[i32]) -> String {
    let mut hash = Sha256::new();
    for word in words {
        hash.update(word.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn run() -> Result<Trace, Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [artifact, cubin, cubin_hash, prefix_path, cap] = args.as_slice() else {
        return Err("usage: v4-physical-replay ARTIFACT CUBIN CUBIN_SHA256 PREFIX_JSON CAP".into());
    };
    let cap: usize = cap.to_str().ok_or("invalid cap")?.parse()?;
    if !(1..=MAX_CAP).contains(&cap) {
        return Err("cap must be in 1..=256".into());
    }
    let prefix: Vec<u16> = serde_json::from_slice(&fs::read(prefix_path)?)?;
    if prefix.first() != Some(&0) || prefix.len() > MAX_PREFIX {
        return Err("prefix must start with BOS and contain at most 4096 IDs".into());
    }
    let artifact = fs::read(artifact)?;
    let artifact_sha256 = format!("{:x}", Sha256::digest(&artifact));
    if artifact_sha256 != ARTIFACT_SHA256 {
        return Err("artifact SHA-256 differs from frozen D512/L10 input".into());
    }
    let model = ButterflyV4Model::from_bytes(&artifact)?;
    let cfg = model.cfg;
    if prefix.iter().any(|&id| usize::from(id) >= cfg.vocab) {
        return Err("prefix contains an ID outside the artifact vocabulary".into());
    }
    let cubin = fs::read(Path::new(cubin))?;
    let cubin_sha256 = format!("{:x}", Sha256::digest(&cubin));
    if cubin_hash.to_str() != Some(cubin_sha256.as_str()) || !cubin.starts_with(b"\x7fELF") {
        return Err("expected a SHA-256-matching ELF cubin".into());
    }

    let ctx = CudaContext::new(0)?;
    let stream = ctx.default_stream();
    let module = ctx.load_module(Ptx::from_binary(cubin))?;
    let kernel = module.load_function("bfy_v4_eval_records_kernel")?;
    let packed = FlatV4AdamWBuffers::pack(&model, &ButterflyV4AdamState::zeros(cfg));
    let weights = stream.clone_htod(&packed.weights)?;
    drop(packed);
    let perm = stream.clone_htod(&model.vocab_perm)?;
    let inverse = stream.clone_htod(&model.vocab_inv)?;

    let (loss_code, loss_param) = cfg.loss_kind.code();
    let loss_code = u32::from(loss_code);
    let vocab = cfg.vocab as u32;
    let dim = cfg.dim as u32;
    let stages = dim.trailing_zeros();
    let layers = cfg.layers as u32;
    let branches = cfg.reglu_branches as u32;
    let heads = cfg.pkm_heads as u32;
    let sub_keys = cfg.pkm_sub_keys as u32;
    let head_dim = cfg.pkm_head_dim() as u32;
    let key_dim = cfg.pkm_key_dim() as u32;
    let reset_on_bos = 0u32;
    let word_count = cfg.layers * cfg.dim;
    let mut carry = stream.alloc_zeros::<i32>(word_count)?;
    let mut history = stream.alloc_zeros::<i32>(word_count * (SHIFT_MIX_TAPS_V4 - 1))?;
    let offset = stream.clone_htod(&[0u64])?;
    let launch = LaunchConfig {
        grid_dim: (1, 1, 1),
        block_dim: (dim.min(256), 1, 1),
        shared_mem_bytes: 0,
    };

    let mut fed = prefix.clone();
    let mut emitted = Vec::with_capacity(cap);
    let mut state_boundaries = Vec::with_capacity(cap + 1);
    let stop = loop {
        // The eval kernel processes [0, len-1). The final EOS is a masked-in
        // target used to request greedy readout without feeding the target.
        fed.push(EOS);
        let count = fed.len();
        let mut mask = vec![0u8; count];
        mask[count - 1] = 1;
        let tokens = stream.clone_htod(&fed)?;
        let mask = stream.clone_htod(&mask)?;
        let length = stream.clone_htod(&[count as u32])?;
        let mut mass = stream.alloc_zeros::<u64>(count)?;
        let mut greedy = stream.alloc_zeros::<u16>(count)?;
        let mut arguments = stream.launch_builder(&kernel);
        arguments.arg(&weights).arg(&perm).arg(&inverse);
        arguments.arg(&tokens).arg(&mask).arg(&offset).arg(&length);
        arguments.arg(&vocab).arg(&dim).arg(&stages).arg(&layers);
        arguments
            .arg(&branches)
            .arg(&heads)
            .arg(&sub_keys)
            .arg(&head_dim)
            .arg(&key_dim);
        arguments
            .arg(&loss_code)
            .arg(&loss_param)
            .arg(&reset_on_bos);
        arguments
            .arg(&mut carry)
            .arg(&mut history)
            .arg(&mut mass)
            .arg(&mut greedy);
        // Exact argument order and types of the published eval kernel. This is one
        // record, and all allocations cover its full dimensions and token span.
        unsafe { arguments.launch(launch)? };
        fed.pop();
        state_boundaries.push(Boundary {
            tokens_seen: fed.len(),
            carry_i32le_sha256: hash_words(&stream.clone_dtoh(&carry)?),
            shift_hist_i32le_sha256: hash_words(&stream.clone_dtoh(&history)?),
        });
        if emitted.len() == cap {
            break "cap";
        }
        let next = stream.clone_dtoh(&greedy)?[count - 1];
        if next == 0 || usize::from(next) >= cfg.vocab {
            return Err("device emitted an invalid content token ID".into());
        }
        emitted.push(next);
        if next == EOS {
            break "eos";
        }
        fed.push(next);
    };
    Ok(Trace {
        prefix,
        emitted,
        stop,
        state_boundaries,
        artifact_sha256,
        cubin_sha256,
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let trace = run()?;
    serde_json::to_writer(std::io::stdout().lock(), &trace)?;
    println!();
    Ok(())
}
