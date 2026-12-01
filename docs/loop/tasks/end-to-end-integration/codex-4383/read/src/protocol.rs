use std::error::Error;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use v3_occurrence_read::{Address, CaptureRow, Election, Role, Selection, Window};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub const WIDTH: usize = 512;
pub const PASSES: usize = 2;
pub const MARGIN: u64 = 256;
pub const STEP_SHIFT: u32 = 8;
pub const STATE_SCHEMA: &str = "uor-r4.v3-occurrence-state/1";
pub const STATE_CONVENTION: &str = "final_layer_post_commit_carry_q15";
pub const CANDIDATE_POLICY: &str = "all-ordinary-user-content/v1";
pub const FIT_SCHEMA: &str = "uor-r4.v3-occurrence-fit/1";

pub fn sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub fn check_pin(pin: &str) -> Result<()> {
    if pin.len() != 64
        || !pin
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("expected a lowercase SHA-256 digest".into());
    }
    Ok(())
}

pub fn pinned_bytes(path: &Path, pin: &str) -> Result<Vec<u8>> {
    check_pin(pin)?;
    let bytes = fs::read(path)?;
    if sha256(&bytes) != pin {
        return Err(format!("SHA-256 mismatch for {}", path.display()).into());
    }
    Ok(bytes)
}

pub fn json_lines<T: for<'a> Deserialize<'a>>(
    bytes: &[u8],
) -> impl Iterator<Item = Result<T>> + '_ {
    bytes
        .strip_suffix(b"\n")
        .unwrap_or(bytes)
        .split(|&b| b == b'\n')
        .enumerate()
        .map(|(index, row)| {
            serde_json::from_slice(row)
                .map_err(|error| format!("invalid JSONL row {}: {error}", index + 1).into())
        })
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum CaptureRole {
    UserSourceContent,
    AssistantMarker,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    position: usize,
    tokens_seen: usize,
    role: CaptureRole,
    token_id: u16,
    carry_q15: Vec<i32>,
    carry_i32le_sha256: String,
    state_sha256: String,
}

impl Snapshot {
    fn checked(&self) -> Result<CaptureRow<'_>> {
        check_pin(&self.state_sha256)?;
        let mut hasher = Sha256::new();
        for word in &self.carry_q15 {
            hasher.update(word.to_le_bytes());
        }
        if self.carry_q15.len() != WIDTH
            || hex::encode(hasher.finalize()) != self.carry_i32le_sha256
        {
            return Err(format!(
                "invalid carry width or digest at position {}",
                self.position
            )
            .into());
        }
        Ok(CaptureRow {
            address: Address {
                prefix_index: self.position,
                role: match self.role {
                    CaptureRole::UserSourceContent => Role::UserSourceContent,
                    CaptureRole::AssistantMarker => Role::AssistantMarker,
                },
                token_id: self.token_id,
            },
            tokens_seen: self.tokens_seen,
            carry_q15: &self.carry_q15,
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capture {
    schema: String,
    checkpoint_sha256: String,
    tokenizer_sha256: String,
    convention: String,
    pub case_id: String,
    prefix: Vec<u16>,
    pub prefix_u16le_sha256: String,
    candidate_prefix_range: [usize; 2],
    query: Snapshot,
    candidates: Vec<Snapshot>,
}

impl Capture {
    pub fn checked(&self, checkpoint_sha256: &str, tokenizer_sha256: &str) -> Result<()> {
        let mut hasher = Sha256::new();
        for id in &self.prefix {
            hasher.update(id.to_le_bytes());
        }
        if self.schema != STATE_SCHEMA
            || self.convention != STATE_CONVENTION
            || self.case_id.is_empty()
            || self.checkpoint_sha256 != checkpoint_sha256
            || self.tokenizer_sha256 != tokenizer_sha256
            || self.prefix_u16le_sha256 != hex::encode(hasher.finalize())
        {
            return Err(format!("capture pins or schema disagree for {}", self.case_id).into());
        }
        Ok(())
    }

    pub fn window(&self) -> Result<Window> {
        let [start, end] = self.candidate_prefix_range;
        let candidates = self
            .candidates
            .iter()
            .map(Snapshot::checked)
            .collect::<Result<Vec<_>>>()?;
        Ok(Window::new(
            &self.prefix,
            start..end,
            &candidates,
            self.query.checked()?,
            None,
        )?)
    }

    pub fn same_source_history(&self, other: &Self, through: usize) -> bool {
        let [start, end] = self.candidate_prefix_range;
        let [other_start, other_end] = other.candidate_prefix_range;
        start == other_start
            && (start..end).contains(&through)
            && (other_start..other_end).contains(&through)
            && self.prefix.get(..=through) == other.prefix.get(..=through)
            && self.candidates[..=through - start]
                .iter()
                .zip(&other.candidates[..=through - other_start])
                .all(|(a, b)| a.state_sha256 == b.state_sha256 && a.carry_q15 == b.carry_q15)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabelPair {
    pub pair_id: String,
    pub a: Label,
    pub b: Label,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Label {
    pub case_id: String,
    pub source: Source,
}

#[derive(Clone, Copy, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub prefix_index: usize,
    token_id: u16,
}

impl Source {
    pub const fn new(prefix_index: usize, token_id: u16) -> Self {
        Self {
            prefix_index,
            token_id,
        }
    }
}

impl From<Source> for Address {
    fn from(source: Source) -> Self {
        Self {
            prefix_index: source.prefix_index,
            role: Role::UserSourceContent,
            token_id: source.token_id,
        }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Arm {
    Frozen,
    Aligned,
    Exchanged,
}

impl Arm {
    pub fn parse(input: &str) -> Result<Self> {
        match input {
            "frozen" => Ok(Self::Frozen),
            "aligned" => Ok(Self::Aligned),
            "exchanged" => Ok(Self::Exchanged),
            _ => Err("arm must be frozen, aligned or exchanged".into()),
        }
    }

    pub fn head_file(self) -> &'static str {
        match self {
            Self::Frozen => "frozen.q31",
            Self::Aligned => "aligned.q31",
            Self::Exchanged => "exchanged.q31",
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: String,
    pub model_sha256: String,
    pub tokenizer_sha256: String,
    pub capture_sha256: String,
    pub label_sha256: String,
    pub fit_trace_sha256: String,
    pub candidate_policy: String,
    pub carry_encoding: String,
    pub state_convention: String,
    pub native_device_image_sha256: [String; 4],
    pub width: usize,
    pub head_bytes: usize,
    pub passes: usize,
    pub margin: u64,
    pub step_shift: u32,
    pub pairs: usize,
    pub updates_per_arm: usize,
    pub passes_gates: Vec<PassGateDigests>,
    pub gates: GateDigests,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PassGateDigests {
    pub pass: usize,
    pub aligned: String,
    pub exchanged: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GateDigests {
    pub frozen: String,
    pub aligned: String,
    pub exchanged: String,
}

impl GateDigests {
    pub fn for_arm(&self, arm: Arm) -> &str {
        match arm {
            Arm::Frozen => &self.frozen,
            Arm::Aligned => &self.aligned,
            Arm::Exchanged => &self.exchanged,
        }
    }
}

#[derive(Serialize)]
pub struct ScoreRow<'a> {
    pub case_id: &'a str,
    pub arm: Arm,
    pub model_sha256: &'a str,
    pub read_sha256: &'a str,
    pub prefix_u16le_sha256: &'a str,
    selected: ScoreSelection,
    pick: u32,
    candidate_count: usize,
    query_prefix_index: usize,
}

impl<'a> ScoreRow<'a> {
    pub fn new(
        capture: &'a Capture,
        arm: Arm,
        model_sha256: &'a str,
        read_sha256: &'a str,
        election: Election,
    ) -> Self {
        let selected = match election.selected {
            Selection::Source(address) => ScoreSelection::Source {
                prefix_index: address.prefix_index,
                role: "user",
                token_id: address.token_id,
            },
            Selection::Abstain => ScoreSelection::Abstain,
            Selection::NoCandidate => ScoreSelection::NoCandidate,
        };
        Self {
            case_id: &capture.case_id,
            arm,
            model_sha256,
            read_sha256,
            prefix_u16le_sha256: &capture.prefix_u16le_sha256,
            selected,
            pick: election.pick,
            candidate_count: election.source_count,
            query_prefix_index: election.query.prefix_index,
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum ScoreSelection {
    Source {
        prefix_index: usize,
        role: &'static str,
        token_id: u16,
    },
    Abstain,
    NoCandidate,
}
