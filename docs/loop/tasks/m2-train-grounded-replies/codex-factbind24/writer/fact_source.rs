use super::persistent_cursor_diagnostic::{ASSISTANT_MARKER, JOB_OPENER, NEWLINE, USER_MARKER};
use super::role_handoff::Span;
use super::{home_entry::HOME_OPENER, Asked, HOME_FORM, POST_HOME_JOB_FORM};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FactRole {
    Job,
    Home,
}

impl FactRole {
    pub fn form(self) -> u32 {
        match self {
            Self::Job => POST_HOME_JOB_FORM,
            Self::Home => HOME_FORM,
        }
    }

    pub(super) fn opener(self) -> &'static [u32] {
        match self {
            Self::Job => &JOB_OPENER,
            Self::Home => &HOME_OPENER,
        }
    }
}

/// Constructed only after validating the role frame and the inclusive physical period.
#[derive(Clone, Copy)]
pub struct BoundFact {
    pub(super) role: FactRole,
    pub(super) span: [usize; 2],
}

impl Asked {
    pub fn bind_fact(&self, prompt: &[u32], role: FactRole, span: [usize; 2]) -> Option<BoundFact> {
        let mut start = 1;
        let mut bound = None;
        let tape = prompt.strip_prefix(&[self.bos])?;
        let mut turns = tape.split(|&word| word == self.eos).peekable();
        while let Some(frame) = turns.next() {
            let frame_start = start;
            start += frame.len() + 1;
            let (frame, frame_start) = if frame_start == 1 {
                (frame, frame_start)
            } else {
                (frame.strip_prefix(&[NEWLINE])?, frame_start + 1)
            };
            let turn = frame.strip_prefix(&USER_MARKER)?;
            // A generated assistant can itself emit role-marker words. Only the first
            // line-bound assistant marker closes this user's content.
            let end = turn
                .windows(1 + ASSISTANT_MARKER.len())
                .position(|words| words[0] == NEWLINE && words[1..] == ASSISTANT_MARKER)?;
            if turn[..end]
                .windows(USER_MARKER.len())
                .any(|words| words == USER_MARKER)
                || turn[..end].contains(&self.bos)
                || (turns.peek().is_none() && end + 1 + ASSISTANT_MARKER.len() != turn.len())
            {
                return None;
            }
            let lo = frame_start + USER_MARKER.len();
            let hi = lo + end;
            if span[0] >= lo && span[1] < hi {
                let source = Span::authenticated(prompt, span[0], span[0], hi, self.bos, self.eos)?;
                if source.period != span[1] {
                    return None;
                }
                bound = Some(BoundFact { role, span });
            }
        }
        bound
    }
}

#[cfg(test)]
mod tests {
    use super::super::persistent_cursor_diagnostic::PERIOD;
    use super::*;

    #[test]
    fn only_original_user_content_can_seed_a_fact() {
        let asked = Asked::new(96, 0, 1);
        let mut tape = vec![0];
        tape.extend(USER_MARKER);
        let first = tape.len();
        tape.extend([500, 501, PERIOD, NEWLINE]);
        tape.extend(ASSISTANT_MARKER);
        let assistant = tape.len();
        tape.extend([500, 501, PERIOD, NEWLINE]);
        tape.extend(USER_MARKER);
        tape.extend([NEWLINE]);
        tape.extend(ASSISTANT_MARKER);
        tape.extend([1, NEWLINE]);
        tape.extend(USER_MARKER);
        let second = tape.len();
        tape.extend([500, 501, PERIOD, NEWLINE]);
        tape.extend(ASSISTANT_MARKER);
        for role in [FactRole::Job, FactRole::Home] {
            for start in [first, second] {
                assert!(asked.bind_fact(&tape, role, [start, start + 2]).is_some());
                assert!(asked.bind_fact(&tape, role, [start, start + 1]).is_none());
            }
            assert!(asked
                .bind_fact(&tape, role, [assistant, assistant + 2])
                .is_none());
        }
    }
}
