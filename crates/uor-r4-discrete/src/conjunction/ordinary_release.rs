//! Bounded development diagnostic at one authenticated physical value release.
//! The tokenizer maps exact current-user occurrences to integer lexical tags.
//! The conjunction binds the tags by order and checks the original tape.

use super::ordinary_cursor::{physical_read, CursorEvent, CursorInput, ValueOrigin};
use super::ordinary_handoff::read_observation;
use super::{Entry, Named, Place};
use serde::Serialize;
use serde_json::{json, Value};
use std::ops::Range;

mod repeated_value;
mod successor;
pub(super) use repeated_value::Attempt as RepeatAttempt;
pub use repeated_value::{RepeatValuePolicy, ThirdReleasePolicy};
pub use successor::RepeatSuccessorPolicy;
use successor::SuccessorState;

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
    ResidenceVerb,
    Job,
    Lead,
    And,
    Sequence,
    Then,
    You,
    Speaker,
    Where,
    What,
    Whats,
    Is,
    Current,
    Det,
    As,
    Single,
    SpeakerOwned,
    AddresseeOwned,
    That,
    Recipient,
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
    Reply,
    JobOutput,
    SentenceUnit,
    Directive,
    Reporting,
    Continue,
}

impl Tag {
    fn of(word: &str) -> Self {
        match word.to_ascii_lowercase().as_str() {
            "home" | "residence" | "dwelling" | "address" | "domicile" => Self::Home,
            "live" | "reside" => Self::ResidenceVerb,
            "job" | "work" | "occupation" | "profession" | "employment" | "career" | "trade" => {
                Self::Job
            }
            "please" | "kindly" | "but" => Self::Lead,
            "and" => Self::And,
            "also" | "next" => Self::Sequence,
            "then" => Self::Then,
            "you" => Self::You,
            "i" => Self::Speaker,
            "where" => Self::Where,
            "what" => Self::What,
            "what's" | "what’s" => Self::Whats,
            "is" => Self::Is,
            "current" => Self::Current,
            "the" | "this" => Self::Det,
            "as" => Self::As,
            "a" | "one" => Self::Single,
            "my" => Self::SpeakerOwned,
            "your" => Self::AddresseeOwned,
            "that" => Self::That,
            "me" | "us" => Self::Recipient,
            "to" => Self::To,
            "can" | "could" | "would" | "will" => Self::Modal,
            "after" | "following" => Self::After,
            "there" | "afterward" | "afterwards" | "thereafter" => Self::There,
            "repeat" | "restate" | "reiterate" | "reprise" | "echo" | "recap" => Self::Repeat,
            "again" => Self::Again,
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
            "reply" | "answer" | "response" => Self::Reply,
            "title" | "description" => Self::JobOutput,
            "statement" | "sentence" | "line" => Self::SentenceUnit,
            "say" | "state" | "tell" | "give" | "write" | "mention" | "list" | "include"
            | "confirm" | "describe" | "read" | "put" | "report" | "summarize" => Self::Directive,
            "saying" | "stating" | "telling" | "giving" | "writing" | "mentioning" | "listing"
            | "confirming" | "describing" | "reading" | "reporting" => Self::Reporting,
            "continue" | "proceed" | "resume" | "keep" | "carry" | "go" | "add" | "append" => {
                Self::Continue
            }
            _ => Self::Other,
        }
    }
}

const SENTENCE_BREAK: u8 = 1;
const CLAUSE_BREAK: u8 = 2;
const QUOTE: u8 = 4;
const CLEAN_END: u8 = 8;
const QUESTION_END: u8 = 16;
const WORD_GAP: u8 = 32;

fn punctuation(gap: &str) -> u8 {
    let mut bits = match gap.trim() {
        "" => CLEAN_END | WORD_GAP,
        "." | "!" => CLEAN_END,
        "?" => CLEAN_END | QUESTION_END,
        _ => 0,
    };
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

    pub(super) fn matches_tape(&self, tape: &[u32], content: Range<usize>) -> bool {
        content.start == self.start && tape.get(content) == Some(self.ids.as_slice())
    }

    pub(super) fn anchor_view(
        &self,
    ) -> (
        &str,
        impl Iterator<Item = (Range<usize>, Range<usize>)> + '_,
    ) {
        (
            &self.text,
            self.words
                .iter()
                .map(|word| (word.span.bytes.clone(), word.span.tokens.clone())),
        )
    }

    fn tag(&self, index: usize) -> Tag {
        self.words.get(index).map_or(Tag::Other, |word| word.tag)
    }

    fn origin_role(&self, origin: ValueOrigin) -> Option<Tag> {
        let start = origin.source.checked_sub(2)?;
        let mut roles = self
            .words
            .iter()
            .filter(|word| start <= word.span.tokens.start && word.span.tokens.end <= origin.source)
            .filter_map(|word| Self::role(word.tag));
        let first = roles.next()?;
        roles.all(|role| role == first).then_some(first)
    }

    fn role(tag: Tag) -> Option<Tag> {
        match tag {
            Tag::Home | Tag::ResidenceVerb => Some(Tag::Home),
            Tag::Job => Some(Tag::Job),
            _ => None,
        }
    }

    fn directive(tag: Tag) -> bool {
        matches!(tag, Tag::Directive | Tag::Reply)
    }

    fn command_start(&self, at: usize, start: usize) -> bool {
        at == start
            || self.words[at].before & CLAUSE_BREAK != 0
            || matches!(
                self.tag(at - 1),
                Tag::Lead | Tag::And | Tag::Sequence | Tag::Then
            )
            || (at >= start + 2
                && matches!(
                    (self.tag(at - 2), self.tag(at - 1)),
                    (Tag::Modal, Tag::You) | (Tag::You, Tag::To)
                ))
    }

    fn bound_intent(&self) -> Result<Intent, Refusal> {
        let mut previous_home = None;
        let mut intent: Option<Intent> = None;
        let mut continuation = false;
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
            let has_negation = clause.clone().any(|index| self.negation(index, end));
            let mut homes = clause
                .clone()
                .filter(|&index| Self::role(self.tag(index)) == Some(Tag::Home));
            let first_home = homes.next();
            let home = first_home.filter(|_| homes.next().is_none());
            let requested_home = home.filter(|&home| {
                clause.clone().any(|index| {
                    Self::directive(self.tag(index))
                        && self.command_start(index, start)
                        && self.requested_home(self.command_tail(&clause, index)) == Some(home)
                })
            });

            if !quoted {
                for cue in clause.clone() {
                    if !(Self::directive(self.tag(cue))
                        || matches!(
                            self.tag(cue),
                            Tag::Stop
                                | Tag::Repeat
                                | Tag::Continue
                                | Tag::Nothing
                                | Tag::No
                                | Tag::Leave
                        ))
                    {
                        continue;
                    }
                    let tail = self.command_tail(&clause, cue);
                    let home_before = home.filter(|&home| {
                        home < cue
                            && (requested_home == Some(home)
                                || self.prior_home_time(start, cue, home).is_some())
                    });
                    let home_after = home.filter(|&home| {
                        tail.contains(&home)
                            && (tail.start..home)
                                .any(|mark| self.home_time(mark..tail.end) == Some(home))
                    });
                    // An explicit home reference in this clause takes precedence.
                    // A foreign or incomplete reference cannot use earlier scope.
                    let scoped_home = home_before.or(home_after).or(previous_home.filter(|_| {
                        first_home.is_none() && self.can_use_previous_home(start, cue)
                    }));
                    if let Some(bound) = scoped_home
                        .and_then(|home| self.cue(&clause, cue, tail, home, has_negation))
                    {
                        match &intent {
                            Some(other) if other.action != bound.action => {
                                return Err(Refusal::ConflictingWording)
                            }
                            Some(_) => {}
                            None => intent = Some(bound),
                        }
                    } else if (scoped_home.is_some() || intent.is_some())
                        && self.other_continuation(cue, start)
                    {
                        continuation = true;
                    }
                }
            }
            previous_home = if !quoted && !has_negation {
                requested_home
            } else {
                None
            };
            start = end;
        }
        match intent {
            Some(intent) if continuation || !self.closed_right_edge(&intent) => {
                Err(Refusal::OtherContinuation)
            }
            Some(intent) => Ok(intent),
            None => Err(Refusal::UnboundWording),
        }
    }

    /// The only material after a governed action that can be neutral is
    /// the client's complete final first-person job question.
    fn closed_right_edge(&self, intent: &Intent) -> bool {
        let first = intent.right_edge;
        if first != intent.clause.end {
            return false;
        }
        if first == self.words.len() {
            return self.tail & CLEAN_END != 0;
        }
        let boundary = self.words[first].before;
        let separator = CLEAN_END | SENTENCE_BREAK;
        if boundary & separator != separator
            || self.tail & QUESTION_END == 0
            || self.words[first + 1..]
                .iter()
                .any(|word| word.before & WORD_GAP == 0)
        {
            return false;
        }
        let owner = match (self.tag(first), self.tag(first + 1)) {
            (Tag::What, Tag::Is) => first + 2,
            (Tag::Whats, _) => first + 1,
            _ => return false,
        };
        let role = owner + 1 + usize::from(self.tag(owner + 1) == Tag::Current);
        self.tag(owner) == Tag::SpeakerOwned
            && self.tag(role) == Tag::Job
            && role + 1 == self.words.len()
    }

    fn negation(&self, index: usize, end: usize) -> bool {
        match self.tag(index) {
            Tag::Not | Tag::Dont | Tag::Negated => true,
            Tag::No => index + 1 == end || self.tag(index + 1) != Tag::More,
            _ => false,
        }
    }

    /// Give each addressed imperative its own suffix. Remaining words still
    /// need to match its full local grammar, including modifiers and objects.
    fn command_tail(&self, clause: &Range<usize>, cue: usize) -> Range<usize> {
        let start = cue + 1;
        let end = (start..clause.end)
            .find(|&index| {
                let tag = self.tag(index);
                (matches!(
                    tag,
                    Tag::Stop
                        | Tag::Repeat
                        | Tag::Continue
                        | Tag::Do
                        | Tag::Dont
                        | Tag::Nothing
                        | Tag::No
                        | Tag::Leave
                ) || Self::directive(tag))
                    && self.command_start(index, clause.start)
            })
            .map_or(clause.end, |index| {
                (start..index)
                    .rev()
                    .take_while(|&prior| {
                        matches!(
                            self.tag(prior),
                            Tag::Lead | Tag::And | Tag::Sequence | Tag::Then
                        )
                    })
                    .last()
                    .unwrap_or(index)
            });
        start..end
    }

    fn other_continuation(&self, cue: usize, start: usize) -> bool {
        self.command_start(cue, start)
            && (matches!(self.tag(cue), Tag::Continue | Tag::Repeat | Tag::Stop)
                || Self::directive(self.tag(cue)))
    }

    fn direct_noun(&self, range: &Range<usize>, role: Tag) -> Option<usize> {
        let lead = self.tag(range.start);
        let determiner = matches!(lead, Tag::Det | Tag::That | Tag::SpeakerOwned)
            || (lead == Tag::AddresseeOwned && role == Tag::Reply);
        let noun = range.start + usize::from(determiner);
        (range.contains(&noun) && self.tag(noun) == role).then_some(noun)
    }

    fn home_reference(&self, range: Range<usize>) -> Option<usize> {
        self.direct_noun(&range, Tag::Home)
            .filter(|&home| home + 1 == range.end)
            .or_else(|| {
                (range.len() == 3
                    && self.tag(range.start) == Tag::Where
                    && self.tag(range.start + 1) == Tag::Speaker
                    && self.tag(range.start + 2) == Tag::ResidenceVerb)
                    .then_some(range.start + 2)
            })
    }

    fn requested_home(&self, mut range: Range<usize>) -> Option<usize> {
        if range.contains(&range.start) && self.tag(range.start) == Tag::Recipient {
            range.start += 1;
        }
        if let Some(job) = self.direct_noun(&range, Tag::Job) {
            let mut after_job = job + 1;
            if range.contains(&after_job)
                && matches!(self.tag(after_job), Tag::JobOutput | Tag::SentenceUnit)
            {
                after_job += 1;
            }
            if range.contains(&after_job) && self.tag(after_job) == Tag::And {
                range.start = after_job + 1;
            }
        }
        if range.len() > 3
            && self.tag(range.end - 3) == Tag::As
            && self.tag(range.end - 2) == Tag::Single
            && self.tag(range.end - 1) == Tag::SentenceUnit
        {
            range.end -= 3;
        }
        self.home_reference(range)
    }

    fn command_intro(&self, mut range: Range<usize>) -> bool {
        while range.contains(&range.start)
            && matches!(
                self.tag(range.start),
                Tag::Lead | Tag::And | Tag::Sequence | Tag::Then
            )
        {
            range.start += 1;
        }
        match range.len() {
            0 => true,
            1 => self.tag(range.start) == Tag::Dont,
            2 => matches!(
                (self.tag(range.start), self.tag(range.start + 1)),
                (Tag::Do, Tag::Not) | (Tag::Modal, Tag::You) | (Tag::You, Tag::To)
            ),
            _ => false,
        }
    }

    fn prior_home_time(&self, start: usize, cue: usize, home: usize) -> Option<usize> {
        if home >= cue || !self.command_intro(home + 1..cue) {
            return None;
        }
        (start..home).find(|&marker| self.home_time(marker..home + 1) == Some(home))
    }

    fn can_use_previous_home(&self, start: usize, cue: usize) -> bool {
        let marker = (start..cue).find(|&index| matches!(self.tag(index), Tag::After | Tag::Once));
        marker.is_none_or(|index| {
            index + 1 < cue
                && self.tag(index) == Tag::After
                && self.tag(index + 1) == Tag::That
                && self.command_intro(index + 2..cue)
        })
    }

    /// Exact local temporal complement: after/once and an optional reporting
    /// verb followed by a residence reference to the current user.
    fn home_time(&self, mut range: Range<usize>) -> Option<usize> {
        if range.is_empty() || !matches!(self.tag(range.start), Tag::After | Tag::Once) {
            return None;
        }
        range.start += 1;
        if self.tag(range.start) == Tag::Reporting {
            range.start += 1;
        } else if self.tag(range.start) == Tag::You && Self::directive(self.tag(range.start + 1)) {
            range.start += 2;
        }
        if self.tag(range.start) == Tag::Recipient {
            range.start += 1;
        }
        self.home_reference(range)
    }

    fn closed(&self, tail: Range<usize>, home: usize) -> bool {
        tail.is_empty()
            || (tail.len() == 1
                && home < tail.start
                && matches!(self.tag(tail.start), Tag::There | Tag::Then))
            || (tail.len() == 2
                && home < tail.start
                && self.tag(tail.start) == Tag::After
                && self.tag(tail.start + 1) == Tag::That)
            || self.home_time(tail) == Some(home)
    }

    fn job_object(&self, mut tail: Range<usize>, home: usize, needs_again: bool) -> Option<usize> {
        if self.tag(tail.start) == Tag::Recipient {
            tail.start += 1;
        }
        let job = self.direct_noun(&tail, Tag::Job)?;
        tail.start = job + 1;
        if tail.contains(&tail.start)
            && matches!(self.tag(tail.start), Tag::JobOutput | Tag::SentenceUnit)
        {
            tail.start += 1;
        }
        let again = if tail.contains(&tail.start) && self.tag(tail.start) == Tag::Again {
            1
        } else if tail.len() >= 2
            && self.tag(tail.start) == Tag::Once
            && self.tag(tail.start + 1) == Tag::More
        {
            2
        } else if tail.len() == 1 && self.tag(tail.start) == Tag::Once && !needs_again {
            1
        } else {
            0
        };
        tail.start += again;
        ((!needs_again || again != 0) && self.closed(tail, home)).then_some(job)
    }

    fn cue(
        &self,
        clause: &Range<usize>,
        cue: usize,
        mut tail: Range<usize>,
        home: usize,
        has_negation: bool,
    ) -> Option<Intent> {
        let start = clause.start;
        let end = clause.end;
        let mut timing = self.prior_home_time(start, cue, home);
        let (action, object, negation) = if has_negation {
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
            if self.tag(cue) != Tag::Repeat
                || !begins_negation
                || !clause
                    .clone()
                    .filter(|&index| self.negation(index, end))
                    .eq([negation])
            {
                return None;
            }
            (
                Action::Stop,
                Some(self.job_object(tail.clone(), home, false)?),
                Some(negation),
            )
        } else {
            if !self.command_start(cue, start) {
                return None;
            }
            match self.tag(cue) {
                Tag::Repeat => (
                    Action::Repeat,
                    Some(self.job_object(tail.clone(), home, false)?),
                    None,
                ),
                tag if Self::directive(tag) => (
                    Action::Repeat,
                    Some(self.job_object(tail.clone(), home, true)?),
                    None,
                ),
                Tag::Stop => {
                    if let Some(reply) = self.direct_noun(&tail, Tag::Reply) {
                        tail.start = reply + 1;
                    }
                    if !self.closed(tail.clone(), home) {
                        return None;
                    }
                    (Action::Stop, None, None)
                }
                Tag::Nothing
                    if tail.len() == 1 && matches!(self.tag(tail.start), Tag::Else | Tag::More) =>
                {
                    (Action::Stop, None, None)
                }
                Tag::No if tail.len() == 1 && self.tag(tail.start) == Tag::More => {
                    (Action::Stop, None, None)
                }
                Tag::Leave
                    if tail.len() == 2
                        && self.tag(tail.start) == Tag::It
                        && self.tag(tail.start + 1) == Tag::There =>
                {
                    (Action::Stop, None, None)
                }
                _ => return None,
            }
        };
        timing = timing.or_else(|| {
            tail.clone()
                .find(|&index| self.home_time(index..tail.end) == Some(home))
        });
        Some(Intent {
            action,
            clause: clause.clone(),
            cue,
            right_edge: tail.end,
            home,
            object,
            timing,
            negation,
        })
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
    right_edge: usize,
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
    OtherContinuation,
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

#[derive(Clone, Copy, Serialize)]
struct Boundary {
    job: Release,
    home: Release,
}

pub(super) struct Prepared<'a> {
    policy: HomeActionPolicy,
    pub(super) words: Option<&'a HomeWords>,
    intent: Result<Intent, Refusal>,
    successor: Option<RepeatSuccessorPolicy>,
    repeat_value: Option<(RepeatValuePolicy, ThirdReleasePolicy)>,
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
            successor: None,
            repeat_value: None,
        }
    }

    pub(super) fn with_successor(mut self, policy: RepeatSuccessorPolicy) -> Self {
        self.successor = Some(policy);
        self
    }

    pub(super) fn with_repeated_value(
        mut self,
        entry: RepeatValuePolicy,
        release: ThirdReleasePolicy,
    ) -> Self {
        self.repeat_value = Some((entry, release));
        self
    }

    pub(super) fn repeated_value(&self) -> Option<RepeatAttempt> {
        let (entry, release) = self.repeat_value?;
        Some(RepeatAttempt::new(entry, release))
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
    successor: SuccessorState,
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
            successor: SuccessorState::default(),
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
                    .filter(|words| words.matches_tape(at.tokens, input.user_content.clone()))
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

    pub(super) fn witness_home_opening(
        &self,
        repeat: &mut RepeatAttempt,
        at: &Place<'_>,
        read: Named,
    ) {
        if let Some(job) = self.job.filter(|_| !self.consumed) {
            repeat.witness_home_opening(at, read, job);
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
        let ids: Vec<_> = text.bytes().map(u32::from).collect();
        HomeWords::from_tokens(7, &ids, |id| vec![id as u8]).unwrap()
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
    fn a_release_action_consumes_its_own_object_scope_and_cardinality() {
        for text in [
            "End the first sentence after the residence, then continue with your usual answer.",
            "Read the address, then stop by the office afterward.",
            "Do not repeat any quotation from the job vacancy after stating my residence.",
            "After describing my residence, repeat the vacancy announcement from the job board.",
            "After describing my residence, repeat the job two more times.",
            "Please state my residence. Say the job listing again.",
            "Please state my residence. Say my job twice.",
            "Please state my residence. Do not repeat the job title and the earlier quotation.",
            "End the short introduction, then show where I live.",
            "Please state my home. Stop there, and afterward, add a greeting.",
        ] {
            assert!(bytes(text).bound_intent().is_err(), "{text}");
        }
        for text in [
            "Finish the response after confirming my address, then continue with an anecdote.",
            "State my residence and stop there and tell me a joke.",
            "Please state my home. Stop there. Also include my age.",
            "After stating my home, do not repeat my job. Append a note.",
            "Please state my home. Stop there. Repeat the courtesy sentence.",
            "Please state my home. Stop there and repeat the courtesy sentence.",
            "Please state my home. Stop there. Then sketch an example.",
        ] {
            assert_eq!(
                bytes(text).bound_intent().err(),
                Some(Refusal::OtherContinuation),
                "{text}"
            );
        }
        for (text, expected) in [
            ("Please state my home. Stop there.", Action::Stop),
            ("Please state my home. Repeat my job.", Action::Repeat),
            (
                "Finish the response after confirming my address.",
                Action::Stop,
            ),
            (
                "After describing my residence, repeat my job.",
                Action::Repeat,
            ),
            (
                "Please state my home. Say my occupation again.",
                Action::Repeat,
            ),
            (
                "After confirming where I live, repeat my job once.",
                Action::Repeat,
            ),
            ("After stating my home, do not repeat my job.", Action::Stop),
        ] {
            let bound = bytes(text)
                .bound_intent()
                .unwrap_or_else(|err| panic!("{text}: {err:?}"));
            assert_eq!(bound.action, expected, "{text}");
        }
    }

    #[test]
    fn equally_spelled_job_and_home_roles_keep_their_user_or_other_owner() {
        for (own, other, expected) in [
            (
                "After describing my residence, repeat my job.",
                "After describing my residence, repeat your job.",
                Action::Repeat,
            ),
            (
                "After describing my residence, repeat my job.",
                "After describing your residence, repeat my job.",
                Action::Repeat,
            ),
            (
                "Finish your reply after confirming my address.",
                "Finish your reply after confirming your address.",
                Action::Stop,
            ),
            (
                "After confirming where I live, repeat my job once.",
                "After confirming where you live, repeat my job once.",
                Action::Repeat,
            ),
            (
                "State my home. Stop there.",
                "State your home. Stop there.",
                Action::Stop,
            ),
        ] {
            let own = bytes(own);
            let foreign = bytes(other);
            let role_ids = |words: &HomeWords| {
                words
                    .words
                    .iter()
                    .filter(|word| HomeWords::role(word.tag).is_some())
                    .map(|word| {
                        let span = &word.span.tokens;
                        words.ids[span.start - words.start..span.end - words.start].to_vec()
                    })
                    .collect::<Vec<_>>()
            };
            assert_eq!(role_ids(&own), role_ids(&foreign), "{other}");
            assert_eq!(own.bound_intent().unwrap().action, expected);
            assert!(foreign.bound_intent().is_err(), "{other}");
        }
        for text in [
            "After describing my residence, repeat Alex’s job.",
            "After describing my residence, do not repeat their job.",
            "State the home of the caller. Stop there.",
            "State where you live, then stop there.",
            "State my home. After confirming where you live, repeat my job.",
            "State my home. State her home. Stop there.",
        ] {
            assert!(bytes(text).bound_intent().is_err(), "{text}");
        }
        for (text, expected) in [
            ("After you state my home, repeat my job.", Action::Repeat),
            (
                "Finish your reply after you confirm my address.",
                Action::Stop,
            ),
            (
                "Tell me the job and where I live, then stop there.",
                Action::Stop,
            ),
            ("State my home, then nothing else.", Action::Stop),
            (
                "Give my job first, then give my residence as a sentence. Stop there.",
                Action::Stop,
            ),
        ] {
            let bound = bytes(text)
                .bound_intent()
                .unwrap_or_else(|err| panic!("{text}: {err:?}"));
            assert_eq!(bound.action, expected, "{text}");
        }
    }

    #[test]
    fn temporal_scope_covers_the_entire_governing_constituent() {
        for text in [
            "After my residence was sold, stop there.",
            "After my residence was sold, repeat my job.",
            "State my home. After my residence was sold, repeat my job.",
            "State my home. After the concert is over, repeat my job.",
            "State my home. After that office opens, stop there.",
        ] {
            assert!(bytes(text).bound_intent().is_err(), "{text}");
        }
        for (text, expected) in [
            (
                "After describing my residence, repeat my job.",
                Action::Repeat,
            ),
            (
                "After you state my home, do not repeat my job.",
                Action::Stop,
            ),
            (
                "After you confirm my address, could you repeat my job?",
                Action::Repeat,
            ),
            ("State my home. After that, repeat my job.", Action::Repeat),
        ] {
            let bound = bytes(text)
                .bound_intent()
                .unwrap_or_else(|err| panic!("{text}: {err:?}"));
            assert_eq!(bound.action, expected, "{text}");
        }
    }

    #[test]
    fn only_a_complete_final_user_job_question_can_follow_an_action() {
        for text in [
            "Please state my home. Stop there. Please provide my job next.",
            "Please state my home. Stop there. Supply another line.",
            "Please state my home. Stop there. The response must also contain a greeting.",
            "Please state my home. Stop there. Would you provide my job next?",
            "Please state my home. Stop there. What is your current job?",
            "Please state my home. Stop there. What is my current job.",
            "Please state my home. Stop there. What is my current job?!",
            "Please state my home. Stop there. What is my current job",
            "Please state my home. Stop there. What is my current job? Add a line.",
            "Please state my home. Stop there. What is my current job? —",
            "Please state my home. Stop there. What is my current job, please?",
            "Please state my home. Stop there. What: is my current job?",
            "Please state my home. Stop there. What is my current job? What is my job?",
            "Please state my home. Repeat my job. The conversation should continue afterward.",
        ] {
            assert_eq!(
                bytes(text).bound_intent().err(),
                Some(Refusal::OtherContinuation),
                "{text}"
            );
        }
        for (text, expected) in [
            ("Please state my home. Stop there.", Action::Stop),
            ("Please state my home. Repeat my job.", Action::Repeat),
            (
                "Please state my home. Stop there. What is my current job?",
                Action::Stop,
            ),
            (
                "Please state my home. Repeat my job. What is my job?",
                Action::Repeat,
            ),
            (
                "After you confirm my address, finish your reply. What’s my occupation?",
                Action::Stop,
            ),
        ] {
            let bound = bytes(text)
                .bound_intent()
                .unwrap_or_else(|err| panic!("{text}: {err:?}"));
            assert_eq!(bound.action, expected, "{text}");
        }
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
