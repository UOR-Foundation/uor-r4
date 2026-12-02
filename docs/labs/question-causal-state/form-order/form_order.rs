use super::persistent_cursor_diagnostic::{CursorDecision, JOB_OPENER};
use super::post_home::JOB_FORM;
use super::{saved, Entry, HeldKey, HeldRow, Hit, Named, Place, RowTier, MAX_SLOTS, ROW_RIGHT};

const POINTER: Entry = Entry::Pointer {
    back: 7,
    ahead: 0,
    wide: false,
    before: 0,
};
const LITERAL: Entry = Entry::Token(JOB_OPENER[1]);

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FormOrderMode {
    Native,
    Reversed,
}

#[derive(Clone, serde::Serialize)]
pub struct FormOrder {
    mode: FormOrderMode,
    pub(super) event: Option<OrderEvent>,
}

#[derive(Clone, serde::Serialize)]
pub(super) struct OrderEvent {
    pub(super) decision: CursorDecision,
    rows: Vec<OrderRow>,
    touched: bool,
    winner: Option<OrderWinner>,
    outcome: &'static str,
    emitted_token: Option<u32>,
    emitted_source: Option<usize>,
}

#[derive(Clone, serde::Serialize)]
struct OrderRow {
    #[serde(skip)]
    key: HeldKey,
    tier: RowTier,
    history: [u32; 8],
    tail: u32,
    empty: bool,
    present: bool,
    prior: Vec<Candidate>,
    effective: Vec<Candidate>,
    pair: Option<[usize; 2]>,
    swapped: bool,
}

#[derive(Clone, serde::Serialize)]
struct Candidate {
    slot: usize,
    original_slot: usize,
    entry: [u32; 5],
    rank: usize,
    right: u32,
    wrong: u32,
    token: Option<u32>,
    source: Option<usize>,
}

#[derive(Clone, serde::Serialize)]
struct OrderWinner {
    row: usize,
    slot: usize,
    original_slot: usize,
    entry: [u32; 5],
    token: u32,
    source: Option<usize>,
}

fn candidates(row: &HeldRow, at: &Place, swap: Option<[usize; 2]>) -> Vec<Candidate> {
    let ranked: Vec<_> = row.ranked_slots(at.stand.reads.precise).collect();
    (0..MAX_SLOTS)
        .filter_map(|slot| {
            let rank = ranked.iter().position(|&ranked| ranked == slot)?;
            let entry = row.entry[slot];
            let named = entry.name(at);
            let original_slot = match swap {
                Some([a, b]) if slot == a => b,
                Some([a, b]) if slot == b => a,
                _ => slot,
            };
            Some(Candidate {
                slot,
                original_slot,
                entry: saved::entry_fields(entry),
                rank,
                right: row.count[slot],
                wrong: row.wrong[slot],
                token: named.map(|named| named.token),
                source: named.and_then(|named| named.source),
            })
        })
        .collect()
}

impl FormOrder {
    pub(super) fn new(mode: FormOrderMode) -> Self {
        Self { mode, event: None }
    }

    pub(super) fn begin(&mut self, decision: CursorDecision) {
        self.event = Some(OrderEvent {
            decision,
            rows: Vec::new(),
            touched: false,
            winner: None,
            outcome: "exhausted",
            emitted_token: None,
            emitted_source: None,
        });
    }

    pub(super) fn row(
        &mut self,
        key: HeldKey,
        tier: RowTier,
        row: Option<&HeldRow>,
        at: &Place,
    ) -> Option<HeldRow> {
        let event = self.event.as_mut()?;
        if key.form != JOB_FORM {
            return None;
        }
        let prior = row.map_or_else(Vec::new, |row| candidates(row, at, None));
        let slot = |entry| {
            let fields = saved::entry_fields(entry);
            prior
                .iter()
                .find(|candidate| {
                    candidate.entry == fields
                        && candidate.right >= ROW_RIGHT
                        && candidate.token.is_some()
                })
                .map(|candidate| candidate.slot)
        };
        let pair = slot(POINTER).zip(slot(LITERAL)).map(|(a, b)| [a, b]);
        let swap = pair.filter(|_| self.mode == FormOrderMode::Reversed && !event.touched);
        let replacement = row.zip(swap).map(|(row, [a, b])| {
            let mut effective = *row;
            effective.entry.swap(a, b);
            effective.count.swap(a, b);
            effective.wrong.swap(a, b);
            effective
        });
        event.touched |= replacement.is_some();
        let effective = replacement
            .as_ref()
            .map_or_else(|| prior.clone(), |row| candidates(row, at, swap));
        let history = std::array::from_fn(|i| (key.history[i / 4] >> (96 - 32 * (i % 4))) as u32);
        event.rows.push(OrderRow {
            key,
            tier,
            history,
            tail: key.tail,
            empty: key.empty,
            present: row.is_some(),
            prior,
            effective,
            pair,
            swapped: replacement.is_some(),
        });
        replacement
    }

    pub(super) fn select(&mut self, held: Option<(Named, usize, Hit)>, ladder: Option<Named>) {
        let Some(event) = &mut self.event else {
            return;
        };
        if let Some((named, _, hit)) = held {
            event.outcome = "form";
            let entry = saved::entry_fields(named.by);
            let key = HeldKey {
                form: JOB_FORM,
                history: hit.history,
                tail: hit.tail,
                empty: hit.empty,
            };
            event.winner = event
                .rows
                .iter()
                .enumerate()
                .filter(|(_, row)| row.key == key)
                .flat_map(|(row, record)| {
                    record
                        .effective
                        .iter()
                        .map(move |candidate| (row, candidate))
                })
                .filter(|(_, candidate)| {
                    candidate.entry == entry
                        && candidate.right >= ROW_RIGHT
                        && candidate.token.is_some()
                })
                .min_by_key(|(_, candidate)| candidate.rank)
                .map(|(row, candidate)| OrderWinner {
                    row,
                    slot: candidate.slot,
                    original_slot: candidate.original_slot,
                    entry,
                    token: named.token,
                    source: named.source,
                });
        } else if ladder.is_some() {
            event.outcome = "ladder";
        }
    }

    pub(super) fn emit(&mut self, named: Named) {
        if let Some(event) = &mut self.event {
            event.emitted_token = Some(named.token);
            event.emitted_source = named.source;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Asked, History, Reads, AT_START};
    use super::*;

    fn decision() -> CursorDecision {
        CursorDecision {
            index: 19,
            incoming_cursor: None,
            lookup_cursor: None,
            release_pending: false,
            release_consumed: false,
        }
    }

    #[test]
    fn actual_answer_uses_swapped_slots_and_unchanged_ranker() {
        for empty in [false, true] {
            for precise in [false, true] {
                for mode in [FormOrderMode::Native, FormOrderMode::Reversed] {
                    let mut asked = Asked::new(32, 0, 1).with_reads(Reads {
                        precise,
                        ..Reads::default()
                    });
                    let history = History::default();
                    let key = HeldKey {
                        form: JOB_FORM,
                        history: history.address(),
                        tail: AT_START,
                        empty,
                    };
                    let mut row = HeldRow::default();
                    row.entry[..3].copy_from_slice(&[POINTER, LITERAL, Entry::Token(9)]);
                    row.count[..3].copy_from_slice(&[5, 5, 2]);
                    row.wrong[..3].copy_from_slice(&[3, if precise { 3 } else { 2 }, 1]);
                    asked.rows.insert(key, row);

                    let prompt = [900, 901, 902, 903, 904, 905, 906, 907];
                    let at = asked.place(&asked.stand, &prompt, prompt.len(), None);
                    let mut order = FormOrder::new(mode);
                    order.begin(decision());
                    let mut missed = false;
                    let held = asked.answer_with_lookup(
                        &[JOB_FORM],
                        &history,
                        &at,
                        empty,
                        &mut missed,
                        None,
                        None,
                        None,
                        None,
                        Some(&mut order),
                    );
                    order.select(held, None);
                    let named = held.expect("fixture's served row must answer").0;
                    let event = order.event.unwrap();
                    let reversed = mode == FormOrderMode::Reversed;
                    let literal_wins = reversed && !precise;
                    let winner = event.winner.unwrap();
                    assert_eq!(winner.original_slot, usize::from(literal_wins));
                    assert_eq!(winner.slot, usize::from(reversed && precise));
                    assert_eq!(named.token, if literal_wins { JOB_OPENER[1] } else { 900 });
                    assert_eq!(named.source, (!literal_wins).then_some(0));
                    assert_eq!(event.touched, reversed);
                    assert_eq!(event.rows.len(), 1);
                    assert_eq!(event.rows[0].pair, Some([0, 1]));
                    assert_eq!(
                        event.rows[0].effective[0].original_slot,
                        usize::from(reversed)
                    );
                    assert_eq!(
                        event.rows[0].effective[0].wrong,
                        if literal_wins { 2 } else { 3 }
                    );
                    assert_eq!(event.rows[0].effective[2].original_slot, 2);
                    assert_eq!(asked.rows.get(&key), Some(&row));
                    assert!(!missed);
                }
            }
        }
    }

    #[test]
    fn unavailable_rows_and_competitors_are_observed_without_a_swap() {
        let asked = Asked::new(32, 0, 1);
        let prompt = [900, 901];
        let at = asked.place(&asked.stand, &prompt, prompt.len(), None);
        let key = HeldKey {
            form: JOB_FORM,
            history: History::default().address(),
            tail: AT_START,
            empty: true,
        };
        let mut order = FormOrder::new(FormOrderMode::Reversed);
        order.begin(decision());
        assert!(order.row(key, RowTier::Own, None, &at).is_none());
        let mut row = HeldRow::default();
        row.entry[..2].copy_from_slice(&[POINTER, LITERAL]);
        row.count[..2].copy_from_slice(&[5, 5]);
        assert!(order.row(key, RowTier::Own, Some(&row), &at).is_none());
        assert!(order
            .row(HeldKey { form: 9, ..key }, RowTier::Own, Some(&row), &at)
            .is_none());
        order.select(None, None);
        let event = order.event.unwrap();
        assert_eq!(event.rows.len(), 2);
        assert!(!event.rows[0].present);
        assert!(event.rows[1].present);
        assert_eq!(event.rows[1].prior[0].token, None);
        assert!(event.rows[1].pair.is_none());
        assert!(!event.touched);
        assert!(event.winner.is_none());
        assert_eq!(event.outcome, "exhausted");
    }

    #[test]
    fn precise_ranker_uses_physical_order_when_classes_and_evidence_tie() {
        let asked = Asked::new(32, 0, 1).with_reads(Reads {
            precise: true,
            ..Reads::default()
        });
        let prompt = [900, 901];
        let at = asked.place(&asked.stand, &prompt, prompt.len(), None);
        let mut row = HeldRow::default();
        row.entry[..2].copy_from_slice(&[Entry::Token(680), Entry::Token(681)]);
        row.count[..2].copy_from_slice(&[5, 5]);
        assert_eq!(row.best(&at, ROW_RIGHT).unwrap().0.token, 680);
        row.entry.swap(0, 1);
        assert_eq!(row.best(&at, ROW_RIGHT).unwrap().0.token, 681);
    }
}
