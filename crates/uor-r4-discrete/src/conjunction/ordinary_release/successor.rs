//! One development-only read after an emitted, authenticated repeat opening.

use super::{physical_read, read_observation, Action, Attempt, Boundary, CursorInput, Decision};
use crate::conjunction::{Entry, Named, Place};
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeatSuccessorPolicy {
    Native,
    Generated,
    WrongUser,
}

#[derive(Default)]
pub(super) enum SuccessorState {
    #[default]
    Idle,
    Armed(Opening),
    Consumed,
}

#[derive(Clone, Copy)]
pub(super) struct Opening {
    release: Boundary,
    read: Named,
    next: Option<u32>,
    repeated_at: usize,
}

#[derive(Clone, Copy)]
struct Proposal {
    anchor: usize,
    anchor_token: u32,
    read: Option<Named>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Refusal {
    InvalidAttemptPrefix,
    MissingGeneratedSuccessor,
    InvalidUserContent,
    NoUserRival,
    AmbiguousUserRival,
    MissingUserSuccessor,
    WrongAnchor,
    UnverifiedPhysicalRead,
}

pub(in crate::conjunction) struct Step {
    policy: RepeatSuccessorPolicy,
    opening: Opening,
    native: Option<Named>,
    proposed: Option<Proposal>,
    result: Result<Option<Named>, Refusal>,
    output: usize,
}

impl Attempt<'_> {
    pub(in crate::conjunction) fn witness_repeat_opening(
        &mut self,
        at: &Place<'_>,
        emitted: Named,
        decision: Option<&Decision<'_>>,
    ) {
        if self.prepared.successor.is_none() || !matches!(self.successor, SuccessorState::Idle) {
            return;
        }
        let Some(decision) = decision.filter(|decision| {
            decision.action == Some(Action::Repeat) && decision.selected() == Some(emitted)
        }) else {
            return;
        };
        if emitted.by != Entry::PriorOpening || !physical_read(at, emitted) {
            return;
        }
        let next = at.start.checked_add(1).and_then(|second| {
            at.tokens
                .get(second)
                .filter(|_| second < decision.boundary.job.generated_value)
                .copied()
        });
        self.successor = SuccessorState::Armed(Opening {
            release: decision.boundary,
            read: emitted,
            next,
            repeated_at: at.tokens.len(),
        });
    }

    pub(in crate::conjunction) fn successor(
        &mut self,
        at: &Place<'_>,
        input: &CursorInput<'_>,
        native: Option<Named>,
    ) -> Option<Step> {
        let policy = self.prepared.successor?;
        let SuccessorState::Armed(opening) = self.successor else {
            return None;
        };
        self.successor = SuccessorState::Consumed;

        let proposal = match policy {
            RepeatSuccessorPolicy::Native => Ok(None),
            RepeatSuccessorPolicy::Generated => Ok(Some(opening.generated(at))),
            RepeatSuccessorPolicy::WrongUser => opening.user_rival(at, input).map(Some),
        };
        let result = opening.verify(at).and_then(|next| {
            proposal?.map_or(Ok(None), |proposed| {
                opening.authenticate(at, proposed, next).map(Some)
            })
        });
        Some(Step {
            policy,
            opening,
            native,
            proposed: proposal.ok().flatten(),
            result,
            output: at.tokens.len(),
        })
    }
}

impl Opening {
    fn generated(self, at: &Place<'_>) -> Proposal {
        let read = at.start.checked_add(1).and_then(|source| {
            at.tokens.get(source).map(|&token| Named {
                source: Some(source),
                token,
                by: Entry::GeneratedNext,
            })
        });
        Proposal {
            anchor: at.start,
            anchor_token: self.read.token,
            read,
        }
    }

    fn user_rival(self, at: &Place<'_>, input: &CursorInput<'_>) -> Result<Proposal, Refusal> {
        let content = input.user_content.clone();
        let user = at
            .tokens
            .get(content.clone())
            .filter(|_| content.end <= at.start)
            .ok_or(Refusal::InvalidUserContent)?;
        let openers = user
            .iter()
            .enumerate()
            .filter_map(|(index, &token)| (token == self.read.token).then_some(index));
        let mut same_pair = openers.clone().filter(|&index| {
            self.next
                .is_some_and(|next| user.get(index + 1) == Some(&next))
        });
        let (first, second) = if let Some(first) = same_pair.next() {
            (Some(first), same_pair.next())
        } else {
            let mut openers = openers;
            (openers.next(), openers.next())
        };
        let first = first.ok_or(Refusal::NoUserRival)?;
        if second.is_some() {
            return Err(Refusal::AmbiguousUserRival);
        }
        let anchor = content.start + first;
        let read = user.get(first + 1).map(|&token| Named {
            source: Some(anchor + 1),
            token,
            by: Entry::GeneratedNext,
        });
        Ok(Proposal {
            anchor,
            anchor_token: user[first],
            read,
        })
    }

    fn verify(self, at: &Place<'_>) -> Result<u32, Refusal> {
        if at.start < at.floor
            || at.cursor != Some(at.start)
            || self.read.source != Some(at.start)
            || self.repeated_at.checked_add(1) != Some(at.tokens.len())
            || at.tokens.get(at.start) != Some(&self.read.token)
            || at.tokens.get(self.repeated_at) != Some(&self.read.token)
        {
            return Err(Refusal::InvalidAttemptPrefix);
        }
        let next = self.next.ok_or(Refusal::MissingGeneratedSuccessor)?;
        if at
            .start
            .checked_add(1)
            .and_then(|source| at.tokens.get(source))
            != Some(&next)
        {
            return Err(Refusal::InvalidAttemptPrefix);
        }
        Ok(next)
    }

    fn authenticate(self, at: &Place<'_>, proposed: Proposal, next: u32) -> Result<Named, Refusal> {
        let read = proposed.read.ok_or(Refusal::MissingUserSuccessor)?;
        if proposed.anchor != at.start {
            return Err(Refusal::WrongAnchor);
        }
        if proposed.anchor_token != self.read.token
            || read.by != Entry::GeneratedNext
            || read.token != next
            || !physical_read(at, read)
        {
            return Err(Refusal::UnverifiedPhysicalRead);
        }
        Ok(read)
    }
}

impl Step {
    pub(in crate::conjunction) fn selected(&self) -> Option<Named> {
        self.result.ok().flatten()
    }

    pub(in crate::conjunction) fn observe(&self, step: &mut Value) {
        let selected = self.selected();
        let emitted = selected.or(self.native);
        step["repeat_successor"] = json!({
            "policy": self.policy,
            "decision": match self.result {
                Ok(Some(_)) => "selected",
                Ok(None) => "native",
                Err(_) => "refused",
            },
            "reason": self.result.err(),
            "release": self.opening.release,
            "opener": read_observation(self.opening.read),
            "opener_output": self.opening.repeated_at,
            "generated_successor_token": self.opening.next,
            "proposed": self.proposed.map(|proposed| json!({
                "anchor": proposed.anchor,
                "anchor_token": proposed.anchor_token,
                "successor": proposed.read.map(read_observation),
            })),
            "native": self.native.map(read_observation),
            "selected": selected.map(read_observation),
            "emitted": emitted.map(read_observation),
            "output": self.output,
            "emitted_output": emitted.map(|_| self.output),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::{HomeActionPolicy, Prepared, Release, ValueOrigin};
    use super::*;
    use crate::conjunction::Asked;
    use std::ops::Range;

    const EOS: u32 = 1;
    const PERIOD: u32 = 5;
    const START: usize = 13;
    const REPEATED_AT: usize = 22;
    const TAPE: [u32; REPEATED_AT + 1] = [
        0, 13, 77, 13, 24, 10, 8, PERIOD, 48, 10, 31, PERIOD, 2, 13, 24, 10, 8, PERIOD, 48, 10, 31,
        PERIOD, 13,
    ];

    fn input(user_content: Range<usize>) -> CursorInput<'static> {
        CursorInput {
            user_content,
            period: PERIOD,
            other_sentence_ends: &[],
        }
    }

    fn action<'a>(attempt: &mut Attempt<'a>, at: &Place<'_>) -> Decision<'a> {
        attempt.boundary = Some(Boundary {
            job: Release {
                origin: ValueOrigin {
                    source: 6,
                    period: 7,
                },
                generated_value: 16,
                generated_period: 17,
            },
            home: Release {
                origin: ValueOrigin {
                    source: 10,
                    period: 11,
                },
                generated_value: 20,
                generated_period: 21,
            },
        });
        attempt.opening = Entry::Token(13).name(at);
        attempt.select(at, EOS, None).unwrap()
    }

    fn arm(attempt: &mut Attempt<'_>, asked: &Asked, tape: &[u32]) {
        let at = asked.place(&asked.stand, &tape[..REPEATED_AT], START, Some(11));
        let decision = action(attempt, &at);
        let emitted = decision.selected().unwrap();
        assert_eq!(emitted.source, Some(START));
        attempt.witness_repeat_opening(&at, emitted, Some(&decision));
    }

    #[test]
    fn emitted_authenticated_repeat_reads_the_exact_second_token_once() {
        let asked = Asked::new(64, 0, EOS);
        let prepared = Prepared::new(HomeActionPolicy::Repeat, None)
            .with_successor(RepeatSuccessorPolicy::Generated);
        let mut attempt = Attempt::new(&prepared);
        let input = input(1..12);
        let at = asked.place(&asked.stand, &TAPE, START, Some(START));
        assert!(attempt.successor(&at, &input, None).is_none());

        arm(&mut attempt, &asked, &TAPE);
        let step = attempt.successor(&at, &input, None).unwrap();
        let read = step.selected().unwrap();
        assert_eq!(
            (read.token, read.source, read.by),
            (24, Some(14), Entry::GeneratedNext)
        );
        assert!(physical_read(&at, read));
        assert_eq!(Entry::Next.name(&at), None);
        assert!(attempt.successor(&at, &input, None).is_none());

        let mut observed = json!({});
        step.observe(&mut observed);
        let evidence = &observed["repeat_successor"];
        assert_eq!(evidence["decision"], "selected");
        assert_eq!(evidence["release"]["job"]["origin"]["source"], 6);
        assert_eq!(evidence["opener"]["source"], START);
        assert_eq!(evidence["opener_output"], REPEATED_AT);
        assert_eq!(evidence["emitted"]["source"], 14);
        assert_eq!(evidence["emitted_output"], REPEATED_AT + 1);
    }

    #[test]
    fn default_and_native_do_not_replace_the_frozen_read() {
        let asked = Asked::new(64, 0, EOS);
        let input = input(1..12);
        let at = asked.place(&asked.stand, &TAPE, START, Some(START));
        let native = Entry::Token(42).name(&at);
        let prepared = Prepared::new(HomeActionPolicy::Repeat, None);
        let mut attempt = Attempt::new(&prepared);
        arm(&mut attempt, &asked, &TAPE);
        assert!(attempt.successor(&at, &input, native).is_none());

        let native_prepared = prepared.with_successor(RepeatSuccessorPolicy::Native);
        let mut attempt = Attempt::new(&native_prepared);
        arm(&mut attempt, &asked, &TAPE);
        let step = attempt.successor(&at, &input, native).unwrap();
        assert_eq!(step.result, Ok(None));
        let mut observed = json!({});
        step.observe(&mut observed);
        let evidence = &observed["repeat_successor"];
        assert_eq!(evidence["decision"], "native");
        assert_eq!(evidence["emitted"], evidence["native"]);
        assert!(evidence["selected"].is_null());
    }

    #[test]
    fn equal_user_pair_is_proposed_but_the_shared_check_refuses_its_address() {
        let asked = Asked::new(64, 0, EOS);
        let prepared = Prepared::new(HomeActionPolicy::Repeat, None)
            .with_successor(RepeatSuccessorPolicy::WrongUser);
        let mut attempt = Attempt::new(&prepared);
        arm(&mut attempt, &asked, &TAPE);
        let at = asked.place(&asked.stand, &TAPE, START, Some(START));
        let step = attempt.successor(&at, &input(1..12), None).unwrap();
        assert_eq!(step.result, Err(Refusal::WrongAnchor));
        assert!(step.selected().is_none());
        let mut observed = json!({});
        step.observe(&mut observed);
        let evidence = &observed["repeat_successor"];
        assert_eq!(evidence["decision"], "refused");
        assert_eq!(evidence["reason"], "wrong_anchor");
        assert_eq!(evidence["proposed"]["anchor"], 3);
        assert_eq!(
            evidence["proposed"]["anchor_token"],
            evidence["opener"]["token"]
        );
        assert_eq!(evidence["proposed"]["successor"]["source"], 4);
        assert_eq!(
            evidence["proposed"]["successor"]["token"],
            evidence["generated_successor_token"]
        );
        assert!(evidence["emitted"].is_null());
        assert!(evidence["emitted_output"].is_null());
    }

    #[test]
    fn rival_must_be_unique_and_cannot_read_across_the_user_range() {
        let asked = Asked::new(64, 0, EOS);
        let prepared = Prepared::new(HomeActionPolicy::Repeat, None)
            .with_successor(RepeatSuccessorPolicy::WrongUser);
        let mut duplicate = TAPE;
        duplicate[2] = 24;
        for (tape, range, reason, source) in [
            (&TAPE, 1..3, Refusal::WrongAnchor, Some(2)),
            (&TAPE, 3..4, Refusal::MissingUserSuccessor, None),
            (&TAPE, 5..12, Refusal::NoUserRival, None),
            (&duplicate, 1..12, Refusal::AmbiguousUserRival, None),
            (&TAPE, 1..14, Refusal::InvalidUserContent, None),
        ] {
            let mut attempt = Attempt::new(&prepared);
            arm(&mut attempt, &asked, tape);
            let at = asked.place(&asked.stand, tape, START, Some(START));
            let native = Entry::Token(42).name(&at);
            let step = attempt.successor(&at, &input(range), native).unwrap();
            assert_eq!(step.result, Err(reason));
            assert_eq!(
                step.proposed.and_then(|proposal| proposal.read?.source),
                source
            );
            let mut observed = json!({});
            step.observe(&mut observed);
            let evidence = &observed["repeat_successor"];
            assert_eq!(evidence["emitted"], evidence["native"]);
        }
    }

    #[test]
    fn equal_opening_id_without_the_selected_physical_read_never_arms() {
        let asked = Asked::new(64, 0, EOS);
        let prepared = Prepared::new(HomeActionPolicy::Repeat, None)
            .with_successor(RepeatSuccessorPolicy::Generated);
        let before = asked.place(&asked.stand, &TAPE[..REPEATED_AT], START, Some(11));
        let after = asked.place(&asked.stand, &TAPE, START, Some(START));
        let mut attempt = Attempt::new(&prepared);
        let decision = action(&mut attempt, &before);
        let read = decision.selected().unwrap();
        attempt.witness_repeat_opening(&before, read, None);
        attempt.witness_repeat_opening(
            &before,
            Named {
                source: Some(3),
                ..read
            },
            Some(&decision),
        );
        assert!(attempt.successor(&after, &input(1..12), None).is_none());
    }

    #[test]
    fn a_changed_prefix_cursor_or_emission_boundary_consumes_the_only_opportunity() {
        let asked = Asked::new(64, 0, EOS);
        let prepared = Prepared::new(HomeActionPolicy::Repeat, None)
            .with_successor(RepeatSuccessorPolicy::Generated);
        let mut changed = TAPE;
        changed[START + 1] = 93;
        let mut missing_opener = TAPE;
        missing_opener[REPEATED_AT] = 93;
        for (tape, cursor, floor) in [
            (changed.as_slice(), Some(START), 0),
            (missing_opener.as_slice(), Some(START), 0),
            (&TAPE[..REPEATED_AT], Some(START), 0),
            (&TAPE[..], Some(3), 0),
            (&TAPE[..], Some(START), START + 1),
        ] {
            let mut attempt = Attempt::new(&prepared);
            arm(&mut attempt, &asked, &TAPE);
            let at = asked.place(&asked.stand, tape, START, cursor);
            let at = Place { floor, ..at };
            assert_eq!(
                attempt.successor(&at, &input(1..12), None).unwrap().result,
                Err(Refusal::InvalidAttemptPrefix)
            );
            let good = asked.place(&asked.stand, &TAPE, START, Some(START));
            assert!(attempt.successor(&good, &input(1..12), None).is_none());
        }
    }
}
