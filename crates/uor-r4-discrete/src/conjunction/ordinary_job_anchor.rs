//! One development-only source substitution on the first ordinary job read.

use super::ordinary_cursor::CursorInput;
use super::ordinary_handoff::read_observation;
use super::{Hit, HomeWords, Named, Place};
use serde::Serialize;
use serde_json::{json, Value};
use std::ops::Range;

/// Which witnessed current-user job occurrence supplies the first job read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FirstJobAnchorPolicy {
    #[default]
    Native,
    Question,
    Declaration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    Question,
    Declaration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
struct Anchor {
    role: Role,
    source: usize,
    token: u32,
    delimiter: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Refusal {
    UnboundUserTurn,
    MissingQuestion,
    MissingDeclaration,
    AmbiguousDeclaration,
    OutsideReadWindow,
    NoRead,
    NativeStop,
    ChangedOrdinaryRead,
    CarriedOpening,
    DifferentToken,
    UnwitnessedNativeSource,
}

#[derive(Default)]
struct Anchors {
    question: Option<Anchor>,
    declarations: Vec<Anchor>,
}

pub(super) struct Decision {
    policy: FirstJobAnchorPolicy,
    ordinary: Option<Named>,
    native: Option<Named>,
    anchors: Anchors,
    result: Result<(Anchor, Anchor), Refusal>,
}

pub(super) fn select(
    policy: FirstJobAnchorPolicy,
    words: Option<&HomeWords>,
    input: Option<&CursorInput<'_>>,
    at: &Place<'_>,
    eos: u32,
    held: Option<(Named, usize, Hit)>,
    native: Option<Named>,
) -> Option<Decision> {
    if at.tokens.len().checked_sub(at.start) != Some(1) {
        return None;
    }
    let ordinary = held.map(|(read, _, _)| read);
    let bound = words.zip(input).filter(|(words, input)| {
        input.user_content.end <= at.start
            && words.matches_tape(at.tokens, input.user_content.clone())
    });
    let anchors = bound.map_or_else(Anchors::default, |(words, input)| {
        Anchors::parse(words, input, at.tokens)
    });
    let result = (|| {
        let read = native.ok_or(Refusal::NoRead)?;
        if read.token == eos {
            return Err(Refusal::NativeStop);
        }
        if bound.is_none() {
            return Err(Refusal::UnboundUserTurn);
        }
        if Some(read) != ordinary {
            return Err(Refusal::ChangedOrdinaryRead);
        }
        // Both addressed emissions must append the same copy symbol to History.
        if at.cursor.is_some() {
            return Err(Refusal::CarriedOpening);
        }
        let question = anchors.question.ok_or(Refusal::MissingQuestion)?;
        let declaration = match anchors.declarations.as_slice() {
            [] => return Err(Refusal::MissingDeclaration),
            [unique] => *unique,
            _ => return Err(Refusal::AmbiguousDeclaration),
        };
        if [question, declaration]
            .into_iter()
            .any(|anchor| anchor.source < at.floor || anchor.source >= anchor.delimiter)
        {
            return Err(Refusal::OutsideReadWindow);
        }
        if question.token != read.token || declaration.token != read.token {
            return Err(Refusal::DifferentToken);
        }
        let original = [question, declaration]
            .into_iter()
            .find(|anchor| Some(anchor.source) == read.source)
            .ok_or(Refusal::UnwitnessedNativeSource)?;
        let target = match policy {
            FirstJobAnchorPolicy::Native => original,
            FirstJobAnchorPolicy::Question => question,
            FirstJobAnchorPolicy::Declaration => declaration,
        };
        Ok((original, target))
    })();
    Some(Decision {
        policy,
        ordinary,
        native,
        anchors,
        result,
    })
}

impl Decision {
    pub(super) fn selected(&self) -> Option<Named> {
        let (original, target) = self.result.ok()?;
        (original != target).then_some(Named {
            source: Some(target.source),
            ..self.native?
        })
    }

    pub(super) fn observe(&self, step: &mut Value) {
        let (decision, original, target) = match self.result {
            Ok((original, target)) if original == target => {
                ("unchanged", Some(original), Some(target))
            }
            Ok((original, target)) => ("changed", Some(original), Some(target)),
            Err(_) => ("refused", None, None),
        };
        let declaration = match self.anchors.declarations.as_slice() {
            [unique] => Some(unique),
            _ => None,
        };
        step["first_job_anchor"] = json!({
            "policy": self.policy,
            "offset": 1,
            "ordinary": self.ordinary.map(read_observation),
            "native": self.native.map(read_observation),
            "native_role": original.map(|anchor| anchor.role),
            "question": self.anchors.question,
            "declaration": declaration,
            "declaration_matches": self.anchors.declarations.len(),
            "decision": decision,
            "refusal": self.result.err(),
            "emitted_id": self.native.map(|read| read.token),
            "selected_source": self.selected().or(self.native).and_then(|read| read.source),
            "selected_role": target.map(|anchor| anchor.role),
        });
    }
}

struct Word<'a> {
    spelling: &'a str,
    bytes: Range<usize>,
    tokens: Range<usize>,
}

impl Anchors {
    fn parse(words: &HomeWords, input: &CursorInput<'_>, tape: &[u32]) -> Self {
        let (text, spans) = words.anchor_view();
        let words: Vec<_> = spans
            .map(|(bytes, tokens)| Word {
                spelling: &text[bytes.clone()],
                bytes,
                tokens,
            })
            .collect();
        let mut anchors = Self::default();
        let mut quote = None;
        let mut quoted_sentence = false;
        let mut start = 0;
        let mut first = 0;
        for (offset, ch) in text.char_indices() {
            if let Some(closing) = quote_end(ch) {
                let next = words.partition_point(|word| word.bytes.end <= offset);
                if words
                    .get(next)
                    .is_some_and(|word| word.bytes.contains(&offset))
                {
                    continue;
                }
                quoted_sentence = true;
                if quote == Some(ch) {
                    quote = None;
                } else if quote.is_none() {
                    quote = closing;
                }
            }
            if !matches!(ch, '.' | '?' | '!') {
                continue;
            }
            let end = words.partition_point(|word| word.bytes.end <= offset);
            let sentence = &words[first..end];
            if !quoted_sentence && clean_sentence(text, start..offset, sentence) {
                if ch == '.' {
                    if let Some(anchor) = bind(input, tape, sentence, Role::Declaration) {
                        anchors.declarations.push(anchor);
                    }
                } else if ch == '?' && text[offset + 1..].trim().is_empty() {
                    anchors.question = bind(input, tape, sentence, Role::Question);
                }
            }
            start = offset + 1;
            first = end;
            quoted_sentence = quote.is_some();
        }
        anchors
    }
}

fn quote_end(ch: char) -> Option<Option<char>> {
    Some(match ch {
        '"' | '\'' | '`' => Some(ch),
        '“' => Some('”'),
        '‘' => Some('’'),
        '”' | '’' => None,
        _ => return None,
    })
}

fn clean_sentence(text: &str, bounds: Range<usize>, words: &[Word<'_>]) -> bool {
    let (Some(first), Some(last)) = (words.first(), words.last()) else {
        return false;
    };
    text[bounds.start..first.bytes.start].trim().is_empty()
        && text[last.bytes.end..bounds.end].trim().is_empty()
        && words.windows(2).all(|pair| {
            text[pair[0].bytes.end..pair[1].bytes.start]
                .chars()
                .all(|ch| ch == ' ' || ch == '\t')
        })
}

fn bind(input: &CursorInput<'_>, tape: &[u32], words: &[Word<'_>], role: Role) -> Option<Anchor> {
    let is = |index: usize, expected: &str| {
        words
            .get(index)
            .is_some_and(|word| word.spelling.eq_ignore_ascii_case(expected))
    };
    let owner = match role {
        Role::Declaration => 0,
        Role::Question if is(0, "what") && is(1, "is") => 2,
        Role::Question if is(0, "what's") || is(0, "what’s") => 1,
        Role::Question => return None,
    };
    if !is(owner, "my") {
        return None;
    }
    let index = owner + 1 + usize::from(is(owner + 1, "current"));
    let word = words.get(index)?;
    let job = [
        "job",
        "occupation",
        "profession",
        "employment",
        "career",
        "trade",
        "work",
    ];
    if !job.into_iter().any(|name| is(index, name)) {
        return None;
    }
    let last = match role {
        Role::Question if index + 1 == words.len() => *input.other_sentence_ends.first()?,
        Role::Declaration if is(index + 1, "is") && affirmative(words.get(index + 2..)?) => {
            input.period
        }
        _ => return None,
    };
    let source = word.tokens.start;
    let delimiter = words.last()?.tokens.end;
    if word.tokens.end != source.checked_add(1)?
        || words[index - 1].tokens.end > source
        || words
            .get(index + 1)
            .is_some_and(|next| next.tokens.start < word.tokens.end)
        || !input.user_content.contains(&source)
        || !input.user_content.contains(&delimiter)
        || (role == Role::Question && delimiter + 1 != input.user_content.end)
        || tape.get(delimiter) != Some(&last)
    {
        return None;
    }
    Some(Anchor {
        role,
        source,
        token: *tape.get(source)?,
        delimiter,
    })
}

fn affirmative(value: &[Word<'_>]) -> bool {
    let excluded = [
        "not",
        "no",
        "never",
        "nothing",
        "unknown",
        "unspecified",
        "to",
        "if",
        "unless",
        "and",
        "or",
        "but",
        "please",
        "say",
        "write",
        "repeat",
        "tell",
        "quote",
        "state",
        "confirm",
    ];
    !value.is_empty()
        && !value.iter().any(|word| {
            excluded
                .iter()
                .any(|term| word.spelling.eq_ignore_ascii_case(term))
        })
        && !(value.len() == 1
            && ["a", "an", "the"]
                .iter()
                .any(|term| value[0].spelling.eq_ignore_ascii_case(term)))
}

#[cfg(test)]
mod tests {
    use super::super::{Entry, History, Stand};
    use super::*;

    const EOS: u32 = 0;
    const PERIOD: u32 = 1;
    const QUESTION: u32 = 2;
    const EXCLAMATION: u32 = 3;
    const OPEN: u32 = 4;
    const JOB: u32 = 5;
    const USER_START: usize = 3;
    const DECLARATION: &str = "My current job is a stone polisher.";
    const HOME: &str = "I currently live in a stone cottage.";
    const DECOY: &str = "The label reads: Your job title goes here.";
    const QUERY: &str = "What is my current job?";

    struct Fixture {
        tape: Vec<u32>,
        words: HomeWords,
        input: CursorInput<'static>,
        stand: Stand,
        start: usize,
        floor: usize,
        cursor: Option<usize>,
    }

    impl Fixture {
        fn new(text: &str) -> Self {
            let mut vocabulary = vec!["<eos>", ".", "?", "!", " Your", " job"];
            let mut start = 0;
            let mut pieces = Vec::new();
            for (offset, ch) in text.char_indices() {
                if ch == ' ' && start < offset {
                    pieces.push(&text[start..offset]);
                    start = offset;
                } else if matches!(ch, '.' | '?' | '!') {
                    if start < offset {
                        pieces.push(&text[start..offset]);
                    }
                    pieces.push(&text[offset..offset + 1]);
                    start = offset + 1;
                }
            }
            if start < text.len() {
                pieces.push(&text[start..]);
            }
            let ids: Vec<_> = pieces
                .into_iter()
                .map(|piece| {
                    if let Some(index) = vocabulary.iter().position(|word| *word == piece) {
                        index as u32
                    } else {
                        vocabulary.push(piece);
                        (vocabulary.len() - 1) as u32
                    }
                })
                .collect();
            let words = HomeWords::from_tokens(USER_START, &ids, |id| {
                vocabulary[id as usize].as_bytes().to_vec()
            })
            .unwrap();
            let mut tape = vec![OPEN, JOB, PERIOD];
            tape.extend(ids);
            let input = CursorInput {
                user_content: USER_START..tape.len(),
                period: PERIOD,
                other_sentence_ends: &[QUESTION, EXCLAMATION],
            };
            tape.push(OPEN); // Assistant framing, outside user content.
            let start = tape.len();
            tape.push(OPEN); // First generated ID.
            Self {
                tape,
                words,
                input,
                stand: Stand::default(),
                start,
                floor: 0,
                cursor: None,
            }
        }

        fn at(&self) -> Place<'_> {
            Place {
                tokens: &self.tape,
                floor: self.floor,
                start: self.start,
                cursor: self.cursor,
                stand: &self.stand,
            }
        }

        fn addresses(&self) -> Vec<usize> {
            self.input
                .user_content
                .clone()
                .filter(|&source| self.tape[source] == JOB)
                .collect()
        }

        fn select(&self, policy: FirstJobAnchorPolicy, read: Named) -> Option<Decision> {
            select(
                policy,
                Some(&self.words),
                Some(&self.input),
                &self.at(),
                EOS,
                held(read),
                Some(read),
            )
        }

        fn refusal(&self, read: Named) -> Refusal {
            self.select(FirstJobAnchorPolicy::Question, read)
                .unwrap()
                .result
                .unwrap_err()
        }
    }

    fn named(source: usize) -> Named {
        Named {
            token: JOB,
            source: Some(source),
            by: Entry::Token(JOB),
        }
    }

    fn held(read: Named) -> Option<(Named, usize, Hit)> {
        Some((
            read,
            0,
            Hit {
                own: true,
                history: [1, 1],
                tail: OPEN,
                empty: false,
            },
        ))
    }

    #[test]
    fn crosses_both_natural_directions_without_changing_id_slot_or_history_address() {
        for (facts, native_policy) in [
            (
                format!("{DECLARATION} {HOME}"),
                FirstJobAnchorPolicy::Question,
            ),
            (
                format!("{HOME} {DECLARATION}"),
                FirstJobAnchorPolicy::Declaration,
            ),
        ] {
            let fixture = Fixture::new(&format!("{facts} {DECOY} {QUERY}"));
            let [declaration, rival, question] = fixture.addresses().try_into().unwrap();
            let native = named(if native_policy == FirstJobAnchorPolicy::Question {
                question
            } else {
                declaration
            });
            for (policy, target) in [
                (FirstJobAnchorPolicy::Native, native.source.unwrap()),
                (FirstJobAnchorPolicy::Question, question),
                (FirstJobAnchorPolicy::Declaration, declaration),
            ] {
                let decision = fixture.select(policy, native).unwrap();
                let actual = decision.selected().unwrap_or(native);
                assert_eq!(
                    actual,
                    Named {
                        source: Some(target),
                        ..native
                    }
                );
                let mut expected_history = History::default();
                expected_history.push(OPEN, None);
                let mut actual_history = expected_history.clone();
                expected_history.push(native.token, native.source);
                actual_history.push(actual.token, actual.source);
                assert_eq!(actual_history.address(), expected_history.address());
                assert_ne!(actual.source, Some(rival));
                let mut observation = json!({});
                decision.observe(&mut observation);
                let receipt = &observation["first_job_anchor"];
                assert_eq!(
                    receipt["decision"],
                    if actual == native {
                        "unchanged"
                    } else {
                        "changed"
                    }
                );
                assert_eq!(receipt["native"]["source"], json!(native.source));
                assert_eq!(receipt["question"]["source"], json!(question));
                assert_eq!(receipt["declaration"]["source"], json!(declaration));
                assert_eq!(receipt["selected_source"], json!(target));
                assert_eq!(receipt["emitted_id"], json!(JOB));
            }
        }
    }

    #[test]
    fn a_note_instruction_negation_or_quoted_claim_cannot_supply_a_fact() {
        for unsupported in [
            "The note reads: My current job is a carpenter.",
            "Write that my current job is a carpenter.",
            "My current job is not a carpenter.",
            "My current job is to repeat the answer.",
            "My current job is.",
            "My current job is a?",
            "The note reads: \"First example. My current job is a carpenter. Next example.\".",
            "Your current job is a carpenter.",
        ] {
            let fixture = Fixture::new(&format!("{unsupported} {QUERY}"));
            let native = named(*fixture.addresses().last().unwrap());
            assert_eq!(
                fixture.refusal(native),
                Refusal::MissingDeclaration,
                "{unsupported}"
            );
        }
        let fixture = Fixture::new(&format!("{DECLARATION} My job is a sailor. {QUERY}"));
        assert_eq!(
            fixture.refusal(named(fixture.addresses()[2])),
            Refusal::AmbiguousDeclaration
        );
    }

    #[test]
    fn requires_a_terminal_first_person_question_and_equal_live_token_ids() {
        for unsupported in [
            "What is my current job? Continue.",
            "What is your current job?",
            "Do not ask: What is my current job?",
            "\"What is my current job?\"",
        ] {
            let fixture = Fixture::new(&format!("{DECLARATION} {unsupported}"));
            assert_eq!(
                fixture.refusal(named(fixture.addresses()[0])),
                Refusal::MissingQuestion,
                "{unsupported}"
            );
        }
        let fixture = Fixture::new(&format!("{DECLARATION} What's my current job?"));
        assert!(fixture
            .select(
                FirstJobAnchorPolicy::Question,
                named(fixture.addresses()[0])
            )
            .unwrap()
            .selected()
            .is_some());
        let different = Fixture::new(&format!("{DECLARATION} What is my current occupation?"));
        assert_eq!(
            different.refusal(named(different.addresses()[0])),
            Refusal::DifferentToken
        );
    }

    #[test]
    fn rejects_equal_id_rivals_stale_tape_and_out_of_window_addresses() {
        let mut fixture = Fixture::new(&format!("{DECLARATION} {DECOY} {QUERY}"));
        let [declaration, rival, question] = fixture.addresses().try_into().unwrap();
        assert_eq!(
            fixture.refusal(named(rival)),
            Refusal::UnwitnessedNativeSource
        );
        assert_eq!(fixture.refusal(named(1)), Refusal::UnwitnessedNativeSource);
        assert_eq!(
            fixture.refusal(Named {
                source: None,
                ..named(question)
            }),
            Refusal::UnwitnessedNativeSource
        );
        fixture.floor = declaration + 1;
        assert_eq!(fixture.refusal(named(question)), Refusal::OutsideReadWindow);
        fixture.tape[declaration] = OPEN;
        assert_eq!(fixture.refusal(named(question)), Refusal::UnboundUserTurn);
    }

    #[test]
    fn the_second_lookup_must_hold_its_ordinary_read_and_previous_history() {
        let mut fixture = Fixture::new(&format!("{DECLARATION} {QUERY}"));
        let native = named(fixture.addresses()[0]);
        let allow = |fixture: &Fixture, ordinary, effective| {
            select(
                FirstJobAnchorPolicy::Question,
                Some(&fixture.words),
                Some(&fixture.input),
                &fixture.at(),
                EOS,
                ordinary,
                effective,
            )
            .unwrap()
        };
        assert_eq!(
            allow(&fixture, held(native), None).result,
            Err(Refusal::NoRead)
        );
        assert_eq!(
            allow(&fixture, None, Some(native)).result,
            Err(Refusal::ChangedOrdinaryRead)
        );
        assert_eq!(
            allow(
                &fixture,
                held(native),
                Some(Named {
                    by: Entry::Next,
                    ..native
                })
            )
            .result,
            Err(Refusal::ChangedOrdinaryRead)
        );
        let stopped = Named {
            token: EOS,
            source: None,
            by: Entry::Empty,
        };
        assert_eq!(
            allow(&fixture, held(stopped), Some(stopped)).result,
            Err(Refusal::NativeStop)
        );
        fixture.cursor = native.source.map(|source| source - 1);
        assert_eq!(fixture.refusal(native), Refusal::CarriedOpening);
        fixture.tape.push(JOB);
        assert!(fixture
            .select(FirstJobAnchorPolicy::Question, native)
            .is_none());
        fixture.tape.truncate(fixture.start);
        assert!(fixture
            .select(FirstJobAnchorPolicy::Question, native)
            .is_none());
    }
}
