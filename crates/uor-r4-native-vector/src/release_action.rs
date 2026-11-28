//! Integer action read over the finalized last-layer V3 carry.

use core::cmp::Ordering;
use core::fmt;

pub const RELEASE_WIDTH: usize = 512;
pub const RELEASE_STEP: u32 = 3422;
pub const RELEASE_MAX_ROWS: u32 = 65_536;
pub const RELEASE_CARRY_CLAMP: i32 = 1 << 22;
const MAGIC: &[u8; 8] = b"UORREL01";
const HEADER_BYTES: usize = 92;
pub const RELEASE_HEAD_BYTES: usize = HEADER_BYTES + 2 * RELEASE_WIDTH * 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ReleaseAction {
    Eos = 0,
    Advance = 1,
    Abstain = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReleaseScore {
    pub eos_distance: u64,
    pub advance_distance: u64,
    pub action: ReleaseAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseHeadError {
    Format,
    ModelPin,
    TrainingCounts,
    CoordinateRange,
}

impl fmt::Display for ReleaseHeadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::Format => "invalid V3 release head format",
            Self::ModelPin => "V3 release head model digest mismatch",
            Self::TrainingCounts => "invalid V3 release head training counts",
            Self::CoordinateRange => "V3 release head coordinate outside carry range",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for ReleaseHeadError {}

#[derive(Debug, PartialEq, Eq)]
pub struct ReleaseHead {
    training_sha256: [u8; 32],
    training_counts: [u32; 2],
    prototypes: [[i32; RELEASE_WIDTH]; 2],
}

impl ReleaseHead {
    /// Read schema 1 using the SHA-256 digest of the authenticated frozen V3 artifact.
    pub fn from_bytes(
        bytes: &[u8],
        expected_model_sha256: [u8; 32],
    ) -> Result<Self, ReleaseHeadError> {
        if bytes.len() != RELEASE_HEAD_BYTES || &bytes[..8] != MAGIC {
            return Err(ReleaseHeadError::Format);
        }
        let word = |offset: usize| {
            u32::from_le_bytes([
                bytes[offset],
                bytes[offset + 1],
                bytes[offset + 2],
                bytes[offset + 3],
            ])
        };
        if word(8) != 1 || word(12) != RELEASE_WIDTH as u32 || word(16) != RELEASE_STEP {
            return Err(ReleaseHeadError::Format);
        }
        if bytes[20..52] != expected_model_sha256 {
            return Err(ReleaseHeadError::ModelPin);
        }
        let mut training_sha256 = [0; 32];
        training_sha256.copy_from_slice(&bytes[52..84]);
        let training_counts = [word(84), word(88)];
        if training_counts.contains(&0)
            || u64::from(training_counts[0]) + u64::from(training_counts[1])
                > u64::from(RELEASE_MAX_ROWS)
        {
            return Err(ReleaseHeadError::TrainingCounts);
        }
        let mut prototypes = [[0; RELEASE_WIDTH]; 2];
        for (index, coordinate) in prototypes.iter_mut().flatten().enumerate() {
            let value = word(HEADER_BYTES + index * 4) as i32;
            if !(-RELEASE_CARRY_CLAMP..=RELEASE_CARRY_CLAMP).contains(&value) {
                return Err(ReleaseHeadError::CoordinateRange);
            }
            *coordinate = value;
        }
        Ok(Self {
            training_sha256,
            training_counts,
            prototypes,
        })
    }

    pub fn training_sha256(&self) -> [u8; 32] {
        self.training_sha256
    }

    pub fn training_counts(&self) -> [u32; 2] {
        self.training_counts
    }

    /// Read the two prototypes in EOS, advance order using widened raw-word L1 distance.
    pub fn score(&self, carry: &[i32; RELEASE_WIDTH]) -> ReleaseScore {
        let distance = |prototype: &[i32; RELEASE_WIDTH]| {
            carry
                .iter()
                .zip(prototype)
                .map(|(&input, &center)| u64::from(input.abs_diff(center)))
                .sum::<u64>()
        };
        let eos_distance = distance(&self.prototypes[0]);
        let advance_distance = distance(&self.prototypes[1]);
        let action = match eos_distance.cmp(&advance_distance) {
            Ordering::Less => ReleaseAction::Eos,
            Ordering::Greater => ReleaseAction::Advance,
            Ordering::Equal => ReleaseAction::Abstain,
        };
        ReleaseScore {
            eos_distance,
            advance_distance,
            action,
        }
    }
}
