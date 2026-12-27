//! Optional arbitration of live pointers using an ordered pair in the same
//! reader, with raw observations of both ordinary decode attempts.
use super::*;
use serde::Serialize;
use serde_json::{json, Value};

/// The read policy for a frozen question reader.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReaderSelection {
    #[default]
    Saved,
    PairAgreement,
    QuestionRole,
    ValueCursor,
    QuestionRoleAndCursor,
    VerifiedEntry,
    RetainedOpening,
    VerifiedEntryAndOpening,
    WrongEntry,
    WrongEntryAndOpening,
    HomeRelease(HomeActionPolicy),
    /// Controlled source choices on the frozen release-action path.
    #[cfg(feature = "home-release-dev")]
    AddressComparison {
        action: HomeActionPolicy,
        first_job: FirstJobAnchorPolicy,
        successor: RepeatSuccessorPolicy,
    },
    /// Late controls on the fixed question-anchor and generated-successor path.
    #[cfg(feature = "home-release-dev")]
    RepeatedValue {
        action: HomeActionPolicy,
        entry: RepeatValuePolicy,
        release: ThirdReleasePolicy,
    },
}

impl ReaderSelection {
    pub fn with_role(self) -> Self {
        if self.uses_role() {
            self
        } else if self.uses_cursor() {
            Self::QuestionRoleAndCursor
        } else {
            Self::QuestionRole
        }
    }

    pub fn with_cursor(self) -> Self {
        if self.uses_cursor() {
            self
        } else if self.uses_role() {
            Self::QuestionRoleAndCursor
        } else {
            Self::ValueCursor
        }
    }

    pub fn needs_turn(self) -> bool {
        self.uses_role() || self.uses_cursor()
    }

    /// Select the ordinary value-entry and retry-opening interventions.
    /// An address fault enables entry verification even when `entry` is false.
    pub fn with_home_handoff(self, entry: bool, keep_opening: bool, wrong_address: bool) -> Self {
        match (entry, keep_opening, wrong_address) {
            (_, false, true) => Self::WrongEntry,
            (_, true, true) => Self::WrongEntryAndOpening,
            (true, false, false) => Self::VerifiedEntry,
            (false, true, false) => Self::RetainedOpening,
            (true, true, false) => Self::VerifiedEntryAndOpening,
            (false, false, false) => self,
        }
    }

    fn handoff(self) -> Option<ordinary_handoff::Policy> {
        Some(match self {
            Self::VerifiedEntry => ordinary_handoff::Policy::new(true, false, false),
            Self::RetainedOpening => ordinary_handoff::Policy::new(false, true, false),
            Self::VerifiedEntryAndOpening | Self::HomeRelease(_) => {
                ordinary_handoff::Policy::new(true, true, false)
            }
            #[cfg(feature = "home-release-dev")]
            Self::AddressComparison { .. } | Self::RepeatedValue { .. } => {
                ordinary_handoff::Policy::new(true, true, false)
            }
            Self::WrongEntry => ordinary_handoff::Policy::new(true, false, true),
            Self::WrongEntryAndOpening => ordinary_handoff::Policy::new(true, true, true),
            _ => return None,
        })
    }

    /// Explicit development-only action at the combined reader's home release.
    pub fn home_action(self) -> Option<HomeActionPolicy> {
        match self {
            Self::HomeRelease(policy) => Some(policy),
            #[cfg(feature = "home-release-dev")]
            Self::AddressComparison { action, .. } | Self::RepeatedValue { action, .. } => {
                Some(action)
            }
            _ => None,
        }
    }

    fn uses_role(self) -> bool {
        matches!(self, Self::QuestionRole | Self::QuestionRoleAndCursor) || self.handoff().is_some()
    }

    fn uses_cursor(self) -> bool {
        matches!(self, Self::ValueCursor | Self::QuestionRoleAndCursor) || self.handoff().is_some()
    }
}

/// Boundaries of the current user message on the actual encoded tape. The
/// tokenizer supplies the three sentence delimiters. No fact address or
/// semantic role is a field of this input.
#[derive(Clone, Debug)]
pub struct ReaderTurn {
    pub user_content: std::ops::Range<usize>,
    pub period: u32,
    /// Question mark followed by exclamation mark.
    pub other_sentence_ends: [u32; 2],
}

impl ReaderTurn {
    fn acquire_role(
        &self,
        asked: &Asked,
        ladder: &Ladder,
        prompt: &[u32],
        forms: &[u32],
    ) -> Option<ordinary_role::RoleAcquisition> {
        let content = prompt.get(self.user_content.clone())?;
        let (&last, preceding) = content.split_last()?;
        if last != self.other_sentence_ends[0] {
            return None;
        }
        let mut declarations = Vec::new();
        let mut start = self.user_content.start;
        for (offset, &id) in preceding.iter().enumerate() {
            let end = self.user_content.start + offset;
            if id == self.period || self.other_sentence_ends.contains(&id) {
                if id == self.period && start < end {
                    declarations.push(start..end);
                }
                start = end + 1;
            }
        }
        let question = start..self.user_content.end - 1;
        if question.is_empty() {
            return None;
        }
        ordinary_role::acquire(
            asked,
            ladder,
            prompt,
            forms,
            self.user_content.clone(),
            &declarations,
            question,
        )
    }
}

/// A generated reply and its optional ordinary decode record.
#[derive(Debug)]
pub struct ReaderReply {
    pub tokens: Vec<u32>,
    pub trace: Option<Value>,
}

#[derive(Default)]
pub(super) struct Recording<'a> {
    pub selection: ReaderSelection,
    pub opening_forms: Option<&'a [u32]>,
    pub cursor_input: Option<&'a ordinary_cursor::CursorInput<'a>>,
    pub handoff: Option<&'a mut ordinary_handoff::Handoff>,
    #[cfg(feature = "home-release-dev")]
    pub home_action: Option<&'a ordinary_release::Prepared<'a>>,
    pub words: Option<&'a mut Vec<u32>>,
    pub steps: Option<&'a mut Vec<Value>>,
    #[cfg(feature = "home-release-dev")]
    pub end: Option<&'a mut Option<Value>>,
    #[cfg(feature = "home-release-dev")]
    pub repeat_end: Option<&'a mut Option<Value>>,
}

impl Asked {
    pub(super) fn reply_selected(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
        selection: ReaderSelection,
        observe: bool,
        input: (Option<&ReaderTurn>, Option<&HomeWords>),
    ) -> ReaderReply {
        if selection == ReaderSelection::Saved && !observe {
            return ReaderReply {
                tokens: self.reply(ladder, prompt, limit).0,
                trace: None,
            };
        }
        let turn = input.0;
        let native_forms = self.read_under(prompt, prompt.len());
        let acquired = turn
            .filter(|_| selection.uses_role())
            .and_then(|frame| frame.acquire_role(self, ladder, prompt, &native_forms));
        let forms = acquired
            .as_ref()
            .map_or(native_forms.as_slice(), |read| read.forms.as_slice());
        let opening_forms = acquired.as_ref().map(|read| read.opening_forms.as_slice());
        let cursor_input =
            turn.filter(|_| selection.uses_cursor())
                .map(|frame| ordinary_cursor::CursorInput {
                    user_content: frame.user_content.clone(),
                    period: frame.period,
                    other_sentence_ends: &frame.other_sentence_ends,
                });
        let mut first = Vec::new();
        let mut retry = Vec::new();
        #[cfg(feature = "home-release-dev")]
        let (mut first_end, mut retry_end) = (None, None);
        #[cfg(feature = "home-release-dev")]
        let (mut first_repeat_end, mut retry_repeat_end) = (None, None);
        let mut handoff = selection.handoff().map(ordinary_handoff::Handoff::new);
        #[cfg(feature = "home-release-dev")]
        let home_action = selection.home_action().map(|policy| {
            let prepared = ordinary_release::Prepared::new(policy, input.1);
            match selection {
                ReaderSelection::AddressComparison { successor, .. } => {
                    prepared.with_successor(successor)
                }
                ReaderSelection::RepeatedValue { entry, release, .. } => prepared
                    .with_successor(RepeatSuccessorPolicy::Generated)
                    .with_repeated_value(entry, release),
                _ => prepared,
            }
        });
        let (tokens, missed) =
            if forms.is_empty() && opening_forms.is_none_or(|forms| forms.is_empty()) {
                let reply = ladder.reply(prompt, true, self.context, self.bos, self.eos, limit);
                if observe {
                    let mut prefix = prompt.to_vec();
                    for &token in &reply {
                        let at = self.place(&self.stand, &prefix, prompt.len(), None);
                        let mut words = Vec::new();
                        no_form_words(&mut words, token);
                        first.push(json!({
                            "words": words,
                            "ladder": ladder_observation(ladder, &at),
                        }));
                        prefix.push(token);
                    }
                }
                (reply, false)
            } else {
                let (reply, _, missed) = self.generate_selected(
                    ladder,
                    forms,
                    prompt,
                    limit,
                    false,
                    Recording {
                        selection,
                        opening_forms,
                        cursor_input: cursor_input.as_ref(),
                        handoff: handoff.as_mut(),
                        #[cfg(feature = "home-release-dev")]
                        home_action: home_action.as_ref(),
                        words: None,
                        steps: observe.then_some(&mut first),
                        #[cfg(feature = "home-release-dev")]
                        end: observe.then_some(&mut first_end),
                        #[cfg(feature = "home-release-dev")]
                        repeat_end: observe.then_some(&mut first_repeat_end),
                    },
                );
                if missed {
                    if let Some(handoff) = &mut handoff {
                        handoff.begin_retry(reply);
                    }
                    let (reply, _, _) = self.generate_selected(
                        ladder,
                        forms,
                        prompt,
                        limit,
                        true,
                        Recording {
                            selection,
                            opening_forms,
                            cursor_input: cursor_input.as_ref(),
                            handoff: handoff.as_mut(),
                            #[cfg(feature = "home-release-dev")]
                            home_action: home_action.as_ref(),
                            words: None,
                            steps: observe.then_some(&mut retry),
                            #[cfg(feature = "home-release-dev")]
                            end: observe.then_some(&mut retry_end),
                            #[cfg(feature = "home-release-dev")]
                            repeat_end: observe.then_some(&mut retry_repeat_end),
                        },
                    );
                    (reply, true)
                } else {
                    (reply, false)
                }
            };
        let trace = observe.then(|| {
            let mut trace = json!({
                "schema": "uor-r4.question-reader-trace/1",
                "selection": selection,
                "reads": self.stand.reads,
                "forms": forms,
                "first": first,
                "retry": missed.then_some(retry),
            });
            if selection.uses_role() {
                trace["native_forms"] = json!(native_forms);
                trace["role_acquisition"] = json!(acquired);
            }
            if let Some(handoff) = handoff {
                trace["home_handoff"] = handoff.observation(&tokens);
            }
            #[cfg(feature = "home-release-dev")]
            if first_end.is_some() || retry_end.is_some() {
                trace["home_release_no_read"] = json!({ "first": first_end, "retry": retry_end });
            }
            #[cfg(feature = "home-release-dev")]
            if matches!(selection, ReaderSelection::RepeatedValue { .. }) {
                if first_repeat_end.is_none() {
                    let end = if tokens.last() == Some(&self.eos) {
                        "eos"
                    } else if tokens.len() == limit {
                        "limit"
                    } else {
                        "no_read"
                    };
                    first_repeat_end = Some(json!({
                        "entry": null, "release": null, "end": end, "steps": tokens.len(),
                    }));
                }
                trace["repeat_value_attempts"] = json!({
                    "first": first_repeat_end, "retry": retry_repeat_end,
                });
            }
            trace
        });
        ReaderReply { tokens, trace }
    }
}

/// Retarget a displaced pointer only when its carried query anchor, the
/// saved pair successor and one earlier physical occurrence agree.
pub(super) fn pair_agreement(ladder: &Ladder, at: &Place, named: Named) -> Option<Named> {
    let Entry::Pointer {
        back,
        ahead: 1,
        wide,
        before,
    } = named.by
    else {
        return None;
    };
    let anchor = at.start.checked_sub(1 + usize::from(back))?;
    let source = named.source?;
    if at.cursor != Some(anchor) || source == 0 || source >= anchor {
        return None;
    }
    let [.., far, near] = *at.tokens else {
        return None;
    };
    let key = at.tokens[anchor];
    if near != key || u32::from(before) != key || at.tokens[source - 1] != key {
        return None;
    }
    let row = ladder.pair.read(far, near)?;
    let mut live = row
        .count
        .iter()
        .enumerate()
        .filter(|&(_, &count)| count != 0);
    let (slot, &count) = live.next()?;
    let token = row.pointer[slot];
    if count < ROW_RIGHT || live.next().is_some() || token == named.token {
        return None;
    }
    let mut places = (at.floor + 1 + usize::from(wide)..source).filter(|&place| {
        at.tokens[place] == token
            && at.tokens[place - 1] == key
            && (!wide || at.tokens[place - 2] == at.tokens[anchor - 1])
    });
    let source = places.next()?;
    if places.next().is_some() {
        return None;
    }
    Some(Named {
        token,
        source: Some(source),
        ..named
    })
}

fn ladder_observation(ladder: &Ladder, at: &Place) -> Value {
    fn inventory(row: &Row) -> Value {
        let slots: Vec<_> = (0..MAX_SLOTS)
            .filter(|&slot| row.count[slot] != 0)
            .map(|slot| [slot as u32, row.pointer[slot], row.count[slot]])
            .collect();
        json!({ "output": row.output(), "trust": row.trust, "slots": slots })
    }
    let window = &at.tokens[at.floor..];
    let mut rows = Vec::new();
    for &order in &ladder.orders {
        if let Some(suffix) = window.len().checked_sub(order) {
            let key = Ladder::address(&window[suffix..]);
            rows.push(json!({
                "order": order,
                "key": key.map(|word| format!("{word:032x}")),
                "row": ladder.rows.get(&key).map(inventory),
            }));
        }
    }
    if let [.., far, near] = *window {
        rows.push(json!({
            "order": 2,
            "key": ladder.pair.address(far, near),
            "row": ladder.pair.read(far, near).as_ref().map(inventory),
        }));
    }
    let copy = copy_address(window).map(|source| {
        json!({
            "source": at.floor + source,
            "token": window[source],
        })
    });
    json!({ "rows": rows, "copy": copy, "token": ladder.next(window, true) })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn observe_step(
    asked: &Asked,
    ladder: &Ladder,
    forms: &[u32],
    held: Option<(Named, usize, Hit)>,
    empty: bool,
    history: &History,
    at: &Place,
    named: Named,
) -> Value {
    let mut words = Vec::new();
    step_words(&mut words, forms, held, empty, history, at, named);
    let (own, shared) = history.tails(at.ahead());
    let address = history.address();
    let branches = [
        Some(("own", address, own)),
        shared
            .filter(|_| at.stand.reads.tail_row)
            .map(|_| ("tail", ANY_HISTORY, own)),
        shared.map(|tail| ("shared", address, tail)),
    ];
    let mut rows = Vec::new();
    for is_empty in [true, false].into_iter().filter(|&branch| !branch || empty) {
        for (branch, history, tail) in branches.into_iter().flatten() {
            for &form in forms {
                let key = HeldKey {
                    form,
                    history,
                    tail,
                    empty: is_empty,
                };
                let Some(row) = asked.rows.get(&key) else {
                    continue;
                };
                let slots: Vec<_> = (0..MAX_SLOTS)
                    .filter(|&slot| row.count[slot] != 0)
                    .map(|slot| {
                        let entry = row.entry[slot];
                        let named = entry.name(at);
                        json!({
                            "slot": slot, "entry": saved::entry_fields(entry),
                            "right": row.count[slot], "wrong": row.wrong[slot],
                            "token": named.map(|read| read.token),
                            "source": named.and_then(|read| read.source),
                        })
                    })
                    .collect();
                rows.push(json!({
                    "form": form, "branch": branch, "tail": tail, "empty": is_empty,
                    "history": history.map(|word| format!("{word:032x}")), "slots": slots,
                }));
            }
        }
    }
    json!({
        "words": words,
        "held_before_agreement": held.map(|(read, _, _)| json!({
            "token": read.token, "source": read.source, "entry": saved::entry_fields(read.by),
        })),
        "agreement": held.is_some_and(|(read, _, _)| read != named),
        "held_rows": rows,
        "ladder": ladder_observation(ladder, at),
    })
}

#[cfg(test)]
mod tests {
    use super::saved::Reader;
    use super::*;

    const EARLIER: [u32; 9] = [0, 5, 9, 3, 5, 8, 3, 5, 10];
    const POINTER: Entry = Entry::Pointer {
        back: 1,
        ahead: 1,
        wide: false,
        before: 5,
    };

    fn rows() -> Result<Ladder> {
        let mut ladder = Ladder::new(64, 2, &[3])?;
        for _ in 0..ROW_RIGHT {
            ladder.pair.write(20, 5, None, 9);
        }
        Ok(ladder)
    }

    #[test]
    fn eligible_read_carries_the_earlier_address_after_reader_round_trip() -> Result<()> {
        let mut asked = Asked::new(64, 0, 1);
        asked.seen.insert(Form::of(&EARLIER, 0, 0), 0);
        let mut history = History::default();
        let mut place = |history: &History, ahead, entry| {
            let mut row = HeldRow::default();
            row.entry[0] = entry;
            row.count[0] = ROW_RIGHT;
            asked.rows.insert(
                HeldKey {
                    form: 0,
                    history: history.address(),
                    tail: history.tails(ahead).0,
                    empty: false,
                },
                row,
            );
        };
        place(&history, None, Entry::Token(20));
        history.push(20, None);
        place(
            &history,
            None,
            Entry::Pointer {
                back: 1,
                ahead: 0,
                wide: false,
                before: 0,
            },
        );
        history.push(5, Some(7));
        place(&history, Some(10), POINTER);

        let reader = Reader {
            vocabulary: 64,
            ladder: rows()?,
            asked,
        };
        let (bytes, _) = reader.to_bytes(1);
        let loaded = Reader::from_bytes(&bytes)?;
        assert_eq!(loaded.to_bytes(1).0, bytes);
        let run = |reader: &Reader, selection| reader.reply_selected(&EARLIER, 3, selection, true);
        let stock = run(&reader, ReaderSelection::Saved);
        assert_eq!(stock.tokens, reader.reply(&EARLIER, 3));
        assert_eq!(stock.tokens, vec![20, 5, 8]);
        let prior = stock.trace.unwrap();
        assert_eq!(prior["first"][2]["words"][21], 5);
        let candidate = run(&reader, ReaderSelection::PairAgreement);
        let replay = run(&loaded, ReaderSelection::PairAgreement);
        assert_eq!(candidate.tokens, vec![20, 5, 9]);
        assert_eq!(candidate.tokens, replay.tokens);
        assert_eq!(candidate.trace, replay.trace);
        let trace = candidate.trace.unwrap();
        assert_eq!(trace["first"][2]["words"][21], 2);
        assert_eq!(trace["first"][2]["held_before_agreement"]["source"], 5);
        assert_eq!(trace["first"][2]["agreement"], true);
        assert!(trace["retry"].is_null());
        Ok(())
    }

    #[test]
    fn arbitration_requires_carried_anchor_clear_pair_and_unique_earlier_occurrence() -> Result<()>
    {
        let asked = Asked::new(64, 0, 1);
        let mut ladder = rows()?;
        let mut prompt = EARLIER.to_vec();
        prompt.extend([20, 5]);
        let run = |ladder: &Ladder, tokens: &[u32], cursor| {
            let at = asked.place(&asked.stand, tokens, tokens.len() - 2, cursor);
            pair_agreement(ladder, &at, POINTER.name(&at).unwrap())
        };
        let good = run(&ladder, &prompt, Some(7)).unwrap();
        assert_eq!((good.token, good.source), (9, Some(2)));
        assert!(run(&ladder, &prompt, None).is_none());
        let ambiguous = [0, 5, 9, 3, 5, 9, 3, 5, 8, 3, 5, 10, 20, 5];
        assert!(run(&ladder, &ambiguous, Some(10)).is_none());
        prompt[2] = 7;
        assert!(run(&ladder, &prompt, Some(7)).is_none());
        prompt[2] = 9;
        ladder.pair.write(20, 5, None, 8);
        assert!(run(&ladder, &prompt, Some(7)).is_none());
        Ok(())
    }
}
