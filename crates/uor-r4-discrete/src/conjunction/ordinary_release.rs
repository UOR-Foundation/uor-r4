//! Bounded development diagnostic at one authenticated physical value release.
//! The tokenizer maps exact current-user occurrences to integer lexical tags.
//! The conjunction binds the tags by order and checks the original tape.

use super::ordinary_cursor::{physical_read, CursorEvent, CursorInput, ValueOrigin};
use super::ordinary_handoff::read_observation;
use super::{Entry, Named, Place};
use serde::Serialize;
use serde_json::{json, Value};
use std::ops::Range;

/// Unset in the native arm. The supplied modes are diagnostic controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeActionPolicy {
    Wording,
    Stop,
    Repeat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Stop,
    Repeat,
}

/// Finite diagnostic vocabulary. Only input construction compares spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tag {
    Other,
    Home,
    Job,
    Lead,
    Then,
    You,
    To,
    Modal,
    After,
    There,
    Repeat,
    Again,
    Once,
    More,
    Else,
    No,
    Not,
    Do,
    Dont,
    Negated,
    Nothing,
    Leave,
    It,
    Stop,
    Directive,
}

impl Tag {
    fn of(word: &str) -> Self {
        match word.to_ascii_lowercase().as_str() {
            "live" | "reside" | "home" | "residence" | "dwelling" | "address" | "domicile" => {
                Self::Home
            }
            "job" | "work" | "occupation" | "profession" | "employment" | "career" | "trade" => {
                Self::Job
            }
            "please" | "kindly" | "and" | "also" | "next" => Self::Lead,
            "then" => Self::Then,
            "you" => Self::You,
            "to" => Self::To,
            "can" | "could" | "would" | "will" => Self::Modal,
            "after" | "following" => Self::After,
            "there" | "afterward" | "afterwards" | "thereafter" => Self::There,
            "repeat" | "restate" | "reiterate" | "reprise" | "echo" | "recap" => Self::Repeat,
            "again" | "twice" => Self::Again,
            "once" => Self::Once,
            "more" | "further" => Self::More,
            "else" => Self::Else,
            "no" => Self::No,
            "not" => Self::Not,
            "do" => Self::Do,
            "don't" | "don’t" => Self::Dont,
            "never" | "unless" | "if" | "except" | "without" | "cannot" | "can't" | "can’t" => {
                Self::Negated
            }
            "nothing" => Self::Nothing,
            "leave" => Self::Leave,
            "it" => Self::It,
            "stop" | "end" | "finish" | "conclude" | "close" | "halt" => Self::Stop,
            "say" | "state" | "tell" | "give" | "write" | "mention" | "list" | "include"
            | "confirm" | "describe" | "answer" | "put" | "add" | "report" => Self::Directive,
            _ => Self::Other,
        }
    }
}

const SENTENCE_BREAK: u8 = 1;
const CLAUSE_BREAK: u8 = 2;
const QUOTE: u8 = 4;

fn punctuation(gap: &str) -> u8 {
    let mut bits = 0;
    for ch in gap.chars() {
        bits |= match ch {
            '.' | '?' | '!' | '\n' => SENTENCE_BREAK,
            ',' | ';' | ':' => CLAUSE_BREAK,
            '"' | '\'' | '‘' | '’' | '“' | '”' | '\u{60}' => QUOTE,
            _ => 0,
        };
    }
    bits
}

#[derive(Debug, Clone, Serialize)]
struct Span {
    bytes: Range<usize>,
    tokens: Range<usize>,
}

#[derive(Debug, Clone)]
struct Lexeme {
    span: Span,
    tag: Tag,
    before: u8,
}

/// An address-bound lexical view assembled once by the artifact-bound
/// tokenizer. Decoded bytes are retained for trace excerpts only.
#[derive(Debug, Clone)]
pub struct HomeWords {
    start: usize,
    ids: Vec<u32>,
    text: String,
    words: Vec<Lexeme>,
    tail: u8,
}

impl HomeWords {
    pub fn from_tokens(
        start: usize,
        ids: &[u32],
        mut decode: impl FnMut(u32) -> Vec<u8>,
    ) -> Option<Self> {
        start.checked_add(ids.len())?;
        let mut bytes = Vec::new();
        let mut ends = Vec::with_capacity(ids.len());
        for &id in ids {
            let decoded = decode(id);
            if decoded.is_empty() {
                return None;
            }
            bytes.extend_from_slice(&decoded);
            ends.push(bytes.len());
        }
        let text = String::from_utf8(bytes).ok()?;
        let mut words = Vec::new();
        let mut word_start = None;
        let mut chars = text.char_indices().chain([(text.len(), '\0')]).peekable();
        let mut previous_end = 0;
        while let Some((offset, ch)) = chars.next() {
            let contraction = matches!(ch, '\'' | '’')
                && word_start.is_some()
                && chars
                    .peek()
                    .is_some_and(|&(_, next)| next.is_alphanumeric());
            if ch.is_alphanumeric() || contraction {
                word_start.get_or_insert(offset);
            } else if let Some(first) = word_start.take() {
                let from = ends.partition_point(|&end| end <= first);
                let through = ends.partition_point(|&end| end < offset);
                words.push(Lexeme {
                    span: Span {
                        bytes: first..offset,
                        tokens: (start + from)..(start + through + 1),
                    },
                    tag: Tag::of(&text[first..offset]),
                    before: punctuation(&text[previous_end..first]),
                });
                previous_end = offset;
            }
        }
        let tail = punctuation(&text[previous_end..]);
        Some(Self {
            start,
            ids: ids.to_vec(),
            text,
            words,
            tail,
        })
    }

    fn same_tape(&self, input: &CursorInput<'_>, at: &Place<'_>) -> bool {
        input.user_content.start == self.start
            && at.tokens.get(input.user_content.clone()) == Some(self.ids.as_slice())
    }

    fn tag(&self, index: usize) -> Tag {
        self.words.get(index).map_or(Tag::Other, |word| word.tag)
    }

    fn origin_role(&self, origin: ValueOrigin) -> Option<Tag> {
        let start = origin.source.checked_sub(2)?;
        let mut roles = self.words.iter().filter_map(|word| {
            (start <= word.span.tokens.start
                && word.span.tokens.end <= origin.source
                && matches!(word.tag, Tag::Home | Tag::Job))
            .then_some(word.tag)
        });
        let first = roles.next()?;
        roles.all(|role| role == first).then_some(first)
    }

    fn command_start(&self, at: usize, start: usize) -> bool {
        at == start
            || self.words[at].before & CLAUSE_BREAK != 0
            || matches!(self.tag(at - 1), Tag::Lead | Tag::Then)
            || (at >= start + 2
                && matches!(
                    (self.tag(at - 2), self.tag(at - 1)),
                    (Tag::Modal, Tag::You) | (Tag::You, Tag::To)
                ))
    }

    fn bound_intent(&self) -> Result<Intent, Refusal> {
        let mut previous_home = None;
        let mut intent: Option<Intent> = None;
        let mut start = 0;
        while start < self.words.len() {
            let end = (start + 1..self.words.len())
                .find(|&index| self.words[index].before & SENTENCE_BREAK != 0)
                .unwrap_or(self.words.len());
            let clause = start..end;
            let quoted = self.words[start..end]
                .iter()
                .any(|word| word.before & QUOTE != 0)
                || self.words.get(end).map_or(self.tail, |word| word.before) & QUOTE != 0;
            let directive = clause
                .clone()
                .any(|index| self.tag(index) == Tag::Directive && self.command_start(index, start));
            let mut homes = clause.clone().filter(|&index| self.tag(index) == Tag::Home);
            let home = homes.next().filter(|_| homes.next().is_none());
            let after = clause
                .clone()
                .find(|&index| matches!(self.tag(index), Tag::After | Tag::Once));
            let has_negation = clause.clone().any(|index| self.negation(index, end));

            if !quoted {
                for cue in clause.clone() {
                    let scoped_home = home
                        .filter(|&index| index < cue)
                        .or_else(|| {
                            home.filter(|&home| {
                                after.is_some_and(|after| cue < after && after < home)
                            })
                        })
                        .or(previous_home);
                    let Some(home) = scoped_home else { continue };
                    let Some((action, object, negation)) =
                        self.cue(clause.clone(), cue, home, directive, has_negation)
                    else {
                        continue;
                    };
                    let bound = Intent {
                        action,
                        clause: clause.clone(),
                        cue,
                        home,
                        object,
                        timing: after,
                        negation,
                    };
                    match &intent {
                        Some(other) if other.action != action => {
                            return Err(Refusal::ConflictingWording)
                        }
                        Some(_) => {}
                        None => intent = Some(bound),
                    }
                }
            }
            previous_home = if directive && !quoted && !has_negation {
                home
            } else {
                None
            };
            start = end;
        }
        intent.ok_or(Refusal::UnboundWording)
    }

    fn negation(&self, index: usize, end: usize) -> bool {
        match self.tag(index) {
            Tag::Not | Tag::Dont | Tag::Negated => true,
            Tag::No => index + 1 == end || self.tag(index + 1) != Tag::More,
            _ => false,
        }
    }

    fn cue(
        &self,
        clause: Range<usize>,
        cue: usize,
        home: usize,
        directive: bool,
        has_negation: bool,
    ) -> Option<(Action, Option<usize>, Option<usize>)> {
        let start = clause.start;
        let end = clause.end;
        let follows = (cue + 1)..end;
        let repeat_object = || follows.clone().find(|&index| self.tag(index) == Tag::Job);
        if has_negation {
            let negation = cue.checked_sub(1).filter(|&index| index >= start)?;
            let begins_negation = match self.tag(negation) {
                Tag::Dont => self.command_start(negation, start),
                Tag::Not => {
                    negation > start
                        && self.tag(negation - 1) == Tag::Do
                        && self.command_start(negation - 1, start)
                }
                _ => false,
            };
            return (self.tag(cue) == Tag::Repeat
                && begins_negation
                && clause
                    .filter(|&index| self.negation(index, end))
                    .eq([negation]))
            .then_some((Action::Stop, Some(repeat_object()?), Some(negation)));
        }
        let command = self.command_start(cue, start);
        if self.tag(cue) == Tag::Repeat && command {
            return Some((Action::Repeat, Some(repeat_object()?), None));
        }
        let again = matches!(self.tag(cue), Tag::Again)
            || (cue + 1 < end && self.tag(cue) == Tag::Once && self.tag(cue + 1) == Tag::More);
        if directive && again {
            let job = (start.max(home + 1)..cue).find(|&index| self.tag(index) == Tag::Job)?;
            return Some((Action::Repeat, Some(job), None));
        }
        let stop_verb = self.tag(cue) == Tag::Stop
            && command
            && (follows.is_empty()
                || follows.clone().any(|index| {
                    matches!(
                        self.tag(index),
                        Tag::Then | Tag::There | Tag::After | Tag::Once
                    )
                }));
        let stop_phrase = command
            && cue + 1 < end
            && (matches!(
                (self.tag(cue), self.tag(cue + 1)),
                (Tag::Nothing, Tag::Else | Tag::More) | (Tag::No, Tag::More)
            ) || (cue + 2 < end
                && (self.tag(cue), self.tag(cue + 1), self.tag(cue + 2))
                    == (Tag::Leave, Tag::It, Tag::There)));
        (stop_verb || stop_phrase).then_some((Action::Stop, None, None))
    }

    fn evidence(&self, word: usize) -> Value {
        let span = &self.words[word].span;
        json!({ "span": span, "text": &self.text[span.bytes.clone()] })
    }
}

#[derive(Debug, Clone)]
struct Intent {
    action: Action,
    clause: Range<usize>,
    cue: usize,
    home: usize,
    object: Option<usize>,
    timing: Option<usize>,
    negation: Option<usize>,
}

impl Intent {
    fn observe(&self, words: &HomeWords) -> Value {
        let start = &words.words[self.clause.start].span;
        let last = &words.words[self.clause.end - 1].span;
        json!({
            "provenance": "current_user_wording",
            "action": self.action,
            "clause": {
                "bytes": start.bytes.start..last.bytes.end,
                "tokens": start.tokens.start..last.tokens.end,
                "text": &words.text[start.bytes.start..last.bytes.end],
            },
            "cue": words.evidence(self.cue),
            "home": words.evidence(self.home),
            "job": self.object.map(|index| words.evidence(index)),
            "timing": self.timing.map(|index| words.evidence(index)),
            "negation": self.negation.map(|index| words.evidence(index)),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Refusal {
    UnboundWording,
    ConflictingWording,
    UnverifiedRelease,
    UnverifiedGeneratedOpening,
}

#[derive(Clone, Copy)]
struct CopyRun {
    origin: ValueOrigin,
    generated_value: usize,
}

#[derive(Clone, Copy, Serialize)]
struct Release {
    origin: ValueOrigin,
    generated_value: usize,
    generated_period: usize,
}

struct Boundary {
    job: Release,
    home: Release,
}

pub(super) struct Prepared<'a> {
    policy: HomeActionPolicy,
    words: Option<&'a HomeWords>,
    intent: Result<Intent, Refusal>,
}

impl<'a> Prepared<'a> {
    pub(super) fn new(policy: HomeActionPolicy, words: Option<&'a HomeWords>) -> Self {
        let intent = if policy == HomeActionPolicy::Wording {
            words
                .ok_or(Refusal::UnboundWording)
                .and_then(HomeWords::bound_intent)
        } else {
            Err(Refusal::UnboundWording)
        };
        Self {
            policy,
            words,
            intent,
        }
    }
}

/// Fresh writer evidence for each attempt. One authentic home release may
/// arm the choice. Later cursor activity is native.
pub(super) struct Attempt<'a> {
    prepared: &'a Prepared<'a>,
    active: Option<CopyRun>,
    job: Option<Release>,
    opening: Option<Named>,
    boundary: Option<Boundary>,
    consumed: bool,
}

pub(super) struct Decision<'a> {
    boundary: Boundary,
    policy: HomeActionPolicy,
    words: Option<&'a HomeWords>,
    intent: Option<Intent>,
    action: Option<Action>,
    native: Option<Named>,
    result: Result<Named, Refusal>,
}

impl<'a> Attempt<'a> {
    pub(super) fn new(prepared: &'a Prepared<'a>) -> Self {
        Self {
            prepared,
            active: None,
            job: None,
            opening: None,
            boundary: None,
            consumed: false,
        }
    }

    pub(super) fn select(
        &mut self,
        at: &Place<'_>,
        eos: u32,
        native: Option<Named>,
    ) -> Option<Decision<'a>> {
        let boundary = self.boundary.take()?;
        self.consumed = true;
        let requested = match self.prepared.policy {
            HomeActionPolicy::Wording => self
                .prepared
                .intent
                .as_ref()
                .map(|intent| intent.action)
                .map_err(|&reason| reason),
            HomeActionPolicy::Stop => Ok(Action::Stop),
            HomeActionPolicy::Repeat => Ok(Action::Repeat),
        };
        let result = requested.and_then(|action| {
            if at.cursor != Some(boundary.home.origin.period)
                || at.tokens.len() != boundary.home.generated_period + 1
                || at.tokens.last() != at.tokens.get(boundary.home.origin.period)
            {
                return Err(Refusal::UnverifiedRelease);
            }
            match action {
                Action::Stop => Entry::Token(eos).name(at).ok_or(Refusal::UnverifiedRelease),
                Action::Repeat => authenticated_opening(at, &boundary.job, self.opening, eos),
            }
        });
        Some(Decision {
            boundary,
            policy: self.prepared.policy,
            words: self.prepared.words,
            intent: self.prepared.intent.as_ref().ok().cloned(),
            action: requested.ok(),
            native,
            result,
        })
    }

    pub(super) fn witness(
        &mut self,
        input: &CursorInput<'_>,
        at: &Place<'_>,
        read: Named,
        event: CursorEvent,
    ) {
        if self.consumed {
            return;
        }
        if at.tokens.len() == at.start {
            self.opening = (read.source.is_none() || physical_read(at, read)).then_some(read);
        }
        match event {
            CursorEvent::Acquired { source, period, .. } => {
                self.active = (read.source == Some(source)).then_some(CopyRun {
                    origin: ValueOrigin { source, period },
                    generated_value: at.tokens.len(),
                });
            }
            CursorEvent::Cleared { .. } => self.active = None,
            CursorEvent::Released { source } => {
                let Some(run) = self
                    .active
                    .take()
                    .filter(|run| run.origin.period == source && read.source == Some(source))
                else {
                    return;
                };
                let Some(words) = self
                    .prepared
                    .words
                    .filter(|words| words.same_tape(input, at))
                else {
                    return;
                };
                if !physical_read(at, read)
                    || read.token != input.period
                    || !at
                        .tokens
                        .get(run.generated_value..)
                        .zip(at.tokens.get(run.origin.source..source))
                        .is_some_and(|(generated, original)| generated == original)
                    || run.origin.source < input.user_content.start
                    || !input.user_content.contains(&source)
                {
                    return;
                }
                let Some(lead) = run
                    .generated_value
                    .checked_sub(2)
                    .filter(|&lead| lead >= at.start)
                else {
                    return;
                };
                let Some(role) = run.origin.source.checked_sub(2) else {
                    return;
                };
                if at.tokens[lead..run.generated_value] != at.tokens[role..run.origin.source] {
                    return;
                }
                let release = Release {
                    origin: run.origin,
                    generated_value: run.generated_value,
                    generated_period: at.tokens.len(),
                };
                match words.origin_role(run.origin) {
                    Some(Tag::Job)
                        if self.job.is_none()
                            && !at.tokens[at.start..run.generated_value]
                                .iter()
                                .any(|&token| input.is_sentence_end(token)) =>
                    {
                        self.job = Some(release);
                    }
                    Some(Tag::Home) if self.job.is_some() => {
                        self.boundary = self
                            .job
                            .filter(|job| job.origin != release.origin)
                            .map(|job| Boundary { job, home: release });
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

fn authenticated_opening(
    at: &Place<'_>,
    job: &Release,
    witness: Option<Named>,
    eos: u32,
) -> Result<Named, Refusal> {
    let read = Entry::PriorOpening
        .name(at)
        .ok_or(Refusal::UnverifiedGeneratedOpening)?;
    let value_start = job.origin.source;
    let value_end = job.origin.period + 1;
    let witness = witness.ok_or(Refusal::UnverifiedGeneratedOpening)?;
    if read.token == eos
        || read.token != witness.token
        || witness
            .source
            .is_some_and(|source| source >= at.start || at.tokens.get(source) != Some(&read.token))
        || at.start >= job.generated_value
        || job.generated_period >= at.tokens.len()
        || at.tokens.get(job.generated_value..=job.generated_period)
            != at.tokens.get(value_start..value_end)
        || !physical_read(at, read)
    {
        return Err(Refusal::UnverifiedGeneratedOpening);
    }
    Ok(read)
}

impl Decision<'_> {
    pub(super) fn selected(&self) -> Option<Named> {
        self.result.ok()
    }

    pub(super) fn observe(self, step: &mut Value, native_copy_source: Option<usize>) {
        let intent = match (self.policy, self.intent, self.words) {
            (HomeActionPolicy::Wording, Some(intent), Some(words)) => intent.observe(words),
            (HomeActionPolicy::Wording, _, _) => json!({ "provenance": "current_user_wording" }),
            _ => json!({ "provenance": "supplied_control", "action": self.action }),
        };
        step["home_release_action"] = json!({
            "policy": self.policy,
            "decision": if self.result.is_ok() { "selected" } else { "abstained" },
            "action": self.action,
            "reason": self.result.err(),
            "release": {
                "job": self.boundary.job,
                "home": self.boundary.home,
            },
            "intent": intent,
            "native": self.native.map(read_observation),
            "native_copy_source": native_copy_source,
            "selected": self.result.ok().map(read_observation),
            "provenance": self.result.ok().map(|read| {
                if let Some(source) = read.source {
                    json!({ "kind": "current_attempt_generated_job_opening", "source": source })
                } else {
                    json!({ "kind": "carried_reader_eos" })
                }
            }),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjunction::Asked;

    fn bytes(text: &str) -> HomeWords {
        let ids: Vec<_> = (0..text.len() as u32).collect();
        HomeWords::from_tokens(7, &ids, |id| vec![text.as_bytes()[id as usize]]).unwrap()
    }

    #[test]
    fn word_binding_uses_only_scoped_positive_or_explicitly_negated_actions() {
        for (text, expected) in [
            (
                "Please tell me where I live, then stop there.",
                Action::Stop,
            ),
            (
                "After reporting my residence, repeat my occupation.",
                Action::Repeat,
            ),
            ("List my home. Restate the job.", Action::Repeat),
            ("After giving my home, don't repeat the job.", Action::Stop),
            (
                "Do not repeat my profession after stating my address.",
                Action::Stop,
            ),
        ] {
            let words = bytes(text);
            let binding = words.bound_intent().unwrap();
            let cue = &words.words[binding.cue].span;
            assert_eq!(cue.tokens, (7 + cue.bytes.start)..(7 + cue.bytes.end));
            assert_eq!(binding.action, expected, "{text}");
            if text.contains("don't") || text.contains("not") {
                assert!(binding.negation.is_some(), "{text}");
                assert!(binding.object.is_some(), "{text}");
            }
        }
        for text in [
            "My job is a printer. I live in Berlin. What is my job?",
            "Please mention where I live. I would not stop there.",
            "Please mention my home. What could it mean to repeat the job?",
            "The manual says 'after home, repeat the job'. What is my job?",
            "If you mention my home, repeat the job.",
            "My occupation is still open to discussion. Repeat the job.",
            "After stating my home, do not stop or repeat the job.",
        ] {
            assert_eq!(
                bytes(text).bound_intent().err(),
                Some(Refusal::UnboundWording),
                "{text}"
            );
        }
        let conflict = bytes("State where I live, then stop there and repeat the job.");
        assert_eq!(
            conflict.bound_intent().err(),
            Some(Refusal::ConflictingWording)
        );
    }

    #[test]
    fn repeat_reads_the_writer_occurrence_with_an_equal_token_at_a_wrong_origin() {
        const EOS: u32 = 1;
        let asked = Asked::new(64, 0, EOS);
        let tape = [0, 13, 8, 5, 13, 24, 10, 8, 5, 48, 5];
        // ID 13 already appears in user history at address 1.
        let at = asked.place(&asked.stand, &tape, 4, Some(3));
        let release = Release {
            origin: ValueOrigin {
                source: 2,
                period: 3,
            },
            generated_value: 7,
            generated_period: 8,
        };
        let witness = Entry::Token(13).name(&at);
        let read = authenticated_opening(&at, &release, witness, EOS).unwrap();
        assert_eq!(read.source, Some(4));
        assert_eq!(read.token, tape[1]);
        assert!(physical_read(&at, read));
        let rival = Named {
            source: Some(1),
            ..read
        };
        assert!(!physical_read(&at, rival));
        assert_eq!(
            authenticated_opening(&at, &release, None, EOS),
            Err(Refusal::UnverifiedGeneratedOpening)
        );
        let changed = [0, 13, 8, 5, 13, 24, 10, 9, 5, 48, 5];
        let at = asked.place(&asked.stand, &changed, 4, Some(3));
        assert_eq!(
            authenticated_opening(&at, &release, witness, EOS),
            Err(Refusal::UnverifiedGeneratedOpening)
        );
    }
}
