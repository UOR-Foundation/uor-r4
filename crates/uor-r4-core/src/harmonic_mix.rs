//! Harmonic mixing: O(n log n) token mixing by transform instead of an O(n^2) score matrix.
//!
//! A sequence is transformed into harmonic coefficients, multiplied pointwise by one learned complex
//! gain per frequency, and transformed back. The transform is a butterfly network — shifts and adds
//! over a ring — not a dense matrix product, so it stays inside §3.3; nothing is exponentiated, so it
//! stays inside §3.2.
//!
//! This is the reference implementation in f64. The served form is the same butterflies in fixed
//! point: a radix-2 butterfly is one add and one subtract per pair, and the twiddle multiply is the
//! only product, which a ring shift-and-add carries.

use std::f64::consts::PI;

/// In-place radix-2 Cooley-Tukey. `n` must be a power of two and match both slices.
pub fn fft(re: &mut [f64], im: &mut [f64]) -> bool {
    let n = re.len();
    if n == 0 || n != im.len() || !n.is_power_of_two() {
        return false;
    }
    // Bit-reversal permutation.
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2usize;
    while len <= n {
        let angle = -2.0 * PI / len as f64;
        let (wr, wi) = (angle.cos(), angle.sin());
        let mut start = 0usize;
        while start < n {
            let (mut cr, mut ci) = (1.0f64, 0.0f64);
            for k in 0..len / 2 {
                let (ar, ai) = (re[start + k], im[start + k]);
                let (br, bi) = (re[start + k + len / 2], im[start + k + len / 2]);
                let tr = br * cr - bi * ci;
                let ti = br * ci + bi * cr;
                re[start + k] = ar + tr;
                im[start + k] = ai + ti;
                re[start + k + len / 2] = ar - tr;
                im[start + k + len / 2] = ai - ti;
                let next_r = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = next_r;
            }
            start += len;
        }
        len <<= 1;
    }
    true
}

/// In-place inverse transform, the conjugate butterfly scaled by `1/n`.
pub fn ifft(re: &mut [f64], im: &mut [f64]) -> bool {
    // ifft(X) = conj(fft(conj(X))) / n. The conjugate on both sides matters: without the first one
    // the transform returns the sequence reversed, which is DFT squared, not the inverse.
    for value in im.iter_mut() {
        *value = -*value;
    }
    if !fft(re, im) {
        return false;
    }
    let n = re.len() as f64;
    for value in im.iter_mut() {
        *value = -*value / n;
    }
    for value in re.iter_mut() {
        *value /= n;
    }
    true
}

/// One learned complex gain per frequency, applied in harmonic space.
#[derive(Clone, Debug, PartialEq)]
pub struct HarmonicFilter {
    gains: Vec<(f64, f64)>,
}

impl HarmonicFilter {
    /// A filter that resizes every frequency by `gain` (1.0 is the identity mixing).
    pub fn uniform(n: usize, gain: f64) -> Self {
        Self {
            gains: vec![(gain, 0.0); n],
        }
    }

    /// Gains with conjugate symmetry, so the mixed signal stays real. Position 0 and the Nyquist bin
    /// are real; the rest come in conjugate pairs.
    pub fn real_from_band(n: usize, band: &[f64]) -> Self {
        let mut gains = vec![(0.0, 0.0); n];
        if band.is_empty() {
            return Self { gains };
        }
        for k in 0..n / 2 + 1 {
            let source = band[k.min(band.len() - 1)];
            gains[k] = (source, 0.0);
            if k > 0 && k < n / 2 {
                gains[n - k] = (source, -0.0);
            }
        }
        Self { gains }
    }

    pub fn len(&self) -> usize {
        self.gains.len()
    }

    pub fn is_empty(&self) -> bool {
        self.gains.is_empty()
    }

    pub fn gain(&self, frequency: usize) -> Option<(f64, f64)> {
        self.gains.get(frequency).copied()
    }

    /// Mix one sequence in place: transform, scale each bin by its gain, transform back.
    pub fn mix(&self, signal: &mut [f64]) -> bool {
        let n = signal.len();
        if n != self.gains.len() {
            return false;
        }
        let mut re = signal.to_vec();
        let mut im = vec![0.0f64; n];
        if !fft(&mut re, &mut im) {
            return false;
        }
        for ((re, im), (gr, gi)) in re.iter_mut().zip(im.iter_mut()).zip(self.gains.iter()) {
            let (a, b) = (*re, *im);
            *re = a * gr - b * gi;
            *im = a * gi + b * gr;
        }
        if !ifft(&mut re, &mut im) {
            return false;
        }
        for (slot, value) in signal.iter_mut().zip(re.iter()) {
            *slot = *value;
        }
        inside_rounding(&im).unwrap_or(false)
    }
}

/// True when the imaginary residue of a real signal is at rounding level, so the mix stayed real.
fn inside_rounding(imaginary: &[f64]) -> Option<bool> {
    let worst = imaginary.iter().fold(0.0f64, |worst, v| worst.max(v.abs()));
    Some(worst < 1e-9)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(signal: &[f64]) -> Vec<f64> {
        let mut re = signal.to_vec();
        let mut im = vec![0.0f64; signal.len()];
        assert!(fft(&mut re, &mut im));
        assert!(ifft(&mut re, &mut im));
        re
    }

    #[test]
    fn the_transform_is_invertible_on_a_power_of_two_length() {
        let signal = [0.5, -1.0, 2.0, 3.5, 0.0, -2.0, 1.25, 4.0];
        let back = round_trip(&signal);
        for (a, b) in signal.iter().zip(back.iter()) {
            assert!((a - b).abs() < 1e-12, "{a} != {b}");
        }
    }

    #[test]
    fn a_constant_signal_is_one_bin() {
        let mut re = vec![1.0f64; 8];
        let mut im = vec![0.0f64; 8];
        assert!(fft(&mut re, &mut im));
        assert!((re[0] - 8.0).abs() < 1e-12);
        assert!(re[1..].iter().all(|v| v.abs() < 1e-12));
        assert!(im.iter().all(|v| v.abs() < 1e-12));
    }

    #[test]
    fn one_frequency_lands_in_its_bin_and_its_conjugate() {
        let n = 8usize;
        let k = 2usize;
        let signal: Vec<f64> = (0..n)
            .map(|t| (2.0 * PI * k as f64 * t as f64 / n as f64).cos())
            .collect();
        let mut re = signal.clone();
        let mut im = vec![0.0f64; n];
        assert!(fft(&mut re, &mut im));
        // Energy at k and n-k, nothing elsewhere.
        assert!((re[k] - n as f64 / 2.0).abs() < 1e-9);
        assert!((re[n - k] - n as f64 / 2.0).abs() < 1e-9);
        for index in 1..n {
            if index != k && index != n - k {
                assert!(re[index].abs() < 1e-9, "bin {index} should be empty");
            }
        }
    }

    #[test]
    fn a_uniform_gain_is_the_identity_mixing() {
        let signal = [1.0, 2.0, 3.0, 4.0, 2.0, 0.0, -1.0, 0.5];
        let mut mixed = signal;
        let filter = HarmonicFilter::uniform(8, 1.0);
        assert!(filter.mix(&mut mixed));
        for (a, b) in signal.iter().zip(mixed.iter()) {
            assert!((a - b).abs() < 1e-9);
        }
    }

    #[test]
    fn a_dc_only_band_replaces_the_sequence_with_its_mean() {
        let signal = [1.0, 3.0, 5.0, 7.0];
        let mut mixed = signal;
        // Keep the DC bin at 1 and zero every other frequency.
        let filter = HarmonicFilter::real_from_band(4, &[1.0, 0.0, 0.0]);
        assert!(filter.mix(&mut mixed));
        let mean = 4.0;
        for value in mixed {
            assert!((value - mean).abs() < 1e-9, "{value} should be the mean");
        }
    }

    #[test]
    fn a_non_power_of_two_length_is_refused() {
        let mut re = vec![1.0f64; 6];
        let mut im = vec![0.0f64; 6];
        assert!(!fft(&mut re, &mut im));
        let mut signal = vec![0.0f64; 6];
        assert!(!HarmonicFilter::uniform(6, 1.0).mix(&mut signal));
    }
}
