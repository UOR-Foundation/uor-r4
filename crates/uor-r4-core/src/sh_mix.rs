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

/// The Gegenbauer polynomial `C_l^{(alpha)}(x)`, by its three-term recurrence.
///
/// `alpha = 1/2` is the Legendre case: `C_l^{(1/2)} = P_l`. That identity is what makes the time
/// mixer and the vocabulary readout one piece of mathematics rather than two that resemble each other.
pub fn gegenbauer(l: usize, alpha: f64, x: f64) -> f64 {
    if l == 0 {
        return 1.0;
    }
    if l == 1 {
        return 2.0 * alpha * x;
    }
    let (mut c0, mut c1) = (1.0, 2.0 * alpha * x);
    for k in 1..l {
        let k = k as f64;
        let c2 = (2.0 * (k + alpha) * x * c1 - (k + 2.0 * alpha - 1.0) * c0) / (k + 1.0);
        c0 = c1;
        c1 = c2;
    }
    c1
}

/// The area of the unit sphere `S^{d-1}`: `2 pi^{d/2} / Gamma(d/2)`, in log space.
pub fn sphere_area(dimension: usize) -> f64 {
    let half = dimension as f64 / 2.0;
    (std::f64::consts::LN_2 + half * PI.ln() - ln_gamma(half)).exp()
}

/// `ln Gamma(x)` by the Lanczos approximation. `Gamma(x)` itself overflows a f64 well before the
/// dimensions this module uses (`Gamma(192)` is about 1e355), so the logarithm is the only form that
/// survives.
fn ln_gamma(x: f64) -> f64 {
    const COEFFS: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        // Reflection; the callers use d >= 3.
        return (PI / (PI * x).sin()).ln() - ln_gamma(1.0 - x);
    }
    let z = x - 1.0;
    let t = z + 7.5;
    let mut a = COEFFS[0];
    for (i, c) in COEFFS.iter().enumerate().skip(1) {
        a += c / (z + i as f64);
    }
    0.5 * (2.0 * PI).ln() + (z + 0.5) * t.ln() - t + a.ln()
}

/// The zonal kernel on `S^{d-1}` as a function of the dot product: the addition theorem, which is
/// exactly what a spherical-harmonic filter reduces to when every coefficient of a degree shares one
/// gain.
///
///     K(u . v) = sum_l gain_l * (2l + d - 2) / ((d - 2) |S^{d-1}|) * C_l^{(d-2)/2}(u . v)
///
/// At `dimension = 3` this is [`zonal`] — the mixer's kernel — and a test pins that equality. At
/// `dimension = width` it is the vocabulary readout's kernel, so one gains vector serves both.
pub fn zonal_from_dot(dot: f64, dimension: usize, gains: &[f64]) -> f64 {
    if dimension < 3 {
        return 0.0;
    }
    let d = dimension as f64;
    let alpha = (d - 2.0) / 2.0;
    let sphere = sphere_area(dimension);
    let dot = dot.clamp(-1.0, 1.0);
    let mut total = 0.0;
    for (l, gain) in gains.iter().enumerate() {
        let weight = (2.0 * l as f64 + d - 2.0) / ((d - 2.0) * sphere);
        total += gain * weight * gegenbauer(l, alpha, dot);
    }
    total
}

/// The same kernel with each degree divided by its value at `dot = 1`, so every term lies in
/// `[-1, 1]` and the gains mean the same thing at every dimension. This is the form the tensor path
/// uses: the exact kernel's constants overflow f32 at dimension 384, where `C_l(1)` is about `1e9`.
///
/// At `dimension = 3` this is `4 pi` times [`zonal`] — one positive constant, which cannot change a
/// ranking.
pub fn zonal_normalised(dot: f64, dimension: usize, gains: &[f64]) -> f64 {
    if dimension < 3 {
        return 0.0;
    }
    let d = dimension as f64;
    let alpha = (d - 2.0) / 2.0;
    let dot = dot.clamp(-1.0, 1.0);
    let mut total = 0.0;
    for (l, gain) in gains.iter().enumerate() {
        let at_one = gegenbauer(l, alpha, 1.0);
        if at_one == 0.0 {
            continue;
        }
        let weight = (2.0 * l as f64 + d - 2.0) / (d - 2.0);
        total += gain * weight * gegenbauer(l, alpha, dot) / at_one;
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
    fn gegenbauer_at_one_half_is_legendre() {
        for x in [-0.83, -0.2, 0.0, 0.45, 0.97] {
            for l in 0..8 {
                assert!(
                    (gegenbauer(l, 0.5, x) - legendre(l, x)).abs() < 1e-10,
                    "C_{l}^{{(1/2)}}({x}) != P_{l}({x})"
                );
            }
        }
    }

    #[test]
    fn the_vocabulary_kernel_is_the_time_kernel_at_dimension_three() {
        // One function: the zonal kernel on S^(d-1). At d = 3 it must be the mixer's kernel exactly,
        // so the two sides of the model share one recurrence and one gains vector.
        let gains = [1.0, 0.5, 0.333_333_333, 0.25, 0.2];
        for dot in [-1.0f64, -0.6, -0.1, 0.0, 0.3, 0.8, 1.0] {
            let gamma = dot.clamp(-1.0, 1.0).acos();
            let time = zonal(gamma, &gains);
            let vocab = zonal_from_dot(dot, 3, &gains);
            assert!(
                (time - vocab).abs() < 1e-10,
                "d=3 disagrees at dot {dot}: {time} vs {vocab}"
            );
        }
    }

    #[test]
    fn the_normalised_kernel_is_bounded_and_peaks_at_alignment() {
        // At the dimension the writer's addressing actually uses (its 8D ports), the normalised
        // kernel is O(1) and decreasing: alignment beats orthogonality at every degree.
        let gains: Vec<f64> = (0..=4).map(|l| 1.0 / (l as f64 + 1.0)).collect();
        let near = zonal_normalised(1.0, 8, &gains);
        let mid = zonal_normalised(0.5, 8, &gains);
        let far = zonal_normalised(0.0, 8, &gains);
        assert!(near > mid && mid > far, "{near} {mid} {far}");
        for dot in [-1.0f64, 0.0, 0.5, 1.0] {
            let value = zonal_normalised(dot, 8, &gains);
            assert!(value.abs() < 100.0, "kernel is not bounded at {dot}: {value}");
        }
    }

    #[test]
    fn the_normalised_kernel_is_dimension_light() {
        // Once each degree is divided by its value at alignment, `C_l^alpha(x)/C_l^alpha(1)` tends to
        // `x^l` as the dimension grows, so the kernel is a polynomial in the cosine and barely glances
        // at d. That is what lets one implementation serve S^2 (time) and S^(d-1) (vocabulary).
        let gains: Vec<f64> = (0..=4).map(|l| 1.0 / (l as f64 + 1.0)).collect();
        for x in [0.0f64, 0.25, 0.5, 0.9] {
            let small = zonal_normalised(x, 3, &gains);
            let large = zonal_normalised(x, 384, &gains);
            let polynomial: f64 = gains
                .iter()
                .enumerate()
                .map(|(l, g)| g * x.powi(l as i32))
                .sum();
            assert!(
                (large - polynomial).abs() < 0.05 * polynomial.abs().max(1e-6),
                "d=384 should approach the polynomial at x={x}: {large} vs {polynomial}"
            );
            // The per-degree weight `(2l+d-2)/(d-2)` differs with d (3 at d=3, 1.005 at d=384), so
            // the two agree in shape, not in scalar: the ranking they induce is the same one.
            assert!(small > 0.0 && large > 0.0, "kernel should stay positive at x={x}");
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
