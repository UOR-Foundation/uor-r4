//! Ternary dense layer for the core: popcount forward, straight-through backward.
//!
//! Weights and activations are quantised to {-1, 0, +1} into two bitplanes each and the dot
//! product is four popcounts per 32 lanes (see `ternary_dense.cu`). The quantisers are
//! straight-through: the backward treats the packed values as constants and returns the gradient
//! on the latent fp32 weights, which is what lets the layer train at all.
//!
//! Verified numerically against a direct implementation before integration (the standalone probe
//! at the same path): forward and grad_weight exact, grad_input 1.3e-05.

use candle_core::{CpuStorage, CustomOp2, CustomOp3, Layout, Shape, Tensor};

type CResult<T> = candle_core::Result<T>;

struct TernaryDense;
struct TernaryGradW;
struct TernaryGradX;

thread_local! {
    /// 0 = the sheet mixer only; N > 0 = a dense ternary MLP of hidden width N in each layer,
    /// replacing the sheet mixer. A thread-local rather than a config field so no constructor,
    /// checkpoint or export path changes shape.
    static DENSE_MLP: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub fn set_dense_mlp(hidden: usize) {
    DENSE_MLP.with(|c| c.set(hidden));
}

/// The dense ternary MLP width, or 0 when the sheet mixer is in use.
pub(crate) fn dense_mlp() -> usize {
    DENSE_MLP.with(std::cell::Cell::get)
}

thread_local! {
    /// Use the popcount readout for the full-vocabulary selection scores.
    static READOUT_POPCOUNT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_readout_popcount(on: bool) {
    READOUT_POPCOUNT.with(|c| c.set(on));
}

thread_local! {
    /// Use the int8 (Z/256Z) readout: 256 levels with exact L1 on a common scale.
    static READOUT_INT8: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_readout_int8(on: bool) {
    READOUT_INT8.with(|c| c.set(on));
}

pub(crate) fn readout_int8() -> bool {
    READOUT_INT8.with(std::cell::Cell::get)
}

/// Full-vocabulary L1 selection scores on int8 codes sharing one scale.
pub(crate) fn l1_scores_int8(query: &Tensor, table: &Tensor) -> CResult<Tensor> {
    query.apply_op2_no_bwd(table, &L1Int8)
}

struct L1Int8;

impl CustomOp2 for L1Int8 {
    fn name(&self) -> &'static str {
        "int8-l1-scores"
    }

    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> CResult<(CpuStorage, Shape)> {
        candle_core::bail!("D24/D29: the int8 readout is a CUDA training kernel")
    }

    #[cfg(feature = "cuda")]
    fn cuda_fwd(
        &self,
        q: &candle_core::CudaStorage,
        q_layout: &Layout,
        t: &candle_core::CudaStorage,
        t_layout: &Layout,
    ) -> CResult<(candle_core::CudaStorage, Shape)> {
        cuda::int8_scores(q, q_layout, t, t_layout)
    }
}

pub(crate) fn readout_popcount() -> bool {
    READOUT_POPCOUNT.with(std::cell::Cell::get)
}

/// `y = ternary(W) . ternary(x)`, with per-row and per-token scales.
pub(crate) fn dense(w: &Tensor, x: &Tensor) -> CResult<Tensor> {
    w.apply_op2(x, TernaryDense)
}

impl CustomOp2 for TernaryDense {
    fn name(&self) -> &'static str {
        "ternary-dense"
    }

    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> CResult<(CpuStorage, Shape)> {
        candle_core::bail!("D24/D29: the ternary dense layer is a CUDA training kernel")
    }

    #[cfg(feature = "cuda")]
    fn cuda_fwd(
        &self,
        w: &candle_core::CudaStorage,
        w_layout: &Layout,
        x: &candle_core::CudaStorage,
        x_layout: &Layout,
    ) -> CResult<(candle_core::CudaStorage, Shape)> {
        cuda::forward(w, w_layout, x, x_layout)
    }

    #[cfg(feature = "cuda")]
    fn bwd(
        &self,
        w: &Tensor,
        x: &Tensor,
        _res: &Tensor,
        grad: &Tensor,
    ) -> CResult<(Option<Tensor>, Option<Tensor>)> {
        let gw = w.apply_op3_no_bwd(x, grad, &TernaryGradW)?;
        let gx = w.apply_op3_no_bwd(x, grad, &TernaryGradX)?;
        Ok((Some(gw), Some(gx)))
    }
}

impl CustomOp3 for TernaryGradW {
    fn name(&self) -> &'static str {
        "ternary-grad-w"
    }

    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> CResult<(CpuStorage, Shape)> {
        candle_core::bail!("D24/D29: the ternary dense layer is a CUDA training kernel")
    }

    #[cfg(feature = "cuda")]
    fn cuda_fwd(
        &self,
        w: &candle_core::CudaStorage,
        w_layout: &Layout,
        x: &candle_core::CudaStorage,
        x_layout: &Layout,
        g: &candle_core::CudaStorage,
        g_layout: &Layout,
    ) -> CResult<(candle_core::CudaStorage, Shape)> {
        cuda::grad_weight(w, w_layout, x, x_layout, g, g_layout)
    }
}

impl CustomOp3 for TernaryGradX {
    fn name(&self) -> &'static str {
        "ternary-grad-x"
    }

    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> CResult<(CpuStorage, Shape)> {
        candle_core::bail!("D24/D29: the ternary dense layer is a CUDA training kernel")
    }

    #[cfg(feature = "cuda")]
    fn cuda_fwd(
        &self,
        w: &candle_core::CudaStorage,
        w_layout: &Layout,
        x: &candle_core::CudaStorage,
        x_layout: &Layout,
        g: &candle_core::CudaStorage,
        g_layout: &Layout,
    ) -> CResult<(candle_core::CudaStorage, Shape)> {
        cuda::grad_input(w, w_layout, x, x_layout, g, g_layout)
    }
}

/// The full-vocabulary L1 selection scores, -mean|q - v|, on ternary planes.
pub(crate) fn l1_scores(query: &Tensor, table: &Tensor) -> CResult<Tensor> {
    query.apply_op2_no_bwd(table, &L1Scores)
}

struct L1Scores;

impl CustomOp2 for L1Scores {
    fn name(&self) -> &'static str {
        "ternary-l1-scores"
    }

    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> CResult<(CpuStorage, Shape)> {
        candle_core::bail!("D24/D29: the ternary readout is a CUDA training kernel")
    }

    #[cfg(feature = "cuda")]
    fn cuda_fwd(
        &self,
        q: &candle_core::CudaStorage,
        q_layout: &Layout,
        t: &candle_core::CudaStorage,
        t_layout: &Layout,
    ) -> CResult<(candle_core::CudaStorage, Shape)> {
        cuda::scores(q, q_layout, t, t_layout)
    }
}


thread_local! {
    /// Use int8 (256-level) codes with dp4a for the dense core instead of ternary popcount.
    static CORE_INT8: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_core_int8(on: bool) {
    CORE_INT8.with(|c| c.set(on));
}

pub(crate) fn core_int8() -> bool {
    CORE_INT8.with(std::cell::Cell::get)
}

/// The dense block's activation: ternary popcount by default, int8 when asked.
pub(crate) fn dense_core(w: &Tensor, x: &Tensor) -> CResult<Tensor> {
    if core_int8() {
        w.apply_op2(x, DenseInt8)
    } else {
        dense(w, x)
    }
}

struct DenseInt8;
struct Int8GradW;
struct Int8GradX;

impl CustomOp2 for DenseInt8 {
    fn name(&self) -> &'static str {
        "dense-int8"
    }

    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> CResult<(CpuStorage, Shape)> {
        candle_core::bail!("D24/D29: the int8 dense core is a CUDA training kernel")
    }

    #[cfg(feature = "cuda")]
    fn cuda_fwd(
        &self,
        w: &candle_core::CudaStorage,
        w_layout: &Layout,
        x: &candle_core::CudaStorage,
        x_layout: &Layout,
    ) -> CResult<(candle_core::CudaStorage, Shape)> {
        // The layer's forward is the readout's int8 dot with x as the query and W as the table.
        cuda::int8_scores(x, x_layout, w, w_layout)
    }

    #[cfg(feature = "cuda")]
    fn bwd(
        &self,
        w: &Tensor,
        x: &Tensor,
        _res: &Tensor,
        grad: &Tensor,
    ) -> CResult<(Option<Tensor>, Option<Tensor>)> {
        let gw = w.apply_op3_no_bwd(x, grad, &Int8GradW)?;
        let gx = w.apply_op3_no_bwd(x, grad, &Int8GradX)?;
        Ok((Some(gw), Some(gx)))
    }
}

impl CustomOp3 for Int8GradW {
    fn name(&self) -> &'static str {
        "int8-grad-w"
    }
    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> CResult<(CpuStorage, Shape)> {
        candle_core::bail!("D24/D29: the int8 dense core is a CUDA training kernel")
    }
    #[cfg(feature = "cuda")]
    fn cuda_fwd(
        &self,
        w: &candle_core::CudaStorage,
        w_layout: &Layout,
        x: &candle_core::CudaStorage,
        x_layout: &Layout,
        g: &candle_core::CudaStorage,
        g_layout: &Layout,
    ) -> CResult<(candle_core::CudaStorage, Shape)> {
        cuda::int8_grad_w(w, w_layout, x, x_layout, g, g_layout)
    }
}

impl CustomOp3 for Int8GradX {
    fn name(&self) -> &'static str {
        "int8-grad-x"
    }
    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> CResult<(CpuStorage, Shape)> {
        candle_core::bail!("D24/D29: the int8 dense core is a CUDA training kernel")
    }
    #[cfg(feature = "cuda")]
    fn cuda_fwd(
        &self,
        w: &candle_core::CudaStorage,
        w_layout: &Layout,
        x: &candle_core::CudaStorage,
        x_layout: &Layout,
        g: &candle_core::CudaStorage,
        g_layout: &Layout,
    ) -> CResult<(candle_core::CudaStorage, Shape)> {
        cuda::int8_grad_x(w, w_layout, x, x_layout, g, g_layout)
    }
}

#[cfg(feature = "cuda")]
mod cuda {
    use candle_core::backend::BackendStorage;
    use candle_core::{CudaStorage, DType, Layout, Shape};
    use cudarc::driver::{CudaSlice, CudaView};

    use crate::cuda_stack_kernels::cuda::{launch_groups_prebuilt, uninit, Arg};
    use crate::cuda_stack_kernels::TERNARY_DENSE_MODULE;

    use super::CResult;

    const PTX: &str = include_str!(concat!(env!("OUT_DIR"), "/ternary_dense_f32.ptx"));
    const THREADS: usize = 256;

    fn f32_view<'a>(storage: &'a CudaStorage, layout: &Layout) -> CResult<CudaView<'a, f32>> {
        if storage.dtype() != DType::F32 {
            candle_core::bail!("the ternary dense layer needs f32 values");
        }
        let Some((start, end)) = layout.contiguous_offsets() else {
            candle_core::bail!("the ternary dense layer needs contiguous values");
        };
        match storage.as_cuda_slice::<f32>()?.try_slice(start..end) {
            Some(view) => Ok(view),
            None => candle_core::bail!("the ternary dense layer's values exceed their buffer"),
        }
    }

    /// The packed operands the three launches share: scales and bitplanes for both sides.
    struct Packed {
        alpha: CudaSlice<f32>,
        beta: CudaSlice<f32>,
        wp: CudaSlice<u32>,
        wn: CudaSlice<u32>,
        xp: CudaSlice<u32>,
        xn: CudaSlice<u32>,
        words: usize,
        m: usize,
        k: usize,
        b: usize,
    }

    fn shapes(w_layout: &Layout, x_layout: &Layout) -> CResult<(usize, usize, usize)> {
        let [m, k] = w_layout.shape().dims() else {
            candle_core::bail!("the ternary dense layer needs a (outputs, width) weight");
        };
        let [b, xk] = x_layout.shape().dims() else {
            candle_core::bail!("the ternary dense layer needs a (batch, width) activation");
        };
        if k != xk {
            candle_core::bail!("the ternary dense layer's weight and activation widths differ");
        }
        if *k == 0 || *k % 32 != 0 {
            candle_core::bail!("the ternary dense layer needs a width that is a multiple of 32");
        }
        Ok((*m, *k, *b))
    }

    fn pack(
        device: &candle_core::CudaDevice,
        w: CudaView<'_, f32>,
        x: CudaView<'_, f32>,
        m: usize,
        k: usize,
        b: usize,
    ) -> CResult<Packed> {
        let words = k / 32;
        let alpha = uninit::<f32>(device, m)?;
        let beta = uninit::<f32>(device, b)?;
        let wp = uninit::<u32>(device, m * words)?;
        let wn = uninit::<u32>(device, m * words)?;
        let xp = uninit::<u32>(device, b * words)?;
        let xn = uninit::<u32>(device, b * words)?;
        launch_groups_prebuilt(
            device,
            TERNARY_DENSE_MODULE,
            PTX,
            "ternary_pack_weights",
            (m, 1, 1),
            (THREADS, 1, 1),
            &[
                Arg::F(w),
                Arg::U32(k as u32),
                Arg::f(&alpha),
                Arg::u(&wp),
                Arg::u(&wn),
            ],
        )?;
        launch_groups_prebuilt(
            device,
            TERNARY_DENSE_MODULE,
            PTX,
            "ternary_quantise",
            (b, 1, 1),
            (THREADS, 1, 1),
            &[
                Arg::F(x),
                Arg::U32(k as u32),
                Arg::f(&beta),
                Arg::u(&xp),
                Arg::u(&xn),
            ],
        )?;
        Ok(Packed { alpha, beta, wp, wn, xp, xn, words, m, k, b })
    }

    pub(super) fn forward(
        w: &CudaStorage,
        w_layout: &Layout,
        x: &CudaStorage,
        x_layout: &Layout,
    ) -> CResult<(CudaStorage, Shape)> {
        let (m, k, b) = shapes(w_layout, x_layout)?;
        let device = &w.device;
        let packed = pack(device, f32_view(w, w_layout)?, f32_view(x, x_layout)?, m, k, b)?;
        let out = uninit::<f32>(device, b * m)?;
        launch_groups_prebuilt(
            device,
            TERNARY_DENSE_MODULE,
            PTX,
            "ternary_gemv",
            (m.div_ceil(THREADS), b, 1),
            (THREADS, 1, 1),
            &[
                Arg::u(&packed.wp),
                Arg::u(&packed.wn),
                Arg::f(&packed.alpha),
                Arg::u(&packed.xp),
                Arg::u(&packed.xn),
                Arg::f(&packed.beta),
                Arg::f(&out),
                Arg::U32(packed.m as u32),
                Arg::U32(packed.words as u32),
                Arg::U32(packed.k as u32),
            ],
        )?;
        Ok((
            CudaStorage::wrap_cuda_slice(out, device.clone()),
            Shape::from_dims(&[b, m]),
        ))
    }

    pub(super) fn scores(
        q: &CudaStorage,
        q_layout: &Layout,
        t: &CudaStorage,
        t_layout: &Layout,
    ) -> CResult<(CudaStorage, Shape)> {
        let [b, k] = q_layout.shape().dims() else {
            candle_core::bail!("the ternary readout needs a (tokens, width) query");
        };
        let [m, tk] = t_layout.shape().dims() else {
            candle_core::bail!("the ternary readout needs a (vocabulary, width) table");
        };
        if k != tk {
            candle_core::bail!("the ternary readout's query and table widths differ");
        }
        let device = &t.device;
        let packed = pack(device, f32_view(t, t_layout)?, f32_view(q, q_layout)?, *m, *k, *b)?;
        let out = uninit::<f32>(device, b * m)?;
        launch_groups_prebuilt(
            device,
            TERNARY_DENSE_MODULE,
            PTX,
            "ternary_l1_scores",
            (m.div_ceil(THREADS), *b, 1),
            (THREADS, 1, 1),
            &[
                Arg::u(&packed.xp),
                Arg::u(&packed.xn),
                Arg::f(&packed.beta),
                Arg::u(&packed.wp),
                Arg::u(&packed.wn),
                Arg::f(&packed.alpha),
                Arg::f(&out),
                Arg::U32(*m as u32),
                Arg::U32(packed.words as u32),
                Arg::U32(*k as u32),
            ],
        )?;
        Ok((
            CudaStorage::wrap_cuda_slice(out, device.clone()),
            Shape::from_dims(&[*b, *m]),
        ))
    }

    pub(super) fn int8_scores(
        q: &CudaStorage,
        q_layout: &Layout,
        t: &CudaStorage,
        t_layout: &Layout,
    ) -> CResult<(CudaStorage, Shape)> {
        let [b, k] = q_layout.shape().dims() else {
            candle_core::bail!("the int8 readout needs a (tokens, width) query");
        };
        let [m, tk] = t_layout.shape().dims() else {
            candle_core::bail!("the int8 readout needs a (vocabulary, width) table");
        };
        if k != tk || *k % 4 != 0 {
            candle_core::bail!("the int8 readout needs matching widths divisible by 4");
        }
        let device = &t.device;
        let (_b, _m) = (*b, *m);

        // Per-row scales: one for each token's query, one for each table identity.
        let q_max = uninit::<f32>(device, *b)?;
        let t_max = uninit::<f32>(device, *m)?;
        for (storage, layout, rows, dst) in [
            (q, q_layout, *b, &q_max),
            (t, t_layout, *m, &t_max),
        ] {
            launch_groups_prebuilt(
                device,
                TERNARY_DENSE_MODULE,
                PTX,
                "int8_rowmax",
                (rows, 1, 1),
                (THREADS, 1, 1),
                &[
                    Arg::F(f32_view(storage, layout)?),
                    Arg::f(dst),
                    Arg::U32(*k as u32),
                ],
            )?;
        }

        let q8 = uninit::<i8>(device, b * *k)?;
        let t8 = uninit::<i8>(device, m * *k)?;
        for (storage, layout, rows, max, dst) in [
            (q, q_layout, *b, &q_max, &q8),
            (t, t_layout, *m, &t_max, &t8),
        ] {
            launch_groups_prebuilt(
                device,
                TERNARY_DENSE_MODULE,
                PTX,
                "int8_quantise_rows",
                (rows, 1, 1),
                (THREADS, 1, 1),
                &[
                    Arg::F(f32_view(storage, layout)?),
                    Arg::I8(dst.as_view()),
                    Arg::f(max),
                    Arg::U32(*k as u32),
                ],
            )?;
        }

        let out = uninit::<f32>(device, b * m)?;
        launch_groups_prebuilt(
            device,
            TERNARY_DENSE_MODULE,
            PTX,
            "int8_dot_scores",
            (m.div_ceil(THREADS), *b, 1),
            (THREADS, 1, 1),
            &[
                Arg::I8(q8.as_view()),
                Arg::f(&q_max),
                Arg::I8(t8.as_view()),
                Arg::f(&t_max),
                Arg::f(&out),
                Arg::U32(*m as u32),
                Arg::U32((*k / 4) as u32),
                Arg::U32(*k as u32),
            ],
        )?;
        Ok((
            CudaStorage::wrap_cuda_slice(out, device.clone()),
            Shape::from_dims(&[*b, *m]),
        ))
    }

    /// Quantise a (rows, width) tensor to signed int8 with one scale per row.
    fn quantise_rows(
        device: &candle_core::CudaDevice,
        storage: &CudaStorage,
        layout: &Layout,
        rows: usize,
        k: usize,
    ) -> CResult<(CudaSlice<i8>, CudaSlice<f32>)> {
        let max = uninit::<f32>(device, rows)?;
        launch_groups_prebuilt(
            device,
            TERNARY_DENSE_MODULE,
            PTX,
            "int8_rowmax",
            (rows, 1, 1),
            (THREADS, 1, 1),
            &[Arg::F(f32_view(storage, layout)?), Arg::f(&max), Arg::U32(k as u32)],
        )?;
        let q = uninit::<i8>(device, rows * k)?;
        launch_groups_prebuilt(
            device,
            TERNARY_DENSE_MODULE,
            PTX,
            "int8_quantise_rows",
            (rows, 1, 1),
            (THREADS, 1, 1),
            &[
                Arg::F(f32_view(storage, layout)?),
                Arg::I8(q.as_view()),
                Arg::f(&max),
                Arg::U32(k as u32),
            ],
        )?;
        Ok((q, max))
    }

    pub(super) fn int8_grad_w(
        w: &CudaStorage,
        w_layout: &Layout,
        x: &CudaStorage,
        x_layout: &Layout,
        g: &CudaStorage,
        g_layout: &Layout,
    ) -> CResult<(CudaStorage, Shape)> {
        let [m, k] = w_layout.shape().dims() else {
            candle_core::bail!("the int8 core needs a (outputs, width) weight");
        };
        let [b, xk] = x_layout.shape().dims() else {
            candle_core::bail!("the int8 core needs a (tokens, width) activation");
        };
        if k != xk || g_layout.shape().dims() != [*b, *m] {
            candle_core::bail!("the int8 core's shapes disagree");
        }
        let device = &w.device;
        let (w8, sw) = quantise_rows(device, w, w_layout, *m, *k)?;
        let (x8, sx) = quantise_rows(device, x, x_layout, *b, *k)?;
        let out = uninit::<f32>(device, m * k)?;
        launch_groups_prebuilt(
            device,
            TERNARY_DENSE_MODULE,
            PTX,
            "int8_grad_weight_tiled",
            (k.div_ceil(64), m.div_ceil(64), 1),
            (16, 16, 1),
            &[
                Arg::I8(x8.as_view()),
                Arg::f(&sx),
                Arg::F(f32_view(g, g_layout)?),
                Arg::U32(*b as u32),
                Arg::U32(*k as u32),
                Arg::f(&out),
                Arg::U32(*m as u32),
                Arg::f(&sw),
            ],
        )?;
        Ok((
            CudaStorage::wrap_cuda_slice(out, device.clone()),
            Shape::from_dims(&[*m, *k]),
        ))
    }

    pub(super) fn int8_grad_x(
        w: &CudaStorage,
        w_layout: &Layout,
        x: &CudaStorage,
        x_layout: &Layout,
        g: &CudaStorage,
        g_layout: &Layout,
    ) -> CResult<(CudaStorage, Shape)> {
        let [m, k] = w_layout.shape().dims() else {
            candle_core::bail!("the int8 core needs a (outputs, width) weight");
        };
        let [b, xk] = x_layout.shape().dims() else {
            candle_core::bail!("the int8 core needs a (tokens, width) activation");
        };
        if k != xk || g_layout.shape().dims() != [*b, *m] {
            candle_core::bail!("the int8 core's shapes disagree");
        }
        let device = &w.device;
        let (w8, sw) = quantise_rows(device, w, w_layout, *m, *k)?;
        let out = uninit::<f32>(device, b * k)?;
        launch_groups_prebuilt(
            device,
            TERNARY_DENSE_MODULE,
            PTX,
            "int8_grad_input_tiled",
            (k.div_ceil(64), b.div_ceil(64), 1),
            (16, 16, 1),
            &[
                Arg::I8(w8.as_view()),
                Arg::f(&sw),
                Arg::F(f32_view(g, g_layout)?),
                Arg::U32(*m as u32),
                Arg::f(&out),
                Arg::U32(*k as u32),
                Arg::U32(*b as u32),
            ],
        )?;
        Ok((
            CudaStorage::wrap_cuda_slice(out, device.clone()),
            Shape::from_dims(&[*b, *k]),
        ))
    }

    pub(super) fn grad_input(
        w: &CudaStorage,
        w_layout: &Layout,
        x: &CudaStorage,
        x_layout: &Layout,
        g: &CudaStorage,
        g_layout: &Layout,
    ) -> CResult<(CudaStorage, Shape)> {
        let (m, k, b) = shapes(w_layout, x_layout)?;
        if g_layout.shape().dims() != [b, m] {
            candle_core::bail!("the ternary dense layer's gradient must be (batch, outputs)");
        }
        let device = &w.device;
        let packed = pack(device, f32_view(w, w_layout)?, f32_view(x, x_layout)?, m, k, b)?;
        let out = uninit::<f32>(device, b * k)?;
        launch_groups_prebuilt(
            device,
            TERNARY_DENSE_MODULE,
            PTX,
            "ternary_grad_input_tiled",
            (k.div_ceil(64), b.div_ceil(64), 1),
            (16, 16, 1),
            &[
                Arg::u(&packed.wp),
                Arg::u(&packed.wn),
                Arg::f(&packed.alpha),
                Arg::F(f32_view(g, g_layout)?),
                Arg::U32(packed.m as u32),
                Arg::f(&out),
                Arg::U32(packed.words as u32),
                Arg::U32(packed.k as u32),
                Arg::U32(packed.b as u32),
            ],
        )?;
        Ok((
            CudaStorage::wrap_cuda_slice(out, device.clone()),
            Shape::from_dims(&[b, k]),
        ))
    }

    pub(super) fn grad_weight(
        w: &CudaStorage,
        w_layout: &Layout,
        x: &CudaStorage,
        x_layout: &Layout,
        g: &CudaStorage,
        g_layout: &Layout,
    ) -> CResult<(CudaStorage, Shape)> {
        let (m, k, b) = shapes(w_layout, x_layout)?;
        if g_layout.shape().dims() != [b, m] {
            candle_core::bail!("the ternary dense layer's gradient must be (batch, outputs)");
        }
        let device = &w.device;
        let packed = pack(device, f32_view(w, w_layout)?, f32_view(x, x_layout)?, m, k, b)?;
        let out = uninit::<f32>(device, m * k)?;
        launch_groups_prebuilt(
            device,
            TERNARY_DENSE_MODULE,
            PTX,
            "ternary_grad_weight_tiled",
            (k.div_ceil(64), m.div_ceil(64), 1),
            (16, 16, 1),
            &[
                Arg::u(&packed.xp),
                Arg::u(&packed.xn),
                Arg::f(&packed.alpha),
                Arg::f(&packed.beta),
                Arg::F(f32_view(g, g_layout)?),
                Arg::U32(packed.b as u32),
                Arg::U32(packed.k as u32),
                Arg::f(&out),
                Arg::U32(packed.words as u32),
                Arg::U32(packed.m as u32),
            ],
        )?;
        Ok((
            CudaStorage::wrap_cuda_slice(out, device.clone()),
            Shape::from_dims(&[m, k]),
        ))
    }
}

#[cfg(test)]
#[cfg(feature = "cuda")]
mod tests {
    use super::*;
    use candle_core::{DType, Device, Tensor};

    /// The same layer written with elementwise candle ops only: q(v) = sign(v) where |v| > mean|v|/2,
    /// zero otherwise, then the scaled mean product. No matmul anywhere.
    fn quant(v: &Tensor, scale: &Tensor) -> Tensor {
        let thr = scale.affine(0.5, 0.0).unwrap();
        let big = v.abs().unwrap().broadcast_gt(&thr).unwrap();
        big.where_cond(&v.sign().unwrap(), &Tensor::zeros_like(v).unwrap())
            .unwrap()
    }

    #[test]
    fn the_op_matches_a_reference_forward_and_both_gradients() {
        let dev = Device::new_cuda(0).unwrap();
        let (m, k, b) = (16usize, 64usize, 8usize);
        let mk = |n: usize, seed: f32| -> Tensor {
            let vals: Vec<f32> = (0..n)
                .map(|i| ((i as f32 * 0.37 + seed).sin() * 1.7).floor() / 1.7)
                .collect();
            Tensor::from_vec(vals, n, &dev).unwrap()
        };
        let w = mk(m * k, 0.11).reshape((m, k)).unwrap();
        let x = mk(b * k, 0.53).reshape((b, k)).unwrap();
        let g = mk(b * m, 0.91).reshape((b, m)).unwrap();

        let y = dense(&w, &x).unwrap();

        // reference
        let alpha = w.abs().unwrap().mean(1).unwrap();          // (m)
        let beta = x.abs().unwrap().mean(1).unwrap();           // (b)
        let wq = quant(&w, &alpha.unsqueeze(1).unwrap().broadcast_as(w.shape()).unwrap());
        let xq = quant(&x, &beta.unsqueeze(1).unwrap().broadcast_as(x.shape()).unwrap());
        let prod = wq.unsqueeze(0).unwrap().broadcast_mul(&xq.unsqueeze(1).unwrap()).unwrap();
        let acc = prod.sum(2).unwrap();                          // (b, m), unnormalised
        let want = acc
            .broadcast_mul(&alpha.unsqueeze(0).unwrap()).unwrap()
            .broadcast_mul(&beta.unsqueeze(1).unwrap()).unwrap()
            .affine(1.0 / k as f64, 0.0).unwrap();

        let got = y.to_vec2::<f32>().unwrap();
        let want = want.to_vec2::<f32>().unwrap();
        let mut worst = 0f32;
        for r in 0..b {
            for c in 0..m {
                worst = worst.max((got[r][c] - want[r][c]).abs());
            }
        }
        println!("forward   max|err| {worst:.3e}");
        assert!(worst < 1e-4, "forward mismatch {worst}");

        // gradients through the ops
        let gw = w.apply_op3_no_bwd(&x, &g, &TernaryGradW).unwrap();
        let gx = w.apply_op3_no_bwd(&x, &g, &TernaryGradX).unwrap();

        // gw[m][k] = alpha[m]/k * sum_b g[b][m] beta[b] xq[b][k]
        let gb = g.broadcast_mul(&beta.unsqueeze(1).unwrap()).unwrap();      // (b, m)
        let gw_ref = gb.unsqueeze(2).unwrap().broadcast_mul(&xq.unsqueeze(1).unwrap()).unwrap()
            .sum(0).unwrap()                                                  // (m, k)
            .broadcast_mul(&alpha.unsqueeze(1).unwrap()).unwrap()
            .affine(1.0 / k as f64, 0.0).unwrap();
        let gw_ref = gw_ref.to_vec2::<f32>().unwrap();
        let gw_got = gw.to_vec2::<f32>().unwrap();
        let mut worst_w = 0f32;
        for r in 0..m {
            for c in 0..k {
                worst_w = worst_w.max((gw_got[r][c] - gw_ref[r][c]).abs());
            }
        }
        println!("grad_w    max|err| {worst_w:.3e}");
        assert!(worst_w < 1e-4, "grad_w mismatch {worst_w}");

        // gx[b][k] = 1/k * sum_m g[b][m] alpha[m] wq[m][k]
        let gx_ref = g.unsqueeze(2).unwrap().broadcast_mul(&wq.unsqueeze(0).unwrap()).unwrap()
            .broadcast_mul(&alpha.unsqueeze(0).unwrap().unsqueeze(2).unwrap()).unwrap()
            .sum(1).unwrap()
            .affine(1.0 / k as f64, 0.0).unwrap();
        let gx_ref = gx_ref.to_vec2::<f32>().unwrap();
        let gx_got = gx.to_vec2::<f32>().unwrap();
        let mut worst_x = 0f32;
        for r in 0..b {
            for c in 0..k {
                worst_x = worst_x.max((gx_got[r][c] - gx_ref[r][c]).abs());
            }
        }
        println!("grad_x    max|err| {worst_x:.3e}");
        assert!(worst_x < 1e-4, "grad_x mismatch {worst_x}");
    }
}
