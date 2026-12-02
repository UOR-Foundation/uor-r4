use super::fact_source::{BoundFact, FactRole};
use super::persistent_cursor_diagnostic::{CursorDecision, CursorStep, PERIOD};
use super::{
    saved, window_at, Asked, Entry, HeldKey, History, Ladder, LookupKey, Named, Place, MAX_ORDER,
    NO_WORD, ROW_RIGHT,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Pending {
    Stop,
    Job,
    Home,
}

impl Pending {
    pub fn role(self) -> Option<FactRole> {
        match self {
            Self::Stop => None,
            Self::Job => Some(FactRole::Job),
            Self::Home => Some(FactRole::Home),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseKey {
    pub form: u32,
    pub history: [u32; 8],
    pub tail: u32,
    pub empty: bool,
}

impl ReleaseKey {
    fn held(self) -> HeldKey {
        HeldKey {
            form: self.form,
            history: std::array::from_fn(|i| {
                self.history[i * 4..i * 4 + 4]
                    .iter()
                    .fold(0, |word, part| (word << 32) | u128::from(*part))
            }),
            tail: self.tail,
            empty: self.empty,
        }
    }

    fn from_held(key: HeldKey) -> Self {
        Self {
            form: key.form,
            history: std::array::from_fn(|i| (key.history[i / 4] >> (96 - 32 * (i % 4))) as u32),
            tail: key.tail,
            empty: key.empty,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum ReleaseRoute {
    Live,
    Donor(StoredReleaseKey),
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(untagged)]
pub enum StoredReleaseKey {
    Held(ReleaseKey),
    Ladder(LadderReleaseKey),
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LadderReleaseKey {
    pub suffix: [u32; MAX_ORDER],
}

#[derive(Clone, Copy)]
pub(super) struct Completion {
    pub(super) pending: Pending,
    next_span: Option<[usize; 2]>,
    pub(super) route: ReleaseRoute,
}

impl Completion {
    pub(super) fn next(self) -> Option<BoundFact> {
        Some(BoundFact {
            role: self.pending.role()?,
            span: self.next_span?,
            completion: None,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct ReleaseReceipt {
    pub(super) index: usize,
    pub(super) period_index: usize,
    pub(super) period_source: usize,
    pub(super) first_role: FactRole,
    pub(super) pending: Pending,
    pub(super) next_span: Option<[usize; 2]>,
    pub(super) status: &'static str,
    pub(super) lookup: &'static str,
    pub(super) desired_token: u32,
    pub(super) desired_form: Option<u32>,
    pub(super) live_history: [u32; 8],
    pub(super) live_tail: u32,
    pub(super) selected_key: Option<ReleaseKey>,
    pub(super) offered_key: Option<ReleaseKey>,
    pub(super) donor_suffix: Option<[u32; MAX_ORDER]>,
    pub(super) selected_slot: Option<usize>,
    pub(super) selected_count: Option<u32>,
    pub(super) selected_layer: Option<&'static str>,
    pub(super) selected_entry: Option<[u32; 5]>,
    pub(super) selected_source: Option<usize>,
    pub(super) ladder_read: Option<serde_json::Value>,
}

impl ReleaseReceipt {
    pub fn matches_emission(&self, steps: &[CursorStep]) -> bool {
        if self.status != "selected" {
            return true;
        }
        let Some(step) = steps.get(self.index) else {
            return false;
        };
        let raw = &step.raw;
        if raw[22] != self.desired_token
            || raw[21] != self.selected_source.map_or(NO_WORD, |source| source as u32)
        {
            return false;
        }
        match (self.selected_layer, self.selected_key, self.selected_entry) {
            (Some("held"), Some(key), Some(entry)) => {
                raw[0] <= 1
                    && raw[2] == key.form
                    && raw[4] == u32::from(key.empty)
                    && raw[5] == key.tail
                    && raw[6..14] == key.history
                    && raw[16..21] == entry
            }
            (Some("ladder"), None, None) => raw[0] == 2,
            _ => false,
        }
    }
}

pub(super) fn copied_first_period(
    fact: BoundFact,
    prompt: &[u32],
    steps: &[CursorStep],
    decision: CursorDecision,
) -> bool {
    let [lo, hi] = fact.span;
    let opener = fact.role.opener();
    decision.release_pending
        && decision.index == steps.len()
        && decision.incoming_cursor == Some(hi)
        && decision.lookup_cursor == Some(hi)
        && steps.len() == opener.len() + hi - lo + 1
        && steps[..opener.len()]
            .iter()
            .map(|s| s.raw[22])
            .eq(opener.iter().copied())
        && steps[opener.len()..]
            .iter()
            .zip(lo..=hi)
            .all(|(s, address)| {
                s.action
                    == if address == lo {
                        "entry_latch"
                    } else {
                        "continue"
                    }
                    && s.attempt_source == Some(address)
                    && u32::try_from(address).ok() == Some(s.raw[21])
                    && prompt.get(address) == Some(&s.raw[22])
                    && (s.raw[22] == PERIOD) == (address == hi)
                    && s.release_armed == (address == hi)
            })
}

impl BoundFact {
    pub fn with_completion(
        mut self,
        pending: Pending,
        next: Option<Self>,
        route: ReleaseRoute,
    ) -> Self {
        let next = next.filter(|next| {
            pending.role() == Some(next.role)
                && next.role != self.role
                && (next.span[1] < self.span[0] || next.span[0] > self.span[1])
        });
        self.completion = Some(Completion {
            pending,
            next_span: next.map(|next| next.span),
            route,
        });
        self
    }
}

pub(super) enum SelectedRow {
    Held([u32; 1], Option<LookupKey>),
    Ladder(Named, Option<usize>, &'static str),
}

impl Asked {
    /// Expose immutable held literals for a prior-artifact address census.
    pub fn saved_release_literals(&self) -> Vec<(u32, ReleaseKey, usize, u32)> {
        let home = FactRole::Home;
        let job = FactRole::Job;
        let mut rows = Vec::new();
        for (&key, row) in &self.rows {
            for (i, &entry) in row.entry.iter().enumerate() {
                let Entry::Token(token) = entry else { continue };
                if row.count[i] >= ROW_RIGHT
                    && (token == self.eos
                        || (key.form == home.form() && token == home.opener()[0])
                        || (key.form == job.form() && token == job.opener()[0]))
                {
                    rows.push((token, ReleaseKey::from_held(key), i, row.count[i]));
                }
            }
        }
        rows.sort_unstable_by_key(|(token, key, slot, _)| {
            (*token, key.form, key.history, key.tail, key.empty, *slot)
        });
        rows
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn statement_destination(
        &self,
        first: BoundFact,
        completion: Completion,
        ladder: &Ladder,
        decision: CursorDecision,
        forms: &[u32],
        history: &History,
        at: &Place,
        empty: bool,
        missed: bool,
    ) -> (ReleaseReceipt, Option<SelectedRow>) {
        let wanted = completion.pending.role();
        let expected = wanted.map_or(self.eos, |r| r.opener()[0]);
        let desired_form = wanted.map(FactRole::form);
        let (donor, suffix) = match completion.route {
            ReleaseRoute::Live => (None, None),
            ReleaseRoute::Donor(StoredReleaseKey::Held(key)) => (Some(key), None),
            ReleaseRoute::Donor(StoredReleaseKey::Ladder(key)) => (None, Some(key.suffix)),
        };
        let [_, hi] = first.span;
        let live = ReleaseKey::from_held(HeldKey {
            form: first.role.form(),
            history: history.address(),
            tail: history.tails(at.ahead()).0,
            empty,
        });
        let mut receipt = ReleaseReceipt {
            index: decision.index,
            period_index: decision.index - 1,
            period_source: hi,
            first_role: first.role,
            pending: completion.pending,
            next_span: completion.next_span,
            status: "row_unavailable",
            lookup: if matches!(completion.route, ReleaseRoute::Live) {
                "live"
            } else {
                "donor"
            },
            desired_token: expected,
            desired_form,
            live_history: live.history,
            live_tail: live.tail,
            selected_key: None,
            offered_key: donor,
            donor_suffix: suffix,
            selected_slot: None,
            selected_count: None,
            selected_layer: None,
            selected_entry: None,
            selected_source: None,
            ladder_read: None,
        };
        if wanted.is_some() && completion.next_span.is_none() {
            receipt.status = "next_span_unverified";
            return (receipt, None);
        }
        let prompt = &at.tokens[..at.start];
        let prior_assistant = super::assistant_next::previous_assistant(
            prompt,
            self.bos,
            self.eos,
            1 + super::persistent_cursor_diagnostic::USER_MARKER.len(),
        );
        let is_destination = |named: Named, form| {
            if named.token != expected {
                return false;
            }
            match (wanted, named.source) {
                (None, None) => named.by == Entry::Token(expected),
                (Some(role), None) => role.form() == form && named.by == Entry::Token(expected),
                (Some(role), Some(source)) => prior_assistant.is_some_and(|(start, end)| {
                    source >= start
                        && source + role.opener().len() <= end
                        && prompt.get(source..source + role.opener().len()) == Some(role.opener())
                }),
                (None, Some(_)) => false,
            }
        };
        let choose = |form, exact: Option<HeldKey>| {
            let focused = [form];
            let mut selected_missed = missed;
            let winner = self.answer_with_lookup(
                &focused,
                history,
                at,
                empty,
                &mut selected_missed,
                None,
                None,
                None,
                exact.map(LookupKey::Exact),
                None,
            )?;
            let (named, _, hit) = winner;
            if !is_destination(named, form) {
                return None;
            }
            let key = HeldKey {
                form,
                history: hit.history,
                tail: hit.tail,
                empty: hit.empty,
            };
            let row = self.rows.get(&key)?;
            let slot = row
                .ranked_slots(at.stand.reads.precise)
                .find(|&slot| row.count[slot] >= ROW_RIGHT && row.entry[slot] == named.by)?;
            Some((
                (winner, focused, exact.map(LookupKey::Exact)),
                key,
                slot,
                row.count[slot],
            ))
        };
        let selected = match completion.route {
            ReleaseRoute::Donor(StoredReleaseKey::Held(key)) => choose(key.form, Some(key.held())),
            ReleaseRoute::Donor(StoredReleaseKey::Ladder(_)) => None,
            ReleaseRoute::Live => desired_form
                .into_iter()
                .chain(forms.iter().copied())
                .chain(std::iter::once(super::post_home::EOS_FORM))
                .find_map(|form| choose(form, None)),
        };
        let winner = selected.map(|((winner, forms, lookup_key), key, slot, count)| {
            let named = winner.0;
            receipt.status = "selected";
            receipt.selected_key = Some(ReleaseKey::from_held(key));
            receipt.selected_slot = Some(slot);
            receipt.selected_count = Some(count);
            receipt.selected_layer = Some("held");
            receipt.selected_entry = Some(saved::entry_fields(named.by));
            receipt.selected_source = named.source;
            SelectedRow::Held(forms, lookup_key)
        });
        if winner.is_some() || donor.is_some() {
            return (receipt, winner);
        }
        let window = suffix.as_ref().map_or_else(
            || window_at(at.tokens, at.tokens.len(), self.context, self.bos),
            |suffix| suffix.as_slice(),
        );
        let fallback = ladder.next_read(window, true);
        receipt.ladder_read =
            Some(ladder.post_job_trace(window, fallback.map(|(token, _, _)| token)));
        let selected = fallback.and_then(|(token, source, origin)| {
            if token != expected || source.is_some() || !matches!(origin, "row" | "row_agreement") {
                return None;
            }
            receipt.status = "selected";
            receipt.selected_layer = Some("ladder");
            Some(SelectedRow::Ladder(
                Named {
                    token,
                    source: None,
                    by: Entry::Empty,
                },
                None,
                origin,
            ))
        });
        (receipt, selected)
    }
}
