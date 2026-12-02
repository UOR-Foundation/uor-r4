//! Directed reads of bounded pairs of instruction windows.
use serde::{Deserialize, Serialize};

use super::{
    instruction::{feature_distance, Feature, INSTRUCTION_LIMIT},
    ABSENT,
};

pub const GAP: usize = 4;
pub const MAX_CANDIDATES: usize = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub enum Mode {
    Ordered,
    /// Canonicalizes each pair modulo exchange of its two endpoints.
    Permuted,
    /// Reverses the query endpoints only, for an orientation witness.
    Swapped,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct Pair {
    pub first: Feature,
    pub second: Feature,
}

impl Pair {
    fn swapped(self) -> Self {
        Self {
            first: self.second,
            second: self.first,
        }
    }

    fn canonical(self) -> Self {
        if self.first <= self.second {
            self
        } else {
            self.swapped()
        }
    }

    pub fn distance(self, prototype: Self, mode: Mode) -> u32 {
        let (query, prototype) = match mode {
            Mode::Ordered => (self, prototype),
            Mode::Permuted => (self.canonical(), prototype.canonical()),
            Mode::Swapped => (self.swapped(), prototype),
        };
        feature_distance(&query.first, &prototype.first)
            + feature_distance(&query.second, &prototype.second)
    }
}

/// Candidate starts cover the same physical tape in both arms, with at most
/// 32 pairs. For short tapes the iterator uses every valid start.
pub fn candidates(windows: &[Feature]) -> impl Iterator<Item = (usize, Pair)> + '_ {
    let starts = windows.len().min(INSTRUCTION_LIMIT).saturating_sub(GAP);
    let count = starts.min(MAX_CANDIDATES);
    (0..count).map(move |index| {
        let slot = index * starts / count;
        (
            slot,
            Pair {
                first: windows[slot],
                second: windows[slot + GAP],
            },
        )
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct Prototype {
    pub pair: Pair,
    pub target: u32,
    pub votes: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct Bank {
    pub points: [Prototype; 2],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Match {
    pub target: u32,
    pub distance: u32,
    pub slot: u32,
    pub votes: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Score {
    pub selected: Option<Match>,
    /// One distance per prototype, in bank order.
    pub distances: [u32; 2],
    pub slots: [u32; 2],
}

impl Bank {
    pub fn validate(&self, targets: [u32; 2]) -> bool {
        self.validate_bound(targets, 2)
    }

    pub(super) fn validate_bound(&self, targets: [u32; 2], limit: u16) -> bool {
        self.points.iter().zip(targets).all(|(point, target)| {
            point.target == target
                && point.votes > 0
                && point
                    .pair
                    .first
                    .iter()
                    .chain(&point.pair.second)
                    .all(|value| value.unsigned_abs() <= limit)
        })
    }

    pub fn score(&self, windows: &[Feature], mode: Mode) -> Score {
        self.score_pairs(candidates(windows), mode)
    }

    pub(super) fn score_pairs(
        &self,
        pairs: impl IntoIterator<Item = (usize, Pair)>,
        mode: Mode,
    ) -> Score {
        let mut distances = [ABSENT; 2];
        let mut slots = [ABSENT; 2];
        for (slot, pair) in pairs {
            for (index, point) in self.points.iter().enumerate() {
                let distance = pair.distance(point.pair, mode);
                if (distance, slot as u32) < (distances[index], slots[index]) {
                    distances[index] = distance;
                    slots[index] = slot as u32;
                }
            }
        }
        let selected = match distances[0].cmp(&distances[1]) {
            std::cmp::Ordering::Less => Some(0),
            std::cmp::Ordering::Greater => Some(1),
            std::cmp::Ordering::Equal => None,
        }
        .map(|index| Match {
            target: self.points[index].target,
            distance: distances[index],
            slot: slots[index],
            votes: self.points[index].votes,
        });
        Score {
            selected,
            distances,
            slots,
        }
    }

    pub fn select(&self, windows: &[Feature], mode: Mode) -> Option<Match> {
        self.score(windows, mode).selected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exchange_switches_ordered_score_only() {
        let pair = Pair {
            first: [-1; 32],
            second: [1; 32],
        };
        let bank = Bank {
            points: [
                Prototype {
                    pair,
                    target: 0,
                    votes: 1,
                },
                Prototype {
                    pair: pair.swapped(),
                    target: 2,
                    votes: 1,
                },
            ],
        };
        let mut windows = [[0; 32]; GAP + 1];
        windows[0] = pair.first;
        windows[GAP] = pair.second;
        assert_eq!(
            bank.select(&windows, Mode::Ordered).map(|m| m.target),
            Some(0)
        );
        assert_eq!(
            bank.select(&windows, Mode::Swapped).map(|m| m.target),
            Some(2)
        );
        assert_eq!(bank.score(&windows, Mode::Permuted).distances, [0, 0]);
        assert_eq!(bank.select(&windows, Mode::Permuted), None);
        windows.swap(0, GAP);
        assert_eq!(
            bank.select(&windows, Mode::Ordered).map(|m| m.target),
            Some(2)
        );
        assert_eq!(bank.score(&windows, Mode::Permuted).distances, [0, 0]);
    }

    #[test]
    fn missing_pair_abstains_and_maximum_support_is_bounded() {
        assert_eq!(candidates(&[[0; 32]; GAP]).count(), 0);
        assert_eq!(
            candidates(&[[0; 32]; INSTRUCTION_LIMIT]).count(),
            MAX_CANDIDATES
        );
        assert_eq!(
            candidates(&[[0; 32]; GAP + 1]).next().map(|(slot, _)| slot),
            Some(0)
        );
    }
}
