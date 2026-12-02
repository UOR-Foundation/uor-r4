use super::super::{
    form_order::FormOrder,
    job_value::original_user_read,
    persistent_cursor_diagnostic::{
        CursorArm, CursorStep, ASSISTANT_MARKER, JOB_OPENER, NEWLINE, PERIOD,
    },
    Place, NO_WORD, ROW_RIGHT,
};
use super::{Dependency, MissEvent, RetryTrace, RowTier};
use serde::Serialize;

const NEXT: [u32; 5] = [3, 0, 0, 0, 0];
const ENTRY_POINTER: [u32; 5] = [2, 0, 2, 0, 1085];
const ADVANCE_POINTER: [u32; 5] = [2, 7, 4, 0, 268];

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CopyEvidencePolicy {
    Baseline,
    Entry,
    Advance,
    Both,
    Wrong,
    Stale,
}

#[derive(Serialize)]
pub struct CopyEvidenceResult {
    policy: CopyEvidencePolicy,
    entry: Option<Evidence>,
    advance: Vec<Evidence>,
    period_source: Option<usize>,
    retry_event_ordinals: Vec<usize>,
}

#[derive(Serialize)]
struct Evidence {
    index: usize,
    candidate_event: Option<usize>,
    source: usize,
    token: u32,
    incoming_cursor: usize,
    presented_source: Option<usize>,
    presented_token: Option<u32>,
    presented_cursor: Option<usize>,
    outcome: &'static str,
}

#[derive(Clone, Copy)]
enum Component {
    Entry,
    Advance,
}

struct PhysicalCopy<'a> {
    prompt: &'a [u32],
    reply: &'a [u32],
    steps: &'a [CursorStep],
    entry_index: usize,
    user_entry: usize,
    period_source: usize,
}

impl RetryTrace {
    #[allow(clippy::too_many_arguments)]
    pub(in super::super) fn finish_copy_evidence(
        &mut self,
        policy: CopyEvidencePolicy,
        arm: CursorArm,
        order: Option<&FormOrder>,
        at: &Place,
        reply: &[u32],
        steps: &[CursorStep],
        bos: u32,
        eos: u32,
    ) -> CopyEvidenceResult {
        let mut result = CopyEvidenceResult {
            policy,
            entry: None,
            advance: Vec::new(),
            period_source: None,
            retry_event_ordinals: Vec::new(),
        };
        if let (CursorArm::Combined(user_entry), Some(order)) = (arm, order) {
            if let Some(copy) = PhysicalCopy::verify(order, at, reply, steps, user_entry, bos, eos)
            {
                result.period_source = Some(copy.period_source);
                result.entry = self.account_copy(policy, Component::Entry, &copy, copy.entry_index);
                let advance = copy.advance_through_period().filter(|indices| {
                    order
                        .job_copy()
                        .is_some_and(|trace| trace.released_at(*indices.end(), copy.period_source))
                });
                if let Some(indices) = advance {
                    result.advance = indices
                        .filter_map(|index| {
                            self.account_copy(policy, Component::Advance, &copy, index)
                        })
                        .collect();
                }
            }
        }
        result.retry_event_ordinals = self.unresolved_event_ordinals();
        result
    }

    fn account_copy(
        &mut self,
        policy: CopyEvidencePolicy,
        component: Component,
        copy: &PhysicalCopy<'_>,
        index: usize,
    ) -> Option<Evidence> {
        let step = copy.steps.get(index)?;
        let source = usize::try_from(step.raw[21]).ok()?;
        let token = *copy.reply.get(index)?;
        let incoming_cursor = step.decision.incoming_cursor?;
        let mut candidates = self
            .events
            .iter_mut()
            .enumerate()
            .filter(|(_, miss)| target(miss, component, index, copy.prompt));
        let candidate = candidates.next();
        let ambiguous = candidates.next().is_some();
        let presented_source = match (component, policy) {
            (Component::Entry, CopyEvidencePolicy::Wrong) => {
                copy.prompt.len().checked_add(JOB_OPENER.len())
            }
            (Component::Entry, CopyEvidencePolicy::Baseline | CopyEvidencePolicy::Advance)
            | (Component::Advance, CopyEvidencePolicy::Baseline | CopyEvidencePolicy::Entry) => {
                None
            }
            _ => Some(source),
        };
        let presented_token = presented_source.and_then(|address| copy.word_at(index, address));
        let presented_cursor = match (component, policy, presented_source) {
            (_, _, None) => None,
            (Component::Advance, CopyEvidencePolicy::Stale, _) => incoming_cursor.checked_sub(1),
            _ => Some(incoming_cursor),
        };
        let mut evidence = Evidence {
            index,
            candidate_event: candidate
                .as_ref()
                .filter(|_| !ambiguous)
                .map(|(ordinal, _)| *ordinal),
            source,
            token,
            incoming_cursor,
            presented_source,
            presented_token,
            presented_cursor,
            outcome: "disabled",
        };
        if presented_source.is_none() {
            return Some(evidence);
        }
        evidence.outcome = evidence.presentation();
        if evidence.outcome == "accepted" {
            evidence.outcome = match candidate {
                _ if ambiguous => "ambiguous_scoped_miss",
                None => "no_scoped_miss",
                Some((_, miss)) if !same_cohort(miss, component, copy, index) => {
                    "unverified_miss_cohort"
                }
                Some((_, miss)) => {
                    miss.resolution = match component {
                        Component::Entry => "entry_alternative",
                        Component::Advance => "advance_alternative",
                    };
                    "accepted"
                }
            };
        }
        Some(evidence)
    }
}

impl Evidence {
    fn presentation(&self) -> &'static str {
        match (
            self.presented_source,
            self.presented_token,
            self.presented_cursor,
        ) {
            (_, Some(token), _) if token != self.token => "wrong_token",
            (Some(source), Some(_), _) if source != self.source => "wrong_source_address",
            (_, _, Some(cursor)) if cursor != self.incoming_cursor => "stale_cursor",
            (Some(_), Some(_), Some(_)) => "accepted",
            _ => "missing_witness",
        }
    }
}

impl<'a> PhysicalCopy<'a> {
    #[allow(clippy::too_many_arguments)]
    fn verify(
        order: &FormOrder,
        at: &Place<'a>,
        reply: &'a [u32],
        steps: &'a [CursorStep],
        user_entry: usize,
        bos: u32,
        eos: u32,
    ) -> Option<Self> {
        let prompt = at.tokens.get(..at.start)?;
        prompt.strip_suffix(&ASSISTANT_MARKER)?;
        let (_, length) = original_user_read(at, user_entry, bos, eos)?;
        let period_source = user_entry.checked_add(length)?;
        let entry_index = unique_step(steps, "job_value_user")?;
        let copy = Self {
            prompt,
            reply,
            steps,
            entry_index,
            user_entry,
            period_source,
        };
        let words = prompt.get(user_entry..period_source)?;
        if words
            .iter()
            .any(|word| [bos, eos, NEWLINE, PERIOD].contains(word))
            || prompt.get(period_source) != Some(&PERIOD)
            || !copy.first_copy()
            || !copy.repeated_entry(order)
        {
            return None;
        }
        Some(copy)
    }

    fn first_copy(&self) -> bool {
        self.reply.starts_with(&JOB_OPENER)
            && (self.user_entry..=self.period_source)
                .enumerate()
                .all(|(offset, source)| {
                    let index = JOB_OPENER.len() + offset;
                    let action = if offset == 0 {
                        "entry_latch"
                    } else {
                        "continue"
                    };
                    self.read(index, action, source)
                        && (offset == 0 || self.incoming(index, source - 1))
                })
    }

    fn repeated_entry(&self, order: &FormOrder) -> bool {
        let index = self.entry_index;
        let Some(opener) = index.checked_sub(JOB_OPENER.len()) else {
            return false;
        };
        let Some(boundary) = opener.checked_sub(1) else {
            return false;
        };
        let first_period = JOB_OPENER.len() + (self.period_source - self.user_entry);
        let job_source = self.prompt.len() + 1;
        let is_source = job_source + 1;
        let [opener_token, job, _] = JOB_OPENER;
        first_period < boundary
            && self.reply.get(boundary..index) == Some(&[PERIOD, opener_token, job, JOB_OPENER[2]])
            && order.just_emitted(index - 1)
            && order.assistant_job() == Some((job_source, job))
            && self.steps.get(index - 2).is_some_and(|step| {
                step.decision.index == index - 2
                    && step.raw[16..21] == [2, 7, 0, 0, 0]
                    && usize::try_from(step.raw[21]).ok() == Some(job_source)
                    && step.raw[22] == job
            })
            && self.next_read(index - 1, "job_is_successor", 5, job_source, is_source)
            && order
                .job_is()
                .and_then(|reader| reader.emitted_is_source(index, self.steps.get(index - 1)?))
                == Some(is_source)
            && self.next_read(index, "job_value_user", 6, is_source, self.user_entry)
    }

    fn advance_through_period(&self) -> Option<std::ops::RangeInclusive<usize>> {
        let first_advance = self.entry_index.checked_add(1)?;
        let period_index = self
            .entry_index
            .checked_add(self.period_source - self.user_entry)?;
        // The frozen initial successor is bounded strictly before the source period.
        // Only the subsequent persistent read can emit the period.
        let initial = self.steps.get(first_advance)?;
        let first_value = self.prompt.get(self.user_entry)?;
        if first_advance >= period_index
            || initial.native_exhausted
            || initial.stock_source != Some(self.user_entry)
            || initial.stock_token != *first_value
            || usize::try_from(initial.proposal_raw[21]).ok() != Some(self.user_entry)
            || initial.proposal_raw[22] != *first_value
        {
            return None;
        }
        for (offset, index) in (first_advance..=period_index).enumerate() {
            let previous_source = self.user_entry + offset;
            let (action, kind) = if offset == 0 {
                ("job_value_advance", 7)
            } else {
                ("job_value_copy", 8)
            };
            if !self.next_read(index, action, kind, previous_source, previous_source + 1) {
                return None;
            }
        }
        if self.steps.get(period_index + 1).is_some_and(|step| {
            step.action == "job_value_copy"
                || step.decision.incoming_cursor != Some(self.period_source)
        }) {
            return None;
        }
        Some(first_advance..=period_index)
    }

    fn word_at(&self, index: usize, address: usize) -> Option<u32> {
        self.prompt.get(address).copied().or_else(|| {
            let relative = address.checked_sub(self.prompt.len())?;
            self.reply.get(..index)?.get(relative).copied()
        })
    }

    fn read(&self, index: usize, action: &str, address: usize) -> bool {
        self.steps.get(index).is_some_and(|step| {
            step.action == action
                && step.decision.index == index
                && step.attempt_source == Some(address)
                && usize::try_from(step.raw[21]).ok() == Some(address)
                && self.word_at(index, address) == Some(step.raw[22])
                && self.reply.get(index) == Some(&step.raw[22])
        })
    }

    fn incoming(&self, index: usize, cursor: usize) -> bool {
        self.steps.get(index).is_some_and(|step| {
            step.decision.incoming_cursor == Some(cursor)
                && step.decision.lookup_cursor == Some(cursor)
                && usize::try_from(step.raw[14]).ok() == Some(cursor)
        })
    }

    fn next_read(
        &self,
        index: usize,
        action: &str,
        kind: u32,
        cursor: usize,
        address: usize,
    ) -> bool {
        self.read(index, action, address)
            && self.incoming(index, cursor)
            && self.steps.get(index).is_some_and(|step| {
                step.raw[0] == kind
                    && step.raw[16..21] == NEXT
                    && !step.decision.release_pending
                    && !step.decision.release_consumed
                    && !step.release_armed
            })
    }
}

fn unique_step(steps: &[CursorStep], action: &str) -> Option<usize> {
    let mut occurrences = steps
        .iter()
        .enumerate()
        .filter(|(_, step)| step.action == action);
    let (first, _) = occurrences.next()?;
    occurrences.next().is_none().then_some(first)
}

fn target(miss: &MissEvent, component: Component, index: usize, prompt: &[u32]) -> bool {
    let (entry, back, ahead, before) = match component {
        Component::Entry => (ENTRY_POINTER, 0, 2, 1085),
        Component::Advance => (ADVANCE_POINTER, 7, 4, 268),
    };
    let anchor = prompt.len().checked_sub(1 + back);
    miss.index == index
        && miss.form == 1223
        && miss.form_index == 0
        && matches!(
            (component, &miss.tier),
            (Component::Entry, RowTier::Own) | (Component::Advance, RowTier::Shared)
        )
        && miss.rank == 0
        && miss.slot == 0
        && miss.right >= ROW_RIGHT
        && miss.wrong == 0
        && miss.entry == entry
        && miss.resolution == "unresolved"
        && matches!(miss.dependency, Dependency::PointerStand {
            floor, start, anchor: bound_anchor, anchor_token, preceding_token,
            reach, before: Some(bound_before), wide: false,
            stand_by: "pair", failure: "no_bound_stand",
        } if start == prompt.len()
            && anchor.is_some_and(|address| floor <= address)
            && bound_anchor == anchor
            && anchor_token == anchor.and_then(|i| prompt.get(i)).copied()
            && preceding_token == anchor.and_then(|i| i.checked_sub(1))
                .and_then(|i| prompt.get(i)).copied()
            && reach == ahead && bound_before == before)
}

fn same_cohort(
    miss: &MissEvent,
    component: Component,
    copy: &PhysicalCopy<'_>,
    index: usize,
) -> bool {
    let step = &copy.steps[index];
    let Some(decision) = &miss.decision else {
        return false;
    };
    let raw = step.proposal_raw;
    let (tier, rank, entry) = match component {
        Component::Entry => (0, 1, [2, 13, 0, 0, 0]),
        Component::Advance => (1, 2, [2, 7, 2, 0, 435]),
    };
    if decision.raw != step.raw
        || decision.proposal_raw != raw
        || decision.action != step.action
        || decision.incoming_cursor != step.decision.incoming_cursor
        || decision.lookup_cursor != step.decision.lookup_cursor
        || decision.attempt_source != step.attempt_source
        || decision.expected_copy.is_some()
        || step.native_exhausted
        || raw[0..3] != [tier, 0, miss.form]
        || raw[3] != step.raw[3]
        || raw[4] != u32::from(miss.empty)
        || raw[5] != miss.tail
        || raw[6..14] != miss.history
        || raw[14] != step.raw[14]
    {
        return false;
    }
    if matches!(component, Component::Entry) && miss.empty {
        return decision.witness.is_none()
            && step.stock_source.is_none()
            && step.stock_token == JOB_OPENER[2]
            && raw[16..] == [1, 0, 0, 0, JOB_OPENER[2], NO_WORD, JOB_OPENER[2]];
    }
    decision.witness.is_some_and(|read| {
        read.origin == "selected_row"
            && read.form == miss.form
            && read.form_index == miss.form_index
            && read.history == miss.history
            && read.tail == miss.tail
            && read.empty == miss.empty
            && read.rank == rank
            && read.slot == rank
            && read.right >= ROW_RIGHT.max(read.minimum_right)
            && read.entry == entry
            && raw[16..21] == entry
            && step.stock_source == Some(read.source)
            && step.stock_token == read.token
            && usize::try_from(raw[21]).ok() == Some(read.source)
            && raw[22] == read.token
            && copy.word_at(index, read.source) == Some(read.token)
            && (matches!(component, Component::Entry) || read.source == copy.user_entry)
    })
}

#[cfg(test)]
mod tests {
    use super::super::{MissDecision, ReadWitness};
    use super::*;
    use crate::conjunction::{persistent_cursor_diagnostic::CursorDecision, Entry, STEP_WORDS};

    const USER_ENTRY: usize = 11;
    const PERIOD_SOURCE: usize = 13;
    const REPEATED_ENTRY: usize = 11;
    const FIRST_ADVANCE: usize = 12;
    const PERIOD_INDEX: usize = 13;

    struct Fixture {
        prompt: Vec<u32>,
        reply: Vec<u32>,
        steps: Vec<CursorStep>,
    }

    impl Fixture {
        fn new() -> Self {
            let mut prompt = vec![33; 20];
            prompt[USER_ENTRY - 1..=PERIOD_SOURCE].copy_from_slice(&[
                JOB_OPENER[2],
                73,
                74,
                PERIOD,
            ]);
            let mut reply = JOB_OPENER.to_vec();
            reply.extend([73, 74, PERIOD, 81, PERIOD]);
            reply.extend(JOB_OPENER);
            reply.extend([73, 74, PERIOD, 1]);
            let mut steps: Vec<_> = reply
                .iter()
                .enumerate()
                .map(|(index, &token)| step(index, 0, 0, token, "before_slot", 0))
                .collect();
            for (index, cursor, source, action, kind) in [
                (3, 0, USER_ENTRY, "entry_latch", 0),
                (4, USER_ENTRY, 12, "continue", 0),
                (5, 12, PERIOD_SOURCE, "continue", 0),
                (
                    REPEATED_ENTRY,
                    prompt.len() + 2,
                    USER_ENTRY,
                    "job_value_user",
                    6,
                ),
                (FIRST_ADVANCE, USER_ENTRY, 12, "job_value_advance", 7),
                (PERIOD_INDEX, 12, PERIOD_SOURCE, "job_value_copy", 8),
                (PERIOD_INDEX + 1, PERIOD_SOURCE, 0, "released", 0),
            ] {
                steps[index] = step(index, cursor, source, reply[index], action, kind);
            }
            let mut fixture = Self {
                prompt,
                reply,
                steps,
            };
            fixture.proposal(REPEATED_ENTRY, Component::Entry);
            fixture.proposal(FIRST_ADVANCE, Component::Advance);
            fixture.proposal(PERIOD_INDEX, Component::Advance);
            fixture
        }

        fn proposal(&mut self, index: usize, component: Component) {
            let step = &mut self.steps[index];
            let (tier, source, token, entry) = match component {
                Component::Entry => (0, self.prompt.len() + 2, JOB_OPENER[2], [2, 13, 0, 0, 0]),
                Component::Advance => (1, USER_ENTRY, self.prompt[USER_ENTRY], [2, 7, 2, 0, 435]),
            };
            step.proposal_raw[0..3].copy_from_slice(&[tier, 0, 1223]);
            step.proposal_raw[16..21].copy_from_slice(&entry);
            step.proposal_raw[21] = source as u32;
            step.proposal_raw[22] = token;
            step.stock_source = Some(source);
            step.stock_token = token;
        }

        fn copy(&self) -> PhysicalCopy<'_> {
            PhysicalCopy {
                prompt: &self.prompt,
                reply: &self.reply,
                steps: &self.steps,
                entry_index: REPEATED_ENTRY,
                user_entry: USER_ENTRY,
                period_source: PERIOD_SOURCE,
            }
        }

        fn miss(&self, index: usize, component: Component) -> MissEvent {
            let step = &self.steps[index];
            let (tier, entry, back, ahead, before, rank, winner) = match component {
                Component::Entry => (RowTier::Own, ENTRY_POINTER, 0, 2, 1085, 1, 13),
                Component::Advance => (RowTier::Shared, ADVANCE_POINTER, 7, 4, 268, 2, 7),
            };
            let anchor = self.prompt.len() - 1 - usize::from(back);
            let pointer = |back, ahead, before| Entry::Pointer {
                back,
                ahead,
                wide: false,
                before,
            };
            MissEvent {
                index,
                tier,
                form: 1223,
                form_index: 0,
                history: [0; 8],
                tail: 0,
                empty: false,
                rank: 0,
                slot: 0,
                right: ROW_RIGHT,
                wrong: 0,
                entry,
                dependency: Dependency::PointerStand {
                    start: self.prompt.len(),
                    floor: 0,
                    anchor: Some(anchor),
                    anchor_token: self.prompt.get(anchor).copied(),
                    preceding_token: self.prompt.get(anchor - 1).copied(),
                    reach: ahead,
                    before: Some(before),
                    wide: false,
                    stand_by: "pair",
                    failure: "no_bound_stand",
                },
                decision: Some(MissDecision {
                    proposal_raw: step.proposal_raw,
                    raw: step.raw,
                    incoming_cursor: step.decision.incoming_cursor,
                    lookup_cursor: step.decision.lookup_cursor,
                    active_before: None,
                    attempt_source: step.attempt_source,
                    action: step.action,
                    current_turn_floor: 0,
                    expected_copy: None,
                    witness: Some(ReadWitness {
                        origin: "selected_row",
                        minimum_right: ROW_RIGHT,
                        form: 1223,
                        form_index: 0,
                        history: [0; 8],
                        tail: 0,
                        empty: false,
                        rank,
                        slot: rank,
                        right: ROW_RIGHT,
                        wrong: 0,
                        entry: step.proposal_raw[16..21].try_into().unwrap(),
                        token: step.stock_token,
                        source: step.stock_source.unwrap(),
                        operator: pointer(winner, 0, 0),
                    }),
                }),
                resolution: "unresolved",
                certificate: None,
                operator: pointer(back, ahead, before),
            }
        }
    }

    fn step(
        index: usize,
        cursor: usize,
        source: usize,
        token: u32,
        action: &'static str,
        kind: u32,
    ) -> CursorStep {
        let mut raw = [0; STEP_WORDS];
        raw[0] = kind;
        raw[14] = cursor as u32;
        raw[16..].copy_from_slice(&[3, 0, 0, 0, 0, source as u32, token]);
        CursorStep {
            raw,
            proposal_raw: raw,
            stock_source: Some(source),
            stock_token: token,
            native_exhausted: false,
            active_before: None,
            active_after: None,
            attempt_source: Some(source),
            action,
            decision: CursorDecision {
                index,
                incoming_cursor: Some(cursor),
                lookup_cursor: Some(cursor),
                release_pending: false,
                release_consumed: false,
            },
            release_armed: false,
        }
    }

    #[test]
    fn requires_contiguous_actual_copy_including_the_physical_period() {
        let mut fixture = Fixture::new();
        assert!(fixture.copy().first_copy());
        assert_eq!(
            fixture.copy().advance_through_period(),
            Some(FIRST_ADVANCE..=PERIOD_INDEX)
        );

        fixture.steps[PERIOD_INDEX].decision.lookup_cursor = Some(USER_ENTRY);
        assert!(fixture.copy().advance_through_period().is_none());
        fixture.steps[PERIOD_INDEX].decision.lookup_cursor = Some(USER_ENTRY + 1);
        fixture.steps[PERIOD_INDEX].raw[21] = (fixture.prompt.len() + 5) as u32;
        assert!(fixture.copy().advance_through_period().is_none());
        fixture.steps[PERIOD_INDEX].raw[21] = PERIOD_SOURCE as u32;

        fixture.steps[FIRST_ADVANCE].proposal_raw[21] = (fixture.prompt.len() + 3) as u32;
        assert!(fixture.copy().advance_through_period().is_none());
        fixture.steps[FIRST_ADVANCE].proposal_raw[21] = USER_ENTRY as u32;
        fixture.steps[PERIOD_INDEX + 1].decision.incoming_cursor = Some(12);
        assert!(fixture.copy().advance_through_period().is_none());
        fixture.steps[PERIOD_INDEX + 1].decision.incoming_cursor = Some(PERIOD_SOURCE);

        fixture.steps.truncate(PERIOD_INDEX);
        assert!(fixture.copy().advance_through_period().is_none());
    }

    #[test]
    fn wrong_entry_and_stale_advance_are_isolated_presentations() {
        let fixture = Fixture::new();
        let copy = fixture.copy();
        for (policy, entry_outcome, advance_outcome, remaining) in [
            (
                CopyEvidencePolicy::Baseline,
                "disabled",
                "disabled",
                &[0, 1, 2][..],
            ),
            (CopyEvidencePolicy::Entry, "accepted", "disabled", &[1, 2]),
            (CopyEvidencePolicy::Advance, "disabled", "accepted", &[0]),
            (CopyEvidencePolicy::Both, "accepted", "accepted", &[]),
            (
                CopyEvidencePolicy::Wrong,
                "wrong_source_address",
                "accepted",
                &[0],
            ),
            (
                CopyEvidencePolicy::Stale,
                "accepted",
                "stale_cursor",
                &[1, 2],
            ),
        ] {
            let mut trace = RetryTrace::default();
            trace.events = vec![
                fixture.miss(REPEATED_ENTRY, Component::Entry),
                fixture.miss(FIRST_ADVANCE, Component::Advance),
                fixture.miss(PERIOD_INDEX, Component::Advance),
            ];
            let entry = trace
                .account_copy(policy, Component::Entry, &copy, REPEATED_ENTRY)
                .unwrap();
            assert_eq!(entry.outcome, entry_outcome);
            if matches!(policy, CopyEvidencePolicy::Wrong) {
                assert_eq!(entry.presented_source, Some(fixture.prompt.len() + 3));
                assert_eq!(entry.presented_token, Some(entry.token));
                assert_eq!(entry.presented_cursor, Some(entry.incoming_cursor));
            }
            for index in copy.advance_through_period().unwrap() {
                let advance = trace
                    .account_copy(policy, Component::Advance, &copy, index)
                    .unwrap();
                assert_eq!(advance.outcome, advance_outcome);
                if matches!(policy, CopyEvidencePolicy::Stale) {
                    assert_eq!(advance.presented_source, Some(advance.source));
                    assert_eq!(advance.presented_token, Some(advance.token));
                    assert_eq!(advance.presented_cursor, Some(advance.incoming_cursor - 1));
                }
            }
            assert_eq!(trace.unresolved_event_ordinals(), remaining);
            assert_eq!(trace.unresolved, !remaining.is_empty());
        }
    }

    #[test]
    fn rejects_other_form_misses_and_unbound_proposal_and_redecides_only_scope() {
        let fixture = Fixture::new();
        let copy = fixture.copy();
        let mut trace = RetryTrace::default();
        trace
            .events
            .push(fixture.miss(REPEATED_ENTRY, Component::Entry));
        trace.events[0].decision.as_mut().unwrap().proposal_raw[5] = 8;
        let evaluate = |trace: &mut RetryTrace| {
            trace
                .account_copy(
                    CopyEvidencePolicy::Both,
                    Component::Entry,
                    &copy,
                    REPEATED_ENTRY,
                )
                .unwrap()
                .outcome
        };
        assert_eq!(evaluate(&mut trace), "unverified_miss_cohort");
        assert_eq!(trace.unresolved_event_ordinals(), [0]);
        trace.events[0] = fixture.miss(REPEATED_ENTRY, Component::Entry);
        trace.events[0].form_index = 1;
        assert_eq!(evaluate(&mut trace), "no_scoped_miss");
        assert_eq!(trace.unresolved_event_ordinals(), [0]);
        trace.events[0] = fixture.miss(REPEATED_ENTRY, Component::Entry);
        assert_eq!(evaluate(&mut trace), "accepted");
        assert!(trace.unresolved_event_ordinals().is_empty());
        assert!(!trace.unresolved);
        trace
            .events
            .push(fixture.miss(PERIOD_INDEX + 1, Component::Advance));
        assert_eq!(trace.unresolved_event_ordinals(), [1]);
        assert!(trace.unresolved);
    }
}
