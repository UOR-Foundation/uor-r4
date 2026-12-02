use super::job_value::{authenticated_user, original_user_read, JobValue, JobValueMode};
use super::persistent_cursor_diagnostic::{CursorDecision, CursorStep};
use super::{saved, Entry, Named, Place};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JobAdvanceMode {
    Native,
    Advance,
}

#[derive(Clone, Serialize)]
pub struct JobAdvance {
    pub(super) mode: JobAdvanceMode,
    pub(super) event: Option<Event>,
}

#[derive(Clone, Serialize)]
pub(super) struct Event {
    index: usize,
    status: &'static str,
    incoming_cursor: Option<usize>,
    lookup_cursor: Option<usize>,
    first_source: usize,
    span_end: usize,
    native: Option<Read>,
    successor: Option<Read>,
    supplied: Option<Read>,
}

#[derive(Clone, Serialize)]
struct Read {
    entry: [u32; 5],
    token: u32,
    source: Option<usize>,
}

impl From<Named> for Read {
    fn from(named: Named) -> Self {
        Self {
            entry: saved::entry_fields(named.by),
            token: named.token,
            source: named.source,
        }
    }
}

fn successor(
    at: &Place,
    decision: CursorDecision,
    native: Named,
    first: Named,
    span_end: usize,
    bos: u32,
    eos: u32,
) -> Option<Named> {
    let address = first.source?;
    if native.source != Some(address)
        || native.token != first.token
        || decision.incoming_cursor != Some(address)
        || decision.lookup_cursor != Some(address)
        || at.cursor != Some(address)
        || decision.release_pending
        || decision.release_consumed
    {
        return None;
    }
    let next = Entry::Next.name(&Place {
        start: span_end,
        ..*at
    })?;
    (next.source == address.checked_add(1)
        && next.source? < span_end
        && ![bos, eos].contains(&next.token))
    .then_some(next)
}

impl JobAdvance {
    pub(super) fn observe(
        &mut self,
        value: &JobValue,
        decision: CursorDecision,
        at: &Place,
        native: Option<Named>,
        actual: Option<Named>,
        steps: &[CursorStep],
        bos: u32,
        eos: u32,
    ) -> Option<Named> {
        if self.event.is_some() || value.mode != JobValueMode::User {
            return None;
        }
        let prior = steps.last()?;
        let source = value.emitted_user_source(decision.index, prior)?;
        let first = authenticated_user(at, source, bos, eos, steps)?;
        let (_, period_offset) = original_user_read(at, source, bos, eos)?;
        let span_end = source.checked_add(period_offset)?;
        let repeated = native.filter(|read| {
            Some(*read) == actual && read.source == Some(source) && read.token == first.token
        });
        let successor =
            repeated.and_then(|read| successor(at, decision, read, first, span_end, bos, eos));
        let (status, supplied) = match (repeated, successor, self.mode) {
            (None, _, _) => ("not_reread", None),
            (_, None, _) => ("unavailable", None),
            (_, Some(_), JobAdvanceMode::Native) => ("native", None),
            (_, Some(read), JobAdvanceMode::Advance) => ("advanced", Some(read)),
        };
        self.event = Some(Event {
            index: decision.index,
            status,
            incoming_cursor: decision.incoming_cursor,
            lookup_cursor: decision.lookup_cursor,
            first_source: source,
            span_end,
            native: native.map(Read::from),
            successor: successor.map(Read::from),
            supplied: supplied.map(Read::from),
        });
        supplied
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjunction::{Asked, Named};

    #[test]
    fn reads_changed_live_token_and_rejects_wrong_source_cursor_and_boundary() {
        let asked = Asked::new(128, 0, 1);
        let source = 2;
        let first = Named {
            by: Entry::Next,
            token: 7,
            source: Some(source),
        };
        let decision = CursorDecision {
            index: 4,
            incoming_cursor: Some(source),
            lookup_cursor: Some(source),
            release_pending: false,
            release_consumed: false,
        };
        for token in [73, 74] {
            let tape = [0, 7, 7, token, 15, 7];
            let at = asked.place(&asked.stand, &tape, 5, Some(source));
            assert_eq!(
                successor(&at, decision, first, first, 4, 0, 1),
                Some(Named {
                    by: Entry::Next,
                    token,
                    source: Some(source + 1)
                })
            );
            let wrong = Named {
                source: Some(1),
                ..first
            };
            assert!(successor(&at, decision, wrong, first, 4, 0, 1).is_none());
            let stale = CursorDecision {
                incoming_cursor: Some(1),
                ..decision
            };
            assert!(successor(&at, stale, first, first, 4, 0, 1).is_none());
            assert!(successor(&at, decision, first, first, 3, 0, 1).is_none());
        }
    }
}
