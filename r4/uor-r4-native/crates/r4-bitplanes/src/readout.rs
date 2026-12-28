//! Borrowed integer CSR readout. The caller loads the versioned image.
//! See the workspace README for the pinned R4 implementation.
use super::{Activation, Error, TernaryRow};
use core::cmp::Reverse;

pub const CELLS: usize = 256;

#[derive(Debug, PartialEq, Eq)]
pub enum Invalid {
    Version,
    Shape,
    Partition,
    Selection,
    Arithmetic(Error),
}

/// Flat, row-major planes with one scale and one bias per row.
pub struct Rows<'a> {
    pos: &'a [u64],
    neg: &'a [u64],
    scales: &'a [i16],
    biases: &'a [i16],
    cols: usize,
}

impl<'a> Rows<'a> {
    pub fn new(
        cols: usize,
        pos: &'a [u64],
        neg: &'a [u64],
        scales: &'a [i16],
        biases: &'a [i16],
    ) -> Result<Self, Invalid> {
        if cols == 0
            || !cols.is_multiple_of(64)
            || cols > super::MAX_COLUMNS
            || scales.is_empty()
            || scales.len() > u32::MAX as usize
            || biases.len() != scales.len()
            || scales.len().checked_mul(cols / 64) != Some(pos.len())
            || pos.len() != neg.len()
        {
            return Err(Invalid::Shape);
        }
        if pos.iter().zip(neg).any(|(p, n)| p & n != 0) {
            return Err(Invalid::Arithmetic(Error::OverlappingSigns));
        }
        Ok(Self {
            pos,
            neg,
            scales,
            biases,
            cols,
        })
    }

    fn score(&self, index: usize, act: &Activation<'_, 3>) -> Result<i32, Invalid> {
        let stride = self.cols / 64;
        let range = index * stride..(index + 1) * stride;
        let row = TernaryRow {
            cols: self.cols,
            pos: &self.pos[range.clone()],
            neg: &self.neg[range],
        };
        let raw = row.dot_int4(act).map_err(Invalid::Arithmetic)?;
        let value = (i64::from(raw) * i64::from(self.scales[index])) >> 8;
        i32::try_from(value)
            .ok()
            .and_then(|v| v.checked_add(i32::from(self.biases[index])))
            .ok_or(Invalid::Arithmetic(Error::ScaledResultOutOfRange))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Winner {
    pub token: u32,
    pub score: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Decision {
    /// Winner before optional recalled-token scoring.
    pub before_recall: Winner,
    pub winner: Winner,
    /// True only when every selected cell was empty.
    pub full_scan: bool,
}

fn recall_candidate(score: i32, id: u32) -> (Reverse<i32>, u32) {
    (Reverse(score.saturating_add(2048)), id)
}

pub struct Readout<'a> {
    cells: Rows<'a>,
    vocab: Rows<'a>,
    offsets: &'a [u32; CELLS + 1],
    ids: &'a [u32],
    k: usize,
}

impl<'a> Readout<'a> {
    /// Check the entire permutation once at load time. Scratch is one byte per token.
    pub fn new(
        version: u32,
        cells: Rows<'a>,
        vocab: Rows<'a>,
        offsets: &'a [u32; CELLS + 1],
        ids: &'a [u32],
        k: usize,
        scratch: &mut [u8],
    ) -> Result<Self, Invalid> {
        if version != 1 {
            return Err(Invalid::Version);
        }
        if !(1..=16).contains(&k) {
            return Err(Invalid::Selection);
        }
        if cells.scales.len() != CELLS
            || cells.cols != vocab.cols
            || ids.len() != vocab.scales.len()
            || scratch.len() != ids.len()
        {
            return Err(Invalid::Shape);
        }
        if offsets[0] != 0
            || offsets[CELLS] as usize != ids.len()
            || offsets.windows(2).any(|w| w[0] > w[1])
        {
            return Err(Invalid::Partition);
        }
        scratch.fill(0);
        for &id in ids {
            let mark = scratch.get_mut(id as usize).ok_or(Invalid::Partition)?;
            if *mark != 0 {
                return Err(Invalid::Partition);
            }
            *mark = 1;
        }
        Ok(Self {
            cells,
            vocab,
            offsets,
            ids,
            k,
        })
    }

    /// Lower indices break ties at both levels. Ignore out-of-range recall IDs.
    pub fn select(
        &self,
        act: &Activation<'_, 3>,
        recalled: Option<u32>,
    ) -> Result<Decision, Invalid> {
        let mut ranks = [(Reverse(0i32), 0usize); CELLS];
        for (c, rank) in ranks.iter_mut().enumerate() {
            *rank = (Reverse(self.cells.score(c, act)?), c);
        }
        ranks.select_nth_unstable(self.k - 1);
        let selected = ranks[..self.k]
            .iter()
            .flat_map(|&(_, c)| &self.ids[self.offsets[c] as usize..self.offsets[c + 1] as usize]);
        let mut best = (Reverse(i32::MIN), u32::MAX);
        for &id in selected {
            best = best.min((Reverse(self.vocab.score(id as usize, act)?), id));
        }
        let full_scan = best.1 == u32::MAX;
        if full_scan {
            for id in 0..self.ids.len() {
                best = best.min((Reverse(self.vocab.score(id, act)?), id as u32));
            }
        }
        let before_recall = Winner {
            token: best.1,
            score: (best.0).0,
        };
        if let Some(id) = recalled.filter(|&id| (id as usize) < self.ids.len()) {
            best = best.min(recall_candidate(self.vocab.score(id as usize, act)?, id));
        }
        Ok(Decision {
            before_recall,
            winner: Winner {
                token: best.1,
                score: (best.0).0,
            },
            full_scan,
        })
    }
}

#[cfg(test)]
#[path = "readout_tests.rs"]
mod tests;
