//! Exact, bounded scope binding and a deferred route choice for the frozen writer.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uor_r4_tokenizer::ByteBpeTokenizer;

use super::{learned::Controls, Feature, Routing, RELEASED_SPANS};
use crate::{
    invalid,
    role_action::{Candidate, State, Step, Turn, ABSENT, COPY, STOP},
    Result,
};

const MAX_TOKENS: usize = 512;
const MAX_BYTES: usize = 4096;
const MAX_HEADING_BYTES: usize = 128;

/// Half-open offsets in decoded user bytes, or absolute prompt token addresses.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub affirmed: Span,
    pub excluded: Span,
    pub referenced: Span,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FirstRole {
    Home,
    Job,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pending {
    Stop,
    Continue,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Fields {
    pub scope: Scope,
    pub first_role: FirstRole,
    pub pending: Pending,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    Scope,
    FirstRole,
    Pending,
}

/// Diagnostic sidecar. Its byte offsets index the original script user text.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Supplied {
    pub prompt_sha256: String,
    pub affirmed: Option<Span>,
    pub excluded: Option<Span>,
    pub referenced: Option<Span>,
    pub first_role: Option<FirstRole>,
    pub pending: Option<Pending>,
    #[serde(default)]
    pub learned_field: Option<Field>,
}

impl Supplied {
    pub fn validate_shape(&self) -> Result<()> {
        if self.learned_field != Some(Field::Scope)
            && (self.affirmed.is_none() || self.excluded.is_none() || self.referenced.is_none())
        {
            return Err(invalid(
                "instruction sidecar is missing supplied scope spans",
            ));
        }
        if self.learned_field != Some(Field::FirstRole) && self.first_role.is_none() {
            return Err(invalid(
                "instruction sidecar is missing the supplied first role",
            ));
        }
        if self.learned_field != Some(Field::Pending) && self.pending.is_none() {
            return Err(invalid(
                "instruction sidecar is missing the supplied pending action",
            ));
        }
        Ok(())
    }

    pub(in crate::role_action) fn controls(
        &self,
        prompt: &[u32],
        raw: &str,
        tape: &Tape,
    ) -> Option<Controls> {
        self.validate_shape().ok()?;
        let mut hash = Sha256::new();
        for id in prompt {
            hash.update(id.to_le_bytes());
        }
        if hex::encode(hash.finalize()) != self.prompt_sha256 {
            return None;
        }
        let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
        let canonical = normalized.trim();
        if tape.text()?.strip_prefix(' ') != Some(canonical) {
            return None;
        }
        let leading = normalized.len() - normalized.trim_start().len();
        let offset = |offset: u32| {
            let prefix = raw.get(..offset as usize)?;
            let crlf = prefix
                .as_bytes()
                .windows(2)
                .filter(|pair| *pair == b"\r\n")
                .count();
            let decoded = prefix.len().checked_sub(crlf)?.checked_sub(leading)? + 1;
            u32::try_from(decoded).ok()
        };
        let map = |span: Span| {
            Some(Span {
                start: offset(span.start)?,
                end: offset(span.end)?,
            })
        };
        let scope = if self.learned_field == Some(Field::Scope) {
            None
        } else {
            Some(Scope {
                affirmed: map(self.affirmed?)?,
                excluded: map(self.excluded?)?,
                referenced: map(self.referenced?)?,
            })
        };
        Some(Controls {
            scope,
            first_role: if self.learned_field == Some(Field::FirstRole) {
                None
            } else {
                self.first_role
            },
            pending: if self.learned_field == Some(Field::Pending) {
                None
            } else {
                self.pending
            },
        })
    }
}

/// The exact byte identity of native token addresses. BPE pieces that overlap a
/// heading remain in the resulting range, even when a piece includes spaces.
pub(in crate::role_action) struct Tape {
    bytes: [u8; MAX_BYTES],
    offsets: [usize; MAX_TOKENS + 1],
    len: usize,
    start: u32,
}

impl Tape {
    pub(in crate::role_action) fn decode(
        turn: &Turn<'_>,
        codec: &ByteBpeTokenizer,
    ) -> Option<Self> {
        let ids = turn.prompt.get(turn.user_content.clone())?;
        if ids.len() > MAX_TOKENS {
            return None;
        }
        let mut tape = Self {
            bytes: [0; MAX_BYTES],
            offsets: [0; MAX_TOKENS + 1],
            len: ids.len(),
            start: u32::try_from(turn.user_content.start).ok()?,
        };
        for (index, &id) in ids.iter().enumerate() {
            let start = tape.offsets[index];
            let width = codec.decode_token_into(id, &mut tape.bytes[start..])?;
            if width == 0 {
                return None;
            }
            tape.offsets[index + 1] = start + width;
        }
        Some(tape)
    }

    fn text(&self) -> Option<&str> {
        std::str::from_utf8(&self.bytes[..self.offsets[self.len]]).ok()
    }

    fn address(&self, span: Span) -> Option<Span> {
        let start = span.start as usize;
        let end = span.end as usize;
        let offsets = &self.offsets[..=self.len];
        if start >= end || end > offsets[self.len] {
            return None;
        }
        Some(Span {
            start: self.start + (offsets.partition_point(|&at| at <= start) - 1) as u32,
            end: self.start + offsets.partition_point(|&at| at < end) as u32,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Polarity {
    Affirmed,
    Excluded,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Addressed {
    pub bytes: Span,
    pub tokens: Span,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Binding {
    pub affirmed: Addressed,
    pub excluded: Addressed,
    pub referenced: Addressed,
    pub polarity: Polarity,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Take,
    Defer,
    InvalidBinding,
    AmbiguousBinding,
    UnresolvedFields,
    SourceUnavailable,
    IncompatibleWriter,
    NativeFallback,
}

fn is_word(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn at_word_boundaries(text: &str, start: usize, end: usize) -> bool {
    !text[..start].chars().next_back().is_some_and(is_word)
        && !text[end..].chars().next().is_some_and(is_word)
}

fn heading(text: &str, span: Span) -> Option<&str> {
    let range = span.start as usize..span.end as usize;
    let value = text.get(range.clone())?;
    (value.len() <= MAX_HEADING_BYTES
        && value.chars().next().is_some_and(is_word)
        && value.chars().next_back().is_some_and(is_word)
        && value
            .chars()
            .all(|ch| is_word(ch) || ch == ' ' || ch == '-')
        && at_word_boundaries(text, range.start, range.end))
    .then_some(value)
}

fn disjoint(first: Span, second: Span) -> bool {
    first.end <= second.start || second.end <= first.start
}

pub(in crate::role_action) fn bind(
    tape: &Tape,
    scope: Scope,
    instruction_start: usize,
) -> std::result::Result<Binding, Status> {
    let text = tape.text().ok_or(Status::InvalidBinding)?;
    let after_scope = scope.affirmed.end.max(scope.excluded.end);
    if !disjoint(scope.affirmed, scope.excluded) || after_scope > scope.referenced.start {
        return Err(Status::InvalidBinding);
    }
    let affirmed = heading(text, scope.affirmed).ok_or(Status::InvalidBinding)?;
    let excluded = heading(text, scope.excluded).ok_or(Status::InvalidBinding)?;
    let referenced = heading(text, scope.referenced).ok_or(Status::InvalidBinding)?;
    if affirmed.eq_ignore_ascii_case(excluded) {
        return Err(Status::AmbiguousBinding);
    }
    let polarity = if referenced.eq_ignore_ascii_case(affirmed) {
        Polarity::Affirmed
    } else if referenced.eq_ignore_ascii_case(excluded) {
        Polarity::Excluded
    } else {
        return Err(Status::InvalidBinding);
    };
    // A duplicate after the two role mentions cannot authenticate either
    // candidate's asserted location, even when its token IDs are identical.
    let after_scope = after_scope as usize;
    for (offset, _) in text[after_scope..].char_indices() {
        let start = after_scope + offset;
        if start == scope.referenced.start as usize {
            continue;
        }
        let end = start + referenced.len();
        if text.get(start..end).is_some_and(|occurrence| {
            occurrence.eq_ignore_ascii_case(referenced) && at_word_boundaries(text, start, end)
        }) {
            return Err(Status::AmbiguousBinding);
        }
    }
    let addressed = |bytes| {
        let tokens = tape.address(bytes).ok_or(Status::InvalidBinding)?;
        if (tokens.start as usize) < instruction_start {
            return Err(Status::InvalidBinding);
        }
        Ok(Addressed { bytes, tokens })
    };
    let affirmed = addressed(scope.affirmed)?;
    let excluded = addressed(scope.excluded)?;
    let referenced = addressed(scope.referenced)?;
    if !disjoint(affirmed.tokens, excluded.tokens)
        || !disjoint(affirmed.tokens, referenced.tokens)
        || !disjoint(excluded.tokens, referenced.tokens)
    {
        return Err(Status::InvalidBinding);
    }
    Ok(Binding {
        affirmed,
        excluded,
        referenced,
        polarity,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Supplied,
    Learned,
    Hybrid,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseStatus {
    AwaitingCopy,
    WrongSource,
    UnresolvedAction,
    Stop,
    Continue,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Trace {
    pub origin: Origin,
    /// Scope, first role, then pending action.
    pub field_origins: [Origin; 3],
    pub status: Status,
    pub fields: Option<Fields>,
    pub scope: Option<Scope>,
    pub first_role: Option<FirstRole>,
    pub pending: Option<Pending>,
    pub binding: Option<Binding>,
    pub initial_route: Option<u32>,
    pub original_first_copy: Option<Candidate>,
    pub verified_first_copy: Option<Candidate>,
    pub released_copy: Option<Candidate>,
    pub release_reached: bool,
    pub released_route: Option<u32>,
    pub release_status: Option<ReleaseStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selections: Option<[super::learned::Selection; 3]>,
}

impl Trace {
    pub(in crate::role_action) fn new(origin: Origin) -> Self {
        Self {
            origin,
            field_origins: [origin; 3],
            status: Status::UnresolvedFields,
            fields: None,
            scope: None,
            first_role: None,
            pending: None,
            binding: None,
            initial_route: None,
            original_first_copy: None,
            verified_first_copy: None,
            released_copy: None,
            release_reached: false,
            released_route: None,
            release_status: None,
            selections: None,
        }
    }

    pub(in crate::role_action) fn set_values(&mut self, values: Controls) {
        self.scope = values.scope;
        self.first_role = values.first_role;
        self.pending = values.pending;
        if let (Some(scope), Some(first_role), Some(pending)) =
            (values.scope, values.first_role, values.pending)
        {
            self.fields = Some(Fields {
                scope,
                first_role,
                pending,
            });
        }
    }
}

pub(in crate::role_action) enum Release {
    Route(Feature),
    Withhold,
}

pub(in crate::role_action) struct Read<'a> {
    pub trace: Trace,
    routing: Option<&'a Routing>,
    expected: Option<[Candidate; 2]>,
    active: Option<Candidate>,
    exact_prefix: bool,
}

impl<'a> Read<'a> {
    pub(in crate::role_action) fn new(trace: Trace) -> Self {
        Self {
            trace,
            routing: None,
            expected: None,
            active: None,
            exact_prefix: true,
        }
    }

    pub(in crate::role_action) fn open(
        &mut self,
        routing: &'a Routing,
        turn: &Turn<'_>,
        role: FirstRole,
    ) {
        if !routing.bound_compatible {
            self.trace.status = Status::IncompatibleWriter;
            return;
        }
        let first = match role {
            FirstRole::Home => 0,
            FirstRole::Job => 2,
        };
        let other = first ^ 2;
        let (Some(first_copy), Some(other_copy)) = (
            turn.resolve(routing.first_actions[first]),
            turn.resolve(routing.first_actions[other]),
        ) else {
            self.trace.status = Status::SourceUnavailable;
            return;
        };
        self.routing = Some(routing);
        self.expected = Some([first_copy, other_copy]);
        self.trace.initial_route = Some(first as u32);
        self.trace.original_first_copy = Some(first_copy);
        self.trace.release_status = Some(ReleaseStatus::AwaitingCopy);
        self.trace.status = Status::Take;
    }

    pub(in crate::role_action) fn initial_key(&self) -> Option<Feature> {
        Some(self.routing?.policy.routes[self.trace.initial_route? as usize].key)
    }

    pub(in crate::role_action) fn observe(&mut self, before: State, step: Step) -> Option<Release> {
        let expected = self.expected?;
        if before.completed >= RELEASED_SPANS {
            return None;
        }
        if step.candidate.action.kind == COPY {
            self.active = Some(step.candidate);
            self.exact_prefix &= step.candidate == expected[(before.completed % 2) as usize];
        }
        if step.state.completed == before.completed {
            return None;
        }
        let copy = self.active.take()?;
        if step.state.completed == 1 && self.exact_prefix {
            self.trace.verified_first_copy = Some(copy);
        }
        if step.state.completed != RELEASED_SPANS {
            return None;
        }
        if !self.exact_prefix {
            self.trace.release_status = Some(ReleaseStatus::WrongSource);
            return Some(Release::Withhold);
        }
        self.trace.release_reached = true;
        self.trace.released_copy = Some(copy);
        let Some(pending) = self.trace.pending else {
            self.trace.release_status = Some(ReleaseStatus::UnresolvedAction);
            return Some(Release::Withhold);
        };
        let route = self.trace.initial_route? + u32::from(pending == Pending::Continue);
        self.trace.released_route = Some(route);
        self.trace.release_status = Some(match pending {
            Pending::Stop => ReleaseStatus::Stop,
            Pending::Continue => ReleaseStatus::Continue,
        });
        Some(Release::Route(
            self.routing?.policy.routes[route as usize].key,
        ))
    }
}

pub(in crate::role_action) fn compatible(
    routing: &Routing,
    reader: &crate::role_action::Reader,
) -> bool {
    let [home_stop, home_continue, job_stop, job_continue] = routing.first_actions.as_slice()
    else {
        return false;
    };
    if home_stop != home_continue || job_stop != job_continue || home_stop == job_stop {
        return false;
    }
    for (route, entry) in routing.policy.routes.iter().enumerate() {
        let release = reader.rows().iter().filter(|row| {
            row.votes > 0
                && row.key.instruction == entry.key
                && row.key.completed == RELEASED_SPANS
                && row.key.recent == [ABSENT; 2]
        });
        if !release
            .max_by_key(|row| (row.votes, std::cmp::Reverse(row.action)))
            .is_some_and(|row| (row.action.kind == STOP) == (route % 2 == 0))
        {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::role_action::{
        instruction::{
            ending_locator::{Locator, WIDTH},
            learned::{Learned, HEADS},
            Bank, Mode, Phase, Policy, Prototype, Route,
        },
        window_pair,
        window_policy::{Entry, WindowPolicy},
        Action, BoundInput, Reader, Row,
    };

    const VOCABULARY: u32 = 96;
    const EOS: u32 = 95;
    const SIGNATURES: [[u32; 2]; 2] = [[token(b'h'), token(b'x')], [token(b'j'), token(b'y')]];

    const fn token(byte: u8) -> u32 {
        (byte - b' ') as u32
    }

    fn codec() -> Result<ByteBpeTokenizer> {
        let vocab = (b' '..=b'~')
            .map(|byte| {
                let piece = if byte == b' ' { 'Ġ' } else { char::from(byte) };
                (piece.to_string(), token(byte))
            })
            .chain([("<eos>".to_owned(), EOS)])
            .collect::<std::collections::BTreeMap<_, _>>();
        let spec = serde_json::to_vec(&serde_json::json!({
            "pre_tokenizer": {"type":"ByteLevel","add_prefix_space":false},
            "model":{"type":"BPE","vocab":vocab,"merges":[]}
        }))?;
        ByteBpeTokenizer::from_tokenizer_json_bytes(&spec)
            .ok_or_else(|| invalid("invalid bound instruction test codec"))
    }

    fn writer() -> Result<Reader> {
        let routes: Vec<_> = (0..4).map(|index| Route { key: [index; 32] }).collect();
        let key = |completed, route: &Route| {
            State {
                completed,
                ..State::default()
            }
            .key(route.key)
        };
        let mut rows = Vec::new();
        for (index, route) in routes.iter().enumerate() {
            for completed in 0..RELEASED_SPANS {
                let role = (index / 2) ^ (completed as usize % 2);
                rows.push(Row {
                    key: key(completed, route),
                    action: Action::copy(SIGNATURES[role]),
                    votes: 1,
                });
            }
            rows.push(Row {
                key: key(RELEASED_SPANS, route),
                action: if index % 2 == 0 {
                    Action::stop()
                } else {
                    Action::copy(SIGNATURES[1 - index / 2])
                },
                votes: 1,
            });
            if index % 2 == 1 {
                rows.push(Row {
                    key: key(RELEASED_SPANS + 1, route),
                    action: Action::stop(),
                    votes: 1,
                });
            }
        }
        let point = |target| Prototype {
            feature: [0; 32],
            target,
            votes: 1,
        };
        let bank = |target| window_pair::Bank {
            points: [0, target].map(|target| window_pair::Prototype {
                pair: window_pair::Pair {
                    first: [0; 32],
                    second: [0; 32],
                },
                target,
                votes: 1,
            }),
        };
        Reader::new(VOCABULARY, SIGNATURES.to_vec(), rows)?
            .with_instruction_policy(Policy {
                mode: Mode::Legacy,
                learned_admission: true,
                admission: Bank {
                    width: 0,
                    prototypes: vec![point(0), point(1)],
                },
                whole: Bank {
                    width: 0,
                    prototypes: vec![point(0)],
                },
                opening: Bank {
                    width: 0,
                    prototypes: vec![point(0), point(2)],
                },
                released: [0, 2]
                    .map(|opening| Phase {
                        opening,
                        bank: Bank {
                            width: WIDTH,
                            prototypes: vec![point(opening), point(opening + 1)],
                        },
                    })
                    .to_vec(),
                routes,
            })?
            .with_window_policy(WindowPolicy {
                entry: Entry::Ordered,
                ending: Locator::Unrestricted,
                admission: bank(1),
                role: bank(2),
            })
    }

    fn occurrence(text: &str, word: &str) -> Result<Span> {
        let start = text
            .find(word)
            .ok_or_else(|| invalid("missing test word"))? as u32;
        Ok(Span {
            start,
            end: start + word.len() as u32,
        })
    }

    #[test]
    fn bound_scope_requires_one_later_physical_occurrence() -> Result<()> {
        let text = " follow excerpt and ignore caption. Excerpt: begin. Excerpt is a duplicate.";
        let codec = codec()?;
        let prompt = codec.encode(text);
        let turn = Turn {
            prompt: &prompt,
            user_content: 0..prompt.len(),
            period: token(b'.'),
            eos: EOS,
            other_sentence_ends: [token(b'!'), token(b'?')],
        };
        let tape = Tape::decode(&turn, &codec).ok_or_else(|| invalid("missing test tape"))?;
        let find = |word| occurrence(text, word);
        let scope = Scope {
            affirmed: find("excerpt")?,
            excluded: find("caption")?,
            referenced: find("Excerpt")?,
        };
        assert_eq!(bind(&tape, scope, 0).err(), Some(Status::AmbiguousBinding));
        let late = Span {
            start: scope.referenced.start + 16,
            end: scope.referenced.end + 16,
        };
        assert_eq!(heading(text, late), Some("Excerpt"));
        assert_eq!(
            bind(
                &tape,
                Scope {
                    referenced: late,
                    ..scope
                },
                0
            )
            .err(),
            Some(Status::AmbiguousBinding),
        );
        assert_eq!(
            bind(
                &tape,
                Scope {
                    referenced: scope.affirmed,
                    ..scope
                },
                0
            )
            .err(),
            Some(Status::InvalidBinding),
        );
        Ok(())
    }

    #[test]
    fn pending_bank_tie_withholds_after_exact_third_copy_but_scope_still_defers() -> Result<()> {
        let codec = codec()?;
        let raw = "hxA. jyB. Follow excerpt. Ignore caption. Excerpt: Begin here. Then end.";
        let prompt = codec.encode(&format!(" {raw}"));
        let turn = Turn {
            prompt: &prompt,
            user_content: 0..prompt.len(),
            period: token(b'.'),
            eos: EOS,
            other_sentence_ends: [token(b'!'), token(b'?')],
        };
        let mut hash = Sha256::new();
        for &id in &prompt {
            hash.update(id.to_le_bytes());
        }
        let find = |word| occurrence(raw, word);
        let control = Supplied {
            prompt_sha256: hex::encode(hash.finalize()),
            affirmed: Some(find("excerpt")?),
            excluded: Some(find("caption")?),
            referenced: Some(find("Excerpt")?),
            first_role: Some(FirstRole::Home),
            pending: Some(Pending::Continue),
            learned_field: Some(Field::Pending),
        };
        let writer = writer()?;
        let original = writer.to_bytes();
        let policy = Learned::new(std::array::from_fn::<_, HEADS, _>(|_| vec![[[0; 32]; 3]]))?;
        let carried = writer.with_bound_instruction(policy)?.to_bytes();
        assert_eq!(&carried[12..12 + original.len()], &original);
        let reader = Reader::from_bytes(&carried)?;
        let reply = |control: &Supplied| {
            reader.reply_with_bound(
                &turn,
                &[0; VOCABULARY as usize],
                48,
                true,
                Some(&codec),
                BoundInput::Diagnostic {
                    input: control,
                    raw_user: raw,
                },
            )
        };
        let tied = reply(&control)?;
        let opposite_placeholder = reply(&Supplied {
            prompt_sha256: control.prompt_sha256.clone(),
            pending: Some(Pending::Stop),
            ..control
        })?;
        let omitted_json = serde_json::json!({
            "prompt_sha256": control.prompt_sha256,
            "affirmed": control.affirmed,
            "excluded": control.excluded,
            "referenced": control.referenced,
            "first_role": control.first_role,
            "learned_field": "pending",
        });
        let omitted: Supplied = serde_json::from_value(omitted_json.clone())?;
        let omitted_reply = reply(&omitted)?;
        for comparison in [&opposite_placeholder, &omitted_reply] {
            assert_eq!(comparison.tokens, tied.tokens);
            assert_eq!(
                serde_json::to_value(&comparison.trace)?,
                serde_json::to_value(&tied.trace)?,
            );
        }
        let mut incomplete = omitted_json;
        incomplete["learned_field"] = serde_json::Value::Null;
        assert!(serde_json::from_value::<Supplied>(incomplete)?
            .validate_shape()
            .is_err());
        assert_eq!(
            tied.tokens,
            [
                token(b'A'),
                token(b'.'),
                token(b'B'),
                token(b'.'),
                token(b'A'),
                token(b'.')
            ]
        );
        let trace = tied
            .trace
            .ok_or_else(|| invalid("missing test writer trace"))?;
        assert_eq!(trace.stop, "reader_exhausted");
        let bound = trace
            .bound_instruction
            .ok_or_else(|| invalid("missing test bound trace"))?;
        assert_eq!(bound.status, Status::Take);
        assert_eq!(bound.first_role, Some(FirstRole::Home));
        assert_eq!(bound.pending, None);
        assert_eq!(bound.release_status, Some(ReleaseStatus::UnresolvedAction));
        assert_eq!(bound.released_copy, bound.original_first_copy);
        assert!(bound.release_reached);
        assert_eq!(bound.released_route, None);
        assert!(
            bound.selections.is_some_and(
                |scores| scores[2].status == super::super::learned::SelectionStatus::Tied
            )
        );

        let excluded = reply(&Supplied {
            affirmed: control.excluded,
            excluded: control.affirmed,
            ..control
        })?;
        assert!(excluded.tokens.is_empty());
        let bound = excluded
            .trace
            .and_then(|trace| trace.bound_instruction)
            .ok_or_else(|| invalid("missing test excluded trace"))?;
        assert_eq!(bound.status, Status::Defer);
        assert_eq!(bound.first_role, Some(FirstRole::Home));
        assert_eq!(bound.pending, None);
        assert_eq!(
            bound.binding.map(|binding| binding.polarity),
            Some(Polarity::Excluded)
        );
        Ok(())
    }
}
