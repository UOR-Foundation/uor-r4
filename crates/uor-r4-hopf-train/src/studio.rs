//! CPU reference of the Studio's Z/256Z arithmetic (`webGpuTernaryEngine.ts`), operation for
//! operation as `kernels.cu`. The GPU kernels are tested against this module bit for bit, and this
//! module is tested against a plain f64 dot product of the dequantized values.

pub const BLOCK: usize = 32;

/// numpy's float32 pairwise sum for one 32-element block (8 accumulators), as `np.mean` uses it.
pub fn numpy_block_sum(v: &[f32; BLOCK]) -> f32 {
    let mut r = [0f32; 8];
    r.copy_from_slice(&v[..8]);
    for i in (8..BLOCK).step_by(8) {
        for j in 0..8 {
            r[j] += v[i + j];
        }
    }
    ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]))
}

/// A packed 1-plane ternary matrix: `bits[(row*blocks+b)*2] = sign, +1 = mag`, `scales[row*blocks+b]`.
#[derive(Clone, Debug, PartialEq)]
pub struct W1 {
    pub rows: usize,
    pub cols: usize,
    pub blocks: usize,
    pub bits: Vec<u32>,
    pub scales: Vec<f32>,
}

/// Quantize one f32 row-major matrix: `scale = max(mean|w|, 1e-6)`, `q = clamp(rint(w/scale), -1, 1)`.
/// Returns the packed matrix and its dequantized values (`q * scale`).
pub fn w1_pack(w: &[f32], rows: usize, cols: usize) -> (W1, Vec<f32>) {
    assert_eq!(w.len(), rows * cols);
    let blocks = cols.div_ceil(BLOCK);
    let mut bits = vec![0u32; rows * blocks * 2];
    let mut scales = vec![0f32; rows * blocks];
    let mut deq = vec![0f32; rows * cols];
    for row in 0..rows {
        for b in 0..blocks {
            let mut v = [0f32; BLOCK];
            for j in 0..BLOCK {
                let c = b * BLOCK + j;
                if c < cols {
                    v[j] = w[row * cols + c];
                }
            }
            let mut a = [0f32; BLOCK];
            for j in 0..BLOCK {
                a[j] = v[j].abs();
            }
            let scale = (numpy_block_sum(&a) / 32.0).max(1e-6);
            let (mut sign, mut mag) = (0u32, 0u32);
            for j in 0..BLOCK {
                let q = (v[j] / scale).round_ties_even().clamp(-1.0, 1.0);
                if q != 0.0 {
                    mag |= 1 << j;
                    if q < 0.0 {
                        sign |= 1 << j;
                    }
                }
                let c = b * BLOCK + j;
                if c < cols {
                    deq[row * cols + c] = q * scale;
                }
            }
            let id = row * blocks + b;
            bits[id * 2] = sign;
            bits[id * 2 + 1] = mag;
            scales[id] = scale;
        }
    }
    (W1 { rows, cols, blocks, bits, scales }, deq)
}

/// 6-bit activation planes: `planes[(t*blocks+b)*7 + 0] = sign, +1..=6 = m0..m5`.
#[derive(Clone, Debug, PartialEq)]
pub struct X6 {
    pub tokens: usize,
    pub cols: usize,
    pub blocks: usize,
    pub planes: Vec<u32>,
    pub scales: Vec<f32>,
}

/// The Studio's WebGPU activation quantizer: `scale = maxAbs/63`, `q = min(63, rint(|v|/scale))`.
/// A block of zeros has scale 0 and every q 0.
pub fn x6_quant(x: &[f32], tokens: usize, cols: usize) -> (X6, Vec<f32>) {
    assert_eq!(x.len(), tokens * cols);
    let blocks = cols.div_ceil(BLOCK);
    let mut planes = vec![0u32; tokens * blocks * 7];
    let mut scales = vec![0f32; tokens * blocks];
    let mut deq = vec![0f32; tokens * cols];
    for t in 0..tokens {
        for b in 0..blocks {
            let cs = (b * BLOCK..((b + 1) * BLOCK).min(cols)).collect::<Vec<_>>();
            let m = cs.iter().fold(0f32, |m, &c| m.max(x[t * cols + c].abs()));
            let scale = m / 63.0;
            let mut w = [0u32; 7];
            for &c in &cs {
                let j = c - b * BLOCK;
                let v = x[t * cols + c];
                let q = if scale > 0.0 { (v.abs() / scale).round_ties_even().min(63.0) as u32 } else { 0 };
                if v < 0.0 {
                    w[0] |= 1 << j;
                }
                for p in 0..6 {
                    if q & (1 << p) != 0 {
                        w[1 + p] |= 1 << j;
                    }
                }
                let d = q as f32 * scale;
                deq[t * cols + c] = if v < 0.0 { -d } else { d };
            }
            let id = t * blocks + b;
            planes[id * 7..id * 7 + 7].copy_from_slice(&w);
            scales[id] = scale;
        }
    }
    (X6 { tokens, cols, blocks, planes, scales }, deq)
}

/// The WGSL block dot: signed integer sum of `q_w * q_x` over one 32-lane block.
pub fn block_dot(wb: &[u32], xp: &[u32]) -> i32 {
    let diff = wb[0] ^ xp[0];
    let wm = wb[1];
    let mut p = 0i32;
    for j in 0..6 {
        let both = wm & xp[1 + j];
        p += ((both.count_ones() as i32) - (((both & diff).count_ones() as i32) << 1)) << j;
    }
    p
}

/// `out[t][m] = sum_b f32(p) * (wScale * xScale)`, blocks in order.
pub fn w1x6_matmul(w: &W1, x: &X6) -> Vec<f32> {
    assert_eq!(w.blocks, x.blocks);
    let mut out = vec![0f32; x.tokens * w.rows];
    for t in 0..x.tokens {
        for m in 0..w.rows {
            let mut acc = 0f32;
            for b in 0..w.blocks {
                let wi = m * w.blocks + b;
                let xi = t * x.blocks + b;
                let p = block_dot(&w.bits[wi * 2..wi * 2 + 2], &x.planes[xi * 7..xi * 7 + 7]);
                acc += p as f32 * (w.scales[wi] * x.scales[xi]);
            }
            out[t * w.rows + m] = acc;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn lcg(seed: &mut u64) -> f32 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((*seed >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }

    #[test]
    fn block_dot_equals_signed_integer_product() {
        let mut s = 7u64;
        let (rows, toks, cols) = (5, 4, 96);
        let w: Vec<f32> = (0..rows * cols).map(|_| lcg(&mut s)).collect();
        let mut x: Vec<f32> = (0..toks * cols).map(|_| lcg(&mut s) * 3.0).collect();
        x[..32].fill(0.0); // a zero block: scale 0
        let (pw, wd) = w1_pack(&w, rows, cols);
        let (px, xd) = x6_quant(&x, toks, cols);
        let got = w1x6_matmul(&pw, &px);
        for t in 0..toks {
            for m in 0..rows {
                let want: f64 = (0..cols).map(|c| wd[m * cols + c] as f64 * xd[t * cols + c] as f64).sum();
                let g = got[t * rows + m] as f64;
                assert!((g - want).abs() <= 1e-5 * (1.0 + want.abs()), "t{t} m{m}: {g} vs {want}");
            }
        }
    }

    #[test]
    fn ternary_values_and_six_bit_range() {
        let mut s = 3u64;
        let w: Vec<f32> = (0..64).map(|_| lcg(&mut s)).collect();
        let (_, wd) = w1_pack(&w, 1, 64);
        let (pw, _) = w1_pack(&w, 1, 64);
        for (c, d) in wd.iter().enumerate() {
            let q = d / pw.scales[c / 32];
            assert!(q == 0.0 || q == 1.0 || q == -1.0);
        }
        let x: Vec<f32> = (0..64).map(|_| lcg(&mut s)).collect();
        let (px, xd) = x6_quant(&x, 1, 64);
        for (c, d) in xd.iter().enumerate() {
            let q = (d / px.scales[c / 32]).abs();
            assert!(q <= 63.0 && (q - q.round()).abs() < 1e-3);
        }
    }
}
