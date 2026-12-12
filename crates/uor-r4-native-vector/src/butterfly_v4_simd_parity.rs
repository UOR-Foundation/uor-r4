//! Bit-identity checks for the wasm32 SIMD128 kernels of [`crate::butterfly_rotor_v4`] (D85).
//!
//! The kernels compile only for wasm32 with `simd128`, so no host test runs them.
//! `web/studio/verify_wasm_simd_parity.mjs` runs these checks in Node.
#![forbid(unsafe_code)]

use crate::butterfly_rotor::LossKind;
use crate::butterfly_rotor_v4::{ButterflyV4Config, ButterflyV4Model, ButterflyV4Prepared};
use crate::{Error, Result};

/// How many kernels [`kernel_mismatch`] numbers, from 1.
pub const KERNELS: u32 = 14;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub use kernels::kernel_mismatch;

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod kernels {
    use super::Rng;
    use crate::butterfly_rotor::ACT_CLAMP;
    use crate::butterfly_rotor_v4::wasm_simd as simd;

    const C: i64 = ACT_CLAMP as i64;

    impl Rng {
        /// In `-max..=max`, with both ends and zero common.
        fn value(&mut self, max: i64) -> i64 {
            match self.next() % 12 {
                0 => max,
                1 => -max,
                2 => 0,
                _ => ((self.next() >> 1) as i64) % (2 * max + 1) - max,
            }
        }
        fn i32s(&mut self, n: usize, max: i64) -> Vec<i32> {
            (0..n).map(|_| self.value(max) as i32).collect()
        }
        fn i16s(&mut self, n: usize) -> Vec<i16> {
            (0..n).map(|_| self.value(32_768).clamp(-32_768, 32_767) as i16).collect()
        }
    }

    fn round_shift(v: i64, shift: u32) -> i64 {
        (v + (1 << (shift - 1))) >> shift
    }

    fn narrow_clamp(v: i64) -> i32 {
        (v as i32).clamp(-ACT_CLAMP, ACT_CLAMP)
    }

    fn square_sum(x: &[i32]) -> u64 {
        x.iter().fold(0u64, |s, &v| s.wrapping_add((i64::from(v) * i64::from(v)) as u64))
    }

    fn products(x: &[i32], w: &[i16]) -> Vec<i64> {
        x.iter().zip(w).map(|(&x, &w)| i64::from(x) * i64::from(w)).collect()
    }

    /// The lifting butterfly written out pair by pair.
    fn lifting(x: &mut [i32], shears: &[i16], betas: &[i16]) {
        let n = x.len();
        let shear = |k: i16, v: i32| round_shift(i64::from(k) * i64::from(v), 15) as i32;
        for s in 0..n.trailing_zeros() as usize {
            let stride = 1 << s;
            for pair in 0..n / 2 {
                let lo = (pair / stride) * 2 * stride + pair % stride;
                let hi = lo + stride;
                let (al, be) = (shears[s * n / 2 + pair], betas[s * n / 2 + pair]);
                let a = x[lo].wrapping_add(shear(al, x[hi]));
                x[hi] = x[hi].wrapping_add(shear(be, a));
                x[lo] = a.wrapping_add(shear(al, x[hi]));
            }
        }
    }

    pub fn kernel_mismatch(seed: u64, rounds: u32, planted: u32) -> u32 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        // Whole vectors, remainders of every length, and the served widths.
        let lengths = [1usize, 2, 3, 4, 5, 6, 7, 8, 12, 15, 16, 31, 32, 64, 128, 1024];
        for round in 0..rounds {
            let n = lengths[round as usize % lengths.len()];
            // A butterfly over a clamped vector reaches 33 * ACT_CLAMP.
            let (x, y) = (rng.i32s(n, 33 * C), rng.i32s(n, 33 * C));
            let w = rng.i16s(n);
            let max_abs = x.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
            macro_rules! same {
                ($number:expr, $got:expr, $want:expr) => {
                    if planted == $number || $got != $want {
                        return $number;
                    }
                };
            }

            // The callers read the sum only when the maximum is at most ACT_CLAMP.
            let held = rng.i32s(n, C);
            let held_max = held.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
            same!(1, (simd::norm2_and_max_abs(&held), simd::norm2_and_max_abs(&x).1), ((square_sum(&held), held_max), max_abs));
            same!(2, simd::max_abs_i32(&x), max_abs);

            let scaled: Vec<i32> =
                products(&x, &w).into_iter().map(|p| narrow_clamp(round_shift(p, 12))).collect();
            let mut out = x.clone();
            simd::diag_scale_q12_inplace(&mut out, &w);
            same!(3, out, scaled);
            let mut out = vec![0; n];
            let norm2 = simd::diag_scale_q12_norm2(&x, &w, &mut out);
            same!(4, (out, norm2), (scaled.clone(), square_sum(&scaled)));

            let mut out = x.clone();
            simd::reglu_forward_slice(&mut out, &y);
            let want: Vec<i32> = x
                .iter()
                .zip(&y)
                .map(|(&u, &g)| round_shift(i64::from(u.max(0)) * i64::from(g), 15).clamp(-C, C) as i32)
                .collect();
            same!(5, out, want);

            let mut out = x.clone();
            simd::add_clamp_slice(&mut out, &y);
            let want: Vec<i32> =
                x.iter().zip(&y).map(|(&a, &b)| narrow_clamp(i64::from(a) + i64::from(b))).collect();
            same!(6, out, want);

            let mut halves = vec![0i16; 2 * n];
            let want: i64 = products(&held, &w).iter().sum();
            same!(7, simd::Split::new(&held, &mut halves).dot(&w), want);
            let from = rng.next() as usize % n;
            let want: i64 = products(&held[from..], &w[from..]).iter().sum();
            same!(8, simd::Split::new(&held, &mut halves).slice(from..n).dot(&w[from..]), want);

            let weight = (rng.next() % 32_769) as i32;
            let mut out = held.clone();
            simd::pkm_accumulate_row(&mut out, &w, weight);
            let want: Vec<i32> = held
                .iter()
                .zip(&w)
                .map(|(&d, &v)| narrow_clamp(i64::from(d) + round_shift(i64::from(weight) * i64::from(v), 15)))
                .collect();
            same!(9, out, want);

            // Eight taps of clamped values: the newest row, then seven of history.
            let (hist, taps) = (rng.i32s(7 * n, C), rng.i16s(8 * n));
            let mut out = vec![0; n];
            simd::shift_mix(&held, &hist, &taps, &mut out);
            let rows = [&held[..], &hist[..]].concat();
            let want: Vec<i32> = (0..n)
                .map(|d| {
                    let acc: i64 = (0..8)
                        .map(|t| i64::from(rows[t * n + d]) * i64::from(taps[t * n + d]))
                        .sum();
                    round_shift(acc, 15).clamp(-C, C) as i32
                })
                .collect();
            same!(10, out, want);

            // The caller uses this kernel only under `max_abs * inv_rms < 2^47`.
            let limit = ((1u64 << 47) - 1) / u64::from(max_abs.max(1));
            let inv_rms = ((1u64 << 40) / (1 + rng.next() % (1 << 22))).min(limit) as i64;
            let mut out = vec![0; n];
            simd::rmsnorm_scale_i64(&x, &w, &mut out, inv_rms);
            let want: Vec<i32> =
                products(&x, &w).iter().map(|&p| narrow_clamp(round_shift(p * inv_rms, 37))).collect();
            same!(11, out, want);

            // Rotor tangents: past the clamp, at it, and small enough for norms near 2^15.
            let reach = [33 * C, 1 << 18, 1 << 15, 300][round as usize % 4];
            let tangents = rng.i32s(16 * (n / 16 + 1), reach);
            let mut norms = vec![0; tangents.len() / 4];
            simd::unit_quat_norms(&tangents, &mut norms);
            let want: Vec<i32> = tangents
                .chunks_exact(4)
                .map(|q| {
                    let squares = q[1..].iter().map(|&v| i64::from(v.clamp(-(1 << 18), 1 << 18)).pow(2));
                    ((1i64 << 30) + squares.sum::<i64>()).isqrt() as i32
                })
                .collect();
            same!(13, norms, want);

            let (q, key) = (rng.i32s(64, C), rng.i32s(64, C));
            let (q, key): (&[i32; 64], &[i32; 64]) = ((&q[..]).try_into().unwrap(), (&key[..]).try_into().unwrap());
            let want: i64 = q.iter().zip(key).map(|(&a, &b)| i64::from(a) * i64::from(b)).sum();
            same!(14, simd::KeyQuery::new(q).dot(key), want);

            if n >= 2 && n.is_power_of_two() {
                let stages = n.trailing_zeros() as usize;
                let (shears, betas) = (rng.i16s(n / 2 * stages), rng.i16s(n / 2 * stages));
                let mut want = held.clone();
                lifting(&mut want, &shears, &betas);
                let mut out = held;
                simd::butterfly_forward_noclamp(&mut out, &shears, &betas, n, stages);
                same!(12, out, want);
            }
        }
        0
    }
}

struct Fnv(u64);

impl Fnv {
    fn i32s(&mut self, values: &[i32]) {
        for byte in values.iter().flat_map(|v| v.to_le_bytes()) {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3);
        }
    }
}

/// Runs the served step ([`ButterflyV4Prepared::step_greedy`]) beside the scalar reference step
/// ([`ButterflyV4Model::step`]) and fails at the first difference in the token, the hidden states,
/// the carry, the shift history or the read memories. A third session takes every token through
/// the prompt step ([`ButterflyV4Prepared::step_prompt`]) and must hold the same state. Returns a digest of the same state, for
/// comparison between builds. From `dim` 256 the model has trunk attention, from 64 a memory read.
pub fn model_digest(dim: usize, steps: usize, seed: u64) -> Result<u64> {
    let mut model = ButterflyV4Model::new(ButterflyV4Config {
        vocab: 256,
        dim,
        layers: 3,
        reglu_branches: 2,
        pkm_heads: 2,
        pkm_sub_keys: 8,
        loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
        seed,
    })?;
    // Fresh reads have zero output gain, an exact no-op; give them one.
    if dim >= 256 {
        model.enable_trunk_attn(vec![1, 2])?;
        for block in model.attn.iter_mut().flat_map(|a| &mut a.blocks) {
            block.g_q12.iter_mut().enumerate().for_each(|(i, g)| *g = 512 - (i % 1024) as i16);
        }
    }
    if dim >= 64 {
        model.enable_kv_read(seed ^ 77)?;
        if let Some(kv) = &mut model.kv {
            kv.o_gain_q12.iter_mut().enumerate().for_each(|(i, g)| *g = 1024 - (i % 512) as i16);
        }
    }
    let served = ButterflyV4Prepared::from_model(&model)?;
    let (mut reference, mut fast) = (model.new_session(), served.new_session());
    let mut prompt = served.new_session();
    let mut rng = Rng(seed | 1);
    let mut digest = Fnv(0xCBF2_9CE4_8422_2325);
    for step in 0..steps {
        // Mostly a repeating phrase, so that the reads find what they stored; never BOS.
        let token = match rng.next() % 4 {
            0 => 2 + (rng.next() % 250) as u16,
            _ => 2 + (step % 37) as u16 * 5,
        };
        let want = model.step(token, &mut reference)?;
        let got = served.step_greedy(token, &mut fast)?;
        if got != want.greedy_token
            || fast.last_hidden_fine_q15() != want.hidden_fine_q15
            || fast.last_hidden_coarse_q15() != want.hidden_coarse_q15
            || fast.carry != reference.carry
            || fast.shift_hist != reference.shift_hist
            || fast.attn_mem != reference.attn_mem
            || fast.kv_mem != reference.kv_mem
        {
            return Err(Error::Invalid(format!("dim {dim}: step {step} differs from the reference")));
        }
        served.step_prompt(token, &mut prompt)?;
        if prompt.carry != fast.carry
            || prompt.shift_hist != fast.shift_hist
            || prompt.attn_mem != fast.attn_mem
            || prompt.kv_mem != fast.kv_mem
            || prompt.tokens_seen != fast.tokens_seen
        {
            return Err(Error::Invalid(format!("dim {dim}: prompt step {step} differs from the served step")));
        }
        digest.i32s(&[i32::from(got)]);
        digest.i32s(fast.last_hidden_fine_q15());
        digest.i32s(fast.last_hidden_coarse_q15());
        fast.carry.iter().for_each(|c| digest.i32s(c));
    }
    Ok(digest.0)
}

#[cfg(test)]
mod tests {
    use super::model_digest;

    #[test]
    fn the_digest_is_stable_and_follows_the_model() {
        let one = model_digest(64, 40, 1).unwrap();
        assert_eq!(one, model_digest(64, 40, 1).unwrap());
        assert_ne!(one, model_digest(64, 40, 2).unwrap());
        assert_ne!(one, model_digest(64, 41, 1).unwrap());
        assert!(model_digest(256, 40, 1).is_ok());
    }
}
