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
}

pub struct CursorPass {
    pub discarded: bool,
    pub empty_read: bool,
    pub missed: bool,
    pub reply: Vec<u32>,
    pub steps: Vec<CursorStep>,
    pub terminal: &'static str,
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
}

pub(super) struct CursorTrace {
    arm: CursorArm,
    active: Option<usize>,
    current_used: bool,
    steps: Vec<CursorStep>,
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
        let mut passes = Vec::with_capacity(2);
        for empty_read in [false, true] {
            let mut trace = CursorTrace::new(arm);
            let (reply, _, missed) = self.generate(
                ladder,
                forms,
                prompt,
                limit,
                empty_read,
                None,
                Some(&mut trace),
            );
            let discarded = !empty_read && missed;
            let terminal = if reply.last() == Some(&self.eos) {
                "eos"
            } else if reply.len() == limit {
                "cap"
            } else {
                "exhausted"
            };
            passes.push(CursorPass {
                discarded,
                empty_read,
                missed,
                reply,
                steps: trace.steps,
                terminal,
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
            steps: Vec::new(),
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
    ) {
        let proposal = *named;
        let active_before = self.active;
        let (action, attempt_source) = self.select(named, tokens, start, at.cursor, bos, eos);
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
        });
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
            CursorArm::Combined(source) => (Some(source), true),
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
    use crate::conjunction::Entry;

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
