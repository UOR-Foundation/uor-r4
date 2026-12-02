use super::{
    is_negator, mentions, ordinal_anchor, white_gap, words, Mention, Relation, Role, Span, Tape,
    Word,
};
use serde::Serialize;
use std::ops::Range;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(in crate::conjunction) enum SlotMode {
    SlotBind,
    SlotJob,
    SlotHome,
}

#[derive(Clone, Copy)]
enum Link {
    After,
    Before,
    Then,
    Split,
}

impl Link {
    fn pair(self, leading: bool) -> Option<[usize; 2]> {
        match (self, leading) {
            (Self::After, false) | (Self::Before, true) => Some([1, 0]),
            (Self::Before | Self::Then, false) | (Self::After, true) => Some([0, 1]),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Serialize)]
struct Assignment {
    role: Role,
    ordinal: u8,
}

#[derive(Serialize)]
struct Evidence {
    assignment: Assignment,
    relation: &'static str,
    role_span: Span,
    cue_span: Span,
    clause_span: Span,
}

#[derive(Serialize)]
pub(super) struct SlotBinding {
    mode: SlotMode,
    status: &'static str,
    bindings: Option<[Assignment; 2]>,
    evidence: Vec<Evidence>,
    fallback: bool,
    legacy_first: Option<Role>,
    legacy_form: Option<u32>,
    effective_first: Option<Role>,
}

impl SlotBinding {
    pub(super) fn intake(
        mode: SlotMode,
        tape: Option<&Tape<'_>>,
        legacy_first: Option<Role>,
        unavailable: &'static str,
    ) -> Self {
        let (evidence, ambiguous) = tape.map(scan).unwrap_or_default();
        let (bound, reason) = resolve(&evidence, ambiguous);
        let (bindings, status) = match mode {
            SlotMode::SlotJob => (Some(pair(Role::Job)), "constant"),
            SlotMode::SlotHome => (Some(pair(Role::Home)), "constant"),
            SlotMode::SlotBind => (bound, if tape.is_some() { reason } else { unavailable }),
        };
        Self {
            mode,
            status,
            bindings,
            evidence,
            fallback: bindings.is_none(),
            legacy_first,
            legacy_form: legacy_first.map(Role::form),
            effective_first: bindings.map(|a| a[0].role).or(legacy_first),
        }
    }

    pub(super) fn first(&self) -> Option<Role> {
        self.effective_first
    }
}

fn pair(first: Role) -> [Assignment; 2] {
    [
        Assignment {
            role: first,
            ordinal: 1,
        },
        Assignment {
            role: first.other(),
            ordinal: 2,
        },
    ]
}

fn resolve(evidence: &[Evidence], ambiguous: bool) -> (Option<[Assignment; 2]>, &'static str) {
    let mut roles = [None, None];
    for item in evidence {
        let slot = &mut roles[usize::from(item.assignment.ordinal - 1)];
        if slot.is_some_and(|role| role != item.assignment.role) {
            return (None, "conflicting_slots");
        }
        *slot = Some(item.assignment.role);
    }
    match roles {
        [Some(first), Some(second)] if first == second => (None, "conflicting_slots"),
        [Some(first), Some(_)] if !ambiguous => (Some(pair(first)), "bound"),
        _ if ambiguous => (None, "ambiguous_clause"),
        _ => (None, "incomplete_slots"),
    }
}

fn local_mentions(bytes: &[u8], words: &[Word]) -> Vec<Mention> {
    let mut found = mentions(bytes, words);
    // Bare "work" can be a verb. A following nominal head licenses the role.
    for adjacent in words.windows(2) {
        let [word, head] = adjacent else { continue };
        if word.key == b"work"
            && matches!(head.key.as_slice(), b"fact" | b"detail" | b"information")
            && white_gap(bytes, word.range.end, head.range.start)
        {
            found.push(Mention {
                role: Role::Job,
                range: word.range.clone(),
            });
        }
    }
    found
}

fn has_action(words: &[Word]) -> bool {
    words.iter().any(|word| {
        matches!(
            word.key.as_slice(),
            b"give"
                | b"put"
                | b"write"
                | b"state"
                | b"say"
                | b"name"
                | b"identify"
                | b"report"
                | b"tell"
                | b"answer"
                | b"mention"
                | b"include"
                | b"contain"
                | b"holds"
                | b"hold"
                | b"contains"
                | b"go"
                | b"goes"
                | b"belongs"
                | b"begin"
                | b"start"
                | b"open"
                | b"starting"
                | b"beginning"
        )
    })
}

fn excludes(words: &[Word]) -> bool {
    words.iter().any(|word| {
        is_negator(word)
            || matches!(
                word.key.as_slice(),
                b"third"
                    | b"fourth"
                    | b"repeat"
                    | b"restate"
                    | b"copy"
                    | b"echo"
                    | b"finish"
                    | b"omit"
                    | b"skip"
                    | b"again"
            )
    })
}

fn cue(bytes: &[u8], words: &[Word], index: usize) -> Option<(u8, Range<usize>, bool)> {
    let (relation, range, explicit) = ordinal_anchor(bytes, words, index)?;
    let ordinal = match relation {
        Relation::FirstSlot => 1,
        Relation::SecondSlot => 2,
        _ => return None,
    };
    Some((ordinal, range, explicit))
}

struct Clause {
    range: Range<usize>,
    words: Vec<Word>,
    roles: Vec<Mention>,
}

impl Clause {
    fn new(bytes: &[u8], range: Range<usize>) -> Self {
        let words = words(bytes, range.clone());
        let roles = local_mentions(bytes, &words);
        Self {
            range,
            words,
            roles,
        }
    }

    fn single_role(&self) -> Option<&Mention> {
        let role = self.roles.first()?;
        self.roles
            .iter()
            .all(|other| other.role == role.role)
            .then_some(role)
    }
}

fn evidence(
    tape: &Tape<'_>,
    clause: &Clause,
    role: &Mention,
    ordinal: u8,
    anchor: Range<usize>,
    relation: &'static str,
) -> Evidence {
    Evidence {
        assignment: Assignment {
            role: role.role,
            ordinal,
        },
        relation,
        role_span: tape.span(role.range.clone()),
        cue_span: tape.span(anchor),
        clause_span: tape.span(clause.range.clone()),
    }
}

fn explicit(
    tape: &Tape<'_>,
    clause: &Clause,
    inherited_action: bool,
    found: &mut Vec<Evidence>,
) -> bool {
    let anchors: Vec<_> = (0..clause.words.len())
        .filter_map(|i| cue(&tape.bytes, &clause.words, i))
        .collect();
    if anchors.is_empty() || clause.roles.is_empty() {
        return false;
    }
    let Some(role) = clause.single_role() else {
        return true;
    };
    if excludes(&clause.words) || anchors.len() > 1 {
        return true;
    }
    let Some((ordinal, anchor, named_slot)) = anchors.into_iter().next() else {
        return false;
    };
    let action = has_action(&clause.words) || inherited_action;
    let copula = clause
        .words
        .iter()
        .any(|w| matches!(w.key.as_slice(), b"is" | b"be"));
    let label = tape.bytes[clause.range.clone()].contains(&b':');
    if action || (named_slot && (label || copula)) {
        found.push(evidence(tape, clause, role, ordinal, anchor, "ordinal"));
    }
    false
}

fn split_clauses(bytes: &[u8], range: Range<usize>) -> (Vec<Clause>, Vec<(Link, Range<usize>)>) {
    let sentence = words(bytes, range.clone());
    let mut clauses = Vec::new();
    let mut links = Vec::new();
    let mut start = range.start;
    let mut leading_subordinate = false;
    let mut previous_end = start;
    for (index, word) in sentence.iter().enumerate() {
        if word.range.start < start {
            continue;
        }
        if let Some(comma) = bytes[previous_end..word.range.start]
            .iter()
            .position(|&byte| matches!(byte, b',' | b';'))
            .map(|index| previous_end + index)
        {
            let left = Clause::new(bytes, start..comma);
            let complete = !left.roles.is_empty()
                && (0..left.words.len()).any(|i| cue(bytes, &left.words, i).is_some());
            if leading_subordinate || complete || bytes[comma] == b';' {
                clauses.push(left);
                links.push((Link::Split, comma..comma + 1));
                start = comma + 1;
                leading_subordinate = false;
            }
        }
        previous_end = word.range.end;
        let next = sentence.get(index + 1);
        let (link, end) = match word.key.as_slice() {
            b"after" => (Link::After, word.range.end),
            b"before" => (Link::Before, word.range.end),
            b"then" => (Link::Then, word.range.end),
            b"and" | b"while" | b"whereas" | b"but" => (Link::Split, word.range.end),
            b"followed" if next.is_some_and(|next| next.key == b"by") => (
                Link::Then,
                next.map_or(word.range.end, |next| next.range.end),
            ),
            _ => continue,
        };
        let left = Clause::new(bytes, start..word.range.start);
        leading_subordinate =
            clauses.is_empty() && left.words.is_empty() && link.pair(true).is_some();
        clauses.push(left);
        links.push((link, word.range.start..end));
        start = end;
        previous_end = end;
    }
    clauses.push(Clause::new(bytes, start..range.end));
    (clauses, links)
}

fn scan_sentence(tape: &Tape<'_>, range: Range<usize>, found: &mut Vec<Evidence>) -> bool {
    let (clauses, links) = split_clauses(&tape.bytes, range);
    let mut ambiguous = false;
    for (index, clause) in clauses.iter().enumerate() {
        let follows_action = index.checked_sub(1).is_some_and(|left| {
            !excludes(&clauses[left].words) && has_action(&clauses[left].words)
        });
        ambiguous |= explicit(tape, clause, follows_action, found);
    }
    for (index, (link, anchor)) in links.into_iter().enumerate() {
        let leading = index == 0 && clauses[index].words.is_empty();
        let Some(order) = link.pair(leading) else {
            continue;
        };
        let Some(around) =
            clauses.get(index + usize::from(leading)..index + 2 + usize::from(leading))
        else {
            continue;
        };
        let [first, second] = order.map(|i| &around[i]);
        if excludes(&first.words)
            || excludes(&second.words)
            || !(has_action(&first.words) || has_action(&second.words))
        {
            continue;
        }
        let Some((first_role, second_role)) = first.single_role().zip(second.single_role()) else {
            ambiguous |= !first.roles.is_empty() && !second.roles.is_empty();
            continue;
        };
        let relation = match link {
            Link::After => "after",
            Link::Before => "before",
            Link::Then => "then",
            Link::Split => continue,
        };
        found.push(evidence(
            tape,
            first,
            first_role,
            1,
            anchor.clone(),
            relation,
        ));
        found.push(evidence(tape, second, second_role, 2, anchor, relation));
    }
    ambiguous
}

fn scan(tape: &Tape<'_>) -> (Vec<Evidence>, bool) {
    let mut found = Vec::new();
    let mut start = 0;
    let mut ambiguous = false;
    for (end, byte) in tape.bytes.iter().copied().enumerate() {
        if matches!(byte, b'.' | b'!' | b'?') {
            if byte != b'?' {
                ambiguous |= scan_sentence(tape, start..end, &mut found);
            }
            start = end + 1;
        }
    }
    ambiguous |= scan_sentence(tape, start..tape.bytes.len(), &mut found);
    (found, ambiguous)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjunction::first_role::fixture_tokens;

    fn inspect(text: &str, mode: SlotMode, legacy: Option<Role>) -> SlotBinding {
        let ids = fixture_tokens(text.as_bytes()).collect::<Vec<_>>();
        let tape = Tape::read(100, &ids).expect("finite fixture");
        let bound = SlotBinding::intake(mode, Some(&tape), legacy, "missing");
        for item in &bound.evidence {
            for span in [&item.role_span, &item.cue_span, &item.clause_span] {
                assert_eq!(
                    span.token_ids,
                    ids[span.token_start - 100..span.token_end - 100]
                );
            }
        }
        bound
    }

    #[test]
    fn slot_binds_complementary_ordinals_independent_of_mention_order() {
        let fixtures = [
            ("Give the home fact in sentence one and the work fact in sentence two.", Role::Home),
            ("Put the work fact in sentence two after the home fact in sentence one.", Role::Home),
            ("Sentence two should contain the workplace detail, while sentence one should contain the residence detail.", Role::Home),
            ("In the first sentence, name my job. In the second sentence, say where I live.", Role::Job),
            ("After stating the job, put the home.", Role::Job),
            ("State the home after identifying my job.", Role::Job),
            ("Before stating the home, put the job.", Role::Job),
        ];
        for (text, first) in fixtures {
            let bound = inspect(text, SlotMode::SlotBind, Some(first.other()));
            assert_eq!(bound.status, "bound", "{text}");
            let pair = bound.bindings.expect("two slots");
            assert_eq!((pair[0].role, pair[0].ordinal), (first, 1), "{text}");
            assert_eq!(
                (pair[1].role, pair[1].ordinal),
                (first.other(), 2),
                "{text}"
            );
            assert_eq!(bound.first(), Some(first));
            assert!(!bound.fallback);
        }
    }

    #[test]
    fn slot_abstains_on_absence_collisions_and_unrelated_role_mentions() {
        for (text, reason) in [
            (
                "Give my job in sentence one. What about my home in sentence two?",
                "incomplete_slots",
            ),
            (
                "Put my job in sentence one and my home in sentence one.",
                "conflicting_slots",
            ),
            (
                "Put my job in sentence one. Put my job in sentence two.",
                "conflicting_slots",
            ),
            (
                "Put my job in sentence one after my home in sentence two.",
                "conflicting_slots",
            ),
            ("Put the job and home together.", "incomplete_slots"),
            (
                "Put the home for the job in sentence one. Put the job in sentence two.",
                "ambiguous_clause",
            ),
        ] {
            let bound = inspect(text, SlotMode::SlotBind, Some(Role::Home));
            assert_eq!(bound.status, reason, "{text}");
            assert!(bound.fallback);
            assert!(bound.bindings.is_none());
            assert_eq!(bound.first(), Some(Role::Home));
        }
        for (mode, role) in [
            (SlotMode::SlotJob, Role::Job),
            (SlotMode::SlotHome, Role::Home),
        ] {
            let bound = SlotBinding::intake(mode, None, None, "role_fence_absent");
            assert_eq!(bound.status, "constant");
            assert_eq!(bound.first(), Some(role));
            assert_eq!(bound.bindings.expect("forced pair")[1].role, role.other());
            assert!(!bound.fallback);
        }
    }
}
