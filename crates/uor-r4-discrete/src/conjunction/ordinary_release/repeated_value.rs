//! Development controls at repeated value entry and its physical period.

use super::{
    physical_read, read_observation, Action, Boundary, CopyRun, CursorEvent, CursorInput, Decision,
    Release, ValueOrigin,
};
use crate::conjunction::{
    ordinary_cursor::ValueCursor,
    ordinary_handoff::{value_origins, verify_entry, EntryReason},
    Entry, Named, Place,
};
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeatValuePolicy {
    Native,
    Original,
    Rival,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ThirdReleasePolicy {
    Native,
    Stop,
    Home,
}

#[derive(Clone, Copy)]
struct Opening {
    boundary: Boundary,
    repeated_at: usize,
}

const HOME_OPENING_LEN: usize = 3;

#[derive(Clone, Copy)]
struct HomeOpening {
    generated: usize,
    earlier: usize,
    observed: usize,
}

pub(in crate::conjunction) struct Attempt {
    entry_policy: RepeatValuePolicy,
    release_policy: ThirdReleasePolicy,
    home_opening: Option<HomeOpening>,
    opening: Option<Opening>,
    authenticated_successor: bool,
    entry: Option<EntryDecision>,
    copy: Option<CopyRun>,
    period: Option<Release>,
    release: Option<ReleaseDecision>,
}

#[derive(Clone, Copy)]
pub(in crate::conjunction) struct EntryDecision {
    policy: RepeatValuePolicy,
    opener_output: usize,
    output: usize,
    original: ValueOrigin,
    rival: Option<ValueOrigin>,
    candidate: Option<Named>,
    native: Option<Named>,
    proposed: Option<Named>,
    result: Result<Option<Named>, EntryReason>,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum ReleaseRefusal {
    UnverifiedPeriod,
    UnverifiedHomeOpening,
}

#[derive(Clone, Copy)]
pub(in crate::conjunction) struct ReleaseDecision {
    policy: ThirdReleasePolicy,
    output: usize,
    release: Release,
    home_opening: Option<Named>,
    home_opening_earlier: Option<usize>,
    candidate: Option<Named>,
    native: Option<Named>,
    result: Result<Option<Named>, ReleaseRefusal>,
}

impl Attempt {
    pub(super) fn new(entry_policy: RepeatValuePolicy, release_policy: ThirdReleasePolicy) -> Self {
        Self {
            entry_policy,
            release_policy,
            home_opening: None,
            opening: None,
            authenticated_successor: false,
            entry: None,
            copy: None,
            period: None,
            release: None,
        }
    }

    pub(super) fn witness_home_opening(&mut self, at: &Place<'_>, read: Named, job: Release) {
        let generated = job.generated_period + 1;
        let Some(index) = at
            .tokens
            .len()
            .checked_sub(generated)
            .filter(|&index| index < HOME_OPENING_LEN)
        else {
            return;
        };
        let Some(earlier) = read
            .source
            .filter(|&source| source < at.start && physical_read(at, read))
        else {
            self.home_opening = None;
            return;
        };
        if index == 0 {
            self.home_opening = (at.cursor == Some(job.origin.period)).then_some(HomeOpening {
                generated,
                earlier,
                observed: 1,
            });
        } else {
            self.home_opening = self.home_opening.and_then(|opening| {
                (opening.generated == generated
                    && opening.observed == index
                    && opening.earlier.checked_add(index) == Some(earlier))
                .then_some(HomeOpening {
                    observed: index + 1,
                    ..opening
                })
            });
        }
    }

    pub(in crate::conjunction) fn witness(
        &mut self,
        input: &CursorInput<'_>,
        at: &Place<'_>,
        read: Named,
        cursor: CursorEvent,
        home: Option<&Decision<'_>>,
        successor: Option<Named>,
    ) {
        if let Some(decision) = home.filter(|decision| {
            decision.action == Some(Action::Repeat)
                && decision.selected() == Some(read)
                && read.by == Entry::PriorOpening
                && physical_read(at, read)
        }) {
            self.opening = Some(Opening {
                boundary: decision.boundary,
                repeated_at: at.tokens.len(),
            });
        }
        if successor == Some(read) && read.by == Entry::GeneratedNext && physical_read(at, read) {
            self.authenticated_successor = true;
        }
        let Some((entry, opening)) = self.entry.zip(self.opening) else {
            return;
        };
        if self.release.is_some() {
            return;
        }
        match cursor {
            CursorEvent::Acquired { source, period, .. }
                if at.tokens.len() - at.start == entry.output
                    && (ValueOrigin { source, period }) == opening.boundary.job.origin
                    && read.source == Some(source)
                    && physical_read(at, read) =>
            {
                self.copy = Some(CopyRun {
                    origin: ValueOrigin { source, period },
                    generated_value: at.tokens.len(),
                });
            }
            CursorEvent::Cleared { .. } => self.copy = None,
            CursorEvent::Released { source } => {
                let Some(run) = self.copy.take() else {
                    return;
                };
                if source == run.origin.period
                    && read.source == Some(source)
                    && read.token == input.period
                    && physical_read(at, read)
                    && at.tokens.get(run.generated_value..)
                        == at.tokens.get(run.origin.source..source)
                {
                    self.period = Some(Release {
                        origin: run.origin,
                        generated_value: run.generated_value,
                        generated_period: at.tokens.len(),
                    });
                }
            }
            _ => {}
        }
    }

    pub(in crate::conjunction) fn enter(
        &mut self,
        input: &CursorInput<'_>,
        at: &Place<'_>,
        eos: u32,
        native: Option<Named>,
        cursor: &mut ValueCursor,
        event: &mut Option<CursorEvent>,
    ) -> Option<EntryDecision> {
        let opening = self.opening?;
        if self.entry.is_some() || !self.authenticated_successor {
            return None;
        }
        let boundary = opening.boundary;
        let preamble = at.tokens.get(at.start..boundary.job.generated_value)?;
        let [lead, role, connector] = preamble else {
            return None;
        };
        if at.tokens.get(opening.repeated_at..) != Some(preamble)
            || [lead, role, connector]
                .into_iter()
                .any(|&token| token == eos || input.is_sentence_end(token))
        {
            return None;
        }
        let original = boundary.job.origin;
        let expected =
            value_origins(input, at, [*role, *connector]).filter(|&origin| origin == original);
        let home = boundary.home.origin;
        let rival = (home != original
            && home.source + 1 < home.period
            && original.source + 1 < original.period
            && at.tokens.get(home.source) == at.tokens.get(original.source)
            && at.tokens.get(home.source + 1) != at.tokens.get(original.source + 1))
        .then_some(home);
        let proposed = match self.entry_policy {
            RepeatValuePolicy::Native => None,
            RepeatValuePolicy::Original => Entry::Addressed(original.source).name(at),
            RepeatValuePolicy::Rival => {
                rival.and_then(|origin| Entry::Addressed(origin.source).name(at))
            }
        };
        let result = match self.entry_policy {
            RepeatValuePolicy::Native => Ok(None),
            _ if native.is_some_and(|read| read.token == eos) => Err(EntryReason::NativeStop),
            _ => verify_entry(at, expected, proposed).map(|(read, origin)| {
                *event = Some(cursor.acquire_copy(origin));
                Some(read)
            }),
        };
        let decision = EntryDecision {
            policy: self.entry_policy,
            opener_output: opening.repeated_at - at.start,
            output: at.tokens.len() - at.start,
            original,
            rival,
            candidate: Entry::Copy.name(at),
            native,
            proposed,
            result,
        };
        self.entry = Some(decision);
        Some(decision)
    }

    pub(in crate::conjunction) fn release(
        &mut self,
        input: &CursorInput<'_>,
        at: &Place<'_>,
        eos: u32,
        native: Option<Named>,
    ) -> Option<ReleaseDecision> {
        let period = self.period.take()?;
        let opening = self.opening?;
        let home = self.verify_home_opening(input, at, opening.boundary, eos);
        let home_opening = home.map(|(read, _)| read);
        let result = if at.cursor != Some(period.origin.period)
            || period.generated_period.checked_add(1) != Some(at.tokens.len())
            || at.tokens.last() != at.tokens.get(period.origin.period)
        {
            Err(ReleaseRefusal::UnverifiedPeriod)
        } else {
            match self.release_policy {
                ThirdReleasePolicy::Native => Ok(None),
                ThirdReleasePolicy::Stop => Ok(Entry::Token(eos).name(at)),
                ThirdReleasePolicy::Home => home_opening
                    .map(Some)
                    .ok_or(ReleaseRefusal::UnverifiedHomeOpening),
            }
        };
        let decision = ReleaseDecision {
            policy: self.release_policy,
            output: at.tokens.len() - at.start,
            release: period,
            home_opening,
            home_opening_earlier: home.map(|(_, source)| source),
            candidate: Entry::Copy.name(at),
            native,
            result,
        };
        self.release = Some(decision);
        Some(decision)
    }

    fn verify_home_opening(
        &self,
        input: &CursorInput<'_>,
        at: &Place<'_>,
        boundary: Boundary,
        eos: u32,
    ) -> Option<(Named, usize)> {
        let opening = self
            .home_opening
            .filter(|opening| opening.observed == HOME_OPENING_LEN)?;
        let source = opening.generated;
        let home = boundary.home;
        let read = Entry::Addressed(source).name(at)?;
        let preamble = at.tokens.get(source..home.generated_value)?;
        let [_, role, connector] = preamble else {
            return None;
        };
        let earlier_end = opening.earlier.checked_add(preamble.len())?;
        if boundary.job.generated_period.checked_add(1) != Some(source)
            || source < at.start
            || earlier_end > at.start
            || at.tokens.get(opening.earlier..earlier_end) != Some(preamble)
            || preamble
                .iter()
                .any(|&token| token == eos || input.is_sentence_end(token))
            || value_origins(input, at, [*role, *connector]) != Some(home.origin)
            || at
                .tokens
                .get(home.generated_value..=home.generated_period)?
                != at.tokens.get(home.origin.source..=home.origin.period)?
        {
            return None;
        }
        Some((read, opening.earlier))
    }

    pub(in crate::conjunction) fn observe(&self, end: &str, steps: usize) -> Value {
        json!({
            "entry": self.entry.map(EntryDecision::observation),
            "release": self.release.map(ReleaseDecision::observation),
            "end": end,
            "steps": steps,
        })
    }
}

fn decision<T, E>(result: Result<Option<T>, E>) -> &'static str {
    match result {
        Ok(Some(_)) => "selected",
        Ok(None) => "native",
        Err(_) => "refused",
    }
}

impl EntryDecision {
    pub(in crate::conjunction) fn selected(self) -> Option<Named> {
        self.result.ok().flatten()
    }

    pub(in crate::conjunction) fn observation(self) -> Value {
        json!({
            "policy": self.policy,
            "decision": decision(self.result),
            "reason": self.result.err(),
            "output": self.output,
            "opener_output": self.opener_output,
            "original": self.original,
            "rival": self.rival,
            "candidate": self.candidate.map(read_observation),
            "native": self.native.map(read_observation),
            "proposed": self.proposed.map(read_observation),
            "selected": self.selected().map(read_observation),
            "emitted": self.selected().or(self.native).map(read_observation),
        })
    }
}

impl ReleaseDecision {
    pub(in crate::conjunction) fn selected(self) -> Option<Named> {
        self.result.ok().flatten()
    }

    pub(in crate::conjunction) fn observation(self) -> Value {
        json!({
            "policy": self.policy,
            "action": self.selected().map(|_| self.policy),
            "decision": decision(self.result),
            "reason": self.result.err(),
            "output": self.output,
            "release": self.release,
            "home_opening": self.home_opening.map(read_observation),
            "home_opening_earlier": self.home_opening_earlier,
            "candidate": self.candidate.map(read_observation),
            "native": self.native.map(read_observation),
            "selected": self.selected().map(read_observation),
            "emitted": self.selected().or(self.native).map(read_observation),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjunction::{saved, Asked};

    const EOS: u32 = 1;
    const PERIOD: u32 = 2;
    const STOP_QUESTION: u32 = 3;
    const YOUR: u32 = 4;
    const JOB: u32 = 5;
    const IS: u32 = 6;
    const YOU: u32 = 7;
    const LIVE: u32 = 8;
    const IN: u32 = 9;
    const VALUE_HEAD: u32 = 10;
    const JOB_TAIL: u32 = 11;
    const HOME_TAIL: u32 = 12;
    const ASSISTANT_MARKER: u32 = 13;
    const USER_END: usize = 14;
    const START: usize = 15;
    const JOB_SOURCE: usize = 4;
    const HOME_SOURCE: usize = 10;
    const FIRST_VALUE: usize = 18;
    const HOME_OPENING: usize = 21;
    const HOME_VALUE: usize = 24;
    const REPEATED_OPENING: usize = 27;
    const REPEATED_VALUE: usize = 30;
    const ORIGINAL: ValueOrigin = ValueOrigin {
        source: JOB_SOURCE,
        period: JOB_SOURCE + 2,
    };
    const RIVAL: ValueOrigin = ValueOrigin {
        source: HOME_SOURCE,
        period: HOME_SOURCE + 2,
    };
    const BOUNDARY: Boundary = Boundary {
        job: Release {
            origin: ORIGINAL,
            generated_value: FIRST_VALUE,
            generated_period: HOME_OPENING - 1,
        },
        home: Release {
            origin: RIVAL,
            generated_value: HOME_VALUE,
            generated_period: REPEATED_OPENING - 1,
        },
    };
    const TAPE: [u32; REPEATED_VALUE] = [
        0,
        YOUR,
        JOB,
        IS,
        VALUE_HEAD,
        JOB_TAIL,
        PERIOD,
        YOU,
        LIVE,
        IN,
        VALUE_HEAD,
        HOME_TAIL,
        PERIOD,
        STOP_QUESTION,
        ASSISTANT_MARKER,
        YOUR,
        JOB,
        IS,
        VALUE_HEAD,
        JOB_TAIL,
        PERIOD,
        YOU,
        LIVE,
        IN,
        VALUE_HEAD,
        HOME_TAIL,
        PERIOD,
        YOUR,
        JOB,
        IS,
    ];

    fn input() -> CursorInput<'static> {
        CursorInput {
            user_content: 1..USER_END,
            period: PERIOD,
            other_sentence_ends: &[STOP_QUESTION],
        }
    }

    fn place<'a>(asked: &'a Asked, tape: &'a [u32], source: Option<usize>) -> Place<'a> {
        asked.place(&asked.stand, tape, START, source)
    }

    fn fixture(asked: &Asked, entry: RepeatValuePolicy, release: ThirdReleasePolicy) -> Attempt {
        let mut attempt = Attempt::new(entry, release);
        let mut cursor = Some(ORIGINAL.period);
        for index in 0..HOME_OPENING_LEN {
            let home_at = place(asked, &TAPE[..HOME_OPENING + index], cursor);
            let home = if index == 0 {
                Entry::Addressed(HOME_SOURCE - 3)
            } else {
                Entry::Next
            }
            .name(&home_at)
            .unwrap();
            attempt.witness_home_opening(&home_at, home, BOUNDARY.job);
            cursor = home.source;
        }
        let repeat_at = place(asked, &TAPE[..REPEATED_OPENING], Some(RIVAL.period));
        let opener = Entry::PriorOpening.name(&repeat_at).unwrap();
        let decision = Decision {
            boundary: BOUNDARY,
            policy: super::super::HomeActionPolicy::Repeat,
            words: None,
            intent: None,
            action: Some(Action::Repeat),
            native: None,
            result: Ok(opener),
        };
        attempt.witness(
            &input(),
            &repeat_at,
            opener,
            CursorEvent::Idle,
            Some(&decision),
            None,
        );
        let successor_at = place(asked, &TAPE[..REPEATED_OPENING + 1], Some(START));
        let successor = Entry::GeneratedNext.name(&successor_at).unwrap();
        attempt.witness(
            &input(),
            &successor_at,
            successor,
            CursorEvent::Idle,
            None,
            Some(successor),
        );
        attempt
    }

    fn enter_original_and_copy(
        asked: &Asked,
        attempt: &mut Attempt,
        conflicting: bool,
    ) -> (Vec<u32>, Option<usize>) {
        let mut tape = TAPE.to_vec();
        let at = place(asked, &tape, None);
        let mut cursor = ValueCursor::default();
        let mut event = Some(CursorEvent::Idle);
        let entry = attempt
            .enter(&input(), &at, EOS, None, &mut cursor, &mut event)
            .unwrap();
        let read = entry.selected().unwrap();
        assert_eq!(read.source, Some(JOB_SOURCE));
        assert_eq!(entry.candidate.unwrap().source, Some(FIRST_VALUE));
        attempt.witness(&input(), &at, read, event.unwrap(), None, None);
        tape.push(read.token);
        let mut source = read.source;
        for _ in JOB_SOURCE + 1..=ORIGINAL.period {
            let at = place(asked, &tape, source);
            let candidate = conflicting
                .then(|| Entry::Addressed(FIRST_VALUE + 1).name(&at))
                .flatten();
            let (read, event) = cursor.step(&input(), &at, candidate, false);
            let Some(read) = read else { break };
            attempt.witness(&input(), &at, read, event, None, None);
            tape.push(read.token);
            source = read.source;
        }
        (tape, source)
    }

    #[test]
    fn repeat_entry_refuses_same_id_home_and_preserves_the_nominal_read() {
        let asked = Asked::new(64, 0, EOS);
        let at = place(&asked, &TAPE, None);
        let nominal = Entry::Token(VALUE_HEAD).name(&at);
        for (policy, decision) in [
            (RepeatValuePolicy::Native, "native"),
            (RepeatValuePolicy::Rival, "refused"),
        ] {
            let mut attempt = fixture(&asked, policy, ThirdReleasePolicy::Stop);
            let mut cursor = ValueCursor::default();
            let mut event = Some(CursorEvent::Idle);
            let entry = attempt
                .enter(&input(), &at, EOS, nominal, &mut cursor, &mut event)
                .unwrap();
            let trace = entry.observation();
            assert_eq!(trace["decision"], decision);
            assert_eq!(trace["emitted"], read_observation(nominal.unwrap()));
            assert_eq!(trace["original"]["source"], JOB_SOURCE);
            assert_eq!(trace["rival"]["source"], HOME_SOURCE);
            assert_eq!(trace["candidate"]["source"], FIRST_VALUE);
            assert_eq!(event, Some(CursorEvent::Idle));
            if matches!(policy, RepeatValuePolicy::Rival) {
                assert_eq!(trace["reason"], "address_mismatch");
                assert_eq!(trace["proposed"]["source"], HOME_SOURCE);
                assert_eq!(trace["proposed"]["token"], VALUE_HEAD);
            }
            assert!(attempt
                .enter(&input(), &at, EOS, nominal, &mut cursor, &mut event)
                .is_none());
        }
    }

    #[test]
    fn third_release_has_one_ordinary_cursor_opportunity_for_each_action() {
        let asked = Asked::new(64, 0, EOS);
        for policy in [
            ThirdReleasePolicy::Native,
            ThirdReleasePolicy::Stop,
            ThirdReleasePolicy::Home,
        ] {
            let mut attempt = fixture(&asked, RepeatValuePolicy::Original, policy);
            let (tape, source) = enter_original_and_copy(&asked, &mut attempt, false);
            assert_eq!(&tape[REPEATED_VALUE..], &[VALUE_HEAD, JOB_TAIL, PERIOD]);
            let at = place(&asked, &tape, source);
            let native = Entry::Copy.name(&at);
            let release = attempt.release(&input(), &at, EOS, native).unwrap();
            assert_eq!(release.candidate, native);
            assert_eq!(release.release.origin, ORIGINAL);
            assert_eq!(release.release.generated_period, REPEATED_VALUE + 2);
            assert_eq!(release.home_opening.unwrap().source, Some(HOME_OPENING));
            assert_eq!(release.home_opening_earlier, Some(HOME_SOURCE - 3));
            let selected = release.selected();
            match policy {
                ThirdReleasePolicy::Native => assert_eq!(selected, None),
                ThirdReleasePolicy::Stop => assert_eq!(selected, Entry::Token(EOS).name(&at)),
                ThirdReleasePolicy::Home => {
                    assert_eq!(selected, Entry::Addressed(HOME_OPENING).name(&at));
                    assert_eq!(selected.unwrap().token, YOU);
                }
            }
            assert!(attempt.release(&input(), &at, EOS, native).is_none());
            let raw = saved::entry_fields(Entry::Addressed(HOME_OPENING));
            assert!(saved::entry_of(raw, 64).is_err());
        }
    }

    #[test]
    fn nominal_exhaustion_and_unverified_periods_leave_a_trace_without_output() {
        let asked = Asked::new(64, 0, EOS);
        let at = place(&asked, &TAPE, None);
        let mut rival = fixture(&asked, RepeatValuePolicy::Rival, ThirdReleasePolicy::Stop);
        let mut cursor = ValueCursor::default();
        let mut event = Some(CursorEvent::Idle);
        rival
            .enter(&input(), &at, EOS, None, &mut cursor, &mut event)
            .unwrap();
        let final_trace = rival.observe("no_read", REPEATED_VALUE - START);
        assert_eq!(final_trace["entry"]["decision"], "refused");
        assert!(final_trace["entry"]["emitted"].is_null());
        assert!(final_trace["release"].is_null());

        let mut bad = fixture(
            &asked,
            RepeatValuePolicy::Original,
            ThirdReleasePolicy::Stop,
        );
        let (mut tape, _) = enter_original_and_copy(&asked, &mut bad, true);
        tape.push(PERIOD);
        assert!(bad
            .release(&input(), &place(&asked, &tape, None), EOS, None)
            .is_none());

        let mut bad = fixture(
            &asked,
            RepeatValuePolicy::Original,
            ThirdReleasePolicy::Home,
        );
        let (tape, source) = enter_original_and_copy(&asked, &mut bad, false);
        bad.home_opening = None;
        let release = bad
            .release(&input(), &place(&asked, &tape, source), EOS, None)
            .unwrap();
        assert_eq!(release.observation()["reason"], "unverified_home_opening");
        assert!(release.observation()["emitted"].is_null());
    }

    #[test]
    fn entry_requires_the_authenticated_opener_successor_and_actual_connector() {
        let asked = Asked::new(64, 0, EOS);
        let mut attempt = fixture(
            &asked,
            RepeatValuePolicy::Original,
            ThirdReleasePolicy::Stop,
        );
        let mut cursor = ValueCursor::default();
        let mut event = Some(CursorEvent::Idle);
        let mut tape = TAPE;
        tape[REPEATED_VALUE - 1] = IN;
        let at = place(&asked, &tape, None);
        assert!(attempt
            .enter(&input(), &at, EOS, None, &mut cursor, &mut event)
            .is_none());
        attempt.authenticated_successor = false;
        let at = place(&asked, &TAPE, None);
        assert!(attempt
            .enter(&input(), &at, EOS, None, &mut cursor, &mut event)
            .is_none());
    }

    #[test]
    fn copied_home_value_cannot_authenticate_a_wrong_or_displaced_opening() {
        let asked = Asked::new(64, 0, EOS);
        for damage in [
            Some((HOME_OPENING, YOUR)),
            Some((HOME_OPENING + 2, IS)),
            None,
        ] {
            let mut attempt = fixture(
                &asked,
                RepeatValuePolicy::Original,
                ThirdReleasePolicy::Home,
            );
            let (mut tape, source) = enter_original_and_copy(&asked, &mut attempt, false);
            if let Some((address, token)) = damage {
                tape[address] = token;
            } else {
                attempt.home_opening.as_mut().unwrap().observed -= 1;
            }
            let at = place(&asked, &tape, source);
            let release = attempt.release(&input(), &at, EOS, None).unwrap();
            assert_eq!(release.observation()["reason"], "unverified_home_opening");
        }
        let attempt = fixture(
            &asked,
            RepeatValuePolicy::Original,
            ThirdReleasePolicy::Home,
        );
        for shift in [-1, 1] {
            let mut boundary = BOUNDARY;
            boundary.home.generated_value = HOME_VALUE.checked_add_signed(shift).unwrap();
            assert!(attempt
                .verify_home_opening(&input(), &place(&asked, &TAPE, None), boundary, EOS)
                .is_none());
        }
    }
}
