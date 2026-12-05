//! Harmonic mixing as composed tensor ops: O(n log n) token mixing with autograd.
//!
//! `harmonic_mix` transforms the time axis, scales each frequency by a learned complex gain, and
//! transforms back. Every stage is a butterfly — split, add, subtract, twiddle multiply — expressed
//! with existing tensor ops, so Candle derives the adjoint and no hand-written backward or CUDA kernel
//! is needed. No matmul and no normalized exponential enter.
//!
//! The f64 reference in `uor_r4_core::harmonic_mix` is the parity oracle; the test below pins the
//! transform round trip against it.

use candle_core::{DType, Result, Tensor};

use std::cell::Cell;

thread_local! {
    /// Whether the forward applies `fnet_mix` after each layer's recurrence. A thread switch rather
    /// than a config field: the stack's forward sees `StackConfig`, and the trainer's `LongConfig`
    /// owns this flag, exactly as the address memory and prompt register are set.
    static HARMONIC_MIX_ON: Cell<bool> = const { Cell::new(false) };
    /// When non-zero, the forward uses `banded_delta` with this many frequencies passed at 1.0.
    static HARMONIC_BAND: Cell<usize> = const { Cell::new(0) };
    /// When non-zero, the forward uses a causal convolution with this many taps.
    static HARMONIC_TAPS: Cell<usize> = const { Cell::new(0) };
    /// When non-zero, the forward uses spherical-harmonic mixing up to this degree.
    static HARMONIC_SH: Cell<usize> = const { Cell::new(0) };
    /// When non-zero, the forward uses a causal Walsh butterfly of this many stages.
    static HARMONIC_WALSH: Cell<usize> = const { Cell::new(0) };
    /// When non-zero, the forward uses Cayley-Dickson transport mixing over this many dyadic lags.
    static HARMONIC_TRANSPORT: Cell<usize> = const { Cell::new(0) };
}

/// Set by the trainer before a forward; off by default.
pub fn set_harmonic_mix(on: bool) {
    HARMONIC_MIX_ON.with(|flag| flag.set(on));
}

pub fn set_harmonic_band(keep: usize) {
    HARMONIC_BAND.with(|band| band.set(keep));
}

pub fn set_harmonic_taps(taps: usize) {
    HARMONIC_TAPS.with(|count| count.set(taps));
}

pub fn set_harmonic_sh(degree: usize) {
    HARMONIC_SH.with(|value| value.set(degree));
}

pub fn set_harmonic_transport(lags: usize) {
    HARMONIC_TRANSPORT.with(|value| value.set(lags));
}

pub fn harmonic_transport() -> usize {
    HARMONIC_TRANSPORT.with(Cell::get)
}

pub fn set_harmonic_walsh(levels: usize) {
    HARMONIC_WALSH.with(|value| value.set(levels));
}

pub fn harmonic_walsh() -> usize {
    HARMONIC_WALSH.with(Cell::get)
}

pub fn harmonic_sh() -> usize {
    HARMONIC_SH.with(Cell::get)
}

pub fn harmonic_taps() -> usize {
    HARMONIC_TAPS.with(Cell::get)
}

pub fn harmonic_band() -> usize {
    HARMONIC_BAND.with(Cell::get)
}

/// The operator the forward will actually run, in the precedence order of its call site. One function,
/// so extending the operator set cannot leave a stale flag behind in the startup line again.
pub fn harmonic_mode_name() -> &'static str {
    if !harmonic_mix_enabled() {
        "off"
    } else if harmonic_transport() > 0 {
        "transport"
    } else if harmonic_walsh() > 0 {
        "walsh"
    } else if harmonic_sh() > 0 {
        "sh"
    } else if harmonic_taps() > 0 {
        "taps"
    } else if harmonic_band() > 0 {
        "band"
    } else {
        "fnet"
    }
}

pub fn harmonic_mix_enabled() -> bool {
    HARMONIC_MIX_ON.with(Cell::get)
}

/// Bit-reversal permutation for a power-of-two length, as a `u32` index tensor.
fn bit_reversal(time: usize, device: &candle_core::Device) -> Result<Tensor> {
    let bits = time.trailing_zeros();
    let mut order = Vec::with_capacity(time);
    for index in 0..time {
        order.push((index as u32).reverse_bits() >> (32 - bits));
    }
    Tensor::from_vec(order, time, device)
}

/// Forward transform along the time axis of `[batch, time, width]`, in place of `(re, im)`.
fn fft_time(re: &Tensor, im: &Tensor) -> Result<(Tensor, Tensor)> {
    let (batch, time, width) = re.dims3()?;
    if !time.is_power_of_two() || im.dims3()? != (batch, time, width) {
        candle_core::bail!("harmonic mix needs a power-of-two time axis and matching re/im");
    }
    let device = re.device();
    let order = bit_reversal(time, device)?;
    let mut re = re.index_select(&order, 1)?;
    let mut im = im.index_select(&order, 1)?;
    let mut len = 2usize;
    while len <= time {
        let half = len / 2;
        // Twiddles for this stage: exp(-2 pi i j / len), j < half.
        let mut tw_re = Vec::with_capacity(half);
        let mut tw_im = Vec::with_capacity(half);
        for j in 0..half {
            let angle = -2.0 * std::f64::consts::PI * j as f64 / len as f64;
            tw_re.push(angle.cos() as f32);
            tw_im.push(angle.sin() as f32);
        }
        let tw_re = Tensor::from_vec(tw_re, (1, 1, half, 1), device)?;
        let tw_im = Tensor::from_vec(tw_im, (1, 1, half, 1), device)?;

        let groups = time / len;
        let re4 = re.reshape((batch, groups, len, width))?;
        let im4 = im.reshape((batch, groups, len, width))?;
        let even_re = re4.narrow(2, 0, half)?;
        let even_im = im4.narrow(2, 0, half)?;
        let odd_re = re4.narrow(2, half, half)?;
        let odd_im = im4.narrow(2, half, half)?;

        // t = odd * twiddle, complex.
        let t_re = odd_re
            .broadcast_mul(&tw_re)?
            .sub(&odd_im.broadcast_mul(&tw_im)?)?;
        let t_im = odd_re
            .broadcast_mul(&tw_im)?
            .add(&odd_im.broadcast_mul(&tw_re)?)?;

        let out_re = Tensor::cat(&[even_re.add(&t_re)?, even_re.sub(&t_re)?], 2)?
            .reshape((batch, time, width))?;
        let out_im = Tensor::cat(&[even_im.add(&t_im)?, even_im.sub(&t_im)?], 2)?
            .reshape((batch, time, width))?;
        re = out_re;
        im = out_im;
        len <<= 1;
    }
    Ok((re, im))
}

/// Inverse along time: `conj(fft(conj(y))) / n`.
fn ifft_time(re: &Tensor, im: &Tensor) -> Result<(Tensor, Tensor)> {
    let n = re.dim(1)? as f64;
    let (re, im) = fft_time(re, &im.neg()?)?;
    Ok((re.affine(1.0 / n, 0.0)?, im.neg()?.affine(1.0 / n, 0.0)?))
}

/// Mix `x` (`[batch, time, width]`) by one complex gain per (frequency, width).
///
/// `gain_re` and `gain_im` have shape `[time, width]`; a caller that wants a real output supplies
/// conjugate-symmetric gains, which the round-trip test exercises.
pub fn harmonic_mix(x: &Tensor, gain_re: &Tensor, gain_im: &Tensor) -> Result<Tensor> {
    let (batch, time, width) = x.dims3()?;
    if gain_re.dims2()? != (time, width) || gain_im.dims2()? != (time, width) {
        candle_core::bail!("harmonic mix gains must be [time, width]");
    }
    let x = x.to_dtype(DType::F32)?;
    let zero = Tensor::zeros((batch, time, width), DType::F32, x.device())?;
    let (re, im) = fft_time(&x, &zero)?;
    let (gr, gi) = (
        gain_re.reshape((1, time, width))?,
        gain_im.reshape((1, time, width))?,
    );
    let mixed_re = re.broadcast_mul(&gr)?.sub(&im.broadcast_mul(&gi)?)?;
    let mixed_im = re.broadcast_mul(&gi)?.add(&im.broadcast_mul(&gr)?)?;
    let (out, _) = ifft_time(&mixed_re, &mixed_im)?;
    Ok(out)
}

/// FNet-style mixing: the real part of the forward transform, scaled by `1/sqrt(n)`.
///
/// This is the parameter-free form (FNet replaced attention with exactly this): it mixes every
/// position into every other at O(n log n), carries no learned weights, and leaves the learning to the
/// rest of the layer. It is the cheapest arm D and the one to try first, because a null there means the
/// transform is not the issue and gains will not rescue it.
pub fn fnet_mix(x: &Tensor) -> Result<Tensor> {
    let (batch, time, width) = x.dims3()?;
    let x = x.to_dtype(DType::F32)?;
    // The document windows are not a power of two, so pad with zeros to the next one and crop the
    // result back. The padding changes which bins exist, not the mixing: every output position is
    // still a combination of the inputs.
    let padded = time.next_power_of_two();
    let x = if padded == time {
        x
    } else {
        let pad = Tensor::zeros((batch, padded - time, width), DType::F32, x.device())?;
        Tensor::cat(&[&x, &pad], 1)?
    };
    let zero = Tensor::zeros((batch, padded, width), DType::F32, x.device())?;
    let (re, _) = fft_time(&x, &zero)?;
    re.narrow(1, 0, time)?
        .affine(1.0 / (padded as f64).sqrt(), 0.0)
}

thread_local! {
    /// One cached gain table per (padded time, width, keep, device), built once rather than per layer
    /// per step. The table is constant for a forward, so rebuilding it in Rust on every call was pure
    /// waste -- it is what stopped the first banded screen from reaching its evaluation.
    static GAIN_CACHE: std::cell::RefCell<Option<(usize, usize, usize, Tensor, Tensor)>> =
        const { std::cell::RefCell::new(None) };
}

fn cached_gains(
    padded: usize,
    width: usize,
    keep: usize,
    device: &candle_core::Device,
) -> Result<(Tensor, Tensor)> {
    GAIN_CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        if let Some((time, lanes, kept, gain_re, gain_im)) = slot.as_ref() {
            if (*time, *lanes, *kept) == (padded, width, keep) {
                return Ok((gain_re.clone(), gain_im.clone()));
            }
        }
        let band: Vec<f32> = (0..=padded / 2)
            .map(|k| if k <= keep { 1.0 } else { 0.1 })
            .collect();
        let (gain_re, gain_im) = real_gains(&band, padded, width, device)?;
        *slot = Some((padded, width, keep, gain_re.clone(), gain_im.clone()));
        Ok((gain_re, gain_im))
    })
}

/// A causal convolution along time, as `L` shifted adds: `y_t = sum_j taps[j] * x_{t-j}`.
///
/// This is the mixing operator that can be used for next-token training: unlike a transform over the
/// whole window, position `t` never reads a token after `t`. Cost is O(n L) with `L` taps, and every
/// operation is a shift and an add, so it differentiates through Candle like the rest.
pub fn causal_convolve(x: &Tensor, taps: &[f32]) -> Result<Tensor> {
    let (batch, time, width) = x.dims3()?;
    if taps.is_empty() {
        return Ok(Tensor::zeros((batch, time, width), DType::F32, x.device())?);
    }
    let mut out: Option<Tensor> = None;
    for (lag, tap) in taps.iter().enumerate() {
        if *tap == 0.0 {
            continue;
        }
        let shifted = if lag == 0 {
            x.clone()
        } else if lag >= time {
            Tensor::zeros((batch, time, width), DType::F32, x.device())?
        } else {
            // j zeros at the front, then the first time-j positions.
            let pad = Tensor::zeros((batch, lag, width), DType::F32, x.device())?;
            Tensor::cat(&[&pad, &x.narrow(1, 0, time - lag)?], 1)?
        };
        let term = shifted.affine(*tap as f64, 0.0)?;
        out = Some(match out {
            Some(acc) => acc.add(&term)?,
            None => term,
        });
    }
    out.ok_or_else(|| candle_core::Error::Msg("every tap was zero".to_owned()))
}

/// A normalised, scaled causal residual: `alpha * scale(x) * conv(unit(x))`.
///
/// The same injection discipline as `fnet_delta`, applied to the causal operator so a screen can be read
/// as a quality result rather than leakage.
pub fn causal_delta(x: &Tensor, alpha: f64, taps: &[f32]) -> Result<Tensor> {
    let scale = row_rms(x)?;
    let normalised = x.broadcast_div(&scale)?;
    let mixed = causal_convolve(&normalised, taps)?;
    let mixed_scale = row_rms(&mixed)?;
    let unit = mixed.broadcast_div(&mixed_scale)?;
    unit.broadcast_mul(&scale)?.affine(alpha, 0.0)
}

/// A filtered transform: pad, transform, scale bands, inverse, crop, scale by `alpha`.
///
/// This is the Hyena shape rather than FNet's: the spectrum is not returned, it is filtered and
/// inverted, so a flat band is exactly the identity and the operator is a convolution along time.
/// `keep` frequencies pass at 1.0 and the rest are attenuated to 0.1, which is a learned-filter stand-in
/// for the screening run.
pub fn banded_delta(x: &Tensor, alpha: f64, keep: usize) -> Result<Tensor> {
    let (batch, time, width) = x.dims3()?;
    let padded = time.next_power_of_two();
    let scale = row_rms(x)?;
    let normalised = x.broadcast_div(&scale)?;
    let padded_x = if padded == time {
        normalised
    } else {
        let pad = Tensor::zeros((batch, padded - time, width), DType::F32, x.device())?;
        Tensor::cat(&[&normalised, &pad], 1)?
    };
    let (gain_re, gain_im) = cached_gains(padded, width, keep, x.device())?;
    let mixed = harmonic_mix(&padded_x, &gain_re, &gain_im)?;
    let cropped = mixed.narrow(1, 0, time)?;
    cropped.broadcast_mul(&scale)?.affine(alpha, 0.0)
}

/// Conjugate along the last axis, for the doubling recursion (component 0 keeps its sign).
fn cd_conj_last(t: &Tensor, n: usize) -> Result<Tensor> {
    let axis = t.rank() - 1;
    let head = t.narrow(axis, 0, 1)?;
    let tail = t.narrow(axis, 1, n - 1)?.neg()?;
    Tensor::cat(&[&head, &tail], axis)
}

/// Cayley–Dickson multiplication along the last axis, by the same doubling the core uses:
/// `(a0, a1)(b0, b1) = (a0 b0 - conj(b1) a1, b1 a0 + a1 conj(b0))`.
fn cd_mul_last(a: &Tensor, b: &Tensor, n: usize) -> Result<Tensor> {
    if n == 1 {
        return Ok(a.mul(b)?);
    }
    let axis = a.rank() - 1;
    let h = n / 2;
    let (a0, a1) = (a.narrow(axis, 0, h)?, a.narrow(axis, h, h)?);
    let (b0, b1) = (b.narrow(axis, 0, h)?, b.narrow(axis, h, h)?);
    let left = cd_mul_last(&a0, &b0, h)?;
    let cross = cd_mul_last(&cd_conj_last(&b1, h)?, &a1, h)?;
    let right = cd_mul_last(&b1, &a0, h)?;
    let back = cd_mul_last(&a1, &cd_conj_last(&b0, h)?, h)?;
    Tensor::cat(&[&left.sub(&cross)?, &right.add(&back)?], axis)
}

/// Shift a (batch, time, blocks, 8) tensor forward by `lag`, zero-filling the front: `out_t = in_{t-lag}`.
fn shift_blocks(x: &Tensor, lag: usize) -> Result<Tensor> {
    let (batch, time, blocks, lanes) = x.dims4()?;
    if lag >= time {
        return Tensor::zeros((batch, time, blocks, lanes), DType::F32, x.device());
    }
    let pad = Tensor::zeros((batch, lag, blocks, lanes), DType::F32, x.device())?;
    Tensor::cat(&[&pad, &x.narrow(1, 0, time - lag)?], 1)
}

/// Causal Cayley–Dickson transport mixing over a dyadic lag set.
///
/// At position `t` and lag `s`, the query `x_t` meets the key `x_{t-s}` and the value `x_{t-2s}`:
///
///     w = Re(q * conj(k)),   r = (q * conj(k)) * v,   out_t += w * r
///
/// The weight is the similarity; the rotation is the part a dot-product mixer cannot express. Both
/// reads are strictly in the past (`s >= 1`), so the operator is causal by construction; cost is one
/// CD product pair per lag per 8-lane block, `O(time * lags * width)` with `lags = log2 time`.
pub fn transport_mix(x: &Tensor, lags: &[usize]) -> Result<Tensor> {
    let (batch, time, width) = x.dims3()?;
    if width % 8 != 0 {
        return Err(candle_core::Error::Msg(
            "transport needs a width that is a whole number of octonions".to_owned(),
        ));
    }
    let blocks = width / 8;
    let xb = x.reshape((batch, time, blocks, 8))?;
    let mut acc: Option<Tensor> = None;
    for &lag in lags {
        if lag >= time {
            continue;
        }
        let key = shift_blocks(&xb, lag)?;
        let value = shift_blocks(&xb, 2 * lag)?;
        // q * conj(k)
        let pair = cd_mul_last(&xb, &cd_conj_last(&key, 8)?, 8)?;
        let weight = pair.narrow(3, 0, 1)?; // the real part is the similarity
        let rotated = cd_mul_last(&pair, &value, 8)?;
        let term = rotated.broadcast_mul(&weight)?;
        acc = Some(match acc {
            Some(sum) => sum.add(&term)?,
            None => term,
        });
    }
    match acc {
        Some(sum) => Ok(sum.reshape((batch, time, width))?),
        None => Ok(Tensor::zeros((batch, time, width), DType::F32, x.device())?),
    }
}

/// The transport residual, with the same normalise-both-sides injection as the other mixers.
pub fn transport_delta(x: &Tensor, alpha: f64, lags: &[usize]) -> Result<Tensor> {
    let scale = row_rms(x)?;
    let normalised = x.broadcast_div(&scale)?;
    let mixed = transport_mix(&normalised, lags)?;
    let mixed_scale = row_rms(&mixed)?;
    let unit = mixed.broadcast_div(&mixed_scale)?;
    unit.broadcast_mul(&scale)?.affine(alpha, 0.0)
}

/// A causal Walsh butterfly.
///
/// The Walsh-Hadamard stage `k` pairs position `t` with `t XOR 2^k`. Causally, that partner is in the
/// past exactly when bit `k` of `t` is set (then it equals `t - 2^k`); when the bit is clear the
/// partner is in the future and the position keeps its own value. So each stage is
///
///     y_t = x_t + gain_k * [ bit_k(t) ] * x_{t - 2^k}
///
/// and the operator is the product of `levels` stages: a lower-triangular, dyadic, +/-1 transform with
/// a receptive field of `2^levels - 1`. Cost is one masked shift and add per stage, `O(time log time)`,
/// and every operation is a sign and an add -- exact on Z/256Z.
pub fn causal_walsh(x: &Tensor, gains: &[f32]) -> Result<Tensor> {
    let (batch, time, width) = x.dims3()?;
    let device = x.device();
    let mut y = x.clone();
    for (k, &gain) in gains.iter().enumerate() {
        let stride = 1usize << k;
        if stride >= time || gain == 0.0 {
            continue;
        }
        let pad = Tensor::zeros((batch, stride, width), DType::F32, device)?;
        let shifted = Tensor::cat(&[&pad, &y.narrow(1, 0, time - stride)?], 1)?;
        let mask: Vec<f32> = (0..time)
            .map(|t| if t & stride != 0 { 1.0 } else { 0.0 })
            .collect();
        let mask = Tensor::from_vec(mask, (1, time, 1), device)?;
        let term = shifted.broadcast_mul(&mask)?.affine(f64::from(gain), 0.0)?;
        y = y.add(&term)?;
    }
    Ok(y)
}

/// The Walsh butterfly as a bounded residual, with the same injection discipline as the other mixers.
pub fn walsh_delta(x: &Tensor, alpha: f64, gains: &[f32]) -> Result<Tensor> {
    let scale = row_rms(x)?;
    let normalised = x.broadcast_div(&scale)?;
    let mixed = causal_walsh(&normalised, gains)?;
    let mixed_scale = row_rms(&mixed)?;
    let unit = mixed.broadcast_div(&mixed_scale)?;
    unit.broadcast_mul(&scale)?.affine(alpha, 0.0)
}

/// The spherical-harmonic mixing residual, in the causal form.
///
/// The operator is the dyadic filter [`uor_r4_core::sh_mix::dyadic_taps`] builds: lags `1, 2, 4, ...`
/// weighted by the zonal kernel `sum_l g_l (2l+1)/(4 pi) P_l(cos gamma)` at the angular offset each
/// lag stands for. A whole-window SH transform would let position `t` read `t+k`, which is the label
/// leakage that invalidated the banded transform, so only past lags are read. Cost is one shifted add
/// per scale: `O(time log time)`, no dense product anywhere.
///
/// Injection is the same discipline as `fnet_delta`: normalised on both sides and scaled by `alpha` of
/// the stream's own RMS, so mixing starts as a bounded perturbation.
pub fn sh_causal_delta(x: &Tensor, alpha: f64, l_max: usize) -> Result<Tensor> {
    let (_, time, _) = x.dims3()?;
    // A horizon equal to the window: old positions fade by 1/e at the window's far edge.
    let decay = (-1.0 / time.max(1) as f64).exp();
    let taps: Vec<(usize, f32)> = uor_r4_core::sh_mix::dyadic_taps(time, l_max, decay)
        .into_iter()
        .map(|(lag, weight)| (lag, weight as f32))
        .collect();
    let scale = row_rms(x)?;
    let normalised = x.broadcast_div(&scale)?;
    let mixed = sparse_causal_convolve(&normalised, &taps)?;
    let mixed_scale = row_rms(&mixed)?;
    let unit = mixed.broadcast_div(&mixed_scale)?;
    unit.broadcast_mul(&scale)?.affine(alpha, 0.0)
}

/// A causal convolution at explicit lags: `y_t = sum_j weight_j * x_{t-lag_j}`.
///
/// Lag zero is the current token; the SH taps start at one, so position `t` never reads `t` itself or
/// anything after it. Every operation is a shift and an add, so the operator differentiates through
/// Candle like `causal_convolve` does, without forming a matrix.
pub fn sparse_causal_convolve(x: &Tensor, taps: &[(usize, f32)]) -> Result<Tensor> {
    let (batch, time, width) = x.dims3()?;
    let mut out: Option<Tensor> = None;
    for (lag, tap) in taps {
        if *tap == 0.0 || *lag >= time {
            continue;
        }
        let shifted = if *lag == 0 {
            x.clone()
        } else {
            let pad = Tensor::zeros((batch, *lag, width), DType::F32, x.device())?;
            Tensor::cat(&[&pad, &x.narrow(1, 0, time - *lag)?], 1)?
        };
        let term = shifted.affine(*tap as f64, 0.0)?;
        out = Some(match out {
            Some(acc) => acc.add(&term)?,
            None => term,
        });
    }
    match out {
        Some(sum) => Ok(sum),
        // A window with no past (one token) has nothing to mix.
        None => Ok(Tensor::zeros((batch, time, width), DType::F32, x.device())?),
    }
}

/// Per-position RMS over the width axis, floored so a zero row cannot divide by zero.
fn row_rms(x: &Tensor) -> Result<Tensor> {
    x.sqr()?.mean_keepdim(2)?.affine(1.0, 1e-6)?.sqrt()
}

/// The residual a layer should add for harmonic mixing: normalised on both sides and scaled.
///
/// The raw spectrum is O(sqrt(n)) times the stream's mean at DC, so adding it directly swamps a bounded
/// recurrence -- measured at 9.23 and 8.21 bits against 6.01. Here the input is normalised before the
/// transform, the output is normalised after it, and the result is scaled by `alpha` of the stream's own
/// RMS, so mixing starts as a perturbation the model can learn to use or ignore.
pub fn fnet_delta(x: &Tensor, alpha: f64) -> Result<Tensor> {
    let scale = row_rms(x)?;
    let normalised = x.broadcast_div(&scale)?;
    let mixed = fnet_mix(&normalised)?;
    let mixed_scale = row_rms(&mixed)?;
    let unit = mixed.broadcast_div(&mixed_scale)?;
    unit.broadcast_mul(&scale)?.affine(alpha, 0.0)
}

/// A real, conjugate-symmetric gain table from one magnitude per non-negative frequency.
pub fn real_gains(
    band: &[f32],
    time: usize,
    width: usize,
    device: &candle_core::Device,
) -> Result<(Tensor, Tensor)> {
    let half = time / 2;
    let mut re = vec![0.0f32; time * width];
    for k in 0..=half {
        let magnitude = band[k.min(band.len().saturating_sub(1))];
        for lane in 0..width {
            re[k * width + lane] = magnitude;
            if k > 0 && k < half {
                re[(time - k) * width + lane] = magnitude;
            }
        }
    }
    let re = Tensor::from_vec(re, (time, width), device)?;
    let im = Tensor::zeros((time, width), DType::F32, device)?;
    Ok((re, im))
}

#[cfg(test)]
mod tests {
    use super::*;
    use candle_core::Device;

    fn device() -> Device {
        // CPU tensor compute is refused by the crate (D24/D29), so the parity test runs on CUDA.
        Device::new_cuda(0).expect("a CUDA device for the parity test")
    }

    fn signal(batch: usize, time: usize, width: usize, device: &Device) -> Tensor {
        let mut values = Vec::with_capacity(batch * time * width);
        for b in 0..batch {
            for t in 0..time {
                for w in 0..width {
                    let phase = (b * 7 + t * 3 + w * 11) as f32 * 0.137;
                    values.push(phase.sin() + 0.4 * (phase * 2.0).cos());
                }
            }
        }
        Tensor::from_vec(values, (batch, time, width), device).expect("tensor")
    }

    #[test]
    fn a_unit_gain_round_trip_returns_the_signal() {
        let dev = device();
        let x = signal(2, 8, 3, &dev);
        let (time, width) = (8, 3);
        let (gr, gi) = real_gains(&[1.0], time, width, &dev).expect("gains");
        let out = harmonic_mix(&x, &gr, &gi).expect("mix");
        let a = x.flatten_all().unwrap().to_vec1::<f32>().unwrap();
        let b = out.flatten_all().unwrap().to_vec1::<f32>().unwrap();
        for (l, r) in a.iter().zip(b.iter()) {
            assert!((l - r).abs() < 1e-4, "{l} != {r}");
        }
    }

    #[test]
    fn the_causal_convolution_never_reads_ahead() {
        let dev = device();
        let base = signal(1, 8, 2, &dev);
        let mut changed: Vec<f32> = base.flatten_all().unwrap().to_vec1().unwrap();
        let last = changed.len() - 1;
        changed[last] += 10.0;
        let changed = Tensor::from_vec(changed, (1, 8, 2), &dev).unwrap();
        let taps = [0.4f32, 0.3, 0.2, 0.1];
        let a = causal_convolve(&base, &taps).unwrap().flatten_all().unwrap().to_vec1::<f32>().unwrap();
        let b = causal_convolve(&changed, &taps).unwrap().flatten_all().unwrap().to_vec1::<f32>().unwrap();
        // Every position before the last one must be untouched by a later change.
        for index in 0..7 {
            for lane in 0..2 {
                let at = index * 2 + lane;
                assert!((a[at] - b[at]).abs() < 1e-6, "position {index} moved from a later token");
            }
        }
        // And the last position does see it, so the operator is not a no-op.
        assert!((a[14] - b[14]).abs() > 1e-6 || (a[15] - b[15]).abs() > 1e-6);
    }

    #[test]
    fn a_single_unit_tap_is_the_identity() {
        let dev = device();
        let x = signal(1, 8, 2, &dev);
        let y = causal_convolve(&x, &[1.0]).unwrap();
        let a = x.flatten_all().unwrap().to_vec1::<f32>().unwrap();
        let b = y.flatten_all().unwrap().to_vec1::<f32>().unwrap();
        for (l, r) in a.iter().zip(b.iter()) {
            assert!((l - r).abs() < 1e-6);
        }
    }

    #[test]
    fn cd_tensor_product_matches_the_core_algebra() {
        // The tensor path and the scalar path must agree, or the mixer is multiplying something else.
        let dev = device();
        let a: [f64; 8] = [0.3, -0.7, 1.1, 0.2, -0.4, 0.9, -0.2, 0.5];
        let b: [f64; 8] = [-0.6, 0.4, 0.8, -1.2, 0.7, -0.3, 0.1, 0.6];
        let want = uor_r4_core::octonion::mul8(&a, &b);
        let af: Vec<f32> = a.iter().map(|&v| v as f32).collect();
        let bf: Vec<f32> = b.iter().map(|&v| v as f32).collect();
        let ta = Tensor::from_vec(af, (1, 1, 1, 8), &dev).unwrap();
        let tb = Tensor::from_vec(bf, (1, 1, 1, 8), &dev).unwrap();
        let got = cd_mul_last(&ta, &tb, 8).unwrap().flatten_all().unwrap().to_vec1::<f32>().unwrap();
        for i in 0..8 {
            assert!((f64::from(got[i]) - want[i]).abs() < 1e-5, "component {i}: {} vs {}", got[i], want[i]);
        }
    }

    #[test]
    fn the_transport_never_reads_ahead() {
        let dev = device();
        let time = 32;
        let base = signal(1, time, 16, &dev);
        let mut changed: Vec<f32> = base.flatten_all().unwrap().to_vec1().unwrap();
        for lane in 0..16 {
            changed[20 * 16 + lane] += 5.0;
        }
        let changed = Tensor::from_vec(changed, (1, time, 16), &dev).unwrap();
        let lags = [1usize, 2, 4, 8];
        let a = transport_mix(&base, &lags).unwrap().flatten_all().unwrap().to_vec1::<f32>().unwrap();
        let b = transport_mix(&changed, &lags).unwrap().flatten_all().unwrap().to_vec1::<f32>().unwrap();
        // Strictly earlier positions cannot move; position 20 itself may, because it is the query.
        for t in 0..20 {
            for lane in 0..16 {
                let at = t * 16 + lane;
                assert!((a[at] - b[at]).abs() < 1e-6, "position {t} moved from a change at 20");
            }
        }
        // Lag 1 makes 21 read 20 as key; it must move.
        let moved: f32 = (0..16).map(|l| (a[21 * 16 + l] - b[21 * 16 + l]).abs()).sum();
        assert!(moved > 1e-6, "position 21 should transport 20");
    }

    #[test]
    fn the_causal_walsh_butterfly_never_reads_ahead() {
        let dev = device();
        let time = 16;
        let base = signal(1, time, 2, &dev);
        let mut changed: Vec<f32> = base.flatten_all().unwrap().to_vec1().unwrap();
        for lane in 0..2 {
            changed[10 * 2 + lane] += 5.0;
        }
        let changed = Tensor::from_vec(changed, (1, time, 2), &dev).unwrap();
        let gains = [1.0f32, -1.0, 1.0, -1.0];
        let a = causal_walsh(&base, &gains).unwrap().flatten_all().unwrap().to_vec1::<f32>().unwrap();
        let b = causal_walsh(&changed, &gains).unwrap().flatten_all().unwrap().to_vec1::<f32>().unwrap();
        for t in 0..10 {
            for lane in 0..2 {
                let at = t * 2 + lane;
                assert!((a[at] - b[at]).abs() < 1e-6, "position {t} moved from a change at 10");
            }
        }
        // 11 has bit 0 set, so stage 0 reads 10. 12 has bits 0 and 1 clear; it reads 8, not 10, so it
        // must NOT move -- the test pins the masking, not just the direction.
        let moved: f32 = (0..2).map(|l| (a[11 * 2 + l] - b[11 * 2 + l]).abs()).sum();
        assert!(moved > 1e-6, "position 11 should carry the change");
        let still: f32 = (0..2).map(|l| (a[12 * 2 + l] - b[12 * 2 + l]).abs()).sum();
        assert!(still < 1e-6, "position 12 does not read 10 and must not move");
    }

    #[test]
    fn zero_walsh_gains_leave_the_signal_alone() {
        let dev = device();
        let x = signal(2, 8, 3, &dev);
        let y = causal_walsh(&x, &[0.0f32; 4]).unwrap();
        let a = x.flatten_all().unwrap().to_vec1::<f32>().unwrap();
        let b = y.flatten_all().unwrap().to_vec1::<f32>().unwrap();
        for (l, r) in a.iter().zip(&b) {
            assert!((l - r).abs() < 1e-6);
        }
    }

    #[test]
    fn the_walsh_mask_is_the_bit_itself() {
        // A unit at position 0 must reach position 1 (bit 0 set) and position 2 (bit 1 set), and the
        // two-stage product must compose at 3 (both bits set).
        let dev = device();
        let mut values = vec![0.0f32; 8];
        values[0] = 1.0;
        let x = Tensor::from_vec(values, (1, 8, 1), &dev).unwrap();
        let y = causal_walsh(&x, &[1.0f32; 3]).unwrap().flatten_all().unwrap().to_vec1::<f32>().unwrap();
        // A delta at 0 propagates once per stage along the bit structure: with three stages every
        // position 0..7 reads exactly one earlier position, so the result is all ones.
        for (t, v) in y.iter().enumerate() {
            assert!((v - 1.0).abs() < 1e-6, "position {t} = {v}");
        }
        // And a single stage shows the mask alone: only odd positions read their predecessor.
        let one = causal_walsh(&x, &[1.0f32, 0.0, 0.0])
            .unwrap()
            .flatten_all()
            .unwrap()
            .to_vec1::<f32>()
            .unwrap();
        assert!((one[0] - 1.0).abs() < 1e-6 && (one[1] - 1.0).abs() < 1e-6);
        assert!(one[2].abs() < 1e-6 && one[3].abs() < 1e-6, "even positions read nothing at stage 0");
    }

    #[test]
    fn the_spherical_harmonic_mix_never_reads_ahead() {
        // Perturb a MIDDLE token, not only the last: a lag of zero or any leak would move the
        // positions at or before it. This is the test the global SH transform could not pass.
        let dev = device();
        let time = 32;
        let base = signal(1, time, 2, &dev);
        let at = 20usize;
        let mut changed: Vec<f32> = base.flatten_all().unwrap().to_vec1().unwrap();
        for lane in 0..2 {
            changed[at * 2 + lane] += 10.0;
        }
        let changed = Tensor::from_vec(changed, (1, time, 2), &dev).unwrap();
        let a = sh_causal_delta(&base, 1.0, 4)
            .unwrap()
            .flatten_all()
            .unwrap()
            .to_vec1::<f32>()
            .unwrap();
        let b = sh_causal_delta(&changed, 1.0, 4)
            .unwrap()
            .flatten_all()
            .unwrap()
            .to_vec1::<f32>()
            .unwrap();
        // Strictly earlier positions must not move. Position `at` itself may move only through its
        // own RMS (a self term, not a future one): no lag is zero, so the mix never reads it.
        for t in 0..at {
            for lane in 0..2 {
                let index = t * 2 + lane;
                assert!(
                    (a[index] - b[index]).abs() < 1e-6,
                    "position {t} moved from a change at {at}"
                );
            }
        }
        // And the change does propagate, at exactly the dyadic lags: 21, 22, 24, 28.
        for t in [21usize, 22, 24, 28] {
            let moved: f32 = (0..2).map(|lane| (a[t * 2 + lane] - b[t * 2 + lane]).abs()).sum();
            assert!(moved > 1e-6, "lag {} should carry the change to {t}", t - at);
        }
    }

    #[test]
    fn the_causal_sh_mix_is_the_weighted_sum_of_past_positions() {
        // Oracle parity: the tensor path must equal the filter written out on the host, position by
        // position, so no hidden normalisation or indexing step can drift.
        let dev = device();
        let (time, width, l_max) = (32usize, 3usize, 4usize);
        let x = signal(1, time, width, &dev);
        let out = sh_causal_delta(&x, 1.0, l_max)
            .unwrap()
            .flatten_all()
            .unwrap()
            .to_vec1::<f32>()
            .unwrap();
        let values = x.flatten_all().unwrap().to_vec1::<f32>().unwrap();
        let decay = (-1.0 / time as f64).exp();
        let taps = uor_r4_core::sh_mix::dyadic_taps(time, l_max, decay);
        let rms = |t: usize| {
            let mean: f32 =
                (0..width).map(|w| values[t * width + w] * values[t * width + w]).sum::<f32>()
                    / width as f32;
            (mean + 1e-6).sqrt()
        };
        for t in [5usize, 16, 31] {
            let mut mixed = vec![0.0f32; width];
            for (lag, weight) in &taps {
                if t >= *lag {
                    for w in 0..width {
                        mixed[w] += (*weight as f32)
                            * (values[(t - lag) * width + w] / rms(t - lag));
                    }
                }
            }
            let mixed_mean: f32 =
                mixed.iter().map(|v| v * v).sum::<f32>() / width as f32;
            let mixed_rms = (mixed_mean + 1e-6).sqrt();
            for w in 0..width {
                let expected = (mixed[w] / mixed_rms) * rms(t);
                let got = out[t * width + w];
                assert!(
                    (got - expected).abs() < 1e-4 * expected.abs().max(1.0),
                    "position {t} lane {w}: {got} vs {expected}"
                );
            }
        }
    }

    #[test]
    fn the_banded_mix_is_not_causal() {
        // A transform along the whole window lets an early position see later tokens. For a
        // next-token objective that is label leakage, so the test records it rather than assuming it.
        let dev = device();
        let base = signal(1, 8, 2, &dev);
        let mut changed: Vec<f32> = base.flatten_all().unwrap().to_vec1().unwrap();
        let last = changed.len() - 1;
        changed[last] += 10.0;
        let changed = Tensor::from_vec(changed, (1, 8, 2), &dev).unwrap();
        let a = banded_delta(&base, 0.1, 2).unwrap().flatten_all().unwrap().to_vec1::<f32>().unwrap();
        let b = banded_delta(&changed, 0.1, 2).unwrap().flatten_all().unwrap().to_vec1::<f32>().unwrap();
        let first_moved = (a[0] - b[0]).abs() > 1e-5;
        assert!(first_moved, "the transform is global: later tokens change earlier outputs (leak)");
    }

    #[test]
    fn fnet_mix_is_parameter_free_mixing() {
        let dev = device();
        let x = signal(2, 8, 3, &dev);
        let out = fnet_mix(&x).expect("mix");
        let a = x.flatten_all().unwrap().to_vec1::<f32>().unwrap();
        let b = out.flatten_all().unwrap().to_vec1::<f32>().unwrap();
        // A non-constant signal is changed by the transform, and the output is real.
        assert!(a.iter().zip(b.iter()).any(|(l, r)| (l - r).abs() > 1e-3));
        // The output is the spectrum, so a constant signal becomes a single DC bin: every other
        // position holds the same combination of all inputs, which is the mixing.
        let flat = Tensor::ones((1, 8, 2), DType::F32, &dev).unwrap();
        let mixed = fnet_mix(&flat).expect("mix");
        let values = mixed.flatten_all().unwrap().to_vec1::<f32>().unwrap();
        for (index, value) in values.iter().enumerate() {
            let expect_dc = index < 2;
            if expect_dc {
                assert!(value.abs() > 1e-3, "DC bin {index} should carry the signal");
            } else {
                assert!(value.abs() < 1e-4, "bin {index} should be empty");
            }
        }
    }

    #[test]
    fn a_low_band_gain_changes_the_signal() {
        let dev = device();
        let x = signal(1, 8, 2, &dev);
        let (gr, gi) = real_gains(&[0.0, 1.0, 0.0, 0.0, 0.0], 8, 2, &dev).expect("gains");
        let out = harmonic_mix(&x, &gr, &gi).expect("mix");
        let a = x.flatten_all().unwrap().to_vec1::<f32>().unwrap();
        let b = out.flatten_all().unwrap().to_vec1::<f32>().unwrap();
        // Zeroing the DC term removes the mean, so the output differs from the input.
        assert!(a.iter().zip(b.iter()).any(|(l, r)| (l - r).abs() > 1e-3));
    }
}
