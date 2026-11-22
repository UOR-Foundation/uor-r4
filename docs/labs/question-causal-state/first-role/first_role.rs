use super::super::job_carry::address;
use super::super::persistent_cursor_diagnostic::JOB_OPENER;
use super::super::post_home::JOB_FORM;
use super::super::remaining_form::HOME_FORM;
use super::super::third_period::RowOverlay;
use super::super::{
    home_entry::HOME_OPENER, saved, Asked, Entry, FormLookup, HeldKey, HeldRow, History, Named,
    Place, ROW_RIGHT,
};
use super::{
    current_content, locator,
    negator_action::{is_negator, white_gap, words, Word},
};
use serde::Serialize;
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
pub enum FirstRoleMode {
    #[serde(rename = "first-neutral")]
    Neutral,
    #[serde(rename = "first-role")]
    Inferred,
    #[serde(rename = "first-inverted")]
    Inverted,
    #[serde(rename = "first-job")]
    Job,
    #[serde(rename = "first-home")]
    Home,
    #[serde(rename = "first-stored")]
    Stored,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    Job,
    Home,
}

impl Role {
    fn other(self) -> Self {
        match self {
            Self::Job => Self::Home,
            Self::Home => Self::Job,
        }
    }

    fn form(self) -> u32 {
        match self {
            Self::Job => JOB_FORM,
            Self::Home => HOME_FORM,
        }
    }

    fn opener(self) -> u32 {
        match self {
            Self::Job => JOB_OPENER[0],
            Self::Home => HOME_OPENER[0],
        }
    }
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Relation {
    FirstSlot,
    SecondSlot,
    Before,
    After,
    Then,
    FollowedBy,
    StartingWith,
}

#[derive(Serialize)]
struct Span {
    token_start: usize,
    token_end: usize,
    byte_first_in_token: usize,
    byte_end_in_last_token: usize,
    token_ids: Vec<u32>,
}

struct Tape<'a> {
    start: usize,
    ids: &'a [u32],
    bytes: Vec<u8>,
    offsets: Vec<usize>,
}

impl<'a> Tape<'a> {
    fn read(start: usize, ids: &'a [u32]) -> Option<Self> {
        let mut bytes = Vec::new();
        let mut offsets = vec![0];
        for &id in ids {
            bytes.extend_from_slice(locator::piece(id)?);
            offsets.push(bytes.len());
        }
        Some(Self {
            start,
            ids,
            bytes,
            offsets,
        })
    }

    fn span(&self, range: Range<usize>) -> Span {
        let first = self.offsets.partition_point(|&base| base <= range.start) - 1;
        let last = self.offsets.partition_point(|&base| base < range.end) - 1;
        Span {
            token_start: self.start + first,
            token_end: self.start + last + 1,
            byte_first_in_token: range.start - self.offsets[first],
            byte_end_in_last_token: range.end - self.offsets[last],
            token_ids: self.ids[first..=last].to_vec(),
        }
    }
}

#[derive(Serialize)]
struct Signal {
    relation: Relation,
    first: Role,
    anchor: Span,
    subject: Span,
    counterpart: Option<Span>,
}

#[derive(Clone)]
struct Mention {
    role: Role,
    range: Range<usize>,
}

fn word_is(word: &Word, spelling: &[u8]) -> bool {
    word.key == spelling
}

fn mentions(bytes: &[u8], words: &[Word]) -> Vec<Mention> {
    let mut found = Vec::new();
    for (index, word) in words.iter().enumerate() {
        let (role, end) = match word.key.as_slice() {
            b"job" | b"employment" | b"workplace" => (Role::Job, word.range.end),
            b"home" | b"residence" => (Role::Home, word.range.end),
            b"where" => {
                let Some([person, verb]) = words.get(index + 1..index + 3) else {
                    continue;
                };
                if !matches!(person.key.as_slice(), b"i" | b"you" | b"we")
                    || !white_gap(bytes, word.range.end, person.range.start)
                    || !white_gap(bytes, person.range.end, verb.range.start)
                {
                    continue;
                }
                let role = match verb.key.as_slice() {
                    b"live" => Role::Home,
                    b"work" => Role::Job,
                    _ => continue,
                };
                (role, verb.range.end)
            }
            _ => continue,
        };
        found.push(Mention {
            role,
            range: word.range.start..end,
        });
    }
    found
}

fn slot(word: &Word) -> bool {
    matches!(word.key.as_slice(), b"sentence" | b"line" | b"statement")
}

fn ordinal_anchor(
    bytes: &[u8],
    words: &[Word],
    index: usize,
) -> Option<(Relation, Range<usize>, bool)> {
    let word = &words[index];
    let left_slot = index
        .checked_sub(1)
        .and_then(|left| words.get(left))
        .filter(|left| slot(left) && white_gap(bytes, left.range.end, word.range.start));
    let right_slot = words
        .get(index + 1)
        .filter(|right| slot(right) && white_gap(bytes, word.range.end, right.range.start));
    if words.get(index + 1).is_some_and(|next| {
        matches!(next.key.as_slice(), b"time" | b"times" | b"occasion")
            && white_gap(bytes, word.range.end, next.range.start)
    }) {
        return None;
    }
    let relation = match (word.key.as_slice(), left_slot) {
        (b"first" | b"1st", _) | (b"one" | b"1", Some(_)) => Relation::FirstSlot,
        (b"second" | b"2nd", _) | (b"two" | b"2", Some(_)) => Relation::SecondSlot,
        _ => return None,
    };
    Some((
        relation,
        left_slot.map_or(word.range.start, |left| left.range.start)
            ..right_slot.map_or(word.range.end, |right| right.range.end),
        left_slot.is_some() || right_slot.is_some(),
    ))
}

fn unique(mentions: impl Iterator<Item = Mention>) -> Option<Mention> {
    let mut mentions = mentions;
    let head = mentions.next()?;
    mentions
        .all(|mention| mention.role == head.role)
        .then_some(head)
}

fn scan_sentence(tape: &Tape<'_>, range: Range<usize>, signals: &mut Vec<Signal>) {
    let bytes = &tape.bytes;
    let words = words(bytes, range.clone());
    if words.iter().any(|word| {
        is_negator(word)
            || matches!(
                word.key.as_slice(),
                b"third"
                    | b"fourth"
                    | b"repeat"
                    | b"restatement"
                    | b"restate"
                    | b"copy"
                    | b"echo"
                    | b"finish"
            )
    }) {
        return;
    }
    let mentions = mentions(bytes, &words);
    for (index, word) in words.iter().enumerate() {
        if let Some((relation, anchor, explicit_slot)) = ordinal_anchor(bytes, &words, index) {
            // Conjunctions separate assignments. A comma by a leading slot phrase
            // ("in the first sentence, ...") stays in that assignment.
            let separator =
                |candidate: &Word| matches!(candidate.key.as_slice(), b"and" | b"then" | b"but");
            let start = words[..index]
                .iter()
                .rfind(|candidate| separator(candidate))
                .map_or(range.start, |candidate| candidate.range.end);
            let end = words[index + 1..]
                .iter()
                .find(|candidate| separator(candidate))
                .map_or(range.end, |candidate| candidate.range.start);
            let before = unique(
                mentions
                    .iter()
                    .filter(|mention| {
                        mention.range.start >= start && mention.range.end <= anchor.start
                    })
                    .cloned(),
            );
            let after = unique(
                mentions
                    .iter()
                    .filter(|mention| mention.range.start >= anchor.end && mention.range.end <= end)
                    .cloned(),
            );
            let next = words.get(index + 1);
            let prefix = next.is_some_and(|next| {
                matches!(
                    next.key.as_slice(),
                    b"tell"
                        | b"give"
                        | b"confirm"
                        | b"state"
                        | b"say"
                        | b"name"
                        | b"identify"
                        | b"write"
                        | b"report"
                )
            });
            let subject = if explicit_slot || prefix || before.is_some() {
                match (before, after) {
                    (None, after) => after,
                    (before, None) => before,
                    (Some(before), Some(after)) if prefix || before.role == after.role => {
                        Some(after)
                    }
                    _ => None,
                }
            } else {
                None
            };
            if let Some(subject) = subject {
                let first = match relation {
                    Relation::SecondSlot => subject.role.other(),
                    _ => subject.role,
                };
                signals.push(Signal {
                    relation,
                    first,
                    anchor: tape.span(anchor),
                    subject: tape.span(subject.range),
                    counterpart: None,
                });
            }
            continue;
        }
        let next = words
            .get(index + 1)
            .filter(|next| white_gap(bytes, word.range.end, next.range.start));
        let (relation, end) = match (word.key.as_slice(), next) {
            (b"before", _) => (Relation::Before, word.range.end),
            (b"after", _) => (Relation::After, word.range.end),
            (b"then", _) => (Relation::Then, word.range.end),
            (b"followed", Some(next)) if word_is(next, b"by") => {
                (Relation::FollowedBy, next.range.end)
            }
            (b"start" | b"begin" | b"open" | b"starting" | b"beginning", Some(next))
                if word_is(next, b"with") =>
            {
                (Relation::StartingWith, next.range.end)
            }
            _ => continue,
        };
        let anchor = word.range.start..end;
        let before = unique(
            mentions
                .iter()
                .filter(|mention| mention.range.end <= anchor.start)
                .cloned(),
        );
        let after = unique(
            mentions
                .iter()
                .filter(|mention| mention.range.start >= anchor.end)
                .cloned(),
        );
        let pair = if matches!(relation, Relation::StartingWith) {
            let end = words[index + 1..]
                .iter()
                .find(|word| matches!(word.key.as_slice(), b"and" | b"then"))
                .map_or(range.end, |word| word.range.start);
            let subject = unique(
                mentions
                    .iter()
                    .filter(|mention| mention.range.start >= anchor.end && mention.range.end <= end)
                    .cloned(),
            );
            subject.map(|subject| (subject, None))
        } else if let Some((before, after)) = before
            .zip(after)
            .filter(|(before, after)| before.role != after.role)
        {
            if matches!(relation, Relation::After) {
                Some((after, Some(before)))
            } else {
                Some((before, Some(after)))
            }
        } else if matches!(relation, Relation::After | Relation::Before) {
            // For a leading subordinate clause, the comma separates the two roles.
            let split = bytes[anchor.end..range.end]
                .iter()
                .position(|&byte| byte == b',')
                .map(|offset| anchor.end + offset);
            split.and_then(|split| {
                let left = unique(
                    mentions
                        .iter()
                        .filter(|m| m.range.start >= anchor.end && m.range.end <= split)
                        .cloned(),
                )?;
                let right = unique(mentions.iter().filter(|m| m.range.start > split).cloned())?;
                (left.role != right.role).then_some(if matches!(relation, Relation::After) {
                    (left, Some(right))
                } else {
                    (right, Some(left))
                })
            })
        } else {
            None
        };
        if let Some((subject, counterpart)) = pair {
            signals.push(Signal {
                relation,
                first: subject.role,
                anchor: tape.span(anchor),
                subject: tape.span(subject.range),
                counterpart: counterpart.map(|mention| tape.span(mention.range)),
            });
        }
    }
}

#[derive(Serialize)]
pub struct FirstRoleTrace {
    mode: FirstRoleMode,
    scan_start: Option<usize>,
    scan_end: Option<usize>,
    recognition: &'static str,
    signals: Vec<Signal>,
    inferred: Option<Role>,
    consumed: Option<Role>,
    consume_index: Option<usize>,
    lookup: Option<Lookup>,
}

#[derive(Serialize)]
struct Lookup {
    placements: [Placement; 2],
    state_lookup: FormLookup,
    emitted_token: Option<u32>,
    emitted_source: Option<usize>,
}

impl FirstRoleTrace {
    pub(in crate::conjunction) fn intake(
        mode: FirstRoleMode,
        prompt: &[u32],
        bos: u32,
        eos: u32,
    ) -> Self {
        let mut trace = Self {
            mode,
            scan_start: None,
            scan_end: None,
            recognition: "role_fence_absent",
            signals: Vec::new(),
            inferred: None,
            consumed: None,
            consume_index: None,
            lookup: None,
        };
        if let Some((start, ids)) = current_content(prompt, bos, eos) {
            trace.scan_start = Some(start);
            trace.scan_end = Some(start + ids.len());
            if let Some(tape) = Tape::read(start, ids) {
                trace.signals = signals(&tape);
                (trace.inferred, trace.recognition) = resolve(&trace.signals);
            } else {
                trace.recognition = "unknown_token_piece";
            }
        }
        trace
    }

    pub(in crate::conjunction) fn consume(&mut self, index: usize) -> Option<[u32; 2]> {
        if index != 0 || self.consume_index.is_some() {
            return None;
        }
        self.consume_index = Some(index);
        self.consumed = match self.mode {
            FirstRoleMode::Neutral => None,
            FirstRoleMode::Inferred | FirstRoleMode::Stored => self.inferred,
            FirstRoleMode::Inverted => self.inferred.map(Role::other),
            FirstRoleMode::Job => Some(Role::Job),
            FirstRoleMode::Home => Some(Role::Home),
        };
        let first = self.consumed.unwrap_or(Role::Job);
        Some([first.form(), first.other().form()])
    }

    pub(in crate::conjunction) fn rows(
        &self,
        asked: &Asked,
        history: &History,
        at: &Place,
        empty: bool,
    ) -> FirstRoleRows {
        FirstRoleRows::new(
            asked,
            history,
            at,
            empty,
            self.mode != FirstRoleMode::Stored,
        )
    }

    pub(in crate::conjunction) fn observe(
        &mut self,
        rows: FirstRoleRows,
        state_lookup: FormLookup,
        emitted: Option<Named>,
    ) {
        self.lookup = Some(Lookup {
            placements: rows.placements,
            state_lookup,
            emitted_token: emitted.map(|named| named.token),
            emitted_source: emitted.and_then(|named| named.source),
        });
    }
}

fn signals(tape: &Tape<'_>) -> Vec<Signal> {
    let mut found = Vec::new();
    let mut start = 0;
    for (end, byte) in tape.bytes.iter().copied().enumerate() {
        if matches!(byte, b'.' | b'!' | b'?' | b';') {
            if byte != b'?' {
                scan_sentence(tape, start..end, &mut found);
            }
            start = end + 1;
        }
    }
    scan_sentence(tape, start..tape.bytes.len(), &mut found);
    found
}

fn resolve(signals: &[Signal]) -> (Option<Role>, &'static str) {
    match signals.first() {
        None => (None, "no_order_relation"),
        Some(first) if signals.iter().all(|signal| signal.first == first.first) => {
            (Some(first.first), "recognized")
        }
        Some(_) => (None, "conflicting_order_relations"),
    }
}

#[derive(Serialize)]
struct StoredSlot {
    slot: usize,
    entry: [u32; 5],
    right: u32,
    wrong: u32,
}

#[derive(Serialize)]
struct Placement {
    role: Role,
    form: u32,
    history: [u32; 8],
    tail: u32,
    empty: bool,
    entry: [u32; 5],
    right: u32,
    wrong: u32,
    status: &'static str,
    stored_slots: Vec<StoredSlot>,
}

pub(in crate::conjunction) struct FirstRoleRows {
    rows: [Option<(HeldKey, HeldRow)>; 2],
    placements: [Placement; 2],
}

impl FirstRoleRows {
    fn new(asked: &Asked, history: &History, at: &Place, empty: bool, equalize: bool) -> Self {
        let (tail, _) = history.tails(at.ahead());
        let history_key = history.address();
        let key_for = |role: Role, empty| HeldKey {
            form: role.form(),
            history: history_key,
            tail,
            empty,
        };
        let empty = empty
            && (equalize
                || [Role::Job, Role::Home].into_iter().any(|role| {
                    asked
                        .rows
                        .get(&key_for(role, true))
                        .is_some_and(|row| row.best(at, ROW_RIGHT).is_some())
                }));
        let [(job, job_placement), (home, home_placement)] = [Role::Job, Role::Home].map(|role| {
            let form = role.form();
            let key = key_for(role, empty);
            let entry = Entry::Token(role.opener());
            let controlled = equalize.then(|| {
                let mut row = HeldRow::default();
                row.entry[0] = entry;
                row.count[0] = ROW_RIGHT;
                (key, row)
            });
            let stored = asked.rows.get(&key);
            let stored_slots: Vec<_> = stored
                .into_iter()
                .flat_map(|row| {
                    (0..row.count.len())
                        .filter(|&slot| row.count[slot] != 0)
                        .map(|slot| StoredSlot {
                            slot,
                            entry: saved::entry_fields(row.entry[slot]),
                            right: row.count[slot],
                            wrong: row.wrong[slot],
                        })
                })
                .collect();
            let entry_words = saved::entry_fields(entry);
            let native = stored_slots.iter().find(|slot| slot.entry == entry_words);
            let (right, wrong, status) = if let Some((_, row)) = &controlled {
                (
                    ROW_RIGHT,
                    0,
                    match stored {
                        Some(stored) if stored == row => "matches_stored",
                        Some(_) => "shadows_stored",
                        None => "installed",
                    },
                )
            } else {
                native.map_or((0, 0, "literal_absent"), |slot| {
                    (slot.right, slot.wrong, "stored")
                })
            };
            let placement = Placement {
                role,
                form,
                history: address(history),
                tail,
                empty,
                entry: entry_words,
                right,
                wrong,
                status,
                stored_slots,
            };
            (controlled, placement)
        });
        Self {
            rows: [job, home],
            placements: [job_placement, home_placement],
        }
    }
}

impl RowOverlay for FirstRoleRows {
    fn row(&self, key: &HeldKey) -> Option<&HeldRow> {
        self.rows
            .iter()
            .flatten()
            .find(|(placed, _)| placed == key)
            .map(|(_, row)| row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recognition(text: &str) -> Option<Role> {
        let ids: Vec<_> = text
            .bytes()
            .map(|byte| locator::test_token(&[byte]))
            .collect();
        let tape = Tape::read(17, &ids).expect("fixed test token");
        let found = signals(&tape);
        for signal in &found {
            for span in [&signal.anchor, &signal.subject]
                .into_iter()
                .chain(signal.counterpart.as_ref())
            {
                assert_eq!(
                    span.token_ids,
                    ids[span.token_start - 17..span.token_end - 17]
                );
            }
        }
        resolve(&found).0
    }

    #[test]
    fn historical_opening_lexical_relations() {
        for input in [
            "I'd like one sentence identifying my job, followed by a separate sentence identifying my home.",
            "First confirm my job in one sentence. In the next sentence, confirm my home. Give the same job sentence a second time, without edits, immediately afterward.",
            "Say what my job is before saying where I live, and put those facts in separate sentences.",
            "Tell me my job and then tell me where I live, using one sentence for each.",
        ] {
            assert_eq!(recognition(input), Some(Role::Job), "{input}");
        }
    }

    #[test]
    fn slots_and_relative_order_can_oppose_mention_order() {
        for input in [
            "My job goes second and my home first.",
            "Put my job in the second sentence. In the first sentence, name my home.",
            "Tell me where I work after saying where I live.",
            "Before giving my job, state where I live.",
            "After naming my home, give my job.",
            "Start with my home, then give my job.",
        ] {
            assert_eq!(recognition(input), Some(Role::Home), "{input}");
        }
    }

    #[test]
    fn ignores_unordered_mentions_conflicts_and_nonopening_actions() {
        for input in [
            "Give my job and my home.",
            "First say my job. First say my home.",
            "Do not put my home first.",
            "Repeat my home after my job.",
            "Give the same job sentence a second time.",
            "Is my home supposed to go first?",
        ] {
            assert_eq!(recognition(input), None, "{input}");
        }
    }

    #[test]
    fn physical_current_user_fence_and_one_shot() {
        use crate::conjunction::persistent_cursor_diagnostic::{
            ASSISTANT_MARKER, NEWLINE, USER_MARKER,
        };
        let mut prompt = vec![0];
        prompt.extend(USER_MARKER);
        prompt.extend(
            b"First say my job."
                .iter()
                .map(|&byte| locator::test_token(&[byte])),
        );
        prompt.push(1);
        prompt.push(NEWLINE);
        prompt.extend(USER_MARKER);
        let current_start = prompt.len();
        prompt.extend(
            b"First say my home."
                .iter()
                .map(|&byte| locator::test_token(&[byte])),
        );
        prompt.push(NEWLINE);
        prompt.extend(ASSISTANT_MARKER);
        let mut trace = FirstRoleTrace::intake(FirstRoleMode::Inverted, &prompt, 0, 1);
        assert_eq!(trace.scan_start, Some(current_start));
        assert_eq!(trace.inferred, Some(Role::Home));
        assert_eq!(trace.consume(1), None);
        assert_eq!(trace.consume(0), Some([JOB_FORM, HOME_FORM]));
        assert_eq!(trace.consume(0), None);
    }
}
