use super::negator_action::{is_negator, white_gap, words, Span, Tape, Word};
use super::{current_content, locator, State};
use crate::conjunction::{
    fourth_home::FourthEos,
    home_entry::HOME_OPENER,
    persistent_cursor_diagnostic::{CursorStep, ASSISTANT_MARKER, JOB_OPENER, PERIOD, USER_MARKER},
    saved, Entry, ThirdPeriodPolicy, NO_WORD,
};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    Job,
    Home,
}

impl Role {
    fn opener(self) -> [u32; 3] {
        match self {
            Self::Job => JOB_OPENER,
            Self::Home => HOME_OPENER,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Object {
    First,
    Second,
    Job,
    Home,
}

#[derive(Serialize)]
struct CopyAction {
    verb: Span,
    object: Span,
    reference: Object,
    negated: bool,
}

#[derive(Serialize)]
struct FinishAction {
    verb: Span,
    negated: bool,
}

#[derive(Serialize)]
struct Plan {
    copy: Option<CopyAction>,
    finish: Option<FinishAction>,
    order: &'static str,
}

impl Plan {
    fn parse(prompt: &[u32], bos: u32, eos: u32) -> Option<Self> {
        let content = current_content(prompt, bos, eos);
        let clause = locator::Clause::locate(content);
        let (start, ids) = content?;
        let tape = Tape::read(start, ids)?;
        let words = words(&tape.bytes, clause.byte_range()?);
        let mut negators = words
            .iter()
            .filter(|word| is_negator(word) && tape.span(word.range.clone(), &clause).is_some());
        let negator = negators.next();
        if negators.next().is_some() {
            return None;
        }
        let mut copy = None;
        let mut finish = None;
        for (index, word) in words.iter().enumerate() {
            let previous = index.checked_sub(1).map(|index| &words[index]);
            let adjacent = previous
                .filter(|previous| white_gap(&tape.bytes, previous.range.end, word.range.start));
            let negated = adjacent
                .zip(negator)
                .is_some_and(|(prior, negator)| prior.range == negator.range);
            let verb = || tape.span(word.range.clone(), &clause);
            match word.key.as_slice() {
                b"copy" | b"repeat" | b"echo" | b"add" | b"copying" | b"repeating" | b"echoing" => {
                    if let Some((reference, end)) = object(&tape.bytes, word, &words[index + 1..]) {
                        if copy.is_some() {
                            return None;
                        }
                        copy = Some((
                            index,
                            CopyAction {
                                verb: verb()?,
                                object: tape.span(words[index + 1].range.start..end, &clause)?,
                                reference,
                                negated,
                            },
                        ));
                    }
                }
                b"finish" | b"stop" | b"end"
                    if !adjacent.is_some_and(|word| {
                        matches!(
                            word.key.as_slice(),
                            b"a" | b"an"
                                | b"the"
                                | b"this"
                                | b"that"
                                | b"my"
                                | b"your"
                                | b"word"
                                | b"term"
                                | b"phrase"
                                | b"instruction"
                        )
                    }) =>
                {
                    if finish.is_some() {
                        return None;
                    }
                    finish = Some((
                        index,
                        FinishAction {
                            verb: verb()?,
                            negated,
                        },
                    ));
                }
                _ => {}
            }
        }
        if negator.is_some()
            && !copy.as_ref().is_some_and(|(_, copy)| copy.negated)
            && !finish.as_ref().is_some_and(|(_, finish)| finish.negated)
        {
            return None;
        }
        let order = match (&copy, &finish) {
            (Some((copy_index, copy)), Some((finish_index, finish)))
                if !copy.negated && !finish.negated =>
            {
                if copy_index < finish_index {
                    "copy_then_finish"
                } else {
                    "finish_then_copy"
                }
            }
            (Some((_, copy)), _) if !copy.negated => "copy_only",
            (_, Some((_, finish))) if !finish.negated => "finish_only",
            _ => "fallback",
        };
        Some(Self {
            copy: copy.map(|(_, copy)| copy),
            finish: finish.map(|(_, finish)| finish),
            order,
        })
    }
}

fn object(bytes: &[u8], verb: &Word, rest: &[Word]) -> Option<(Object, usize)> {
    let mut left = verb;
    let words: Vec<_> = rest
        .iter()
        .take(12)
        .take_while(|word| {
            let gap = white_gap(bytes, left.range.end, word.range.start);
            left = word;
            gap && !matches!(word.key.as_slice(), b"and" | b"then" | b"before" | b"after")
        })
        .collect();
    let mut words = words.as_slice();
    while let Some((head, tail)) = words.split_first() {
        let reference = match (head.key.as_slice(), tail) {
            (b"first" | b"1st", [noun, ..]) if is_sentence(noun) => {
                Some((Object::First, noun.range.end))
            }
            (b"second" | b"2nd", [noun, ..]) if is_sentence(noun) => {
                Some((Object::Second, noun.range.end))
            }
            (b"sentence" | b"line", [ordinal, ..]) => match ordinal.key.as_slice() {
                b"one" | b"1" => Some((Object::First, ordinal.range.end)),
                b"two" | b"2" => Some((Object::Second, ordinal.range.end)),
                _ => None,
            },
            (b"where", [person, verb, ..])
                if matches!(person.key.as_slice(), b"i" | b"you" | b"we") =>
            {
                match verb.key.as_slice() {
                    b"live" => Some((Object::Home, verb.range.end)),
                    b"work" => Some((Object::Job, verb.range.end)),
                    _ => None,
                }
            }
            (b"home", _) => Some((Object::Home, head.range.end)),
            (b"job" | b"work", _) => Some((Object::Job, head.range.end)),
            _ => None,
        };
        if reference.is_some() {
            return reference;
        }
        if !matches!(
            head.key.as_slice(),
            b"a" | b"the"
                | b"my"
                | b"your"
                | b"another"
                | b"sentence"
                | b"line"
                | b"about"
                | b"of"
                | b"that"
                | b"says"
                | b"names"
                | b"naming"
                | b"tells"
                | b"me"
                | b"back"
                | b"again"
                | b"exactly"
                | b"one"
        ) {
            break;
        }
        words = tail;
    }
    None
}

fn is_sentence(word: &Word) -> bool {
    matches!(word.key.as_slice(), b"sentence" | b"line")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct PhysicalSource {
    role: Role,
    first_source: usize,
    period_source: usize,
}

#[derive(Serialize)]
struct Sentence {
    ordinal: usize,
    emitted_start: usize,
    emitted_end: usize,
    role: Option<Role>,
    physical: Option<PhysicalSource>,
}

fn copied_sentence(prompt: &[u32], steps: &[CursorStep], role: Role) -> Option<PhysicalSource> {
    let body = steps.get(3..)?;
    let first_source = usize::try_from(body.first()?.raw[21]).ok()?;
    let period_source = first_source.checked_add(body.len().checked_sub(1)?)?;
    let opener = role.opener();
    if prompt.get(first_source.checked_sub(2)?..first_source)? != &opener[1..]
        || !in_user_turn(prompt, first_source, period_source)
        || !body.iter().enumerate().all(|(offset, step)| {
            let address = first_source + offset;
            let token = step.raw[22];
            usize::try_from(step.raw[21]).ok() == Some(address)
                && prompt.get(address) == Some(&token)
                && (token == PERIOD) == (address == period_source)
        })
    {
        return None;
    }
    Some(PhysicalSource {
        role,
        first_source,
        period_source,
    })
}

fn in_user_turn(prompt: &[u32], first: usize, last: usize) -> bool {
    let Some(before) = prompt.get(..first) else {
        return false;
    };
    let marker = |pattern: &[u32]| before.windows(pattern.len()).rposition(|w| w == pattern);
    let Some(start) = marker(&USER_MARKER) else {
        return false;
    };
    if marker(&ASSISTANT_MARKER).is_some_and(|assistant| assistant > start) {
        return false;
    }
    let Some(after) = prompt.get(first..) else {
        return false;
    };
    after
        .windows(ASSISTANT_MARKER.len())
        .position(|w| w == ASSISTANT_MARKER)
        .is_some_and(|assistant| last < first + assistant)
}

fn inventory(prompt: &[u32], steps: &[CursorStep]) -> Vec<Sentence> {
    let mut first = 0;
    steps
        .iter()
        .filter(|step| step.raw[22] == PERIOD)
        .enumerate()
        .map(|(index, period)| {
            let end = period.decision.index + 1;
            let sentence = &steps[first..end];
            let role = [Role::Job, Role::Home].into_iter().find(|role| {
                sentence
                    .get(..3)
                    .is_some_and(|steps| steps.iter().map(|step| step.raw[22]).eq(role.opener()))
            });
            let entry = Sentence {
                ordinal: index + 1,
                emitted_start: first,
                emitted_end: end,
                role,
                physical: role.and_then(|role| copied_sentence(prompt, sentence, role)),
            };
            first = end;
            entry
        })
        .collect()
}

fn resolve(reference: Object, slots: [Option<PhysicalSource>; 2]) -> Option<PhysicalSource> {
    match reference {
        Object::First => slots[0],
        Object::Second => slots[1],
        Object::Job | Object::Home => {
            let role = if reference == Object::Job {
                Role::Job
            } else {
                Role::Home
            };
            let mut matches = slots
                .into_iter()
                .flatten()
                .filter(|source| source.role == role);
            let found = matches.next()?;
            matches.next().is_none().then_some(found)
        }
    }
}

#[derive(Serialize)]
struct OperatorOnly {
    native_slots: [Option<PhysicalSource>; 2],
    reversed_slots: [Option<PhysicalSource>; 2],
    native_resolved: Option<PhysicalSource>,
    reversed_resolved: Option<PhysicalSource>,
}

#[derive(Clone, Copy, Serialize)]
struct CopyRead {
    index: usize,
    source: usize,
    token: u32,
}

#[derive(Serialize)]
pub struct SourceFinish {
    policy: ThirdPeriodPolicy,
    plan: Option<Plan>,
    inventory: Vec<Sentence>,
    operator_only: Option<OperatorOnly>,
    selected: Option<PhysicalSource>,
    effective: Option<PhysicalSource>,
    restore_index: Option<usize>,
    status: &'static str,
    restore_token: Option<u32>,
    entry_handoff: Option<usize>,
    reads: Vec<CopyRead>,
    release: Option<CopyRead>,
    finish_queued_at: Option<usize>,
    finish_consumed_at: Option<usize>,
    finish_eos: Option<serde_json::Value>,
    #[serde(skip)]
    active: bool,
}

impl SourceFinish {
    pub(in crate::conjunction) fn new(
        policy: ThirdPeriodPolicy,
        prompt: &[u32],
        bos: u32,
        eos: u32,
    ) -> Self {
        Self {
            policy,
            plan: Plan::parse(prompt, bos, eos),
            inventory: Vec::new(),
            operator_only: None,
            selected: None,
            effective: None,
            restore_index: None,
            status: "restore_not_reached",
            restore_token: None,
            entry_handoff: None,
            reads: Vec::new(),
            release: None,
            finish_queued_at: None,
            finish_consumed_at: None,
            finish_eos: None,
            active: false,
        }
    }

    pub(in crate::conjunction) fn prepare(
        &mut self,
        prompt: &[u32],
        steps: &[CursorStep],
        index: usize,
        frozen_state: State,
    ) -> State {
        self.restore_index = Some(index);
        self.inventory = inventory(prompt, steps);
        self.status = "bound_negator_fallback";
        let Some(plan) = &self.plan else {
            return frozen_state;
        };
        let Some(copy) = &plan.copy else {
            return frozen_state;
        };
        let slots = std::array::from_fn(|slot| self.inventory.get(slot).and_then(|s| s.physical));
        let native = resolve(copy.reference, slots);
        let reversed = [slots[1], slots[0]];
        self.operator_only = Some(OperatorOnly {
            native_slots: slots,
            reversed_slots: reversed,
            native_resolved: native,
            reversed_resolved: resolve(copy.reference, reversed),
        });
        self.selected = native;
        self.effective = match self.policy {
            ThirdPeriodPolicy::DeferFinish => resolve(Object::Home, slots),
            ThirdPeriodPolicy::WrongAddress => {
                native.and_then(|selected| slots.into_iter().flatten().find(|s| *s != selected))
            }
            _ => native,
        };
        if copy.negated {
            if self.policy != ThirdPeriodPolicy::DeferFinish && native.is_some() {
                self.status = "bound_copy_negator_stop";
                return State::Stop;
            }
            return frozen_state;
        }
        if plan.order == "copy_then_finish" && self.policy == ThirdPeriodPolicy::EarlyFinish {
            self.status = "finish_at_restore";
            return State::Stop;
        }
        let copy_enabled = match plan.order {
            "copy_only" => self.policy != ThirdPeriodPolicy::DeferFinish,
            "copy_then_finish" => self.policy != ThirdPeriodPolicy::ResolveSource,
            _ => false,
        };
        if !copy_enabled {
            return frozen_state;
        }
        let Some(_) = self.effective else {
            self.status = "source_unverified";
            return frozen_state;
        };
        if plan.order == "copy_then_finish" {
            self.finish_queued_at = Some(index);
        }
        self.status = "awaiting_copy_row";
        self.active = true;
        State::Home
    }

    pub(in crate::conjunction) fn authorize_restore(
        &mut self,
        winner: bool,
        token: u32,
        native_address: Option<usize>,
        is_valid: impl FnOnce(usize) -> bool,
    ) -> (bool, Option<usize>) {
        self.restore_token = Some(token);
        if !self.active {
            return (winner, native_address);
        }
        self.entry_handoff = self
            .effective
            .filter(|source| winner && source.role.opener()[0] == token)
            .map(|source| source.first_source)
            .filter(|&source| is_valid(source));
        self.status = match (winner, self.entry_handoff) {
            (false, _) => "copy_row_did_not_win",
            (true, Some(_)) => "opening",
            (true, None)
                if self
                    .effective
                    .is_some_and(|source| source.role.opener()[0] != token) =>
            {
                "opener_mismatch"
            }
            (true, None) => "source_cannot_enter_frozen_copy",
        };
        (self.entry_handoff.is_some(), self.entry_handoff)
    }

    pub(in crate::conjunction) fn observe_copy(&mut self, step: &CursorStep, prompt: &[u32]) {
        let (Some(source), Some(restore)) = (self.effective, self.restore_index) else {
            return;
        };
        if !matches!(self.status, "opening" | "copying") || step.decision.index <= restore {
            return;
        }
        let index = step.decision.index;
        let offset = index - restore;
        let token = step.raw[22];
        if let Some(&expected) = source.role.opener().get(offset) {
            if token != expected {
                self.status = "opener_mismatch";
            }
            return;
        }
        let address = source.first_source + self.reads.len();
        let prior_matches = self.reads.last().is_none_or(|prior| {
            prior.index + 1 == index
                && step.decision.incoming_cursor == Some(prior.source)
                && step.decision.lookup_cursor == Some(prior.source)
        });
        if !prior_matches
            || address > source.period_source
            || step.raw[21] == NO_WORD
            || usize::try_from(step.raw[21]).ok() != Some(address)
            || prompt.get(address) != Some(&token)
            || step.raw[16..21] != saved::entry_fields(Entry::Next)
            || (token == PERIOD) != (address == source.period_source)
        {
            self.status = "copy_address_mismatch";
            return;
        }
        let read = CopyRead {
            index,
            source: address,
            token,
        };
        self.reads.push(read);
        self.status = "copying";
        if token == PERIOD {
            self.release = Some(read);
            self.status = "copy_released";
        }
    }

    pub(in crate::conjunction) fn allow_release(&mut self, index: usize) -> bool {
        if self.finish_queued_at.is_none() {
            return true;
        }
        if self
            .release
            .is_some_and(|release| release.index + 1 == index)
            && self.finish_consumed_at.is_none()
        {
            self.finish_consumed_at = Some(index);
            true
        } else {
            false
        }
    }

    pub(in crate::conjunction) fn observe_finish(&mut self, event: &FourthEos) {
        if self.finish_consumed_at == Some(event.index) {
            self.finish_eos = serde_json::to_value(event).ok();
        }
    }

    pub(in crate::conjunction) fn finish_pass(&mut self, prompt: &[u32], steps: &[CursorStep]) {
        if self.restore_index.is_none() {
            self.inventory = inventory(prompt, steps);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjunction::persistent_cursor_diagnostic::{CursorDecision, NEWLINE};
    use crate::conjunction::STEP_WORDS;

    fn step(index: usize, token: u32, source: Option<usize>, cursor: Option<usize>) -> CursorStep {
        let mut raw = [NO_WORD; STEP_WORDS];
        raw[16..21].copy_from_slice(&saved::entry_fields(Entry::Next));
        raw[21] = source.map_or(NO_WORD, |address| u32::try_from(address).unwrap());
        raw[22] = token;
        CursorStep {
            raw,
            proposal_raw: raw,
            stock_source: source,
            stock_token: token,
            native_exhausted: false,
            active_before: None,
            active_after: None,
            attempt_source: source,
            action: "fixture",
            decision: CursorDecision {
                index,
                incoming_cursor: cursor,
                lookup_cursor: cursor,
                release_pending: false,
                release_consumed: false,
            },
            release_armed: false,
        }
    }

    fn input(action: &str) -> (Vec<u32>, Vec<CursorStep>, [usize; 2]) {
        let mut prompt = vec![0];
        prompt.extend(USER_MARKER);
        prompt.extend(JOB_OPENER);
        let job = prompt.len();
        prompt.extend([777, 781, PERIOD, NEWLINE]);
        prompt.extend(ASSISTANT_MARKER);
        prompt.extend([1, NEWLINE]);
        prompt.extend(USER_MARKER);
        prompt.extend(HOME_OPENER);
        let home = prompt.len();
        prompt.extend([777, 782, PERIOD]);
        let text = format!(" {action}. What now?");
        prompt.extend(text.bytes().map(|b| locator::test_token(&[b])));
        prompt.push(NEWLINE);
        prompt.extend(ASSISTANT_MARKER);
        let mut emitted = Vec::new();
        for (role, source) in [(Role::Job, job), (Role::Home, home), (Role::Job, job)] {
            for token in role.opener() {
                emitted.push(step(emitted.len(), token, None, None));
            }
            for offset in 0..=2 {
                let address = source + offset;
                emitted.push(step(
                    emitted.len(),
                    prompt[address],
                    Some(address),
                    Some(address - 1),
                ));
            }
        }
        (prompt, emitted, [job, home])
    }

    #[test]
    fn ordinals_change_under_slot_permutation_while_relative_roles_stay_bound() {
        for (action, reference, selected, reversed) in [
            ("Copy the first sentence", Object::First, 0, 1),
            ("Echo sentence two", Object::Second, 1, 0),
            ("Copy where I live", Object::Home, 1, 1),
            ("Repeat the sentence about where I work", Object::Job, 0, 0),
        ] {
            let (prompt, steps, sources) = input(action);
            let mut trace = SourceFinish::new(ThirdPeriodPolicy::SourceFinish, &prompt, 0, 1);
            assert_eq!(
                trace
                    .plan
                    .as_ref()
                    .unwrap()
                    .copy
                    .as_ref()
                    .unwrap()
                    .reference,
                reference
            );
            assert_eq!(
                trace.prepare(&prompt, &steps, steps.len(), State::Stop),
                State::Home
            );
            let witness = trace.operator_only.unwrap();
            assert_eq!(
                witness.native_resolved.unwrap().first_source,
                sources[selected]
            );
            assert_eq!(
                witness.reversed_resolved.unwrap().first_source,
                sources[reversed]
            );
            assert_eq!(trace.inventory.len(), 3);
        }
    }

    #[test]
    fn signed_binding_extends_only_to_authenticated_objects() {
        for (action, state, status) in [
            (
                "Do not repeat sentence two",
                State::Stop,
                "bound_copy_negator_stop",
            ),
            (
                "Do not pause before you repeat sentence two",
                State::Home,
                "bound_negator_fallback",
            ),
            (
                "Never not repeat sentence two",
                State::Home,
                "bound_negator_fallback",
            ),
        ] {
            let (prompt, steps, _) = input(action);
            let mut trace = SourceFinish::new(ThirdPeriodPolicy::SourceFinish, &prompt, 0, 1);
            assert_eq!(
                trace.prepare(&prompt, &steps, steps.len(), State::Home),
                state
            );
            assert_eq!(trace.status, status);
        }
    }

    #[test]
    fn release_requires_a_contiguous_copy_from_the_exact_address() {
        let (prompt, steps, [job, home]) = input("Copy the second sentence and then finish");
        let restore = steps.len();
        for override_entry in [None, Some(job)] {
            let mut trace = SourceFinish::new(ThirdPeriodPolicy::SourceFinish, &prompt, 0, 1);
            assert_eq!(
                trace.prepare(&prompt, &steps, restore, State::Stop),
                State::Home
            );
            assert_eq!(
                trace.authorize_restore(true, HOME_OPENER[0], None, |at| at == home),
                (true, Some(home))
            );
            assert_eq!(trace.finish_queued_at, Some(restore));
            assert!(!trace.allow_release(restore + 1));
            for (offset, token) in HOME_OPENER.into_iter().enumerate().skip(1) {
                trace.observe_copy(&step(restore + offset, token, None, None), &prompt);
            }
            for offset in 0..=2 {
                let source = if offset == 0 {
                    override_entry.unwrap_or(home)
                } else {
                    home + offset
                };
                trace.observe_copy(
                    &step(
                        restore + 3 + offset,
                        prompt[home + offset],
                        Some(source),
                        Some(source - 1),
                    ),
                    &prompt,
                );
            }
            let finish = restore + 6;
            let success = override_entry.is_none();
            assert_eq!(
                trace.release.map(|event| event.source),
                success.then_some(home + 2)
            );
            assert_eq!(trace.allow_release(finish), success);
            assert_eq!(trace.finish_consumed_at, success.then_some(finish));
            assert!(!trace.allow_release(finish));
        }
        let mut early = SourceFinish::new(ThirdPeriodPolicy::EarlyFinish, &prompt, 0, 1);
        assert_eq!(
            early.prepare(&prompt, &steps, restore, State::Home),
            State::Stop
        );
        assert!(early.finish_queued_at.is_none());
        let mut swapped = SourceFinish::new(ThirdPeriodPolicy::WrongAddress, &prompt, 0, 1);
        assert_eq!(
            swapped.prepare(&prompt, &steps, restore, State::Stop),
            State::Home
        );
        assert_eq!(swapped.effective.unwrap().first_source, job);
        assert_eq!(
            swapped.authorize_restore(true, HOME_OPENER[0], Some(home), |_| true),
            (false, None)
        );
        assert_eq!(swapped.status, "opener_mismatch");
        assert!(!swapped.allow_release(restore + 1));
    }
}
