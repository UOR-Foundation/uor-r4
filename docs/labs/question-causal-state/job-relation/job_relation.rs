use super::persistent_cursor_diagnostic::{CursorDecision, ASSISTANT_MARKER, NEWLINE, USER_MARKER};
use super::{remaining_form::words, saved::entry_fields, Entry, Hit, Named, Place};
use serde::Serialize;

const QUESTION_MARK: u32 = 33;

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum RelationMode {
    Veto,
    Source,
    Wrong,
}

#[derive(Clone, Copy, Serialize)]
pub(super) struct Read {
    token: u32,
    source: Option<usize>,
    entry: [u32; 5],
    form: Option<u32>,
    form_rank: Option<usize>,
    history: Option<[u32; 8]>,
    tail: Option<u32>,
    empty_row: Option<bool>,
    own_row: Option<bool>,
    ladder_winner: Option<&'static str>,
    ladder_copy_source: Option<usize>,
}

impl Read {
    pub(super) fn named(named: Named) -> Self {
        Self {
            token: named.token,
            source: named.source,
            entry: entry_fields(named.by),
            form: None,
            form_rank: None,
            history: None,
            tail: None,
            empty_row: None,
            own_row: None,
            ladder_winner: None,
            ladder_copy_source: None,
        }
    }

    pub(super) fn native(
        forms: &[u32],
        held: Option<(Named, usize, Hit)>,
        ladder: Option<(Named, Option<usize>, &'static str)>,
    ) -> Option<Self> {
        if let Some((named, rank, hit)) = held {
            return Some(Self {
                form: forms.get(rank).copied(),
                form_rank: Some(rank),
                history: Some(words(hit.history)),
                tail: Some(hit.tail),
                empty_row: Some(hit.empty),
                own_row: Some(hit.own),
                ..Self::named(named)
            });
        }
        let (named, source, winner) = ladder?;
        Some(Self {
            ladder_winner: Some(winner),
            ladder_copy_source: source,
            ..Self::named(named)
        })
    }

    pub(super) fn rejects_pointer_at(self, source: usize) -> bool {
        self.entry[0] == 2 && self.source == Some(source)
    }
}

#[derive(Serialize)]
pub(super) struct RelationEvent {
    pub(super) index: usize,
    pub(super) incoming_cursor: Option<usize>,
    pub(super) lookup_cursor: Option<usize>,
    pub(super) question_tail_address: Option<usize>,
    pub(super) question_tail_token: Option<u32>,
    pub(super) proposal: Option<Read>,
    pub(super) rejected: Option<Read>,
    pub(super) selected: Option<Read>,
    pub(super) emitted: Option<Read>,
    pub(super) expected_source: Option<usize>,
    pub(super) expected_token: Option<u32>,
    pub(super) candidate: Option<Read>,
    pub(super) candidate_cursor: Option<usize>,
    pub(super) same_token: bool,
    pub(super) value_address: Option<usize>,
    pub(super) period_address: Option<usize>,
    pub(super) status: &'static str,
}

impl RelationEvent {
    pub(super) fn new(
        decision: CursorDecision,
        at: &Place,
        eos: u32,
        proposal: Option<Read>,
    ) -> Self {
        let prompt = &at.tokens[..at.start];
        let question_tail_address = question_tail(prompt, eos);
        Self {
            index: decision.index,
            incoming_cursor: decision.incoming_cursor,
            lookup_cursor: decision.lookup_cursor,
            question_tail_address,
            question_tail_token: question_tail_address.map(|address| prompt[address]),
            proposal,
            rejected: None,
            selected: None,
            emitted: None,
            expected_source: None,
            expected_token: None,
            candidate: None,
            candidate_cursor: None,
            same_token: false,
            value_address: None,
            period_address: None,
            status: "eligible",
        }
    }
}

#[derive(Serialize)]
pub(super) struct JobRelation {
    pub(super) mode: RelationMode,
    pub(super) event: Option<RelationEvent>,
}

pub(super) fn question_tail(prompt: &[u32], eos: u32) -> Option<usize> {
    let body = prompt.strip_suffix(&ASSISTANT_MARKER)?;
    let question = body.strip_suffix(&[QUESTION_MARK, NEWLINE])?;
    let address = question.len().checked_sub(1)?;
    let user = question
        .windows(USER_MARKER.len())
        .rposition(|marker| marker == USER_MARKER)?;
    let assistant = question
        .windows(ASSISTANT_MARKER.len())
        .rposition(|marker| marker == ASSISTANT_MARKER)?;
    let turn = question.get(user + USER_MARKER.len()..)?;
    (assistant < user && !turn.is_empty() && !turn.contains(&eos) && question[address] != NEWLINE)
        .then_some(address)
}

pub(super) fn read_from(at: &Place, source: usize) -> Option<(Named, usize)> {
    let cursor = source.checked_sub(1)?;
    let named = Entry::Next.name(&Place {
        cursor: Some(cursor),
        ..*at
    })?;
    (named.source == Some(source)).then_some((named, cursor))
}
