use super::fact_source::{BoundFact, FactRole};
use super::persistent_cursor_diagnostic::{CursorDecision, CursorStep};
use super::statement_release::{copied_first_period, Pending, ReleaseReceipt, SelectedRow};
use super::{window_at, Asked, Entry, History, Ladder, Named, Place, MAX_ORDER, NO_WORD};
use serde::{Deserialize, Serialize};

// The actual winning D11 Ladder EOS from the #4239 STOP-donor assay.
const EOS_SUFFIX: [u32; MAX_ORDER] = [
    351, 666, 33, 201, 35, 560, 652, 714, 28, 2997, 1541, 435, 2551, 267, 307, 397, 271, 1934,
    1235, 16,
];
const EOS_PAIR_KEY: u32 = 393486451;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PostHomePending {
    Stop,
    Job,
}

#[derive(Clone, Copy)]
pub enum PostHomeMode {
    Native,
    Controlled(PostHomePending),
}

#[derive(Serialize)]
pub struct PostHomeReceipt {
    index: usize,
    period_index: usize,
    period_source: usize,
    job_span: [usize; 2],
    home_span: [usize; 2],
    first_release_index: usize,
    incoming_cursor: Option<usize>,
    lookup_cursor: Option<usize>,
    pending: Option<PostHomePending>,
    status: &'static str,
    live_forms: Vec<u32>,
    live_history: [u32; 8],
    live_tail: u32,
    live_empty: bool,
    live_window: Vec<u32>,
    donor_suffix: Option<[u32; MAX_ORDER]>,
    donor_pair_key: Option<u32>,
    selected_layer: Option<&'static str>,
    selected_slot: Option<usize>,
    selected_count: Option<u32>,
    ladder_origin: Option<&'static str>,
    ladder_read: Option<serde_json::Value>,
}

impl PostHomeReceipt {
    pub fn selected_emission_matches(&self, steps: &[CursorStep], eos: u32) -> bool {
        self.status != "selected"
            || (steps.len() == self.index + 1
                && steps.get(self.index).is_some_and(|step| {
                    step.action == "native_eos"
                        && !step.native_exhausted
                        && step.decision.release_pending
                        && step.decision.incoming_cursor == self.incoming_cursor
                        && step.decision.lookup_cursor == self.lookup_cursor
                        && step.stock_token == eos
                        && step.stock_source.is_none()
                        && step.proposal_raw[0] == 2
                        && step.proposal_raw[21] == NO_WORD
                        && step.proposal_raw[22] == eos
                        && step.raw[0] == 2
                        && step.raw[21] == NO_WORD
                        && step.raw[22] == eos
                }))
    }
}

pub(super) fn verified_boundary(
    prompt: &[u32],
    steps: &[CursorStep],
    decision: CursorDecision,
    job: BoundFact,
    home: BoundFact,
    first: &ReleaseReceipt,
    first_offset: usize,
) -> bool {
    if job.role != FactRole::Job
        || home.role != FactRole::Home
        || (job.span[0] <= home.span[1] && home.span[0] <= job.span[1])
        || decision.index != steps.len()
        || first.index != first_offset
        || first.first_role != FactRole::Job
        || first.period_source != job.span[1]
        || first.period_index.checked_add(1) != Some(first.index)
        || !matches!(first.pending, Pending::Home)
        || first.lookup != "live"
        || first.status != "selected"
        || first.next_span != Some(home.span)
        || !first.matches_emission(steps)
    {
        return false;
    }
    let Some(first_step) = steps.get(first_offset) else {
        return false;
    };
    let job_steps = &steps[..first_offset];
    let home_steps = &steps[first_offset..];
    let home_decision = CursorDecision {
        index: home_steps.len(),
        ..decision
    };
    copied_first_period(job, prompt, job_steps, first_step.decision)
        && copied_first_period(home, prompt, home_steps, home_decision)
}

impl Asked {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn post_home_destination(
        &self,
        mode: PostHomeMode,
        job: BoundFact,
        home: BoundFact,
        first_release_index: usize,
        ladder: &Ladder,
        decision: CursorDecision,
        forms: &[u32],
        history: &History,
        at: &Place,
        empty: bool,
    ) -> (PostHomeReceipt, Option<SelectedRow>) {
        let pending = match mode {
            PostHomeMode::Native => None,
            PostHomeMode::Controlled(pending) => Some(pending),
        };
        let live = window_at(at.tokens, at.tokens.len(), self.context, self.bos);
        let mut receipt = PostHomeReceipt {
            index: decision.index,
            period_index: decision.index - 1,
            period_source: home.span[1],
            job_span: job.span,
            home_span: home.span,
            first_release_index,
            incoming_cursor: decision.incoming_cursor,
            lookup_cursor: decision.lookup_cursor,
            pending,
            status: "native",
            live_forms: forms.to_vec(),
            live_history: super::remaining_form::words(history.address()),
            live_tail: history.tails(at.ahead()).0,
            live_empty: empty,
            live_window: live.to_vec(),
            donor_suffix: None,
            donor_pair_key: None,
            selected_layer: None,
            selected_slot: None,
            selected_count: None,
            ladder_origin: None,
            ladder_read: None,
        };
        if !matches!(pending, Some(PostHomePending::Stop)) {
            return (receipt, None);
        }

        let read = ladder.next_read(&EOS_SUFFIX, true);
        receipt.status = "row_unavailable";
        receipt.donor_suffix = Some(EOS_SUFFIX);
        let [.., a, b] = EOS_SUFFIX;
        receipt.donor_pair_key = ladder.pair.address(a, b);
        receipt.ladder_read =
            Some(ladder.post_job_trace(&EOS_SUFFIX, read.map(|(token, _, _)| token)));
        let selected = read.and_then(|(token, source, origin)| {
            let pair = ladder.pair.read(a, b)?;
            let longer_row = ladder.orders.iter().any(|&order| {
                let key = Ladder::address(&EOS_SUFFIX[MAX_ORDER - order..]);
                ladder.rows.get(&key).and_then(super::Row::output).is_some()
            });
            if receipt.donor_pair_key != Some(EOS_PAIR_KEY)
                || longer_row
                || pair.output() != Some(self.eos)
                || pair.pointer[0] != self.eos
                || pair.count[0] != 9
                || pair.trust != [0, 8]
                || token != self.eos
                || source.is_some()
                || !matches!(origin, "row" | "row_agreement")
            {
                return None;
            }
            receipt.status = "selected";
            receipt.selected_layer = Some("ladder");
            receipt.selected_slot = Some(0);
            receipt.selected_count = Some(pair.count[0]);
            receipt.ladder_origin = Some(origin);
            Some(SelectedRow::Ladder(
                Named {
                    token,
                    source,
                    by: Entry::Empty,
                },
                None,
                origin,
            ))
        });
        (receipt, selected)
    }
}
