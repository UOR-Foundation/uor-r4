use super::home_entry::{HomeEntryEvent, HomeEntryPolicy, HomeGate, HomeTrace};
use super::home_release::{HomeFactorial, HomeSpan};
use super::job_carry::{CarryPolicy, JobCarry};
use super::post_home::{PostHomePolicy, PostHomeProbe};
use super::remaining_form::{FormLookup, FormState};
use super::retry::{MissEvent, RetryPolicy, RetryTrace};
use super::{step_words, Asked, History, Hit, Ladder, Named, Place, NO_WORD, STEP_WORDS};

pub const JOB_OPENER: [u32; 3] = [2997, 1541, 435];
pub const PERIOD: u32 = 16;
pub const NEWLINE: u32 = 201;
pub const USER_MARKER: [u32; 3] = [55, 2728, 28];
pub const ASSISTANT_MARKER: [u32; 5] = [35, 560, 652, 714, 28];

#[derive(Clone, Copy)]
pub enum CursorArm {
    Promoted,
    Current,
    Entry(usize),
    Continuation,
    Combined(usize),
    Signal(usize),
    Forced(usize),
    Nothing(usize),
    Home(usize),
}

#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct CursorDecision {
    pub index: usize,
    pub incoming_cursor: Option<usize>,
    pub lookup_cursor: Option<usize>,
    pub release_pending: bool,
    pub release_consumed: bool,
}

pub struct CursorPass {
    pub discarded: bool,
    pub empty_read: bool,
    pub missed: bool,
    pub reply: Vec<u32>,
    pub steps: Vec<CursorStep>,
    pub terminal: &'static str,
    pub exhaustion: Option<CursorDecision>,
    pub release_pending_at_end: bool,
    pub form_lookup: Option<FormLookup>,
    pub retry_policy: RetryPolicy,
    pub unresolved_missed: bool,
    pub miss_events: Vec<MissEvent>,
    pub home_entry: Option<HomeEntryEvent>,
    pub home_gate: Option<HomeGate>,
    pub home_span: Option<HomeSpan>,
    pub home_release_lookup: Option<FormLookup>,
    pub post_home_probe: Option<PostHomeProbe>,
    pub job_carry: Option<JobCarry>,
}

#[derive(serde::Serialize)]
pub struct CursorStep {
    pub raw: [u32; STEP_WORDS],
    pub proposal_raw: [u32; STEP_WORDS],
    pub stock_source: Option<usize>,
    pub stock_token: u32,
    pub active_before: Option<usize>,
    pub active_after: Option<usize>,
    pub attempt_source: Option<usize>,
    pub action: &'static str,
    pub decision: CursorDecision,
    pub release_armed: bool,
}

pub(super) struct CursorTrace {
    arm: CursorArm,
    active: Option<usize>,
    current_used: bool,
    release_pending: bool,
    steps: Vec<CursorStep>,
    pub(super) exhaustion: Option<CursorDecision>,
    pub(super) form_lookup: Option<FormLookup>,
    pub(super) retry: RetryTrace,
    pub(super) home: Option<HomeTrace>,
    pub(super) home_span: Option<HomeSpan>,
    pub(super) home_release_lookup: Option<FormLookup>,
    pub(super) post_home_policy: Option<PostHomePolicy>,
    pub(super) post_home_probe: Option<PostHomeProbe>,
    pub(super) carry_policy: Option<CarryPolicy>,
    pub(super) job_carry: Option<JobCarry>,
}

impl Asked {
    pub fn persistent_cursor_diagnostic(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
        forms: &[u32],
        arm: CursorArm,
    ) -> Vec<CursorPass> {
        self.retry_diagnostic(ladder, prompt, limit, forms, arm, RetryPolicy::Blanket)
    }

    pub fn retry_diagnostic(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
        forms: &[u32],
        arm: CursorArm,
        policy: RetryPolicy,
    ) -> Vec<CursorPass> {
        self.run_cursor_diagnostic(
            ladder, prompt, limit, forms, arm, policy, None, None, None, None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn home_entry_diagnostic(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
        forms: &[u32],
        arm: CursorArm,
        policy: HomeEntryPolicy,
        source: Option<usize>,
    ) -> Vec<CursorPass> {
        self.run_cursor_diagnostic(
            ladder,
            prompt,
            limit,
            forms,
            arm,
            RetryPolicy::Selective,
            source.map(|source| (policy, source)),
            None,
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn home_factorial_diagnostic(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
        forms: &[u32],
        arm: CursorArm,
        policy: HomeFactorial,
        source: Option<usize>,
    ) -> Vec<CursorPass> {
        self.run_cursor_diagnostic(
            ladder,
            prompt,
            limit,
            forms,
            arm,
            RetryPolicy::Selective,
            source.map(|source| (HomeEntryPolicy::Rebase, source)),
            Some(policy),
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn post_home_diagnostic(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
        forms: &[u32],
        arm: CursorArm,
        policy: PostHomePolicy,
        source: Option<usize>,
    ) -> Vec<CursorPass> {
        self.run_cursor_diagnostic(
            ladder,
            prompt,
            limit,
            forms,
            arm,
            RetryPolicy::Selective,
            source.map(|source| (HomeEntryPolicy::Rebase, source)),
            Some(HomeFactorial::Both),
            Some(policy),
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn job_carry_diagnostic(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
        forms: &[u32],
        arm: CursorArm,
        policy: CarryPolicy,
        source: Option<usize>,
    ) -> Vec<CursorPass> {
        self.run_cursor_diagnostic(
            ladder,
            prompt,
            limit,
            forms,
            arm,
            RetryPolicy::Selective,
            source.map(|source| (HomeEntryPolicy::Rebase, source)),
            Some(HomeFactorial::Both),
            Some(policy.release()),
            Some(policy),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn run_cursor_diagnostic(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
        forms: &[u32],
        arm: CursorArm,
        policy: RetryPolicy,
        home: Option<(HomeEntryPolicy, usize)>,
        factorial: Option<HomeFactorial>,
        post_home: Option<PostHomePolicy>,
        carry_policy: Option<CarryPolicy>,
    ) -> Vec<CursorPass> {
        let mut passes = Vec::with_capacity(2);
        for empty_read in [false, true] {
            let mut trace = CursorTrace::new(arm);
            trace.post_home_policy = post_home;
            trace.carry_policy = carry_policy;
            trace.home = home.map(|(policy, source)| HomeTrace::new(policy, source));
            trace.home_span = factorial.zip(home).and_then(|(policy, (_, source))| {
                prompt
                    .strip_suffix(&ASSISTANT_MARKER)
                    .map(|turn| HomeSpan::new(policy, source, turn.len()))
            });

            let (reply, _, missed) = self.generate(
                ladder,
                forms,
                prompt,
                limit,
                empty_read,
                None,
                Some(&mut trace),
            );
            let retry = match policy {
                RetryPolicy::Blanket => missed,
                RetryPolicy::Selective => trace.retry.unresolved,
            };
            let discarded = !empty_read && retry;
            let terminal = if reply.last() == Some(&self.eos) {
                "eos"
            } else if reply.len() == limit {
                "cap"
            } else {
                "exhausted"
            };
            if let Some(carry) = trace.job_carry.as_mut() {
                carry.finish_pass(terminal, reply.len());
            }
            if let Some(span) = trace.home_span.as_mut() {
                span.finish(terminal);
            }
            let (home_gate, home_entry) = if let Some(trace) = trace.home {
                let (gate, event) = trace.finish();
                (Some(gate), event)
            } else {
                (None, None)
            };
            passes.push(CursorPass {
                discarded,
                empty_read,
                missed,
                reply,
                steps: trace.steps,
                terminal,
                exhaustion: trace.exhaustion,
                release_pending_at_end: trace.release_pending,
                form_lookup: trace.form_lookup,
                retry_policy: policy,
                unresolved_missed: trace.retry.unresolved,
                miss_events: trace.retry.events,
                home_entry,
                home_gate,
                home_span: trace.home_span,
                home_release_lookup: trace.home_release_lookup,
                post_home_probe: trace.post_home_probe,
                job_carry: trace.job_carry,
            });
            if !discarded {
                break;
            }
        }
        passes
    }
}

impl CursorTrace {
    fn new(arm: CursorArm) -> Self {
        Self {
            arm,
            active: None,
            current_used: false,
            release_pending: false,
            steps: Vec::new(),
            exhaustion: None,
            form_lookup: None,
            retry: RetryTrace::default(),
            home: None,
            home_span: None,
            home_release_lookup: None,
            post_home_policy: None,
            post_home_probe: None,
            carry_policy: None,
            job_carry: None,
        }
    }

    pub(super) fn first_step(&self) -> Option<&CursorStep> {
        self.steps.first()
    }

    pub(super) fn begin_decision(
        &mut self,
        index: usize,
        incoming_cursor: Option<usize>,
    ) -> CursorDecision {
        let release_pending = std::mem::take(&mut self.release_pending);
        let release_consumed = release_pending
            && matches!(
                self.arm,
                CursorArm::Signal(_)
                    | CursorArm::Forced(_)
                    | CursorArm::Nothing(_)
                    | CursorArm::Home(_)
            );
        let lookup_cursor = if release_pending && matches!(self.arm, CursorArm::Signal(_)) {
            None
        } else {
            incoming_cursor
        };
        CursorDecision {
            index,
            incoming_cursor,
            lookup_cursor,
            release_pending,
            release_consumed,
        }
    }

    pub(super) fn form_state(&self, decision: CursorDecision) -> Option<FormState> {
        if !decision.release_pending {
            return None;
        }
        match self.arm {
            CursorArm::Combined(_) => Some(FormState::Baseline),
            CursorArm::Nothing(_) => Some(FormState::Nothing),
            CursorArm::Home(_) => Some(FormState::Home),
            _ => None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn step(
        &mut self,
        named: &mut Named,
        tokens: &[u32],
        start: usize,
        bos: u32,
        eos: u32,
        forms: &[u32],
        held: Option<(Named, usize, Hit)>,
        empty: bool,
        history: &History,
        at: &Place,
        decision: CursorDecision,
    ) {
        let proposal = *named;
        let active_before = self.active;
        let (action, attempt_source) = if decision.release_consumed
            && matches!(self.arm, CursorArm::Forced(_))
            && proposal.token != eos
        {
            named.token = eos;
            named.source = None;
            ("forced_eos", None)
        } else {
            self.select(named, tokens, start, at.cursor, bos, eos)
        };
        if let Some(home) = self.home.as_mut() {
            home.step(
                decision,
                self.release_pending,
                held.is_some(),
                proposal,
                named,
                at,
                eos,
            );
        }
        if let Some(span) = self.home_span.as_mut() {
            let rebased_here = self
                .home
                .as_ref()
                .is_some_and(|home| home.rebased_here(decision.index));
            span.step(decision, rebased_here, named, at, eos);
        }
        let mut words = Vec::with_capacity(STEP_WORDS);
        step_words(&mut words, forms, held, empty, history, at, proposal);
        let mut proposal_raw = [NO_WORD; STEP_WORDS];
        if words.len() == STEP_WORDS {
            proposal_raw.copy_from_slice(&words);
        }
        let mut raw = proposal_raw;
        raw[21] = named.source.map_or(NO_WORD, |source| source as u32);
        raw[22] = named.token;
        self.steps.push(CursorStep {
            raw,
            proposal_raw,
            stock_source: proposal.source,
            stock_token: proposal.token,
            active_before,
            active_after: self.active,
            attempt_source,
            action,
            decision,
            release_armed: self.release_pending,
        });
        let expected_copy = match (action, active_before, self.arm) {
            (
                "entry_latch",
                None,
                CursorArm::Combined(entry) | CursorArm::Nothing(entry) | CursorArm::Home(entry),
            ) => Some(entry),
            (
                "continue",
                Some(active),
                CursorArm::Combined(_) | CursorArm::Nothing(_) | CursorArm::Home(_),
            ) => active.checked_add(1),
            _ => None,
        };
        self.retry
            .finish_step(self.steps.last(), expected_copy, at, eos);
    }

    fn select(
        &mut self,
        named: &mut Named,
        tokens: &[u32],
        start: usize,
        entering: Option<usize>,
        bos: u32,
        eos: u32,
    ) -> (&'static str, Option<usize>) {
        let (entry, continuation) = match self.arm {
            CursorArm::Promoted => return ("disabled", None),
            CursorArm::Current => return self.current(named, entering, &tokens[..start]),
            CursorArm::Entry(source) => (Some(source), false),
            CursorArm::Continuation => (None, true),
            CursorArm::Combined(source)
            | CursorArm::Signal(source)
            | CursorArm::Forced(source)
            | CursorArm::Nothing(source)
            | CursorArm::Home(source) => (Some(source), true),
        };
        if named.token == eos {
            self.active = None;
            return ("native_eos", None);
        }
        let (prompt, reply) = tokens.split_at(start);
        let (source, action) = if let Some(active) = self.active.take() {
            (active.checked_add(1), "continue")
        } else {
            if reply.len() < JOB_OPENER.len() {
                return ("before_slot", None);
            }
            if reply.len() > JOB_OPENER.len() {
                return ("released", None);
            }
            if reply != JOB_OPENER {
                return ("opener_mismatch", None);
            }
            match entry {
                Some(source) if continuation => (Some(source), "entry_latch"),
                Some(source) => (Some(source), "entry"),
                None => (named.source, "latch"),
            }
        };
        let Some(source) = source else {
            return ("source_missing", None);
        };
        let Some(&token) = prompt.get(source) else {
            return ("source_outside_prompt", Some(source));
        };
        if [bos, eos, NEWLINE].contains(&token)
            || in_marker(prompt, source, &USER_MARKER)
            || in_marker(prompt, source, &ASSISTANT_MARKER)
        {
            return ("source_boundary", Some(source));
        }
        named.source = Some(source);
        named.token = token;
        if continuation && token != PERIOD {
            self.active = Some(source);
        }
        if token == PERIOD
            && matches!(
                self.arm,
                CursorArm::Combined(_)
                    | CursorArm::Signal(_)
                    | CursorArm::Forced(_)
                    | CursorArm::Nothing(_)
                    | CursorArm::Home(_)
            )
        {
            self.release_pending = true;
        }
        (action, Some(source))
    }

    fn current(
        &mut self,
        named: &mut Named,
        entering: Option<usize>,
        prompt: &[u32],
    ) -> (&'static str, Option<usize>) {
        if self.current_used {
            return ("current_used", None);
        }
        let Some(source) = named.source else {
            return ("current_untriggered", None);
        };
        if entering != Some(source) || source >= prompt.len() {
            return ("current_untriggered", None);
        }
        self.current_used = true;
        let next = source + 1;
        let Some(&token) = prompt.get(next) else {
            return ("source_outside_prompt", Some(next));
        };
        named.source = Some(next);
        named.token = token;
        ("current_advance", Some(next))
    }
}

fn in_marker(prompt: &[u32], source: usize, marker: &[u32]) -> bool {
    (source.saturating_sub(marker.len() - 1)..=source)
        .any(|start| prompt.get(start..start + marker.len()) == Some(marker))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjunction::remaining_form::HOME_FORM;
    use crate::conjunction::{Entry, HeldKey, HeldRow, AFTER_COPY, AT_START};

    const FORM: u32 = 1223;

    fn put_row(asked: &mut Asked, history: &History, tail: u32, empty: bool, entries: &[Entry]) {
        put_form_row(asked, FORM, history, tail, empty, entries);
    }

    fn put_form_row(
        asked: &mut Asked,
        form: u32,
        history: &History,
        tail: u32,
        empty: bool,
        entries: &[Entry],
    ) {
        let mut row = HeldRow::default();
        for (slot, &entry) in entries.iter().enumerate() {
            row.entry[slot] = entry;
            row.count[slot] = 3;
        }
        asked.rows.insert(
            HeldKey {
                form,
                history: history.address(),
                tail,
                empty,
            },
            row,
        );
    }

    fn release_fixture(retry: bool, entry: usize, after_period: Option<(Entry, Entry)>) -> Asked {
        let mut asked = Asked::new(2, 0, 1);
        let mut history = History::default();
        if retry {
            put_row(
                &mut asked,
                &history,
                AT_START,
                true,
                &[Entry::Token(JOB_OPENER[0])],
            );
            put_row(
                &mut asked,
                &history,
                AT_START,
                false,
                &[Entry::Copy, Entry::Token(JOB_OPENER[0])],
            );
            history.push(JOB_OPENER[0], None);
        }
        for &token in &JOB_OPENER[usize::from(retry)..] {
            put_row(
                &mut asked,
                &history,
                AT_START,
                false,
                &[Entry::Token(token)],
            );
            history.push(token, None);
        }
        put_row(&mut asked, &history, AT_START, false, &[Entry::Token(701)]);
        if entry == 1 {
            history.push(400, Some(1));
            put_row(&mut asked, &history, PERIOD, false, &[Entry::Token(702)]);
        }
        history.push(PERIOD, Some(2));
        if let Some((baseline, signal)) = after_period {
            put_row(&mut asked, &history, 900, false, &[baseline]);
            put_row(&mut asked, &history, AFTER_COPY, false, &[signal]);
        }
        asked
    }

    fn dependency_miss() -> Entry {
        Entry::Pointer {
            back: 0,
            ahead: 2,
            wide: false,
            before: 1085,
        }
    }

    fn direct_anchor(back: u8) -> Entry {
        Entry::Pointer {
            back,
            ahead: 0,
            wide: false,
            before: 0,
        }
    }

    fn trace_json(pass: &CursorPass) -> serde_json::Value {
        serde_json::to_value(&pass.miss_events).expect("miss events serialize")
    }

    #[test]
    fn retry_direct_anchor_resolves_only_its_step_and_preserves_a_mixed_miss() -> crate::Result<()>
    {
        let ladder = Ladder::new(4096, 1, &[])?;
        let prompt = [0, 400, PERIOD, 901, 435, 900];
        for mixed in [false, true] {
            let mut asked = Asked::new(48, 0, 1);
            let mut history = History::default();
            let entries: &[Entry] = if mixed {
                &[Entry::Copy, Entry::Token(JOB_OPENER[0])]
            } else {
                &[Entry::Token(JOB_OPENER[0])]
            };
            put_row(&mut asked, &history, AT_START, false, entries);
            history.push(JOB_OPENER[0], None);
            put_row(
                &mut asked,
                &history,
                AT_START,
                false,
                &[dependency_miss(), direct_anchor(1)],
            );
            let run = |policy| {
                asked.retry_diagnostic(&ladder, &prompt, 2, &[FORM], CursorArm::Combined(1), policy)
            };
            let blanket = run(RetryPolicy::Blanket);
            let selective = run(RetryPolicy::Selective);
            assert_eq!(blanket.len(), 2);
            assert_eq!(selective.len(), if mixed { 2 } else { 1 });
            assert_eq!(blanket[0].reply, [JOB_OPENER[0], 435]);
            assert_eq!(selective[0].reply, blanket[0].reply);
            assert_eq!(
                selective[0].steps[1].proposal_raw,
                blanket[0].steps[1].proposal_raw
            );
            assert_eq!(selective[0].unresolved_missed, mixed);
            let events = trace_json(&selective[0]);
            assert_eq!(events[usize::from(mixed)]["resolution"], "direct_anchor");
            assert_eq!(
                events[usize::from(mixed)]["decision"]["witness"]["source"],
                4
            );
            if mixed {
                assert_eq!(events[0]["dependency"]["kind"], "copy_pair");
                assert_eq!(events[0]["resolution"], "unresolved");
                assert!(selective[0].discarded);
            } else {
                assert!(!selective[0].discarded);
            }
            println!(
                "{}",
                serde_json::json!({"fixture": if mixed {"mixed"} else {"direct_anchor"}, "miss_events":events, "discarded":selective[0].discarded})
            );
        }
        Ok(())
    }

    #[test]
    fn retry_same_token_at_wrong_address_stays_unresolved() -> crate::Result<()> {
        let ladder = Ladder::new(4096, 1, &[])?;
        let prompt = [0, 400, PERIOD, 400, 900];
        for wrong_address in [false, true] {
            let mut asked = release_fixture(false, 1, None);
            asked.context = 48;
            let mut history = History::default();
            for token in JOB_OPENER {
                history.push(token, None);
            }
            let back = if wrong_address { 1 } else { 3 };
            put_row(
                &mut asked,
                &history,
                AT_START,
                false,
                &[dependency_miss(), direct_anchor(back)],
            );
            let passes = asked.retry_diagnostic(
                &ladder,
                &prompt,
                5,
                &[FORM],
                CursorArm::Combined(1),
                RetryPolicy::Selective,
            );
            let first = &passes[0];
            assert_eq!(first.steps[3].action, "entry_latch");
            assert_eq!(first.steps[3].stock_token, 400);
            assert_eq!(
                first.steps[3].stock_source,
                Some(if wrong_address { 3 } else { 1 })
            );
            assert_eq!(first.steps[3].raw[21..23], [1, 400]);
            assert_eq!(first.unresolved_missed, wrong_address);
            assert_eq!(first.discarded, wrong_address);
            assert_eq!(passes.len(), if wrong_address { 2 } else { 1 });
            let events = trace_json(first);
            assert_eq!(
                events[0]["resolution"],
                if wrong_address {
                    "unresolved"
                } else {
                    "combined_copy"
                }
            );
            println!(
                "{}",
                serde_json::json!({"fixture": if wrong_address {"coincident_wrong_address"} else {"combined_copy"}, "miss_events":events, "discarded":first.discarded})
            );
        }
        Ok(())
    }

    #[test]
    fn retry_preserves_a_retained_native_exact_reply_without_misses() -> crate::Result<()> {
        let ladder = Ladder::new(4096, 1, &[])?;
        let prompt = [0, 400, PERIOD, 900];
        let asked = release_fixture(false, 1, Some((Entry::Token(1), Entry::Token(1))));
        let run = |policy| {
            asked.retry_diagnostic(
                &ladder,
                &prompt,
                48,
                &[FORM],
                CursorArm::Combined(1),
                policy,
            )
        };
        let blanket = run(RetryPolicy::Blanket);
        let selective = run(RetryPolicy::Selective);
        assert_eq!((blanket.len(), selective.len()), (1, 1));
        assert_eq!(selective[0].reply, [2997, 1541, 435, 400, PERIOD, 1]);
        assert_eq!(selective[0].reply, blanket[0].reply);
        assert!(!selective[0].missed && !selective[0].unresolved_missed);
        assert!(selective[0].miss_events.is_empty());
        assert_eq!(selective[0].terminal, "eos");
        for (current, original) in selective[0].steps.iter().zip(&blanket[0].steps) {
            assert_eq!(current.raw, original.raw);
            assert_eq!(current.proposal_raw, original.proposal_raw);
        }
        Ok(())
    }

    fn home_entry_fixture(
        retry: bool,
        opener: [u32; 3],
        entry: Entry,
        old_value: u32,
        new_value: u32,
    ) -> (Asked, [u32; 12]) {
        let mut asked = release_fixture(retry, 1, None);
        asked.context = 48;
        let prompt = [
            0, 400, PERIOD, opener[0], opener[1], opener[2], old_value, 777, 779, new_value, 912,
            913,
        ];
        let mut history = after_copied_period();
        for source in 3..6 {
            put_row(&mut asked, &history, prompt[source], false, &[Entry::Next]);
            history.push(prompt[source], Some(source));
        }
        put_row(&mut asked, &history, old_value, false, &[entry]);
        for (source, value, next, tail) in [(6, old_value, 777, 779), (9, new_value, 912, 913)] {
            let mut after = history.clone();
            after.push(value, Some(source));
            put_row(&mut asked, &after, next, false, &[Entry::Next]);
            after.push(next, Some(source + 1));
            put_row(&mut asked, &after, tail, false, &[Entry::Token(1)]);
        }
        (asked, prompt)
    }

    #[test]
    fn home_entry_rebases_only_the_winning_next_and_carries_actual_address() -> crate::Result<()> {
        use super::super::home_entry::HOME_OPENER;
        let ladder = Ladder::new(4096, 1, &[])?;
        for (old_value, new_value) in [(900, 911), (900, 900)] {
            let (asked, prompt) =
                home_entry_fixture(false, HOME_OPENER, Entry::Next, old_value, new_value);
            let run = |policy| {
                asked.home_entry_diagnostic(
                    &ladder,
                    &prompt,
                    48,
                    &[FORM],
                    CursorArm::Combined(1),
                    policy,
                    Some(9),
                )
            };
            let (baseline, rebase) = (
                run(HomeEntryPolicy::Inherited),
                run(HomeEntryPolicy::Rebase),
            );
            let (baseline, rebase) = (&baseline[0], &rebase[0]);
            let at = 8;
            for i in 0..at {
                assert_eq!(baseline.steps[i].raw, rebase.steps[i].raw);
                assert_eq!(baseline.steps[i].proposal_raw, rebase.steps[i].proposal_raw);
            }
            let (before, after) = (&baseline.steps[at], &rebase.steps[at]);
            assert_eq!(before.proposal_raw, after.proposal_raw);
            assert_eq!(before.raw[..21], after.raw[..21]);
            assert_eq!(before.raw[16..23], [3, 0, 0, 0, 0, 6, old_value]);
            assert_eq!(after.raw[21..23], [9, new_value]);
            assert_eq!(after.action, "released");
            assert_eq!(rebase.steps[at + 1].decision.incoming_cursor, Some(9));
            assert_eq!(rebase.steps[at + 1].proposal_raw[21..23], [10, 912]);
            assert_eq!(rebase.steps[at + 1].raw, rebase.steps[at + 1].proposal_raw);
            assert_eq!(rebase.steps[at + 2].raw[22], 1);
            assert_eq!(rebase.terminal, "eos");
            let event = serde_json::to_value(&rebase.home_entry).expect("entry event");
            assert_eq!(event["index"], at);
            assert_eq!(event["job_period_index"], 4);
            assert_eq!(event["rebased"], true);
            println!(
                "{}",
                serde_json::json!({"fixture": if old_value == new_value {"same_id_new_source"} else {"native_next_rebase"}, "entry":event, "successor":rebase.steps[at + 1].raw, "reply":rebase.reply})
            );
        }
        Ok(())
    }

    #[test]
    fn home_entry_rejects_wrong_opening_and_non_next_and_caps_at_ready() -> crate::Result<()> {
        use super::super::home_entry::HOME_OPENER;
        let ladder = Ladder::new(4096, 1, &[])?;
        let (wrong, prompt) = home_entry_fixture(
            false,
            [777, HOME_OPENER[1], HOME_OPENER[2]],
            Entry::Next,
            900,
            911,
        );
        let run = |asked: &Asked, prompt: &[u32], limit, arm| {
            asked.home_entry_diagnostic(
                &ladder,
                prompt,
                limit,
                &[FORM],
                arm,
                HomeEntryPolicy::Rebase,
                Some(9),
            )
        };
        let wrong = run(&wrong, &prompt, 48, CursorArm::Combined(1));
        assert!(wrong[0].home_entry.is_none());
        assert_eq!(
            serde_json::to_value(&wrong[0].home_gate).expect("gate")["phase"],
            "closed"
        );
        assert_eq!(wrong[0].steps[8].raw[21..23], [6, 900]);

        let (non_next, prompt) = home_entry_fixture(false, HOME_OPENER, direct_anchor(5), 900, 911);
        let blocked = run(&non_next, &prompt, 48, CursorArm::Combined(1));
        let event = serde_json::to_value(&blocked[0].home_entry).expect("entry event");
        assert_eq!(event["action"], "non_next");
        assert_eq!(event["rebased"], false);
        assert_eq!(blocked[0].steps[8].raw[21..23], [6, 900]);

        let cap = run(&non_next, &prompt, 8, CursorArm::Combined(1));
        assert_eq!(cap[0].terminal, "cap");
        assert!(cap[0].home_entry.is_none());
        assert_eq!(
            serde_json::to_value(&cap[0].home_gate).expect("gate")["phase"],
            "ready"
        );

        let no_job = run(&non_next, &prompt, 48, CursorArm::Promoted);
        assert!(no_job[0].home_entry.is_none());
        assert_eq!(
            serde_json::to_value(&no_job[0].home_gate).expect("gate")["phase"],
            "dormant"
        );
        println!(
            "{}",
            serde_json::json!({"fixture":"no_trigger_non_next_and_cap","entry":event,"cap":cap[0].home_gate,"wrong":wrong[0].home_gate,"no_job":no_job[0].home_gate})
        );
        Ok(())
    }

    #[test]
    fn home_entry_retry_restarts_its_guard() -> crate::Result<()> {
        use super::super::home_entry::HOME_OPENER;
        let ladder = Ladder::new(4096, 1, &[])?;
        let (asked, prompt) = home_entry_fixture(true, HOME_OPENER, Entry::Next, 900, 911);
        let passes = asked.home_entry_diagnostic(
            &ladder,
            &prompt,
            48,
            &[FORM],
            CursorArm::Combined(1),
            HomeEntryPolicy::Rebase,
            Some(9),
        );
        assert_eq!(passes.len(), 2);
        assert!(passes[0].discarded && !passes[0].empty_read);
        assert!(!passes[1].discarded && passes[1].empty_read);
        for pass in &passes {
            let entry = serde_json::to_value(&pass.home_entry).expect("entry event");
            assert_eq!(entry["index"], 8);
            assert_eq!(entry["job_period_index"], 4);
            assert_eq!(entry["rebased"], true);
            assert_eq!(pass.steps[0].decision.incoming_cursor, None);
            assert_eq!(pass.steps[8].raw[21..23], [9, 911]);
            assert_eq!(pass.steps[9].raw[21..23], [10, 912]);
            println!(
                "{}",
                serde_json::json!({"fixture":"retry_guard_reset", "empty_read":pass.empty_read, "discarded":pass.discarded, "entry":entry})
            );
        }
        Ok(())
    }

    #[test]
    fn home_entry_validation_uses_current_user_and_accepts_a_standalone_separator() {
        use super::super::home_entry::valid_home_entry;
        let mut prompt = [0, 400, PERIOD, 2097, 315, 900, 1, 201].to_vec();
        prompt.extend(USER_MARKER);
        prompt.extend([2097, 315, 223, 911, PERIOD, 900]);
        prompt.extend(ASSISTANT_MARKER);
        assert!(valid_home_entry(&prompt, 1, 1, 13));
        assert!(!valid_home_entry(&prompt, 1, 1, 5));
        assert!(!valid_home_entry(&prompt, 1, 1, 14));
        assert!(!valid_home_entry(&prompt, 1, 1, prompt.len() - 5));
    }

    fn factorial_fixture(hit: bool, early_eos: bool) -> (Asked, Vec<u32>) {
        use super::super::home_entry::HOME_OPENER;
        let (mut asked, original) = home_entry_fixture(false, HOME_OPENER, Entry::Next, 900, 911);
        let mut prompt = original.to_vec();
        prompt[10] = PERIOD;
        let mut history = after_copied_period();
        for (source, token) in HOME_OPENER.into_iter().enumerate() {
            history.push(token, Some(source + 3));
        }
        history.push(911, Some(9));
        if early_eos {
            put_row(&mut asked, &history, PERIOD, false, &[Entry::Token(1)]);
        }
        let slots = [Entry::Token(999), Entry::Token(1)];
        for (source, tail) in [(None, AT_START), (Some(10), 913)] {
            let mut matched = history.clone();
            matched.push(PERIOD, source);
            put_row(
                &mut asked,
                &matched,
                tail,
                false,
                &slots[..if hit { 2 } else { 1 }],
            );
        }
        prompt.extend(ASSISTANT_MARKER);
        (asked, prompt)
    }

    fn factorial_run(
        asked: &Asked,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
        policy: HomeFactorial,
    ) -> CursorPass {
        asked
            .home_factorial_diagnostic(
                ladder,
                prompt,
                limit,
                &[FORM],
                CursorArm::Combined(1),
                policy,
                Some(9),
            )
            .pop()
            .expect("retained pass")
    }

    #[test]
    fn home_factorial_native_release_and_source_less_shadow_are_independent() -> crate::Result<()> {
        let mut ladder = Ladder::new(4096, 1, &[])?;
        ladder.write(&[315, 911], PERIOD);
        let (asked, prompt) = factorial_fixture(true, false);
        for (policy, copies, releases) in [
            (HomeFactorial::Baseline, false, false),
            (HomeFactorial::Copy, true, false),
            (HomeFactorial::Release, false, true),
            (HomeFactorial::Both, true, true),
        ] {
            let pass = factorial_run(&asked, &ladder, &prompt, 11, policy);
            assert_eq!(pass.steps[8].raw[21..23], [9, 911]);
            assert_eq!(pass.steps[9].proposal_raw[0], 2);
            assert_eq!(pass.steps[9].proposal_raw[21..23], [NO_WORD, PERIOD]);
            assert_eq!(
                pass.steps[9].raw[21..23],
                [if copies { 10 } else { NO_WORD }, PERIOD]
            );
            assert_eq!(pass.steps[10].raw[22], if releases { 1 } else { 999 });
            let span = serde_json::to_value(&pass.home_span).expect("span");
            assert_eq!(span["copy_enabled"], copies);
            assert_eq!(span["release_enabled"], releases);
            assert_eq!(span["period_index"], 9);
            assert_eq!(span["period_source"], 10);
            assert_eq!(span["events"][1]["source_matches"], copies);
            assert_eq!(
                span["events"][1]["copy_action"],
                if copies { "native_next" } else { "observed" }
            );
            let lookup = serde_json::to_value(&pass.home_release_lookup).expect("lookup");
            if releases {
                assert_eq!(span["release_index"], 10);
                assert_eq!(lookup["outcome"], "form");
                assert_eq!(lookup["winner"]["token"], 1);
                assert_eq!(pass.steps[10].raw, pass.steps[10].proposal_raw);
                assert_eq!(pass.terminal, "eos");
            } else {
                assert!(span["release_index"].is_null());
                assert!(lookup.is_null());
            }
            println!(
                "{}",
                serde_json::json!({"fixture":"factorial_native", "span":span, "lookup":lookup, "period_raw":pass.steps[9].raw, "release_raw":pass.steps[10].raw, "terminal":pass.terminal})
            );
        }
        Ok(())
    }

    #[test]
    fn home_factorial_mismatch_never_releases_and_no_hit_keeps_fallback() -> crate::Result<()> {
        let mut ladder = Ladder::new(4096, 1, &[])?;
        ladder.write(&[315, 911], 777);
        ladder.write(&[911, 777], PERIOD);
        let (asked, prompt) = factorial_fixture(false, false);
        let release = factorial_run(&asked, &ladder, &prompt, 11, HomeFactorial::Release);
        let span = serde_json::to_value(&release.home_span).expect("span");
        assert_eq!(span["stop"], "mismatch");
        assert!(span["period_index"].is_null());
        assert!(release.home_release_lookup.is_none());
        assert_eq!(release.steps[10].raw[22], PERIOD);

        let both = factorial_run(&asked, &ladder, &prompt, 11, HomeFactorial::Both);
        let span = serde_json::to_value(&both.home_span).expect("span");
        let lookup = serde_json::to_value(&both.home_release_lookup).expect("lookup");
        assert_eq!(span["period_index"], 9);
        assert_eq!(both.steps[9].proposal_raw[22], 777);
        assert_eq!(both.steps[9].raw[21..23], [10, PERIOD]);
        assert_eq!(lookup["outcome"], "ladder");
        assert!(lookup["winner"].is_null());
        assert_eq!(both.steps[10].raw, both.steps[10].proposal_raw);
        assert_eq!(both.steps[10].raw[0], 2);
        assert_eq!(both.steps[10].raw[22], 913);
        println!(
            "{}",
            serde_json::json!({"fixture":"factorial_mismatch_no_hit", "release_span":release.home_span,"both_span":span,"lookup":lookup,"native_ladder":both.steps[10].raw})
        );
        ladder.write(&[911, PERIOD], 1);
        let fallback_eos = factorial_run(&asked, &ladder, &prompt, 11, HomeFactorial::Both);
        assert_eq!(
            fallback_eos.steps[10].raw,
            fallback_eos.steps[10].proposal_raw
        );
        assert_eq!(fallback_eos.steps[10].raw[0], 2);
        assert_eq!(fallback_eos.steps[10].raw[22], 1);
        assert_eq!(fallback_eos.terminal, "eos");
        let lookup = serde_json::to_value(&fallback_eos.home_release_lookup).expect("lookup");
        assert_eq!(lookup["outcome"], "ladder");
        assert!(lookup["winner"].is_null());
        println!(
            "{}",
            serde_json::json!({"fixture":"factorial_native_fallback_eos","lookup":lookup,"native_ladder":fallback_eos.steps[10].raw})
        );
        Ok(())
    }

    #[test]
    fn home_factorial_preserves_early_eos_exhaustion_cap_and_turn_boundaries() -> crate::Result<()>
    {
        let ladder = Ladder::new(4096, 1, &[])?;
        let (early, prompt) = factorial_fixture(true, true);
        let eos = factorial_run(&early, &ladder, &prompt, 48, HomeFactorial::Both);
        let eos_span = serde_json::to_value(&eos.home_span).expect("span");
        assert_eq!(eos.steps[9].raw, eos.steps[9].proposal_raw);
        assert_eq!(eos.terminal, "eos");
        assert_eq!(eos_span["stop"], "native_eos");
        assert!(eos.home_release_lookup.is_none());

        let (asked, prompt) = factorial_fixture(true, false);
        let exhausted = factorial_run(&asked, &ladder, &prompt, 48, HomeFactorial::Both);
        let exhausted_span = serde_json::to_value(&exhausted.home_span).expect("span");
        assert_eq!(exhausted.terminal, "exhausted");
        assert_eq!(exhausted_span["stop"], "exhausted");
        assert!(exhausted.home_release_lookup.is_none());

        let mut trained = Ladder::new(4096, 1, &[])?;
        trained.write(&[315, 911], 777);
        let capped = factorial_run(&asked, &trained, &prompt, 10, HomeFactorial::Both);
        let capped_span = serde_json::to_value(&capped.home_span).expect("span");
        assert_eq!(capped.terminal, "cap");
        assert_eq!(capped_span["period_index"], 9);
        assert_eq!(capped_span["release_pending_at_end"], true);
        assert!(capped.home_release_lookup.is_none());

        let mut boundary_prompt = prompt[..10].to_vec();
        boundary_prompt.extend(ASSISTANT_MARKER);
        let boundary = factorial_run(&asked, &trained, &boundary_prompt, 11, HomeFactorial::Both);
        let boundary_span = serde_json::to_value(&boundary.home_span).expect("span");
        assert_eq!(boundary_span["turn_end"], 10);
        assert_eq!(boundary_span["stop"], "source_boundary");
        assert_eq!(boundary.steps[9].raw, boundary.steps[9].proposal_raw);
        assert!(boundary.home_release_lookup.is_none());
        println!(
            "{}",
            serde_json::json!({"fixture":"factorial_terminal_boundary", "eos":eos_span, "exhausted":exhausted_span,"cap":capped_span,"boundary":boundary_span})
        );
        Ok(())
    }

    fn post_home_fixture(collision: bool) -> (Asked, Vec<u32>, History) {
        use super::super::home_entry::HOME_OPENER;
        use crate::conjunction::Reads;
        let (asked, prompt) = factorial_fixture(false, false);
        let mut asked = asked.with_reads(Reads {
            across: true,
            precise: true,
            ..Reads::default()
        });
        let mut history = after_copied_period();
        for (source, token) in HOME_OPENER.into_iter().enumerate() {
            history.push(token, Some(source + 3));
        }
        history.push(911, Some(9));
        history.push(PERIOD, Some(10));
        if !collision {
            let key = HeldKey {
                form: FORM,
                history: history.address(),
                tail: 913,
                empty: false,
            };
            assert!(asked.rows.remove(&key).is_some());
        }
        (asked, prompt, history)
    }

    #[test]
    fn post_home_policies_use_the_real_mask_and_equal_support_order() -> crate::Result<()> {
        let mut ladder = Ladder::new(4096, 1, &[])?;
        ladder.write(&[315, 911], 777);
        let (mut asked, prompt, mut history) = post_home_fixture(false);
        history.push(JOB_OPENER[0], None);
        put_row(
            &mut asked,
            &history,
            AT_START,
            false,
            &[Entry::Token(JOB_OPENER[1])],
        );
        let original_rows = asked.rows.len();
        let run = |policy| {
            asked.post_home_diagnostic(
                &ladder,
                &prompt,
                12,
                &[FORM, 9],
                CursorArm::Combined(1),
                policy,
                Some(9),
            )
        };
        let baseline = run(PostHomePolicy::Baseline);
        for (policy, expected, winner, mask) in [
            (PostHomePolicy::Baseline, 913, None, "nothing"),
            (PostHomePolicy::EmptyNeutral, 913, None, "neutral"),
            (PostHomePolicy::EosNothing, 1, Some(9), "nothing"),
            (PostHomePolicy::JobNothing, 913, None, "nothing"),
            (PostHomePolicy::EosNeutral, 1, Some(9), "neutral"),
            (
                PostHomePolicy::JobNeutral,
                JOB_OPENER[0],
                Some(FORM),
                "neutral",
            ),
            (
                PostHomePolicy::BothNeutral,
                JOB_OPENER[0],
                Some(FORM),
                "neutral",
            ),
            (PostHomePolicy::BothNeutralReversed, 1, Some(9), "neutral"),
        ] {
            let passes = run(policy);
            let pass = &passes[0];
            for i in 0..10 {
                assert_eq!(pass.steps[i].raw, baseline[0].steps[i].raw);
                assert_eq!(
                    pass.steps[i].proposal_raw,
                    baseline[0].steps[i].proposal_raw
                );
            }
            let probe = serde_json::to_value(&pass.post_home_probe).expect("probe");
            let lookup = serde_json::to_value(&pass.home_release_lookup).expect("lookup");
            assert_eq!(probe["job_anchor"]["same_native_opener"], true);
            assert_eq!(probe["index"], 10);
            assert_eq!(probe["mask"], mask);
            assert_eq!(lookup["state"], mask);
            assert_eq!(lookup["winner"]["form"], serde_json::json!(winner));
            assert_eq!(pass.steps[10].raw[21..23], [NO_WORD, expected]);
            assert_eq!(pass.steps[10].raw, pass.steps[10].proposal_raw);
            if expected == JOB_OPENER[0] {
                assert_eq!(pass.steps[11].raw[22], JOB_OPENER[1]);
                assert_eq!(pass.steps[11].raw, pass.steps[11].proposal_raw);
                assert_eq!(pass.steps[11].active_before, None);
                assert_eq!(pass.steps[11].active_after, None);
            }
            if policy == PostHomePolicy::JobNothing {
                assert!(lookup["rows"]
                    .as_array()
                    .expect("rows")
                    .iter()
                    .any(|row| row["form"] == FORM
                        && row["entries"][0]["status"] == "rejected_non_eos"));
            }
            if policy == PostHomePolicy::BothNeutralReversed {
                assert_eq!(probe["effective_forms"], serde_json::json!([9, FORM]));
            } else {
                assert_eq!(probe["effective_forms"], serde_json::json!([FORM, 9]));
            }
            println!(
                "{}",
                serde_json::json!({"fixture":"post_home_policies", "probe":probe, "lookup":lookup, "raw":pass.steps[10].raw, "successor":pass.steps.get(11).map(|s| s.raw)})
            );
        }
        assert_eq!(asked.rows.len(), original_rows);
        let repeated = run(PostHomePolicy::Baseline);
        assert_eq!(repeated[0].reply, baseline[0].reply);
        Ok(())
    }

    #[test]
    fn post_home_probe_preserves_collisions_absent_forms_and_guard() -> crate::Result<()> {
        let mut ladder = Ladder::new(4096, 1, &[])?;
        ladder.write(&[315, 911], 777);
        let (asked, prompt, _) = post_home_fixture(true);
        let run = |limit, forms: &[u32], policy| {
            asked.post_home_diagnostic(
                &ladder,
                &prompt,
                limit,
                forms,
                CursorArm::Combined(1),
                policy,
                Some(9),
            )
        };
        let collision = run(11, &[FORM, 9], PostHomePolicy::JobNeutral);
        let probe = serde_json::to_value(&collision[0].post_home_probe).expect("probe");
        assert_eq!(probe["placements"][0]["status"], "collision");
        assert_eq!(collision[0].steps[10].raw[22], 999);
        let absent = run(11, &[FORM], PostHomePolicy::EosNeutral);
        let absent_probe = serde_json::to_value(&absent[0].post_home_probe).expect("probe");
        assert_eq!(absent_probe["placements"][0]["status"], "form_absent");
        assert_eq!(absent[0].steps[10].raw[22], 999);
        let capped = run(10, &[FORM, 9], PostHomePolicy::BothNeutral);
        assert_eq!(capped[0].terminal, "cap");
        assert!(capped[0].post_home_probe.is_none());
        assert!(capped[0].home_release_lookup.is_none());

        let (early, early_prompt) = factorial_fixture(true, true);
        let no_gate = early.post_home_diagnostic(
            &ladder,
            &early_prompt,
            48,
            &[FORM, 9],
            CursorArm::Combined(1),
            PostHomePolicy::BothNeutral,
            Some(9),
        );
        assert_eq!(no_gate[0].terminal, "eos");
        assert!(no_gate[0].post_home_probe.is_none());
        assert!(no_gate[0].home_release_lookup.is_none());
        println!(
            "{}",
            serde_json::json!({"fixture":"post_home_collisions_absent_and_guard","collision":probe,"absent":absent_probe,"capped":capped[0].home_span,"early":no_gate[0].home_span})
        );
        Ok(())
    }

    #[test]
    fn post_home_overlay_is_local_to_the_actual_retry_pass_key() -> crate::Result<()> {
        let mut ladder = Ladder::new(4096, 1, &[])?;
        ladder.write(&[315, 911], 777);
        let (mut asked, prompt, _) = post_home_fixture(false);
        let initial = History::default();
        put_row(
            &mut asked,
            &initial,
            AT_START,
            false,
            &[Entry::Copy, Entry::Token(JOB_OPENER[0])],
        );
        put_row(
            &mut asked,
            &initial,
            AT_START,
            true,
            &[Entry::Token(JOB_OPENER[0])],
        );
        let passes = asked.post_home_diagnostic(
            &ladder,
            &prompt,
            11,
            &[FORM, 9],
            CursorArm::Combined(1),
            PostHomePolicy::JobNeutral,
            Some(9),
        );
        assert_eq!(passes.len(), 2);
        assert!(passes[0].discarded && !passes[1].discarded);
        for (empty, pass) in [(false, &passes[0]), (true, &passes[1])] {
            let probe = serde_json::to_value(&pass.post_home_probe).expect("probe");
            let lookup = serde_json::to_value(&pass.home_release_lookup).expect("lookup");
            assert_eq!(probe["placements"][0]["empty"], empty);
            assert_eq!(lookup["winner"]["empty"], empty);
            assert_eq!(probe["placements"][0]["status"], "installed");
            assert_eq!(pass.steps[10].raw[22], JOB_OPENER[0]);
            println!(
                "{}",
                serde_json::json!({"fixture":"post_home_retry_key","probe":probe,"lookup":lookup,"discarded":pass.discarded})
            );
        }
        Ok(())
    }

    fn carry_fixture() -> (Asked, Vec<u32>, History, History) {
        let (asked, prompt, mut global) = post_home_fixture(false);
        let mut local = History::default();
        global.push(JOB_OPENER[0], None);
        local.push(JOB_OPENER[0], None);
        (asked, prompt, global, local)
    }

    fn carry_pass(
        asked: &Asked,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
        policy: CarryPolicy,
    ) -> CursorPass {
        asked
            .job_carry_diagnostic(
                ladder,
                prompt,
                limit,
                &[FORM, 9],
                CursorArm::Combined(1),
                policy,
                Some(9),
            )
            .pop()
            .expect("retained pass")
    }

    #[test]
    fn job_carry_distinguishes_form_history_and_source_and_restores_global() -> crate::Result<()> {
        let mut ladder = Ladder::new(4096, 1, &[])?;
        ladder.write(&[315, 911], 777);
        let (mut asked, prompt, mut global, mut local) = carry_fixture();
        let direct = direct_anchor((prompt.len() - 2) as u8);
        put_form_row(
            &mut asked,
            FORM,
            &global,
            AT_START,
            false,
            &[Entry::Token(2201)],
        );
        for (address, competitor) in [(&global, 2200), (&local, JOB_OPENER[1])] {
            put_form_row(
                &mut asked,
                9,
                address,
                AT_START,
                false,
                &[Entry::Token(competitor)],
            );
            let key = HeldKey {
                form: 9,
                history: address.address(),
                tail: AT_START,
                empty: false,
            };
            asked.rows.get_mut(&key).expect("competitor").count[0] = 10;
        }
        for token in &JOB_OPENER[1..] {
            local.push(*token, None);
            global.push(*token, None);
        }
        put_form_row(&mut asked, FORM, &local, AT_START, false, &[direct]);
        local.push(400, Some(1));
        put_form_row(&mut asked, FORM, &local, PERIOD, false, &[Entry::Next]);
        global.push(400, Some(1));
        global.push(PERIOD, Some(2));
        put_form_row(&mut asked, 9, &global, 617, false, &[Entry::Token(1100)]);

        let control = carry_pass(&asked, &ladder, &prompt, 16, CarryPolicy::JobNeutral);
        for (policy, expected, form, history, forms) in [
            (CarryPolicy::JobNeutral, 2200, 9, "global", &[FORM, 9][..]),
            (CarryPolicy::Form, 2201, FORM, "global", &[FORM][..]),
            (
                CarryPolicy::History,
                JOB_OPENER[1],
                9,
                "local",
                &[FORM, 9][..],
            ),
            (CarryPolicy::Both, JOB_OPENER[1], FORM, "local", &[FORM][..]),
        ] {
            let pass = carry_pass(&asked, &ladder, &prompt, 16, policy);
            for i in 0..=10 {
                assert_eq!(pass.steps[i].raw, control.steps[i].raw);
                assert_eq!(pass.steps[i].proposal_raw, control.steps[i].proposal_raw);
            }
            assert_eq!(pass.steps[11].raw[22], expected);
            assert_eq!(pass.steps[11].raw[2], form);
            let carry = serde_json::to_value(&pass.job_carry).expect("carry");
            assert_eq!(carry["anchor_index"], 10);
            assert_eq!(
                carry["decisions"][0]["lookup"]["forms"],
                serde_json::json!(forms)
            );
            assert_eq!(carry["decisions"][0]["effective_history"], history);
            assert_eq!(
                carry["decisions"][0]["lookup"]["history"],
                carry["decisions"][0][format!("{history}_history_before")]
            );
            if policy == CarryPolicy::Both {
                assert_eq!(pass.steps[13].raw[21..23], [1, 400]);
                assert_eq!(pass.steps[14].raw[14..16], [1, PERIOD]);
                assert_eq!(pass.steps[14].raw[21..23], [2, PERIOD]);
                assert_eq!(pass.steps[14].raw, pass.steps[14].proposal_raw);
                assert_eq!(
                    carry["end"],
                    serde_json::json!({"reason":"period","index":14})
                );
                assert_eq!(
                    carry["restore_lookup"]["forms"],
                    serde_json::json!([FORM, 9])
                );
                assert_eq!(
                    carry["restore_lookup"]["history"],
                    carry["decisions"][3]["global_history_after"]
                );
                assert_eq!(pass.steps[15].raw[22], 1100);
                assert_eq!(pass.steps[15].raw[2], 9);
                assert_eq!(pass.steps[15].raw[14], 2);
            }
            println!(
                "{}",
                serde_json::json!({"fixture":"job_carry_form_history_source_restore","carry":carry,"raw":pass.steps[11].raw})
            );
        }
        Ok(())
    }

    #[test]
    fn job_carry_observes_exhaustion_cap_eos_and_native_fallback() -> crate::Result<()> {
        let mut ladder = Ladder::new(4096, 1, &[])?;
        ladder.write(&[315, 911], 777);
        let (mut asked, prompt, global, _) = carry_fixture();

        let baseline = carry_pass(&asked, &ladder, &prompt, 48, CarryPolicy::Baseline);
        assert!(baseline.job_carry.is_none());
        let exhausted = carry_pass(&asked, &ladder, &prompt, 48, CarryPolicy::Form);
        let ex = serde_json::to_value(&exhausted.job_carry).expect("carry");
        assert_eq!(exhausted.terminal, "exhausted");
        assert_eq!(
            ex["end"],
            serde_json::json!({"reason":"exhausted","index":11})
        );
        assert_eq!(ex["decisions"][0]["lookup"]["outcome"], "exhausted");
        assert!(ex["decisions"][0]["emitted_token"].is_null());
        assert_eq!(
            ex["decisions"][0]["local_history_before"],
            ex["decisions"][0]["local_history_after"]
        );
        assert_eq!(
            ex["decisions"][0]["global_history_before"],
            ex["decisions"][0]["global_history_after"]
        );
        let capped = carry_pass(&asked, &ladder, &prompt, 11, CarryPolicy::Form);
        let cap = serde_json::to_value(&capped.job_carry).expect("carry");
        assert_eq!(cap["end"], serde_json::json!({"reason":"cap","index":11}));
        assert_eq!(cap["decisions"], serde_json::json!([]));

        ladder.write(&[PERIOD, JOB_OPENER[0]], 555);
        let fallback = carry_pass(&asked, &ladder, &prompt, 12, CarryPolicy::Form);
        let fb = serde_json::to_value(&fallback.job_carry).expect("carry");
        assert_eq!(fb["decisions"][0]["lookup"]["outcome"], "ladder");
        assert_eq!(fallback.steps[11].raw[21..23], [NO_WORD, 555]);
        assert_eq!(fallback.steps[11].raw, fallback.steps[11].proposal_raw);

        put_form_row(
            &mut asked,
            FORM,
            &global,
            AT_START,
            false,
            &[Entry::Token(1)],
        );
        let eos = carry_pass(&asked, &ladder, &prompt, 48, CarryPolicy::Form);
        let end = serde_json::to_value(&eos.job_carry).expect("carry");
        assert_eq!(end["end"], serde_json::json!({"reason":"eos","index":11}));
        assert_eq!(eos.steps[11].raw, eos.steps[11].proposal_raw);
        assert_eq!(eos.steps[11].raw[22], 1);
        println!(
            "{}",
            serde_json::json!({"fixture":"job_carry_end_controls","exhaustion":ex,"cap":cap,"eos":end,"fallback":fb})
        );
        Ok(())
    }

    #[test]
    fn job_carry_restarts_sentence_history_in_each_retry_pass() -> crate::Result<()> {
        let mut ladder = Ladder::new(4096, 1, &[])?;
        ladder.write(&[315, 911], 777);
        let (mut asked, prompt, _, _) = carry_fixture();
        let initial = History::default();
        put_row(
            &mut asked,
            &initial,
            AT_START,
            false,
            &[Entry::Copy, Entry::Token(JOB_OPENER[0])],
        );
        put_row(
            &mut asked,
            &initial,
            AT_START,
            true,
            &[Entry::Token(JOB_OPENER[0])],
        );
        let passes = asked.job_carry_diagnostic(
            &ladder,
            &prompt,
            48,
            &[FORM, 9],
            CursorArm::Combined(1),
            CarryPolicy::Both,
            Some(9),
        );
        assert_eq!(passes.len(), 2);
        assert!(passes[0].discarded && !passes[1].discarded);
        let early = serde_json::to_value(&passes[0].job_carry).expect("carry");
        let retry = serde_json::to_value(&passes[1].job_carry).expect("carry");
        for (empty, carry) in [(false, &early), (true, &retry)] {
            assert_eq!(carry["anchor_index"], 10);
            assert_eq!(carry["decisions"][0]["lookup"]["empty_read"], empty);
            assert_eq!(
                carry["anchor_local_history_after"],
                carry["decisions"][0]["local_history_before"]
            );
        }
        assert_eq!(
            early["anchor_local_history_after"],
            retry["anchor_local_history_after"]
        );
        println!(
            "{}",
            serde_json::json!({"fixture":"job_carry_retry_reset","first":early,"retry":retry})
        );
        Ok(())
    }

    fn after_copied_period() -> History {
        let mut history = History::default();
        for token in JOB_OPENER {
            history.push(token, None);
        }
        history.push(400, Some(1));
        history.push(PERIOD, Some(2));
        history
    }

    #[test]
    fn remaining_state_selects_eligible_eos_or_home_at_the_same_keys() -> crate::Result<()> {
        let ladder = Ladder::new(4096, 1, &[])?;
        let prompt = [0, 400, PERIOD, 900];
        let mut asked = release_fixture(false, 1, None);
        let mut history = after_copied_period();
        put_row(
            &mut asked,
            &history,
            900,
            false,
            &[Entry::Next, Entry::Token(1)],
        );
        let key = HeldKey {
            form: FORM,
            history: history.address(),
            tail: 900,
            empty: false,
        };
        let row = asked.rows.get_mut(&key).expect("planted ordinary row");
        row.count[0] = 9;
        put_form_row(
            &mut asked,
            HOME_FORM,
            &history,
            900,
            false,
            &[Entry::Token(901)],
        );
        history.push(901, None);
        put_row(&mut asked, &history, AT_START, false, &[Entry::Token(1)]);
        put_form_row(
            &mut asked,
            HOME_FORM,
            &history,
            AT_START,
            false,
            &[Entry::Token(902)],
        );

        for forms in [&[FORM][..], &[FORM, HOME_FORM][..]] {
            let run = |arm| asked.persistent_cursor_diagnostic(&ladder, &prompt, 48, forms, arm);
            let baseline = run(CursorArm::Combined(1));
            let nothing = run(CursorArm::Nothing(1));
            let home = run(CursorArm::Home(1));
            let (baseline, nothing, home) = (&baseline[0], &nothing[0], &home[0]);
            for arm in [baseline, nothing, home] {
                for i in 0..5 {
                    assert_eq!(arm.steps[i].raw, baseline.steps[i].raw);
                    assert_eq!(arm.steps[i].proposal_raw, baseline.steps[i].proposal_raw);
                }
                assert_eq!(arm.steps[5].raw[14..16], [2, 900]);
                assert_eq!(arm.steps[5].raw[6..14], baseline.steps[5].raw[6..14]);
            }
            assert_eq!(
                (
                    baseline.steps[5].stock_token,
                    baseline.steps[5].stock_source
                ),
                (900, Some(3))
            );
            assert_eq!(nothing.steps[5].raw, nothing.steps[5].proposal_raw);
            assert_eq!(nothing.steps[5].raw[0..3], [0, 0, FORM]);
            assert_eq!(nothing.steps[5].action, "native_eos");
            assert_eq!(nothing.reply[5..], [1]);
            assert_eq!(home.steps[5].raw, home.steps[5].proposal_raw);
            assert_eq!(home.steps[5].raw[0..3], [0, 0, HOME_FORM]);
            assert_eq!(home.reply[5..], [901, 1]);
            assert_eq!(home.steps[6].raw[0..3], [0, 0, FORM]);
            assert!(!home.steps[6].decision.release_pending);
            for arm in [baseline, nothing, home] {
                println!("{}", serde_json::json!({"fixture":"native_positive","reply":arm.reply,"lookup":arm.form_lookup}).to_string());
            }
        }
        Ok(())
    }

    #[test]
    fn remaining_state_wrong_and_absent_rows_use_native_ladder() -> crate::Result<()> {
        let mut ladder = Ladder::new(4096, 1, &[])?;
        ladder.write(&[400, PERIOD], 777);
        let prompt = [0, 400, PERIOD, 900];
        let mut asked = release_fixture(false, 1, None);
        let mut history = after_copied_period();
        put_row(
            &mut asked,
            &history,
            900,
            false,
            &[Entry::Next, Entry::Token(1)],
        );
        let key = HeldKey {
            form: FORM,
            history: history.address(),
            tail: 900,
            empty: false,
        };
        asked
            .rows
            .get_mut(&key)
            .expect("planted ordinary row")
            .count[1] = 1;
        history.push(777, None);
        put_row(&mut asked, &history, AT_START, false, &[Entry::Token(1)]);
        for arm in [CursorArm::Nothing(1), CursorArm::Home(1)] {
            let passes = asked.persistent_cursor_diagnostic(&ladder, &prompt, 48, &[FORM], arm);
            let pass = &passes[0];
            assert_eq!(pass.reply[5..], [777, 1]);
            assert_eq!(pass.steps[5].raw[0..3], [2, NO_WORD, NO_WORD]);
            assert_eq!(pass.steps[6].raw[0..3], [0, 0, FORM]);
            assert!(!pass.steps[6].decision.release_pending);
            let audit = serde_json::to_value(&pass.form_lookup).expect("lookup JSON");
            assert_eq!(audit["index"], 5);
            assert_eq!(audit["outcome"], "ladder");
            assert!(audit["winner"].is_null());
            println!("{}", serde_json::json!({"fixture":"native_miss","reply":pass.reply,"lookup":pass.form_lookup}).to_string());
        }
        Ok(())
    }

    #[test]
    fn release_changes_the_real_next_lookup_and_preserves_emitted_history() -> crate::Result<()> {
        let ladder = Ladder::new(4096, 1, &[])?;
        let prompt = [0, 400, PERIOD, 900];
        for (entry, period_at) in [(1, 4), (2, 3)] {
            let asked = release_fixture(false, entry, Some((Entry::Next, Entry::Token(1))));
            let run = |arm| {
                asked.persistent_cursor_diagnostic(&ladder, &prompt, period_at + 2, &[FORM], arm)
            };
            let baseline = run(CursorArm::Combined(entry));
            let signal = run(CursorArm::Signal(entry));
            let forced = run(CursorArm::Forced(entry));
            for arm in [&baseline[0], &signal[0], &forced[0]] {
                for i in 0..=period_at {
                    assert_eq!(arm.steps[i].raw, baseline[0].steps[i].raw);
                    assert_eq!(arm.steps[i].proposal_raw, baseline[0].steps[i].proposal_raw);
                }
                let period = &arm.steps[period_at];
                assert!(period.release_armed);
                assert_eq!(
                    (&period.raw[21..], period.active_after),
                    (&[2, PERIOD][..], None)
                );
            }
            let b = &baseline[0].steps[period_at + 1];
            let s = &signal[0].steps[period_at + 1];
            let f = &forced[0].steps[period_at + 1];
            assert_eq!(
                (b.decision.incoming_cursor, b.decision.lookup_cursor),
                (Some(2), Some(2))
            );
            assert_eq!(
                (s.decision.incoming_cursor, s.decision.lookup_cursor),
                (Some(2), None)
            );
            assert_eq!(&s.proposal_raw[6..14], &b.proposal_raw[6..14]);
            assert_eq!(b.stock_source, Some(3));
            assert_eq!(b.stock_token, 900);
            assert_eq!((s.stock_token, s.action), (1, "native_eos"));
            assert_eq!(s.raw, s.proposal_raw);
            assert_eq!(f.proposal_raw, b.proposal_raw);
            assert_eq!((f.raw[21], f.raw[22], f.action), (NO_WORD, 1, "forced_eos"));
            assert_eq!(
                (
                    b.decision.release_consumed,
                    s.decision.release_consumed,
                    f.decision.release_consumed
                ),
                (false, true, true)
            );
        }
        Ok(())
    }

    #[test]
    fn release_exhaustion_cap_and_discarded_retry_remain_native() -> crate::Result<()> {
        let ladder = Ladder::new(4096, 1, &[])?;
        let prompt = [0, 400, PERIOD, 900];
        let asked = release_fixture(true, 1, None);
        for arm in [
            CursorArm::Combined(1),
            CursorArm::Signal(1),
            CursorArm::Forced(1),
        ] {
            let run =
                |limit| asked.persistent_cursor_diagnostic(&ladder, &prompt, limit, &[FORM], arm);
            let passes = run(48);
            assert_eq!(passes.len(), 2);
            assert!(passes[0].discarded && passes[0].missed && !passes[0].empty_read);
            assert!(!passes[1].discarded && !passes[1].missed && passes[1].empty_read);
            for pass in passes {
                assert_eq!(pass.terminal, "exhausted");
                assert_eq!(pass.reply, [2997, 1541, 435, 400, PERIOD]);
                assert!(!pass.steps[0].decision.release_pending);
                let decision = pass.exhaustion.expect("native exhaustion");
                assert_eq!(decision.index, 5);
                assert_eq!(decision.incoming_cursor, Some(2));
                assert!(decision.release_pending);
                assert_eq!(
                    decision.release_consumed,
                    !matches!(arm, CursorArm::Combined(_))
                );
                assert_eq!(
                    decision.lookup_cursor,
                    (!matches!(arm, CursorArm::Signal(_))).then_some(2)
                );
                assert!(!pass.release_pending_at_end);
            }
            let limited = run(5);
            for pass in limited {
                assert_eq!(pass.terminal, "cap");
                assert!(pass.exhaustion.is_none() && pass.release_pending_at_end);
                assert!(!pass.steps[0].decision.release_pending);
            }
        }
        Ok(())
    }

    #[test]
    fn release_is_consumed_once_and_forced_keeps_an_existing_eos() -> crate::Result<()> {
        let ladder = Ladder::new(4096, 1, &[])?;
        let prompt = [0, 400, PERIOD, 900];
        let mut asked = release_fixture(false, 1, Some((Entry::Token(1), Entry::Token(901))));
        let mut history = History::default();
        for token in JOB_OPENER {
            history.push(token, None);
        }
        history.push(400, Some(1));
        history.push(PERIOD, Some(2));
        history.push(901, None);
        put_row(&mut asked, &history, AT_START, false, &[Entry::Token(1)]);
        let run = |arm| asked.persistent_cursor_diagnostic(&ladder, &prompt, 48, &[FORM], arm);
        let baseline = run(CursorArm::Combined(1));
        let forced = run(CursorArm::Forced(1));
        let signal = run(CursorArm::Signal(1));
        assert_eq!(baseline[0].reply, forced[0].reply);
        let forced_stop = &forced[0].steps[5];
        assert!(forced_stop.decision.release_consumed);
        assert_eq!(forced_stop.action, "native_eos");
        assert_eq!(forced_stop.raw, baseline[0].steps[5].raw);
        assert_eq!(signal[0].reply, [2997, 1541, 435, 400, PERIOD, 901, 1]);
        assert!(signal[0].steps[5].decision.release_consumed);
        assert!(!signal[0].steps[6].decision.release_pending);
        assert_eq!(signal[0].steps[6].action, "native_eos");
        Ok(())
    }

    #[test]
    fn incidental_period_and_copy_boundary_do_not_arm_release() {
        let prompt = [400, NEWLINE, PERIOD];
        let mut trace = CursorTrace::new(CursorArm::Signal(0));
        let mut n = named(PERIOD, Some(2));
        assert_eq!(
            select(&mut trace, &prompt, &JOB_OPENER[..1], &mut n),
            ("before_slot", None)
        );
        assert!(!trace.begin_decision(2, n.source).release_pending);
        assert_eq!(
            select(&mut trace, &prompt, &JOB_OPENER, &mut n),
            ("entry_latch", Some(0))
        );
        let decision = trace.begin_decision(4, n.source);
        assert_eq!(decision.lookup_cursor, Some(0));
        assert!(!decision.release_pending);
        n = named(PERIOD, Some(2));
        let reply = [JOB_OPENER.as_slice(), &[400]].concat();
        assert_eq!(
            select(&mut trace, &prompt, &reply, &mut n),
            ("source_boundary", Some(1))
        );
        assert_eq!(n.token, PERIOD);
        assert!(!trace.begin_decision(5, n.source).release_pending);
    }

    fn named(token: u32, source: Option<usize>) -> Named {
        Named {
            token,
            source,
            by: Entry::Copy,
        }
    }

    fn select(
        trace: &mut CursorTrace,
        prompt: &[u32],
        reply: &[u32],
        named: &mut Named,
    ) -> (&'static str, Option<usize>) {
        let tokens = [prompt, reply].concat();
        trace.select(named, &tokens, prompt.len(), None, 0, 1)
    }

    #[test]
    fn entry_and_continuation_distinguish_duplicate_whitespace_and_addresses() {
        // The same first token occurs at both value addresses with different successors.
        let prompt = [223, 780, PERIOD, 223, 781, PERIOD];
        let mut combined = CursorTrace::new(CursorArm::Combined(0));
        let mut continuation = CursorTrace::new(CursorArm::Continuation);
        let mut a = named(223, Some(3));
        let mut b = a;
        assert_eq!(
            select(&mut combined, &prompt, &JOB_OPENER, &mut a),
            ("entry_latch", Some(0))
        );
        assert_eq!(
            select(&mut continuation, &prompt, &JOB_OPENER, &mut b),
            ("latch", Some(3))
        );
        assert_eq!((a.token, b.token), (223, 223));
        assert_eq!((a.source, b.source), (Some(0), Some(3)));
        let reply = [JOB_OPENER.as_slice(), &[223]].concat();
        assert_eq!(
            select(&mut combined, &prompt, &reply, &mut a),
            ("continue", Some(1))
        );
        assert_eq!(
            select(&mut continuation, &prompt, &reply, &mut b),
            ("continue", Some(4))
        );
        assert_eq!((a.token, b.token), (780, 781));
        assert_eq!(
            select(&mut combined, &prompt, &reply, &mut a),
            ("continue", Some(2))
        );
        assert_eq!((a.token, combined.active), (PERIOD, None));
        assert_eq!(
            select(&mut combined, &prompt, &reply, &mut a),
            ("released", None)
        );
        let mut entry = CursorTrace::new(CursorArm::Entry(0));
        assert_eq!(
            select(&mut entry, &prompt, &JOB_OPENER, &mut b),
            ("entry", Some(0))
        );
        assert_eq!(entry.active, None);
    }

    #[test]
    fn miss_mismatch_boundary_and_native_eos() {
        let prompt = [80, 201, 81, 55, 2728, 28, 82, 1];
        let mut trace = CursorTrace::new(CursorArm::Continuation);
        let mut n = named(900, None);
        assert_eq!(
            select(&mut trace, &prompt, &JOB_OPENER, &mut n),
            ("source_missing", None)
        );
        n.source = Some(prompt.len());
        assert_eq!(
            select(&mut trace, &prompt, &JOB_OPENER, &mut n),
            ("source_outside_prompt", Some(prompt.len()))
        );
        n.source = Some(4);
        assert_eq!(
            select(&mut trace, &prompt, &JOB_OPENER, &mut n),
            ("source_boundary", Some(4))
        );
        assert_eq!(
            select(&mut trace, &prompt, &[2997, 1541, 1], &mut n),
            ("opener_mismatch", None)
        );
        n.source = Some(0);
        assert_eq!(
            select(&mut trace, &prompt, &JOB_OPENER, &mut n),
            ("latch", Some(0))
        );
        let reply = [JOB_OPENER.as_slice(), &[80]].concat();
        assert_eq!(
            select(&mut trace, &prompt, &reply, &mut n),
            ("source_boundary", Some(1))
        );
        assert_eq!(trace.active, None);
        assert_eq!(
            select(&mut trace, &prompt, &JOB_OPENER, &mut n),
            ("latch", Some(0))
        );
        n = named(1, Some(7));
        assert_eq!(
            select(&mut trace, &prompt, &reply, &mut n),
            ("native_eos", None)
        );
        assert_eq!((n.token, n.source, trace.active), (1, Some(7), None));
        let mut retry = CursorTrace::new(CursorArm::Continuation);
        assert_eq!(retry.active, None);
        assert_eq!(
            select(&mut retry, &prompt, &JOB_OPENER, &mut n),
            ("native_eos", None)
        );
    }

    #[test]
    fn canonical_slot_requires_a_native_proposal() -> crate::Result<()> {
        let asked = Asked::new(48, 0, 1);
        let mut ladder = Ladder::new(4096, 1, &[])?;
        let prompt = [0, 400, PERIOD];
        let mut window = prompt.to_vec();
        for token in JOB_OPENER {
            ladder.write(&window, token);
            window.push(token);
        }
        let run = |ladder: &Ladder| {
            asked.persistent_cursor_diagnostic(ladder, &prompt, 48, &[1223], CursorArm::Combined(1))
        };
        let exhausted = run(&ladder);
        assert_eq!(exhausted.len(), 1);
        assert_eq!(exhausted[0].reply, JOB_OPENER);
        assert_eq!(exhausted[0].steps.len(), JOB_OPENER.len());
        assert_eq!(exhausted[0].terminal, "exhausted");

        ladder.write(&window, 1);
        let stopped = run(&ladder);
        assert_eq!(stopped[0].reply, [2997, 1541, 435, 1]);
        let eos = &stopped[0].steps[JOB_OPENER.len()];
        assert_eq!(eos.action, "native_eos");
        assert_eq!(eos.attempt_source, None);
        assert_eq!(eos.raw, eos.proposal_raw);
        assert_eq!(stopped[0].terminal, "eos");
        Ok(())
    }

    #[test]
    fn current_is_a_one_shot() {
        let prompt = [55, 2728, 28];
        let mut trace = CursorTrace::new(CursorArm::Current);
        let mut n = named(55, Some(0));
        assert_eq!(
            trace.current(&mut n, Some(0), &prompt),
            ("current_advance", Some(1))
        );
        assert_eq!((n.source, n.token), (Some(1), 2728));
        assert_eq!(
            trace.current(&mut n, Some(1), &prompt),
            ("current_used", None)
        );
    }
}
