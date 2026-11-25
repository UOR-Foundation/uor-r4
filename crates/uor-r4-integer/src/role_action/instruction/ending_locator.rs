//! One-prompt release windows indexed in the ordinary instruction projection.
use std::ops::Range;

use serde::{Deserialize, Serialize};

use super::{feature_distance, Bank, Features, Match};

pub const WIDTH: u32 = 3;
pub const MAX_EDGE_STARTS: usize = 8;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
#[repr(u32)]
pub enum Locator {
    Unrestricted = 0,
    End = 1,
    Start = 2,
}

impl Locator {
    pub fn range(self, count: usize) -> Range<usize> {
        let budget = MAX_EDGE_STARTS.min(count / 2);
        match self {
            Self::Unrestricted => 0..count,
            Self::End => count - budget..count,
            Self::Start => 0..budget,
        }
    }

    pub fn select(self, bank: &Bank, features: &Features) -> Option<Match> {
        self.select_windows(bank, features.windows(WIDTH))
    }

    /// Apply the served selection to a verified, projected width-three tape.
    pub fn select_windows(self, bank: &Bank, windows: &[super::Feature]) -> Option<Match> {
        if bank.width != WIDTH {
            return None;
        }
        bank.select_grouped_windows(
            &windows[self.range(windows.len())],
            |_| true,
            |target| target,
        )
    }

    /// Audit the original projection slot and integer distance for one route.
    /// Equal distances use the earlier slot, including across prototypes.
    pub fn nearest(self, bank: &Bank, features: &Features, target: u32) -> Option<Witness> {
        self.nearest_windows(bank, features.windows(WIDTH), target)
    }

    pub fn nearest_windows(
        self,
        bank: &Bank,
        windows: &[super::Feature],
        target: u32,
    ) -> Option<Witness> {
        if bank.width != WIDTH {
            return None;
        }
        let range = self.range(windows.len());
        bank.prototypes
            .iter()
            .filter(|point| point.target == target && point.votes > 0)
            .flat_map(|point| {
                range.clone().map(move |offset| Witness {
                    distance: feature_distance(&point.feature, &windows[offset]),
                    offset: offset as u32,
                })
            })
            .min()
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Witness {
    pub distance: u32,
    pub offset: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::role_action::instruction::Prototype;

    #[test]
    fn ranges_are_disjoint_with_equal_budget() {
        for count in 0..=128 {
            let left = Locator::Start.range(count);
            let right = Locator::End.range(count);
            assert_eq!(left.len(), right.len());
            assert_eq!(left.len(), (count / 2).min(8));
            assert!(left.end <= right.start);
            assert_eq!(Locator::Unrestricted.range(count), 0..count);
        }
    }

    #[test]
    fn control_reverses_selection_and_audit_keeps_absolute_slot() {
        let mut features = Features::new(7, 1 << WIDTH, [0; 32]);
        for offset in 0..5 {
            features.set_window(WIDTH, offset, [if offset < 2 { 0 } else { 2 }; 32]);
        }
        let bank = Bank {
            width: WIDTH,
            prototypes: vec![
                Prototype {
                    feature: [0; 32],
                    target: 0,
                    votes: 1,
                },
                Prototype {
                    feature: [2; 32],
                    target: 1,
                    votes: 1,
                },
            ],
        };
        assert_eq!(
            Locator::Start.select(&bank, &features).map(|m| m.target),
            Some(0)
        );
        assert_eq!(
            Locator::End.select(&bank, &features).map(|m| m.target),
            Some(1)
        );
        assert_eq!(Locator::Unrestricted.select(&bank, &features), None);
        assert_eq!(
            Locator::End.nearest(&bank, &features, 1),
            Some(Witness {
                distance: 0,
                offset: 3
            })
        );
    }
}
