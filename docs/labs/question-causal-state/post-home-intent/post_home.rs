use super::persistent_cursor_diagnostic::{CursorStep, JOB_OPENER};
use super::remaining_form::FormState;
use super::{saved, Asked, Entry, HeldKey, HeldRow, History, Place, NO_WORD, ROW_RIGHT};

pub const JOB_FORM: u32 = 1223;
pub const EOS_FORM: u32 = 9;

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PostHomePolicy {
    Baseline,
    EmptyNeutral,
    EosNothing,
    JobNothing,
    EosNeutral,
    JobNeutral,
    BothNeutral,
    BothNeutralReversed,
}

impl PostHomePolicy {
    pub(super) fn state(self) -> FormState {
        match self {
            Self::Baseline | Self::EosNothing | Self::JobNothing => FormState::Nothing,
            _ => FormState::Neutral,
        }
    }

    fn eos(self) -> bool {
        matches!(
            self,
            Self::EosNothing | Self::EosNeutral | Self::BothNeutral | Self::BothNeutralReversed
        )
    }

    fn job(self) -> bool {
        matches!(
            self,
            Self::JobNothing | Self::JobNeutral | Self::BothNeutral | Self::BothNeutralReversed
        )
    }
}

#[derive(serde::Serialize)]
pub struct PostHomeProbe {
    index: usize,
    policy: PostHomePolicy,
    mask: FormState,
    original_forms: Vec<u32>,
    pub(super) effective_forms: Vec<u32>,
    job_anchor: Option<JobAnchor>,
    reordered: bool,
    placements: Vec<RowPlacement>,
    #[serde(skip)]
    overlay: Vec<(HeldKey, HeldRow)>,
}

#[derive(serde::Serialize)]
struct JobAnchor {
    observed_form: Option<u32>,
    observed_entry: [u32; 5],
    observed_token: u32,
    observed_source: Option<u32>,
    same_native_opener: bool,
}

#[derive(serde::Serialize)]
struct RowPlacement {
    form: u32,
    history: [u32; 8],
    tail: u32,
    empty: bool,
    entry: [u32; 5],
    right: u32,
    wrong: u32,
    origin: &'static str,
    status: &'static str,
}

impl PostHomeProbe {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new(
        asked: &Asked,
        policy: PostHomePolicy,
        index: usize,
        forms: &[u32],
        history: &History,
        at: &Place,
        empty: bool,
        first_step: Option<&CursorStep>,
    ) -> Self {
        let mut probe = Self {
            index,
            policy,
            mask: policy.state(),
            original_forms: forms.to_vec(),
            effective_forms: forms.to_vec(),
            job_anchor: first_step.map(|step| {
                let raw = &step.proposal_raw;
                let observed_entry = [raw[16], raw[17], raw[18], raw[19], raw[20]];
                let expected = saved::entry_fields(Entry::Token(JOB_OPENER[0]));
                JobAnchor {
                    observed_form: (raw[2] != NO_WORD).then_some(raw[2]),
                    observed_entry,
                    observed_token: raw[22],
                    observed_source: (raw[21] != NO_WORD).then_some(raw[21]),
                    same_native_opener: raw[2] == JOB_FORM
                        && observed_entry == expected
                        && raw[22] == JOB_OPENER[0]
                        && raw[21] == NO_WORD,
                }
            }),
            reordered: false,
            placements: Vec::new(),
            overlay: Vec::new(),
        };

        let words = history.address();
        let (tail, _) = history.tails(at.ahead());
        for (form, token, enabled) in [
            (JOB_FORM, JOB_OPENER[0], policy.job()),
            (EOS_FORM, asked.eos, policy.eos()),
        ] {
            if !enabled {
                continue;
            }
            let key = HeldKey {
                form,
                history: words,
                tail,
                empty,
            };
            let entry = Entry::Token(token);
            let status = if !forms.contains(&form) {
                "form_absent"
            } else if asked.rows.contains_key(&key) {
                "collision"
            } else {
                let mut row = HeldRow::default();
                row.entry[0] = entry;
                row.count[0] = ROW_RIGHT;
                probe.overlay.push((key, row));
                "installed"
            };
            probe.placements.push(RowPlacement {
                form,
                history: std::array::from_fn(|i| (words[i / 4] >> (96 - 32 * (i % 4))) as u32),
                tail,
                empty,
                entry: saved::entry_fields(entry),
                right: ROW_RIGHT,
                wrong: 0,
                origin: "synthesized_native_token",
                status,
            });
        }

        if policy == PostHomePolicy::BothNeutralReversed && probe.overlay.len() == 2 {
            if let Some((job, eos)) = forms
                .iter()
                .position(|&f| f == JOB_FORM)
                .zip(forms.iter().position(|&f| f == EOS_FORM))
            {
                probe.effective_forms.swap(job, eos);
                probe.reordered = true;
            }
        }
        probe
    }

    pub(super) fn row(&self, key: &HeldKey) -> Option<&HeldRow> {
        self.overlay
            .iter()
            .find(|(placed, _)| placed == key)
            .map(|(_, row)| row)
    }
}
