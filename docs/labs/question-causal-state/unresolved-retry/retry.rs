use super::persistent_cursor_diagnostic::CursorStep;
use super::remaining_form::RowTier;
use super::{
    pointer_read, saved, Entry, HeldKey, HeldRow, Named, Place, StandBy, ROW_RIGHT, STEP_WORDS,
};

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RetryPolicy {
    Blanket,
    Selective,
}

#[derive(serde::Serialize)]
pub struct MissEvent {
    index: usize,
    tier: RowTier,
    form: u32,
    form_index: usize,
    history: [u32; 8],
    tail: u32,
    empty: bool,
    rank: usize,
    slot: usize,
    right: u32,
    wrong: u32,
    entry: [u32; 5],
    dependency: Dependency,
    decision: Option<MissDecision>,
    resolution: &'static str,
    #[serde(skip)]
    operator: Entry,
}

#[derive(serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Dependency {
    CopyPair {
        floor: usize,
        target: usize,
        pair: Option<[u32; 2]>,
    },
    PointerStand {
        floor: usize,
        start: usize,
        anchor: Option<usize>,
        anchor_token: Option<u32>,
        preceding_token: Option<u32>,
        reach: u8,
        before: Option<u16>,
        wide: bool,
        stand_by: &'static str,
        failure: &'static str,
    },
    Unsupported,
}

#[derive(serde::Serialize)]
struct MissDecision {
    proposal_raw: [u32; STEP_WORDS],
    raw: [u32; STEP_WORDS],
    incoming_cursor: Option<usize>,
    lookup_cursor: Option<usize>,
    active_before: Option<usize>,
    attempt_source: Option<usize>,
    action: &'static str,
    current_turn_floor: usize,
    expected_copy: Option<usize>,
    witness: Option<ReadWitness>,
}

#[derive(Clone, Copy, serde::Serialize)]
pub(super) struct ReadWitness {
    origin: &'static str,
    minimum_right: u32,
    form: u32,
    form_index: usize,
    history: [u32; 8],
    tail: u32,
    empty: bool,
    rank: usize,
    slot: usize,
    right: u32,
    wrong: u32,
    entry: [u32; 5],
    token: u32,
    source: usize,
    #[serde(skip)]
    operator: Entry,
}

impl ReadWitness {
    pub(super) fn from_row(
        at: &Place,
        key: HeldKey,
        form_index: usize,
        row: &HeldRow,
        winner: Named,
        least: u32,
        origin: &'static str,
    ) -> Option<Self> {
        let (rank, slot, named) = row.source_read(at, winner.token, least)?;
        let source = named.source?;
        if winner.source != Some(source) {
            return None;
        }
        Some(Self {
            origin,
            minimum_right: least,
            form: key.form,
            form_index,
            history: history_words(key.history),
            tail: key.tail,
            empty: key.empty,
            rank,
            slot,
            right: row.count[slot],
            wrong: row.wrong[slot],
            entry: saved::entry_fields(named.by),
            token: named.token,
            source,
            operator: named.by,
        })
    }
}

fn history_words(history: [u128; 2]) -> [u32; 8] {
    std::array::from_fn(|i| (history[i / 4] >> (96 - 32 * (i % 4))) as u32)
}

#[derive(Default)]
pub(super) struct RetryTrace {
    pending: Vec<MissEvent>,
    witness: Option<ReadWitness>,
    pub(super) events: Vec<MissEvent>,
    pub(super) unresolved: bool,
}

impl RetryTrace {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn record(
        &mut self,
        at: &Place,
        tier: RowTier,
        key: HeldKey,
        form_index: usize,
        row: &HeldRow,
        rank: usize,
        slot: usize,
    ) {
        let entry = row.entry[slot];
        let dependency = match entry {
            Entry::Copy => Dependency::CopyPair {
                floor: at.floor,
                target: at.tokens.len(),
                pair: at.tokens.get(at.floor..).and_then(|window| {
                    let [.., a, b] = window else { return None };
                    Some([*a, *b])
                }),
            },
            Entry::Pointer {
                back,
                ahead,
                wide,
                before,
            } => {
                let anchor = at.start.checked_sub(1 + usize::from(back));
                Dependency::PointerStand {
                    floor: at.floor,
                    start: at.start,
                    anchor,
                    anchor_token: anchor.and_then(|i| at.tokens.get(i)).copied(),
                    preceding_token: anchor
                        .and_then(|i| i.checked_sub(1))
                        .and_then(|i| at.tokens.get(i))
                        .copied(),
                    reach: ahead,
                    before: (ahead > 0).then_some(before),
                    wide,
                    failure: pointer_read(at, back, ahead, wide, (ahead > 0).then_some(before))
                        .err()
                        .unwrap_or("unexpected_success"),
                    stand_by: match at.stand.by {
                        StandBy::Latest => "latest",
                        StandBy::Pair => "pair",
                        StandBy::Octonion => "octonion",
                    },
                }
            }
            _ => Dependency::Unsupported,
        };
        self.pending.push(MissEvent {
            index: at.tokens.len() - at.start,
            tier,
            form: key.form,
            form_index,
            history: history_words(key.history),
            tail: key.tail,
            empty: key.empty,
            rank,
            slot,
            right: row.count[slot],
            wrong: row.wrong[slot],
            entry: saved::entry_fields(entry),
            dependency,
            decision: None,
            resolution: "unresolved",
            operator: entry,
        });
    }

    pub(super) fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    pub(super) fn witness(&mut self, witness: Option<ReadWitness>) {
        self.witness = witness;
    }

    pub(super) fn finish_step(
        &mut self,
        step: Option<&CursorStep>,
        expected_copy: Option<usize>,
        at: &Place,
        eos: u32,
    ) {
        let witness = self.witness.take();
        if self.pending.is_empty() {
            return;
        }
        let prompt_floor = at.floor.min(at.start);
        let current_turn_floor = at.tokens[prompt_floor..at.start]
            .iter()
            .rposition(|&token| token == eos)
            .map_or(prompt_floor, |index| prompt_floor + index + 1);
        for mut miss in self.pending.drain(..) {
            if let Some(step) = step {
                miss.resolution =
                    resolve(&miss, witness, step, expected_copy, at, current_turn_floor);
                miss.decision = Some(MissDecision {
                    proposal_raw: step.proposal_raw,
                    raw: step.raw,
                    incoming_cursor: step.decision.incoming_cursor,
                    lookup_cursor: step.decision.lookup_cursor,
                    active_before: step.active_before,
                    attempt_source: step.attempt_source,
                    action: step.action,
                    current_turn_floor,
                    expected_copy,
                    witness,
                });
            }
            self.unresolved |= miss.resolution == "unresolved";
            self.events.push(miss);
        }
    }
}

fn resolve(
    miss: &MissEvent,
    witness: Option<ReadWitness>,
    step: &CursorStep,
    expected_copy: Option<usize>,
    at: &Place,
    current_turn_floor: usize,
) -> &'static str {
    let Some(witness) = witness else {
        return "unresolved";
    };
    let Entry::Pointer {
        back: missed_back,
        ahead: missed_reach,
        ..
    } = miss.operator
    else {
        return "unresolved";
    };
    let source = witness.source;
    if witness.origin != "selected_row"
        || witness.right < ROW_RIGHT
        || witness.operator == miss.operator
        || step.stock_source != Some(source)
        || step.raw[21] != source as u32
        || step.stock_token != witness.token
        || step.raw[22] != witness.token
        || source >= at.start
        || at.tokens.get(source) != Some(&witness.token)
    {
        return "unresolved";
    }

    if expected_copy == Some(source) && step.attempt_source == Some(source) {
        return "combined_copy";
    }

    if let Entry::Pointer { back, ahead: 0, .. } = witness.operator {
        if missed_reach > 0
            && missed_back != back
            && source >= current_turn_floor
            && at.start.checked_sub(1 + usize::from(back)) == Some(source)
        {
            return "direct_anchor";
        }
    }
    "unresolved"
}
