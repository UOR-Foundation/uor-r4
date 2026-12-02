use super::persistent_cursor_diagnostic::{
    CursorDecision, ASSISTANT_MARKER, JOB_OPENER, PERIOD, USER_MARKER,
};
use super::post_home::JOB_FORM;
use super::{
    pointer_source, saved, Entry, HeldKey, HeldRow, Hit, Named, Place, RowTier, MAX_SLOTS,
    POINTER_BACK, ROW_RIGHT,
};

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
    Block,
    Assistant,
}

/// Supplied control for one candidate, with a reply-relative anchor.
#[derive(Clone, Copy, Debug)]
pub(super) struct PointerBinding {
    back: u8,
    source: usize,
}

impl PointerBinding {
    pub(super) fn resolve(self, at: &Place) -> Option<usize> {
        let relative = Place {
            start: at.tokens.len(),
            pointer_role: None,
            ..*at
        };
        pointer_source(&relative, self.back, 0, false, None).filter(|&actual| actual == self.source)
    }

    pub(super) fn matches(self, entry: Entry) -> bool {
        entry == POINTER
    }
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
    user_span: Option<[usize; 2]>,
    assistant_sentence: Option<[usize; 2]>,
    assistant_address: Option<usize>,
    assistant_back: Option<u8>,
    assistant_in_trained_family: Option<bool>,
    assistant_native_addressable: bool,
    #[serde(skip)]
    binding: Option<PointerBinding>,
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
    blocked_slots: Vec<usize>,
    bound_slot: Option<usize>,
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

    pub(super) fn begin(&mut self, decision: CursorDecision, at: &Place, eos: u32) {
        let user_span = user_question(&at.tokens[..at.start], eos);
        let assistant_sentence = first_sentence(at, decision.index);
        let binding = assistant_sentence.and_then(|[first, _]| {
            let source = first.checked_add(1)?;
            let back = u8::try_from(at.tokens.len().checked_sub(source + 1)?).ok()?;
            let binding = PointerBinding { back, source };
            binding.resolve(at).map(|_| binding)
        });
        self.event = Some(OrderEvent {
            decision,
            rows: Vec::new(),
            touched: false,
            winner: None,
            outcome: "exhausted",
            emitted_token: None,
            emitted_source: None,
            user_span,
            assistant_sentence,
            assistant_address: binding.map(|binding| binding.source),
            assistant_back: binding.map(|binding| binding.back),
            assistant_in_trained_family: binding
                .map(|binding| usize::from(binding.back) < POINTER_BACK),
            // Every stock form pointer resolves below the prompt-end
            // anchor. This source lies in the current emitted reply.
            assistant_native_addressable: false,
            binding,
        });
    }

    pub(super) fn row(
        &mut self,
        key: HeldKey,
        tier: RowTier,
        row: Option<&HeldRow>,
        at: &Place,
    ) -> (Option<HeldRow>, Option<PointerBinding>) {
        if key.form != JOB_FORM {
            return (None, None);
        }
        let Some(event) = self.event.as_mut() else {
            return (None, None);
        };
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
        let mut replacement = row.zip(swap).map(|(row, [a, b])| {
            let mut effective = *row;
            effective.entry.swap(a, b);
            effective.count.swap(a, b);
            effective.wrong.swap(a, b);
            effective
        });
        let mut blocked_slots = Vec::new();
        let mut bound_slot = None;
        let mut binding = None;
        if matches!(self.mode, FormOrderMode::Block | FormOrderMode::Assistant) {
            if let (Some(row), Some([begin, end])) = (row, event.user_span) {
                for candidate in &prior {
                    if candidate.entry[0] != 2
                        || !candidate
                            .source
                            .is_some_and(|source| (begin..end).contains(&source))
                    {
                        continue;
                    }
                    if self.mode == FormOrderMode::Assistant
                        && candidate.entry == saved::entry_fields(POINTER)
                        && event.binding.is_some()
                    {
                        bound_slot = Some(candidate.slot);
                        binding = event.binding;
                    } else {
                        replacement.get_or_insert(*row).entry[candidate.slot] = Entry::Empty;
                        blocked_slots.push(candidate.slot);
                    }
                }
            }
        }
        event.touched |= replacement.is_some() || binding.is_some();
        let effective_at = Place {
            pointer_role: binding,
            ..*at
        };
        let effective = replacement
            .as_ref()
            .or(row)
            .map_or_else(Vec::new, |row| candidates(row, &effective_at, swap));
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
            swapped: swap.is_some(),
            blocked_slots,
            bound_slot,
        });
        (replacement, binding)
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

fn user_question(prompt: &[u32], eos: u32) -> Option<[usize; 2]> {
    const QUESTION_MARK: u32 = 33;
    let body = prompt.strip_suffix(&ASSISTANT_MARKER)?;
    let after_eos = body
        .iter()
        .rposition(|&token| token == eos)
        .map_or(0, |i| i + 1);
    let marker = body[after_eos..]
        .windows(USER_MARKER.len())
        .rposition(|words| words == USER_MARKER)?;
    let user_start = after_eos + marker + USER_MARKER.len();
    let question_mark = body
        .get(user_start..)?
        .iter()
        .rposition(|&token| token == QUESTION_MARK)?;
    let end = user_start + question_mark + 1;
    let preceding = body[user_start..end - 1]
        .iter()
        .rposition(|&token| token == PERIOD);
    let begin = preceding.map_or(user_start, |period| user_start + period + 1);
    (begin < end - 1).then_some([begin, end])
}

fn first_sentence(at: &Place, index: usize) -> Option<[usize; 2]> {
    let reply = at.tokens.get(at.start..)?;
    let onset = JOB_OPENER[0];
    if reply.len() != index || reply.last() != Some(&onset) {
        return None;
    }
    let period = reply.iter().position(|&token| token == PERIOD)?;
    // Carry has matched the repeated onset. Require the first completed
    // sentence to begin with the same onset and contain the requested
    // continuation before that period. The second token is read from
    // the emitted sentence and need not equal the fixed opener literal.
    if reply.first() != Some(&onset)
        || period <= JOB_OPENER.len()
        || reply.get(period + 1..index.checked_sub(1)?)?.last() != Some(&PERIOD)
    {
        return None;
    }
    Some([at.start, at.start + period + 1])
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
                    order.begin(decision(), &at, 1);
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
        order.begin(decision(), &at, 1);
        assert!(order.row(key, RowTier::Own, None, &at).0.is_none());
        let mut row = HeldRow::default();
        row.entry[..2].copy_from_slice(&[POINTER, LITERAL]);
        row.count[..2].copy_from_slice(&[5, 5]);
        assert!(order.row(key, RowTier::Own, Some(&row), &at).0.is_none());
        assert!(order
            .row(HeldKey { form: 9, ..key }, RowTier::Own, Some(&row), &at)
            .0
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

    #[test]
    fn question_role_controls_selection_and_same_id_provenance() {
        for previous_reply_token in [JOB_OPENER[1], 901] {
            for source_in_question in [false, true] {
                for mode in [
                    FormOrderMode::Native,
                    FormOrderMode::Block,
                    FormOrderMode::Assistant,
                ] {
                    let mut asked = Asked::new(128, 0, 1).with_reads(Reads {
                        explain: true,
                        agree: true,
                        ..Reads::default()
                    });
                    let history = History::default();
                    let key = HeldKey {
                        form: JOB_FORM,
                        history: history.address(),
                        tail: AT_START,
                        empty: false,
                    };
                    let mut row = HeldRow::default();
                    row.entry[..2].copy_from_slice(&[POINTER, LITERAL]);
                    row.count[..2].copy_from_slice(&[5, 5]);
                    asked.rows.insert(key, row);

                    let mut tokens = vec![0];
                    tokens.extend(USER_MARKER);
                    if source_in_question {
                        tokens.push(PERIOD);
                    }
                    let stock_source = tokens.len();
                    tokens.extend([
                        JOB_OPENER[1],
                        if source_in_question { 250 } else { PERIOD },
                        33,
                    ]);
                    tokens.extend(ASSISTANT_MARKER);
                    let start = tokens.len();
                    let assistant_source = start + 1;
                    tokens.extend([
                        JOB_OPENER[0],
                        previous_reply_token,
                        JOB_OPENER[2],
                        302,
                        PERIOD,
                    ]);
                    tokens.extend([801; 12]);
                    tokens.extend([PERIOD, JOB_OPENER[0]]);
                    let at = asked.place(&asked.stand, &tokens, start, None);
                    assert_eq!(POINTER.name(&at).unwrap().source, Some(stock_source));
                    assert_eq!(first_sentence(&at, 18), None);
                    let mut order = FormOrder::new(mode);
                    order.begin(decision(), &at, 1);
                    let mut missed = false;
                    let result = asked.answer_with_lookup(
                        &[JOB_FORM],
                        &history,
                        &at,
                        false,
                        &mut missed,
                        None,
                        None,
                        None,
                        None,
                        Some(&mut order),
                    );
                    order.select(result, None);
                    let named = result.unwrap().0;
                    order.emit(named);
                    let event = order.event.unwrap();
                    let winner = event.winner.unwrap();
                    let expected = match (mode, source_in_question) {
                        (FormOrderMode::Assistant, true) => {
                            (previous_reply_token, Some(assistant_source), 0)
                        }
                        (FormOrderMode::Block, true) => (JOB_OPENER[1], None, 1),
                        _ => (JOB_OPENER[1], Some(stock_source), 0),
                    };
                    assert_eq!((named.token, named.source, winner.slot), expected);
                    assert_eq!(
                        (event.emitted_token, event.emitted_source),
                        (Some(expected.0), expected.1)
                    );
                    assert_eq!(event.assistant_back, Some(17));
                    assert!(!event.assistant_native_addressable);
                    assert_eq!(event.assistant_in_trained_family, Some(false));
                    assert_eq!(asked.rows.get(&key), Some(&row));
                    assert!(!missed);
                }
            }
        }
    }
}
