//! numpy's reduction order, so the exporter's statistics equal `train_uor_r4_gpu.py`'s to the bit.
//! `np.sum` over a contiguous array starts from the identity 0 and adds one pairwise sum
//! (`pairwise_sum` in numpy's `loops_utils.h.src`: 8 accumulators up to 128 elements, halves on a
//! multiple of 8 above).

const PW_BLOCKSIZE: usize = 128;

macro_rules! pairwise {
    ($name:ident, $t:ty) => {
        pub fn $name<F: Fn(usize) -> $t + Copy>(a: F, start: usize, n: usize) -> $t {
            if n < 8 {
                let mut res: $t = 0.0;
                for i in 0..n {
                    res += a(start + i);
                }
                res
            } else if n <= PW_BLOCKSIZE {
                let mut r = [0 as $t; 8];
                for j in 0..8 {
                    r[j] = a(start + j);
                }
                let mut i = 8;
                while i < n - (n % 8) {
                    for j in 0..8 {
                        r[j] += a(start + i + j);
                    }
                    i += 8;
                }
                let mut res = ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]));
                while i < n {
                    res += a(start + i);
                    i += 1;
                }
                res
            } else {
                let mut n2 = n / 2;
                n2 -= n2 % 8;
                $name(a, start, n2) + $name(a, start + n2, n - n2)
            }
        }
    };
}

pairwise!(pairwise_f32, f32);
pairwise!(pairwise_f64, f64);

/// `np.sum(a)` for a contiguous float32 array of `n` elements.
pub fn sum_f32<F: Fn(usize) -> f32 + Copy>(a: F, n: usize) -> f32 {
    0.0f32 + pairwise_f32(a, 0, n)
}

/// `np.sum(a)` for a contiguous float64 array of `n` elements.
pub fn sum_f64<F: Fn(usize) -> f64 + Copy>(a: F, n: usize) -> f64 {
    0.0f64 + pairwise_f64(a, 0, n)
}

/// `float(np.mean(list_of_floats))`.
pub fn mean_f64(v: &[f64]) -> f64 {
    sum_f64(|i| v[i], v.len()) / v.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_of_32_matches_studio_block_sum() {
        let v: [f32; 32] = std::array::from_fn(|i| (i as f32 * 0.37).sin());
        assert_eq!(sum_f32(|i| v[i], 32).to_bits(), crate::studio::numpy_block_sum(&v).to_bits());
    }

    #[test]
    fn integers_sum_exactly() {
        assert_eq!(sum_f64(|i| i as f64, 1000), 499500.0);
        assert_eq!(sum_f64(|i| i as f64, 5), 10.0);
    }
}
