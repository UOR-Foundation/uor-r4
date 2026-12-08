//! Launchers for the nvcc-built kernels in `kernels.cu` (the PTX is embedded at build time).

use candle_core::cuda::cudarc::driver::{CudaSlice, LaunchConfig, PushKernelArg};
use candle_core::{CudaDevice, Result};

use crate::studio::BLOCK;

pub const PTX: &str = include_str!(concat!(env!("OUT_DIR"), "/hopf_kernels.ptx"));
const MODULE: &str = "uor_r4_hopf_kernels";
const THREADS: u32 = 256;

fn cfg1(n: usize) -> LaunchConfig {
    LaunchConfig {
        grid_dim: ((n as u32).div_ceil(THREADS), 1, 1),
        block_dim: (THREADS, 1, 1),
        shared_mem_bytes: 0,
    }
}

fn cfg2(m: usize, tokens: usize) -> LaunchConfig {
    LaunchConfig {
        grid_dim: ((m as u32).div_ceil(THREADS), tokens as u32, 1),
        block_dim: (THREADS, 1, 1),
        shared_mem_bytes: 0,
    }
}

/// A packed ternary matrix on the device.
pub struct DW1 {
    pub rows: usize,
    pub cols: usize,
    pub blocks: usize,
    pub bits: CudaSlice<u32>,
    pub scales: CudaSlice<f32>,
}

/// 6-bit activation planes on the device.
pub struct DX6 {
    pub tokens: usize,
    pub cols: usize,
    pub blocks: usize,
    pub planes: CudaSlice<u32>,
    pub scales: CudaSlice<f32>,
}

/// Pack `w` (rows × cols, row-major). Returns the packed matrix and the dequantized values.
pub fn w1_pack(dev: &CudaDevice, w: &CudaSlice<f32>, rows: usize, cols: usize) -> Result<(DW1, CudaSlice<f32>)> {
    let blocks = cols.div_ceil(BLOCK);
    let mut bits = dev.alloc_zeros::<u32>(rows * blocks * 2)?;
    let mut scales = dev.alloc_zeros::<f32>(rows * blocks)?;
    let mut deq = dev.alloc_zeros::<f32>(rows * cols)?;
    let f = dev.get_or_load_custom_func("w1_pack", MODULE, PTX)?;
    let (r, c, b) = (rows as u32, cols as u32, blocks as u32);
    let mut l = f.builder();
    l.arg(w).arg(&r).arg(&c).arg(&b).arg(&mut bits).arg(&mut scales).arg(&mut deq);
    unsafe { l.launch(cfg1(rows * blocks)) }.map_err(candle_core::Error::wrap)?;
    Ok((DW1 { rows, cols, blocks, bits, scales }, deq))
}

/// Quantize activations `x` (tokens × cols) to 6-bit planes. Returns the planes and dequantized values.
pub fn x6_quant(dev: &CudaDevice, x: &CudaSlice<f32>, tokens: usize, cols: usize) -> Result<(DX6, CudaSlice<f32>)> {
    let blocks = cols.div_ceil(BLOCK);
    let mut planes = dev.alloc_zeros::<u32>(tokens * blocks * 7)?;
    let mut scales = dev.alloc_zeros::<f32>(tokens * blocks)?;
    let mut deq = dev.alloc_zeros::<f32>(tokens * cols)?;
    let f = dev.get_or_load_custom_func("x6_quant", MODULE, PTX)?;
    let (t, c, b) = (tokens as u32, cols as u32, blocks as u32);
    let mut l = f.builder();
    l.arg(x).arg(&t).arg(&c).arg(&b).arg(&mut planes).arg(&mut scales).arg(&mut deq);
    unsafe { l.launch(cfg1(tokens * blocks)) }.map_err(candle_core::Error::wrap)?;
    Ok((DX6 { tokens, cols, blocks, planes, scales }, deq))
}

/// `out[t][m]` (tokens × rows), the Studio's popcount product.
pub fn w1x6_matmul(dev: &CudaDevice, w: &DW1, x: &DX6) -> Result<CudaSlice<f32>> {
    assert_eq!(w.blocks, x.blocks);
    let mut out = dev.alloc_zeros::<f32>(x.tokens * w.rows)?;
    let f = dev.get_or_load_custom_func("w1x6_matmul", MODULE, PTX)?;
    let (t, m, b) = (x.tokens as u32, w.rows as u32, w.blocks as u32);
    let mut l = f.builder();
    l.arg(&w.bits).arg(&w.scales).arg(&x.planes).arg(&x.scales).arg(&mut out).arg(&t).arg(&m).arg(&b);
    unsafe { l.launch(cfg2(w.rows, x.tokens)) }.map_err(candle_core::Error::wrap)?;
    Ok(out)
}

/// The integer block sums `sums[t][m][b]`.
pub fn w1x6_block_sums(dev: &CudaDevice, w: &DW1, x: &DX6) -> Result<CudaSlice<i32>> {
    let mut sums = dev.alloc_zeros::<i32>(x.tokens * w.rows * w.blocks)?;
    let f = dev.get_or_load_custom_func("w1x6_block_sums", MODULE, PTX)?;
    let (t, m, b) = (x.tokens as u32, w.rows as u32, w.blocks as u32);
    let mut l = f.builder();
    l.arg(&w.bits).arg(&x.planes).arg(&mut sums).arg(&t).arg(&m).arg(&b);
    unsafe { l.launch(cfg2(w.rows, x.tokens)) }.map_err(candle_core::Error::wrap)?;
    Ok(sums)
}
