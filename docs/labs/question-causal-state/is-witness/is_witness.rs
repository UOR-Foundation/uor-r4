use super::super::{
    form_order::FormOrder,
    persistent_cursor_diagnostic::{CursorArm, CursorStep, JOB_OPENER, PERIOD},
    NO_WORD, ROW_RIGHT,
};
use super::{Dependency, MissEvent, RetryTrace, RowTier};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum IsWitnessPolicy {
    Baseline,
    Authenticated,
    Wrong,
}

#[derive(Serialize)]
pub struct IsWitnessResult {
    policy: IsWitnessPolicy,
    candidate_event: Option<usize>,
    expected_source: Option<usize>,
    presented_source: Option<usize>,
    presented_token: Option<u32>,
    outcome: &'static str,
    retry_event_ordinals: Vec<usize>,
}

impl RetryTrace {
    pub(in super::super) fn finish_is_witness(
        &mut self,
        policy: IsWitnessPolicy,
        arm: CursorArm,
        order: Option<&FormOrder>,
        prompt: &[u32],
        reply: &[u32],
        steps: &[CursorStep],
        eos: u32,
    ) -> IsWitnessResult {
        let mut result = IsWitnessResult {
            policy,
            candidate_event: None,
            expected_source: None,
            presented_source: None,
            presented_token: None,
            outcome: "out_of_scope",
            retry_event_ordinals: Vec::new(),
        };
        if let CursorArm::Combined(user_entry) = arm {
            self.account_is(&mut result, user_entry, order, prompt, reply, steps, eos);
        }
        result.retry_event_ordinals = self.is_retry_events();
        result
    }

    fn is_retry_events(&mut self) -> Vec<usize> {
        let ordinals: Vec<_> = self
            .events
            .iter()
            .enumerate()
            .filter_map(|(ordinal, miss)| (miss.resolution == "unresolved").then_some(ordinal))
            .collect();
        self.unresolved = !ordinals.is_empty();
        ordinals
    }

    fn account_is(
        &mut self,
        result: &mut IsWitnessResult,
        user_entry: usize,
        order: Option<&FormOrder>,
        prompt: &[u32],
        reply: &[u32],
        steps: &[CursorStep],
        eos: u32,
    ) {
        let Some((index, step)) = steps
            .iter()
            .enumerate()
            .find(|(_, step)| step.action == "job_is_successor")
        else {
            return;
        };
        let mut candidates = self
            .events
            .iter_mut()
            .enumerate()
            .filter(|(_, miss)| target(miss, index, prompt.len()));
        let Some((ordinal, miss)) = candidates.next() else {
            result.outcome = "no_scoped_miss";
            return;
        };
        if candidates.next().is_some() {
            result.outcome = "ambiguous_scoped_miss";
            return;
        }
        result.candidate_event = Some(ordinal);
        let [_, job, is] = JOB_OPENER;
        let Some(order) = order else { return };
        let Some(prior) = index.checked_sub(1).and_then(|i| steps.get(i)) else {
            return;
        };
        let Some(job_source) = verified_job_source(prior, prompt.len(), reply, index) else {
            result.outcome = "unverified_prior_job";
            return;
        };
        let expected = job_source + 1;
        result.expected_source = Some(expected);
        if !order.just_emitted(index)
            || order.assistant_job() != Some((job_source, job))
            || order
                .job_is()
                .and_then(|read| read.emitted_is_source(index + 1, step))
                != Some(expected)
            || !order
                .job_is()
                .is_some_and(|read| read.normal_matches_retry_cohort(index, step, miss.empty))
            || !actual_is(step, job_source, expected, is)
            || !same_cohort(miss, step, prompt)
        {
            result.outcome = "unverified_emission_or_cohort";
            return;
        }
        let offered = match result.policy {
            IsWitnessPolicy::Baseline => {
                result.outcome = "baseline";
                return;
            }
            IsWitnessPolicy::Authenticated => Some((expected, is)),
            IsWitnessPolicy::Wrong => original_user_is(prompt, user_entry, eos)
                .or_else(|| {
                    step.stock_source
                        .filter(|&source| prompt.get(source) == Some(&is))
                })
                .or_else(|| prompt.iter().position(|&word| word == is))
                .map(|source| (source, is)),
        };
        result.presented_source = offered.map(|(source, _)| source);
        result.presented_token = offered.map(|(_, token)| token);
        result.outcome = account_presented(miss, offered, expected, is);
    }
}

fn target(miss: &MissEvent, index: usize, start: usize) -> bool {
    miss.index == index
        && miss.form == 1223
        && miss.form_index == 0
        && matches!(miss.tier, RowTier::Own)
        && miss.rank == 0
        && miss.slot == 0
        && miss.right >= ROW_RIGHT
        && miss.wrong == 0
        && miss.entry == [2, 0, 2, 0, 1085]
        && miss.resolution == "unresolved"
        && matches!(miss.dependency, Dependency::PointerStand {
            start: bound, stand_by: "pair", failure: "no_bound_stand", ..
        } if start == bound)
}

fn verified_job_source(
    prior: &CursorStep,
    start: usize,
    reply: &[u32],
    index: usize,
) -> Option<usize> {
    let job_source = usize::try_from(prior.raw[21]).ok()?;
    if job_source != start.checked_add(1)? {
        return None;
    }
    let first = reply.get(..index)?;
    let period = first.iter().position(|&word| word == PERIOD)?;
    (first.starts_with(&JOB_OPENER)
        && period >= JOB_OPENER.len()
        && period < index.checked_sub(2)?
        && first.ends_with(&[PERIOD, JOB_OPENER[0], JOB_OPENER[1]])
        && prior.decision.index.checked_add(1) == Some(index)
        && prior.raw[16..21] == [2, 7, 0, 0, 0]
        && prior.raw[22] == JOB_OPENER[1])
        .then_some(job_source)
}

fn actual_is(step: &CursorStep, job: usize, expected: usize, is: u32) -> bool {
    step.decision.incoming_cursor == Some(job)
        && step.decision.lookup_cursor == Some(job)
        && step.attempt_source == Some(expected)
        && step.raw[0] == 5
        && step.raw[16..21] == [3, 0, 0, 0, 0]
        && u32::try_from(expected).ok() == Some(step.raw[21])
        && step.raw[22] == is
}

fn same_cohort(miss: &MissEvent, step: &CursorStep, prompt: &[u32]) -> bool {
    let Some(decision) = &miss.decision else {
        return false;
    };
    let raw = step.proposal_raw;
    if decision.raw != step.raw
        || decision.proposal_raw != raw
        || decision.action != "job_is_successor"
        || step.native_exhausted
        || raw[0] != 0
        || raw[1..3] != [0, miss.form]
        || raw[4] != u32::from(miss.empty)
        || raw[5] != miss.tail
        || raw[6..14] != miss.history
    {
        return false;
    }
    if miss.empty {
        return decision.witness.is_none()
            && raw[16..] == [1, 0, 0, 0, JOB_OPENER[2], NO_WORD, JOB_OPENER[2]];
    }
    decision.witness.is_some_and(|read| {
        read.origin == "selected_row"
            && read.form == miss.form
            && read.form_index == miss.form_index
            && read.history == miss.history
            && read.tail == miss.tail
            && read.empty == miss.empty
            && read.rank == 1
            && read.slot == 1
            && read.right >= ROW_RIGHT
            && read.entry == [2, 13, 0, 0, 0]
            && raw[16..21] == read.entry
            && step.stock_source == Some(read.source)
            && step.stock_token == read.token
            && u32::try_from(read.source).ok() == Some(raw[21])
            && raw[22] == read.token
            && prompt.get(read.source) == Some(&read.token)
    })
}

fn original_user_is(prompt: &[u32], entry: usize, eos: u32) -> Option<usize> {
    let is = entry.checked_sub(1)?;
    let job = is.checked_sub(1)?;
    let boundary = prompt.iter().position(|&word| word == eos)?;
    (is < boundary && prompt.get(job..=is) == Some(&JOB_OPENER[1..])).then_some(is)
}

fn account_presented(
    miss: &mut MissEvent,
    offered: Option<(usize, u32)>,
    expected: usize,
    token: u32,
) -> &'static str {
    let outcome = witness_outcome(offered, expected, token);
    if outcome == "accepted" {
        miss.resolution = "is_alternative";
    }
    outcome
}

fn witness_outcome(offered: Option<(usize, u32)>, expected: usize, token: u32) -> &'static str {
    match offered {
        None => "no_alternate_address",
        Some((source, _)) if source != expected => "wrong_source_address",
        Some((_, word)) if word != token => "wrong_token",
        Some(_) => "accepted",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authenticates_source_and_token_independently() {
        assert_eq!(witness_outcome(Some((30, 435)), 30, 435), "accepted");
        assert_eq!(
            witness_outcome(Some((10, 435)), 30, 435),
            "wrong_source_address"
        );
        assert_eq!(witness_outcome(Some((30, 432)), 30, 435), "wrong_token");
        assert_eq!(witness_outcome(None, 30, 435), "no_alternate_address");
    }

    fn step(index: usize, incoming_cursor: usize, source: u32) -> CursorStep {
        use super::super::super::persistent_cursor_diagnostic::CursorDecision;
        let mut raw = [0; super::super::STEP_WORDS];
        raw[0] = 5;
        raw[16..].copy_from_slice(&[3, 0, 0, 0, 0, source, JOB_OPENER[2]]);
        CursorStep {
            raw,
            proposal_raw: [0; super::super::STEP_WORDS],
            stock_source: None,
            stock_token: JOB_OPENER[2],
            native_exhausted: false,
            active_before: None,
            active_after: None,
            attempt_source: Some(source as usize),
            action: "job_is_successor",
            decision: CursorDecision {
                index,
                incoming_cursor: Some(incoming_cursor),
                lookup_cursor: Some(incoming_cursor),
                release_pending: false,
                release_consumed: false,
            },
            release_armed: false,
        }
    }

    #[test]
    fn actual_successor_read_rejects_corrupt_source_cursor_and_token() {
        let mut current = step(7, 21, 22);
        assert!(actual_is(&current, 21, 22, 435));
        current.raw[21] = 10;
        assert!(!actual_is(&current, 21, 22, 435));
        current.raw[21] = 22;
        current.raw[22] = 436;
        assert!(!actual_is(&current, 21, 22, 435));
        current.raw[22] = 435;
        current.decision.lookup_cursor = Some(20);
        assert!(!actual_is(&current, 21, 22, 435));
    }

    #[test]
    fn prior_read_requires_original_assistant_span_and_repeated_boundary() {
        let mut prior = step(6, 21, 21);
        prior.raw[16..].copy_from_slice(&[2, 7, 0, 0, 0, 21, JOB_OPENER[1]]);
        let mut reply = [2997, 1541, 435, 99, PERIOD, 2997, 1541];
        assert_eq!(verified_job_source(&prior, 20, &reply, 7), Some(21));
        reply[4] = 51;
        assert_eq!(verified_job_source(&prior, 20, &reply, 7), None);
        reply[4] = PERIOD;
        prior.raw[21] = 10;
        assert_eq!(verified_job_source(&prior, 20, &reply, 7), None);
    }

    fn miss(index: usize) -> MissEvent {
        use super::super::Entry;
        MissEvent {
            index,
            tier: RowTier::Own,
            form: 1223,
            form_index: 0,
            history: [0; 8],
            tail: 1541,
            empty: false,
            rank: 0,
            slot: 0,
            right: ROW_RIGHT,
            wrong: 0,
            entry: [2, 0, 2, 0, 1085],
            dependency: Dependency::PointerStand {
                start: 20,
                floor: 0,
                anchor: Some(19),
                anchor_token: Some(28),
                preceding_token: None,
                reach: 2,
                before: Some(1085),
                wide: false,
                stand_by: "pair",
                failure: "no_bound_stand",
            },
            decision: None,
            resolution: "unresolved",
            certificate: None,
            operator: Entry::Pointer {
                back: 0,
                ahead: 2,
                wide: false,
                before: 1085,
            },
        }
    }

    #[test]
    fn accepted_sole_event_clears_retry_but_wrong_address_and_other_events_keep_it() {
        let mut trace = RetryTrace::default();
        trace.events.push(miss(7));
        assert!(target(&trace.events[0], 7, 20));
        assert!(!target(&trace.events[0], 6, 20));
        assert!(!target(&trace.events[0], 7, 21));
        trace.events[0].slot = 1;
        assert!(!target(&trace.events[0], 7, 20));
        trace.events[0].slot = 0;

        assert_eq!(
            account_presented(&mut trace.events[0], Some((10, 435)), 22, 435),
            "wrong_source_address"
        );
        assert_eq!(trace.is_retry_events(), [0]);
        assert!(trace.unresolved);
        assert_eq!(
            account_presented(&mut trace.events[0], Some((22, 435)), 22, 435),
            "accepted"
        );
        assert!(trace.is_retry_events().is_empty());
        assert!(!trace.unresolved);
        assert!(matches!(
            trace.events[0].dependency,
            Dependency::PointerStand {
                failure: "no_bound_stand",
                ..
            }
        ));

        trace.events.insert(0, miss(6));
        trace.events.push(miss(8));
        assert_eq!(trace.is_retry_events(), [0, 2]);
        assert!(trace.unresolved);
    }

    #[test]
    fn original_user_read_must_be_consecutive_and_before_first_eos() {
        let tape = [55, 1541, 435, 99, 1, 1541, 435, 98];
        assert_eq!(original_user_is(&tape, 3, 1), Some(2));
        assert_eq!(original_user_is(&tape, 7, 1), None);
        assert_eq!(original_user_is(&tape, 4, 1), None);
        assert_eq!(original_user_is(&[55, 1541, 434, 99, 1], 3, 1), None);
    }
}
