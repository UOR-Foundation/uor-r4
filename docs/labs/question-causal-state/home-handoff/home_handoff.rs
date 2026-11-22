use super::persistent_cursor_diagnostic::{CursorArm, CursorDecision};
use super::{valid_home_entry, Entry, Named, Place};

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeHandoffMode {
    Baseline,
    Handoff,
    Wrong,
}

#[derive(serde::Serialize)]
pub struct HomeHandoff {
    mode: HomeHandoffMode,
    expected_source: Option<usize>,
    rival_source: Option<usize>,
    event: Option<HandoffEvent>,
}

#[derive(serde::Serialize)]
struct HandoffEvent {
    index: usize,
    expected_source: usize,
    comparison_source: Option<usize>,
    rival_source: Option<usize>,
    winning_copy_source: Option<usize>,
    ladder_winner: &'static str,
    token: u32,
    realized_source: Option<usize>,
    status: &'static str,
}

fn rival(prompt: &[u32], source: usize, token: u32) -> Option<usize> {
    prompt
        .iter()
        .enumerate()
        .filter(|&(address, &id)| address != source && id == token)
        .min_by_key(|&(address, _)| address.abs_diff(source))
        .map(|(address, _)| address)
}

impl HomeHandoff {
    pub(super) fn new(mode: HomeHandoffMode, prompt: &[u32], source: Option<usize>) -> Self {
        Self {
            mode,
            expected_source: source,
            rival_source: source.and_then(|source| rival(prompt, source, *prompt.get(source)?)),
            event: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn observe(
        &mut self,
        decision: CursorDecision,
        arm: CursorArm,
        expected_source: usize,
        winning_copy_source: Option<usize>,
        ladder_winner: &'static str,
        proposal: Named,
        named: &mut Named,
        at: &Place,
        eos: u32,
    ) -> bool {
        let prompt = &at.tokens[..at.start];
        let expected = prompt.get(expected_source).copied();
        let rival_source = self.rival_source;
        let comparison_source = match self.mode {
            HomeHandoffMode::Wrong => rival_source,
            _ => Some(expected_source),
        };
        let status = if self.expected_source != Some(expected_source)
            || !matches!(arm, CursorArm::Combined(job) if valid_home_entry(prompt, eos, job, expected_source))
        {
            "invalid_home_source"
        } else if *named != proposal || proposal.token == eos {
            "native_proposal_not_realized"
        } else if winning_copy_source.is_none() {
            "no_winning_copy"
        } else if winning_copy_source != Some(expected_source) || expected != Some(proposal.token) {
            "not_current_home_copy"
        } else if comparison_source.is_none() {
            "missing_rival"
        } else if winning_copy_source != comparison_source {
            "wrong_address"
        } else if self.mode == HomeHandoffMode::Baseline {
            "baseline"
        } else {
            named.source = winning_copy_source;
            named.by = Entry::Next;
            "latched"
        };
        self.event = Some(HandoffEvent {
            index: decision.index,
            expected_source,
            comparison_source,
            rival_source,
            winning_copy_source,
            ladder_winner,
            token: proposal.token,
            realized_source: named.source,
            status,
        });
        status == "latched"
    }
}

#[cfg(test)]
mod tests {
    use super::super::home_entry::HOME_OPENER;
    use super::super::persistent_cursor_diagnostic::{ASSISTANT_MARKER, USER_MARKER};
    use super::super::Asked;
    use super::*;

    #[test]
    fn home_handoff_requires_the_real_copy_and_exact_current_user_address() {
        let asked = Asked::new(64, 0, 1);
        let prompt = [
            &[0, 723, 700, 1][..],
            &USER_MARKER,
            &HOME_OPENER[1..],
            &[700, 701, 16],
            &ASSISTANT_MARKER,
        ]
        .concat();
        let home = 9;
        let rival = 2;
        let decision = CursorDecision {
            index: 13,
            incoming_cursor: None,
            lookup_cursor: None,
            release_pending: false,
            release_consumed: false,
        };
        let proposal = Named {
            token: 700,
            source: None,
            by: Entry::Empty,
        };

        for (mode, copy, winner, expected_status) in [
            (
                HomeHandoffMode::Baseline,
                Some(home),
                "copy_without_row",
                "baseline",
            ),
            (
                HomeHandoffMode::Handoff,
                Some(home),
                "copy_over_row",
                "latched",
            ),
            (
                HomeHandoffMode::Handoff,
                Some(rival),
                "copy_without_row",
                "not_current_home_copy",
            ),
            (
                HomeHandoffMode::Handoff,
                None,
                "row_agreement",
                "no_winning_copy",
            ),
            (
                HomeHandoffMode::Wrong,
                Some(home),
                "copy_without_row",
                "wrong_address",
            ),
            (
                HomeHandoffMode::Wrong,
                Some(rival),
                "copy_over_row",
                "not_current_home_copy",
            ),
        ] {
            let at = asked.place(&asked.stand, &prompt, prompt.len(), None);
            let mut trace = HomeHandoff::new(mode, &prompt, Some(home));
            let mut emitted = proposal;
            let latched = trace.observe(
                decision,
                CursorArm::Combined(1),
                home,
                copy,
                winner,
                proposal,
                &mut emitted,
                &at,
                1,
            );
            assert_eq!(
                trace.event.map(|event| (event.status, event.rival_source)),
                Some((expected_status, Some(rival)))
            );
            assert_eq!(latched, expected_status == "latched");
            assert_eq!(emitted.source, latched.then_some(home));
            assert_eq!(emitted.token, proposal.token);
        }

        let mut no_rival = prompt;
        no_rival[rival] = 702;
        let at = asked.place(&asked.stand, &no_rival, no_rival.len(), None);
        let mut trace = HomeHandoff::new(HomeHandoffMode::Wrong, &no_rival, Some(home));
        let mut emitted = proposal;
        assert!(!trace.observe(
            decision,
            CursorArm::Combined(1),
            home,
            Some(home),
            "copy_without_row",
            proposal,
            &mut emitted,
            &at,
            1
        ));
        assert_eq!(emitted, proposal);
        assert_eq!(trace.event.map(|event| event.status), Some("missing_rival"));
    }
}
