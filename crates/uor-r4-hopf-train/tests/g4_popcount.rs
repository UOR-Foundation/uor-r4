//! G4: the CUDA popcount kernels reproduce the Studio's arithmetic (CPU reference `studio.rs`) bit
//! for bit: packed bits, scales, activation planes, integer block sums and the f32 outputs.
//! Planted defect recorded in PARITY-SPEC.md: a wrong plane shift in `block_dot` fails this test.
#![cfg(feature = "cuda")]

use candle_core::{CudaDevice, Device};
use uor_r4_hopf_train::{gpu, studio};

fn dev() -> CudaDevice {
    Device::new_cuda(0).unwrap().as_cuda_device().unwrap().clone()
}

fn lcg(seed: &mut u64) -> f32 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*seed >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
}

fn bits_eq(a: &[f32], b: &[f32], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}: length");
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        assert_eq!(x.to_bits(), y.to_bits(), "{what}[{i}]: gpu {x:e} vs cpu {y:e}");
    }
}

/// Weights and activations with the edge cases the quantizers must agree on.
fn case(rows: usize, tokens: usize, cols: usize, seed: u64) -> (Vec<f32>, Vec<f32>) {
    let mut s = seed;
    let mut w: Vec<f32> = (0..rows * cols).map(|_| lcg(&mut s) * 0.05).collect();
    let mut x: Vec<f32> = (0..tokens * cols).map(|_| lcg(&mut s) * 4.0).collect();
    // Row 0 block 0: all zero (scale clamps to 1e-6); -0.0 must quantize to 0.
    for c in 0..32.min(cols) {
        w[c] = 0.0;
    }
    if cols > 1 {
        w[1] = -0.0;
    }
    // Row 1: exact ties at q = w/scale = ±0.5 (all magnitudes equal 1 → scale 1, then halves).
    if rows > 1 {
        for c in 0..32.min(cols) {
            w[cols + c] = if c % 2 == 0 { 1.0 } else { -0.5 };
        }
    }
    // Token 0 block 0: all zero (scale 0); token 1: halves on the 63-grid.
    for c in 0..32.min(cols) {
        x[c] = 0.0;
    }
    if tokens > 1 {
        for c in 0..32.min(cols) {
            x[cols + c] = if c == 0 { 63.0 } else { (c as f32) + 0.5 } * if c % 3 == 0 { -1.0 } else { 1.0 };
        }
    }
    // A huge activation in token 2 to stress the plane range.
    if tokens > 2 {
        x[2 * cols] = 1.0e30;
    }
    (w, x)
}

fn run(rows: usize, tokens: usize, cols: usize, seed: u64) {
    let d = dev();
    let (w, x) = case(rows, tokens, cols, seed);
    let (cw, cwd) = studio::w1_pack(&w, rows, cols);
    let (cx, cxd) = studio::x6_quant(&x, tokens, cols);
    let cout = studio::w1x6_matmul(&cw, &cx);

    let gw_in = d.clone_htod(&w).unwrap();
    let gx_in = d.clone_htod(&x).unwrap();
    let (gw, gwd) = gpu::w1_pack(&d, &gw_in, rows, cols).unwrap();
    let (gx, gxd) = gpu::x6_quant(&d, &gx_in, tokens, cols).unwrap();
    let gout = gpu::w1x6_matmul(&d, &gw, &gx).unwrap();
    let gsums = gpu::w1x6_block_sums(&d, &gw, &gx).unwrap();

    assert_eq!(d.clone_dtoh(&gw.bits).unwrap(), cw.bits, "weight bits");
    bits_eq(&d.clone_dtoh(&gw.scales).unwrap(), &cw.scales, "weight scales");
    bits_eq(&d.clone_dtoh(&gwd).unwrap(), &cwd, "weight dequant");
    assert_eq!(d.clone_dtoh(&gx.planes).unwrap(), cx.planes, "activation planes");
    bits_eq(&d.clone_dtoh(&gx.scales).unwrap(), &cx.scales, "activation scales");
    bits_eq(&d.clone_dtoh(&gxd).unwrap(), &cxd, "activation dequant");

    let gs = d.clone_dtoh(&gsums).unwrap();
    let blocks = cw.blocks;
    for t in 0..tokens {
        for m in 0..rows {
            for b in 0..blocks {
                let wi = m * blocks + b;
                let xi = t * blocks + b;
                let want = studio::block_dot(&cw.bits[wi * 2..wi * 2 + 2], &cx.planes[xi * 7..xi * 7 + 7]);
                assert_eq!(gs[(t * rows + m) * blocks + b], want, "block sum t{t} m{m} b{b}");
            }
        }
    }
    bits_eq(&d.clone_dtoh(&gout).unwrap(), &cout, "outputs");
}

#[test]
fn g4_square_blocks() {
    run(64, 16, 256, 1);
}

#[test]
fn g4_ragged_tail_cols_not_multiple_of_32() {
    run(37, 5, 80, 2);
}

#[test]
fn g4_model_shapes() {
    // d_model 1024 → expert hidden 2048 shape, a few tokens.
    run(2048, 4, 1024, 3);
}

#[test]
fn g4_ties_round_to_even() {
    let (w, x) = case(2, 2, 32, 9);
    let (cw, _) = studio::w1_pack(&w, 2, 32);
    // Row 1: scale = mean(|1|,|0.5|) = 0.75; 1/0.75 = 1.33 → 1; -0.5/0.75 = -0.67 → -1.
    assert_eq!(cw.bits[3], u32::MAX);
    let (cx, _) = studio::x6_quant(&x, 2, 32);
    // Token 1: scale = 63/63 = 1; c + 0.5 rounds to even.
    let q = |j: usize| (0..6).fold(0u32, |q, p| q | (((cx.planes[7 + 1 + p] >> j) & 1) << p));
    assert_eq!(q(1), 2); // 1.5 → 2
    assert_eq!(q(2), 2); // 2.5 → 2
    assert_eq!(q(5), 6); // 5.5 → 6
    assert_eq!(q(0), 63);
}

/// Exact ties on the GPU weight path: a block of 16 x 3.0 and 16 x ±1.0 has scale exactly 2.0, so
/// every ±1.0 sits at q = ±0.5 and must round to even (0), as the CPU reference and the Studio do.
/// Planted defect: `rintf` -> `roundf` in the `w1_pack` kernel quantizes those to ±1 and fails.
#[test]
fn g4_weight_ties_round_to_even_on_gpu() {
    let d = dev();
    let w: Vec<f32> = (0..32)
        .map(|c| if c < 16 { 3.0 } else if c % 2 == 0 { 1.0 } else { -1.0 })
        .collect();
    let (cw, cwd) = studio::w1_pack(&w, 1, 32);
    assert_eq!(cw.scales[0], 2.0);
    // The ties dequantize to zero with the weight's sign (rint(-0.5) = -0.0).
    let want: Vec<f32> = (0..32)
        .map(|c| if c < 16 { 2.0 } else if c % 2 == 0 { 0.0 } else { -0.0 })
        .collect();
    bits_eq(&cwd, &want, "cpu tie dequant");
    let (gw, gwd) = gpu::w1_pack(&d, &d.clone_htod(&w).unwrap(), 1, 32).unwrap();
    assert_eq!(d.clone_dtoh(&gw.bits).unwrap(), cw.bits, "tie weight bits");
    bits_eq(&d.clone_dtoh(&gwd).unwrap(), &want, "gpu tie dequant");
}
