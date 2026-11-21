use super::persistent_cursor_diagnostic::{
    CursorDecision, ASSISTANT_MARKER, NEWLINE, PERIOD, USER_MARKER,
};
use super::{Entry, Named, Place};

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeFactorial {
    Baseline,
    Copy,
    Release,
    Both,
}

impl HomeFactorial {
    fn copies(self) -> bool {
        matches!(self, Self::Copy | Self::Both)
    }

    fn releases(self) -> bool {
        matches!(self, Self::Release | Self::Both)
    }
}

#[derive(serde::Serialize)]
pub struct HomeSpan {
    policy: HomeFactorial,
    copy_enabled: bool,
    release_enabled: bool,
    start: usize,
    turn_end: usize,
    events: Vec<SpanStep>,
    period_index: Option<usize>,
    period_source: Option<usize>,
    release_index: Option<usize>,
    release_pending_at_end: bool,
    stop: &'static str,
    #[serde(skip)]
    shadow_next: Option<usize>,
    #[serde(skip)]
    copy_active: bool,
}

#[derive(serde::Serialize)]
struct SpanStep {
    index: usize,
    expected_source: usize,
    expected_token: u32,
    actual_source: Option<usize>,
    actual_token: u32,
    matched: bool,
    source_matches: bool,
    copy_action: &'static str,
}

fn marker_at(prompt: &[u32], source: usize, marker: &[u32]) -> bool {
    (source.saturating_sub(marker.len() - 1)..=source)
        .any(|start| prompt.get(start..start + marker.len()) == Some(marker))
}

impl HomeSpan {
    pub(super) fn new(policy: HomeFactorial, start: usize, turn_end: usize) -> Self {
        Self {
            policy,
            copy_enabled: policy.copies(),
            release_enabled: policy.releases(),
            start,
            turn_end,
            events: Vec::new(),
            period_index: None,
            period_source: None,
            release_index: None,
            release_pending_at_end: false,
            stop: "not_entered",
            shadow_next: None,
            copy_active: false,
        }
    }

    pub(super) fn begin_release(&mut self, index: usize) -> bool {
        if std::mem::take(&mut self.release_pending_at_end) {
            self.release_index = Some(index);
            true
        } else {
            false
        }
    }

    pub(super) fn step(
        &mut self,
        decision: CursorDecision,
        rebased_here: bool,
        named: &mut Named,
        at: &Place,
        eos: u32,
    ) {
        let source = if rebased_here && self.stop == "not_entered" {
            self.copy_active = self.copy_enabled;
            self.stop = "matching";
            self.start
        } else if let Some(source) = self.shadow_next.take() {
            source
        } else {
            return;
        };
        let Some(previous) = source.checked_sub(1) else {
            self.stop = "source_boundary";
            return;
        };
        let prompt = &at.tokens[..at.start];
        let Some(expected) = Entry::Next.name(&Place {
            cursor: Some(previous),
            ..*at
        }) else {
            self.stop = "source_boundary";
            return;
        };
        if source >= self.turn_end
            || [0, eos, NEWLINE].contains(&expected.token)
            || marker_at(prompt, source, &USER_MARKER)
            || marker_at(prompt, source, &ASSISTANT_MARKER)
        {
            self.stop = "source_boundary";
            return;
        }

        let copy_action = if rebased_here {
            "entry"
        } else if named.token == eos {
            "native_eos"
        } else if !self.copy_active {
            "observed"
        } else if decision.incoming_cursor != Some(previous) || at.cursor != Some(previous) {
            self.copy_active = false;
            "cursor_mismatch"
        } else if let Some(copied) = Entry::Next.name(at) {
            named.source = copied.source;
            named.token = copied.token;
            "native_next"
        } else {
            self.copy_active = false;
            "unavailable"
        };
        let matched = named.token == expected.token;
        self.events.push(SpanStep {
            index: decision.index,
            expected_source: source,
            expected_token: expected.token,
            actual_source: named.source,
            actual_token: named.token,
            matched,
            source_matches: named.source == Some(source),
            copy_action,
        });

        if !matched {
            self.stop = if named.token == eos {
                "native_eos"
            } else {
                "mismatch"
            };
        } else if expected.token == PERIOD {
            self.period_index = Some(decision.index);
            self.period_source = Some(source);
            self.release_pending_at_end = self.release_enabled;
            self.stop = "complete";
        } else {
            self.shadow_next = source.checked_add(1);
        }
    }

    pub(super) fn finish(&mut self, terminal: &'static str) {
        if self.stop == "matching" {
            self.stop = terminal;
        }
    }
}
