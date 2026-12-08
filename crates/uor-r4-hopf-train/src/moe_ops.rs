//! Grouped MoE dispatch as candle custom ops over `src/moe.cu`: gather the routed tokens into an
//! expert-major padded buffer, and combine the expert outputs back with the top-k weights. Both
//! directions are gathers with a fixed order, so the result is deterministic.

use std::sync::Arc;

use candle_core::backend::BackendStorage;
use candle_core::cuda::cudarc::driver::{CudaSlice, LaunchConfig, PushKernelArg};
use candle_core::{
    bail, CpuStorage, CudaDevice, CudaStorage, CustomOp1, CustomOp2, Layout, Result, Shape, Tensor,
};

use crate::gpu::PTX;

const MODULE: &str = "uor_r4_hopf_kernels";

fn wrap<E: std::fmt::Display>(e: E) -> candle_core::Error {
    candle_core::Error::Msg(e.to_string())
}

fn rows(n: usize) -> LaunchConfig {
    LaunchConfig {
        grid_dim: (n as u32, 1, 1),
        block_dim: (256, 1, 1),
        shared_mem_bytes: 0,
    }
}

fn contiguous(l: &Layout, what: &str) -> Result<usize> {
    if !l.is_contiguous() {
        bail!("{what}: input must be contiguous")
    }
    Ok(l.start_offset())
}

/// The routing layout of one MoE layer. Slot `f = token * k + s`; padded row `p` in `0..rows`.
pub struct Dispatch {
    pub n: usize,
    pub k: usize,
    pub rows: usize,
    tok_of: CudaSlice<u32>,
    slot_of: CudaSlice<u32>,
    pos: CudaSlice<u32>,
}

impl Dispatch {
    /// `slots[e]` lists the slots routed to expert `e` in order; expert `e` gets `caps[e]` rows,
    /// laid out one expert after another.
    pub fn new(
        dev: &CudaDevice,
        n: usize,
        k: usize,
        slots: &[Vec<u32>],
        caps: &[usize],
    ) -> Result<Arc<Self>> {
        assert_eq!(slots.len(), caps.len());
        let nk = n * k;
        let rows = caps.iter().sum();
        let mut tok_of = vec![n as u32; rows];
        let mut slot_of = vec![nk as u32; rows];
        let mut pos = vec![u32::MAX; nk];
        let mut base = 0;
        for (list, &cap) in slots.iter().zip(caps) {
            assert!(list.len() <= cap);
            for (r, &f) in list.iter().enumerate() {
                let p = base + r;
                tok_of[p] = f / k as u32;
                slot_of[p] = f;
                pos[f as usize] = p as u32;
            }
            base += cap;
        }
        if pos.contains(&u32::MAX) {
            bail!("moe dispatch: a slot has no row")
        }
        Ok(Arc::new(Dispatch {
            n,
            k,
            rows,
            tok_of: dev.clone_htod(&tok_of)?,
            slot_of: dev.clone_htod(&slot_of)?,
            pos: dev.clone_htod(&pos)?,
        }))
    }
}

/// x [n, C] → xs [rows, C], zeros in padding rows.
pub struct Gather(pub Arc<Dispatch>);

impl CustomOp1 for Gather {
    fn name(&self) -> &'static str {
        "moe-gather"
    }
    fn cpu_fwd(&self, _: &CpuStorage, _: &Layout) -> Result<(CpuStorage, Shape)> {
        bail!("moe-gather is CUDA only")
    }
    fn cuda_fwd(&self, s: &CudaStorage, l: &Layout) -> Result<(CudaStorage, Shape)> {
        let (n, c) = l.shape().dims2()?;
        let d = &self.0;
        if n != d.n {
            bail!("moe-gather: {n} rows, dispatch has {}", d.n)
        }
        let o = contiguous(l, "moe-gather")?;
        let dev = s.device().clone();
        let x = s.as_cuda_slice::<f32>()?.slice(o..o + n * c);
        let mut xs = unsafe { dev.alloc::<f32>(d.rows * c)? };
        let f = dev.get_or_load_custom_func("moe_gather", MODULE, PTX)?;
        let (nn, cc) = (n as u32, c as u32);
        let mut a = f.builder();
        a.arg(&x).arg(&d.tok_of).arg(&mut xs).arg(&nn).arg(&cc);
        unsafe { a.launch(rows(d.rows)) }.map_err(wrap)?;
        Ok((
            CudaStorage::wrap_cuda_slice(xs, dev),
            Shape::from((d.rows, c)),
        ))
    }
    fn bwd(&self, _x: &Tensor, _res: &Tensor, grad: &Tensor) -> Result<Option<Tensor>> {
        Ok(Some(
            grad.contiguous()?
                .apply_op1_no_bwd(&GatherBwd(self.0.clone()))?,
        ))
    }
}

/// g [rows, C] → gx [n, C], each token summing its k slots in slot order.
struct GatherBwd(Arc<Dispatch>);

impl CustomOp1 for GatherBwd {
    fn name(&self) -> &'static str {
        "moe-gather-bwd"
    }
    fn cpu_fwd(&self, _: &CpuStorage, _: &Layout) -> Result<(CpuStorage, Shape)> {
        bail!("moe-gather-bwd is CUDA only")
    }
    fn cuda_fwd(&self, s: &CudaStorage, l: &Layout) -> Result<(CudaStorage, Shape)> {
        let (r, c) = l.shape().dims2()?;
        let d = &self.0;
        assert_eq!(r, d.rows);
        let o = contiguous(l, "moe-gather-bwd")?;
        let dev = s.device().clone();
        let g = s.as_cuda_slice::<f32>()?.slice(o..o + r * c);
        let mut gx = unsafe { dev.alloc::<f32>(d.n * c)? };
        let f = dev.get_or_load_custom_func("moe_gather_bwd", MODULE, PTX)?;
        let (kk, cc) = (d.k as u32, c as u32);
        let mut a = f.builder();
        a.arg(&g).arg(&d.pos).arg(&mut gx).arg(&kk).arg(&cc);
        unsafe { a.launch(rows(d.n)) }.map_err(wrap)?;
        Ok((CudaStorage::wrap_cuda_slice(gx, dev), Shape::from((d.n, c))))
    }
}

/// (y [rows, C], w [n*k]) → out [n, C] = Σ_s w[f] · y[pos[f]].
pub struct Combine(pub Arc<Dispatch>);

impl CustomOp2 for Combine {
    fn name(&self) -> &'static str {
        "moe-combine"
    }
    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> Result<(CpuStorage, Shape)> {
        bail!("moe-combine is CUDA only")
    }
    fn cuda_fwd(
        &self,
        ys: &CudaStorage,
        yl: &Layout,
        ws: &CudaStorage,
        wl: &Layout,
    ) -> Result<(CudaStorage, Shape)> {
        let (r, c) = yl.shape().dims2()?;
        let d = &self.0;
        assert_eq!(r, d.rows);
        assert_eq!(wl.shape().elem_count(), d.n * d.k);
        let (yo, wo) = (
            contiguous(yl, "moe-combine y")?,
            contiguous(wl, "moe-combine w")?,
        );
        let dev = ys.device().clone();
        let y = ys.as_cuda_slice::<f32>()?.slice(yo..yo + r * c);
        let w = ws.as_cuda_slice::<f32>()?.slice(wo..wo + d.n * d.k);
        let mut out = unsafe { dev.alloc::<f32>(d.n * c)? };
        let f = dev.get_or_load_custom_func("moe_combine", MODULE, PTX)?;
        let (kk, cc) = (d.k as u32, c as u32);
        let mut a = f.builder();
        a.arg(&y)
            .arg(&w)
            .arg(&d.pos)
            .arg(&mut out)
            .arg(&kk)
            .arg(&cc);
        unsafe { a.launch(rows(d.n)) }.map_err(wrap)?;
        Ok((
            CudaStorage::wrap_cuda_slice(out, dev),
            Shape::from((d.n, c)),
        ))
    }
    fn bwd(
        &self,
        y: &Tensor,
        w: &Tensor,
        _res: &Tensor,
        grad: &Tensor,
    ) -> Result<(Option<Tensor>, Option<Tensor>)> {
        let g = grad.contiguous()?;
        let dy = g.apply_op2_no_bwd(&w.contiguous()?, &CombineBwdY(self.0.clone()))?;
        let dw = g
            .apply_op2_no_bwd(&y.contiguous()?, &CombineBwdW(self.0.clone()))?
            .reshape(w.shape())?;
        Ok((Some(dy), Some(dw)))
    }
}

/// (dout [n, C], w [n*k]) → dy [rows, C].
struct CombineBwdY(Arc<Dispatch>);

impl CustomOp2 for CombineBwdY {
    fn name(&self) -> &'static str {
        "moe-combine-bwd-y"
    }
    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> Result<(CpuStorage, Shape)> {
        bail!("moe-combine-bwd-y is CUDA only")
    }
    fn cuda_fwd(
        &self,
        gs: &CudaStorage,
        gl: &Layout,
        ws: &CudaStorage,
        wl: &Layout,
    ) -> Result<(CudaStorage, Shape)> {
        let (n, c) = gl.shape().dims2()?;
        let d = &self.0;
        let (go, wo) = (contiguous(gl, "dout")?, contiguous(wl, "w")?);
        let dev = gs.device().clone();
        let g = gs.as_cuda_slice::<f32>()?.slice(go..go + n * c);
        let w = ws.as_cuda_slice::<f32>()?.slice(wo..wo + d.n * d.k);
        let mut dy = unsafe { dev.alloc::<f32>(d.rows * c)? };
        let f = dev.get_or_load_custom_func("moe_combine_bwd_y", MODULE, PTX)?;
        let (nk, kk, cc) = ((d.n * d.k) as u32, d.k as u32, c as u32);
        let mut a = f.builder();
        a.arg(&g)
            .arg(&w)
            .arg(&d.slot_of)
            .arg(&mut dy)
            .arg(&nk)
            .arg(&kk)
            .arg(&cc);
        unsafe { a.launch(rows(d.rows)) }.map_err(wrap)?;
        Ok((
            CudaStorage::wrap_cuda_slice(dy, dev),
            Shape::from((d.rows, c)),
        ))
    }
}

/// (dout [n, C], y [rows, C]) → dw [n*k].
struct CombineBwdW(Arc<Dispatch>);

impl CustomOp2 for CombineBwdW {
    fn name(&self) -> &'static str {
        "moe-combine-bwd-w"
    }
    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> Result<(CpuStorage, Shape)> {
        bail!("moe-combine-bwd-w is CUDA only")
    }
    fn cuda_fwd(
        &self,
        gs: &CudaStorage,
        gl: &Layout,
        ys: &CudaStorage,
        yl: &Layout,
    ) -> Result<(CudaStorage, Shape)> {
        let (n, c) = gl.shape().dims2()?;
        let d = &self.0;
        let (go, yo) = (contiguous(gl, "dout")?, contiguous(yl, "y")?);
        let dev = gs.device().clone();
        let g = gs.as_cuda_slice::<f32>()?.slice(go..go + n * c);
        let y = ys.as_cuda_slice::<f32>()?.slice(yo..yo + d.rows * c);
        let mut dw = unsafe { dev.alloc::<f32>(d.n * d.k)? };
        let f = dev.get_or_load_custom_func("moe_combine_bwd_w", MODULE, PTX)?;
        let (kk, cc) = (d.k as u32, c as u32);
        let mut a = f.builder();
        a.arg(&g).arg(&y).arg(&d.pos).arg(&mut dw).arg(&kk).arg(&cc);
        unsafe { a.launch(rows(d.n * d.k)) }.map_err(wrap)?;
        Ok((
            CudaStorage::wrap_cuda_slice(dw, dev),
            Shape::from(d.n * d.k),
        ))
    }
}
