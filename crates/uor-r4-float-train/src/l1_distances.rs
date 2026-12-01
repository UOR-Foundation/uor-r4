//! Fused negative-mean-L1 distances for rival selection.
//!
//! `in_space_long::nearest_scores` builds the `(rows, vocabulary)` score matrix with three
//! unfused elementwise kernels (`broadcast_sub`, `abs`, `mean`) over `rows * vocabulary * width`
//! elements, which profiled at ~193 ms of a 658 ms step -- more than any other stage.
//!
//! The selection path never backpropagates through these scores (they are detached before use),
//! so this is a plain forward kernel with no gradient, like the exact rival selector. It lives in
//! its own module so the pinned stack sources and checkpoint fingerprints stay unchanged.

use candle_core::{CpuStorage, CustomOp2, Layout, Shape, Tensor};

type CResult<T> = candle_core::Result<T>;

struct Distances;

/// `out[row][v] = -mean_d |query[row][d] - table[v][d]|`, as `(rows, vocabulary)`.
pub(crate) fn l1(query: &Tensor, table: &Tensor) -> CResult<Tensor> {
    query.apply_op2_no_bwd(table, &Distances)
}

impl CustomOp2 for Distances {
    fn name(&self) -> &'static str {
        "l1-distances"
    }

    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> CResult<(CpuStorage, Shape)> {
        candle_core::bail!("D24/D29: the fused distance kernel is a CUDA training kernel; no CPU fallback")
    }

    #[cfg(feature = "cuda")]
    fn cuda_fwd(
        &self,
        query: &candle_core::CudaStorage,
        query_layout: &Layout,
        table: &candle_core::CudaStorage,
        table_layout: &Layout,
    ) -> CResult<(candle_core::CudaStorage, Shape)> {
        cuda::distances(query, query_layout, table, table_layout)
    }
}

#[cfg(feature = "cuda")]
mod cuda {
    use candle_core::backend::BackendStorage;
    use candle_core::{CudaStorage, DType, Layout, Shape};
    use cudarc::driver::CudaView;

    use crate::cuda_stack_kernels::cuda::{launch_groups_prebuilt, uninit, Arg};
    use crate::cuda_stack_kernels::L1_DISTANCES_MODULE;

    use super::CResult;

    const PTX: &str = include_str!(concat!(env!("OUT_DIR"), "/l1_distances_f32.ptx"));
    /// Table rows per block, and threads per block. The kernel caches 8 dimensions per thread, so
    /// the largest width it can serve is `THREADS * 8`.
    const TILE: usize = 64;
    const THREADS: usize = 128;
    const MAX_WIDTH: usize = THREADS * 8;

    fn f32_view<'a>(storage: &'a CudaStorage, layout: &Layout) -> CResult<CudaView<'a, f32>> {
        if storage.dtype() != DType::F32 {
            candle_core::bail!("the fused distance kernel needs f32 scores");
        }
        let Some((start, end)) = layout.contiguous_offsets() else {
            candle_core::bail!("the fused distance kernel needs contiguous inputs");
        };
        match storage.as_cuda_slice::<f32>()?.try_slice(start..end) {
            Some(view) => Ok(view),
            None => candle_core::bail!("the fused distance kernel's inputs exceed their buffer"),
        }
    }

    pub(super) fn distances(
        query: &CudaStorage,
        query_layout: &Layout,
        table: &CudaStorage,
        table_layout: &Layout,
    ) -> CResult<(CudaStorage, Shape)> {
        let [rows, width] = query_layout.shape().dims() else {
            candle_core::bail!("the fused distance kernel needs a (rows, width) query");
        };
        let [vocabulary, table_width] = table_layout.shape().dims() else {
            candle_core::bail!("the fused distance kernel needs a (vocabulary, width) table");
        };
        if width != table_width {
            candle_core::bail!("the fused distance kernel needs matching widths");
        }
        if *width == 0 || *width > MAX_WIDTH {
            candle_core::bail!("the fused distance kernel takes widths 1..={MAX_WIDTH}");
        }
        if *rows == 0 || *vocabulary == 0 {
            candle_core::bail!("the fused distance kernel has an empty row or table");
        }
        let device = &table.device;
        let query_view = f32_view(query, query_layout)?;
        let table_view = f32_view(table, table_layout)?;
        let out = uninit::<f32>(device, *rows * *vocabulary)?;
        let blocks = vocabulary.div_ceil(TILE);
        launch_groups_prebuilt(
            device,
            L1_DISTANCES_MODULE,
            PTX,
            "l1_distances",
            (blocks, 1, 1),
            (THREADS, 1, 1),
            &[
                Arg::F(query_view),
                Arg::F(table_view),
                Arg::f(&out),
                Arg::U32(*rows as u32),
                Arg::U32(*vocabulary as u32),
                Arg::U32(*width as u32),
            ],
        )?;
        Ok((
            CudaStorage::wrap_cuda_slice(out, device.clone()),
            Shape::from_dims(&[*rows, *vocabulary]),
        ))
    }
}
