//! Assemble frozen V3 carry rows for the shared Q31 source-start reader.

#![forbid(unsafe_code)]

use std::ops::Range;
use uor_r4_native_vector::{
    Error, Q31FirstPickRead, Q31ReadHistory, Q31ReadOutput, Q31ReadTrainStep, Result,
    MAX_Q31_BATCH_ITEMS, MAX_Q31_READ_WIDTH,
};

pub const CARRY_ENCODING: &str = "v3-q15-i32-left8/v1";
pub const CARRY_SHIFT: u32 = 8;
const V3_CARRY_MAX: i32 = 1 << 22;
const IDENTITY: [i64; 4] = [1 << 31, 0, 0, 0];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    UserSourceContent,
    AssistantMarker,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Address {
    pub prefix_index: usize,
    pub role: Role,
    pub token_id: u16,
}

pub struct CaptureRow<'a> {
    pub address: Address,
    pub tokens_seen: usize,
    pub carry_q15: &'a [i32],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Selection {
    Source(Address),
    Abstain,
    NoCandidate,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    Source(Address),
    Abstain,
    Skip,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Election {
    pub query: Address,
    pub source_count: usize,
    pub pick: u32,
    pub selected: Selection,
}

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

fn admitted_width(width: usize) -> bool {
    width > 0 && width <= MAX_Q31_READ_WIDTH && width.is_multiple_of(16)
}

fn check_row(row: &CaptureRow<'_>, prefix: &[u16], expected: usize, role: Role) -> Result<()> {
    if row.address.prefix_index != expected
        || row.address.role != role
        || prefix.get(expected).copied() != Some(row.address.token_id)
        || row.tokens_seen != expected + 1
    {
        return Err(invalid(format!(
            "capture row disagrees with ordinary prefix at index {expected}"
        )));
    }
    Ok(())
}

fn append_carry(stream: &mut Vec<i64>, carry_q15: &[i32], width: usize) -> Result<()> {
    if carry_q15.len() != width {
        return Err(invalid("carry row width differs from the query"));
    }
    for &word in carry_q15 {
        // Both V3 recurrence implementations clip round_shift_q15 to this
        // domain. The same fixed conversion accepts every valid V3 carry.
        if !(-V3_CARRY_MAX..=V3_CARRY_MAX).contains(&word) {
            return Err(invalid("carry word exceeds the admitted V3 Q15 domain"));
        }
        stream.push(i64::from(word) << CARRY_SHIFT);
    }
    Ok(())
}

pub struct Window {
    query: Address,
    candidates: Vec<Selection>,
    source_count: usize,
    width: usize,
    stream: Vec<i64>,
}

impl Window {
    /// `user_content` is the complete range derived by the ordinary prompt
    /// encoder, independently of labels. Its end is exclusive.
    pub fn new(
        prefix: &[u16],
        user_content: Range<usize>,
        candidates: &[CaptureRow<'_>],
        query: CaptureRow<'_>,
        abstention_q15: Option<&[i32]>,
    ) -> Result<Self> {
        let query_index = prefix
            .len()
            .checked_sub(1)
            .ok_or_else(|| invalid("ordinary prefix is empty"))?;
        check_row(&query, prefix, query_index, Role::AssistantMarker)?;
        if user_content.start > user_content.end
            || user_content.end > query_index
            || candidates.len() != user_content.len()
        {
            return Err(invalid(
                "candidates must cover the complete user-content range",
            ));
        }
        let width = query.carry_q15.len();
        if !admitted_width(width) {
            return Err(invalid(
                "query width must be a positive multiple of 16 up to 4096",
            ));
        }
        let time = candidates
            .len()
            .checked_add(1 + usize::from(abstention_q15.is_some()))
            .filter(|&time| time <= MAX_Q31_BATCH_ITEMS)
            .ok_or_else(|| invalid("read window exceeds the native row limit"))?;
        let words = time
            .checked_mul(width)
            .ok_or_else(|| invalid("read window word count overflows usize"))?;
        let mut stream = Vec::with_capacity(words);
        let mut mapped = Vec::with_capacity(time - 1);
        if let Some(abstention) = abstention_q15 {
            append_carry(&mut stream, abstention, width)?;
            mapped.push(Selection::Abstain);
        }
        for (position, row) in user_content.zip(candidates) {
            check_row(row, prefix, position, Role::UserSourceContent)?;
            append_carry(&mut stream, row.carry_q15, width)?;
            mapped.push(Selection::Source(row.address));
        }
        append_carry(&mut stream, query.carry_q15, width)?;
        Ok(Self {
            query: query.address,
            candidates: mapped,
            source_count: candidates.len(),
            width,
            stream,
        })
    }

    fn election(&self, pick: u32) -> Result<Election> {
        let selected = match pick.checked_sub(1) {
            None if self.candidates.is_empty() => Selection::NoCandidate,
            None => return Err(invalid("zero read pick with a nonempty candidate set")),
            Some(index) => *self
                .candidates
                .get(index as usize)
                .ok_or_else(|| invalid("read pick is outside the candidate set"))?,
        };
        Ok(Election {
            selected,
            pick,
            query: self.query,
            source_count: self.source_count,
        })
    }

    fn target_pick(&self, target: Target) -> Result<u32> {
        let selected = match target {
            Target::Skip => return Ok(0),
            Target::Source(address) => Selection::Source(address),
            Target::Abstain => Selection::Abstain,
        };
        self.candidates
            .iter()
            .position(|&candidate| candidate == selected)
            .map(|index| (index + 1) as u32)
            .ok_or_else(|| invalid("training target is absent from the candidate map"))
    }
}

/// A candidate/query window per prompt. Padding is strictly after the query.
pub struct Batch {
    windows: Vec<Window>,
    stream: Vec<i64>,
    ids: Vec<u32>,
    table: Vec<i64>,
    time: usize,
}

impl Batch {
    pub fn new(mut windows: Vec<Window>) -> Result<Self> {
        let Some(first) = windows.first() else {
            return Err(invalid("read batch is empty"));
        };
        let width = first.width;
        if windows.iter().any(|window| window.width != width) {
            return Err(invalid("read batch must use one carry width"));
        }
        let time = windows
            .iter()
            .map(|window| window.candidates.len() + 1)
            .max()
            .ok_or_else(|| invalid("read batch is empty"))?;
        let rows = windows
            .len()
            .checked_mul(time)
            .filter(|&rows| rows <= MAX_Q31_BATCH_ITEMS)
            .ok_or_else(|| invalid("read batch exceeds the native row limit"))?;
        let words = rows
            .checked_mul(width)
            .ok_or_else(|| invalid("read batch word count overflows usize"))?;
        let mut stream = Vec::with_capacity(words);
        for window in &mut windows {
            let end = stream.len() + time * width;
            stream.extend(std::mem::take(&mut window.stream));
            stream.resize(end, 0);
        }
        Ok(Self {
            windows,
            stream,
            ids: vec![0; rows],
            table: vec![0; width],
            time,
        })
    }

    fn validate_read(&self, read: &Q31FirstPickRead) -> Result<()> {
        if read.width() != self.table.len()
            || read.gain_shift() != 0
            || read.weights().iter().any(|&weight| weight != 0)
        {
            return Err(invalid(
                "read must match the carry width and use zero payload",
            ));
        }
        Ok(())
    }

    /// Use the untrained identity query and key rotations for the frozen arm.
    pub fn identity_read(&self) -> Result<Q31FirstPickRead> {
        let width = self.table.len();
        Q31FirstPickRead::new(
            vec![IDENTITY; width / 4],
            vec![IDENTITY; width / 4],
            vec![0; width],
            0,
        )
    }

    fn query_rows(&self) -> impl Iterator<Item = (usize, &Window)> {
        self.windows
            .iter()
            .enumerate()
            .map(|(index, window)| (index * self.time + window.candidates.len(), window))
    }

    pub fn elections(&self, picks: &[u32]) -> Result<Vec<Election>> {
        if picks.len() != self.ids.len() {
            return Err(invalid(
                "pick count differs from the packed batch row count",
            ));
        }
        self.query_rows()
            .map(|(row, window)| window.election(picks[row]))
            .collect()
    }

    pub fn targets(&self, labels: &[Target]) -> Result<Vec<u32>> {
        if labels.len() != self.windows.len() {
            return Err(invalid("expected one explicit target per prompt"));
        }
        let mut targets = vec![0; self.ids.len()];
        for ((row, window), &label) in self.query_rows().zip(labels) {
            targets[row] = window.target_pick(label)?;
        }
        Ok(targets)
    }

    /// The portable oracle used for finite checks and device parity.
    pub fn read_reference(&self, read: &Q31FirstPickRead) -> Result<Q31ReadOutput> {
        self.validate_read(read)?;
        read.apply(
            &self.stream,
            &self.ids,
            &self.table,
            self.windows.len(),
            self.time,
        )
    }

    /// Replay the entire packed stream through the same incremental operator.
    pub fn replay_serialized(&self, gate_bytes: &[u8]) -> Result<Q31ReadOutput> {
        let read = Q31FirstPickRead::from_bytes(gate_bytes)?;
        self.validate_read(&read)?;
        let width = read.width();
        let mut picks = Vec::with_capacity(self.ids.len());
        let mut out = Vec::with_capacity(self.stream.len());
        for window in self.stream.chunks_exact(self.time * width) {
            let mut history = Q31ReadHistory::new();
            for row in window.chunks_exact(width) {
                let (pick, result) = read.step(&mut history, row, 0, &self.table)?;
                picks.push(pick);
                out.extend(result);
            }
        }
        Ok(Q31ReadOutput { picks, out })
    }

    pub fn train_reference(
        &self,
        read: &Q31FirstPickRead,
        labels: &[Target],
        margin: u64,
        shift: u32,
    ) -> Result<Q31ReadTrainStep> {
        self.validate_read(read)?;
        read.train_pick_step(
            &self.stream,
            &self.ids,
            &self.table,
            self.windows.len(),
            self.time,
            &self.targets(labels)?,
            margin,
            shift,
        )
    }

    /// Compare each labeled row with the supplied one-based rival ordinal.
    pub fn train_reference_with_rivals(
        &self,
        read: &Q31FirstPickRead,
        labels: &[Target],
        margin: u64,
        shift: u32,
        rivals: &[u32],
    ) -> Result<Q31ReadTrainStep> {
        self.validate_read(read)?;
        read.train_pick_step_with_rivals(
            &self.stream,
            &self.ids,
            &self.table,
            self.windows.len(),
            self.time,
            &self.targets(labels)?,
            margin,
            shift,
            rivals,
        )
    }
}

#[cfg(feature = "cuda")]
pub mod device;

#[cfg(test)]
mod tests;
