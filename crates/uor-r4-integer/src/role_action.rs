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

pub mod clause_relation;
pub mod instruction;
pub mod window_pair;
pub mod window_policy;

use instruction::{
    bound, feature_distance, learned, Decision, Feature, Features, Mode, Policy, Routing,
};

pub const ABSENT: u32 = u32::MAX;
pub const LITERAL: u32 = 1;
pub const COPY: u32 = 2;
pub const STOP: u32 = 3;
pub const ADVANCE: u32 = 4;
pub const MAX_SIGNATURES: usize = 16;
pub const MAX_ROWS: usize = 8192;
pub const MAX_GROUP_ROWS: usize = 512;
const MAGIC: &[u8; 8] = b"UORACT01";
const ROUTING_MAGIC: &[u8; 8] = b"UORACT02";
const WINDOW_MAGIC: &[u8; 8] = b"UORACT03";
const RELATION_MAGIC: &[u8; 8] = b"UORACT04";
const BOUND_MAGIC: &[u8; 8] = b"UORACT05";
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

/// Ordinary protocol-2 text reads the carried artifact. A sidecar is an
/// explicit diagnostic arm.
#[derive(Clone, Copy, Default)]
pub enum BoundInput<'a> {
    Disabled,
    #[default]
    Artifact,
    Diagnostic {
        input: &'a bound::Supplied,
        raw_user: &'a str,
    },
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

    fn instruction_start(&self, signatures: &[[u32; 2]]) -> usize {
        signatures
            .iter()
            .filter_map(|&signature| self.span(signature).map(|(_, period)| period as usize + 1))
            .max()
            .unwrap_or(self.user_content.start)
    }

    pub fn instruction_ids(&self, signatures: &[[u32; 2]]) -> Result<&[u32]> {
        self.instruction_ids_from(self.instruction_start(signatures))
    }

    fn instruction_ids_from(&self, start: usize) -> Result<&[u32]> {
        let start = start.max(
            self.user_content
                .end
                .saturating_sub(instruction::INSTRUCTION_LIMIT),
        );
        self.prompt
            .get(start..self.user_content.end)
            .ok_or_else(|| invalid("role action instruction is outside the user tape"))
    }

    pub fn instruction(&self, packed_roots: &[u32], signatures: &[[u32; 2]]) -> Result<Feature> {
        project_ids(self.instruction_ids(signatures)?, packed_roots)
    }

    pub fn instruction_features(
        &self,
        packed_roots: &[u32],
        signatures: &[[u32; 2]],
    ) -> Result<Features> {
        instruction_features(
            self.instruction_ids(signatures)?,
            packed_roots,
            instruction::ALL_WIDTHS,
        )
    }
}

fn instruction_features(ids: &[u32], packed_roots: &[u32], widths: u32) -> Result<Features> {
    let mut features = Features::new(ids.len(), widths, project_ids(ids, packed_roots)?);
    for width in (1..=instruction::MAX_WIDTH).filter(|&width| widths & (1 << width) != 0) {
        for (offset, span) in ids.windows(width as usize).enumerate() {
            features.set_window(width, offset, project_ids(span, packed_roots)?);
        }
    }
    Ok(features)
}

fn project_ids(ids: &[u32], packed_roots: &[u32]) -> Result<Feature> {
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

pub fn key_distance(query: &Key, row: &Key) -> Option<u32> {
    (query.group() == row.group()).then(|| feature_distance(&query.instruction, &row.instruction))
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
    routing: Option<Routing>,
    bound_instruction: Option<learned::Learned>,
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
            routing: None,
            bound_instruction: None,
        })
    }

    pub fn with_instruction_policy(mut self, policy: Policy) -> Result<Self> {
        if self.bound_instruction.is_some() {
            return Err(invalid(
                "cannot replace routes under a bound instruction policy",
            ));
        }
        self.routing = Some(Routing::new(&self, policy)?);
        Ok(self)
    }

    pub fn instruction_policy(&self) -> Option<&Policy> {
        self.routing.as_ref().map(|routing| &routing.policy)
    }

    pub fn with_window_policy(mut self, windows: window_policy::WindowPolicy) -> Result<Self> {
        let routing = self
            .routing
            .as_mut()
            .ok_or_else(|| invalid("missing instruction routes"))?;
        routing.set_windows(windows)?;
        Ok(self)
    }

    pub fn window_policy(&self) -> Option<&window_policy::WindowPolicy> {
        self.routing.as_ref()?.windows.as_ref()
    }

    pub fn with_clause_relation(mut self, policy: clause_relation::Policy) -> Result<Self> {
        let routing = self
            .routing
            .as_mut()
            .filter(|routing| routing.windows.is_some())
            .ok_or_else(|| invalid("clause relation requires a UORACT03 instruction reader"))?;
        if !policy.validate() {
            return Err(invalid("invalid role action clause relation bank"));
        }
        routing.clause = Some(policy);
        Ok(self)
    }

    pub fn clause_relation(&self) -> Option<&clause_relation::Policy> {
        self.routing.as_ref()?.clause.as_ref()
    }

    /// Attach observed native prototypes to the preexisting writer rows.
    pub fn with_bound_instruction(mut self, policy: learned::Learned) -> Result<Self> {
        if !self.routing.as_ref().is_some_and(Routing::bound_compatible)
            || self.window_policy().is_none()
        {
            return Err(invalid("bound instructions require the frozen role routes"));
        }
        policy.validate()?;
        self.bound_instruction = Some(policy);
        Ok(self)
    }

    pub fn bound_instruction(&self) -> Option<&learned::Learned> {
        self.bound_instruction.as_ref()
    }

    pub fn clause_candidates(
        &self,
        turn: &Turn<'_>,
        packed_roots: &[u32],
        tokenizer: &uor_r4_tokenizer::ByteBpeTokenizer,
        attachment: clause_relation::Attachment,
    ) -> Result<clause_relation::Candidates> {
        clause_relation::candidates(
            turn.instruction_ids(&self.signatures)?,
            packed_roots,
            tokenizer,
            attachment,
        )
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
        self.reply_with_bound(
            turn,
            packed_roots,
            limit,
            observe,
            None,
            BoundInput::Artifact,
        )
    }

    fn read_bound<'a>(
        &'a self,
        turn: &Turn<'_>,
        packed_roots: &[u32],
        tokenizer: Option<&uor_r4_tokenizer::ByteBpeTokenizer>,
        input: BoundInput<'_>,
        instruction_start: usize,
    ) -> Result<Option<bound::Read<'a>>> {
        use bound::{Field, Origin, Status};

        let (origin, requested_field) = match input {
            BoundInput::Disabled => return Ok(None),
            BoundInput::Artifact if self.bound_instruction.is_none() => return Ok(None),
            BoundInput::Artifact => (Origin::Learned, None),
            BoundInput::Diagnostic { input, .. } => match input.learned_field {
                Some(field) => (Origin::Hybrid, Some(field)),
                None => (Origin::Supplied, None),
            },
        };
        let mut read = bound::Read::new(bound::Trace::new(origin));
        if let Some(field) = requested_field {
            read.trace.field_origins = [Origin::Supplied; 3];
            read.trace.field_origins[match field {
                Field::Scope => 0,
                Field::FirstRole => 1,
                Field::Pending => 2,
            }] = Origin::Learned;
        }
        let tokenizer = tokenizer
            .ok_or_else(|| invalid("bound instructions require the protocol tokenizer"))?;
        let Some(tape) = bound::Tape::decode(turn, tokenizer) else {
            read.trace.status = Status::InvalidBinding;
            return Ok(Some(read));
        };
        let mut values = learned::Controls::default();
        let mut supplied_binding = None;
        if let BoundInput::Diagnostic { input, raw_user } = input {
            let Some(supplied) = input.controls(turn.prompt, raw_user, &tape) else {
                read.trace.status = Status::InvalidBinding;
                return Ok(Some(read));
            };
            values = supplied;
            if let Some(scope) = values.scope {
                match bound::bind(&tape, scope, instruction_start) {
                    Ok(binding) => supplied_binding = Some(binding),
                    Err(status) => {
                        read.trace.set_values(values);
                        read.trace.status = status;
                        return Ok(Some(read));
                    }
                }
            }
        }
        if origin != Origin::Supplied {
            let policy = self.bound_instruction.as_ref().ok_or_else(|| {
                invalid(
                    "hybrid instruction control requires native prototype state in the artifact",
                )
            })?;
            let inquiry = policy.infer(turn, &self.signatures, packed_roots, tokenizer, values)?;
            read.trace.selections = Some(inquiry.selections);
            if !inquiry.structurally_present && origin == Origin::Learned {
                read.trace.status = Status::NativeFallback;
                return Ok(Some(read));
            }
            values = learned::Controls {
                scope: inquiry.scope.or(values.scope),
                first_role: inquiry.first_role.or(values.first_role),
                pending: inquiry.pending.or(values.pending),
            };
        }
        read.trace.set_values(values);
        let Some(scope) = values.scope else {
            return Ok(Some(read));
        };
        let binding = match supplied_binding
            .map_or_else(|| bound::bind(&tape, scope, instruction_start), Ok)
        {
            Ok(binding) => binding,
            Err(status) => {
                read.trace.status = status;
                return Ok(Some(read));
            }
        };
        read.trace.binding = Some(binding);
        if binding.polarity == bound::Polarity::Excluded {
            read.trace.status = Status::Defer;
        } else if let Some(role) = values.first_role {
            if let Some(routing) = &self.routing {
                read.open(routing, turn, role);
            } else {
                read.trace.status = Status::IncompatibleWriter;
            }
        }
        Ok(Some(read))
    }

    pub(crate) fn reply_with_bound(
        &self,
        turn: &Turn<'_>,
        packed_roots: &[u32],
        limit: usize,
        observe: bool,
        tokenizer: Option<&uor_r4_tokenizer::ByteBpeTokenizer>,
        bound_input: BoundInput<'_>,
    ) -> Result<Reply> {
        let mut prepared = [None; MAX_SIGNATURES];
        self.prepare(turn, &mut prepared);
        let start = prepared
            .iter()
            .flatten()
            .map(|candidate| candidate.period as usize + 1)
            .max();
        let mut bound = self.read_bound(
            turn,
            packed_roots,
            tokenizer,
            bound_input,
            start.unwrap_or(turn.user_content.start),
        )?;
        let bound_active = bound
            .as_ref()
            .is_some_and(|read| read.trace.status != bound::Status::NativeFallback);
        let features = self
            .routing
            .as_ref()
            .filter(|routing| {
                !bound_active
                    && (routing.policy.learned_admission
                        || (start.is_some() && routing.policy.mode != Mode::Legacy))
            })
            .map(|routing| {
                instruction_features(
                    turn.instruction_ids_from(start.unwrap_or(turn.user_content.start))?,
                    packed_roots,
                    routing.widths(),
                )
            })
            .transpose()?;
        let instruction = match (start, &features) {
            (Some(_), Some(features)) => Some(features.whole),
            (Some(start), None) => Some(project_ids(
                turn.instruction_ids_from(start)?,
                packed_roots,
            )?),
            (None, _) => None,
        };
        let clause = self
            .clause_relation()
            .filter(|_| !bound_active)
            .map(|policy| {
                let tokenizer = tokenizer
                    .ok_or_else(|| invalid("bound tokenizer required for clause relation"))?;
                let relation = clause_relation::candidates(
                    turn.instruction_ids_from(start.unwrap_or(turn.user_content.start))?,
                    packed_roots,
                    tokenizer,
                    policy.attachment,
                )?;
                Ok::<_, crate::IntegerError>(clause_relation::Read {
                    attachment: policy.attachment,
                    candidates: relation.entries().len(),
                    score: (!relation.entries().is_empty())
                        .then(|| relation.score(&policy.admission)),
                })
            })
            .transpose()?;
        let mut routing = self
            .routing
            .as_ref()
            .filter(|_| !bound_active)
            .map(|routing| routing.read(features.as_ref(), start.is_some(), clause));
        let bound_deferred = bound_active
            && bound
                .as_ref()
                .is_some_and(|read| read.trace.status != bound::Status::Take);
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
                routing: routing.as_ref().map(|read| read.decision),
                bound_instruction: bound.as_ref().map(|read| read.trace.clone()),
                stop: if limit == 0 {
                    "max_tokens"
                } else if bound_deferred
                    || routing.as_ref().is_some_and(|read| !read.decision.admitted)
                {
                    "admission_deferred"
                } else {
                    "reader_exhausted"
                },
            }),
        };
        if bound_deferred || routing.as_ref().is_some_and(|read| !read.decision.admitted) {
            return Ok(reply);
        }
        let Some(instruction) = instruction else {
            return Ok(reply);
        };
        let mut instruction = routing
            .as_ref()
            .map_or(instruction, |read| read.initial_key(instruction));
        if let Some(initial) = bound.as_ref().and_then(bound::Read::initial_key) {
            instruction = initial;
        }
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
        let mut withheld = false;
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
            if let Some(selected) = routing.as_mut().and_then(|read| read.observe(before, step)) {
                instruction = selected;
            }
            match bound.as_mut().and_then(|read| read.observe(before, step)) {
                Some(bound::Release::Route(selected)) => instruction = selected,
                Some(bound::Release::Withhold) => {
                    withheld = true;
                    break;
                }
                None => (),
            }
            if stopped {
                break;
            }
        }
        if let Some(trace) = &mut reply.trace {
            trace.routing = routing.as_ref().map(|read| read.decision);
            trace.bound_instruction = bound.map(|read| read.trace);
            trace.stop = if reply.tokens.last() == Some(&turn.eos) {
                "eos"
            } else if !withheld && reply.tokens.len() == limit {
                "max_tokens"
            } else {
                "reader_exhausted"
            };
        }
        Ok(reply)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = self.original_bytes();
        if let Some(bound) = &self.bound_instruction {
            let mut outer = BOUND_MAGIC.to_vec();
            write_u32(&mut outer, [bytes.len() as u32]);
            outer.append(&mut bytes);
            bound.write(&mut outer);
            return outer;
        }
        bytes
    }

    fn original_bytes(&self) -> Vec<u8> {
        let mut bytes = self.legacy_bytes();
        if let Some(routing) = &self.routing {
            let mut routed = Vec::with_capacity(12 + bytes.len());
            routed.extend_from_slice(ROUTING_MAGIC);
            write_u32(&mut routed, [bytes.len() as u32]);
            routed.append(&mut bytes);
            routing.policy.write(&mut routed);
            if let Some(windows) = &routing.windows {
                let mut outer = WINDOW_MAGIC.to_vec();
                write_u32(&mut outer, [routed.len() as u32]);
                outer.append(&mut routed);
                windows.write(&mut outer);
                if let Some(clause) = &routing.clause {
                    let mut relation = RELATION_MAGIC.to_vec();
                    write_u32(&mut relation, [outer.len() as u32]);
                    relation.append(&mut outer);
                    clause.write(&mut relation);
                    return relation;
                }
                return outer;
            }
            bytes = routed;
        }
        bytes
    }

    fn legacy_bytes(&self) -> Vec<u8> {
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
            write_feature(&mut bytes, row.key.instruction);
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

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if let Some(mut outer) = bytes.strip_prefix(BOUND_MAGIC) {
            let len = read_u32(&mut outer)? as usize;
            let (core, mut policy) = outer
                .split_at_checked(len)
                .ok_or_else(|| invalid("truncated bound instruction words"))?;
            if !core.starts_with(WINDOW_MAGIC) && !core.starts_with(RELATION_MAGIC) {
                return Err(invalid("bound instruction state requires a window reader"));
            }
            let learned = learned::Learned::read(&mut policy)?;
            if !policy.is_empty() {
                return Err(invalid("trailing bound instruction words"));
            }
            return Self::from_bytes(core)?.with_bound_instruction(learned);
        }
        if let Some(mut outer) = bytes.strip_prefix(RELATION_MAGIC) {
            let len = read_u32(&mut outer)? as usize;
            let (core, extra) = outer
                .split_at_checked(len)
                .ok_or_else(|| invalid("truncated clause relation words"))?;
            if !core.starts_with(WINDOW_MAGIC) {
                return Err(invalid(
                    "clause relation requires a UORACT03 instruction reader",
                ));
            }
            return Self::from_bytes(core)?
                .with_clause_relation(clause_relation::Policy::read(extra)?);
        }
        if let Some(mut outer) = bytes.strip_prefix(WINDOW_MAGIC) {
            let len = read_u32(&mut outer)? as usize;
            let (core, extra) = outer
                .split_at_checked(len)
                .ok_or_else(|| invalid("truncated instruction routing words"))?;
            if !core.starts_with(ROUTING_MAGIC) {
                return Err(invalid(
                    "window reader requires the instruction routing carrier",
                ));
            }
            return Self::from_bytes(core)?
                .with_window_policy(window_policy::WindowPolicy::read(extra)?);
        }
        if let Some(mut routed) = bytes.strip_prefix(ROUTING_MAGIC) {
            let len = read_u32(&mut routed)? as usize;
            let (legacy, policy) = routed
                .split_at_checked(len)
                .ok_or_else(|| invalid("truncated original role action reader"))?;
            return Self::from_legacy_bytes(legacy)?.with_instruction_policy(Policy::read(policy)?);
        }
        Self::from_legacy_bytes(bytes)
    }

    fn from_legacy_bytes(mut bytes: &[u8]) -> Result<Self> {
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
            actions.push(Row {
                key: Key {
                    instruction: read_feature(&mut bytes)?,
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

fn write_feature(bytes: &mut Vec<u8>, feature: Feature) {
    for coordinate in feature {
        bytes.extend_from_slice(&coordinate.to_le_bytes());
    }
}

fn read_feature(bytes: &mut &[u8]) -> Result<Feature> {
    let (words, remainder) = bytes
        .split_at_checked(2 * 32)
        .ok_or_else(|| invalid("truncated role action coordinates"))?;
    *bytes = remainder;
    let mut feature = [0; 32];
    for (coordinate, word) in feature.iter_mut().zip(words.chunks_exact(2)) {
        *coordinate = i16::from_le_bytes([word[0], word[1]]);
    }
    Ok(feature)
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routing: Option<Decision>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bound_instruction: Option<bound::Trace>,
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

    #[test]
    fn routed_reader_keeps_the_signed_rows_and_switches_only_after_release() -> Result<()> {
        use instruction::{Bank, Phase, Prototype, Route, ADMIT, DEFER};

        let prompt = [7, 8, 11, 2, 9, 10, 11, 12, 2, 14, 15, 3];
        let alternate = [7, 8, 11, 2, 9, 10, 11, 12, 2, 14, 16, 3];
        let query = turn(&prompt, 0..prompt.len());
        let other = turn(&alternate, 0..alternate.len());
        let roots: Vec<_> = (0..32).map(|root| (root % 16) * 0x1111).collect();
        let signatures = [SIGNATURE_A, SIGNATURE_B];
        let features = query.instruction_features(&roots, &signatures)?;
        let other_features = other.instruction_features(&roots, &signatures)?;
        let stop = features.whole;
        let continue_ = other_features.whole;
        assert_ne!(stop, continue_);
        let mut rows = Vec::new();
        for completed in 0..3 {
            let state = State {
                completed,
                ..State::default()
            };
            for instruction in [stop, continue_] {
                rows.push(row(state, instruction, Action::copy(SIGNATURE_A), 1));
            }
        }
        let release = State {
            completed: 3,
            ..State::default()
        };
        rows.extend([
            row(release, stop, Action::stop(), 1),
            row(release, continue_, Action::copy(SIGNATURE_B), 1),
            row(
                State {
                    completed: 4,
                    ..State::default()
                },
                continue_,
                Action::stop(),
                1,
            ),
        ]);
        let joint = Reader::new(32, signatures.to_vec(), rows)?;
        let signed = joint.to_bytes();
        let nearest = |feature, target| Prototype {
            feature,
            target,
            votes: 1,
        };
        let policy = Policy {
            mode: Mode::Phased,
            learned_admission: true,
            admission: Bank {
                width: 0,
                prototypes: vec![nearest(continue_, DEFER), nearest(stop, ADMIT)],
            },
            whole: Bank {
                width: 0,
                prototypes: vec![nearest(stop, 0), nearest(continue_, 1)],
            },
            opening: Bank {
                width: 3,
                prototypes: vec![nearest(features.windows(3)[0], 0)],
            },
            released: vec![Phase {
                opening: 0,
                bank: Bank {
                    width: 3,
                    prototypes: vec![
                        nearest(other_features.windows(3)[0], 0),
                        nearest(features.windows(3)[0], 1),
                    ],
                },
            }],
            routes: vec![Route { key: stop }, Route { key: continue_ }],
        };
        let mut mode = policy.clone();
        mode.mode = Mode::Whole;
        let whole = joint.clone().with_instruction_policy(mode)?;
        let mut mode = policy.clone();
        mode.mode = Mode::Legacy;
        mode.learned_admission = false;
        let legacy = joint.clone().with_instruction_policy(mode)?;
        let original = joint.reply(&query, &roots, 16, true)?;
        let passthrough = legacy.reply(&query, &roots, 16, true)?;
        assert_eq!(passthrough.tokens, original.tokens);
        assert_eq!(
            whole.reply(&query, &roots, 16, true)?.tokens,
            original.tokens
        );

        let phased = joint.with_instruction_policy(policy.clone())?;
        let bytes = phased.to_bytes();
        assert_eq!(bytes.len(), whole.to_bytes().len());
        assert_eq!(bytes.len(), legacy.to_bytes().len());
        assert_eq!(&bytes[12..12 + signed.len()], signed);
        let restored = Reader::from_bytes(&bytes)?;
        assert_eq!(restored.instruction_policy(), Some(&policy));
        assert_eq!(restored.to_bytes(), bytes);
        assert!(Reader::from_bytes(&bytes[..bytes.len() - 1]).is_err());

        let reply = restored.reply(&query, &roots, 16, true)?;
        assert_eq!(reply.tokens, [11, 2, 11, 2, 11, 2, 11, 12, 2, 1]);
        let trace = reply.trace.ok_or_else(|| invalid("missing routed trace"))?;
        assert_eq!(trace.instruction, Some(stop));
        assert!(trace.steps[..6]
            .iter()
            .all(|step| step.key.instruction == stop));
        assert!(trace.steps[6..]
            .iter()
            .all(|step| step.key.instruction == continue_));
        assert_eq!(
            trace.steps[6..9]
                .iter()
                .map(|step| step.candidate.source)
                .collect::<Vec<_>>(),
            [6, 7, 8],
        );
        let observed = trace
            .routing
            .ok_or_else(|| invalid("missing routing trace"))?;
        assert_eq!(observed.opening.map(|matched| matched.target), Some(0));
        assert_eq!(
            observed.verified_first_copy.map(|copy| copy.source),
            Some(2)
        );
        assert!(observed.release_reached);
        assert_eq!(observed.released.map(|matched| matched.target), Some(1));

        let deferred = restored.reply(&other, &roots, 16, true)?;
        assert!(deferred.tokens.is_empty());
        let trace = deferred
            .trace
            .ok_or_else(|| invalid("missing deferred trace"))?;
        assert_eq!(trace.stop, "admission_deferred");
        assert!(trace.steps.is_empty());
        assert!(trace.routing.is_some_and(|routing| {
            !routing.admitted
                && routing
                    .admission
                    .is_some_and(|matched| matched.target == DEFER)
        }));
        Ok(())
    }

    #[test]
    fn equal_distances_across_targets_decline_regardless_of_support() {
        use instruction::{Bank, Prototype, ADMIT, DEFER};
        let features = Features::new(0, instruction::ALL_WIDTHS, [0; 32]);
        let bank = Bank {
            width: 0,
            prototypes: vec![
                Prototype {
                    feature: [0; 32],
                    target: DEFER,
                    votes: 1,
                },
                Prototype {
                    feature: [0; 32],
                    target: ADMIT,
                    votes: 99,
                },
            ],
        };
        assert_eq!(bank.select(&features), None);
        assert_eq!(
            bank.distance_by_target(&features, ADMIT)
                .map(|value| value.votes),
            Some(99)
        );
        assert!(features.windows(1).is_empty());
    }
}
