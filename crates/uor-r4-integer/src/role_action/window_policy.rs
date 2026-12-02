//! Fixed-width reader controls for the UORACT03 carrier.
use serde::{Deserialize, Serialize};

use super::{
    instruction::ending_locator::Locator, read_feature, read_u32, window_pair, write_feature,
    write_u32,
};
use crate::{invalid, Result};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[repr(u32)]
#[serde(rename_all = "snake_case")]
pub enum Entry {
    Native = 0,
    Ordered = 1,
    Permuted = 2,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_trailing_window_policy_bytes() -> Result<()> {
        let point = window_pair::Prototype {
            pair: window_pair::Pair {
                first: [0; 32],
                second: [0; 32],
            },
            target: 0,
            votes: 1,
        };
        let bank = |target| window_pair::Bank {
            points: [point, window_pair::Prototype { target, ..point }],
        };
        let policy = WindowPolicy {
            entry: Entry::Ordered,
            ending: Locator::End,
            admission: bank(1),
            role: bank(2),
        };
        let mut bytes = Vec::new();
        policy.write(&mut bytes);
        assert_eq!(WindowPolicy::read(&bytes)?, policy);
        bytes.push(0);
        assert!(WindowPolicy::read(&bytes).is_err());
        Ok(())
    }
}

impl Entry {
    pub(super) fn pairs(self) -> Option<window_pair::Mode> {
        match self {
            Self::Native => None,
            Self::Ordered => Some(window_pair::Mode::Ordered),
            Self::Permuted => Some(window_pair::Mode::Permuted),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WindowPolicy {
    pub entry: Entry,
    pub ending: Locator,
    pub admission: window_pair::Bank,
    pub role: window_pair::Bank,
}

impl WindowPolicy {
    pub(super) fn write(&self, bytes: &mut Vec<u8>) {
        write_u32(bytes, [self.entry as u32, self.ending as u32]);
        for bank in [&self.admission, &self.role] {
            for point in &bank.points {
                write_feature(bytes, point.pair.first);
                write_feature(bytes, point.pair.second);
                write_u32(bytes, [point.target, point.votes]);
            }
        }
    }

    pub(super) fn read(mut bytes: &[u8]) -> Result<Self> {
        let entry = match read_u32(&mut bytes)? {
            0 => Entry::Native,
            1 => Entry::Ordered,
            2 => Entry::Permuted,
            _ => return Err(invalid("invalid paired instruction entry mode")),
        };
        let ending = match read_u32(&mut bytes)? {
            0 => Locator::Unrestricted,
            1 => Locator::End,
            2 => Locator::Start,
            _ => return Err(invalid("invalid single-prompt ending mode")),
        };
        let mut point = || -> Result<window_pair::Prototype> {
            let pair = window_pair::Pair {
                first: read_feature(&mut bytes)?,
                second: read_feature(&mut bytes)?,
            };
            Ok(window_pair::Prototype {
                pair,
                target: read_u32(&mut bytes)?,
                votes: read_u32(&mut bytes)?,
            })
        };
        let admission = window_pair::Bank {
            points: [point()?, point()?],
        };
        let role = window_pair::Bank {
            points: [point()?, point()?],
        };
        if !bytes.is_empty() {
            return Err(invalid("trailing paired instruction words"));
        }
        Ok(Self {
            entry,
            ending,
            admission,
            role,
        })
    }
}
