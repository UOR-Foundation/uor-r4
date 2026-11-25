//! Acquire an opening from the final question and the saved whole-form rows.
//! The prompt tape and the continuation writer keep their original addresses.
use super::*;
use serde::Serialize;
use std::cmp::Reverse;
use std::ops::Range;

#[derive(Debug, Serialize)]
pub(super) struct RoleAcquisition {
    pub(super) opening_forms: Vec<u32>,
    pub(super) forms: Vec<u32>,
    pub(super) declaration: Option<Range<usize>>,
    question: Range<usize>,
    witnesses: Vec<usize>,
    forms_with_witness: Vec<u32>,
    acquired_form: u32,
    opening: u32,
    ordered_pair: u32,
    ordered_pair_support: u32,
    changed_opening: bool,
}

#[derive(Clone, Copy)]
struct Prototype {
    form: u32,
    opening: u32,
    tokens: [u32; FORM_TOKENS],
    len: usize,
}

impl Prototype {
    fn content(&self) -> &[u32] {
        &self.tokens[..self.len]
    }
}

fn whole_tokens(form: &Form) -> Option<([u32; FORM_TOKENS], usize)> {
    if form.gap_at != 0 || form.gap_len != 0 {
        return None;
    }
    let mut tokens = [0; FORM_TOKENS];
    let mut len = 0;
    for &word in &form.words {
        let mut word = word;
        let first = len;
        while word > 1 {
            *tokens.get_mut(len)? = (word & 0xfff) as u32;
            len += 1;
            word >>= 12;
        }
        if word != 1 {
            return None;
        }
        tokens[first..len].reverse();
    }
    Some((tokens, len))
}

fn stored_opening(asked: &Asked, form: u32, empty: bool) -> Option<u32> {
    let row = asked.rows.get(&HeldKey {
        form,
        history: History::default().address(),
        tail: AT_START,
        empty,
    })?;
    let mut supported = (0..MAX_SLOTS).filter(|&slot| row.count[slot] >= ROW_RIGHT);
    let slot = supported.next()?;
    let Entry::Token(opening) = row.entry[slot] else {
        return None;
    };
    (row.wrong[slot] == 0 && supported.next().is_none()).then_some(opening)
}

/// Group exact query coordinates by the opener supported by their frozen
/// rows. A coordinate shared across different openers is neutral evidence.
fn distinct_opening(prototypes: &[Prototype], word: u32) -> Option<u32> {
    let mut matching = prototypes
        .iter()
        .filter(|prototype| prototype.content().contains(&word));
    let opening = matching.next()?.opening;
    matching
        .all(|prototype| prototype.opening == opening)
        .then_some(opening)
}

pub(super) fn acquire(
    asked: &Asked,
    ladder: &Ladder,
    prompt: &[u32],
    forms: &[u32],
    user_turn: Range<usize>,
    clauses: &[Range<usize>],
    question: Range<usize>,
) -> Option<RoleAcquisition> {
    if forms.is_empty()
        || clauses.is_empty()
        || user_turn.start > question.start
        || question.is_empty()
        || question.end >= user_turn.end
        || user_turn.end > prompt.len()
        || clauses.iter().any(|clause| {
            clause.is_empty() || clause.start < user_turn.start || clause.end > question.start
        })
    {
        return None;
    }
    let turn = asked.turn(prompt, prompt.len());
    let turn_start = prompt.len() - turn.len();
    // The ordinary held turn may clip away the user marker. Its original
    // framing remains on the prompt tape after the last assistant closure.
    let start = prompt[..user_turn.start]
        .iter()
        .rposition(|&token| token == asked.eos)
        .map_or(0, |place| place + 1);
    if start > turn_start {
        return None;
    }
    let prefix = &prompt[start..user_turn.start];
    let suffix = &prompt[question.end..];
    let query = &prompt[question.clone()];
    let [.., far, near] = *prompt else {
        return None;
    };
    let pair = ladder.pair.read(far, near)?;
    let ordered_pair = ladder.pair.address(far, near)?;
    let support = |opening| {
        (0..MAX_SLOTS).find_map(|slot| {
            (pair.pointer[slot] == opening && pair.count[slot] >= ROW_RIGHT)
                .then_some(pair.count[slot])
        })
    };
    let prototypes: Vec<_> = asked
        .seen
        .iter()
        .filter_map(|(form, &id)| {
            let (tokens, len) = whole_tokens(form)?;
            let content = tokens[..len].strip_prefix(prefix)?.strip_suffix(suffix)?;
            let opening = stored_opening(asked, id, false)?;
            if content.is_empty()
                || (asked.rows.contains_key(&HeldKey {
                    form: id,
                    history: History::default().address(),
                    tail: AT_START,
                    empty: true,
                }) && stored_opening(asked, id, true) != Some(opening))
            {
                return None;
            }
            let len = content.len();
            let mut tokens = tokens;
            tokens.copy_within(prefix.len()..prefix.len() + len, 0);
            Some(Prototype {
                form: id,
                opening,
                tokens,
                len,
            })
        })
        .collect();
    let first = prototypes.first()?.opening;
    if prototypes
        .iter()
        .all(|prototype| prototype.opening == first)
    {
        return None;
    }
    let evidence: Vec<_> = query
        .iter()
        .enumerate()
        .filter_map(|(offset, &token)| {
            let opening = distinct_opening(&prototypes, token)?;
            let in_declaration = clauses
                .iter()
                .any(|clause| prompt[clause.clone()].contains(&token));
            Some((offset, opening, in_declaration))
        })
        .collect();
    // If a query coordinate also occurs in a declaration, use that binding
    // to resolve incidental query-only cues. Conflicting bindings abstain.
    let has_binding = evidence.iter().any(|&(_, _, bound)| bound);
    let mut strongest = evidence
        .iter()
        .filter(|&&(_, _, bound)| bound || !has_binding);
    let opening = strongest.next()?.1;
    if strongest.any(|&(_, other, _)| other != opening) {
        return None;
    }
    let ordered_pair_support = support(opening)?;
    let witnesses: Vec<_> = evidence
        .into_iter()
        .filter(|&(_, witness, _)| witness == opening)
        .map(|(offset, _, _)| question.start + offset)
        .collect();
    let mut forms_with_witness = Vec::new();
    let candidate = prototypes
        .iter()
        .filter(|prototype| prototype.opening == opening)
        .filter_map(|prototype| {
            let content = prototype.content();
            let anchors = witnesses
                .iter()
                .filter(|&&address| content.contains(&prompt[address]))
                .count();
            if anchors == 0 {
                return None;
            }
            forms_with_witness.push(prototype.form);
            let pairs = query
                .windows(2)
                .filter(|pair| content.windows(2).any(|stored| stored == *pair))
                .count();
            let overlap = query.iter().filter(|word| content.contains(word)).count();
            let length = query.len().abs_diff(content.len());
            Some((prototype.form, (anchors, pairs, overlap, Reverse(length))))
        })
        .max_by_key(|&(form, fit)| (fit, Reverse(form)))?
        .0;
    forms_with_witness.sort_unstable();

    let at = asked.place(&asked.stand, prompt, prompt.len(), None);
    let initial = |forms: &[u32], empty| {
        asked
            .answer(forms, &History::default(), &at, empty, &mut false)
            .map(|(named, _, _)| named.token)
    };
    let changed_opening = [false, true]
        .into_iter()
        .any(|empty| initial(forms, empty) != Some(opening));
    let allowed = [candidate];
    if changed_opening
        && [false, true]
            .into_iter()
            .any(|empty| initial(&allowed, empty) != Some(opening))
    {
        return None;
    }

    let mut locations = clauses.iter().filter(|clause| {
        witnesses
            .iter()
            .any(|&address| prompt[(*clause).clone()].contains(&prompt[address]))
    });
    let declaration = locations.next().filter(|_| locations.next().is_none());
    Some(RoleAcquisition {
        opening_forms: if changed_opening {
            allowed.to_vec()
        } else {
            forms.to_vec()
        },
        forms: forms.to_vec(),
        declaration: declaration.cloned(),
        question,
        witnesses,
        forms_with_witness,
        acquired_form: candidate,
        opening,
        ordered_pair,
        ordered_pair_support,
        changed_opening,
    })
}

#[cfg(test)]
mod tests {
    use super::saved::Reader;
    use super::*;

    const ACTIVE: u32 = 0;
    const FIRST_FORM: u32 = 1;
    const SECOND_FORM: u32 = 2;
    const FIRST_OPENING: u32 = 20;
    const SECOND_OPENING: u32 = 21;

    fn frozen_reader() -> Result<Reader> {
        let mut asked = Asked::new(32, 0, 1);
        let forms: [&[u32]; 3] = [
            &[60, 51, 61, 62],
            &[60, 30, 41, 51, 61, 62],
            &[60, 31, 42, 51, 61, 62],
        ];
        for (id, turn) in forms.into_iter().enumerate() {
            let form = id as u32;
            let key = if form == ACTIVE {
                Form::of(turn, 1, 1)
            } else {
                Form::of(turn, 0, 0)
            };
            asked.seen.insert(key, form);
            let opening = if form == SECOND_FORM {
                SECOND_OPENING
            } else {
                FIRST_OPENING
            };
            let mut row = HeldRow::default();
            row.entry[0] = Entry::Token(opening);
            row.count[0] = ROW_RIGHT;
            asked.rows.insert(
                HeldKey {
                    form,
                    history: History::default().address(),
                    tail: AT_START,
                    empty: false,
                },
                row,
            );
        }
        let mut ladder = Ladder::new(128, 2, &[3])?;
        for _ in 0..ROW_RIGHT {
            ladder.pair.write(61, 62, None, FIRST_OPENING);
            ladder.pair.write(61, 62, None, SECOND_OPENING);
        }
        Ok(Reader {
            vocabulary: 128,
            ladder,
            asked,
        })
    }

    fn acquire_question(
        reader: &Reader,
        question: [u32; 2],
        clauses: &[Range<usize>],
    ) -> Option<RoleAcquisition> {
        let prompt = [
            0,
            1,
            60,
            41,
            80,
            50,
            42,
            81,
            50,
            question[0],
            question[1],
            51,
            61,
            62,
        ];
        acquire(
            &reader.asked,
            &reader.ladder,
            &prompt,
            &[ACTIVE],
            3..12,
            clauses,
            9..11,
        )
    }

    #[test]
    fn question_changes_opening_using_frozen_rows_and_carries_original_forms() -> Result<()> {
        let fresh = frozen_reader()?;
        let (bytes, _) = fresh.to_bytes(1);
        let loaded = Reader::from_bytes(&bytes)?;
        assert_eq!(loaded.to_bytes(1).0, bytes);
        let clauses = [3..5, 6..8];
        let first = acquire_question(&fresh, [30, 41], &clauses).unwrap();
        let second = acquire_question(&fresh, [30, 42], &clauses).unwrap();
        let replay = acquire_question(&loaded, [30, 42], &clauses).unwrap();
        assert_eq!(first.opening, FIRST_OPENING);
        assert_eq!(first.opening_forms, vec![ACTIVE]);
        assert_eq!(first.acquired_form, FIRST_FORM);
        assert_eq!(first.declaration, Some(3..5));
        assert_eq!(second.opening, SECOND_OPENING);
        assert_eq!(second.opening_forms, vec![SECOND_FORM]);
        assert_eq!(second.forms, vec![ACTIVE]);
        assert_eq!(second.declaration, Some(6..8));
        assert_eq!(second.witnesses, vec![10]);
        assert_eq!(
            serde_json::to_value(second).unwrap(),
            serde_json::to_value(replay).unwrap()
        );
        Ok(())
    }

    #[test]
    fn refuses_conflicting_bindings_and_query_only_conflict() -> Result<()> {
        let reader = frozen_reader()?;
        let clauses = [3..5, 6..8];
        assert!(acquire_question(&reader, [41, 42], &clauses).is_none());
        assert!(acquire_question(&reader, [30, 31], &clauses).is_none());
        assert!(acquire_question(&reader, [42, 31], &[3..9, 6..8])
            .unwrap()
            .declaration
            .is_none());
        Ok(())
    }
}
