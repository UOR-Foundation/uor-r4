//! Row gather from the writer table with a hand-written adjoint.
//!
//! The competitor here is `Tensor::index_select`, whose CUDA kernel walks every id in a serial loop
//! inside a `left_size * right_size` thread sweep. For the objective's `rows * k` rival rows that
//! made the forward cheap (2 ms) and the backward enormous (~180 ms at k=256), because the adjoint
//! runs the same shape of loop with scattered adds.
//!
//! `gather` is a drop-in replacement: one block per gathered row, coalesced over the width, and the
//! backward is a single atomic scatter-add (`d/d table[ids[i]] += grad[i]`). The op lives in its own
//! PTX module, so nothing pinned moves.

use candle_core::{CpuStorage, CustomOp2, Layout, Shape, Tensor};

type CResult<T> = candle_core::Result<T>;

/// Gathered-row holder: forward gathers, backward scatters.
struct GatherRows;

/// The adjoint alone, used inside `GatherRows`' backward where no further gradient is needed.
struct ScatterAdded {
    vocabulary: usize,
}

/// `out[i] = table[ids[i]]`, with the table's gradient accumulated back onto the gathered rows.
pub(crate) fn gather(table: &Tensor, ids: &Tensor) -> CResult<Tensor> {
    table.apply_op2(ids, GatherRows)
}

impl CustomOp2 for GatherRows {
    fn name(&self) -> &'static str {
        "gather-rows"
    }

    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> CResult<(CpuStorage, Shape)> {
        candle_core::bail!("D24/D29: the rival gather is a CUDA training kernel; no CPU fallback")
    }

    #[cfg(feature = "cuda")]
    fn cuda_fwd(
        &self,
        table: &candle_core::CudaStorage,
        table_layout: &Layout,
        ids: &candle_core::CudaStorage,
        ids_layout: &Layout,
    ) -> CResult<(candle_core::CudaStorage, Shape)> {
        cuda::gather(table, table_layout, ids, ids_layout)
    }

    #[cfg(feature = "cuda")]
    fn bwd(
        &self,
        table: &Tensor,
        ids: &Tensor,
        _res: &Tensor,
        grad_res: &Tensor,
    ) -> CResult<(Option<Tensor>, Option<Tensor>)> {
        let vocabulary = table.dim(0)?;
        let grad_table = grad_res.apply_op2_no_bwd(ids, &ScatterAdded { vocabulary })?;
        Ok((Some(grad_table), None))
    }

}

impl CustomOp2 for ScatterAdded {
    fn name(&self) -> &'static str {
        "scatter-add-rows"
    }

    fn cpu_fwd(
        &self,
        _: &CpuStorage,
        _: &Layout,
        _: &CpuStorage,
        _: &Layout,
    ) -> CResult<(CpuStorage, Shape)> {
        candle_core::bail!("D24/D29: the rival scatter is a CUDA training kernel; no CPU fallback")
    }

    #[cfg(feature = "cuda")]
    fn cuda_fwd(
        &self,
        grad: &candle_core::CudaStorage,
        grad_layout: &Layout,
        ids: &candle_core::CudaStorage,
        ids_layout: &Layout,
    ) -> CResult<(candle_core::CudaStorage, Shape)> {
        cuda::scatter_add(grad, grad_layout, ids, ids_layout, self.vocabulary)
    }
}

#[cfg(feature = "cuda")]
mod cuda {
    use candle_core::backend::BackendStorage;
    use candle_core::{CudaStorage, DType, Layout, Shape};
    use cudarc::driver::CudaView;

    use crate::cuda_stack_kernels::cuda::{launch_groups_prebuilt, uninit, Arg};
    use crate::cuda_stack_kernels::RIVAL_ROWS_MODULE;

    use super::CResult;

    const PTX: &str = include_str!(concat!(env!("OUT_DIR"), "/rival_rows_f32.ptx"));
    const THREADS: usize = 128;

    fn f32_view<'a>(storage: &'a CudaStorage, layout: &Layout) -> CResult<CudaView<'a, f32>> {
        if storage.dtype() != DType::F32 {
            candle_core::bail!("the rival rows kernel needs f32 values");
        }
        let Some((start, end)) = layout.contiguous_offsets() else {
            candle_core::bail!("the rival rows kernel needs contiguous values");
        };
        match storage.as_cuda_slice::<f32>()?.try_slice(start..end) {
            Some(view) => Ok(view),
            None => candle_core::bail!("the rival rows kernel's values exceed their buffer"),
        }
    }

    fn u32_view<'a>(storage: &'a CudaStorage, layout: &Layout) -> CResult<CudaView<'a, u32>> {
        if storage.dtype() != DType::U32 {
            candle_core::bail!("the rival rows kernel needs u32 ids");
        }
        let Some((start, end)) = layout.contiguous_offsets() else {
            candle_core::bail!("the rival rows kernel needs contiguous ids");
        };
        match storage.as_cuda_slice::<u32>()?.try_slice(start..end) {
            Some(view) => Ok(view),
            None => candle_core::bail!("the rival rows kernel's ids exceed their buffer"),
        }
    }

    pub(super) fn gather(
        table: &CudaStorage,
        table_layout: &Layout,
        ids: &CudaStorage,
        ids_layout: &Layout,
    ) -> CResult<(CudaStorage, Shape)> {
        let [vocabulary, width] = table_layout.shape().dims() else {
            candle_core::bail!("the rival gather needs a (vocabulary, width) table");
        };
        let n = ids_layout.shape().elem_count();
        if n == 0 || *width == 0 || *vocabulary == 0 {
            candle_core::bail!("the rival gather has an empty table or id list");
        }
        let device = &table.device;
        let table_view = f32_view(table, table_layout)?;
        let ids_view = u32_view(ids, ids_layout)?;
        let out = uninit::<f32>(device, n * *width)?;
        launch_groups_prebuilt(
            device,
            RIVAL_ROWS_MODULE,
            PTX,
            "gather_rows",
            (n, 1, 1),
            (THREADS, 1, 1),
            &[
                Arg::F(table_view),
                Arg::U(ids_view),
                Arg::f(&out),
                Arg::U32(n as u32),
                Arg::U32(*width as u32),
            ],
        )?;
        Ok((
            CudaStorage::wrap_cuda_slice(out, device.clone()),
            Shape::from_dims(&[n, *width]),
        ))
    }

    pub(super) fn scatter_add(
        grad: &CudaStorage,
        grad_layout: &Layout,
        ids: &CudaStorage,
        ids_layout: &Layout,
        vocabulary: usize,
    ) -> CResult<(CudaStorage, Shape)> {
        let [n, width] = grad_layout.shape().dims() else {
            candle_core::bail!("the rival scatter needs a (n, width) gradient");
        };
        if *n == 0 || *width == 0 || vocabulary == 0 {
            candle_core::bail!("the rival scatter has an empty gradient or table");
        }
        let device = &grad.device;
        let grad_view = f32_view(grad, grad_layout)?;
        let ids_view = u32_view(ids, ids_layout)?;
        let mut out = device.alloc_zeros::<f32>(vocabulary * *width)?;
        launch_groups_prebuilt(
            device,
            RIVAL_ROWS_MODULE,
            PTX,
            "scatter_add_rows",
            (*n, 1, 1),
            (THREADS, 1, 1),
            &[
                Arg::U(ids_view),
                Arg::F(grad_view),
                Arg::f(&out),
                Arg::U32(*n as u32),
                Arg::U32(*width as u32),
            ],
        )?;
        Ok((
            CudaStorage::wrap_cuda_slice(out, device.clone()),
            Shape::from_dims(&[vocabulary, *width]),
        ))
    }
}
