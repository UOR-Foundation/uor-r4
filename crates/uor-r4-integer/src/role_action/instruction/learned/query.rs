use std::ops::Range;

use serde::Serialize;
use uor_r4_tokenizer::ByteBpeTokenizer;

use super::{Point, Span};
use crate::{
    invalid,
    role_action::{project_ids, Turn},
    Result,
};

const MAX_TURN_TOKENS: usize = 384;
const MAX_TURN_BYTES: usize = 4096;
const MAX_TAIL_TOKENS: usize = 128;
const CONTEXT: usize = 6;
const MAX_ACTION_TOKENS: usize = 32;
const MAX_TERM_TOKENS: usize = 8;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct TokenSpan {
    pub start: u32,
    pub end: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Occurrence {
    pub bytes: Span,
    pub tokens: TokenSpan,
}

#[derive(Clone, Debug)]
pub struct ScopePoint {
    pub source: Occurrence,
    pub point: Point,
    sentence: usize,
    heading: bool,
}

#[derive(Clone, Debug)]
pub struct ActionPoint {
    pub source: Occurrence,
    pub point: Point,
}

pub struct Query<'a> {
    text: String,
    tokens: &'a [u32],
    roots: &'a [u32],
    start: usize,
    boundaries: Vec<usize>,
    scope: Vec<ScopePoint>,
}

impl<'a> Query<'a> {
    pub fn new(
        turn: &Turn<'a>,
        signatures: &[[u32; 2]],
        roots: &'a [u32],
        tokenizer: &ByteBpeTokenizer,
    ) -> Result<Option<Self>> {
        let Some(tokens) = turn.prompt.get(turn.user_content.clone()) else {
            return Err(invalid("instruction induction user tape is outside prompt"));
        };
        if turn.user_content.end > u32::MAX as usize || tokens.len() > MAX_TURN_TOKENS {
            return Ok(None);
        }
        let after_declarations = turn.instruction_start(signatures);
        if after_declarations == turn.user_content.start
            || turn.user_content.end.saturating_sub(after_declarations) > MAX_TAIL_TOKENS
        {
            return Ok(None);
        }
        let mut boundaries = Vec::with_capacity(tokens.len() + 1);
        boundaries.push(0);
        let mut end = 0;
        for &id in tokens {
            let len = tokenizer
                .token_byte_len(id)
                .ok_or_else(|| invalid("instruction induction token has no exact bytes"))?;
            end += len;
            if end > MAX_TURN_BYTES {
                return Ok(None);
            }
            boundaries.push(end);
        }
        let text = String::from_utf8(tokenizer.decode_bytes(tokens))
            .map_err(|_| invalid("instruction induction user tape is not UTF-8"))?;
        let mut result = Self {
            text,
            tokens,
            roots,
            start: turn.user_content.start,
            boundaries,
            scope: Vec::new(),
        };
        result.project_scope(after_declarations - result.start)?;
        Ok(Some(result))
    }

    pub fn surface(&self, span: Span) -> Option<&str> {
        self.text.get(span.start as usize..span.end as usize)
    }

    pub fn scope_candidates(&self) -> &[ScopePoint] {
        &self.scope
    }

    /// Enumerate real, disjoint scope witnesses. Exactly one earlier referent
    /// must own the later heading. Its spelling can vary only in ASCII case.
    pub fn scope_triples(&self, mut visit: impl FnMut(usize, usize, usize)) {
        for (r, referenced) in self
            .scope
            .iter()
            .enumerate()
            .filter(|(_, point)| point.heading)
        {
            let Some(surface) = self.surface(referenced.source.bytes) else {
                continue;
            };
            let equal = |candidate: &ScopePoint| {
                self.surface(candidate.source.bytes)
                    .is_some_and(|name| name.eq_ignore_ascii_case(surface))
            };
            if self.scope[r + 1..].iter().any(equal) {
                continue;
            }
            let Some(last_owner) = self.scope[..r].iter().rposition(equal) else {
                continue;
            };
            for (owned, owner) in self.scope[..r].iter().enumerate() {
                if owner.sentence >= referenced.sentence || !equal(owner) {
                    continue;
                }
                for (other, rival) in self.scope[..r].iter().enumerate() {
                    if owned.max(other) < last_owner
                        || owner.sentence.abs_diff(rival.sentence) > 1
                        || rival.sentence >= referenced.sentence
                        || equal(rival)
                    {
                        continue;
                    }
                    visit(owned, other, r);
                    visit(other, owned, r);
                }
            }
        }
    }

    pub fn action_candidates(&self, referenced: Span) -> Result<Vec<ActionPoint>> {
        if self.surface(referenced).is_none() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        let offset = referenced.end as usize;
        for segment in segments(&self.text, offset, true) {
            let Some(mut parts) = terms(&self.text, segment) else {
                continue;
            };
            let Some(first) = parts.next() else {
                continue;
            };
            let Some(last) = parts.last() else {
                continue;
            };
            let end = last.end;
            let Some(source) = self.occurrence(first.start..end, MAX_ACTION_TOKENS) else {
                continue;
            };
            let ids = self.tokens_for(source);
            out.push(ActionPoint {
                source,
                point: [
                    project_ids(ids, self.roots)?,
                    project_ids(&ids[..ids.len().min(CONTEXT)], self.roots)?,
                    project_ids(&ids[ids.len().saturating_sub(CONTEXT)..], self.roots)?,
                ],
            });
        }
        Ok(out)
    }

    fn project_scope(&mut self, after_declaration: usize) -> Result<()> {
        let tail_start = self.boundaries[after_declaration];
        for (sentence, segment) in segments(&self.text, tail_start, false).enumerate() {
            let Some(words) = terms(&self.text, segment.clone()) else {
                continue;
            };
            let left_fence = self.boundaries.partition_point(|&pos| pos < segment.start);
            let right_fence = self.boundaries.partition_point(|&pos| pos <= segment.end) - 1;
            for word in words {
                let Some(source) = self.occurrence(word, MAX_TERM_TOKENS) else {
                    continue;
                };
                let start = source.tokens.start as usize - self.start;
                let end = source.tokens.end as usize - self.start;
                let left =
                    &self.tokens[left_fence.min(start).max(start.saturating_sub(CONTEXT))..start];
                let right = &self.tokens[end..right_fence.max(end).min(end + CONTEXT)];
                let mut across = [0; CONTEXT * 2];
                across[..left.len()].copy_from_slice(left);
                across[left.len()..left.len() + right.len()].copy_from_slice(right);
                // A heading must have a nearby surface boundary and a later
                // clause. Word identities never serve as delimiters.
                let byte_end = source.bytes.end as usize;
                let heading = self.text[byte_end..segment.end]
                    .split_whitespace()
                    .take(3)
                    .count()
                    < 3
                    && self.text[segment.end..]
                        .chars()
                        .next()
                        .is_some_and(|c| c != ',')
                    && self.text[segment.end..].chars().any(char::is_alphanumeric);
                self.scope.push(ScopePoint {
                    source,
                    point: [
                        project_ids(left, self.roots)?,
                        project_ids(right, self.roots)?,
                        project_ids(&across[..left.len() + right.len()], self.roots)?,
                    ],
                    sentence,
                    heading,
                });
            }
        }
        Ok(())
    }

    fn occurrence(&self, byte_range: Range<usize>, maximum: usize) -> Option<Occurrence> {
        let low = self
            .boundaries
            .partition_point(|&pos| pos <= byte_range.start)
            - 1;
        let high = self.boundaries.partition_point(|&pos| pos < byte_range.end);
        if high > self.tokens.len() || high - low > maximum {
            return None;
        }
        // The covering BPE pieces may carry adjacent blanks or punctuation.
        // They cannot also carry another lexical term outside the source.
        let prefix = self.text.get(self.boundaries[low]..byte_range.start)?;
        let suffix = self.text.get(byte_range.end..self.boundaries[high])?;
        if prefix
            .chars()
            .chain(suffix.chars())
            .any(char::is_alphanumeric)
        {
            return None;
        }
        Some(Occurrence {
            bytes: Span {
                start: byte_range.start as u32,
                end: byte_range.end as u32,
            },
            tokens: TokenSpan {
                start: (self.start + low) as u32,
                end: (self.start + high) as u32,
            },
        })
    }

    fn tokens_for(&self, occurrence: Occurrence) -> &[u32] {
        &self.tokens[occurrence.tokens.start as usize - self.start
            ..occurrence.tokens.end as usize - self.start]
    }
}

fn segments(
    text: &str,
    offset: usize,
    split_actions: bool,
) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut next = offset;
    let boundary = move |c| matches!(c, '.' | '!' | '?' | ':' | '\n') || split_actions && c == ';';
    text[offset..].split_inclusive(boundary).map(move |part| {
        let start = next;
        next += part.len();
        let end = if part.ends_with(boundary) {
            next - 1
        } else {
            next
        };
        start..end
    })
}

fn terms(text: &str, span: Range<usize>) -> Option<impl Iterator<Item = Range<usize>> + '_> {
    let slice = text.get(span.clone())?;
    let mut rest = span.start;
    Some(
        slice
            .split_inclusive(|c: char| !c.is_alphanumeric())
            .filter_map(move |piece| {
                let start = rest;
                rest += piece.len();
                let surface = piece.trim_end_matches(|c: char| !c.is_alphanumeric());
                (!surface.is_empty()).then_some(start..start + surface.len())
            }),
    )
}
