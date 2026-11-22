use super::{locator, State};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Mode {
    ActionBuffer,
    GlobalNegator,
    BoundNegator,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Stop,
    RepeatHome,
}

impl Action {
    fn state(self, polarity: Polarity) -> State {
        match (self, polarity) {
            (Self::Stop, Polarity::Affirmative) | (Self::RepeatHome, Polarity::Negated) => {
                State::Stop
            }
            (Self::RepeatHome, Polarity::Affirmative) | (Self::Stop, Polarity::Negated) => {
                State::Home
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum Polarity {
    Affirmative,
    Negated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum Binding {
    NoClause,
    UnavailableNativeTape,
    NoAction,
    AmbiguousAction,
    NoNegator,
    Directed,
    OutOfScope,
    AmbiguousNegator,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
struct Span {
    byte_start: usize,
    byte_end: usize,
    token_start: usize,
    token_end: usize,
    byte_first_in_token: usize,
    byte_end_in_last_token: usize,
    token_ids: Vec<u32>,
}

struct Tape<'a> {
    token_origin: usize,
    ids: &'a [u32],
    bytes: Vec<u8>,
    boundaries: Vec<usize>,
}

impl<'a> Tape<'a> {
    fn read(token_origin: usize, ids: &'a [u32]) -> Option<Self> {
        let mut bytes = Vec::new();
        let mut boundaries = vec![0];
        for &id in ids {
            bytes.extend_from_slice(locator::piece(id)?);
            boundaries.push(bytes.len());
        }
        Some(Self {
            token_origin,
            ids,
            bytes,
            boundaries,
        })
    }

    fn span(&self, range: Range<usize>, clause: &locator::Clause) -> Option<Span> {
        let token_first = self
            .boundaries
            .partition_point(|&start| start <= range.start)
            - 1;
        let token_last = self.boundaries.partition_point(|&start| start < range.end) - 1;
        if (token_first..=token_last).any(|index| {
            let from = range.start.max(self.boundaries[index]);
            let to = range.end.min(self.boundaries[index + 1]);
            self.bytes[from..to]
                .iter()
                .any(|byte| !byte.is_ascii_whitespace())
                && clause
                    .token_offsets
                    .binary_search(&(self.token_origin + index))
                    .is_err()
        }) {
            return None;
        }
        Some(Span {
            byte_start: range.start,
            byte_end: range.end,
            token_start: self.token_origin + token_first,
            token_end: self.token_origin + token_last + 1,
            byte_first_in_token: range.start - self.boundaries[token_first],
            byte_end_in_last_token: range.end - self.boundaries[token_last],
            token_ids: self.ids[token_first..=token_last].to_vec(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
struct ActionMatch {
    kind: Action,
    span: Span,
    anchor: Span,
    object: Option<Span>,
}

#[derive(serde::Serialize)]
pub(super) struct Interpretation {
    mode: Mode,
    baseline_state: State,
    action: Option<ActionMatch>,
    negator: Option<Span>,
    action_matches: Vec<ActionMatch>,
    negator_matches: Vec<Span>,
    binding: Binding,
    polarity: Option<Polarity>,
    pub(super) proposed_state: State,
    disposition: &'static str,
}

struct Word {
    range: Range<usize>,
    key: Vec<u8>,
}

fn words(bytes: &[u8], range: Range<usize>) -> Vec<Word> {
    let is_word_byte = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'\'' || !byte.is_ascii();
    let mut words = Vec::new();
    let mut start = range.start;
    while start < range.end {
        if !is_word_byte(bytes[start]) {
            start += 1;
            continue;
        }
        let mut end = start + 1;
        while end < range.end && is_word_byte(bytes[end]) {
            end += 1;
        }
        words.push(Word {
            range: start..end,
            key: bytes[start..end].to_ascii_lowercase(),
        });
        start = end;
    }
    words
}

fn white_gap(bytes: &[u8], left_end: usize, right_start: usize) -> bool {
    left_end < right_start
        && bytes[left_end..right_start]
            .iter()
            .all(u8::is_ascii_whitespace)
}

fn home_object(words: &[Word], bytes: &[u8], anchor: &Word) -> Option<Range<usize>> {
    let mut left = anchor;
    for word in words.iter().take(7) {
        if !white_gap(bytes, left.range.end, word.range.start) {
            break;
        }
        match word.key.as_slice() {
            b"home" => return Some(word.range.clone()),
            b"a" | b"an" | b"the" | b"my" | b"your" | b"another" | b"second" | b"sentence"
            | b"about" | b"of" | b"naming" => left = word,
            _ => break,
        }
    }
    None
}

fn action_at(
    words: &[Word],
    index: usize,
    tape: &Tape<'_>,
    clause: &locator::Clause,
) -> Option<ActionMatch> {
    let word = &words[index];
    let (kind, object) = match word.key.as_slice() {
        b"stop" | b"end" | b"finish" => {
            let nominal = index.checked_sub(1).is_some_and(|previous| {
                let previous = &words[previous];
                matches!(
                    previous.key.as_slice(),
                    b"a" | b"an" | b"the" | b"this" | b"that" | b"my" | b"your"
                ) && white_gap(&tape.bytes, previous.range.end, word.range.start)
            });
            if nominal {
                return None;
            }
            (Action::Stop, None)
        }
        b"repeat" | b"echo" | b"add" | b"copy" => {
            let object = home_object(&words[index + 1..], &tape.bytes, word)?;
            (Action::RepeatHome, Some(tape.span(object, clause)?))
        }
        _ => return None,
    };
    let span = word.range.start..object.as_ref().map_or(word.range.end, |span| span.byte_end);
    Some(ActionMatch {
        kind,
        span: tape.span(span, clause)?,
        anchor: tape.span(word.range.clone(), clause)?,
        object,
    })
}

impl Interpretation {
    pub(super) fn resolve(
        slice: Option<(usize, &[u32])>,
        clause: &locator::Clause,
        mode: Mode,
        baseline_state: State,
    ) -> Self {
        let mut result = Self {
            mode,
            baseline_state,
            action: None,
            negator: None,
            action_matches: Vec::new(),
            negator_matches: Vec::new(),
            binding: Binding::NoClause,
            polarity: None,
            proposed_state: baseline_state,
            disposition: "baseline_fallback",
        };
        let Some(range) = clause.byte_range() else {
            return result;
        };
        let Some(tape) = slice.and_then(|(start, ids)| Tape::read(start, ids)) else {
            result.binding = Binding::UnavailableNativeTape;
            return result;
        };

        let words = words(&tape.bytes, range);
        result.action_matches = (0..words.len())
            .filter_map(|index| action_at(&words, index, &tape, clause))
            .collect();
        result.negator_matches = words
            .iter()
            .filter_map(|word| {
                (matches!(word.key.as_slice(), b"not" | b"never" | b"no" | b"don't")
                    || word.key == "don’t".as_bytes())
                .then(|| tape.span(word.range.clone(), clause))
                .flatten()
            })
            .collect();
        let [action] = result.action_matches.as_slice() else {
            result.binding = if result.action_matches.is_empty() {
                Binding::NoAction
            } else {
                Binding::AmbiguousAction
            };
            return result;
        };
        result.action = Some(action.clone());
        let negation = match result.negator_matches.as_slice() {
            [] => Binding::NoNegator,
            [negator] => {
                result.negator = Some(negator.clone());
                if white_gap(&tape.bytes, negator.byte_end, action.anchor.byte_start) {
                    Binding::Directed
                } else {
                    Binding::OutOfScope
                }
            }
            _ => Binding::AmbiguousNegator,
        };
        result.binding = negation;
        let polarity = match mode {
            Mode::BoundNegator if negation == Binding::Directed => Polarity::Negated,
            Mode::GlobalNegator if result.negator.is_some() => Polarity::Negated,
            _ => Polarity::Affirmative,
        };
        result.polarity = Some(polarity);
        result.proposed_state = action.kind.state(polarity);
        result.disposition = match (mode, polarity) {
            (Mode::BoundNegator, Polarity::Negated) => "directed_flip",
            (Mode::GlobalNegator, Polarity::Negated) => "clause_wide_flip",
            _ => "unsigned_action",
        };
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The one-byte tokenizer entries exercise the same physical offset
    // machinery as multi-byte production BPE pieces, including whitespace.
    fn fixture(claused: &str, mode: Mode) -> (Vec<u32>, Interpretation) {
        let text = format!("{claused}. Why?");
        let ids: Vec<_> = text
            .as_bytes()
            .iter()
            .map(|&b| locator::test_token(&[b]))
            .collect();
        let slice = Some((17, ids.as_slice()));
        let clause = locator::Clause::locate(slice);
        let result = Interpretation::resolve(slice, &clause, mode, State::Abstain);
        (ids, result)
    }

    #[test]
    fn opposite_polarities_flip_in_both_directions() {
        for (action, positive, negative) in [
            ("stop here", State::Stop, State::Home),
            ("repeat the home sentence", State::Home, State::Stop),
        ] {
            let (_, affirmative) = fixture(action, Mode::BoundNegator);
            let (ids, bound) = fixture(&format!("Do not {action}"), Mode::BoundNegator);
            let (_, unsigned) = fixture(&format!("Do not {action}"), Mode::ActionBuffer);
            assert_eq!(affirmative.proposed_state, positive);
            assert_eq!(unsigned.proposed_state, positive);
            assert_eq!(bound.proposed_state, negative);
            assert_eq!(bound.binding, Binding::Directed);
            assert_eq!(bound.polarity, Some(Polarity::Negated));
            let negator = bound.negator.unwrap();
            assert_eq!((negator.byte_start, negator.byte_end), (3, 6));
            assert_eq!((negator.token_start, negator.token_end), (20, 23));
            assert_eq!(negator.token_ids, ids[3..6]);
        }
    }

    #[test]
    fn unknown_action_and_punctuation_between_negation_and_anchor_block_binding() {
        for text in [
            "Do not pause before you repeat home",
            "Do not (for now) repeat home",
            "Repeat home and never pause",
        ] {
            let (_, bound) = fixture(text, Mode::BoundNegator);
            let (_, global) = fixture(text, Mode::GlobalNegator);
            assert_eq!(bound.binding, Binding::OutOfScope);
            assert_eq!(bound.proposed_state, State::Home);
            assert_eq!(global.proposed_state, State::Stop);
        }
    }

    #[test]
    fn distinct_actions_abstain_and_stacked_negators_never_flip() {
        let (_, tied) = fixture("Do not repeat home and stop there", Mode::BoundNegator);
        let (_, stacked) = fixture("Do not never repeat home", Mode::BoundNegator);
        assert_eq!(tied.binding, Binding::AmbiguousAction);
        assert_eq!(tied.proposed_state, State::Abstain);
        assert_eq!(stacked.binding, Binding::AmbiguousNegator);
        assert_eq!(stacked.proposed_state, State::Home);
    }

    #[test]
    fn no_subword_match_witness_or_jump_to_other_object() {
        for text in [
            "Stopwatch there",
            "Repeat the work sentence and home next",
            "At the end",
        ] {
            let (_, result) = fixture(text, Mode::BoundNegator);
            assert_eq!(result.binding, Binding::NoAction);
            assert_eq!(result.proposed_state, State::Abstain);
        }
    }

    #[test]
    fn matches_use_original_bpe_ids_and_intra_token_bounds() {
        let ids = [
            &b"."[..],
            b" not",
            b" add",
            b" home",
            b".",
            b" What",
            b"?",
        ]
        .map(locator::test_token);
        let slice = Some((60, ids.as_slice()));
        let clause = locator::Clause::locate(slice);
        let result = Interpretation::resolve(slice, &clause, Mode::BoundNegator, State::Home);
        let negator = result.negator.unwrap();
        let action = result.action.unwrap();
        assert_eq!(result.proposed_state, State::Stop);
        assert_eq!(negator.token_ids, ids[1..2]);
        assert_eq!(negator.token_start, 61);
        assert_eq!(negator.byte_first_in_token, 1);
        assert_eq!(action.anchor.token_ids, ids[2..3]);
        assert_eq!(action.anchor.token_start, 62);
        assert_eq!(action.span.token_ids, ids[2..4]);
        assert_eq!(action.object.unwrap().token_ids, ids[3..4]);
    }
}
