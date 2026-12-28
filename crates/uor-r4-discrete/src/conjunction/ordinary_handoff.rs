//! Physical value entry and replay of a witnessed opening in an ordinary retry.

use super::ordinary_cursor::{physical_read, CursorEvent, CursorInput, ValueCursor, ValueOrigin};
use super::{saved, Entry, History, Named, Place};
use serde::Serialize;
use serde_json::{json, Value};

const OPENING_LEN: usize = 3;

#[derive(Clone, Copy, Serialize)]
pub(super) struct Policy {
    entry: bool,
    keep_opening: bool,
    wrong_address: bool,
}

impl Policy {
    pub(super) fn new(entry: bool, keep_opening: bool, wrong_address: bool) -> Self {
        Self {
            entry,
            keep_opening,
            wrong_address,
        }
    }
}

pub(super) struct Handoff {
    policy: Policy,
    active: Option<ValueOrigin>,
    released: Option<ValueOrigin>,
    saw_release: bool,
    capture: Option<Capture>,
    checkpoint: Option<Checkpoint>,
    first_prefix: Vec<u32>,
    retry: bool,
    replay: Replay,
}

#[derive(Clone, Copy)]
struct Witness {
    read: Named,
    before: Option<usize>,
    history: [u128; 2],
}

struct Capture {
    origin: ValueOrigin,
    prefix_len: usize,
    reads: [Option<Witness>; OPENING_LEN],
}

struct Checkpoint {
    origin: ValueOrigin,
    prefix_len: usize,
    reads: [Witness; OPENING_LEN],
    declaration: ValueOrigin,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum EntryReason {
    NoLowerCopy,
    MissingOrAmbiguousOrigin,
    NoDistinctRival,
    AddressMismatch,
    UnverifiedCopy,
    NativeStop,
}

struct EntryDecision {
    candidate: Option<Named>,
    proposed: Option<Named>,
    expected: Option<ValueOrigin>,
    rival: Option<ValueOrigin>,
    rival_successor: Option<u32>,
    result: Result<(Named, ValueOrigin), EntryReason>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum ReplayReason {
    DifferentRelease,
    PrefixMismatch,
    NativeStop,
    NativeEmpty,
    DifferentNativeRead,
    NativeCursor,
    UnverifiedOpening,
    Incomplete,
}

#[derive(Default)]
enum Replay {
    #[default]
    Unavailable,
    Waiting,
    Opening(usize),
    Complete,
    Refused(ReplayReason),
}

struct ReplayDecision {
    index: usize,
    period: usize,
    native: Option<Named>,
    witness: Witness,
    before: Option<usize>,
    history: [u128; 2],
    result: Result<bool, ReplayReason>,
}

pub(super) struct Step {
    pub read: Option<Named>,
    pub cursor: CursorEvent,
    native: Option<Named>,
    entry: Option<EntryDecision>,
    replay: Option<ReplayDecision>,
}

impl Handoff {
    pub(super) fn new(policy: Policy) -> Self {
        Self {
            policy,
            active: None,
            released: None,
            saw_release: false,
            capture: None,
            checkpoint: None,
            first_prefix: Vec::new(),
            retry: false,
            replay: Replay::Unavailable,
        }
    }

    pub(super) fn begin_retry(&mut self, mut first_reply: Vec<u32>) {
        self.active = None;
        self.released = None;
        self.capture = None;
        self.retry = true;
        if let Some(checkpoint) = &self.checkpoint {
            first_reply.truncate(checkpoint.prefix_len);
            self.first_prefix = first_reply;
            self.replay = Replay::Waiting;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn step(
        &mut self,
        cursor: &mut ValueCursor,
        input: &CursorInput<'_>,
        at: &Place<'_>,
        history: &History,
        eos: u32,
        read: Option<Named>,
        event: CursorEvent,
    ) -> Step {
        let mut step = Step {
            read,
            cursor: event,
            native: read,
            entry: None,
            replay: None,
        };
        let cursor_idle = matches!(event, CursorEvent::Idle | CursorEvent::Cleared { .. });
        if self.retry {
            let replay = self.replay_step(at, history, eos, read, cursor_idle);
            if let Some(replay) = &replay {
                if matches!(replay.result, Ok(true)) {
                    step.read = Some(replay.witness.read);
                }
            }
            step.replay = replay;
        }
        if self.policy.entry && cursor_idle && step.replay.is_none() {
            if let Some(signature) = opening_signature(input, at, eos) {
                let mut entry = entry_decision(
                    input,
                    at,
                    signature,
                    self.released,
                    self.policy.wrong_address,
                );
                if read.is_some_and(|read| read.token == eos) {
                    entry.result = Err(EntryReason::NativeStop);
                }
                if let Ok((verified, origin)) = entry.result {
                    step.read = Some(verified);
                    step.cursor = cursor.acquire_copy(origin);
                }
                step.entry = Some(entry);
            }
        }
        if !self.retry && self.policy.keep_opening {
            self.capture_step(input, at, history, eos, step.read);
        }
        self.record_cursor(at, step.cursor);
        step
    }

    fn record_cursor(&mut self, at: &Place<'_>, event: CursorEvent) {
        match event {
            CursorEvent::Acquired { source, period, .. } => {
                self.active = Some(ValueOrigin { source, period });
            }
            CursorEvent::Cleared { .. } => self.active = None,
            CursorEvent::Released { source } => {
                let Some(origin) = self.active.take().filter(|origin| origin.period == source)
                else {
                    return;
                };
                self.released = Some(origin);
                if !self.retry && self.policy.keep_opening && !self.saw_release {
                    self.saw_release = true;
                    self.capture = Some(Capture {
                        origin,
                        prefix_len: at.tokens.len() - at.start + 1,
                        reads: [None; OPENING_LEN],
                    });
                }
            }
            _ => {}
        }
    }

    fn capture_step(
        &mut self,
        input: &CursorInput<'_>,
        at: &Place<'_>,
        history: &History,
        eos: u32,
        selected: Option<Named>,
    ) {
        let Some(mut capture) = self.capture.take() else {
            return;
        };
        let Some(index) = (at.tokens.len() - at.start)
            .checked_sub(capture.prefix_len)
            .filter(|&index| index < OPENING_LEN)
        else {
            return;
        };
        let Some(read) = selected.filter(|read| {
            read.token != eos && !input.is_sentence_end(read.token) && physical_read(at, *read)
        }) else {
            return;
        };
        if let Some(previous) = index.checked_sub(1) {
            let next = capture.reads[previous]
                .and_then(|step| step.read.source)
                .and_then(|source| source.checked_add(1));
            if read.source != next {
                return;
            }
        }
        capture.reads[index] = Some(Witness {
            read,
            before: at.cursor,
            history: history.address(),
        });
        let [Some(first), Some(second), Some(third)] = capture.reads else {
            self.capture = Some(capture);
            return;
        };
        let signature = [second.read.token, third.read.token];
        let Some(declaration) = value_origins(input, at, signature)
            .filter(|origin| origin.period != capture.origin.period)
        else {
            return;
        };
        self.checkpoint = Some(Checkpoint {
            origin: capture.origin,
            prefix_len: capture.prefix_len,
            reads: [first, second, third],
            declaration,
        });
    }

    fn replay_step(
        &mut self,
        at: &Place<'_>,
        history: &History,
        eos: u32,
        native: Option<Named>,
        cursor_idle: bool,
    ) -> Option<ReplayDecision> {
        let checkpoint = self.checkpoint.as_ref()?;
        let body = &at.tokens[at.start..];
        let index = match self.replay {
            Replay::Waiting if body.len() == checkpoint.prefix_len => 0,
            Replay::Opening(index) => index,
            _ => return None,
        };
        let witness = checkpoint.reads[index];
        let result = if native.is_some_and(|read| read.token == eos) {
            Err(ReplayReason::NativeStop)
        } else if !cursor_idle {
            Err(ReplayReason::NativeCursor)
        } else if self.released != Some(checkpoint.origin)
            || (index == 0 && at.cursor != Some(checkpoint.origin.period))
        {
            Err(ReplayReason::DifferentRelease)
        } else if !body.starts_with(&self.first_prefix)
            || !body[checkpoint.prefix_len..]
                .iter()
                .copied()
                .eq(checkpoint.reads[..index].iter().map(|read| read.read.token))
        {
            Err(ReplayReason::PrefixMismatch)
        } else if !physical_read(at, witness.read) || at.cursor != witness.before {
            Err(ReplayReason::UnverifiedOpening)
        } else if native.is_none() {
            Err(ReplayReason::NativeEmpty)
        } else if index == 0
            && native != Some(witness.read)
            && !native.is_some_and(|read| {
                read.source == Some(checkpoint.origin.source)
                    && at.tokens.get(checkpoint.origin.source) == Some(&read.token)
            })
        {
            Err(ReplayReason::DifferentNativeRead)
        } else {
            Ok(native != Some(witness.read))
        };
        self.replay = match result {
            Err(reason) => Replay::Refused(reason),
            Ok(_) if index + 1 == OPENING_LEN => Replay::Complete,
            Ok(_) => Replay::Opening(index + 1),
        };
        Some(ReplayDecision {
            index,
            period: checkpoint.origin.period,
            native,
            witness,
            before: at.cursor,
            history: history.address(),
            result,
        })
    }

    pub(super) fn observation(&self, reply: &[u32]) -> Value {
        let checkpoint = self.checkpoint.as_ref().map(|checkpoint| {
            let prefix = if self.retry {
                &self.first_prefix
            } else {
                &reply[..checkpoint.prefix_len]
            };
            json!({
                "source": checkpoint.origin.source,
                "period": checkpoint.origin.period,
                "prefix": prefix,
                "opening": checkpoint.reads.map(Witness::observation),
                "declaration_binding": {
                    "ordered_pair": [checkpoint.reads[1].read.token, checkpoint.reads[2].read.token],
                    "expected_value_source": checkpoint.declaration.source,
                    "period": checkpoint.declaration.period,
                },
            })
        });
        let replay = match self.replay {
            Replay::Unavailable => Value::Null,
            Replay::Waiting | Replay::Opening(_) => json!({
                "action": "refused",
                "reason": ReplayReason::Incomplete,
            }),
            Replay::Complete => json!({ "action": "complete" }),
            Replay::Refused(reason) => json!({ "action": "refused", "reason": reason }),
        };
        json!({ "policy": self.policy, "checkpoint": checkpoint, "retry": replay })
    }
}

/// A three-read opening at a sentence edge, with the emitted role/connector
/// furnishing the exact ordered-pair signature for the native copy read.
fn opening_signature(input: &CursorInput<'_>, at: &Place<'_>, eos: u32) -> Option<[u32; 2]> {
    let [before @ .., lead, role, connector] = at.tokens.get(at.start..)? else {
        return None;
    };
    if before.last().is_some_and(|&last| last != input.period)
        || [lead, role, connector]
            .into_iter()
            .any(|&token| token == eos || input.is_sentence_end(token))
    {
        return None;
    }
    Some([*role, *connector])
}

pub(super) fn value_origins(
    input: &CursorInput<'_>,
    at: &Place<'_>,
    signature: [u32; 2],
) -> Option<ValueOrigin> {
    let declarations = input.user_content.clone();
    if declarations.start < at.floor || declarations.end > at.start {
        return None;
    }
    let tokens = at.tokens.get(declarations.clone())?;
    let mut start = declarations.start;
    let mut origin = None;
    for (offset, &token) in tokens.iter().enumerate() {
        if !input.is_sentence_end(token) {
            continue;
        }
        let period = declarations.start + offset;
        if token == input.period && period + 1 < declarations.end {
            for (position, triple) in at.tokens[start..period].windows(3).enumerate() {
                if triple[..2] == signature {
                    if origin.is_some() {
                        return None;
                    }
                    origin = Some(ValueOrigin {
                        source: start + position + 2,
                        period,
                    });
                }
            }
        }
        start = period + 1;
    }
    origin
}

fn entry_decision(
    input: &CursorInput<'_>,
    at: &Place<'_>,
    signature: [u32; 2],
    released: Option<ValueOrigin>,
    wrong_address: bool,
) -> EntryDecision {
    let candidate = Entry::Copy.name(at);
    let expected = value_origins(input, at, signature);
    let rival = released
        .zip(candidate)
        .zip(expected)
        .and_then(|((rival, read), expected)| {
            let next = rival.source.checked_add(1)?;
            let expected_next = expected.source.checked_add(1)?;
            (read.source == Some(expected.source)
                && rival != expected
                && rival.source >= at.floor
                && input.user_content.contains(&rival.source)
                && input.user_content.contains(&rival.period)
                && at.tokens.get(rival.period) == Some(&input.period)
                && at.tokens.get(rival.source) == Some(&read.token)
                && next < rival.period
                && expected_next < expected.period
                && at.tokens.get(next) != at.tokens.get(expected_next))
            .then_some(rival)
        });
    let proposed = if wrong_address {
        candidate.zip(rival).map(|(read, rival)| Named {
            source: Some(rival.source),
            ..read
        })
    } else {
        candidate
    };
    let result = if candidate.is_none() {
        Err(EntryReason::NoLowerCopy)
    } else {
        verify_entry(at, expected, proposed)
    };
    EntryDecision {
        candidate,
        proposed,
        expected,
        rival,
        rival_successor: rival.map(|origin| at.tokens[origin.source + 1]),
        result,
    }
}

pub(super) fn verify_entry(
    at: &Place<'_>,
    expected: Option<ValueOrigin>,
    proposed: Option<Named>,
) -> Result<(Named, ValueOrigin), EntryReason> {
    let expected = expected.ok_or(EntryReason::MissingOrAmbiguousOrigin)?;
    match proposed {
        None => Err(EntryReason::NoDistinctRival),
        Some(read) if read.source != Some(expected.source) => Err(EntryReason::AddressMismatch),
        Some(read) if !physical_read(at, read) => Err(EntryReason::UnverifiedCopy),
        Some(read) => Ok((read, expected)),
    }
}

pub(super) fn read_observation(read: Named) -> Value {
    json!({ "token": read.token, "source": read.source, "entry": saved::entry_fields(read.by) })
}

impl Witness {
    fn observation(self) -> Value {
        json!({
            "read": read_observation(self.read),
            "before": self.before,
            "history": self.history.map(|word| format!("{word:032x}")),
        })
    }
}

impl Step {
    pub(super) fn observe(&self, step: &mut Value) {
        step["effective_read"] = json!(self.read.map(read_observation));
        step["home_entry"] = json!(self.entry.as_ref().map(|entry| {
            let reason = entry.result.err();
            let rival = entry
                .rival
                .zip(entry.rival_successor)
                .map(|(origin, token)| {
                    json!({
                        "source": origin.source, "period": origin.period,
                        "successor_source": origin.source + 1, "successor": token,
                    })
                });
            json!({
                "decision": if reason.is_none() { "admitted" } else { "refused" },
                "reason": reason,
                "candidate": entry.candidate.map(read_observation),
                "proposed": entry.proposed.map(read_observation),
                "fallback": self.native.map(read_observation),
                "expected": entry.expected.map(|origin| origin.source),
                "period": entry.expected.map(|origin| origin.period),
                "rival": rival,
            })
        }));
        step["retained_opening"] = json!(self.replay.as_ref().map(|event| {
            let action = match event.result {
                Ok(true) => "replayed",
                Ok(false) => "native",
                Err(_) => "refused",
            };
            json!({
                "action": action,
                "reason": event.result.err(),
                "index": event.index,
                "period": event.period,
                "read": read_observation(event.witness.read),
                "native": event.native.map(read_observation),
                "before": event.before,
                "history": event.history.map(|word| format!("{word:032x}")),
            })
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Asked, Form, HeldKey, HeldRow, Ladder, ReaderSelection, ReaderTurn};
    use super::super::{Result, ROW_RIGHT};
    use super::*;

    const EOS: u32 = 1;
    const PERIOD: u32 = 5;
    const QUESTION: u32 = 6;
    const JOB_OPENING: [u32; 3] = [19, 10, 11];
    const HOME_OPENING: [u32; 3] = [20, 22, 23];
    const SHARED_FIRST: u32 = 30;
    const JOB_NEXT: u32 = 31;
    const HOME_NEXT: u32 = 32;
    const OLD_VALUE: u32 = 50;
    const JOB: ValueOrigin = ValueOrigin {
        source: 10,
        period: 12,
    };
    const HOME: ValueOrigin = ValueOrigin {
        source: 16,
        period: 18,
    };
    const TAPE: [u32; 23] = [
        0,
        27,
        20,
        22,
        23,
        OLD_VALUE,
        PERIOD,
        17,
        10,
        11,
        SHARED_FIRST,
        JOB_NEXT,
        PERIOD,
        18,
        22,
        23,
        SHARED_FIRST,
        HOME_NEXT,
        PERIOD,
        27,
        10,
        34,
        QUESTION,
    ];
    const JOB_POINTER: Entry = Entry::Pointer {
        back: 2,
        ahead: 2,
        wide: false,
        before: 11,
    };
    const OLD_OPENING: Entry = Entry::Pointer {
        back: 3,
        ahead: 1,
        wide: false,
        before: 27,
    };
    const FAILED: Entry = Entry::Pointer {
        back: 3,
        ahead: 1,
        wide: false,
        before: 63,
    };

    fn user_turn() -> ReaderTurn {
        ReaderTurn {
            user_content: 7..TAPE.len(),
            period: PERIOD,
            other_sentence_ends: [QUESTION, 8],
        }
    }

    fn input(turn: &ReaderTurn) -> CursorInput<'_> {
        CursorInput {
            user_content: turn.user_content.clone(),
            period: turn.period,
            other_sentence_ends: &turn.other_sentence_ends,
        }
    }

    fn job_prefix() -> [u32; 6] {
        [
            JOB_OPENING[0],
            JOB_OPENING[1],
            JOB_OPENING[2],
            SHARED_FIRST,
            JOB_NEXT,
            PERIOD,
        ]
    }

    fn reader(stop: bool) -> Result<saved::Reader> {
        reader_on_tape(&TAPE, stop)
    }

    fn reader_on_tape(tape: &[u32], stop: bool) -> Result<saved::Reader> {
        reader_with_home_next(tape, stop, false)
    }

    fn reader_with_home_next(tape: &[u32], stop: bool, follow_note: bool) -> Result<saved::Reader> {
        let mut asked = Asked::new(64, 0, EOS);
        asked.seen.insert(Form::of(tape, 0, 0), 0);
        let mut history = History::default();
        let mut context = tape.to_vec();
        let mut last = None;
        let mut put = |at: &mut Asked, empty: bool, native: &[Entry], result, source| {
            let place = at.place(&at.stand, &context, tape.len(), last);
            let key = HeldKey {
                form: 0,
                history: history.address(),
                tail: history.tails(place.ahead()).0,
                empty,
            };
            let mut row = HeldRow::default();
            for (slot, &entry) in native.iter().enumerate() {
                row.entry[slot] = entry;
                row.count[slot] = ROW_RIGHT + (native.len() - slot) as u32;
            }
            at.rows.insert(key, row);
            if let Some(result) = result {
                context.push(result);
                history.push(result, source);
                last = source;
            }
        };
        for token in JOB_OPENING {
            put(&mut asked, false, &[Entry::Token(token)], Some(token), None);
        }
        put(
            &mut asked,
            false,
            &[JOB_POINTER],
            Some(SHARED_FIRST),
            Some(JOB.source),
        );
        put(
            &mut asked,
            false,
            &[JOB_POINTER],
            Some(JOB_NEXT),
            Some(JOB.source + 1),
        );
        put(
            &mut asked,
            false,
            &[Entry::Next],
            Some(PERIOD),
            Some(JOB.period),
        );
        let after_release = if stop { Entry::Token(EOS) } else { JOB_POINTER };
        put(&mut asked, true, &[after_release], None, None);
        put(
            &mut asked,
            false,
            &[OLD_OPENING],
            Some(HOME_OPENING[0]),
            Some(2),
        );
        put(
            &mut asked,
            false,
            &[Entry::Next],
            Some(HOME_OPENING[1]),
            Some(3),
        );
        put(
            &mut asked,
            false,
            &[Entry::Next],
            Some(HOME_OPENING[2]),
            Some(4),
        );
        // The best row's failed pointer causes a real retry even when Entry::Next
        // can still read the earlier assistant value from the slot below it.
        put(
            &mut asked,
            false,
            &[FAILED, Entry::Next],
            Some(SHARED_FIRST),
            Some(HOME.source),
        );
        put(
            &mut asked,
            false,
            &[Entry::Token(40)],
            Some(HOME_NEXT),
            Some(HOME.source + 1),
        );
        put(
            &mut asked,
            false,
            &[Entry::Token(41)],
            Some(PERIOD),
            Some(HOME.period),
        );
        if follow_note {
            // Native reads the current-user note. Only the development
            // selection reads the already generated first job token.
            put(
                &mut asked,
                false,
                &[Entry::Next],
                Some(JOB_OPENING[0]),
                Some(tape.len()),
            );
            for token in JOB_OPENING[1..].iter().copied() {
                put(&mut asked, false, &[Entry::Token(token)], Some(token), None);
            }
            put(
                &mut asked,
                false,
                &[JOB_POINTER],
                Some(SHARED_FIRST),
                Some(JOB.source),
            );
            put(
                &mut asked,
                false,
                &[Entry::Next],
                Some(JOB_NEXT),
                Some(JOB.source + 1),
            );
            put(
                &mut asked,
                false,
                &[Entry::Next],
                Some(PERIOD),
                Some(JOB.period),
            );
        }
        put(&mut asked, false, &[Entry::Token(EOS)], None, None);
        Ok(saved::Reader {
            vocabulary: 64,
            ladder: Ladder::new(64, 2, &[3])?,
            asked,
        })
    }

    fn selection(entry: bool, keep: bool, wrong: bool) -> ReaderSelection {
        ReaderSelection::QuestionRoleAndCursor.with_home_handoff(entry, keep, wrong)
    }

    #[test]
    #[cfg(feature = "home-release-dev")]
    fn ordinary_home_release_selects_once_on_the_first_and_returned_attempt() -> Result<()> {
        use super::super::{HomeActionPolicy, HomeWords};
        const STOP_NOTE: u32 = 52;
        const REPEAT_NOTE: u32 = 53;
        const UNKNOWN_NOTE: u32 = 54;
        const NEGATION_NOTE: u32 = 55;
        let tape = |note| {
            let split = HOME.period + 1;
            [&TAPE[..split], &[note, PERIOD], &TAPE[split..]].concat()
        };
        let stop_tape = tape(STOP_NOTE);
        let turn = ReaderTurn {
            user_content: user_turn().user_content.start..stop_tape.len(),
            ..user_turn()
        };
        let make_words = |tape: &[u32]| {
            HomeWords::from_tokens(
                turn.user_content.start,
                &tape[turn.user_content.clone()],
                |id| {
                    let text = match id {
                        PERIOD => ".",
                        QUESTION => "?",
                        10 => " job",
                        11 => " is",
                        17 => " My",
                        18 => " I",
                        22 => " live",
                        23 => " in",
                        27 => " What is my",
                        34 => " ",
                        SHARED_FIRST => " blue",
                        JOB_NEXT => " tracker",
                        HOME_NEXT => " park",
                        STOP_NOTE => " Please say where I live, then stop there",
                        REPEAT_NOTE => " After stating my residence, repeat my occupation",
                        UNKNOWN_NOTE => " Keep my records up to date",
                        NEGATION_NOTE => " Please mention where I live, then do not stop",
                        _ => " word",
                    };
                    text.as_bytes().to_vec()
                },
            )
            .unwrap()
        };
        let mut reader = reader_with_home_next(&stop_tape, false, true)?;
        reader.asked.seen.clear();
        reader
            .asked
            .seen
            .insert(Form::of(&stop_tape, HOME.period + 1, 1), 0);
        let image = reader.to_bytes(1).0;
        let loaded = saved::Reader::from_bytes(&image)?;
        assert_eq!(loaded.to_bytes(1).0, image);
        let stop_reply = [
            job_prefix().as_slice(),
            &HOME_OPENING,
            &[SHARED_FIRST, HOME_NEXT, PERIOD, EOS],
        ]
        .concat();
        let repeat_reply = [
            stop_reply.strip_suffix(&[EOS]).unwrap(),
            &job_prefix(),
            &[EOS],
        ]
        .concat();
        let release = 12;
        for (note, policy, expected) in [
            (STOP_NOTE, HomeActionPolicy::Wording, stop_reply.as_slice()),
            (
                REPEAT_NOTE,
                HomeActionPolicy::Wording,
                repeat_reply.as_slice(),
            ),
            (STOP_NOTE, HomeActionPolicy::Repeat, repeat_reply.as_slice()),
            (REPEAT_NOTE, HomeActionPolicy::Stop, stop_reply.as_slice()),
        ] {
            let tape = tape(note);
            let words = make_words(&tape);
            let run = |reader: &saved::Reader, trace| {
                reader.reply_with_home_source(
                    &tape,
                    24,
                    ReaderSelection::HomeRelease(policy),
                    trace,
                    Some(&turn),
                    Some(&words),
                )
            };
            let observed = run(&reader, true)?;
            let traced_replay = run(&loaded, true)?;
            let plain = run(&loaded, false)?;
            assert_eq!(observed.tokens, expected);
            assert_eq!(traced_replay.tokens, expected);
            assert_eq!(plain.tokens, expected);
            assert_eq!(observed.trace, traced_replay.trace);
            assert!(plain.trace.is_none());
            let trace = observed.trace.unwrap();
            for attempt in ["first", "retry"] {
                let steps = trace[attempt].as_array().unwrap();
                assert_eq!(
                    steps
                        .iter()
                        .map(|step| step["words"][22].as_u64().unwrap() as u32)
                        .collect::<Vec<_>>(),
                    expected
                );
                assert_eq!(
                    steps[release - 1]["ordinary_cursor"]["transition"],
                    "released"
                );
                let action = &steps[release]["home_release_action"];
                assert_eq!(action["decision"], "selected");
                assert_eq!(action["release"]["job"]["origin"], json!(JOB));
                assert_eq!(action["release"]["home"]["origin"], json!(HOME));
                assert_eq!(action["native"]["token"], note);
                let physical_native = if action["native"]["source"].is_null() {
                    &action["native_copy_source"]
                } else {
                    &action["native"]["source"]
                };
                assert_eq!(*physical_native, HOME.period + 1);
                assert_eq!(action["selected"], steps[release]["effective_read"]);
                if expected[release] == EOS {
                    assert_eq!(action["action"], "stop");
                    assert_eq!(action["provenance"]["kind"], "carried_reader_eos");
                } else {
                    assert_eq!(action["action"], "repeat");
                    assert_eq!(
                        action["provenance"]["kind"],
                        "current_attempt_generated_job_opening"
                    );
                    assert_eq!(action["selected"]["source"], tape.len());
                    assert_eq!(steps[release]["words"][21], tape.len());
                    assert!(steps[release + 1..]
                        .iter()
                        .all(|step| step.get("home_release_action").is_none()));
                }
                if policy == HomeActionPolicy::Wording {
                    assert_eq!(action["intent"]["provenance"], "current_user_wording");
                    assert_eq!(
                        action["intent"]["cue"]["span"]["tokens"]["start"],
                        HOME.period + 1
                    );
                }
            }
        }

        for note in [UNKNOWN_NOTE, NEGATION_NOTE] {
            let tape = tape(note);
            let words = make_words(&tape);
            let native =
                loaded.reply_on_turn(&tape, 24, selection(true, true, false), true, Some(&turn));
            let candidate = loaded.reply_with_home_source(
                &tape,
                24,
                ReaderSelection::HomeRelease(HomeActionPolicy::Wording),
                true,
                Some(&turn),
                Some(&words),
            )?;
            assert_eq!(native.tokens, candidate.tokens);
            let trace = candidate.trace.unwrap();
            for attempt in ["first", "retry"] {
                let step = &trace[attempt][release];
                let decision = &step["home_release_action"];
                assert_eq!(decision["decision"], "abstained");
                assert!(decision["selected"].is_null());
                assert_eq!(step["effective_read"], decision["native"]);
            }
        }
        assert!(saved::entry_of(saved::entry_fields(Entry::PriorOpening), 64).is_err());
        Ok(())
    }

    #[test]
    fn home_release_requires_the_feature_and_exact_turn_metadata() -> Result<()> {
        use super::super::{HomeActionPolicy, HomeWords};
        let reader = reader(false)?;
        let turn = user_turn();
        #[cfg(not(feature = "home-release-dev"))]
        assert!(HomeWords::from_tokens(
            turn.user_content.start,
            &TAPE[turn.user_content.clone()],
            |_| { panic!("stock reader must never decode action metadata") }
        )
        .is_none());
        #[cfg(feature = "home-release-dev")]
        let (stale, moved, bound) = {
            let content = &TAPE[turn.user_content.clone()];
            let words = |start, ids: &[u32]| {
                HomeWords::from_tokens(start, ids, |id| vec![b'a' + id as u8 % 26]).unwrap()
            };
            let mut changed = content.to_vec();
            changed[0] += 1;
            (
                words(turn.user_content.start, &changed),
                words(turn.user_content.start - 1, content),
                words(turn.user_content.start, content),
            )
        };
        let development = cfg!(feature = "home-release-dev");
        let reason = if development {
            "missing_home_source"
        } else {
            "home_release_dev_disabled"
        };
        let native =
            reader.reply_on_turn(&TAPE, 16, selection(true, true, false), true, Some(&turn));
        for policy in [
            HomeActionPolicy::Wording,
            HomeActionPolicy::Stop,
            HomeActionPolicy::Repeat,
        ] {
            let requested = ReaderSelection::HomeRelease(policy);
            let run = |words| {
                reader.reply_with_home_source(&TAPE, 16, requested, true, Some(&turn), words)
            };
            let missing = run(None).unwrap_err();
            #[cfg(not(feature = "home-release-dev"))]
            assert!(missing.to_string().contains("home-release-dev"));
            #[cfg(feature = "home-release-dev")]
            {
                assert!(missing.to_string().contains("tokenizer metadata"));
                for invalid in [&stale, &moved] {
                    assert!(run(Some(invalid)).is_err());
                }
                assert!(run(Some(&bound)).is_ok());
            }
            let refused = reader.reply_on_turn(&TAPE, 16, requested, true, Some(&turn));
            assert!(refused.tokens.is_empty());
            let trace = refused.trace.unwrap();
            assert_eq!(trace["refusal"], reason);
            assert_eq!(trace["requested_selection"], json!(requested));
            assert!(trace.get("selection").is_none());
            let plain = reader.reply_on_turn(&TAPE, 16, requested, false, Some(&turn));
            assert!(plain.tokens.is_empty());
            assert!(plain.trace.is_none());
        }
        let again = reader.reply_with_home_source(
            &TAPE,
            16,
            selection(true, true, false),
            true,
            Some(&turn),
            None,
        )?;
        assert_eq!(again.tokens, native.tokens);
        assert_eq!(again.trace, native.trace);
        Ok(())
    }

    #[test]
    fn combined_ordinary_retry_replays_saved_reads_and_releases_current_value() -> Result<()> {
        let reader = reader(false)?;
        let image = reader.to_bytes(1).0;
        let loaded = saved::Reader::from_bytes(&image)?;
        assert_eq!(loaded.to_bytes(1).0, image);
        let run = |reader: &saved::Reader, entry, keep, wrong, observe| {
            reader.reply_on_turn(
                &TAPE,
                16,
                selection(entry, keep, wrong),
                observe,
                Some(&user_turn()),
            )
        };
        let combined = run(&reader, true, true, false, true);
        let replay = run(&loaded, true, true, false, true);
        let plain = run(&loaded, true, true, false, false);
        assert_eq!(
            combined.tokens,
            [
                job_prefix().as_slice(),
                &HOME_OPENING,
                &[SHARED_FIRST, HOME_NEXT, PERIOD, EOS],
            ]
            .concat()
        );
        assert_eq!(replay.tokens, plain.tokens);
        assert_eq!(combined.tokens, replay.tokens);
        assert_eq!(combined.trace, replay.trace);
        assert!(plain.trace.is_none());
        let trace = combined.trace.unwrap();
        let checkpoint = &trace["home_handoff"]["checkpoint"];
        assert_eq!(checkpoint["prefix"], json!(job_prefix()));
        assert_eq!(checkpoint["period"], JOB.period);
        assert_eq!(trace["home_handoff"]["retry"]["action"], "complete");
        assert_eq!(trace["retry"][6]["retained_opening"]["action"], "replayed");
        assert_eq!(
            trace["retry"][6]["retained_opening"]["native"]["source"],
            JOB.source
        );
        for (offset, source) in (2..=4).enumerate() {
            let step = &trace["retry"][6 + offset];
            assert_eq!(step["effective_read"]["source"], source);
            assert_eq!(step["words"][21], source);
            assert_eq!(step["words"][22], HOME_OPENING[offset]);
            assert_eq!(
                step["retained_opening"]["read"],
                checkpoint["opening"][offset]["read"]
            );
        }
        for attempt in ["first", "retry"] {
            let steps = &trace[attempt];
            assert_eq!(steps[9]["home_entry"]["decision"], "admitted");
            assert_eq!(steps[9]["effective_read"]["source"], HOME.source);
            assert_eq!(steps[9]["ordinary_cursor"]["transition"], "acquired");
            assert_eq!(steps[10]["effective_read"]["source"], HOME.source + 1);
            assert_eq!(steps[11]["effective_read"]["source"], HOME.period);
            assert_eq!(steps[11]["ordinary_cursor"]["transition"], "released");
        }

        let entry_only = run(&loaded, true, false, false, true).trace.unwrap();
        assert_eq!(entry_only["first"][9]["home_entry"]["decision"], "admitted");
        assert_eq!(
            entry_only["retry"][6]["effective_read"]["source"],
            JOB.source
        );
        assert!(entry_only["home_handoff"]["checkpoint"].is_null());

        let keep_only = run(&loaded, false, true, false, true).trace.unwrap();
        assert_eq!(
            keep_only["retry"][6]["retained_opening"]["action"],
            "replayed"
        );
        assert_eq!(keep_only["retry"][9]["effective_read"]["token"], OLD_VALUE);
        assert!(keep_only["retry"][9]["home_entry"].is_null());

        let wrong = run(&loaded, false, true, true, true).trace.unwrap();
        for attempt in ["first", "retry"] {
            let step = &wrong[attempt][9];
            assert_eq!(step["home_entry"]["decision"], "refused");
            assert_eq!(step["home_entry"]["reason"], "address_mismatch");
            assert_eq!(step["home_entry"]["candidate"]["token"], SHARED_FIRST);
            assert_eq!(step["home_entry"]["proposed"]["token"], SHARED_FIRST);
            assert_eq!(step["home_entry"]["candidate"]["source"], HOME.source);
            assert_eq!(step["home_entry"]["proposed"]["source"], JOB.source);
            assert_eq!(step["home_entry"]["rival"]["successor"], JOB_NEXT);
            assert_eq!(step["effective_read"]["token"], OLD_VALUE);
            assert_eq!(step["effective_read"]["source"], 5);
            assert_eq!(step["ordinary_cursor"]["transition"], "idle");
        }
        let previous = run(&loaded, false, false, false, true).trace.unwrap();
        assert!(previous["home_handoff"].is_null());
        assert!(previous["first"][9]["effective_read"].is_null());
        Ok(())
    }

    #[test]
    fn ordinary_retry_keeps_native_eos_at_verified_original_period() -> Result<()> {
        let reader = reader(true)?;
        let baseline = reader.reply_on_turn(
            &TAPE,
            16,
            selection(false, false, false),
            true,
            Some(&user_turn()),
        );
        let candidate = reader.reply_on_turn(
            &TAPE,
            16,
            selection(true, true, false),
            true,
            Some(&user_turn()),
        );
        assert_eq!(candidate.tokens, [job_prefix().as_slice(), &[EOS]].concat());
        assert_eq!(candidate.tokens, baseline.tokens);
        let trace = candidate.trace.unwrap();
        assert_eq!(trace["retry"][5]["effective_read"]["source"], JOB.period);
        assert_eq!(trace["retry"][6]["effective_read"]["token"], EOS);
        assert_eq!(
            trace["retry"][6]["retained_opening"]["reason"],
            "native_stop"
        );
        assert_eq!(trace["home_handoff"]["retry"]["reason"], "native_stop");
        assert_eq!(trace["retry"].as_array().unwrap().len(), 7);
        Ok(())
    }

    #[test]
    fn third_witness_seals_before_a_later_wrong_copy_with_or_without_entry() -> Result<()> {
        // A newer interrogative pair wins the lower exact copy. The original
        // period-terminated declaration is still the unique eligible binding.
        let decoy_start = HOME.period + 1;
        let tape = [
            &TAPE[..decoy_start],
            &[HOME_OPENING[1], HOME_OPENING[2], 51, QUESTION],
            &TAPE[decoy_start..],
        ]
        .concat();
        let turn = ReaderTurn {
            user_content: user_turn().user_content.start..tape.len(),
            ..user_turn()
        };
        let reader = reader_on_tape(&tape, false)?;
        let (bytes, _) = reader.to_bytes(1);
        let reader = saved::Reader::from_bytes(&bytes)?;
        let run = |cap, selection, observe| {
            reader.reply_on_turn(&tape, cap, selection, observe, Some(&turn))
        };
        let opening_end = job_prefix().len() + HOME_OPENING.len();
        let binding = json!({
            "ordered_pair": HOME_OPENING[1..],
            "expected_value_source": HOME.source,
            "period": HOME.period
        });
        let mut checkpoint = None;
        for entry in [false, true] {
            let mode = selection(entry, true, false);
            let capped = run(opening_end, mode, true);
            assert_eq!(
                capped.tokens,
                [job_prefix().as_slice(), &HOME_OPENING].concat()
            );
            let trace = capped.trace.unwrap();
            assert_eq!(trace["first"].as_array().unwrap().len(), opening_end);
            assert!(trace["retry"].is_null());
            let capped_checkpoint = &trace["home_handoff"]["checkpoint"];
            assert_eq!(capped_checkpoint["declaration_binding"], binding);
            assert!(capped_checkpoint["value_entry"].is_null());
            for (offset, source) in (2..=4).enumerate() {
                assert_eq!(
                    capped_checkpoint["opening"][offset]["read"]["source"],
                    source
                );
            }
            let full = run(16, mode, true);
            assert_eq!(full.tokens, run(16, mode, false).tokens);
            let trace = full.trace.unwrap();
            assert_eq!(&trace["home_handoff"]["checkpoint"], capped_checkpoint);
            assert_eq!(trace["home_handoff"]["retry"]["action"], "complete");
            assert_eq!(
                trace["retry"][job_prefix().len()]["retained_opening"]["action"],
                "replayed"
            );
            let later = &trace["first"][opening_end];
            assert_eq!(later["ladder"]["copy"]["source"], decoy_start + 2);
            assert_eq!(later["ladder"]["copy"]["token"], 51);
            assert_eq!(later["effective_read"]["token"], OLD_VALUE);
            if entry {
                assert_eq!(later["home_entry"]["reason"], "address_mismatch");
            } else {
                assert!(later["home_entry"].is_null());
            }
            if let Some(expected) = checkpoint.replace(capped_checkpoint.clone()) {
                assert_eq!(*capped_checkpoint, expected);
            }
        }

        let default = run(16, ReaderSelection::Saved, false);
        assert_eq!(default.tokens, reader.reply(&tape, 16));
        let default_traced = run(16, ReaderSelection::Saved, true);
        assert_eq!(default_traced.tokens, default.tokens);
        assert!(default_traced.trace.unwrap()["home_handoff"].is_null());
        let legacy = run(16, ReaderSelection::QuestionRoleAndCursor, true);
        let all_off = run(16, selection(false, false, false), true);
        assert_eq!(legacy.tokens, all_off.tokens);
        assert_eq!(legacy.trace, all_off.trace);
        Ok(())
    }

    #[test]
    fn retry_rejects_prefix_difference_and_revalidates_each_carried_address() {
        let asked = Asked::new(64, 0, EOS);
        let mut prefix = TAPE.to_vec();
        prefix.extend(job_prefix());
        let history = History::default();
        let make = |prefix: &[u32]| {
            let first = OLD_OPENING
                .name(&asked.place(&asked.stand, prefix, TAPE.len(), Some(JOB.period)))
                .unwrap();
            let reads = [
                Witness {
                    read: first,
                    before: Some(JOB.period),
                    history: history.address(),
                },
                Witness {
                    read: Named {
                        token: HOME_OPENING[1],
                        source: Some(3),
                        by: Entry::Next,
                    },
                    before: Some(2),
                    history: history.address(),
                },
                Witness {
                    read: Named {
                        token: HOME_OPENING[2],
                        source: Some(4),
                        by: Entry::Next,
                    },
                    before: Some(3),
                    history: history.address(),
                },
            ];
            let mut handoff = Handoff::new(Policy::new(false, true, false));
            handoff.checkpoint = Some(Checkpoint {
                origin: JOB,
                prefix_len: job_prefix().len(),
                reads,
                declaration: HOME,
            });
            handoff.begin_retry(job_prefix().to_vec());
            handoff.released = Some(JOB);
            handoff
        };
        let mut mismatch = make(&prefix);
        prefix[TAPE.len()] += 1;
        let at = asked.place(&asked.stand, &prefix, TAPE.len(), Some(JOB.period));
        assert_eq!(
            mismatch
                .replay_step(&at, &history, EOS, JOB_POINTER.name(&at), true)
                .unwrap()
                .result,
            Err(ReplayReason::PrefixMismatch),
        );
        prefix[TAPE.len()] -= 1;
        let mut handoff = make(&prefix);
        let at = asked.place(&asked.stand, &prefix, TAPE.len(), Some(JOB.period));
        let replay = handoff
            .replay_step(&at, &history, EOS, JOB_POINTER.name(&at), true)
            .unwrap();
        assert_eq!(replay.result, Ok(true));
        prefix.push(replay.witness.read.token);
        let at = asked.place(&asked.stand, &prefix, TAPE.len(), Some(5));
        assert_eq!(
            handoff
                .replay_step(&at, &history, EOS, Entry::Token(40).name(&at), true)
                .unwrap()
                .result,
            Err(ReplayReason::UnverifiedOpening),
        );
        let mut corrupt = make(&prefix);
        corrupt.checkpoint.as_mut().unwrap().reads[0].read.source = Some(7);
        let at = asked.place(
            &asked.stand,
            &prefix[..prefix.len() - 1],
            TAPE.len(),
            Some(JOB.period),
        );
        assert_eq!(
            corrupt
                .replay_step(&at, &history, EOS, JOB_POINTER.name(&at), true)
                .unwrap()
                .result,
            Err(ReplayReason::UnverifiedOpening),
        );
    }

    #[test]
    fn equal_spelling_fallback_holds_no_cursor_authority_after_rival_refusal() {
        let asked = Asked::new(64, 0, EOS);
        let mut prefix = TAPE.to_vec();
        prefix.extend(job_prefix());
        prefix.extend(HOME_OPENING);
        let at = asked.place(&asked.stand, &prefix, TAPE.len(), Some(4));
        let native = Entry::Copy.name(&at);
        let turn = user_turn();
        let mut handoff = Handoff::new(Policy::new(true, false, true));
        handoff.released = Some(JOB);
        let mut cursor = ValueCursor::default();
        let step = handoff.step(
            &mut cursor,
            &input(&turn),
            &at,
            &History::default(),
            EOS,
            native,
            CursorEvent::Idle,
        );
        assert_eq!(step.read, native);
        assert_eq!(step.cursor, CursorEvent::Idle);
        let mut trace = json!({});
        step.observe(&mut trace);
        assert_eq!(trace["home_entry"]["reason"], "address_mismatch");
        assert_eq!(trace["home_entry"]["proposed"]["source"], JOB.source);
        assert_eq!(trace["home_entry"]["fallback"]["source"], HOME.source);
        assert_eq!(trace["effective_read"]["source"], HOME.source);
        assert_eq!(
            cursor.step(&input(&turn), &at, None, false),
            (None, CursorEvent::Idle)
        );
    }

    #[test]
    fn a_live_copy_needs_one_period_terminated_current_user_origin() {
        let asked = Asked::new(64, 0, EOS);
        let mut prefix = TAPE.to_vec();
        prefix.extend(job_prefix());
        prefix.extend(HOME_OPENING);
        let turn = user_turn();
        let input = input(&turn);
        let entry = |prefix: &[u32]| {
            let at = asked.place(&asked.stand, prefix, TAPE.len(), Some(4));
            entry_decision(
                &input,
                &at,
                [HOME_OPENING[1], HOME_OPENING[2]],
                Some(JOB),
                false,
            )
        };
        let good = entry(&prefix);
        assert!(matches!(good.result, Ok((_, HOME))));

        prefix[JOB.source - 2..JOB.source].copy_from_slice(&HOME_OPENING[1..]);
        let duplicate = entry(&prefix);
        assert_eq!(duplicate.candidate, good.candidate);
        assert!(matches!(
            duplicate.result,
            Err(EntryReason::MissingOrAmbiguousOrigin)
        ));

        prefix[JOB.source - 2..JOB.source].copy_from_slice(&JOB_OPENING[1..]);
        prefix[HOME.period] = QUESTION;
        let wrong_punctuation = entry(&prefix);
        assert_eq!(wrong_punctuation.candidate, good.candidate);
        assert!(matches!(
            wrong_punctuation.result,
            Err(EntryReason::MissingOrAmbiguousOrigin)
        ));
    }
}
