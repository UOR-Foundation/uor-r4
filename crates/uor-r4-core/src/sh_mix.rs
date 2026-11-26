//! Spherical-harmonic mixing: project a sequence onto real spherical harmonics, scale each degree,
//! and reconstruct.
//!
//! Positions are placed on a sphere by a Fibonacci (equal-area) lattice, so the sequence becomes a
//! sampled function on S^2. The real spherical harmonics `Y_lm` are evaluated by the associated
//! Legendre recurrence (no dense matrix product), the coefficients are `c_lm = sum_t x_t Y_lm(t)`,
//! each one is scaled by a gain for its degree `l`, and the sequence is reconstructed as
//! `y_t = sum_lm c_lm g_l Y_lm(t)`.
//!
//! Cost is `O(n * K)` with `K = (l_max+1)^2` basis functions, and `K` is fixed, so it is linear in `n`.
//! The operator is **global**: position `t` sees every other position. For next-token training that is
//! leakage unless the operator is causalised, and the test below records the fact rather than hiding it.

use std::f64::consts::PI;

/// `n` points on the unit sphere by the Fibonacci lattice: equal-area and evenly spread.
pub fn points(n: usize) -> Vec<(f64, f64)> {
    // cos(theta) from 1 down to -1; phi by the golden angle.
    let golden = PI * (3.0 - 5.0_f64.sqrt());
    (0..n)
        .map(|i| {
            let z = 1.0 - (2.0 * i as f64 + 1.0) / n as f64;
            let theta = z.clamp(-1.0, 1.0).acos();
            let phi = golden * i as f64;
            (theta, phi)
        })
        .collect()
}

/// The real spherical harmonics at `n` points, up to degree `l_max`, as `(l, m, values)` rows.
///
/// `m >= 0` uses `cos(m phi)` and `m < 0` uses `sin(|m| phi)`, with the standard normalisation. The
/// associated Legendre functions come from the three-term recurrences, so no matrix is formed.
pub fn basis(n: usize, l_max: usize) -> Vec<(usize, i32, Vec<f64>)> {
    let points = points(n);
    let cos_theta: Vec<f64> = points.iter().map(|(theta, _)| theta.cos()).collect();
    let sin_theta: Vec<f64> = points.iter().map(|(theta, _)| theta.sin()).collect();
    let phi: Vec<f64> = points.iter().map(|(_, phi)| *phi).collect();

    // P[l][m] as n-length rows, built up to l_max.
    let mut p: Vec<Vec<Option<Vec<f64>>>> = vec![vec![None; l_max + 1]; l_max + 1];
    p[0][0] = Some(vec![1.0; n]);
    for m in 1..=l_max {
        let prev = p[m - 1][m - 1].clone().expect("diagonal");
        let row: Vec<f64> = (0..n)
            .map(|i| -(2.0 * m as f64 - 1.0) * sin_theta[i] * prev[i])
            .collect();
        p[m][m] = Some(row);
    }
    for m in 0..l_max {
        let diag = p[m][m].clone().expect("diagonal");
        let row: Vec<f64> = (0..n)
            .map(|i| (2.0 * m as f64 + 1.0) * cos_theta[i] * diag[i])
            .collect();
        p[m + 1][m] = Some(row);
    }

    let mut rows = Vec::new();
    for l in 0..=l_max {
        for m in 0..=l {
            if m + 2 <= l {
                let a = p[l - 1][m].clone().expect("l-1");
                let b = p[l - 2][m].clone().expect("l-2");
                let row: Vec<f64> = (0..n)
                    .map(|i| {
                        ((2.0 * l as f64 - 1.0) * cos_theta[i] * a[i]
                            - (l as f64 + m as f64 - 1.0) * b[i])
                            / (l as f64 - m as f64)
                    })
                    .collect();
                p[l][m] = Some(row);
            }
            let plm = p[l][m].clone().expect("plm");
            let norm = ((2.0 * l as f64 + 1.0) / (4.0 * PI)
                * factorial_ratio(l as f64, m as f64))
            .sqrt();
            if m == 0 {
                rows.push((l, 0, plm.iter().map(|v| norm * v).collect()));
            } else {
                let cos_row: Vec<f64> = (0..n)
                    .map(|i| norm * std::f64::consts::SQRT_2 * plm[i] * (m as f64 * phi[i]).cos())
                    .collect();
                let sin_row: Vec<f64> = (0..n)
                    .map(|i| norm * std::f64::consts::SQRT_2 * plm[i] * (m as f64 * phi[i]).sin())
                    .collect();
                rows.push((l, m as i32, cos_row));
                rows.push((l, -(m as i32), sin_row));
            }
        }
    }
    rows
}

/// `(l-m)! / (l+m)!`, built as a product so large `l` does not overflow a factorial.
fn factorial_ratio(l: f64, m: f64) -> f64 {
    let mut ratio = 1.0;
    let mut k = l - m + 1.0;
    while k <= l + m {
        ratio /= k;
        k += 1.0;
    }
    ratio
}

/// Project one signal onto the basis, scale by degree, and reconstruct.
pub fn mix(signal: &[f64], basis_rows: &[(usize, i32, Vec<f64>)], gains: &[f64]) -> Vec<f64> {
    let n = signal.len();
    let mut out = vec![0.0; n];
    for (l, _m, row) in basis_rows {
        let coeff: f64 = row.iter().zip(signal).map(|(y, x)| y * x).sum();
        let gain = gains.get(*l).copied().unwrap_or(1.0);
        if gain == 0.0 {
            continue;
        }
        let scaled = coeff * gain;
        for i in 0..n {
            out[i] += scaled * row[i];
        }
    }
    out
}

/// The Legendre polynomial `P_l(x)` by the three-term recurrence.
pub fn legendre(l: usize, x: f64) -> f64 {
    if l == 0 {
        return 1.0;
    }
    if l == 1 {
        return x;
    }
    let (mut p0, mut p1) = (1.0, x);
    for k in 2..=l {
        let k = k as f64;
        let p2 = ((2.0 * k - 1.0) * x * p1 - (k - 1.0) * p0) / k;
        p0 = p1;
        p1 = p2;
    }
    p1
}

/// The zonal kernel an SH filter reduces to when every coefficient of a degree shares one gain:
/// `K(gamma) = sum_l gain_l * (2l+1)/(4 pi) * P_l(cos gamma)`.
///
/// By the addition theorem this equals `sum_m Y_lm(s) Y_lm(t)` at angular distance `gamma`, so a
/// kernel built this way is the spherical-harmonic filter, not an approximation of it. The test below
/// checks that identity against [`basis`] directly.
pub fn zonal(gamma: f64, gains: &[f64]) -> f64 {
    let x = gamma.cos();
    let mut total = 0.0;
    for (l, gain) in gains.iter().enumerate() {
        total += gain * (2.0 * l as f64 + 1.0) / (4.0 * PI) * legendre(l, x);
    }
    total
}

/// The dyadic causal filter: lags `1, 2, 4, ... < time`, each weighted by the zonal kernel at the
/// angular offset that lag stands for (`gamma = 2 pi lag / time`) and by a recency decay.
///
/// This is the causal form of the spherical-harmonic mix. A transform over the whole window lets
/// position `t` read position `t+k`, which is label leakage for a next-token objective, so the filter
/// is built from lags only: one shifted add per scale, `O(time log time)` in all, and every operation
/// is a shift and an add, so no dense product is formed.
///
/// Weights are normalised to sum to one in absolute value, so the filter cannot change a stream's
/// scale; the injection site still normalises on both sides.
pub fn dyadic_taps(time: usize, l_max: usize, decay: f64) -> Vec<(usize, f64)> {
    // A soft `1/(l+1)` falloff on degree: broad (low-degree) coupling survives, fine angular detail
    // fades. It is a fixed filter bank, the same choice a wavelet basis makes.
    let gains: Vec<f64> = (0..=l_max).map(|l| 1.0 / (l as f64 + 1.0)).collect();
    let mut taps = Vec::new();
    let mut lag = 1usize;
    while lag < time {
        let gamma = 2.0 * PI * lag as f64 / time as f64;
        let weight = zonal(gamma, &gains) * decay.powi(lag as i32);
        taps.push((lag, weight));
        lag *= 2;
    }
    let total: f64 = taps.iter().map(|(_, w)| w.abs()).sum();
    if total > 0.0 {
        for (_, w) in taps.iter_mut() {
            *w /= total;
        }
    }
    taps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_constant_signal_reconstructs_as_a_constant() {
        let n = 192;
        let rows = basis(n, 4);
        let signal = vec![0.7f64; n];
        let out = mix(&signal, &rows, &[1.0; 8]);
        let mean = out.iter().sum::<f64>() / n as f64;
        let worst = out.iter().map(|v| (v - mean).abs()).fold(0.0f64, f64::max);
        eprintln!("constant: mean {mean:.6} worst deviation {worst:.3e}");
        assert!(worst < 0.05 * mean.abs().max(1e-12), "ripple {worst} against mean {mean}");
    }

    #[test]
    fn a_single_basis_function_reconstructs_as_itself() {
        let n = 192;
        let rows = basis(n, 3);
        // The l=1, m=0 term (a cosine of polar angle) is in the basis, so it must survive.
        let (_, _, row) = rows
            .iter()
            .find(|(l, m, _)| *l == 1 && *m == 0)
            .expect("l=1 m=0");
        let out = mix(row, &rows, &[1.0; 8]);
        // Reconstruction is a scaled copy of the same direction: compare unit vectors, because the
        // quadrature normalisation means the scalar factor is not 1.
        let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
        let (a, b) = (norm(row), norm(&out));
        let cosine: f64 = row.iter().zip(&out).map(|(x, y)| x * y).sum::<f64>() / (a * b);
        assert!(cosine > 0.999, "projection changed direction: cosine {cosine}");
    }

    #[test]
    fn the_basis_is_nearly_orthogonal_under_the_equal_area_quadrature() {
        let n = 512;
        let rows = basis(n, 4);
        let norm = |row: &[f64]| row.iter().map(|v| v * v).sum::<f64>() / n as f64;
        let inner = |a: &[f64], b: &[f64]| {
            a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>() / n as f64
        };
        for (i, (_, _, a)) in rows.iter().enumerate() {
            let na = norm(a);
            assert!(na > 0.0);
            for (_, _, b) in rows.iter().skip(i + 1) {
                let cross = inner(a, b).abs();
                assert!(cross < 0.05 * na.sqrt(), "rows are not orthogonal: {cross}");
            }
        }
    }

    #[test]
    fn the_legendre_recurrence_matches_the_closed_forms() {
        for x in [-0.9, -0.3, 0.0, 0.4, 0.95] {
            assert!((legendre(0, x) - 1.0).abs() < 1e-12);
            assert!((legendre(1, x) - x).abs() < 1e-12);
            assert!((legendre(2, x) - (3.0 * x * x - 1.0) / 2.0).abs() < 1e-12);
            assert!((legendre(3, x) - (5.0 * x * x * x - 3.0 * x) / 2.0).abs() < 1e-12);
        }
    }

    #[test]
    fn the_zonal_kernel_is_the_addition_theorem() {
        // sum_m Y_lm(s) Y_lm(t) == (2l+1)/(4 pi) P_l(cos gamma), checked against `basis` itself.
        let n = 512;
        let l_max = 3;
        let rows = basis(n, l_max);
        let points = points(n);
        for &(i, j) in &[(0usize, 1usize), (7, 300), (100, 511), (0, 400)] {
            let (ti, pi_) = points[i];
            let (tj, pj) = points[j];
            let cos_gamma =
                ti.cos() * tj.cos() + ti.sin() * tj.sin() * (pi_ - pj).cos();
            let gamma = cos_gamma.clamp(-1.0, 1.0).acos();
            for l in 0..=l_max {
                let mut sum = 0.0;
                for (row_l, _m, row) in rows.iter() {
                    if *row_l == l {
                        sum += row[i] * row[j];
                    }
                }
                let mut gains = vec![0.0; l_max + 1];
                gains[l] = 1.0;
                let expected = zonal(gamma, &gains);
                assert!(
                    (sum - expected).abs() < 2e-3,
                    "degree {l}: addition theorem {sum} vs zonal {expected} at points {i},{j}"
                );
            }
        }
    }

    #[test]
    fn the_dyadic_filter_uses_only_past_lags_and_is_normalised() {
        for time in [1usize, 7, 192, 512] {
            let taps = dyadic_taps(time, 4, 0.99);
            let mut expected = 1usize;
            for (lag, _) in &taps {
                assert_eq!(*lag, expected, "lags must be dyadic and ascending");
                assert!(*lag >= 1, "a lag of zero would read the current token");
                assert!(*lag < time, "a lag outside the window cannot be read");
                expected *= 2;
            }
            if taps.is_empty() {
                // A one-token window has no past to read: the filter is empty by construction.
                assert_eq!(time, 1, "only a one-token window may have no taps");
                continue;
            }
            let total: f64 = taps.iter().map(|(_, w)| w.abs()).sum();
            assert!((total - 1.0).abs() < 1e-9, "weights are not normalised: {total}");
        }
    }

    #[test]
    fn a_degree_gain_of_zero_removes_that_degree() {
        let n = 192;
        let rows = basis(n, 3);
        let (_, _, row) = rows
            .iter()
            .find(|(l, m, _)| *l == 1 && *m == 0)
            .expect("l=1 m=0");
        // Kill degree 1: the signal reconstructions lose the term.
        let mut gains = vec![1.0; 8];
        gains[1] = 0.0;
        let out = mix(row, &rows, &gains);
        let energy: f64 = out.iter().map(|v| v * v).sum();
        let input: f64 = row.iter().map(|v| v * v).sum();
        eprintln!("zeroed degree: residual {energy:.3e} against input {input:.3e}");
        assert!(energy < 0.01 * input, "degree 1 should be gone, energy {energy}");
    }
}
