//! Request types retained so a stock reader can refuse the experimental API.

use serde::Serialize;

/// Policy identifiers for callers that can also use a development reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeActionPolicy {
    Wording,
    Stop,
    Repeat,
}

/// Addressed action metadata is available only with `home-release-dev`.
#[derive(Debug, Clone)]
pub enum HomeWords {}

impl HomeWords {
    /// The stock build cannot construct development metadata.
    pub fn from_tokens(
        _start: usize,
        _ids: &[u32],
        _decode: impl FnMut(u32) -> Vec<u8>,
    ) -> Option<Self> {
        None
    }
}
