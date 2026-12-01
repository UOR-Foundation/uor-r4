use super::*;
use cudarc::driver::{CudaFunction, CudaSlice, CudaStream};
use std::sync::Arc;

pub const HEAD_WIDTH: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub carry: Vec<i32>,
    pub shift: Vec<i32>,
}

impl State {
    pub fn fingerprint(&self) -> Fingerprint {
        Fingerprint {
            carry_i32le_sha256: hash_words(self.carry.iter().map(|word| word.to_le_bytes())),
            shift_hist_i32le_sha256: hash_words(self.shift.iter().map(|word| word.to_le_bytes())),
        }
    }
}

pub struct Device<'a> {
    pub model: &'a ButterflyV4Model,
    stream: Arc<CudaStream>,
    stock: CudaFunction,
    splice: CudaFunction,
    weights: CudaSlice<i16>,
    perm: CudaSlice<u16>,
    inverse: CudaSlice<u16>,
}

#[derive(Clone, Copy)]
pub enum Mode {
    Stock,
    Replay,
    Sweep,
}

pub struct Regime<'a> {
    pub tokens: &'a [u16],
    pub initial: Option<&'a State>,
}

pub struct Outcome {
    pub state: State,
    pub winner: u16,
    pub coarse: Vec<i32>,
    pub fine: Vec<i32>,
}

impl<'a> Device<'a> {
    pub fn new(
        model: &'a ButterflyV4Model,
        stock: &[u8],
        splice: &[u8],
        expected: &str,
    ) -> Result<Self> {
        require(
            std::env::var("CUDA_VISIBLE_DEVICES")? == expected,
            "visible GPU differs from GO",
        )?;
        require(
            CudaContext::device_count()? == 1,
            "expected exactly one visible GPU",
        )?;
        let ctx = CudaContext::new(0)?;
        let uuid: String = ctx
            .uuid()?
            .bytes
            .iter()
            .map(|&byte| format!("{:02x}", byte as u8))
            .collect();
        let expected = expected
            .strip_prefix("GPU-")
            .ok_or("missing GPU UUID prefix")?
            .replace('-', "");
        require(
            uuid.eq_ignore_ascii_case(&expected),
            "driver GPU UUID differs from GO",
        )?;
        require(
            ctx.compute_capability()? == (8, 9),
            "expected a physical SM89 GPU",
        )?;
        let stream = ctx.default_stream();
        let stock = ctx
            .load_module(Ptx::from_binary(stock.to_vec()))?
            .load_function("bfy_v4_eval_records_kernel")?;
        let splice = ctx
            .load_module(Ptx::from_binary(splice.to_vec()))?
            .load_function("bfy_v4_splice_records_kernel")?;
        let packed = FlatV4AdamWBuffers::pack(model, &ButterflyV4AdamState::zeros(model.cfg));
        let weights = stream.clone_htod(&packed.weights)?;
        let perm = stream.clone_htod(&model.vocab_perm)?;
        let inverse = stream.clone_htod(&model.vocab_inv)?;
        Ok(Self {
            model,
            stream,
            stock,
            splice,
            weights,
            perm,
            inverse,
        })
    }

    pub fn run(&self, rows: &[Regime<'_>], mode: Mode) -> Result<Vec<Outcome>> {
        require(!rows.is_empty(), "empty device batch")?;
        let stream = &self.stream;
        let cfg = self.model.cfg;
        let width = cfg.layers * cfg.dim;
        let shift_width = width * (SHIFT_MIX_TAPS_V4 - 1);
        let count = rows.len();
        let mut carry = vec![0; count * width];
        let mut shift = vec![0; count * shift_width];
        let mut tokens = Vec::new();
        let mut masks = Vec::new();
        let mut offsets = Vec::with_capacity(count);
        let mut lengths = Vec::with_capacity(count);
        for (index, row) in rows.iter().enumerate() {
            require(!row.tokens.is_empty(), "empty evaluation suffix")?;
            offsets.push(tokens.len() as u64);
            lengths.push((row.tokens.len() + 1) as u32);
            tokens.extend_from_slice(row.tokens);
            // The masked sentinel selects a diagnostic target but is never consumed.
            tokens.push(EOS);
            masks.resize(tokens.len(), 0u8);
            masks[tokens.len() - 1] = 1;
            if let Some(state) = row.initial {
                require(
                    !matches!(mode, Mode::Stock),
                    "stock evaluator resets initial state",
                )?;
                carry[index * width..(index + 1) * width].copy_from_slice(&state.carry);
                shift[index * shift_width..(index + 1) * shift_width].copy_from_slice(&state.shift);
            }
        }
        let tokens = stream.clone_htod(&tokens)?;
        let masks = stream.clone_htod(&masks)?;
        let offsets_d = stream.clone_htod(&offsets)?;
        let lengths_d = stream.clone_htod(&lengths)?;
        let mut carry_d = stream.clone_htod(&carry)?;
        let mut shift_d = stream.clone_htod(&shift)?;
        let mut mass = stream.alloc_zeros::<u64>(tokens.len())?;
        let mut greedy = stream.alloc_zeros::<u16>(tokens.len())?;
        let mut coarse = stream.alloc_zeros::<i32>(count * HEAD_WIDTH)?;
        let mut fine = stream.alloc_zeros::<i32>(count * VOCAB)?;
        let (loss_code, loss_param) = cfg.loss_kind.code();
        let loss_code = u32::from(loss_code);
        let dim = cfg.dim as u32;
        let stages = dim.trailing_zeros();
        let layers = cfg.layers as u32;
        let vocab = cfg.vocab as u32;
        let branches = cfg.reglu_branches as u32;
        let heads = cfg.pkm_heads as u32;
        let sub_keys = cfg.pkm_sub_keys as u32;
        let head_dim = cfg.pkm_head_dim() as u32;
        let key_dim = cfg.pkm_key_dim() as u32;
        let reset_on_bos = 0u32;
        let carry_band = self.model.carry_band_nibbles()?;
        let config = LaunchConfig {
            grid_dim: (count as u32, 1, 1),
            block_dim: (dim.min(256), 1, 1),
            shared_mem_bytes: 0,
        };
        let kernel = if matches!(mode, Mode::Stock) {
            &self.stock
        } else {
            &self.splice
        };
        let mut args = stream.launch_builder(kernel);
        args.arg(&self.weights)
            .arg(&self.perm)
            .arg(&self.inverse)
            .arg(&tokens)
            .arg(&masks)
            .arg(&offsets_d)
            .arg(&lengths_d)
            .arg(&vocab)
            .arg(&dim)
            .arg(&stages)
            .arg(&layers)
            .arg(&branches)
            .arg(&heads)
            .arg(&sub_keys)
            .arg(&head_dim)
            .arg(&key_dim)
            .arg(&loss_code)
            .arg(&loss_param)
            .arg(&reset_on_bos)
            .arg(&carry_band)
            .arg(&mut carry_d)
            .arg(&mut shift_d)
            .arg(&mut mass)
            .arg(&mut greedy);
        let sweep = u32::from(matches!(mode, Mode::Sweep));
        if !matches!(mode, Mode::Stock) {
            args.arg(&sweep).arg(&mut coarse).arg(&mut fine);
        }
        // Every CUDA block owns separate state and disjoint flat token and output ranges.
        unsafe { args.launch(config)? };
        let carry = stream.clone_dtoh(&carry_d)?;
        let shift = stream.clone_dtoh(&shift_d)?;
        let greedy = stream.clone_dtoh(&greedy)?;
        let (coarse, fine) = if sweep != 0 {
            (stream.clone_dtoh(&coarse)?, stream.clone_dtoh(&fine)?)
        } else {
            (Vec::new(), Vec::new())
        };
        stream.synchronize()?;
        (0..count)
            .map(|i| {
                let winner = greedy[offsets[i] as usize + lengths[i] as usize - 1];
                require(
                    winner != BOS && usize::from(winner) < VOCAB,
                    "invalid kernel winner",
                )?;
                Ok(Outcome {
                    state: State {
                        carry: carry[i * width..(i + 1) * width].to_vec(),
                        shift: shift[i * shift_width..(i + 1) * shift_width].to_vec(),
                    },
                    winner,
                    coarse: coarse
                        .chunks_exact(HEAD_WIDTH)
                        .nth(i)
                        .unwrap_or_default()
                        .to_vec(),
                    fine: fine.chunks_exact(VOCAB).nth(i).unwrap_or_default().to_vec(),
                })
            })
            .collect()
    }
}
