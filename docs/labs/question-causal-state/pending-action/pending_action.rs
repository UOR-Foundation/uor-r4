use super::instruction_carry::{
    source_finish::{
        repeated_job_period, verified_pair, PairOrder, PendingInference, PhysicalPeriod,
    },
    State,
};
use super::persistent_cursor_diagnostic::{CursorDecision, CursorStep, JOB_OPENER, PERIOD};
use super::role_handoff::Span;
use super::{job_relation::read_from, FormLookup, Named, Place};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Mode {
    None,
    Job,
    Inferred,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Branch {
    SavedJob,
    NativeJob,
    Terminal,
    NativeFallback,
}

#[derive(Serialize)]
struct Opportunity {
    index: usize,
    order: PairOrder,
    first_period: PhysicalPeriod,
    second_period: PhysicalPeriod,
    branch: Branch,
}

#[derive(Serialize)]
struct Opening {
    index: usize,
    exact_lookup: Option<FormLookup>,
    reread: bool,
    emitted_token: Option<u32>,
    consumed: bool,
}

#[derive(Serialize)]
struct Read {
    index: usize,
    source: usize,
    token: u32,
    cursor: usize,
    incoming_cursor: Option<usize>,
    lookup_cursor: Option<usize>,
}

#[derive(Serialize)]
struct Terminal {
    index: usize,
    state: Option<State>,
    token: Option<u32>,
    source: Option<usize>,
}

#[derive(Serialize)]
pub(super) struct PendingAction {
    mode: Mode,
    bit: Option<bool>,
    inference: Option<PendingInference>,
    opportunity: Option<Opportunity>,
    opening: Option<Opening>,
    reads: Vec<Read>,
    repeated_period: Option<PhysicalPeriod>,
    terminal: Option<Terminal>,
    status: &'static str,
    #[serde(skip)]
    span: Option<Span>,
}

impl PendingAction {
    pub(super) fn new(mode: Mode, prompt: &[u32], bos: u32, eos: u32) -> Self {
        let inference = (mode == Mode::Inferred).then(|| PendingInference::read(prompt, bos, eos));
        let bit = match mode {
            Mode::None => Some(false),
            Mode::Job => Some(true),
            Mode::Inferred => inference.as_ref().and_then(|result| result.bit),
        };
        Self {
            mode,
            bit,
            inference,
            opportunity: None,
            opening: None,
            reads: Vec::new(),
            repeated_period: None,
            terminal: None,
            status: "verified_pair_not_reached",
            span: None,
        }
    }

    pub(super) fn begin(&mut self, prompt: &[u32], steps: &[CursorStep], job: usize, home: usize) {
        let Some(last) = steps.last().filter(|step| step.raw[22] == PERIOD) else {
            return;
        };
        if let Some(event) = &self.opportunity {
            if matches!(event.branch, Branch::SavedJob | Branch::NativeJob)
                && self.repeated_period.is_none()
                && last.decision.index >= event.index
            {
                self.repeated_period = repeated_job_period(prompt, steps, event.index, job);
                if self.repeated_period.is_some() {
                    self.status = "repeated_period_verified";
                }
            }
            return;
        }
        let Some((order, first_period, second_period)) = verified_pair(prompt, steps, job, home)
            .filter(|(_, _, second)| second.index == last.decision.index)
        else {
            return;
        };
        let branch = match (self.bit, order) {
            (None, _) => Branch::NativeFallback,
            (Some(false), _) => Branch::Terminal,
            (Some(true), PairOrder::HomeFirst) => Branch::SavedJob,
            (Some(true), PairOrder::JobFirst) => Branch::NativeJob,
        };
        self.status = match branch {
            Branch::NativeFallback => "inference_abstained",
            Branch::Terminal => "no_job_pending",
            Branch::SavedJob => "saved_job_pending",
            Branch::NativeJob => "native_job_pending",
        };
        self.opportunity = Some(Opportunity {
            index: steps.len(),
            order,
            first_period,
            second_period,
            branch,
        });
    }

    pub(super) fn at_opportunity(&self, index: usize, branch: Branch) -> bool {
        self.opportunity
            .as_ref()
            .is_some_and(|event| event.index == index && event.branch == branch)
    }

    pub(super) fn restore(&self, index: usize, inherited: bool) -> bool {
        let Some(event) = &self.opportunity else {
            return inherited;
        };
        if self.terminal.is_some() {
            return false;
        }
        match event.branch {
            Branch::NativeFallback => inherited,
            Branch::Terminal => event.index == index,
            Branch::SavedJob | Branch::NativeJob => self
                .repeated_period
                .is_some_and(|period| period.index + 1 == index),
        }
    }

    pub(super) fn opening_read(&mut self, index: usize, lookup: Option<FormLookup>, found: bool) {
        self.opening = Some(Opening {
            index,
            exact_lookup: lookup,
            reread: found,
            emitted_token: None,
            consumed: false,
        });
        self.status = if found {
            "saved_job_reread"
        } else {
            "saved_job_opening_miss"
        };
    }

    pub(super) fn opening_emitted(&mut self, index: usize, emitted: Named, consumed: bool) {
        if let Some(opening) = self
            .opening
            .as_mut()
            .filter(|opening| opening.index == index)
        {
            opening.emitted_token = Some(emitted.token);
            opening.consumed = consumed;
            if opening.reread && !consumed {
                self.status = "saved_job_emission_mismatch";
            }
        }
    }

    pub(super) fn reads_next(&self, index: usize) -> bool {
        self.repeated_period.is_none()
            && self.reads.last().is_none_or(|read| read.token != PERIOD)
            && self
                .opening
                .as_ref()
                .is_some_and(|opening| opening.consumed && index > opening.index)
    }

    pub(super) fn next(
        &mut self,
        decision: CursorDecision,
        at: &Place,
        verify: impl FnOnce() -> Option<Span>,
    ) -> Option<Named> {
        if self.reads.is_empty() {
            self.span = verify();
        }
        let Some(span) = self.span else {
            self.status = "repeat_source_unverified";
            return None;
        };
        let source = span.start.checked_sub(2)? + self.reads.len();
        let read = (source <= span.period
            && self.reads.last().map_or_else(
                || {
                    self.opening
                        .as_ref()
                        .is_some_and(|opening| opening.index + 1 == decision.index)
                        && at.tokens.last() == Some(&JOB_OPENER[0])
                },
                |prior| {
                    prior.index + 1 == decision.index
                        && decision.incoming_cursor == Some(prior.source)
                        && decision.lookup_cursor == Some(prior.source)
                },
            ))
        .then(|| read_from(at, source))
        .flatten()
        .map(|(named, _)| named);
        if read.is_none() {
            self.status = "repeat_cursor_mismatch";
        }
        read
    }

    pub(super) fn copied(&mut self, decision: CursorDecision, named: Named) {
        if let Some((source, cursor)) = named
            .source
            .and_then(|source| Some((source, source.checked_sub(1)?)))
        {
            self.reads.push(Read {
                index: decision.index,
                source,
                token: named.token,
                cursor,
                incoming_cursor: decision.incoming_cursor,
                lookup_cursor: decision.lookup_cursor,
            });
        }
    }

    pub(super) fn terminal(&mut self, index: usize, state: Option<State>, emitted: Option<Named>) {
        self.terminal = Some(Terminal {
            index,
            state,
            token: emitted.map(|named| named.token),
            source: emitted.and_then(|named| named.source),
        });
    }
}
