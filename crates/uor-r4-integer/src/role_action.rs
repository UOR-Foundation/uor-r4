//! Integer role/action state shared by D11 serving and TRAIN replay.
//!
//! A row votes for one sparse writer action at a causal output state. An
//! ordered Cl(0,6) projection locates nearby instruction rows. Exact token
//! IDs bind declaration signatures and source addresses separately.
use std::ops::Range;

use serde::Serialize;
use uor_r4_reader_runtime::conjunction::{write_token, CursorInput};

use crate::{
    discrete_d11::{cl06_action, spiralcore_orbit_roots},
    invalid, Result,
};

pub const ABSENT: u32 = u32::MAX;
pub const LITERAL: u32 = 1;
pub const COPY: u32 = 2;
pub const STOP: u32 = 3;
pub const ADVANCE: u32 = 4;
pub const MAX_SIGNATURES: usize = 16;
pub const MAX_ROWS: usize = 8192;
pub const MAX_GROUP_ROWS: usize = 512;
const INSTRUCTION_LIMIT: usize = 128;
const MAGIC: &[u8; 8] = b"UORACT01";
const HEADER_BYTES: usize = 20;
const ROW_BYTES: usize = 92;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Action {
    pub kind: u32,
    pub a: u32,
    pub b: u32,
}

impl Action {
    pub const fn literal(token: u32) -> Self {
        Self {
            kind: LITERAL,
            a: token,
            b: 0,
        }
    }

    pub const fn copy([a, b]: [u32; 2]) -> Self {
        Self { kind: COPY, a, b }
    }

    pub const fn stop() -> Self {
        Self {
            kind: STOP,
            a: 0,
            b: 0,
        }
    }

    pub const fn advance() -> Self {
        Self {
            kind: ADVANCE,
            a: 0,
            b: 0,
        }
    }

    fn signature(self) -> [u32; 2] {
        [self.a, self.b]
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Key {
    pub instruction: [i16; 32],
    pub completed: u32,
    pub recent: [u32; 2],
}

impl Key {
    fn group(&self) -> (u32, [u32; 2]) {
        (self.completed, self.recent)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Row {
    pub key: Key,
    pub action: Action,
    pub votes: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Candidate {
    pub action: Action,
    pub token: u32,
    pub source: u32,
    pub period: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct State {
    pub completed: u32,
    pub recent: [u32; 2],
    /// Next physical address inside the active declaration, or ABSENT.
    pub cursor: u32,
    pub period: u32,
    previous: Option<(u32, u32)>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            completed: 0,
            recent: [ABSENT; 2],
            cursor: ABSENT,
            period: ABSENT,
            previous: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Step {
    pub candidate: Candidate,
    pub state: State,
}

impl Step {
    /// Replay ABI: kind, action words, emitted ID, actual address, source
    /// period, completed spans, two prior literal IDs, and right cursor fence.
    pub fn words(self) -> [u32; 11] {
        [
            self.candidate.action.kind,
            self.candidate.action.a,
            self.candidate.action.b,
            self.candidate.token,
            self.candidate.source,
            self.candidate.period,
            self.state.completed,
            self.state.recent[0],
            self.state.recent[1],
            self.state.cursor,
            self.state.period,
        ]
    }
}

impl State {
    pub fn key(self, instruction: [i16; 32]) -> Key {
        Key {
            instruction,
            completed: self.completed,
            recent: self.recent,
        }
    }

    pub fn apply(&mut self, turn: &Turn<'_>, candidate: Candidate) -> Result<Step> {
        if self.cursor != ABSENT
            || self.period != ABSENT
            || self.previous.is_some()
            || turn.resolve(candidate.action) != Some(candidate)
        {
            return Err(invalid(
                "role action does not authenticate on the idle user tape",
            ));
        }
        match candidate.action.kind {
            LITERAL => self.recent = [self.recent[1], candidate.token],
            COPY => {
                self.cursor = candidate.source + 1;
                self.period = candidate.period;
                self.previous = Some((candidate.source, candidate.token));
            }
            STOP => (),
            _ => return Err(invalid("invalid role action row")),
        }
        Ok(Step {
            candidate,
            state: *self,
        })
    }

    pub fn advance(&mut self, turn: &Turn<'_>) -> Result<Option<Step>> {
        if self.cursor == ABSENT && self.period == ABSENT && self.previous.is_none() {
            return Ok(None);
        }
        let end = self.period as usize;
        let other_sentence_ends = [
            turn.other_sentence_ends[0],
            turn.other_sentence_ends[1],
            turn.eos,
        ];
        let input = CursorInput {
            user_content: turn.user_content.clone(),
            period: turn.period,
            other_sentence_ends: &other_sentence_ends,
        };
        let (source, token) = self
            .previous
            .and_then(|(last, token)| input.next_in_span(turn.prompt, (last as usize, token), end))
            .filter(|&(source, _)| source == self.cursor as usize)
            .ok_or_else(|| invalid("role action cursor is outside its source span"))?;
        let candidate = Candidate {
            action: Action::advance(),
            token,
            source: self.cursor,
            period: self.period,
        };
        if source == end {
            self.completed = self
                .completed
                .checked_add(1)
                .ok_or_else(|| invalid("role action completed count overflow"))?;
            self.recent = [ABSENT; 2];
            self.cursor = ABSENT;
            self.period = ABSENT;
            self.previous = None;
        } else {
            self.cursor += 1;
            self.previous = Some((candidate.source, token));
        }
        Ok(Some(Step {
            candidate,
            state: *self,
        }))
    }
}

/// The framing supplied by the existing literal dialogue encoder. References
/// and answer spans are never inputs to this type.
#[derive(Clone, Debug)]
pub struct Turn<'a> {
    pub prompt: &'a [u32],
    pub user_content: Range<usize>,
    pub period: u32,
    pub other_sentence_ends: [u32; 2],
    pub eos: u32,
}

impl Turn<'_> {
    fn is_sentence_end(&self, token: u32) -> bool {
        token == self.period || token == self.eos || self.other_sentence_ends.contains(&token)
    }

    fn span(&self, signature: [u32; 2]) -> Option<(u32, u32)> {
        let content = self.prompt.get(self.user_content.clone())?;
        let mut found = None;
        let mut first = 0;
        for (end, &token) in content.iter().enumerate() {
            if !self.is_sentence_end(token) {
                continue;
            }
            if token == self.period {
                for (offset, ids) in content[first..end].windows(3).enumerate() {
                    if ids[..2] == signature {
                        let source =
                            u32::try_from(self.user_content.start + first + offset + 2).ok()?;
                        let period = u32::try_from(self.user_content.start + end).ok()?;
                        if found.replace((source, period)).is_some() {
                            return None;
                        }
                    }
                }
            }
            first = end + 1;
        }
        found
    }

    pub fn resolve(&self, action: Action) -> Option<Candidate> {
        let (token, source, period) = match action.kind {
            LITERAL if action.b == 0 && action.a != self.eos => (action.a, ABSENT, ABSENT),
            STOP if action == Action::stop() => (self.eos, ABSENT, ABSENT),
            COPY => {
                let (source, period) = self.span(action.signature())?;
                (self.prompt[source as usize], source, period)
            }
            _ => return None,
        };
        Some(Candidate {
            action,
            token,
            source,
            period,
        })
    }

    pub fn instruction(&self, packed_roots: &[u32], signatures: &[[u32; 2]]) -> Result<[i16; 32]> {
        let start = signatures
            .iter()
            .filter_map(|&signature| self.span(signature).map(|(_, period)| period as usize + 1))
            .max()
            .unwrap_or(self.user_content.start);
        self.project_instruction(packed_roots, start)
    }

    fn project_instruction(&self, packed_roots: &[u32], start: usize) -> Result<[i16; 32]> {
        let start = start.max(self.user_content.end.saturating_sub(INSTRUCTION_LIMIT));
        let ids = self
            .prompt
            .get(start..self.user_content.end)
            .ok_or_else(|| invalid("role action instruction is outside the user tape"))?;
        let mut features = [0i16; 32];
        for (slot, &id) in ids.iter().rev().enumerate() {
            let roots = *packed_roots
                .get(id as usize)
                .ok_or_else(|| invalid("role action token has no D11 roots"))?;
            let phase = 1 + slot % 63;
            for (block, coords) in features.chunks_exact_mut(8).enumerate() {
                let root = ((roots >> (block * 4)) & 15) as usize;
                let anchor = spiralcore_orbit_roots()[root].map(i32::from);
                for (sum, coordinate) in coords.iter_mut().zip(cl06_action(phase, &anchor)) {
                    *sum += coordinate as i16;
                }
            }
        }
        Ok(features)
    }
}

pub fn key_distance(query: &Key, row: &Key) -> Option<u32> {
    (query.group() == row.group()).then(|| {
        query
            .instruction
            .iter()
            .zip(row.instruction)
            .map(|(&left, right)| u32::from(left.abs_diff(right)))
            .sum()
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Selection {
    pub candidate: Candidate,
    pub distance: u32,
    pub votes: u32,
}

impl Selection {
    fn rank(self) -> (u32, std::cmp::Reverse<u32>, u32, Action) {
        (
            self.distance,
            std::cmp::Reverse(self.votes),
            self.candidate.source,
            self.candidate.action,
        )
    }
}

/// Both arms retain the same signatures and rows, including zero-vote rows.
/// Only the integer votes differ.
#[derive(Clone, Debug)]
pub struct Reader {
    vocabulary: u32,
    signatures: Vec<[u32; 2]>,
    rows: Vec<Row>,
}

impl Reader {
    pub fn new(vocabulary: u32, mut signatures: Vec<[u32; 2]>, mut rows: Vec<Row>) -> Result<Self> {
        if vocabulary < 2
            || vocabulary == ABSENT
            || signatures.len() > MAX_SIGNATURES
            || rows.len() > MAX_ROWS
            || signatures.is_empty()
            || rows.is_empty()
        {
            return Err(invalid("role action reader dimensions are invalid"));
        }
        signatures.sort_unstable();
        rows.sort_unstable_by_key(|row| (row.key.group(), row.key.instruction, row.action));
        if signatures.windows(2).any(|pair| pair[0] == pair[1])
            || signatures.iter().flatten().any(|&id| id >= vocabulary)
            || rows
                .windows(2)
                .any(|pair| pair[0].key == pair[1].key && pair[0].action == pair[1].action)
        {
            return Err(invalid("role action reader signatures or rows are invalid"));
        }
        for group in rows.chunk_by(|left, right| left.key.group() == right.key.group()) {
            if group.len() > MAX_GROUP_ROWS {
                return Err(invalid("role action phase exceeds candidate row bound"));
            }
        }
        for row in &rows {
            let action = row.action;
            let valid = match action.kind {
                COPY => signatures.binary_search(&action.signature()).is_ok(),
                LITERAL => action.a < vocabulary && action.b == 0,
                STOP => action == Action::stop(),
                _ => false,
            };
            if !valid
                || row
                    .key
                    .recent
                    .iter()
                    .any(|&id| id != ABSENT && id >= vocabulary)
                || row
                    .key
                    .instruction
                    .iter()
                    .any(|value| value.unsigned_abs() > 256)
            {
                return Err(invalid("role action row is outside the native state"));
            }
        }
        Ok(Self {
            vocabulary,
            signatures,
            rows,
        })
    }

    pub fn vocabulary(&self) -> u32 {
        self.vocabulary
    }

    pub fn signatures(&self) -> &[[u32; 2]] {
        &self.signatures
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn select(&self, turn: &Turn<'_>, key: &Key) -> Option<Selection> {
        let mut prepared = [None; MAX_SIGNATURES];
        self.prepare(turn, &mut prepared);
        self.select_prepared(turn, key, &prepared)
    }

    fn prepare(&self, turn: &Turn<'_>, prepared: &mut [Option<Candidate>; MAX_SIGNATURES]) {
        for (&signature, candidate) in self.signatures.iter().zip(prepared) {
            *candidate = turn.resolve(Action::copy(signature));
        }
    }

    fn select_prepared(
        &self,
        turn: &Turn<'_>,
        key: &Key,
        prepared: &[Option<Candidate>; MAX_SIGNATURES],
    ) -> Option<Selection> {
        let group = key.group();
        let start = self.rows.partition_point(|row| row.key.group() < group);
        let end = self.rows.partition_point(|row| row.key.group() <= group);
        self.rows[start..end]
            .iter()
            .filter(|row| row.votes > 0)
            .filter_map(|row| {
                let candidate = if row.action.kind == COPY {
                    let index = self
                        .signatures
                        .binary_search(&row.action.signature())
                        .ok()?;
                    prepared[index]?
                } else {
                    turn.resolve(row.action)?
                };
                Some(Selection {
                    candidate,
                    distance: key_distance(key, &row.key)?,
                    votes: row.votes,
                })
            })
            .min_by_key(|selected| selected.rank())
    }

    pub fn reply(
        &self,
        turn: &Turn<'_>,
        packed_roots: &[u32],
        limit: usize,
        observe: bool,
    ) -> Result<Reply> {
        let mut prepared = [None; MAX_SIGNATURES];
        self.prepare(turn, &mut prepared);
        let start = prepared
            .iter()
            .flatten()
            .map(|candidate| candidate.period as usize + 1)
            .max();
        let instruction = start
            .map(|start| turn.project_instruction(packed_roots, start))
            .transpose()?;
        let mut reply = Reply {
            tokens: Vec::new(),
            trace: observe.then(|| Trace {
                schema: "uor-r4.role-action-trace/1",
                user_start: turn.user_content.start,
                user_end: turn.user_content.end,
                instruction,
                steps: Vec::new(),
                fallback: false,
                retries: 0,
                stop: if limit == 0 {
                    "max_tokens"
                } else {
                    "reader_exhausted"
                },
            }),
        };
        let Some(instruction) = instruction else {
            return Ok(reply);
        };
        reply
            .tokens
            .try_reserve_exact(limit)
            .map_err(|_| invalid("role action reply capacity out of bounds"))?;
        if let Some(trace) = &mut reply.trace {
            trace
                .steps
                .try_reserve_exact(limit)
                .map_err(|_| invalid("role action trace capacity out of bounds"))?;
        }
        let mut state = State::default();
        for _ in 0..limit {
            let key = state.key(instruction);
            let before = state;
            let (step, distance, votes) = if let Some(step) = state.advance(turn)? {
                (step, None, None)
            } else if let Some(selected) = self.select_prepared(turn, &key, &prepared) {
                let step = state.apply(turn, selected.candidate)?;
                (step, Some(selected.distance), Some(selected.votes))
            } else {
                break;
            };
            let stopped = write_token(&mut reply.tokens, step.candidate.token, turn.eos);
            if let Some(trace) = &mut reply.trace {
                trace.steps.push(TraceStep {
                    key,
                    before,
                    match_distance: distance,
                    votes,
                    candidate: step.candidate,
                    state: step.state,
                    words: step.words(),
                });
            }
            if stopped {
                break;
            }
        }
        if let Some(trace) = &mut reply.trace {
            trace.stop = if reply.tokens.last() == Some(&turn.eos) {
                "eos"
            } else if reply.tokens.len() == limit {
                "max_tokens"
            } else {
                "reader_exhausted"
            };
        }
        Ok(reply)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(
            HEADER_BYTES + 8 * self.signatures.len() + ROW_BYTES * self.rows.len(),
        );
        bytes.extend_from_slice(MAGIC);
        write_u32(
            &mut bytes,
            [
                self.vocabulary,
                self.signatures.len() as u32,
                self.rows.len() as u32,
            ],
        );
        for &signature in &self.signatures {
            write_u32(&mut bytes, signature);
        }
        for row in &self.rows {
            for value in row.key.instruction {
                bytes.extend_from_slice(&value.to_le_bytes());
            }
            write_u32(
                &mut bytes,
                [
                    row.key.completed,
                    row.key.recent[0],
                    row.key.recent[1],
                    row.action.kind,
                    row.action.a,
                    row.action.b,
                    row.votes,
                ],
            );
        }
        bytes
    }

    pub fn from_bytes(mut bytes: &[u8]) -> Result<Self> {
        if bytes.len() < HEADER_BYTES || &bytes[..8] != MAGIC {
            return Err(invalid("missing UORACT01 reader magic"));
        }
        bytes = &bytes[8..];
        let vocabulary = read_u32(&mut bytes)?;
        let signatures = read_u32(&mut bytes)? as usize;
        let rows = read_u32(&mut bytes)? as usize;
        if signatures > MAX_SIGNATURES
            || rows > MAX_ROWS
            || bytes.len() != 8 * signatures + ROW_BYTES * rows
        {
            return Err(invalid("role action reader length out of bounds"));
        }
        let mut origins = Vec::with_capacity(signatures);
        for _ in 0..signatures {
            origins.push([read_u32(&mut bytes)?, read_u32(&mut bytes)?]);
        }
        let mut actions = Vec::with_capacity(rows);
        for _ in 0..rows {
            let mut instruction = [0; 32];
            for coordinate in &mut instruction {
                let (word, remainder) = bytes
                    .split_at_checked(2)
                    .ok_or_else(|| invalid("truncated role action coordinates"))?;
                *coordinate = i16::from_le_bytes([word[0], word[1]]);
                bytes = remainder;
            }
            actions.push(Row {
                key: Key {
                    instruction,
                    completed: read_u32(&mut bytes)?,
                    recent: [read_u32(&mut bytes)?, read_u32(&mut bytes)?],
                },
                action: Action {
                    kind: read_u32(&mut bytes)?,
                    a: read_u32(&mut bytes)?,
                    b: read_u32(&mut bytes)?,
                },
                votes: read_u32(&mut bytes)?,
            });
        }
        if origins.windows(2).any(|pair| pair[0] >= pair[1])
            || actions.windows(2).any(|pair| {
                let order = |row: &Row| (row.key.group(), row.key.instruction, row.action);
                order(&pair[0]) >= order(&pair[1])
            })
        {
            return Err(invalid("role action reader is outside canonical order"));
        }
        Self::new(vocabulary, origins, actions)
    }
}

fn write_u32(bytes: &mut Vec<u8>, words: impl IntoIterator<Item = u32>) {
    for word in words {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
}

fn read_u32(bytes: &mut &[u8]) -> Result<u32> {
    let (word, remainder) = bytes
        .split_at_checked(4)
        .ok_or_else(|| invalid("truncated role action reader words"))?;
    *bytes = remainder;
    Ok(u32::from_le_bytes([word[0], word[1], word[2], word[3]]))
}

#[derive(Debug)]
pub struct Reply {
    pub tokens: Vec<u32>,
    pub trace: Option<Trace>,
}

#[derive(Debug, Serialize)]
pub struct Trace {
    pub schema: &'static str,
    pub user_start: usize,
    pub user_end: usize,
    pub instruction: Option<[i16; 32]>,
    pub steps: Vec<TraceStep>,
    pub fallback: bool,
    pub retries: u32,
    pub stop: &'static str,
}

#[derive(Debug, Serialize)]
pub struct TraceStep {
    pub key: Key,
    pub before: State,
    pub match_distance: Option<u32>,
    pub votes: Option<u32>,
    pub candidate: Candidate,
    pub state: State,
    pub words: [u32; 11],
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIGNATURE_A: [u32; 2] = [7, 8];
    const SIGNATURE_B: [u32; 2] = [9, 10];
    const PERIOD: u32 = 2;
    const EOS: u32 = 1;

    fn turn(prompt: &[u32], user_content: Range<usize>) -> Turn<'_> {
        Turn {
            prompt,
            user_content,
            period: PERIOD,
            other_sentence_ends: [3, 4],
            eos: EOS,
        }
    }

    fn row(state: State, instruction: [i16; 32], action: Action, votes: u32) -> Row {
        Row {
            key: state.key(instruction),
            action,
            votes,
        }
    }

    #[test]
    fn distinct_equal_id_sources_make_observable_joint_credit_choices() -> Result<()> {
        let prompt = [7, 8, 11, 2, 9, 10, 11, 12, 2, 7, 8, 11, 13, 2, 14, 15, 3];
        let turn = turn(&prompt, 4..prompt.len());
        let roots: Vec<_> = (0..32).map(|root| (root % 16) * 0x1111).collect();
        let signatures = vec![SIGNATURE_A, SIGNATURE_B];
        let instruction = turn.instruction(&roots, &signatures)?;
        let state = State::default();
        let complete = State {
            completed: 1,
            ..state
        };
        let rows = |votes| {
            vec![
                row(state, instruction, Action::copy(SIGNATURE_A), 4),
                row(state, instruction, Action::copy(SIGNATURE_B), votes),
                row(complete, instruction, Action::stop(), 1),
            ]
        };

        let token_only = Reader::new(32, signatures.clone(), rows(4))?;
        let joint = Reader::new(32, signatures, rows(0))?;
        let bytes = joint.to_bytes();
        assert_eq!(token_only.to_bytes().len(), bytes.len());
        assert_eq!(Reader::from_bytes(&bytes)?.to_bytes(), bytes);
        let reply = joint.reply(&turn, &roots, 9, true)?;
        assert_eq!(reply.tokens, [11, 13, 2, 1]);
        assert_eq!(joint.reply(&turn, &roots, 9, false)?.tokens, reply.tokens);
        assert_eq!(
            token_only.reply(&turn, &roots, 9, false)?.tokens,
            [11, 12, 2, 1]
        );
        let trace = reply.trace.ok_or_else(|| invalid("missing finite trace"))?;
        assert_eq!(trace.steps[0].candidate.source, 11);
        assert_eq!(trace.steps[1].candidate.source, 12);
        assert_eq!(trace.steps[2].candidate.source, 13);
        assert_eq!(trace.steps[2].state.completed, 1);
        assert_eq!(trace.steps[2].state.cursor, ABSENT);
        assert_eq!(trace.steps[3].candidate.action, Action::stop());
        assert_eq!(trace.steps[3].candidate.source, ABSENT);
        assert_eq!(trace.stop, "eos");
        assert!(Reader::from_bytes(&bytes[..bytes.len() - 1]).is_err());
        Ok(())
    }

    #[test]
    fn stale_cursor_refuses_even_when_the_next_token_id_matches() -> Result<()> {
        let prompt = [7, 8, 11, 13, 13, 2];
        let turn = turn(&prompt, 0..prompt.len());
        let proposed = turn
            .resolve(Action::copy(SIGNATURE_A))
            .ok_or_else(|| invalid("missing finite source"))?;
        let mut state = State::default();
        state.apply(&turn, proposed)?;
        let mut stale = state;
        stale.cursor += 1;
        assert!(stale.advance(&turn).is_err());
        let step = state
            .advance(&turn)?
            .ok_or_else(|| invalid("missing finite successor"))?;
        assert_eq!((step.candidate.source, step.candidate.token), (3, 13));
        Ok(())
    }

    #[test]
    fn duplicated_or_unterminated_declarations_cannot_authenticate_copy() {
        let prompt = [7, 8, 11, 2, 7, 8, 12, 2, 9, 10, 13, 3, 7, 8, 14, 1, 16, 2];
        let turn = turn(&prompt, 0..prompt.len());
        assert!(turn.resolve(Action::copy(SIGNATURE_A)).is_none());
        assert!(turn.resolve(Action::copy(SIGNATURE_B)).is_none());
        assert!(turn.resolve(Action::literal(EOS)).is_none());
    }

    #[test]
    fn ordered_native_roots_distinguish_one_reversed_instruction_fixture() -> Result<()> {
        let left = [7, 8, 11, 2, 14, 15, 3];
        let right = [7, 8, 11, 2, 15, 14, 3];
        let roots: Vec<_> = (0..32).map(|root| (root % 16) * 0x1111).collect();
        let signatures = [SIGNATURE_A];
        assert_ne!(
            turn(&left, 0..left.len()).instruction(&roots, &signatures)?,
            turn(&right, 0..right.len()).instruction(&roots, &signatures)?,
        );
        Ok(())
    }
}
