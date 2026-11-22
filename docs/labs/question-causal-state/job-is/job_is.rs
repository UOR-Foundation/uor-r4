use super::form_order::FormOrder;
use super::persistent_cursor_diagnostic::{CursorDecision, JOB_OPENER, NEWLINE, PERIOD};
use super::{saved, Entry, HeldRow, Hit, Named, Place, ROW_RIGHT};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JobIsMode {
    Native,
    Successor,
    Literal,
}

#[derive(Clone, Serialize)]
pub struct JobIs {
    pub mode: JobIsMode,
    pub event: Option<JobIsEvent>,
}

#[derive(Clone, Serialize)]
pub struct JobIsEvent {
    index: usize,
    incoming_cursor: Option<usize>,
    lookup_cursor: Option<usize>,
    job_source: Option<usize>,
    job_token: Option<u32>,
    successor_source: Option<usize>,
    successor_token: Option<u32>,
    status: &'static str,
    normal: Option<Read>,
    literal: Option<Read>,
    supplied: Option<Read>,
}

#[derive(Clone, Serialize)]
struct Read {
    entry: [u32; 5],
    token: u32,
    source: Option<usize>,
    slot: Option<usize>,
    rank: Option<usize>,
}

impl Read {
    fn new(named: Named, location: Option<(usize, usize)>) -> Self {
        Self {
            entry: saved::entry_fields(named.by),
            token: named.token,
            source: named.source,
            slot: location.map(|(slot, _)| slot),
            rank: location.map(|(_, rank)| rank),
        }
    }
}

type Held = (Named, usize, Hit);

fn candidate(row: Option<&HeldRow>, entry: Entry, at: &Place) -> Option<(Named, (usize, usize))> {
    let row = row?;
    row.ranked_slots(at.stand.reads.precise)
        .enumerate()
        .find_map(|(rank, slot)| {
            if row.entry[slot] != entry || row.count[slot] < ROW_RIGHT {
                return None;
            }
            Some((entry.name(at)?, (slot, rank)))
        })
}

fn authenticated_successor(
    at: &Place,
    decision: CursorDecision,
    source: usize,
    token: u32,
    bos: u32,
    eos: u32,
) -> Option<Named> {
    let absolute = at.start.checked_add(decision.index)?;
    let onset = absolute.checked_sub(2)?;
    if decision.incoming_cursor != Some(source)
        || decision.lookup_cursor != Some(source)
        || at.cursor != Some(source)
        || at.tokens.len() != absolute
        || source != at.start.checked_add(1)?
        || at.tokens.get(at.start..=source) != Some(&[JOB_OPENER[0], token])
        || at.tokens.get(onset.checked_sub(1)?..absolute) != Some(&[PERIOD, JOB_OPENER[0], token])
    {
        return None;
    }
    let successor = source.checked_add(1)?;
    let first_period = at
        .tokens
        .get(at.start..onset)?
        .iter()
        .position(|&word| word == PERIOD)?
        .checked_add(at.start)?;
    if successor >= first_period {
        return None;
    }
    // Use Next's integer read with its upper bound set to this completed
    // first sentence. The native prompt anchor remains fixed for all other reads.
    let reply_bound = Place {
        start: first_period,
        ..*at
    };
    let named = Entry::Next.name(&reply_bound)?;
    (named.source == Some(successor) && ![bos, eos, NEWLINE].contains(&named.token))
        .then_some(named)
}

impl JobIs {
    pub(super) fn observe(
        &mut self,
        order: &FormOrder,
        decision: CursorDecision,
        at: &Place,
        held: Option<Held>,
        ladder: Option<Named>,
        row: Option<&HeldRow>,
        bos: u32,
        eos: u32,
    ) -> Option<Named> {
        if !order.just_emitted(decision.index) {
            return None;
        }
        let normal = held.map(|(named, _, _)| named).or(ladder);
        let normal = normal.map(|named| {
            Read::new(
                named,
                candidate(row, named.by, at).map(|(_, location)| location),
            )
        });
        let literal = candidate(row, Entry::Token(JOB_OPENER[2]), at);
        let job = order.assistant_job();
        let successor = job.and_then(|(source, token)| {
            authenticated_successor(at, decision, source, token, bos, eos)
        });
        let supplied = match self.mode {
            JobIsMode::Native => None,
            JobIsMode::Successor => successor,
            JobIsMode::Literal if successor.is_some() => literal.map(|(named, _)| named),
            JobIsMode::Literal => None,
        };
        let status = if job.is_none_or(|(source, _)| {
            decision.incoming_cursor != Some(source) || decision.lookup_cursor != Some(source)
        }) {
            "job_source_unverified"
        } else if successor.is_none() {
            "successor_unavailable"
        } else if self.mode == JobIsMode::Native {
            "native"
        } else if supplied.is_some() {
            "supplied"
        } else {
            "literal_unavailable"
        };
        self.event = Some(JobIsEvent {
            index: decision.index,
            incoming_cursor: decision.incoming_cursor,
            lookup_cursor: decision.lookup_cursor,
            job_source: job.map(|(source, _)| source),
            job_token: job.map(|(_, token)| token),
            successor_source: successor.and_then(|named| named.source),
            successor_token: successor.map(|named| named.token),
            status,
            normal,
            literal: literal.map(|(named, location)| Read::new(named, Some(location))),
            supplied: supplied.map(|named| {
                let location = (self.mode == JobIsMode::Literal)
                    .then(|| literal.map(|(_, location)| location))
                    .flatten();
                Read::new(named, location)
            }),
        });
        supplied
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjunction::{Asked, Reads};

    #[test]
    fn successor_reads_live_token_and_authenticates_exact_address_and_boundary() {
        let asked = Asked::new(128, 0, 1);
        for successor in [JOB_OPENER[2], 777] {
            let mut tape = vec![0, JOB_OPENER[1], 44, 45];
            let start = tape.len();
            let source = start + 1;
            tape.extend([
                JOB_OPENER[0],
                JOB_OPENER[1],
                successor,
                22,
                PERIOD,
                71,
                72,
                PERIOD,
                JOB_OPENER[0],
                JOB_OPENER[1],
            ]);
            let read = |cursor, index, source| {
                let at = asked.place(&asked.stand, &tape, start, Some(cursor));
                authenticated_successor(
                    &at,
                    CursorDecision {
                        index,
                        incoming_cursor: Some(cursor),
                        lookup_cursor: Some(cursor),
                        release_pending: false,
                        release_consumed: false,
                    },
                    source,
                    JOB_OPENER[1],
                    0,
                    1,
                )
            };
            let result = read(source, 10, source).unwrap();
            assert_eq!(
                (result.token, result.source, result.by),
                (successor, Some(source + 1), Entry::Next)
            );
            assert!(read(1, 10, source).is_none());
            assert!(read(1, 10, 1).is_none());
            assert!(read(source, 9, source).is_none());
            assert!(read(source, 11, source).is_none());
        }
    }

    #[test]
    fn held_literal_has_own_slot_and_no_pointer_provenance() {
        let asked = Asked::new(128, 0, 1).with_reads(Reads {
            explain: true,
            agree: true,
            ..Reads::default()
        });
        let tape = [JOB_OPENER[2], 77, 88];
        let at = asked.place(&asked.stand, &tape, tape.len(), None);
        let pointer = Entry::Pointer {
            back: 2,
            ahead: 0,
            wide: false,
            before: 0,
        };
        let literal = Entry::Token(JOB_OPENER[2]);
        let mut row = HeldRow::default();
        row.entry[..2].copy_from_slice(&[pointer, literal]);
        row.count[..2].copy_from_slice(&[5, 5]);
        assert_eq!(pointer.name(&at).unwrap().source, Some(0));
        let (read, (slot, _)) = candidate(Some(&row), literal, &at).unwrap();
        assert_eq!((read.token, read.source, slot), (JOB_OPENER[2], None, 1));
        assert!(candidate(None, literal, &at).is_none());
    }
}
