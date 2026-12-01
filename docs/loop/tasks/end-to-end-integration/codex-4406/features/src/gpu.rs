use super::*;
use cudarc::driver::{CudaFunction, CudaSlice, CudaStream};
use std::sync::Arc;

pub struct Device<'a> {
    pub model: &'a ButterflyV4Model,
    stream: Arc<CudaStream>,
    stock: CudaFunction,
    features: CudaFunction,
    weights: CudaSlice<i16>,
    perm: CudaSlice<u16>,
    inverse: CudaSlice<u16>,
}

impl<'a> Device<'a> {
    pub fn new(
        model: &'a ButterflyV4Model,
        stock: &[u8],
        features: &[u8],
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
            ctx.compute_capability()? == (8, 9) && ctx.name()?.contains("RTX 4090"),
            "expected the physical RTX 4090 SM89",
        )?;
        let stream = ctx.default_stream();
        let stock = ctx
            .load_module(Ptx::from_binary(stock.to_vec()))?
            .load_function("bfy_v4_eval_records_kernel")?;
        let features = ctx
            .load_module(Ptx::from_binary(features.to_vec()))?
            .load_function("bfy_v4_feature_records_kernel")?;
        let packed = FlatV4AdamWBuffers::pack(model, &ButterflyV4AdamState::zeros(model.cfg));
        let weights = stream.clone_htod(&packed.weights)?;
        let perm = stream.clone_htod(&model.vocab_perm)?;
        let inverse = stream.clone_htod(&model.vocab_inv)?;
        Ok(Self {
            model,
            stream,
            stock,
            features,
            weights,
            perm,
            inverse,
        })
    }

    pub fn capture(&self, rows: &[Request]) -> Result<Vec<Row>> {
        let stock = self.run(rows, false)?;
        let observed = self.run(rows, true)?;
        let cfg = self.model.cfg;
        let width = cfg.layers * cfg.dim;
        let shift_width = width * (SHIFT_MIX_TAPS_V4 - 1);
        rows.iter()
            .enumerate()
            .map(|(i, row)| {
                let winner = stock.winners[i];
                let carry = i * width..(i + 1) * width;
                let shift = i * shift_width..(i + 1) * shift_width;
                let feature = i * cfg.dim..(i + 1) * cfg.dim;
                require(
                    winner != BOS && usize::from(winner) < VOCAB,
                    &format!("stock emitted an invalid winner at prefix {}", row.id),
                )?;
                require(
                    winner == observed.winners[i]
                        && stock.carry[carry.clone()] == observed.carry[carry.clone()]
                        && stock.shift[shift.clone()] == observed.shift[shift.clone()],
                    &format!("feature readback disagrees with stock at prefix {}", row.id),
                )?;
                Ok(Row {
                    id: row.id,
                    winner,
                    h_coarse: observed.coarse[feature.clone()].to_vec(),
                    h_fine: observed.fine[feature].to_vec(),
                    carry_i32le_sha256: hash_words(
                        stock.carry[carry].iter().map(|word| word.to_le_bytes()),
                    ),
                    shift_hist_i32le_sha256: hash_words(
                        stock.shift[shift].iter().map(|word| word.to_le_bytes()),
                    ),
                })
            })
            .collect()
    }

    fn run(&self, rows: &[Request], capture_features: bool) -> Result<Outcome> {
        let stream = &self.stream;
        let cfg = self.model.cfg;
        let width = cfg.layers * cfg.dim;
        let shift_width = width * (SHIFT_MIX_TAPS_V4 - 1);
        let count = rows.len();
        let mut tokens = Vec::new();
        let mut masks = Vec::new();
        let mut offsets = Vec::with_capacity(count);
        let mut lengths = Vec::with_capacity(count);
        for row in rows {
            offsets.push(tokens.len() as u64);
            lengths.push((row.prefix.len() + 1) as u32);
            tokens.extend_from_slice(&row.prefix);
            // Diagnostic target selects the boundary but is never consumed.
            tokens.push(EOS);
            masks.resize(tokens.len(), 0u8);
            masks[tokens.len() - 1] = 1;
        }
        let tokens = stream.clone_htod(&tokens)?;
        let masks = stream.clone_htod(&masks)?;
        let offsets_d = stream.clone_htod(&offsets)?;
        let lengths_d = stream.clone_htod(&lengths)?;
        let mut carry_d = stream.alloc_zeros::<i32>(count * width)?;
        let mut shift_d = stream.alloc_zeros::<i32>(count * shift_width)?;
        let mut mass = stream.alloc_zeros::<u64>(tokens.len())?;
        let mut greedy = stream.alloc_zeros::<u16>(tokens.len())?;
        let mut coarse = stream.alloc_zeros::<i32>(count * cfg.dim)?;
        let mut fine = stream.alloc_zeros::<i32>(count * cfg.dim)?;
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
        let kernel = if capture_features {
            &self.features
        } else {
            &self.stock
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
        if capture_features {
            args.arg(&mut coarse).arg(&mut fine);
        }
        // One block per row, with disjoint token, state and feature ranges.
        unsafe { args.launch(config)? };
        let carry = stream.clone_dtoh(&carry_d)?;
        let shift = stream.clone_dtoh(&shift_d)?;
        let greedy = stream.clone_dtoh(&greedy)?;
        let (coarse, fine) = if capture_features {
            (stream.clone_dtoh(&coarse)?, stream.clone_dtoh(&fine)?)
        } else {
            (Vec::new(), Vec::new())
        };
        stream.synchronize()?;
        let winners = offsets
            .into_iter()
            .zip(lengths)
            .map(|(offset, len)| greedy[offset as usize + len as usize - 1])
            .collect();
        Ok(Outcome {
            winners,
            carry,
            shift,
            coarse,
            fine,
        })
    }
}

struct Outcome {
    winners: Vec<u16>,
    carry: Vec<i32>,
    shift: Vec<i32>,
    coarse: Vec<i32>,
    fine: Vec<i32>,
}
