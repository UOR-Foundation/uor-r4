use super::persistent_cursor_diagnostic::{
    CursorDecision, CursorStep, ASSISTANT_MARKER, NEWLINE, USER_MARKER,
};
use super::{Entry, Named, Place, NO_WORD};

const ADDRESSED_OPENER: u32 = 617;

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AssistantNextMode {
    Native,
    Next,
}

#[derive(serde::Serialize)]
pub struct AssistantNextDecision {
    pub(super) index: usize,
    phase: &'static str,
    mode: AssistantNextMode,
    status: &'static str,
    opener_index: usize,
    opener_source: Option<usize>,
    turn_start: Option<usize>,
    turn_end: Option<usize>,
    incoming_cursor: Option<usize>,
    lookup_cursor: Option<usize>,
    native_token: Option<u32>,
    native_source: Option<usize>,
    native_outcome: &'static str,
    candidate_token: Option<u32>,
    candidate_source: Option<usize>,
    realized_token: Option<u32>,
    realized_source: Option<usize>,
    pub(super) realized_next: bool,
}

fn previous_assistant(prompt: &[u32], bos: u32, eos: u32, job: usize) -> Option<(usize, usize)> {
    let body = prompt.strip_suffix(&ASSISTANT_MARKER)?;
    body.strip_prefix(&[bos])?.strip_prefix(&USER_MARKER)?;
    let end = body.iter().position(|&token| token == eos)?;
    let current = body.get(end + 1..)?.strip_prefix(&[NEWLINE])?;
    let current = current.strip_prefix(&USER_MARKER)?;
    if current.contains(&eos)
        || current
            .windows(ASSISTANT_MARKER.len())
            .any(|words| words == ASSISTANT_MARKER)
        || current
            .windows(USER_MARKER.len())
            .any(|words| words == USER_MARKER)
    {
        return None;
    }
    let mut markers = body
        .get(..end)?
        .windows(ASSISTANT_MARKER.len())
        .enumerate()
        .filter_map(|(index, words)| (words == ASSISTANT_MARKER).then_some(index));
    let marker = markers.next()?;
    let start = marker + ASSISTANT_MARKER.len();
    (markers.next().is_none()
        && body.get(marker.checked_sub(1)?) == Some(&NEWLINE)
        && (1 + USER_MARKER.len()..marker).contains(&job)
        && start < end
        && !body[1 + USER_MARKER.len()..end]
            .windows(USER_MARKER.len())
            .any(|words| words == USER_MARKER))
    .then_some((start, end))
}

impl AssistantNextDecision {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn observe(
        mode: AssistantNextMode,
        decision: CursorDecision,
        at: &Place,
        native: Option<Named>,
        post_job: &serde_json::Value,
        opener: Option<&CursorStep>,
        job: usize,
        bos: u32,
        eos: u32,
    ) -> Option<(Self, Option<Named>)> {
        let opener_index = usize::try_from(post_job["index"].as_u64()?).ok()?;
        let offset = decision.index.checked_sub(opener_index)?;
        let phase = match offset {
            1 => "successor",
            2 => "following",
            _ => return None,
        };
        let scope = previous_assistant(&at.tokens[..at.start], bos, eos, job);
        let opener_source =
            opener.and_then(|step| (step.raw[21] != NO_WORD).then_some(step.raw[21] as usize));
        let mut event = Self {
            index: decision.index,
            phase,
            mode,
            status: "following",
            opener_index,
            opener_source,
            turn_start: scope.map(|(start, _)| start),
            turn_end: scope.map(|(_, end)| end),
            incoming_cursor: decision.incoming_cursor,
            lookup_cursor: at.cursor,
            native_token: native.map(|named| named.token),
            native_source: native.and_then(|named| named.source),
            native_outcome: match native {
                Some(named) if named.token == eos => "eos",
                Some(_) => "proposal",
                None => "exhausted",
            },
            candidate_token: None,
            candidate_source: None,
            realized_token: None,
            realized_source: None,
            realized_next: false,
        };
        if offset == 2 {
            return Some((event, None));
        }
        let candidate = scope.zip(opener).and_then(|((start, end), step)| {
            let source = Some(start);
            let witness = &post_job["proposal_source_witness"];
            if post_job["key_swap"]["status"] != "known"
                || witness["stage"] != "selected_row"
                || witness["source"].as_u64() != Some(start as u64)
                || witness["token"].as_u64() != Some(u64::from(ADDRESSED_OPENER))
                || step.stock_source != source
                || step.stock_token != ADDRESSED_OPENER
                || opener_source != source
                || step.raw[22] != ADDRESSED_OPENER
                || at.tokens.get(start) != Some(&ADDRESSED_OPENER)
                || at.tokens.last() != Some(&ADDRESSED_OPENER)
                || at.tokens.len() != at.start.checked_add(decision.index)?
                || decision.incoming_cursor != source
                || decision.lookup_cursor != source
                || at.cursor != source
            {
                return None;
            }
            event.status = "boundary";
            if start.checked_add(1)? >= end {
                return None;
            }
            Entry::Next
                .name(at)
                .filter(|named| ![bos, eos, NEWLINE].contains(&named.token))
        });
        event.candidate_token = candidate.map(|named| named.token);
        event.candidate_source = candidate.and_then(|named| named.source);
        event.status = match (event.native_outcome, candidate, mode, event.status) {
            ("eos", _, _, _) => "native_eos",
            (_, Some(_), AssistantNextMode::Native, _) => "native",
            (_, Some(_), AssistantNextMode::Next, _) => "applied",
            (_, None, _, "boundary") => "boundary",
            _ => "unauthenticated",
        };
        event.realized_next = event.status == "applied";
        let replacement = candidate.filter(|_| event.realized_next);
        Some((event, replacement))
    }

    pub(super) fn finish(&mut self, actual: Option<Named>) {
        self.realized_token = actual.map(|named| named.token);
        self.realized_source = actual.and_then(|named| named.source);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjunction::{Stand, STEP_WORDS};

    const BOS: u32 = 0;
    const EOS: u32 = 1;
    const JOB: usize = 4;
    const OPENER_INDEX: usize = 9;

    fn prompt(body: &[u32]) -> Vec<u32> {
        [BOS]
            .into_iter()
            .chain(USER_MARKER)
            .chain([888, NEWLINE])
            .chain(ASSISTANT_MARKER)
            .chain(body.iter().copied())
            .chain([EOS, NEWLINE])
            .chain(USER_MARKER)
            .chain([999, NEWLINE])
            .chain(ASSISTANT_MARKER)
            .collect()
    }

    const SOURCE: usize = 1 + USER_MARKER.len() + 2 + ASSISTANT_MARKER.len();

    fn step(source: usize, token: u32) -> CursorStep {
        let mut raw = [NO_WORD; STEP_WORDS];
        raw[21] = source as u32;
        raw[22] = token;
        CursorStep {
            raw,
            proposal_raw: raw,
            stock_source: Some(source),
            stock_token: token,
            native_exhausted: false,
            active_before: None,
            active_after: None,
            attempt_source: None,
            action: "released",
            decision: decision(OPENER_INDEX, None, None),
            release_armed: false,
        }
    }

    fn decision(index: usize, incoming: Option<usize>, lookup: Option<usize>) -> CursorDecision {
        CursorDecision {
            index,
            incoming_cursor: incoming,
            lookup_cursor: lookup,
            release_pending: false,
            release_consumed: false,
        }
    }

    fn observe(
        prompt: &[u32],
        recent: &[u32],
        opener: &CursorStep,
        decision: CursorDecision,
        mode: AssistantNextMode,
        native: Option<Named>,
    ) -> (AssistantNextDecision, Option<Named>) {
        let mut tokens = prompt.to_vec();
        tokens.extend(std::iter::repeat_n(800, OPENER_INDEX));
        tokens.extend(recent);
        let at = Place {
            tokens: &tokens,
            floor: 1,
            start: prompt.len(),
            cursor: decision.lookup_cursor,
            stand: &Stand::default(),
        };
        let post_job = serde_json::json!({
            "index":OPENER_INDEX,"key_swap":{"status":"known"},
            "proposal_source_witness":{"stage":"selected_row","source":SOURCE,"token":ADDRESSED_OPENER}
        });
        AssistantNextDecision::observe(
            mode,
            decision,
            &at,
            native,
            &post_job,
            Some(opener),
            JOB,
            BOS,
            EOS,
        )
        .expect("diagnostic decision")
    }

    #[test]
    fn next_uses_the_actual_variable_token_with_eos_precedence_and_no_second_read() {
        let first = step(SOURCE, ADDRESSED_OPENER);
        let ready = decision(OPENER_INDEX + 1, Some(SOURCE), Some(SOURCE));
        for candidate in [2097, 4401] {
            let p = prompt(&[ADDRESSED_OPENER, candidate, 4511]);
            let (mut event, actual) = observe(
                &p,
                &[ADDRESSED_OPENER],
                &first,
                ready,
                AssistantNextMode::Next,
                None,
            );
            let expected = Named {
                token: candidate,
                source: Some(SOURCE + 1),
                by: Entry::Next,
            };
            assert_eq!(actual, Some(expected));
            event.finish(actual);
            assert_eq!(event.native_outcome, "exhausted");
            assert_eq!(event.realized_token, Some(candidate));
            assert_eq!(event.realized_source, Some(SOURCE + 1));

            let different = Named {
                token: 777,
                source: None,
                by: Entry::Token(777),
            };
            let (event, actual) = observe(
                &p,
                &[ADDRESSED_OPENER],
                &first,
                ready,
                AssistantNextMode::Next,
                Some(different),
            );
            assert_eq!(actual, Some(expected));
            assert_eq!(event.native_outcome, "proposal");
            assert_eq!(event.native_token, Some(777));

            let (event, actual) = observe(
                &p,
                &[ADDRESSED_OPENER],
                &first,
                ready,
                AssistantNextMode::Native,
                Some(different),
            );
            assert!(actual.is_none());
            assert_eq!(event.status, "native");

            let terminal = Named {
                token: EOS,
                source: None,
                by: Entry::Token(EOS),
            };
            let (event, actual) = observe(
                &p,
                &[ADDRESSED_OPENER],
                &first,
                ready,
                AssistantNextMode::Next,
                Some(terminal),
            );
            assert!(actual.is_none());
            assert_eq!(event.status, "native_eos");
            assert_eq!(event.candidate_token, Some(candidate));

            let following = decision(OPENER_INDEX + 2, Some(SOURCE + 1), Some(SOURCE + 1));
            let (event, actual) = observe(
                &p,
                &[ADDRESSED_OPENER, candidate],
                &first,
                following,
                AssistantNextMode::Next,
                None,
            );
            assert!(actual.is_none() && !event.realized_next);
            assert_eq!(
                (event.phase, event.native_outcome),
                ("following", "exhausted")
            );
        }
    }

    #[test]
    fn rejects_same_surface_elsewhere_wrong_cursor_wrong_id_and_turn_boundaries() {
        let p = prompt(&[ADDRESSED_OPENER, ADDRESSED_OPENER, 4401]);
        let first = step(SOURCE, ADDRESSED_OPENER);
        let ready = decision(OPENER_INDEX + 1, Some(SOURCE), Some(SOURCE));
        let wrong_address = step(SOURCE + 1, ADDRESSED_OPENER);
        let wrong_id = step(SOURCE, 780);
        let wrong_incoming = decision(OPENER_INDEX + 1, Some(SOURCE + 1), Some(SOURCE));
        let wrong_lookup = decision(OPENER_INDEX + 1, Some(SOURCE), Some(SOURCE + 1));
        for (opener, d) in [
            (&wrong_address, ready),
            (&wrong_id, ready),
            (&first, wrong_incoming),
            (&first, wrong_lookup),
        ] {
            let (event, actual) = observe(
                &p,
                &[ADDRESSED_OPENER],
                opener,
                d,
                AssistantNextMode::Next,
                None,
            );
            assert!(actual.is_none());
            assert_eq!(event.status, "unauthenticated");
        }
        let impostor: Vec<_> = [844, NEWLINE]
            .into_iter()
            .chain(ASSISTANT_MARKER)
            .chain([ADDRESSED_OPENER, 4401])
            .collect();
        let fake_source = SOURCE + 2 + ASSISTANT_MARKER.len();
        let fake_step = step(fake_source, ADDRESSED_OPENER);
        let fake_decision = decision(OPENER_INDEX + 1, Some(fake_source), Some(fake_source));
        let (event, actual) = observe(
            &prompt(&impostor),
            &[ADDRESSED_OPENER],
            &fake_step,
            fake_decision,
            AssistantNextMode::Next,
            None,
        );
        assert!(actual.is_none());
        assert_eq!(event.turn_start, None);
        assert_eq!(event.status, "unauthenticated");
        for body in [
            &[ADDRESSED_OPENER][..],
            &[ADDRESSED_OPENER, NEWLINE],
            &[ADDRESSED_OPENER, BOS],
        ] {
            let (event, actual) = observe(
                &prompt(body),
                &[ADDRESSED_OPENER],
                &first,
                ready,
                AssistantNextMode::Next,
                None,
            );
            assert!(actual.is_none());
            assert_eq!(event.status, "boundary");
        }
    }
}
