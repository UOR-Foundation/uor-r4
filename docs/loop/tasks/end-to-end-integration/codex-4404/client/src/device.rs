// Based on codex-4386's independent stock CUDA evaluator. The band-aware
// evaluator is loaded from the unmodified Claude-pinned AOT cubin.
#[path = "../../../claude-448/butterfly-v4/src/cuda_backend.rs"]
#[allow(dead_code)]
mod published_layout;

use super::{require, state_hash, Boundary, Capture, Result, Stop, BOS, EOS, VOCAB};
use cudarc::driver::{CudaContext, LaunchConfig, Ptx, PushKernelArg};
use published_layout::FlatV4AdamWBuffers;
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4Model, SHIFT_MIX_TAPS_V4,
};
struct RowState {
    len: u32,
    cap: usize,
    emitted: Vec<u16>,
    boundaries: Vec<Boundary>,
    stop: Option<Stop>,
}

fn launch_environment() -> Result<()> {
    let visible = std::env::var("CUDA_VISIBLE_DEVICES")?;
    let uuid = visible
        .strip_prefix("GPU-")
        .ok_or("expected one physical GPU UUID")?;
    require(
        uuid.split('-').map(str::len).eq([8, 4, 4, 4, 12])
            && uuid.bytes().all(|c| c == b'-' || c.is_ascii_hexdigit()),
        "expected one physical GPU UUID",
    )?;
    require(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1")
            && std::env::var("CUDA_DISABLE_JIT").as_deref() == Ok("1")
            && std::env::var_os("CUDA_FORCE_PTX_JIT").is_none()
            && std::env::var_os("CUDA_FORCE_JIT").is_none(),
        "CUDA JIT must be disabled",
    )
}

pub fn evaluate(
    artifact: &[u8],
    cubin: &[u8],
    records: &[(&[u16], usize)],
    trace_states: bool,
) -> Result<Vec<Capture>> {
    for &(prefix, cap) in records {
        super::validate_prefix(prefix)?;
        require((1..=1024).contains(&cap), "invalid generation cap")?;
    }
    let stride = records
        .iter()
        .map(|(prefix, cap)| prefix.len() + cap + 1)
        .max()
        .ok_or("no GPU records")?;
    let count = records.len();
    let mut tokens = vec![EOS; stride * count];
    let mut mask = vec![0u8; tokens.len()];
    let mut rows = Vec::with_capacity(count);
    let mut lengths = Vec::with_capacity(count);
    let mut offsets = Vec::with_capacity(count);
    for (idx, &(prefix, cap)) in records.iter().enumerate() {
        let offset = idx * stride;
        let target = offset + prefix.len();
        tokens[offset..target].copy_from_slice(prefix);
        mask[target] = 1;
        let len = (prefix.len() + 1) as u32;
        rows.push(RowState {
            len,
            cap,
            emitted: Vec::with_capacity(cap),
            boundaries: Vec::new(),
            stop: None,
        });
        lengths.push(len);
        offsets.push(offset as u64);
    }

    let model = ButterflyV4Model::from_bytes(artifact)?;
    let cfg = model.cfg;
    require(
        (cfg.dim, cfg.layers, cfg.vocab) == (1024, 6, VOCAB),
        "wrong frozen model dimensions",
    )?;

    launch_environment()?;
    let ctx = CudaContext::new(0)?;
    let stream = ctx.default_stream();
    let module = ctx.load_module(Ptx::from_binary(cubin.to_vec()))?;
    let kernel = module.load_function("bfy_v4_eval_records_kernel")?;
    let packed = FlatV4AdamWBuffers::pack(&model, &ButterflyV4AdamState::zeros(cfg));
    let weights = stream.clone_htod(&packed.weights)?;
    drop(packed);
    let perm = stream.clone_htod(&model.vocab_perm)?;
    let inverse = stream.clone_htod(&model.vocab_inv)?;
    let offsets = stream.clone_htod(&offsets)?;
    let mut d_tokens = stream.alloc_zeros::<u16>(tokens.len())?;
    let mut d_mask = stream.alloc_zeros::<u8>(tokens.len())?;
    let mut d_lengths = stream.alloc_zeros::<u32>(count)?;
    let mut mass = stream.alloc_zeros::<u64>(tokens.len())?;
    let mut greedy = stream.alloc_zeros::<u16>(tokens.len())?;
    let mut ids = vec![0u16; tokens.len()];
    let word_count = cfg.layers * cfg.dim;
    let shift_count = word_count * (SHIFT_MIX_TAPS_V4 - 1);
    let mut carry = stream.alloc_zeros::<i32>(count * word_count)?;
    let mut history = stream.alloc_zeros::<i32>(count * shift_count)?;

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
    let carry_band_nibbles = model.carry_band_nibbles()?;
    let launch = LaunchConfig {
        grid_dim: (count as u32, 1, 1),
        block_dim: (dim.min(256), 1, 1),
        shared_mem_bytes: 0,
    };

    while lengths.iter().any(|&len| len != 0) {
        stream.memcpy_htod(&tokens, &mut d_tokens)?;
        stream.memcpy_htod(&mask, &mut d_mask)?;
        stream.memcpy_htod(&lengths, &mut d_lengths)?;
        let mut args = stream.launch_builder(&kernel);
        args.arg(&weights).arg(&perm).arg(&inverse);
        args.arg(&d_tokens)
            .arg(&d_mask)
            .arg(&offsets)
            .arg(&d_lengths);
        args.arg(&vocab).arg(&dim).arg(&stages).arg(&layers);
        args.arg(&branches)
            .arg(&heads)
            .arg(&sub_keys)
            .arg(&head_dim)
            .arg(&key_dim);
        args.arg(&loss_code)
            .arg(&loss_param)
            .arg(&reset_on_bos)
            .arg(&carry_band_nibbles);
        args.arg(&mut carry)
            .arg(&mut history)
            .arg(&mut mass)
            .arg(&mut greedy);
        // The published kernel reads one record per block. All offsets use
        // disjoint slots, lengths fit those slots, and both state buffers
        // contain one full native workspace per block.
        unsafe { args.launch(launch)? };
        stream.memcpy_dtoh(&greedy, &mut ids)?;
        let states = if trace_states {
            Some((stream.clone_dtoh(&carry)?, stream.clone_dtoh(&history)?))
        } else {
            None
        };
        stream.synchronize()?;

        for (idx, row) in rows.iter_mut().enumerate() {
            if lengths[idx] == 0 {
                continue;
            }
            let consumed = row.len as usize - 1;
            if let Some((carry, history)) = &states {
                let c = &carry[idx * word_count..(idx + 1) * word_count];
                let h = &history[idx * shift_count..(idx + 1) * shift_count];
                row.boundaries.push(Boundary {
                    tokens_seen: consumed,
                    carry_i32le_sha256: state_hash(c.iter().map(|word| word.to_le_bytes())),
                    shift_hist_i32le_sha256: state_hash(h.iter().map(|word| word.to_le_bytes())),
                });
            }
            if row.emitted.len() == row.cap {
                row.stop = Some(Stop::Cap);
                lengths[idx] = 0;
                continue;
            }
            let target = idx * stride + consumed;
            let next = ids[target];
            require(
                usize::from(next) < VOCAB,
                "device emitted an ID outside the vocabulary",
            )?;
            row.emitted.push(next);
            let stop = match next {
                BOS => Some(Stop::InvalidBos),
                EOS => Some(Stop::Eos),
                _ => None,
            };
            if stop.is_some() {
                row.stop = stop;
                lengths[idx] = 0;
                continue;
            }
            // The next launch performs the commit. The EOS at the next
            // target position is masked in solely to ask for greedy readout.
            tokens[target] = next;
            mask[target] = 0;
            mask[target + 1] = 1;
            row.len += 1;
            lengths[idx] = row.len;
        }
    }

    rows.into_iter()
        .map(|row| {
            Ok(Capture {
                emitted: row.emitted,
                state_boundaries: row.boundaries,
                stop: row.stop.ok_or("unfinished device row")?,
            })
        })
        .collect()
}
