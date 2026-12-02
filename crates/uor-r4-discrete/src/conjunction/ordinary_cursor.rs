//! Authenticated continuation over the current user turn's original token tape.

use super::{Entry, Named, Place};
use serde::Serialize;
use std::ops::Range;

/// Prompt framing and punctuation from the ordinary client and its tokenizer.
#[derive(Debug, Clone)]
pub struct CursorInput<'a> {
    /// Absolute token addresses of the current user message, without role framing.
    pub user_content: Range<usize>,
    /// The tokenizer's exact period token.
    pub period: u32,
    /// Exact punctuation tokens that delimit non-period sentences.
    pub other_sentence_ends: &'a [u32],
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(tag = "transition", rename_all = "snake_case")]
pub(super) enum CursorEvent {
    #[default]
    Idle,
    Connector {
        source: usize,
        period: usize,
        agreement: bool,
    },
    Acquired {
        source: usize,
        period: usize,
        agreement: bool,
    },
    Advanced {
        source: usize,
        period: usize,
    },
    Released {
        source: usize,
    },
    Cleared {
        reason: ClearReason,
        expected: Option<usize>,
        proposed: Option<usize>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ClearReason {
    UnverifiedOrigin,
    EntryMismatch,
    CursorMismatch,
    ConflictingAddress,
}

#[derive(Debug, Clone, Copy)]
struct Claim {
    last: usize,
    period: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(super) struct ValueOrigin {
    pub source: usize,
    pub period: usize,
}

#[derive(Debug, Default)]
enum State {
    #[default]
    Idle,
    Pending(Claim, bool),
    Active(Claim),
}

/// A single generation attempt's claim over one user assertion.
#[derive(Debug, Default)]
pub(super) struct ValueCursor {
    state: State,
}

impl ValueCursor {
    /// Start the same physical continuation used by a verified pointer.
    pub(super) fn acquire_copy(&mut self, origin: ValueOrigin) -> CursorEvent {
        self.state = State::Active(Claim {
            last: origin.source,
            period: origin.period,
        });
        CursorEvent::Acquired {
            source: origin.source,
            period: origin.period,
            agreement: false,
        }
    }

    pub(super) fn step(
        &mut self,
        input: &CursorInput<'_>,
        at: &Place<'_>,
        candidate: Option<Named>,
        agreed: bool,
    ) -> (Option<Named>, CursorEvent) {
        let proposed = candidate.and_then(|named| named.source);
        let clear = |reason, expected| {
            (
                candidate,
                CursorEvent::Cleared {
                    reason,
                    expected,
                    proposed,
                },
            )
        };
        let (claim, pending) = match std::mem::take(&mut self.state) {
            State::Idle => return self.enter(input, at, candidate, agreed),
            State::Pending(claim, agreement) => (claim, Some(agreement)),
            State::Active(claim) => (claim, None),
        };

        let expected = claim.last.checked_add(1);
        let Some(next) = claim.next(input, at) else {
            return clear(ClearReason::CursorMismatch, expected);
        };
        let source = claim.last + 1;
        let following = Claim {
            last: source,
            ..claim
        };
        if let Some(agreement) = pending {
            let authentic = candidate.is_some_and(|read| {
                read.source == next.source && read.token == next.token && physical_read(at, read)
            });
            if !authentic || source == claim.period {
                return clear(ClearReason::EntryMismatch, expected);
            }
            self.state = State::Active(following);
            return (
                candidate,
                CursorEvent::Acquired {
                    source,
                    period: claim.period,
                    agreement,
                },
            );
        }

        // An equal spelling with a contradictory address cannot authenticate
        // the next step. A different native token can be a stalled/reversed
        // read, which the already verified cursor is allowed to advance past.
        if candidate.is_some_and(|read| {
            read.token == next.token && read.source.is_some() && read.source != next.source
        }) {
            return clear(ClearReason::ConflictingAddress, expected);
        }
        if source == claim.period {
            return (Some(next), CursorEvent::Released { source });
        }
        self.state = State::Active(following);
        (
            Some(next),
            CursorEvent::Advanced {
                source,
                period: claim.period,
            },
        )
    }

    fn enter(
        &mut self,
        input: &CursorInput<'_>,
        at: &Place<'_>,
        candidate: Option<Named>,
        agreed: bool,
    ) -> (Option<Named>, CursorEvent) {
        let idle = (candidate, CursorEvent::Idle);
        let Some(read) = candidate else { return idle };
        let Entry::Pointer {
            back,
            ahead,
            before,
            ..
        } = read.by
        else {
            return idle;
        };
        let Some(source) = read.source else {
            return idle;
        };
        let Some(role) = source.checked_sub(usize::from(ahead)) else {
            return idle;
        };
        let Some(anchor) = at.start.checked_sub(1 + usize::from(back)) else {
            return idle;
        };
        let Some(reply) = at.tokens.get(at.start..) else {
            return idle;
        };
        let (key, connector) = match (ahead, reply) {
            (1, [.., key]) if *key == u32::from(before) => (*key, read.token),
            (2, [.., key, connector]) if *connector == u32::from(before) => (*key, *connector),
            _ => return idle,
        };
        let unverified = (
            candidate,
            CursorEvent::Cleared {
                reason: ClearReason::UnverifiedOrigin,
                expected: None,
                proposed: Some(source),
            },
        );
        if !(agreed && ahead == 1 || physical_read(at, read))
            || at.tokens.get(anchor) != Some(&key)
            || at.tokens.get(source) != Some(&read.token)
        {
            return unverified;
        }
        let Some(period) = original_period(input, at, anchor, role, [key, connector]) else {
            return unverified;
        };
        let claim = Claim {
            last: source,
            period,
        };
        if ahead == 1 {
            self.state = State::Pending(claim, agreed);
            return (
                candidate,
                CursorEvent::Connector {
                    source,
                    period,
                    agreement: agreed,
                },
            );
        }

        // The preceding connector may have been a literal, copied from this
        // assertion, or taken from the current question as in the ordinary
        // first attempt. A connector carried from another assertion or turn
        // cannot vouch for this direct entry.
        if at.cursor.is_some_and(|place| {
            place != source - 1
                && !(place > period
                    && input.user_content.contains(&place)
                    && at.tokens.get(place) == Some(&connector)
                    && same_sentence(input, at, anchor, place))
        }) {
            return unverified;
        }
        self.state = State::Active(claim);
        (
            candidate,
            CursorEvent::Acquired {
                source,
                period,
                agreement: false,
            },
        )
    }
}

impl CursorInput<'_> {
    pub(super) fn is_sentence_end(&self, token: u32) -> bool {
        token == self.period || self.other_sentence_ends.contains(&token)
    }

    /// Read the successor of the last physical emission inside its original
    /// current-user span. The prompt ends before this reply's first token.
    pub fn next_in_span(
        &self,
        prompt: &[u32],
        previous: (usize, u32),
        period: usize,
    ) -> Option<(usize, u32)> {
        let (last_source, last_token) = previous;
        if last_source >= period
            || !self.user_content.contains(&last_source)
            || !self.user_content.contains(&period)
            || prompt.get(last_source) != Some(&last_token)
            || prompt.get(period) != Some(&self.period)
        {
            return None;
        }
        let source = last_source + 1;
        let token = *prompt.get(source)?;
        (source == period || !self.is_sentence_end(token)).then_some((source, token))
    }
}

impl Claim {
    fn next(self, input: &CursorInput<'_>, at: &Place<'_>) -> Option<Named> {
        if at.cursor != Some(self.last) || self.last < at.floor {
            return None;
        }
        let emitted = *at.tokens.get(at.start..)?.last()?;
        let (source, token) = input.next_in_span(
            at.tokens.get(..at.start)?,
            (self.last, emitted),
            self.period,
        )?;
        Some(Named {
            by: Entry::Next,
            source: Some(source),
            token,
        })
    }
}

pub(super) fn physical_read(at: &Place<'_>, read: Named) -> bool {
    read.source.is_some() && read.by.name(at) == Some(read)
}

fn same_sentence(input: &CursorInput<'_>, at: &Place<'_>, a: usize, b: usize) -> bool {
    let (first, last) = (a.min(b), a.max(b));
    at.tokens
        .get(first..last)
        .is_some_and(|tokens| !tokens.iter().any(|&token| input.is_sentence_end(token)))
}

/// Locate the one period-terminated occurrence of the role/connector pair
/// before the live pointer's question anchor. The entry itself must name it.
fn original_period(
    input: &CursorInput<'_>,
    at: &Place<'_>,
    anchor: usize,
    role: usize,
    signature: [u32; 2],
) -> Option<usize> {
    let start = input.user_content.start;
    if start < at.floor
        || input.user_content.end > at.start
        || !input.user_content.contains(&anchor)
    {
        return None;
    }
    let mut sentence_start = start;
    let mut found = None;
    for (offset, &token) in at.tokens.get(start..anchor)?.iter().enumerate() {
        if !input.is_sentence_end(token) {
            continue;
        }
        let end = start + offset;
        if token == input.period {
            for (offset, phrase) in at.tokens[sentence_start..end].windows(3).enumerate() {
                if phrase[..2] == signature {
                    if sentence_start + offset != role || found.is_some() {
                        return None;
                    }
                    found = Some(end);
                }
            }
        }
        sentence_start = end + 1;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjunction::{
        ordinary::pair_agreement, saved::Reader, Asked, Form, HeldKey, HeldRow, History, Ladder,
        ReaderSelection, ReaderTurn, StandBy, ROW_RIGHT,
    };
    use crate::Result;

    const PERIOD: u32 = 4;
    const QUESTION: u32 = 5;
    const KEY: u32 = 6;
    const LINK: u32 = 7;
    const FIRST: u32 = 8;
    const SECOND: u32 = 9;
    const OTHER_KEY: u32 = 10;
    const DECOY: u32 = 11;
    const OPEN: u32 = 12;
    const START: usize = 23;
    const SOURCE_LINK: usize = 8;
    const SOURCE_FIRST: usize = 9;
    const SOURCE_SECOND: usize = 10;
    const SOURCE_PERIOD: usize = 11;
    const DECOY_FIRST: usize = 14;
    const DECOY_SECOND: usize = 15;
    const QUERY_LINK: usize = 19;
    const QUERY_KEY: usize = 21;

    // Includes an older user turn, the assertion, a different assertion
    // with the same value prefix, a displaced stand, and the final query.
    const PROMPT: [u32; START] = [
        0, OTHER_KEY, LINK, FIRST, SECOND, PERIOD, OPEN, KEY, LINK, FIRST, SECOND, PERIOD,
        OTHER_KEY, LINK, FIRST, SECOND, PERIOD, KEY, DECOY, LINK, OPEN, KEY, QUESTION,
    ];
    const LINK_POINTER: Entry = Entry::Pointer {
        back: 1,
        ahead: 1,
        wide: false,
        before: KEY as u16,
    };
    const FIRST_POINTER: Entry = Entry::Pointer {
        back: 1,
        ahead: 2,
        wide: false,
        before: LINK as u16,
    };

    struct Fixture {
        asked: Asked,
        tokens: Vec<u32>,
        source: Option<usize>,
    }

    impl Fixture {
        fn new(reply: &[u32], source: Option<usize>) -> Self {
            let mut tokens = PROMPT.to_vec();
            tokens.extend(reply);
            let asked = Asked::new(64, 0, 1)
                .with_stand(StandBy::Pair, Default::default())
                .unwrap();
            Self {
                asked,
                tokens,
                source,
            }
        }

        fn at(&self) -> Place<'_> {
            self.asked
                .place(&self.asked.stand, &self.tokens, START, self.source)
        }

        fn emit(&mut self, named: Named) {
            self.tokens.push(named.token);
            self.source = named.source;
        }
    }

    fn input() -> CursorInput<'static> {
        CursorInput {
            user_content: 6..START,
            period: PERIOD,
            other_sentence_ends: &[QUESTION],
        }
    }

    fn next(token: u32, source: usize) -> Named {
        Named {
            token,
            source: Some(source),
            by: Entry::Next,
        }
    }

    #[test]
    fn stored_source_witness_reaches_only_its_original_period() {
        let bounds = input();
        assert_eq!(
            bounds.next_in_span(&PROMPT, (SOURCE_FIRST, FIRST), SOURCE_PERIOD),
            Some((SOURCE_SECOND, SECOND))
        );
        assert_eq!(
            bounds.next_in_span(&PROMPT, (SOURCE_SECOND, SECOND), SOURCE_PERIOD),
            Some((SOURCE_PERIOD, PERIOD))
        );
        assert_eq!(
            bounds.next_in_span(&PROMPT, (SOURCE_PERIOD, PERIOD), SOURCE_PERIOD),
            None
        );
        assert_eq!(
            bounds.next_in_span(&PROMPT, (SOURCE_FIRST, DECOY), SOURCE_PERIOD),
            None
        );
        assert_eq!(bounds.next_in_span(&PROMPT, (3, FIRST), 5), None);
        assert_eq!(
            bounds.next_in_span(&PROMPT, (SOURCE_SECOND, SECOND), 16),
            None
        );
        assert_eq!(
            bounds.next_in_span(&PROMPT, (SOURCE_FIRST, FIRST), SOURCE_SECOND),
            None
        );
        assert_eq!(
            bounds.next_in_span(
                &PROMPT[..SOURCE_PERIOD],
                (SOURCE_FIRST, FIRST),
                SOURCE_PERIOD
            ),
            None
        );
    }

    #[test]
    fn pair_agreement_authenticates_a_physical_handoff_and_releases_at_the_period() -> Result<()> {
        let mut ladder = Ladder::new(64, 2, &[3])?;
        for _ in 0..ROW_RIGHT {
            ladder.pair.write(OPEN, KEY, None, LINK);
        }
        let mut fixture = Fixture::new(&[OPEN, KEY], Some(QUERY_KEY));
        let mut cursor = ValueCursor::default();
        let input = input();
        let at = fixture.at();
        let displaced = LINK_POINTER.name(&at).unwrap();
        assert_eq!(displaced.source, Some(18));
        let agreed = pair_agreement(&ladder, &at, displaced).unwrap();
        assert_eq!(agreed.source, Some(SOURCE_LINK));
        let (read, event) = cursor.step(&input, &at, Some(agreed), true);
        assert_eq!(read, Some(agreed));
        assert_eq!(
            event,
            CursorEvent::Connector {
                source: SOURCE_LINK,
                period: SOURCE_PERIOD,
                agreement: true,
            }
        );
        fixture.emit(read.unwrap());

        let first = FIRST_POINTER.name(&fixture.at()).unwrap();
        assert_eq!(first.source, Some(SOURCE_FIRST));
        let (read, event) = cursor.step(&input, &fixture.at(), Some(first), false);
        assert_eq!(read, Some(first));
        assert_eq!(
            event,
            CursorEvent::Acquired {
                source: SOURCE_FIRST,
                period: SOURCE_PERIOD,
                agreement: true,
            }
        );
        fixture.emit(read.unwrap());

        let (read, event) = cursor.step(&input, &fixture.at(), Some(first), false);
        assert_eq!(read, Some(next(SECOND, SOURCE_SECOND)));
        assert_eq!(
            event,
            CursorEvent::Advanced {
                source: SOURCE_SECOND,
                period: SOURCE_PERIOD
            }
        );
        fixture.emit(read.unwrap());

        let (read, event) = cursor.step(&input, &fixture.at(), Some(first), false);
        assert_eq!(read, Some(next(PERIOD, SOURCE_PERIOD)));
        assert_eq!(
            event,
            CursorEvent::Released {
                source: SOURCE_PERIOD
            }
        );
        fixture.emit(read.unwrap());

        let writer = Named {
            token: OPEN,
            source: None,
            by: Entry::Token(OPEN),
        };
        assert_eq!(
            cursor.step(&input, &fixture.at(), Some(writer), false),
            (Some(writer), CursorEvent::Idle)
        );
        Ok(())
    }

    #[test]
    fn organic_native_pointer_authenticates_the_first_original_value() {
        let mut fixture = Fixture::new(&[OPEN, KEY, LINK], Some(QUERY_LINK));
        let mut cursor = ValueCursor::default();
        let input = input();
        let first = FIRST_POINTER.name(&fixture.at()).unwrap();
        assert_eq!(first.source, Some(SOURCE_FIRST));
        let (read, event) = cursor.step(&input, &fixture.at(), Some(first), false);
        assert_eq!(read, Some(first));
        assert_eq!(
            event,
            CursorEvent::Acquired {
                source: SOURCE_FIRST,
                period: SOURCE_PERIOD,
                agreement: false,
            }
        );
        fixture.emit(read.unwrap());
        let (read, _) = cursor.step(&input, &fixture.at(), None, false);
        assert_eq!(read, Some(next(SECOND, SOURCE_SECOND)));
    }

    #[test]
    fn wrong_address_with_equal_spelling_clears_pending_and_active_paths() {
        let mut cursor = ValueCursor::default();
        let input = input();
        let mut fixture = Fixture::new(&[OPEN, KEY], Some(QUERY_KEY));
        let agreed = Named {
            token: LINK,
            source: Some(SOURCE_LINK),
            by: LINK_POINTER,
        };
        let (read, _) = cursor.step(&input, &fixture.at(), Some(agreed), true);
        fixture.emit(read.unwrap());
        let first = FIRST_POINTER.name(&fixture.at()).unwrap();
        let decoy = Named {
            source: Some(DECOY_FIRST),
            ..first
        };
        assert_eq!(fixture.tokens[DECOY_FIRST], first.token);
        assert_eq!(
            cursor.step(&input, &fixture.at(), Some(decoy), false),
            (
                Some(decoy),
                CursorEvent::Cleared {
                    reason: ClearReason::EntryMismatch,
                    expected: Some(SOURCE_FIRST),
                    proposed: Some(DECOY_FIRST),
                },
            )
        );
        assert_eq!(
            cursor.step(&input, &fixture.at(), None, false),
            (None, CursorEvent::Idle)
        );

        let (_, event) = cursor.step(&input, &fixture.at(), Some(first), false);
        assert!(matches!(event, CursorEvent::Acquired { .. }));
        fixture.emit(first);
        let decoy = next(SECOND, DECOY_SECOND);
        assert_eq!(fixture.tokens[DECOY_SECOND], SECOND);
        assert_eq!(
            cursor.step(&input, &fixture.at(), Some(decoy), false),
            (
                Some(decoy),
                CursorEvent::Cleared {
                    reason: ClearReason::ConflictingAddress,
                    expected: Some(SOURCE_SECOND),
                    proposed: Some(DECOY_SECOND),
                },
            )
        );
        assert_eq!(
            cursor.step(&input, &fixture.at(), None, false),
            (None, CursorEvent::Idle)
        );
    }

    #[test]
    fn refusal_leaves_no_authority_without_unique_current_period_closed_source() {
        let mut fixture = Fixture::new(&[OPEN, KEY, LINK], Some(QUERY_LINK));
        let mut cursor = ValueCursor::default();
        let input = input();
        let first = FIRST_POINTER.name(&fixture.at()).unwrap();
        let unverified = |event| {
            assert!(matches!(
                event,
                CursorEvent::Cleared {
                    reason: ClearReason::UnverifiedOrigin,
                    ..
                }
            ))
        };
        let literal = Named {
            token: FIRST,
            source: None,
            by: Entry::Token(FIRST),
        };
        assert_eq!(
            cursor.step(&input, &fixture.at(), Some(literal), false),
            (Some(literal), CursorEvent::Idle)
        );

        let older = Named {
            source: Some(3),
            ..first
        };
        unverified(cursor.step(&input, &fixture.at(), Some(older), false).1);

        fixture.tokens[SOURCE_PERIOD] = QUESTION;
        unverified(cursor.step(&input, &fixture.at(), Some(first), false).1);
        fixture.tokens[SOURCE_PERIOD] = PERIOD;
        fixture.tokens[12] = KEY;
        let duplicate = FIRST_POINTER.name(&fixture.at()).unwrap();
        assert_eq!(duplicate.source, Some(DECOY_FIRST));
        unverified(cursor.step(&input, &fixture.at(), Some(duplicate), false).1);

        fixture.tokens[12] = OTHER_KEY;
        fixture.source = Some(2); // Equal connector spelling from the older turn.
        unverified(cursor.step(&input, &fixture.at(), Some(first), false).1);
        assert_eq!(
            cursor.step(&input, &fixture.at(), None, false),
            (None, CursorEvent::Idle)
        );
    }

    #[test]
    fn active_claim_clears_on_cursor_or_punctuation_mismatch() {
        let mut fixture = Fixture::new(&[OPEN, KEY, LINK], Some(QUERY_LINK));
        let mut cursor = ValueCursor::default();
        let input = input();
        let first = FIRST_POINTER.name(&fixture.at()).unwrap();
        let (_, event) = cursor.step(&input, &fixture.at(), Some(first), false);
        assert!(matches!(event, CursorEvent::Acquired { .. }));
        fixture.emit(first);
        fixture.tokens[SOURCE_SECOND] = QUESTION;
        assert_eq!(
            cursor.step(&input, &fixture.at(), None, false),
            (
                None,
                CursorEvent::Cleared {
                    reason: ClearReason::CursorMismatch,
                    expected: Some(SOURCE_SECOND),
                    proposed: None,
                }
            )
        );
    }

    #[test]
    fn ordinary_reader_round_trip_replays_tokens_routes_and_release() -> Result<()> {
        let mut fixture = Fixture::new(&[], None);
        fixture.asked.seen.insert(Form::of(&PROMPT, 0, 0), 0);
        let query_connector = Entry::Pointer {
            back: (START - QUERY_LINK - 1) as u8,
            ahead: 0,
            wide: false,
            before: 0,
        };
        let mut history = History::default();
        for (proposal, token, source) in [
            (Entry::Token(OPEN), OPEN, None),
            (Entry::Token(KEY), KEY, None),
            (query_connector, LINK, Some(QUERY_LINK)),
            (FIRST_POINTER, FIRST, Some(SOURCE_FIRST)),
            (FIRST_POINTER, SECOND, Some(SOURCE_SECOND)),
            (Entry::Token(OTHER_KEY), PERIOD, Some(SOURCE_PERIOD)),
            (Entry::Token(1), 1, None),
        ] {
            let row_key = HeldKey {
                form: 0,
                history: history.address(),
                tail: history.tails(fixture.at().ahead()).0,
                empty: false,
            };
            let mut row = HeldRow::default();
            row.entry[0] = proposal;
            row.count[0] = ROW_RIGHT;
            fixture.asked.rows.insert(row_key, row);
            history.push(token, source);
            fixture.tokens.push(token);
            fixture.source = source;
        }
        let reader = Reader {
            vocabulary: 64,
            ladder: Ladder::new(64, 2, &[3])?,
            asked: fixture.asked,
        };
        let (bytes, _) = reader.to_bytes(1);
        let loaded = Reader::from_bytes(&bytes)?;
        assert_eq!(loaded.to_bytes(1).0, bytes);
        let turn = ReaderTurn {
            user_content: input().user_content,
            period: PERIOD,
            other_sentence_ends: [QUESTION, 13],
        };
        let run = |reader: &Reader, observe| {
            reader.reply_on_turn(
                &PROMPT,
                10,
                ReaderSelection::ValueCursor,
                observe,
                Some(&turn),
            )
        };
        let observed = run(&reader, true);
        let replay = run(&loaded, true);
        assert_eq!(observed.tokens, [OPEN, KEY, LINK, FIRST, SECOND, PERIOD, 1]);
        assert_eq!(observed.tokens, run(&loaded, false).tokens);
        assert_eq!(observed.tokens, replay.tokens);
        assert_eq!(observed.trace, replay.trace);
        let trace = observed.trace.unwrap();
        let steps = trace["first"].as_array().unwrap();
        assert!(trace["retry"].is_null());
        assert_eq!(steps[3]["ordinary_cursor"]["transition"], "acquired");
        assert_eq!(
            steps[4]["before_cursor"],
            serde_json::json!([FIRST, SOURCE_FIRST])
        );
        assert_eq!(steps[4]["words"][16], 3);
        assert_eq!(steps[4]["words"][21], SOURCE_SECOND);
        assert_eq!(steps[5]["ordinary_cursor"]["transition"], "released");
        assert_eq!(steps[5]["words"][16], 3);
        assert_eq!(steps[5]["words"][21], SOURCE_PERIOD);
        assert_eq!(steps[6]["ordinary_cursor"]["transition"], "idle");
        assert_eq!(steps[6]["words"][22], 1);
        Ok(())
    }
}
