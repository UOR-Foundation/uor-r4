use super::job_is::JobIs;
use super::persistent_cursor_diagnostic::{
    CursorDecision, CursorStep, ASSISTANT_MARKER, JOB_OPENER, NEWLINE, PERIOD, USER_MARKER,
};
use super::{saved, Entry, Named, Place};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JobValueMode {
    Native,
    Assistant,
    User,
}

#[derive(Clone, Serialize)]
pub struct JobValue {
    pub mode: JobValueMode,
    pub event: Option<Event>,
}

#[derive(Clone, Serialize)]
pub struct Event {
    index: usize,
    incoming_cursor: Option<usize>,
    lookup_cursor: Option<usize>,
    is_source: usize,
    original_user_entry: Option<usize>,
    assistant: Option<Read>,
    user: Option<Read>,
    normal: Option<Read>,
    supplied: Option<Read>,
    status: &'static str,
}

#[derive(Clone, Serialize)]
struct Read {
    entry: [u32; 5],
    token: u32,
    source: Option<usize>,
}

impl From<Named> for Read {
    fn from(named: Named) -> Self {
        Self {
            entry: saved::entry_fields(named.by),
            token: named.token,
            source: named.source,
        }
    }
}

fn read_next(at: &Place, cursor: usize, bound: usize, bos: u32, eos: u32) -> Option<Named> {
    let named = Entry::Next.name(&Place {
        cursor: Some(cursor),
        start: bound,
        ..*at
    })?;
    (![bos, eos, NEWLINE, PERIOD].contains(&named.token)).then_some(named)
}

// Protocol 2 first-user declaration: fixed token prefix through the relation.
// The capture separately binds the declared entry and byte span; no value IDs
// enter this check. The value is read from the live tape using the integer read.
const FIRST_FACT_PREFIX: [u32; 7] = [2496, 280, 456, 275, 349, 1541, 435];

fn original_user_read(at: &Place, source: usize, bos: u32, eos: u32) -> Option<(Named, usize)> {
    let prompt = at.tokens.get(..at.start)?;
    let first_user = prompt.strip_prefix(&[bos])?.strip_prefix(&USER_MARKER)?;
    let start = 1 + USER_MARKER.len();
    let first_assistant = first_user
        .windows(ASSISTANT_MARKER.len())
        .position(|words| words == ASSISTANT_MARKER)?
        + start;
    if source != start + FIRST_FACT_PREFIX.len() || prompt.get(start..source)? != FIRST_FACT_PREFIX
    {
        return None;
    }
    let tail = prompt.get(source..first_assistant)?;
    let period = tail.iter().position(|&token| token == PERIOD)?;
    if period == 0 || tail.get(period + 1..) != Some(&[NEWLINE]) {
        return None;
    }
    let named = read_next(at, source.checked_sub(1)?, first_assistant, bos, eos)?;
    Some((named, period))
}

fn authenticated_user(
    at: &Place,
    source: usize,
    bos: u32,
    eos: u32,
    copied: &[CursorStep],
) -> Option<Named> {
    let (named, period) = original_user_read(at, source, bos, eos)?;
    let copied = copied.get(JOB_OPENER.len()..=JOB_OPENER.len() + period)?;
    copied
        .iter()
        .enumerate()
        .all(|(offset, step)| {
            let address = source + offset;
            let action = if offset == 0 {
                "entry_latch"
            } else {
                "continue"
            };
            step.action == action
                && step.attempt_source == Some(address)
                && u32::try_from(address).ok() == Some(step.raw[21])
                && at.tokens.get(address) == Some(&step.raw[22])
        })
        .then_some(named)
}

fn assistant_read(
    at: &Place,
    decision: CursorDecision,
    is_source: usize,
    bos: u32,
    eos: u32,
) -> Option<Named> {
    let absolute = at.start.checked_add(decision.index)?;
    let onset = absolute.checked_sub(JOB_OPENER.len())?;
    if at.tokens.len() != absolute
        || decision.incoming_cursor != Some(is_source)
        || decision.lookup_cursor != Some(is_source)
        || at.cursor != Some(is_source)
        || is_source != at.start.checked_add(2)?
        || at.tokens.get(onset.checked_sub(1)?) != Some(&PERIOD)
        || at.tokens.get(onset..absolute)? != JOB_OPENER
        || at.tokens.get(at.start..=is_source)? != JOB_OPENER
    {
        return None;
    }
    let first_period = at
        .tokens
        .get(at.start..onset)?
        .iter()
        .position(|&token| token == PERIOD)?
        + at.start;
    read_next(at, is_source, first_period, bos, eos)
}

impl JobValue {
    pub(super) fn observe(
        &mut self,
        job_is: &JobIs,
        decision: CursorDecision,
        at: &Place,
        normal: Option<Named>,
        source: Option<usize>,
        steps: &[CursorStep],
        bos: u32,
        eos: u32,
    ) -> Option<Named> {
        if self.event.is_some() {
            return None;
        }
        let prior = steps.last()?;
        let is_source = job_is.emitted_is_source(decision.index, prior)?;
        let assistant = assistant_read(at, decision, is_source, bos, eos);
        let user = assistant.and_then(|_| authenticated_user(at, source?, bos, eos, steps));
        let supplied = match self.mode {
            JobValueMode::Native => None,
            JobValueMode::Assistant => assistant,
            JobValueMode::User => user,
        };
        let status = match (assistant, self.mode, supplied) {
            (None, _, _) => "assistant_unavailable",
            (_, JobValueMode::Native, _) => "native",
            (_, _, Some(_)) => "supplied",
            _ => "user_unavailable",
        };
        self.event = Some(Event {
            index: decision.index,
            incoming_cursor: decision.incoming_cursor,
            lookup_cursor: decision.lookup_cursor,
            is_source,
            original_user_entry: source,
            assistant: assistant.map(Read::from),
            user: user.map(Read::from),
            normal: normal.map(Read::from),
            supplied: supplied.map(Read::from),
            status,
        });
        supplied
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjunction::{Asked, NO_WORD, STEP_WORDS};

    fn decision(index: usize, source: usize) -> CursorDecision {
        CursorDecision {
            index,
            incoming_cursor: Some(source),
            lookup_cursor: Some(source),
            release_pending: false,
            release_consumed: false,
        }
    }

    fn copy_step(index: usize, source: usize, token: u32, action: &'static str) -> CursorStep {
        let mut raw = [NO_WORD; STEP_WORDS];
        raw[21] = source as u32;
        raw[22] = token;
        CursorStep {
            raw,
            proposal_raw: raw,
            stock_source: None,
            stock_token: token,
            native_exhausted: false,
            active_before: None,
            active_after: None,
            attempt_source: Some(source),
            action,
            decision: decision(index, source),
            release_armed: false,
        }
    }

    #[test]
    fn distinct_live_reads_require_exact_roles_boundary_and_copy() {
        let asked = Asked::new(128, 0, 1);
        for user_token in [772, 774] {
            let mut tape = vec![0];
            tape.extend(USER_MARKER);
            tape.extend(FIRST_FACT_PREFIX);
            let user_source = tape.len();
            tape.extend([user_token, PERIOD, NEWLINE]);
            tape.extend(ASSISTANT_MARKER);
            let wrong_role = tape.len();
            tape.extend([user_token, PERIOD, 1, NEWLINE]);
            tape.extend(USER_MARKER);
            let wrong_turn = tape.len();
            tape.extend([user_token, PERIOD, NEWLINE]);
            tape.extend(ASSISTANT_MARKER);
            let start = tape.len();
            let source = start + 2;
            tape.extend(JOB_OPENER);
            tape.extend([773, PERIOD, 77, PERIOD]);
            tape.extend(JOB_OPENER);
            let index = tape.len() - start;
            let at = asked.place(&asked.stand, &tape, start, Some(source));
            let read = assistant_read(&at, decision(index, source), source, 0, 1).unwrap();
            assert_eq!(
                (read.token, read.source, read.by),
                (773, Some(source + 1), Entry::Next)
            );
            assert!(assistant_read(&at, decision(index - 1, source), source, 0, 1).is_none());
            assert!(assistant_read(&at, decision(index, wrong_role), wrong_role, 0, 1).is_none());

            let mut steps = JOB_OPENER
                .into_iter()
                .enumerate()
                .map(|(i, token)| copy_step(i, 0, token, "before_slot"))
                .collect::<Vec<_>>();
            steps.push(copy_step(3, user_source, user_token, "entry_latch"));
            steps.push(copy_step(4, user_source + 1, PERIOD, "continue"));
            let read = authenticated_user(&at, user_source, 0, 1, &steps).unwrap();
            assert_eq!(
                (read.token, read.source, read.by),
                (user_token, Some(user_source), Entry::Next)
            );
            assert!(original_user_read(&at, wrong_role, 0, 1).is_none());
            assert!(original_user_read(&at, wrong_turn, 0, 1).is_none());
            assert!(authenticated_user(&at, user_source, 0, 1, &steps[..4]).is_none());
            steps[3] = copy_step(3, wrong_role, user_token, "entry_latch");
            assert!(authenticated_user(&at, user_source, 0, 1, &steps).is_none());
        }
    }
}
