use super::persistent_cursor_diagnostic::{CursorDecision, ASSISTANT_MARKER, NEWLINE, USER_MARKER};
use super::{Entry, Named, Place};

pub const HOME_OPENER: [u32; 3] = [617, 2097, 315];

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeEntryPolicy {
    Inherited,
    Rebase,
}

/// The independently validated fact address must also lie in the current
/// user turn, directly after the existing home relation and before the
/// final assistant marker. A standalone separator itself is a valid entry.
pub fn valid_home_entry(prompt: &[u32], eos: u32, job: usize, home: usize) -> bool {
    let Some(body) = prompt.strip_suffix(&ASSISTANT_MARKER) else {
        return false;
    };
    let Some(prior_eos) = body.iter().rposition(|&token| token == eos) else {
        return false;
    };
    let Some(after_eos) = body.get(prior_eos + 1..) else {
        return false;
    };
    let Some(user_marker) = after_eos
        .windows(USER_MARKER.len())
        .rposition(|w| w == USER_MARKER)
    else {
        return false;
    };
    let user_start = prior_eos + 1 + user_marker + USER_MARKER.len();
    let Some(&token) = body.get(home) else {
        return false;
    };
    job < prior_eos
        && ![0, eos, NEWLINE].contains(&token)
        && home.checked_sub(2).is_some_and(|before| {
            before >= user_start && body.get(before..home) == Some(&HOME_OPENER[1..])
        })
}

#[derive(serde::Serialize)]
pub struct HomeEntryEvent {
    index: usize,
    job_period_index: usize,
    eligible: bool,
    rebased: bool,
    action: &'static str,
    incoming_cursor: Option<usize>,
    lookup_cursor: Option<usize>,
    inherited_source: Option<usize>,
    inherited_token: Option<u32>,
    requested_source: usize,
    replacement_cursor: Option<usize>,
    actual_source: Option<usize>,
    actual_token: Option<u32>,
}

#[derive(serde::Serialize)]
pub struct HomeGate {
    policy: HomeEntryPolicy,
    requested_source: usize,
    job_period_index: Option<usize>,
    opener_matched: usize,
    phase: &'static str,
}

pub(super) struct HomeTrace {
    policy: HomeEntryPolicy,
    requested_source: usize,
    period: Option<usize>,
    matched: usize,
    closed: bool,
    event: Option<HomeEntryEvent>,
}

impl HomeTrace {
    pub(super) fn new(policy: HomeEntryPolicy, requested_source: usize) -> Self {
        Self {
            policy,
            requested_source,
            period: None,
            matched: 0,
            closed: false,
            event: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn step(
        &mut self,
        decision: CursorDecision,
        copied_job_period: bool,
        form_winner: bool,
        proposal: Named,
        named: &mut Named,
        at: &Place,
        eos: u32,
    ) {
        if self.closed {
            return;
        }
        let Some(period) = self.period else {
            if copied_job_period {
                self.period = Some(decision.index);
            }
            return;
        };
        if let Some(&expected) = HOME_OPENER.get(self.matched) {
            if *named == proposal && named.token == expected {
                self.matched += 1;
            } else {
                self.closed = true;
            }
            return;
        }

        self.closed = true;
        let rebased_cursor = self.requested_source.checked_sub(1);
        let mut event = self.event(decision, period, Some(proposal), Some(*named));
        if !form_winner {
            event.action = "non_form";
        } else if proposal.by != Entry::Next {
            event.action = "non_next";
        } else if *named != proposal
            || proposal.source.is_none()
            || at.cursor.and_then(|source| source.checked_add(1)) != proposal.source
        {
            event.action = "source_mismatch";
        } else if let Some(replacement) = Entry::Next
            .name(&Place {
                cursor: rebased_cursor,
                ..*at
            })
            .filter(|replacement| {
                replacement.source == Some(self.requested_source)
                    && ![0, eos, NEWLINE].contains(&replacement.token)
            })
        {
            event.eligible = true;
            if self.policy == HomeEntryPolicy::Rebase {
                *named = replacement;
                event.replacement_cursor = rebased_cursor;
                event.actual_source = named.source;
                event.actual_token = Some(named.token);
                event.rebased = true;
                event.action = "rebased";
            } else {
                event.action = "inherited";
            }
        } else {
            event.action = "unavailable";
        }
        self.event = Some(event);
    }

    pub(super) fn rebased_here(&self, index: usize) -> bool {
        self.event
            .as_ref()
            .is_some_and(|event| event.index == index && event.rebased)
    }

    pub(super) fn exhausted(&mut self, decision: CursorDecision) {
        if let Some(period) = self.period {
            if !self.closed && self.matched == HOME_OPENER.len() {
                let mut event = self.event(decision, period, None, None);
                event.action = "exhausted";
                self.event = Some(event);
                self.closed = true;
            }
        }
    }

    fn event(
        &self,
        decision: CursorDecision,
        period: usize,
        proposal: Option<Named>,
        emitted: Option<Named>,
    ) -> HomeEntryEvent {
        HomeEntryEvent {
            index: decision.index,
            job_period_index: period,
            eligible: false,
            rebased: false,
            action: "unavailable",
            incoming_cursor: decision.incoming_cursor,
            lookup_cursor: decision.lookup_cursor,
            inherited_source: proposal.and_then(|named| named.source),
            inherited_token: proposal.map(|named| named.token),
            requested_source: self.requested_source,
            replacement_cursor: None,
            actual_source: emitted.and_then(|named| named.source),
            actual_token: emitted.map(|named| named.token),
        }
    }

    pub(super) fn finish(self) -> (HomeGate, Option<HomeEntryEvent>) {
        let phase = if self.event.is_some() {
            "decided"
        } else if self.closed {
            "closed"
        } else if self.period.is_none() {
            "dormant"
        } else if self.matched == HOME_OPENER.len() {
            "ready"
        } else {
            "opening"
        };
        (
            HomeGate {
                policy: self.policy,
                requested_source: self.requested_source,
                job_period_index: self.period,
                opener_matched: self.matched,
                phase,
            },
            self.event,
        )
    }
}
