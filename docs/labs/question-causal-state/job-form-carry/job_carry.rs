use super::persistent_cursor_diagnostic::{JOB_OPENER, PERIOD};
use super::post_home::{PostHomePolicy, JOB_FORM};
use super::{Entry, FormLookup, History, Hit, Named};

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CarryPolicy {
    Baseline,
    JobNeutral,
    Form,
    History,
    Both,
}

impl CarryPolicy {
    pub(super) fn release(self) -> PostHomePolicy {
        if self == Self::Baseline {
            PostHomePolicy::Baseline
        } else {
            PostHomePolicy::JobNeutral
        }
    }

    fn form_only(self) -> bool {
        matches!(self, Self::Form | Self::Both)
    }

    fn local_history(self) -> bool {
        matches!(self, Self::History | Self::Both)
    }
}

pub(super) struct CarryQuery {
    pub(super) form: Option<u32>,
    pub(super) local: History,
    pub(super) use_local: bool,
}

#[derive(serde::Serialize)]
pub struct JobCarry {
    policy: CarryPolicy,
    anchor_index: usize,
    form: u32,
    anchor_token: u32,
    anchor_source: Option<usize>,
    anchor_global_history_after: [u32; 8],
    anchor_local_history_after: [u32; 8],
    form_only: bool,
    local_history_enabled: bool,
    decisions: Vec<CarryDecision>,
    end: Option<CarryEnd>,
    pub(super) restore_lookup: Option<FormLookup>,
    #[serde(skip)]
    local: History,
}

#[derive(serde::Serialize)]
struct CarryDecision {
    index: usize,
    global_history_before: [u32; 8],
    global_history_after: [u32; 8],
    local_history_before: [u32; 8],
    local_history_after: [u32; 8],
    effective_history: &'static str,
    emitted_token: Option<u32>,
    emitted_source: Option<usize>,
    lookup: FormLookup,
}

#[derive(serde::Serialize)]
struct CarryEnd {
    reason: &'static str,
    index: usize,
}

pub(super) fn address(history: &History) -> [u32; 8] {
    let words = history.address();
    std::array::from_fn(|i| (words[i / 4] >> (96 - 32 * (i % 4))) as u32)
}

impl JobCarry {
    pub(super) fn from_winner(
        policy: CarryPolicy,
        index: usize,
        form: u32,
        held: Option<(Named, usize, Hit)>,
        emitted: Named,
        global: &History,
    ) -> Option<Self> {
        let (winner, _, _) = held?;
        if policy == CarryPolicy::Baseline
            || form != JOB_FORM
            || winner != emitted
            || emitted.token != JOB_OPENER[0]
            || emitted.source.is_some()
            || emitted.by != Entry::Token(emitted.token)
        {
            return None;
        }
        let mut local = History::default();
        local.push(emitted.token, emitted.source);
        Some(Self {
            policy,
            anchor_index: index,
            form,
            anchor_token: emitted.token,
            anchor_source: emitted.source,
            anchor_global_history_after: address(global),
            anchor_local_history_after: address(&local),
            form_only: policy.form_only(),
            local_history_enabled: policy.local_history(),
            decisions: Vec::new(),
            end: None,
            restore_lookup: None,
            local,
        })
    }

    pub(super) fn query(&self) -> Option<CarryQuery> {
        self.end.is_none().then(|| CarryQuery {
            form: self.form_only.then_some(self.form),
            local: self.local.clone(),
            use_local: self.local_history_enabled,
        })
    }

    pub(super) fn needs_restore(&self) -> bool {
        self.end.as_ref().is_some_and(|end| end.reason == "period") && self.restore_lookup.is_none()
    }

    pub(super) fn finish_lookup(
        &mut self,
        index: usize,
        global_before: [u32; 8],
        global_after: &History,
        lookup: FormLookup,
        emitted: Option<Named>,
        eos: u32,
    ) {
        let local_history_before = address(&self.local);
        let reason = match emitted {
            Some(named) => {
                self.local.push(named.token, named.source);
                if named.token == eos {
                    Some("eos")
                } else if named.token == PERIOD {
                    Some("period")
                } else {
                    None
                }
            }
            None => Some("exhausted"),
        };
        self.decisions.push(CarryDecision {
            index,
            global_history_before: global_before,
            global_history_after: address(global_after),
            local_history_before,
            local_history_after: address(&self.local),
            effective_history: if self.local_history_enabled {
                "local"
            } else {
                "global"
            },
            emitted_token: emitted.map(|named| named.token),
            emitted_source: emitted.and_then(|named| named.source),
            lookup,
        });
        if let Some(reason) = reason {
            self.end = Some(CarryEnd { reason, index });
        }
    }

    pub(super) fn finish_pass(&mut self, terminal: &'static str, index: usize) {
        if self.end.is_none() {
            self.end = Some(CarryEnd {
                reason: terminal,
                index,
            });
        }
    }
}
