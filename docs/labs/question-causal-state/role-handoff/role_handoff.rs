use super::first_role::FirstRoleMode;
use super::home_entry::HOME_OPENER;
use super::persistent_cursor_diagnostic::{
    CursorDecision, ASSISTANT_MARKER, JOB_OPENER, NEWLINE, PERIOD, USER_MARKER,
};
use super::post_home::JOB_FORM;
use super::remaining_form::{words, FormState, HOME_FORM};
use super::{
    valid_home_entry, Asked, Entry, FormLookup, HeldKey, History, Hit, LookupKey, Named, Place,
};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RoleHandoffMode {
    RoleEligible,
    HomeHandoff,
    RoleHandoff,
    HandoffWrong,
    HandoffHome,
    HandoffKey,
    HandoffBadKey,
}

impl RoleHandoffMode {
    pub(super) fn opening(self) -> FirstRoleMode {
        match self {
            Self::RoleEligible | Self::RoleHandoff | Self::HandoffKey | Self::HandoffBadKey => {
                FirstRoleMode::Eligible
            }
            Self::HomeHandoff => FirstRoleMode::Stored,
            Self::HandoffWrong | Self::HandoffHome => FirstRoleMode::HomeEligible,
        }
    }

    fn key_form(self) -> Option<u32> {
        match self {
            Self::HandoffKey => Some(JOB_FORM),
            Self::HandoffBadKey => Some(HOME_FORM),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Serialize)]
struct Span {
    start: usize,
    period: usize,
}

impl Span {
    fn authenticated(
        prompt: &[u32],
        trusted: usize,
        proposed: usize,
        turn_end: usize,
        bos: u32,
        eos: u32,
    ) -> Option<Self> {
        if proposed != trusted {
            return None;
        }
        let value = prompt.get(trusted..turn_end)?;
        let period = value.iter().position(|&token| token == PERIOD)?;
        if period == 0
            || value[..period]
                .iter()
                .any(|&token| [bos, eos, NEWLINE].contains(&token))
            || [USER_MARKER.as_slice(), ASSISTANT_MARKER.as_slice()]
                .iter()
                .any(|marker| value[..period].windows(marker.len()).any(|w| w == *marker))
        {
            return None;
        }
        Some(Self {
            start: trusted,
            period: trusted + period,
        })
    }
}

#[derive(Serialize)]
struct EntryAttempt {
    index: usize,
    expected_source: Option<usize>,
    candidate_source: Option<usize>,
    expected_token: Option<u32>,
    candidate_token: Option<u32>,
    same_token: bool,
    status: &'static str,
    span: Option<Span>,
}

#[derive(Clone, Copy, Serialize)]
struct CopyRead {
    index: usize,
    source: usize,
    token: u32,
    cursor: usize,
    incoming_cursor: Option<usize>,
    lookup_cursor: Option<usize>,
}

#[derive(Serialize)]
struct Release {
    index: usize,
    period: CopyRead,
    lookup: FormLookup,
    ladder: Option<serde_json::Value>,
    emitted_token: Option<u32>,
    emitted_source: Option<usize>,
    job_selected: bool,
}

#[derive(Serialize)]
struct KeyIdentity {
    form: u32,
    history: [u32; 8],
    tail: u32,
    empty: bool,
}

#[derive(Serialize)]
struct KeyRecovery {
    status: &'static str,
    origin: FormLookup,
    identity: Option<KeyIdentity>,
    index: Option<usize>,
    reread: Option<FormLookup>,
    consumed_token: Option<u32>,
    #[serde(skip)]
    handle: Option<(HeldKey, Named)>,
}

#[derive(Serialize)]
pub struct RoleHandoff {
    mode: RoleHandoffMode,
    status: &'static str,
    terminal: Option<&'static str>,
    home_entry: Option<EntryAttempt>,
    home_reads: Vec<CopyRead>,
    home_period: Option<CopyRead>,
    release: Option<Release>,
    key_recovery: Option<KeyRecovery>,
    job_entry: Option<EntryAttempt>,
    job_reads: Vec<CopyRead>,
    job_period: Option<CopyRead>,
    #[serde(skip)]
    job: Option<usize>,
    #[serde(skip)]
    home: Option<usize>,
}

impl RoleHandoff {
    pub(super) fn new(mode: RoleHandoffMode, job: Option<usize>, home: Option<usize>) -> Self {
        Self {
            mode,
            status: if mode == RoleHandoffMode::RoleEligible {
                "disabled"
            } else {
                "awaiting_initial_opener"
            },
            terminal: None,
            home_entry: None,
            home_reads: Vec::new(),
            home_period: None,
            release: None,
            key_recovery: None,
            job_entry: None,
            job_reads: Vec::new(),
            job_period: None,
            job,
            home,
        }
    }

    pub(super) fn capture_key(
        &mut self,
        asked: &Asked,
        decision: CursorDecision,
        forms: &[u32],
        history: &History,
        at: &Place,
        empty: bool,
    ) {
        let Some(form) = self.mode.key_form() else {
            return;
        };
        let eligible = [form];
        let mut lookup = FormLookup::new(
            decision,
            FormState::Neutral,
            forms,
            &eligible,
            history,
            at,
            empty,
            false,
        );
        let mut missed = false;
        let winner = asked.answer_with_lookup(
            &eligible,
            history,
            at,
            empty,
            &mut missed,
            Some(&mut lookup),
            None,
            None,
            None,
            None,
        );
        lookup.finish_forms(missed);
        let token = if form == JOB_FORM {
            JOB_OPENER[0]
        } else {
            HOME_OPENER[0]
        };
        let handle = winner.and_then(|(named, _, hit)| {
            (hit.own && named.by == Entry::Token(token) && named.source.is_none()).then_some((
                HeldKey {
                    form,
                    history: hit.history,
                    tail: hit.tail,
                    empty: hit.empty,
                },
                named,
            ))
        });
        self.key_recovery = Some(KeyRecovery {
            status: if handle.is_some() {
                "captured"
            } else {
                "original_row_unavailable"
            },
            origin: lookup,
            identity: handle.map(|(key, _)| KeyIdentity {
                form: key.form,
                history: words(key.history),
                tail: key.tail,
                empty: key.empty,
            }),
            index: None,
            reread: None,
            consumed_token: None,
            handle,
        });
    }

    pub(super) fn recover_key(
        &mut self,
        asked: &Asked,
        decision: CursorDecision,
        forms: &[u32],
        history: &History,
        at: &Place,
        empty: bool,
    ) -> Option<(Named, usize, Hit)> {
        let trace = self.key_recovery.as_mut()?;
        trace.index = Some(decision.index);
        let (key, original) = trace.handle?;
        if key.form != JOB_FORM {
            trace.status = "pending_role_mismatch";
            return None;
        }
        let eligible = [JOB_FORM];
        let mut lookup = FormLookup::new(
            decision,
            FormState::Neutral,
            forms,
            &eligible,
            history,
            at,
            empty,
            false,
        );
        lookup.set_query_key(key.history);
        let mut missed = false;
        let read = asked
            .answer_with_lookup(
                &eligible,
                history,
                at,
                empty,
                &mut missed,
                Some(&mut lookup),
                None,
                None,
                Some(LookupKey::Exact(key)),
                None,
            )
            .filter(|(named, _, hit)| {
                *named == original
                    && hit.own
                    && hit.history == key.history
                    && hit.tail == key.tail
                    && hit.empty == key.empty
            });
        lookup.finish_forms(missed);
        trace.reread = Some(lookup);
        trace.status = if read.is_some() {
            "reread"
        } else {
            "stored_row_mismatch"
        };
        read
    }

    pub(super) fn begin_release(&self, index: usize) -> bool {
        self.status == "home_period_emitted"
            && self.release.is_none()
            && self
                .home_period
                .is_some_and(|period| period.index + 1 == index)
    }

    pub(super) fn observe_release(
        &mut self,
        index: usize,
        lookup: FormLookup,
        ladder: Option<serde_json::Value>,
        emitted: Option<Named>,
        job_selected: bool,
    ) {
        let Some(period) = self.home_period else {
            return;
        };
        self.release = Some(Release {
            index,
            period,
            lookup,
            ladder,
            emitted_token: emitted.map(|named| named.token),
            emitted_source: emitted.and_then(|named| named.source),
            job_selected,
        });
        if let Some(recovery) = self
            .key_recovery
            .as_mut()
            .filter(|trace| trace.status == "reread")
        {
            recovery.status = if job_selected {
                "consumed"
            } else {
                "emission_mismatch"
            };
            recovery.consumed_token = emitted.filter(|_| job_selected).map(|named| named.token);
        }
        self.status = if job_selected {
            "awaiting_second_opener"
        } else {
            "job_opening_miss"
        };
    }

    fn entry(
        &self,
        job: bool,
        decision: CursorDecision,
        prompt: &[u32],
        bos: u32,
        eos: u32,
    ) -> EntryAttempt {
        let expected_source = if job { self.job } else { self.home };
        let expected_token = expected_source.and_then(|source| prompt.get(source).copied());
        let wrong = !job && self.mode == RoleHandoffMode::HandoffWrong;
        let candidate_source = if wrong {
            expected_token.and_then(|token| {
                self.job
                    .filter(|&source| prompt.get(source) == Some(&token))
                    .or_else(|| {
                        prompt.iter().enumerate().find_map(|(source, &word)| {
                            (Some(source) != expected_source && word == token).then_some(source)
                        })
                    })
            })
        } else {
            expected_source
        };
        let candidate_token = candidate_source.and_then(|source| prompt.get(source).copied());
        let span = expected_source
            .zip(candidate_source)
            .and_then(|(trusted, proposed)| {
                let body = prompt.strip_suffix(&ASSISTANT_MARKER)?;
                let fenced = body.iter().rposition(|&token| token == eos)?;
                let turn_end = if job {
                    let before = body.get(..trusted)?;
                    let user = before
                        .windows(USER_MARKER.len())
                        .rposition(|w| w == USER_MARKER)?;
                    let assistant = before
                        .windows(ASSISTANT_MARKER.len())
                        .rposition(|w| w == ASSISTANT_MARKER);
                    let relation = trusted.checked_sub(2)?;
                    if trusted >= fenced
                        || assistant.is_some_and(|at| at > user)
                        || relation < user + USER_MARKER.len()
                        || body.get(relation..trusted) != Some(&JOB_OPENER[1..])
                    {
                        return None;
                    }
                    trusted
                        + body
                            .get(trusted..fenced)?
                            .windows(ASSISTANT_MARKER.len())
                            .position(|w| w == ASSISTANT_MARKER)?
                } else {
                    if !valid_home_entry(prompt, eos, self.job?, trusted) {
                        return None;
                    }
                    body.len()
                };
                Span::authenticated(prompt, trusted, proposed, turn_end, bos, eos)
            });
        EntryAttempt {
            index: decision.index,
            expected_source,
            candidate_source,
            expected_token,
            candidate_token,
            same_token: expected_token.is_some() && expected_token == candidate_token,
            status: if span.is_some() {
                "authenticated"
            } else if candidate_source.is_none() && wrong {
                "rival_unavailable"
            } else if candidate_source.is_some() && candidate_source != expected_source {
                "wrong_address"
            } else {
                "source_unverified"
            },
            span,
        }
    }

    pub(super) fn next(
        &mut self,
        decision: CursorDecision,
        at: &Place,
        bos: u32,
        eos: u32,
    ) -> Option<Named> {
        let (prompt, reply) = at.tokens.split_at(at.start);
        let job = match self.status {
            "awaiting_initial_opener" => {
                if reply.len() < HOME_OPENER.len() {
                    return None;
                }
                if reply != HOME_OPENER {
                    self.status = "initial_home_opener_absent";
                    return None;
                }
                let entry = self.entry(false, decision, prompt, bos, eos);
                self.status = if entry.span.is_some() {
                    "home_copy"
                } else {
                    entry.status
                };
                self.home_entry = Some(entry);
                false
            }
            "awaiting_second_opener" => {
                let prefix = reply.get(self.release.as_ref()?.index..)?;
                if !JOB_OPENER.starts_with(prefix) {
                    self.status = "second_opener_mismatch";
                    return None;
                }
                if prefix.len() < JOB_OPENER.len() {
                    return None;
                }
                let entry = self.entry(true, decision, prompt, bos, eos);
                self.status = if entry.span.is_some() {
                    "job_copy"
                } else {
                    "job_source_unverified"
                };
                self.job_entry = Some(entry);
                true
            }
            "home_copy" => false,
            "job_copy" => true,
            _ => return None,
        };
        let (entry, reads) = if job {
            (self.job_entry.as_ref()?, &self.job_reads)
        } else {
            (self.home_entry.as_ref()?, &self.home_reads)
        };
        let span = entry.span?;
        let source = span.start + reads.len();
        let cursor = source.checked_sub(1)?;
        let matched = source <= span.period
            && reads.last().is_none_or(|prior| {
                prior.index + 1 == decision.index
                    && decision.incoming_cursor == Some(cursor)
                    && at.cursor == Some(cursor)
            });
        let read = matched
            .then(|| {
                Entry::Next.name(&Place {
                    cursor: Some(cursor),
                    ..*at
                })
            })
            .flatten()
            .filter(|read| read.source == Some(source) && prompt.get(source) == Some(&read.token));
        if read.is_none() {
            self.status = if job {
                "job_cursor_mismatch"
            } else {
                "home_cursor_mismatch"
            };
        }
        read
    }

    pub(super) fn emitted(&mut self, decision: CursorDecision, named: Named) -> &'static str {
        let job = self.status == "job_copy";
        let read = named.source.and_then(|source| {
            Some(CopyRead {
                index: decision.index,
                source,
                token: named.token,
                cursor: source.checked_sub(1)?,
                incoming_cursor: decision.incoming_cursor,
                lookup_cursor: decision.lookup_cursor,
            })
        });
        if let Some(read) = read {
            if job {
                self.job_reads.push(read);
                if read.token == PERIOD {
                    self.job_period = Some(read);
                    self.status = "job_period_emitted";
                }
            } else {
                self.home_reads.push(read);
                if read.token == PERIOD {
                    self.home_period = Some(read);
                    self.status = "home_period_emitted";
                }
            }
        }
        if job {
            "role_job_copy"
        } else {
            "role_home_copy"
        }
    }

    pub(super) fn finish(&mut self, terminal: &'static str) {
        self.terminal = Some(terminal);
    }
}
