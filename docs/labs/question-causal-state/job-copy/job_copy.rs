use super::persistent_cursor_diagnostic::{CursorDecision, CursorStep, PERIOD};
use super::{saved, Entry, Named, Place};
use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct JobCopy {
    mode: &'static str,
    arm_index: usize,
    first_source: usize,
    period_source: usize,
    reads: Vec<CopyRead>,
    release: Option<Release>,
}

#[derive(Clone, Serialize)]
struct CopyRead {
    index: usize,
    entry: [u32; 5],
    token: u32,
    source: usize,
}

#[derive(Clone, Serialize)]
struct Release {
    index: usize,
    token: u32,
    source: usize,
}

impl JobCopy {
    pub(super) fn arm(
        index: usize,
        first_source: usize,
        period_source: usize,
        advanced: Named,
    ) -> Self {
        let mut copy = Self {
            mode: "persistent",
            arm_index: index,
            first_source,
            period_source,
            reads: Vec::new(),
            release: None,
        };
        copy.emitted(index, advanced);
        copy
    }

    pub(super) fn next(
        &self,
        decision: CursorDecision,
        at: &Place,
        prior: &CursorStep,
        bos: u32,
        eos: u32,
    ) -> Option<Named> {
        let previous = self.reads.last()?;
        let address = previous.source;
        if self.release.is_some()
            || decision.release_pending
            || decision.release_consumed
            || previous.index.checked_add(1)? != decision.index
            || prior.decision.index != previous.index
            || prior.action
                != if previous.index == self.arm_index {
                    "job_value_advance"
                } else {
                    "job_value_copy"
                }
            || prior.attempt_source != Some(address)
            || prior.raw[16..21] != previous.entry
            || prior.raw[21] != u32::try_from(address).ok()?
            || prior.raw[22] != previous.token
            || at.tokens.get(address) != Some(&previous.token)
            || decision.incoming_cursor != Some(address)
            || decision.lookup_cursor != Some(address)
            || at.cursor != Some(address)
            || self.period_source >= at.start
            || address >= self.period_source
            || at.tokens.get(self.period_source) != Some(&PERIOD)
        {
            return None;
        }
        let read = Entry::Next.name(&Place {
            start: self.period_source.checked_add(1)?,
            ..*at
        })?;
        let source = read.source?;
        (source == address.checked_add(1)?
            && source <= self.period_source
            && ![bos, eos].contains(&read.token)
            && (source == self.period_source) == (read.token == PERIOD))
            .then_some(read)
    }

    pub(super) fn emitted(&mut self, index: usize, named: Named) {
        let Some(source) = named.source else {
            return;
        };
        self.reads.push(CopyRead {
            index,
            entry: saved::entry_fields(named.by),
            token: named.token,
            source,
        });
        if source == self.period_source && named.token == PERIOD {
            self.release = Some(Release {
                index,
                token: named.token,
                source,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjunction::Asked;

    fn decision(index: usize, source: usize) -> CursorDecision {
        CursorDecision {
            index,
            incoming_cursor: Some(source),
            lookup_cursor: Some(source),
            release_pending: false,
            release_consumed: false,
        }
    }

    fn step(index: usize, named: Named, action: &'static str) -> CursorStep {
        let source = named.source.unwrap();
        let mut raw = [0; super::super::STEP_WORDS];
        raw[16..21].copy_from_slice(&saved::entry_fields(named.by));
        raw[21] = source as u32;
        raw[22] = named.token;
        CursorStep {
            raw,
            proposal_raw: raw,
            stock_source: None,
            stock_token: 1,
            native_exhausted: true,
            active_before: None,
            active_after: None,
            attempt_source: named.source,
            action,
            decision: decision(index, source - 1),
            release_armed: false,
        }
    }

    #[test]
    fn copies_varied_live_values_through_exact_period_and_releases_once() {
        let asked = Asked::new(128, 0, 1);
        for words in [&[73, 74][..], &[78, 88, 91], &[79, 83, 96, 115]] {
            let mut tape = vec![0, PERIOD, 7];
            tape.extend(words);
            let period = tape.len();
            tape.extend([PERIOD, 99, PERIOD]);
            let advanced = Named {
                by: Entry::Next,
                source: Some(3),
                token: words[0],
            };
            let mut copy = JobCopy::arm(12, 2, period, advanced);
            let mut prior = step(12, advanced, "job_value_advance");
            for address in 4..=period {
                let index = 12 + address - 3;
                let at = asked.place(&asked.stand, &tape, tape.len(), Some(address - 1));
                let next = copy
                    .next(decision(index, address - 1), &at, &prior, 0, 1)
                    .unwrap();
                assert_eq!(next.source, Some(address));
                assert_eq!(next.token, tape[address]);
                copy.emitted(index, next);
                prior = step(index, next, "job_value_copy");
            }
            let release = copy.release.as_ref().unwrap();
            assert_eq!(release.source, period);
            assert_eq!(release.index, 12 + period - 3);
            let at = asked.place(&asked.stand, &tape, tape.len(), Some(period));
            assert!(copy
                .next(decision(release.index + 1, period), &at, &prior, 0, 1)
                .is_none());
        }
    }

    #[test]
    fn rejects_same_token_wrong_address_stale_cursor_early_period_and_bad_boundary() {
        let asked = Asked::new(128, 0, 1);
        let advanced = Named {
            by: Entry::Next,
            source: Some(3),
            token: 73,
        };
        let prior = step(12, advanced, "job_value_advance");
        let copy = JobCopy::arm(12, 2, 5, advanced);
        let tape = [0, 73, 7, 73, 74, PERIOD, 9, PERIOD];
        let at = asked.place(&asked.stand, &tape, tape.len(), Some(3));
        let wrong = step(
            12,
            Named {
                source: Some(1),
                ..advanced
            },
            "job_value_advance",
        );
        assert!(copy.next(decision(13, 3), &at, &wrong, 0, 1).is_none());
        assert!(copy.next(decision(13, 1), &at, &prior, 0, 1).is_none());
        for (bad_tape, start) in [
            ([0, 73, 7, 73, PERIOD, PERIOD, 9, PERIOD], 8),
            ([0, 73, 7, 73, 74, 99, 9, PERIOD], 8),
            (tape, 5),
            ([0, 73, 7, 73, 1, PERIOD, 9, PERIOD], 8),
        ] {
            let at = asked.place(&asked.stand, &bad_tape, start, Some(3));
            assert!(copy.next(decision(13, 3), &at, &prior, 0, 1).is_none());
        }
    }
}
