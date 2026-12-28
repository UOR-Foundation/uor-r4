//! Packed integer arithmetic adapted from Casey-allard/R4. See the workspace
//! README for source revisions, supported inputs and projection units.
#![no_std]
#![forbid(unsafe_code)]

pub mod readout;

/// At most seven signed units per column contribute to a raw dot product.
pub const MAX_COLUMNS: usize = i32::MAX as usize / 7;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidWidth,
    WrongWordCount,
    OverlappingSigns,
    NonzeroPadding,
    WidthMismatch,
    ScaledResultOutOfRange,
}

fn words(cols: usize) -> Result<usize, Error> {
    if !(1..=MAX_COLUMNS).contains(&cols) {
        return Err(Error::InvalidWidth);
    }
    Ok(cols.div_ceil(64))
}

/// One borrowed row. Each bit belongs to at most one of the two sign masks.
#[derive(Clone, Copy, Debug)]
pub struct TernaryRow<'a> {
    cols: usize,
    pos: &'a [u64],
    neg: &'a [u64],
}

impl<'a> TernaryRow<'a> {
    /// Column zero is the low bit of the first word. Unused high bits must be zero.
    pub fn new(cols: usize, pos: &'a [u64], neg: &'a [u64]) -> Result<Self, Error> {
        let n = words(cols)?;
        if pos.len() != n || neg.len() != n {
            return Err(Error::WrongWordCount);
        }
        if pos.iter().zip(neg).any(|(&p, &m)| p & m != 0) {
            return Err(Error::OverlappingSigns);
        }
        let tail = cols % 64;
        if tail != 0 && (pos[n - 1] | neg[n - 1]) >> tail != 0 {
            return Err(Error::NonzeroPadding);
        }
        Ok(Self { cols, pos, neg })
    }

    fn dot<const N: usize>(&self, act: &Activation<'_, N>) -> Result<i32, Error> {
        if self.cols != act.cols {
            return Err(Error::WidthMismatch);
        }
        let n = self.pos.len();
        let mut raw = 0;
        for plane in 0..N {
            let mut count = 0;
            for (w, (&wp, &wn)) in self.pos.iter().zip(self.neg).enumerate() {
                let ap = act.pos[plane * n + w];
                let an = act.neg[plane * n + w];
                let agree = (wp & ap).count_ones() + (wn & an).count_ones();
                let differ = (wp & an).count_ones() + (wn & ap).count_ones();
                count += agree as i32 - differ as i32;
            }
            raw += count << plane;
        }
        Ok(raw)
    }

    /// P5 raw signed dot product. The caller owns any scale, bias and clipping.
    pub fn dot_int4(&self, act: &Activation<'_, 3>) -> Result<i32, Error> {
        self.dot(act)
    }

    /// Original sign-only projection, including its arithmetic right shift.
    pub fn project_sign(&self, act: &Activation<'_, 1>, row_scale_q15: i16) -> Result<i32, Error> {
        scale_sign(self.dot(act)?, row_scale_q15)
    }
}

fn scale_sign(raw: i32, scale: i16) -> Result<i32, Error> {
    let scaled = (i64::from(raw) * i64::from(scale)) >> 8;
    i32::try_from(scaled).map_err(|_| Error::ScaledResultOutOfRange)
}

/// Encoded, immutable view of caller-provided storage, ordered by magnitude plane.
#[derive(Debug)]
pub struct Activation<'a, const N: usize> {
    cols: usize,
    pos: &'a [u64],
    neg: &'a [u64],
}

impl<'a, const N: usize> Activation<'a, N> {
    /// Positive and negative words. Plane p starts at p * ceil(cols / 64).
    pub fn planes(&self) -> (&'a [u64], &'a [u64]) {
        (self.pos, self.neg)
    }
}

fn pack<'a, const N: usize>(
    x: &[i32],
    pos: &'a mut [u64],
    neg: &'a mut [u64],
    magnitude: impl Fn(u32) -> u64,
) -> Result<Activation<'a, N>, Error> {
    let n = words(x.len())?;
    if pos.len() != N * n || neg.len() != N * n {
        return Err(Error::WrongWordCount);
    }
    pos.fill(0);
    neg.fill(0);
    for (i, &v) in x.iter().enumerate() {
        let mag = magnitude(v.unsigned_abs());
        let dst = if v < 0 { &mut *neg } else { &mut *pos };
        for p in 0..N {
            dst[p * n + i / 64] |= ((mag >> p) & 1) << (i % 64);
        }
    }
    Ok(Activation {
        cols: x.len(),
        pos,
        neg,
    })
}

/// Quantize signed Q8 inputs to three magnitude planes with weights 1, 2 and 4.
/// Each output slice must contain exactly 3 * ceil(x.len() / 64) words.
pub fn encode_int4<'a>(
    x: &[i32],
    pos: &'a mut [u64],
    neg: &'a mut [u64],
) -> Result<Activation<'a, 3>, Error> {
    pack(x, pos, neg, |a| ((u64::from(a) * 3 + 128) >> 8).min(7))
}

/// Keep signs at or above half the mean absolute value, with minimum threshold 1.
/// Each output slice must contain exactly ceil(x.len() / 64) words.
pub fn encode_sign<'a>(
    x: &[i32],
    pos: &'a mut [u64],
    neg: &'a mut [u64],
) -> Result<Activation<'a, 1>, Error> {
    words(x.len())?;
    let sum: u64 = x.iter().map(|v| u64::from(v.unsigned_abs())).sum();
    let threshold = ((sum / x.len() as u64) >> 1).max(1);
    pack(x, pos, neg, |a| u64::from(u64::from(a) >= threshold))
}

#[cfg(test)]
extern crate std;
#[cfg(test)]
mod tests;
