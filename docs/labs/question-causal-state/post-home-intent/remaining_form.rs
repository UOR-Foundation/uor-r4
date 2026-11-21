use super::{saved, Entry, HeldRow, History, Hit, Named, Place, MAX_SLOTS, ROW_RIGHT};

pub(super) const HOME_FORM: u32 = 1553;

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum FormState {
    Baseline,
    Neutral,
    Nothing,
    Home,
}

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum RowTier {
    Own,
    Tail,
    Shared,
}

#[derive(serde::Serialize)]
pub struct FormLookup {
    index: usize,
    state: FormState,
    incoming_cursor: Option<usize>,
    lookup_cursor: Option<usize>,
    ahead: Option<u32>,
    history: [u32; 8],
    original_forms: Vec<u32>,
    home_already_present: bool,
    forms: Vec<u32>,
    empty_read: bool,
    missed_before: bool,
    missed_after_forms: bool,
    reads: super::Reads,
    rows: Vec<RowAttempt>,
    winner: Option<Winner>,
    outcome: &'static str,
}

#[derive(serde::Serialize)]
struct RowAttempt {
    tier: RowTier,
    form: u32,
    form_index: usize,
    history: [u32; 8],
    tail: u32,
    empty: bool,
    present: bool,
    stage: &'static str,
    entries: Vec<Slot>,
}

#[derive(serde::Serialize)]
struct Slot {
    slot: usize,
    entry: [u32; 5],
    right: u32,
    wrong: u32,
    token: Option<u32>,
    source: Option<usize>,
    status: &'static str,
}

#[derive(serde::Serialize)]
struct Winner {
    tier: RowTier,
    form: u32,
    form_index: usize,
    history: [u32; 8],
    tail: u32,
    empty: bool,
    entry: [u32; 5],
    token: u32,
    source: Option<usize>,
}

fn words(history: [u128; 2]) -> [u32; 8] {
    std::array::from_fn(|index| (history[index / 4] >> (96 - 32 * (index % 4))) as u32)
}

impl FormLookup {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new(
        decision: super::persistent_cursor_diagnostic::CursorDecision,
        state: FormState,
        original_forms: &[u32],
        forms: &[u32],
        history: &History,
        at: &Place,
        empty_read: bool,
        missed_before: bool,
    ) -> Self {
        Self {
            index: decision.index,
            state,
            incoming_cursor: decision.incoming_cursor,
            lookup_cursor: at.cursor,
            ahead: at.ahead(),
            history: words(history.address()),
            original_forms: original_forms.to_vec(),
            home_already_present: original_forms.contains(&HOME_FORM),
            forms: forms.to_vec(),
            empty_read,
            missed_before,
            missed_after_forms: missed_before,
            reads: at.stand.reads,
            rows: Vec::new(),
            winner: None,
            outcome: "exhausted",
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn attempt(
        &mut self,
        tier: RowTier,
        form: u32,
        form_index: usize,
        history: [u128; 2],
        tail: u32,
        empty: bool,
        row: Option<&HeldRow>,
        at: &Place,
        eos: u32,
        stage: &'static str,
    ) -> Option<HeldRow> {
        let mut screened = None;
        let mut entries = Vec::new();
        if let Some(row) = row {
            let mut eligible = *row;
            for slot in 0..MAX_SLOTS {
                let right = row.count[slot];
                if right == 0 {
                    continue;
                }
                let entry = row.entry[slot];
                let named = entry.name(at);
                let token = named.map(|named| named.token);
                let status = if right < ROW_RIGHT {
                    "below_threshold"
                } else if token.is_none() {
                    "unreadable"
                } else if self.state == FormState::Nothing && token != Some(eos) {
                    "rejected_non_eos"
                } else {
                    "qualified"
                };
                if status != "qualified" {
                    eligible.entry[slot] = Entry::Empty;
                    eligible.count[slot] = 0;
                    eligible.wrong[slot] = 0;
                }
                entries.push(Slot {
                    slot,
                    entry: saved::entry_fields(entry),
                    right,
                    wrong: row.wrong[slot],
                    token,
                    source: named.and_then(|named| named.source),
                    status,
                });
            }
            if self.state == FormState::Nothing && stage == "answer" {
                screened = Some(eligible);
            }
        }
        self.rows.push(RowAttempt {
            tier,
            form,
            form_index,
            history: words(history),
            tail,
            empty,
            present: row.is_some(),
            stage,
            entries,
        });
        screened
    }

    pub(super) fn winner(&mut self, tier: RowTier, named: Named, index: usize, hit: Hit) {
        self.winner = Some(Winner {
            tier,
            form: self.forms[index],
            form_index: index,
            history: words(hit.history),
            tail: hit.tail,
            empty: hit.empty,
            entry: saved::entry_fields(named.by),
            token: named.token,
            source: named.source,
        });
        self.outcome = "form";
    }

    pub(super) fn finish_forms(&mut self, missed: bool) {
        self.missed_after_forms = missed;
    }

    pub(super) fn ladder(&mut self) {
        self.outcome = "ladder";
    }
}
