use super::*;
use cudarc::driver::{
    CudaContext, CudaFunction, CudaSlice, CudaStream, LaunchConfig, Ptx, PushKernelArg,
};
use std::sync::Arc;
use uor_r4_native_vector::butterfly_rotor_v4::SHIFT_MIX_TAPS_V4;

pub fn capture(
    model: &ButterflyV4Model,
    checkpoint: &[u8],
    rows: &[Request],
    stock: &[u8],
    observer: &[u8],
    gpu: &str,
) -> Result<Vec<Row>> {
    require(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1")
            && std::env::var("CUDA_DISABLE_JIT").as_deref() == Ok("1")
            && std::env::var_os("CUDA_FORCE_PTX_JIT").is_none()
            && std::env::var_os("CUDA_FORCE_JIT").is_none(),
        "CUDA JIT must be disabled",
    )?;
    let device = Device::new(model, checkpoint, stock, observer, gpu)?;
    let mut result = Vec::with_capacity(rows.len());
    for batch in rows.chunks(32) {
        result.extend(device.capture(batch)?);
    }
    Ok(result)
}

pub struct Device<'a> {
    pub model: &'a ButterflyV4Model,
    stream: Arc<CudaStream>,
    stock: CudaFunction,
    observer: CudaFunction,
    weights: CudaSlice<i16>,
    perm: CudaSlice<u16>,
    inverse: CudaSlice<u16>,
}

impl<'a> Device<'a> {
    pub fn new(
        model: &'a ButterflyV4Model,
        checkpoint: &[u8],
        stock: &[u8],
        observer: &[u8],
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
        let observer = ctx
            .load_module(Ptx::from_binary(observer.to_vec()))?
            .load_function("bfy_v4_tail_pkm_records_kernel")?;
        // Stock FlatV4AdamWBuffers::pack uses the same order as the v1 codec
        // following its fixed 60-byte header and full u16 vocabulary permutation.
        // The lossless codec round trip has already passed in release preflight.
        let parameters = &checkpoint[60 + 2 * VOCAB..checkpoint.len() - 8];
        require(
            parameters.len() == 2 * model.param_count(),
            "wrong flat parameter width",
        )?;
        let packed: Vec<i16> = parameters
            .chunks_exact(2)
            .map(|word| i16::from_le_bytes([word[0], word[1]]))
            .collect();
        let weights = stream.clone_htod(&packed)?;
        let perm = stream.clone_htod(&model.vocab_perm)?;
        let inverse = stream.clone_htod(&model.vocab_inv)?;
        Ok(Self {
            model,
            stream,
            stock,
            observer,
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
            .map(|(i, request)| {
                let winner = stock.winners[i];
                let carry = i * width..(i + 1) * width;
                let shift = i * shift_width..(i + 1) * shift_width;
                let width = LAYERS * HEADS * 12;
                let route = i * width..(i + 1) * width;
                let width = DIM * TAIL_VECTORS;
                let tail = i * width..(i + 1) * width;
                require(
                    winner == observed.winners[i]
                        && stock.carry[carry.clone()] == observed.carry[carry.clone()]
                        && stock.shift[shift.clone()] == observed.shift[shift.clone()]
                        && stock.mass[i] == observed.mass[i],
                    &format!("observer disagrees with stock at prefix {}", request.id),
                )?;
                row(
                    request,
                    winner,
                    &stock.carry[carry],
                    &stock.shift[shift],
                    &observed.routes[route],
                    &observed.tail[tail],
                )
            })
            .collect()
    }

    fn run(&self, rows: &[Request], observe: bool) -> Result<Outcome> {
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
            tokens.push(1);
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
        let mut trace = if observe {
            Some((
                stream.clone_htod(&vec![i32::MIN; count * LAYERS * HEADS * 12])?,
                stream.clone_htod(&vec![i32::MIN; count * DIM * TAIL_VECTORS])?,
            ))
        } else {
            None
        };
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
        let kernel = if observe { &self.observer } else { &self.stock };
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
        if let Some((routes, tail)) = trace.as_mut() {
            args.arg(routes).arg(tail);
        }
        // One block per row, with disjoint token, state and observation ranges.
        unsafe { args.launch(config)? };
        let carry = stream.clone_dtoh(&carry_d)?;
        let shift = stream.clone_dtoh(&shift_d)?;
        let greedy = stream.clone_dtoh(&greedy)?;
        let mass = stream.clone_dtoh(&mass)?;
        let (routes, tail) = if let Some((routes, tail)) = trace {
            (stream.clone_dtoh(&routes)?, stream.clone_dtoh(&tail)?)
        } else {
            (Vec::new(), Vec::new())
        };
        stream.synchronize()?;
        let (winners, mass) = offsets
            .into_iter()
            .zip(lengths)
            .map(|(offset, len)| {
                let end = offset as usize + len as usize - 1;
                (greedy[end], mass[end])
            })
            .unzip();
        Ok(Outcome {
            winners,
            carry,
            shift,
            mass,
            routes,
            tail,
        })
    }
}

struct Outcome {
    winners: Vec<u16>,
    carry: Vec<i32>,
    shift: Vec<i32>,
    mass: Vec<u64>,
    routes: Vec<i32>,
    tail: Vec<i32>,
}
