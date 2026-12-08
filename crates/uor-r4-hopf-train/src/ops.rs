//! candle custom ops over the nvcc kernels: the ternary and 6-bit straight-through quantizers (the
//! Studio's exact packers, gate G4) and the fused causal Tsallis-16 attention with its exact
//! backward. Inputs must be contiguous f32; callers make them so.

use std::sync::Mutex;

use candle_core::backend::BackendStorage;
use candle_core::cuda::cudarc::driver::{CudaSlice, LaunchConfig, PushKernelArg};
use candle_core::{
    bail, CpuStorage, CudaStorage, CustomOp1, CustomOp3, Layout, Result, Shape, Tensor,
};

use crate::gpu::PTX;
use crate::studio::BLOCK;

const MODULE: &str = "uor_r4_hopf_kernels";
const THREADS: u32 = 128;

fn check(layout: &Layout, what: &str) -> Result<usize> {
    if !layout.is_contiguous() {
        bail!("{what}: input must be contiguous")
    }
    Ok(layout.start_offset())
}

/// One thread per item in 256-thread blocks (the packers hold a 32-float block in registers).
fn grid256(n: usize) -> LaunchConfig {
    LaunchConfig {
        grid_dim: ((n as u32).div_ceil(256), 1, 1),
        block_dim: (256, 1, 1),
        shared_mem_bytes: 0,
    }
}

fn wrap<E: std::fmt::Display>(e: E) -> candle_core::Error {
    candle_core::Error::Msg(e.to_string())
}

/// Ternary straight-through quantizer of a 2-D weight: forward `q * scale`, gradient passed as is.
pub struct TernarySte;

impl CustomOp1 for TernarySte {
    fn name(&self) -> &'static str {
        "ternary-ste"
    }
    fn cpu_fwd(&self, s: &CpuStorage, l: &Layout) -> Result<(CpuStorage, Shape)> {
        let (rows, cols) = l.shape().dims2()?;
        let o = check(l, "ternary-ste")?;
        let w = &s.as_slice::<f32>()?[o..o + rows * cols];
        let (_, deq) = crate::studio::w1_pack(w, rows, cols);
        Ok((CpuStorage::F32(deq), l.shape().clone()))
    }
    fn cuda_fwd(&self, s: &CudaStorage, l: &Layout) -> Result<(CudaStorage, Shape)> {
        let (rows, cols) = l.shape().dims2()?;
        let o = check(l, "ternary-ste")?;
        let dev = s.device().clone();
        let w = s.as_cuda_slice::<f32>()?.slice(o..o + rows * cols);
        let blocks = cols.div_ceil(BLOCK);
        let mut bits = dev.alloc_zeros::<u32>(rows * blocks * 2)?;
        let mut scales = dev.alloc_zeros::<f32>(rows * blocks)?;
        let mut deq = dev.alloc_zeros::<f32>(rows * cols)?;
        let f = dev.get_or_load_custom_func("w1_pack", MODULE, PTX)?;
        let (r, c, b) = (rows as u32, cols as u32, blocks as u32);
        let mut a = f.builder();
        a.arg(&w)
            .arg(&r)
            .arg(&c)
            .arg(&b)
            .arg(&mut bits)
            .arg(&mut scales)
            .arg(&mut deq);
        unsafe { a.launch(grid256(rows * blocks)) }.map_err(wrap)?;
        Ok((CudaStorage::wrap_cuda_slice(deq, dev), l.shape().clone()))
    }
    fn bwd(&self, _arg: &Tensor, _res: &Tensor, grad: &Tensor) -> Result<Option<Tensor>> {
        Ok(Some(grad.clone()))
    }
}

/// The Studio's 6-bit activation quantizer over the last axis in 32-blocks, straight-through.
pub struct X6Ste;

impl CustomOp1 for X6Ste {
    fn name(&self) -> &'static str {
        "x6-ste"
    }
    fn cpu_fwd(&self, s: &CpuStorage, l: &Layout) -> Result<(CpuStorage, Shape)> {
        let cols = *l.shape().dims().last().unwrap();
        let rows = l.shape().elem_count() / cols;
        let o = check(l, "x6-ste")?;
        let x = &s.as_slice::<f32>()?[o..o + rows * cols];
        let (_, deq) = crate::studio::x6_quant(x, rows, cols);
        Ok((CpuStorage::F32(deq), l.shape().clone()))
    }
    fn cuda_fwd(&self, s: &CudaStorage, l: &Layout) -> Result<(CudaStorage, Shape)> {
        let cols = *l.shape().dims().last().unwrap();
        let rows = l.shape().elem_count() / cols;
        let o = check(l, "x6-ste")?;
        let dev = s.device().clone();
        let x = s.as_cuda_slice::<f32>()?.slice(o..o + rows * cols);
        let blocks = cols.div_ceil(BLOCK);
        let mut planes = dev.alloc_zeros::<u32>(rows * blocks * 7)?;
        let mut scales = dev.alloc_zeros::<f32>(rows * blocks)?;
        let mut deq = dev.alloc_zeros::<f32>(rows * cols)?;
        let f = dev.get_or_load_custom_func("x6_quant", MODULE, PTX)?;
        let (r, c, b) = (rows as u32, cols as u32, blocks as u32);
        let mut a = f.builder();
        a.arg(&x)
            .arg(&r)
            .arg(&c)
            .arg(&b)
            .arg(&mut planes)
            .arg(&mut scales)
            .arg(&mut deq);
        unsafe { a.launch(grid256(rows * blocks)) }.map_err(wrap)?;
        Ok((CudaStorage::wrap_cuda_slice(deq, dev), l.shape().clone()))
    }
    fn bwd(&self, _arg: &Tensor, _res: &Tensor, grad: &Tensor) -> Result<Option<Tensor>> {
        Ok(Some(grad.clone()))
    }
}

#[derive(Clone, Copy)]
struct Dims {
    b: usize,
    h: usize,
    kv: usize,
    t: usize,
    d: usize,
}

impl Dims {
    fn args(&self) -> (u32, u32, u32, u32, u32) {
        (
            self.b as u32,
            self.h as u32,
            self.kv as u32,
            self.t as u32,
            self.d as u32,
        )
    }
    fn denom(&self) -> f32 {
        (self.d as f64).sqrt() as f32
    }
}

/// Causal Tsallis-16 attention, q [B,H,T,D], k and v [B,KV,T,D] → out [B,H,T,D].
pub struct TsallisAttn {
    dims: Dims,
    stats: Mutex<Option<CudaSlice<f32>>>,
}

pub fn tsallis_attn(q: &Tensor, k: &Tensor, v: &Tensor) -> Result<Tensor> {
    let (b, h, t, d) = q.dims4()?;
    let (_, kv, _, _) = k.dims4()?;
    if h % kv != 0 {
        bail!("tsallis_attn: unsupported shape h={h} kv={kv}")
    }
    // GQA: head h reads kv head h / (H / KV), the torch repeat_interleave order.
    let rep = |x: &Tensor| -> Result<Tensor> {
        if kv == h {
            return x.contiguous();
        }
        x.unsqueeze(2)?
            .broadcast_as((b, kv, h / kv, t, d))?
            .reshape((b, h, t, d))
    };
    let (k, v) = (rep(k)?, rep(v)?);
    // The kernel divides by sqrt(D) itself, so no separate scaled copy of the scores is kept.
    let raw = q.contiguous()?.matmul(&k.t()?)?;
    let p = raw.apply_op1(TsallisRows {
        denom: (d as f64).sqrt() as f32,
    })?;
    p.matmul(&v)
}

/// The Tsallis-16 step over causal rows of raw scores q·k [.., T, T] (divided by `denom` inside) → p,
/// with the exact backward of the
/// reference's clamp, power, normalisation and amax.
pub struct TsallisRows {
    pub denom: f32,
}

const ROW_THREADS: u32 = 256;

fn rows_cfg(rows: usize) -> LaunchConfig {
    LaunchConfig {
        grid_dim: (rows as u32, 1, 1),
        block_dim: (ROW_THREADS, 1, 1),
        shared_mem_bytes: 0,
    }
}

impl CustomOp1 for TsallisRows {
    fn name(&self) -> &'static str {
        "tsallis-rows"
    }
    fn cpu_fwd(&self, _: &CpuStorage, _: &Layout) -> Result<(CpuStorage, Shape)> {
        bail!("tsallis-rows is CUDA only")
    }
    fn cuda_fwd(&self, s: &CudaStorage, l: &Layout) -> Result<(CudaStorage, Shape)> {
        let dims = l.shape().dims();
        let t = *dims.last().unwrap();
        // The kernel takes the query index as row % T, so the scores must be square (T x T).
        if dims.len() < 2 || dims[dims.len() - 2] != t {
            bail!("tsallis-rows needs square causal scores, got {dims:?}");
        }
        let n = l.shape().elem_count();
        let o = check(l, "tsallis-rows")?;
        let dev = s.device().clone();
        let s = s.as_cuda_slice::<f32>()?.slice(o..o + n);
        let mut p = unsafe { dev.alloc::<f32>(n)? };
        let f = dev.get_or_load_custom_func("tsallis_rows_fwd", MODULE, PTX)?;
        let tt = t as u32;
        let mut a = f.builder();
        a.arg(&s).arg(&mut p).arg(&tt).arg(&self.denom);
        unsafe { a.launch(rows_cfg(n / t)) }.map_err(wrap)?;
        Ok((CudaStorage::wrap_cuda_slice(p, dev), l.shape().clone()))
    }
    fn bwd(&self, s: &Tensor, p: &Tensor, grad: &Tensor) -> Result<Option<Tensor>> {
        let ds = s.contiguous()?.apply_op3_no_bwd(
            &p.contiguous()?,
            &grad.contiguous()?,
            &TsallisRowsBwd { denom: self.denom },
        )?;
        Ok(Some(ds))
    }
}

struct TsallisRowsBwd {
    denom: f32,
}

impl CustomOp3 for TsallisRowsBwd {
    fn name(&self) -> &'static str {
        "tsallis-rows-bwd"
    }
    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> Result<(CpuStorage, Shape)> {
        bail!("tsallis-rows is CUDA only")
    }
    fn cuda_fwd(
        &self,
        ss: &CudaStorage,
        sl: &Layout,
        ps: &CudaStorage,
        pl: &Layout,
        gs: &CudaStorage,
        gl: &Layout,
    ) -> Result<(CudaStorage, Shape)> {
        let t = *sl.shape().dims().last().unwrap();
        let n = sl.shape().elem_count();
        let (so, po, go) = (check(sl, "s")?, check(pl, "p")?, check(gl, "dp")?);
        let dev = ss.device().clone();
        let s = ss.as_cuda_slice::<f32>()?.slice(so..so + n);
        let p = ps.as_cuda_slice::<f32>()?.slice(po..po + n);
        let g = gs.as_cuda_slice::<f32>()?.slice(go..go + n);
        let mut ds = unsafe { dev.alloc::<f32>(n)? };
        let f = dev.get_or_load_custom_func("tsallis_rows_bwd", MODULE, PTX)?;
        let tt = t as u32;
        let mut a = f.builder();
        a.arg(&s)
            .arg(&p)
            .arg(&g)
            .arg(&mut ds)
            .arg(&tt)
            .arg(&self.denom);
        unsafe { a.launch(rows_cfg(n / t)) }.map_err(wrap)?;
        Ok((CudaStorage::wrap_cuda_slice(ds, dev), sl.shape().clone()))
    }
}

/// The original fused kernel (one block per query row, scores recomputed in the backward). Kept for
/// A/B against `tsallis_attn` in `hopf-parity attn`.
pub fn tsallis_attn_fused(q: &Tensor, k: &Tensor, v: &Tensor) -> Result<Tensor> {
    let (b, h, t, d) = q.dims4()?;
    let (_, kv, _, _) = k.dims4()?;
    if h % kv != 0 || d > 4 * THREADS as usize {
        bail!("tsallis_attn: unsupported shape h={h} kv={kv} d={d}")
    }
    let op = TsallisAttn {
        dims: Dims { b, h, kv, t, d },
        stats: Mutex::new(None),
    };
    q.contiguous()?
        .apply_op3(&k.contiguous()?, &v.contiguous()?, op)
}

impl CustomOp3 for TsallisAttn {
    fn name(&self) -> &'static str {
        "tsallis-attn"
    }
    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> Result<(CpuStorage, Shape)> {
        bail!("tsallis-attn is CUDA only")
    }
    fn cuda_fwd(
        &self,
        qs: &CudaStorage,
        ql: &Layout,
        ks: &CudaStorage,
        kl: &Layout,
        vs: &CudaStorage,
        vl: &Layout,
    ) -> Result<(CudaStorage, Shape)> {
        let Dims { b, h, kv, t, d } = self.dims;
        let dev = qs.device().clone();
        let (qo, ko, vo) = (check(ql, "q")?, check(kl, "k")?, check(vl, "v")?);
        let q = qs.as_cuda_slice::<f32>()?.slice(qo..qo + b * h * t * d);
        let k = ks.as_cuda_slice::<f32>()?.slice(ko..ko + b * kv * t * d);
        let v = vs.as_cuda_slice::<f32>()?.slice(vo..vo + b * kv * t * d);
        let mut out = dev.alloc_zeros::<f32>(b * h * t * d)?;
        let mut stats = dev.alloc_zeros::<f32>(b * h * t * 2)?;
        let f = dev.get_or_load_custom_func("attn_fwd", MODULE, PTX)?;
        let (ab, ah, akv, at, ad) = self.dims.args();
        let denom = self.dims.denom();
        let mut a = f.builder();
        a.arg(&q).arg(&k).arg(&v).arg(&mut out).arg(&mut stats);
        a.arg(&ab).arg(&ah).arg(&akv).arg(&at).arg(&ad).arg(&denom);
        let cfg = LaunchConfig {
            grid_dim: ((b * h * t) as u32, 1, 1),
            block_dim: (THREADS, 1, 1),
            shared_mem_bytes: ((t + THREADS as usize + d) * 4) as u32,
        };
        unsafe { a.launch(cfg) }.map_err(wrap)?;
        *self.stats.lock().unwrap() = Some(stats);
        Ok((
            CudaStorage::wrap_cuda_slice(out, dev),
            Shape::from((b, h, t, d)),
        ))
    }
    fn bwd(
        &self,
        q: &Tensor,
        k: &Tensor,
        v: &Tensor,
        _res: &Tensor,
        grad: &Tensor,
    ) -> Result<(Option<Tensor>, Option<Tensor>, Option<Tensor>)> {
        let Dims { b, h, kv, t, d } = self.dims;
        let stats = self
            .stats
            .lock()
            .unwrap()
            .take()
            .expect("tsallis-attn backward ran twice");
        let nq = b * h * t * d;
        let nk = b * kv * t * d;
        let qd = Tensor::cat(&[q.flatten_all()?, grad.contiguous()?.flatten_all()?], 0)?;
        let op = AttnBwd {
            dims: self.dims,
            stats: Mutex::new(Some(stats)),
        };
        let g = qd.apply_op3_no_bwd(&k.contiguous()?, &v.contiguous()?, &op)?;
        let dq = g.narrow(0, 0, nq)?.reshape((b, h, t, d))?;
        let dk = g.narrow(0, nq, nk)?.reshape((b, kv, t, d))?;
        let dv = g.narrow(0, nq + nk, nk)?.reshape((b, kv, t, d))?;
        Ok((Some(dq), Some(dk), Some(dv)))
    }
}

/// The backward pass as an op on (q ‖ dout, k, v) returning dq ‖ dk ‖ dv.
struct AttnBwd {
    dims: Dims,
    stats: Mutex<Option<CudaSlice<f32>>>,
}

impl CustomOp3 for AttnBwd {
    fn name(&self) -> &'static str {
        "tsallis-attn-bwd"
    }
    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> Result<(CpuStorage, Shape)> {
        bail!("tsallis-attn is CUDA only")
    }
    fn cuda_fwd(
        &self,
        qs: &CudaStorage,
        ql: &Layout,
        ks: &CudaStorage,
        kl: &Layout,
        vs: &CudaStorage,
        vl: &Layout,
    ) -> Result<(CudaStorage, Shape)> {
        let Dims { b, h, kv, t, d } = self.dims;
        let dev = qs.device().clone();
        let (nq, nk) = (b * h * t * d, b * kv * t * d);
        let (qo, ko, vo) = (check(ql, "q")?, check(kl, "k")?, check(vl, "v")?);
        let qall = qs.as_cuda_slice::<f32>()?;
        let q = qall.slice(qo..qo + nq);
        let dout = qall.slice(qo + nq..qo + 2 * nq);
        let k = ks.as_cuda_slice::<f32>()?.slice(ko..ko + nk);
        let v = vs.as_cuda_slice::<f32>()?.slice(vo..vo + nk);
        let stats = self.stats.lock().unwrap().take().unwrap();
        let mut g = dev.alloc_zeros::<f32>(nq + 2 * nk)?;
        let mut rstats = dev.alloc_zeros::<f32>(b * h * t * 2)?;
        let (ab, ah, akv, at, ad) = self.dims.args();
        let denom = self.dims.denom();
        {
            let mut dq = g.slice_mut(0..nq);
            let f = dev.get_or_load_custom_func("attn_bwd_q", MODULE, PTX)?;
            let mut a = f.builder();
            a.arg(&q)
                .arg(&k)
                .arg(&v)
                .arg(&dout)
                .arg(&stats)
                .arg(&mut dq)
                .arg(&mut rstats);
            a.arg(&ab).arg(&ah).arg(&akv).arg(&at).arg(&ad).arg(&denom);
            let cfg = LaunchConfig {
                grid_dim: ((b * h * t) as u32, 1, 1),
                block_dim: (THREADS, 1, 1),
                shared_mem_bytes: ((t + THREADS as usize + 2 * d) * 4) as u32,
            };
            unsafe { a.launch(cfg) }.map_err(wrap)?;
        }
        {
            let (_, mut rest) = g.split_at_mut(nq);
            let (mut dk, mut dv) = rest.split_at_mut(nk);
            let f = dev.get_or_load_custom_func("attn_bwd_kv", MODULE, PTX)?;
            let mut a = f.builder();
            a.arg(&q)
                .arg(&k)
                .arg(&v)
                .arg(&dout)
                .arg(&stats)
                .arg(&rstats)
                .arg(&mut dk)
                .arg(&mut dv);
            a.arg(&ab).arg(&ah).arg(&akv).arg(&at).arg(&ad).arg(&denom);
            let cfg = LaunchConfig {
                grid_dim: ((b * kv * t) as u32, 1, 1),
                block_dim: (THREADS, 1, 1),
                shared_mem_bytes: ((2 * t + 2 * d) * 4) as u32,
            };
            unsafe { a.launch(cfg) }.map_err(wrap)?;
        }
        Ok((
            CudaStorage::wrap_cuda_slice(g, dev),
            Shape::from(nq + 2 * nk),
        ))
    }
}
