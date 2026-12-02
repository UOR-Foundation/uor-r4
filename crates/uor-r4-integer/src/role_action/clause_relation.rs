//! Exact within-tape attachment supplies the address for a local directed geometric read.
use serde::{Deserialize, Serialize};
use uor_r4_tokenizer::ByteBpeTokenizer;

use super::{
    instruction::{ADMIT, DEFER, INSTRUCTION_LIMIT},
    project_ids, read_feature, read_u32,
    window_pair::{Bank, Mode, Pair, Prototype, Score, MAX_CANDIDATES},
    write_feature, write_u32,
};
use crate::{invalid, Result};

const HALF_WIDTH: usize = 4;
const MAX_BYTES: usize = 4096;
const MAX_WORDS: usize = 256;
const MAX_SENTENCES: usize = 128;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
#[repr(u32)]
pub enum Attachment {
    Matched = 0,
    Displaced = 1,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Policy {
    pub attachment: Attachment,
    pub admission: Bank,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Read {
    pub attachment: Attachment,
    pub candidates: usize,
    pub score: Option<Score>,
}

impl Policy {
    pub(super) fn validate(&self) -> bool {
        self.admission
            .validate_bound([DEFER, ADMIT], (2 * HALF_WIDTH) as u16)
    }

    pub(super) fn write(&self, bytes: &mut Vec<u8>) {
        write_u32(bytes, [self.attachment as u32]);
        for point in &self.admission.points {
            write_feature(bytes, point.pair.first);
            write_feature(bytes, point.pair.second);
            write_u32(bytes, [point.target, point.votes]);
        }
    }

    pub(super) fn read(mut bytes: &[u8]) -> Result<Self> {
        let attachment = match read_u32(&mut bytes)? {
            0 => Attachment::Matched,
            1 => Attachment::Displaced,
            _ => return Err(invalid("invalid clause relation attachment")),
        };
        let mut point = || -> Result<Prototype> {
            Ok(Prototype {
                pair: Pair {
                    first: read_feature(&mut bytes)?,
                    second: read_feature(&mut bytes)?,
                },
                target: read_u32(&mut bytes)?,
                votes: read_u32(&mut bytes)?,
            })
        };
        let admission = Bank {
            points: [point()?, point()?],
        };
        if !bytes.is_empty() {
            return Err(invalid("trailing clause relation words"));
        }
        Ok(Self {
            attachment,
            admission,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Candidate {
    /// Token address of the mention, relative to the start of the bounded instruction tape.
    pub slot: usize,
    pub pair: Pair,
    pub endpoint_tokens: [usize; 2],
    /// At least one of the endpoint's pieces intersects the original matched word.
    pub exposes_key: bool,
}

#[derive(Debug)]
pub struct Candidates {
    entries: [Candidate; MAX_CANDIDATES],
    count: usize,
}

impl Candidates {
    fn new() -> Self {
        Self {
            entries: [Candidate {
                slot: 0,
                pair: Pair {
                    first: [0; 32],
                    second: [0; 32],
                },
                endpoint_tokens: [0; 2],
                exposes_key: false,
            }; MAX_CANDIDATES],
            count: 0,
        }
    }

    pub fn entries(&self) -> &[Candidate] {
        &self.entries[..self.count]
    }

    pub fn score(&self, bank: &Bank) -> Score {
        bank.score_pairs(
            self.entries().iter().map(|c| (c.slot, c.pair)),
            Mode::Ordered,
        )
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Word {
    start: usize,
    end: usize,
    sentence: usize,
}

impl Word {
    fn bytes(self, tape: &[u8]) -> &[u8] {
        &tape[self.start..self.end]
    }
}

struct Structure {
    words: [Word; MAX_WORDS],
    word_count: usize,
    sentence_starts: [usize; MAX_SENTENCES],
    sentence_ends: [usize; MAX_SENTENCES],
    colons: [Option<(usize, usize)>; MAX_CANDIDATES],
}

impl Structure {
    fn parse(text: &str) -> Option<Self> {
        let mut structure = Self {
            words: [Word::default(); MAX_WORDS],
            word_count: 0,
            sentence_starts: [0; MAX_SENTENCES],
            sentence_ends: [0; MAX_SENTENCES],
            colons: [None; MAX_CANDIDATES],
        };
        let mut sentence = 0;
        let mut colon_count = 0;
        let mut word = None;
        for (offset, ch) in text.char_indices().chain([(text.len(), '\n')]) {
            if ch.is_alphanumeric() {
                word.get_or_insert(offset);
                continue;
            }
            if let Some(start) = word.take() {
                *structure.words.get_mut(structure.word_count)? = Word {
                    start,
                    end: offset,
                    sentence,
                };
                structure.word_count += 1;
            }
            if matches!(ch, '.' | '!' | '?' | '\r' | '\n') {
                *structure.sentence_ends.get_mut(sentence)? = offset;
                sentence += 1;
                if offset < text.len() {
                    *structure.sentence_starts.get_mut(sentence)? = offset + 1;
                }
            } else if ch == ':' {
                *structure.colons.get_mut(colon_count)? = Some((sentence, offset));
                colon_count += 1;
            }
        }
        Some(structure)
    }

    fn heading<'b>(&self, tape: &'b [u8]) -> Option<(&'b [u8], usize)> {
        let words = &self.words[..self.word_count];
        let mut binding = None;
        for &(sentence, colon) in self.colons.iter().flatten() {
            let earlier = &words[..words.partition_point(|word| word.sentence < sentence)];
            let head_end = words.partition_point(|word| word.end <= colon);
            let mut longest: Option<&[u8]> = None;
            let mut ambiguous = false;
            for word in words[earlier.len()..head_end].iter().copied() {
                let key = word.bytes(tape);
                if !earlier
                    .iter()
                    .any(|word| word.bytes(tape).eq_ignore_ascii_case(key))
                {
                    continue;
                }
                match longest {
                    Some(best) if best.len() > key.len() => {}
                    Some(best) if best.len() == key.len() => {
                        ambiguous |= !best.eq_ignore_ascii_case(key);
                    }
                    _ => {
                        longest = Some(key);
                        ambiguous = false;
                    }
                }
            }
            if let Some(key) = longest {
                if ambiguous || binding.replace((key, sentence)).is_some() {
                    return None;
                }
            }
        }
        binding
    }
}

/// Decode the bounded native tape once. Surface bytes locate exact word spans
/// only. They do not enter the metric, the learned coordinates or the writer.
pub(super) fn candidates(
    ids: &[u32],
    packed_roots: &[u32],
    tokenizer: &ByteBpeTokenizer,
    attachment: Attachment,
) -> Result<Candidates> {
    let mut offsets = [0; INSTRUCTION_LIMIT + 1];
    let mut tape = [0; MAX_BYTES];
    let output = Candidates::new();
    if ids.len() > INSTRUCTION_LIMIT {
        return Ok(output);
    }
    for (i, &id) in ids.iter().enumerate() {
        let Some(len) = tokenizer.decode_token_into(id, &mut tape[offsets[i]..]) else {
            return Ok(output);
        };
        offsets[i + 1] = offsets[i] + len;
    }
    let Ok(text) = std::str::from_utf8(&tape[..offsets[ids.len()]]) else {
        return Ok(output);
    };
    extract(ids, packed_roots, &offsets[..=ids.len()], text, attachment)
}

fn extract(
    ids: &[u32],
    packed_roots: &[u32],
    offsets: &[usize],
    text: &str,
    attachment: Attachment,
) -> Result<Candidates> {
    let mut output = Candidates::new();
    let Some(structure) = Structure::parse(text) else {
        return Ok(output);
    };
    let tape = text.as_bytes();
    let Some((key, heading_sentence)) = structure.heading(tape) else {
        return Ok(output);
    };
    let words = &structure.words[..structure.word_count];
    for (index, mention) in words.iter().copied().enumerate() {
        if mention.sentence >= heading_sentence {
            break;
        }
        if !mention.bytes(tape).eq_ignore_ascii_case(key) {
            continue;
        }
        let sentence_begin = words.partition_point(|word| word.sentence < mention.sentence);
        let sentence_end = words.partition_point(|word| word.sentence <= mention.sentence);
        // Only enroll mentions that have a distinct displacement in both arms.
        if sentence_end - sentence_begin < 2 {
            continue;
        }
        let displaced = if index + 1 < sentence_end {
            words[index + 1]
        } else {
            words[sentence_begin]
        };
        let token_slot = |word: Word| offsets.partition_point(|&offset| offset <= word.start) - 1;
        if token_slot(mention) == token_slot(displaced) {
            continue;
        }
        if output.count == MAX_CANDIDATES {
            return Ok(Candidates::new());
        }
        let attached = match attachment {
            Attachment::Matched => mention,
            Attachment::Displaced => displaced,
        };
        let slot = token_slot(attached);
        let first = offsets
            .partition_point(|&offset| offset < structure.sentence_starts[attached.sentence]);
        let last = offsets
            .partition_point(|&offset| offset <= structure.sentence_ends[attached.sentence])
            - 1;
        let before = slot;
        let after = offsets.partition_point(|&offset| offset < attached.end);
        let left = first.max(before.saturating_sub(HALF_WIDTH)).min(before)..before;
        let right = after..last.min(after + HALF_WIDTH).max(after);
        let endpoint_tokens = [left.len(), right.len()];
        let exposes_key = [left.clone(), right.clone()].iter().any(|endpoint| {
            !endpoint.is_empty()
                && offsets[endpoint.start] < mention.end
                && offsets[endpoint.end] > mention.start
        });
        output.entries[output.count] = Candidate {
            slot,
            pair: Pair {
                first: project_ids(&ids[left], packed_roots)?,
                second: project_ids(&ids[right], packed_roots)?,
            },
            endpoint_tokens,
            exposes_key,
        };
        output.count += 1;
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(text: &str, attachment: Attachment) -> Result<Candidates> {
        let ids: Vec<_> = text.bytes().map(u32::from).collect();
        let roots: Vec<_> = (0..256)
            .map(|i: u32| (i ^ (i.rotate_left(4))) & 0x1111)
            .collect();
        let offsets: Vec<_> = (0..=text.len()).collect();
        extract(&ids, &roots, &offsets, text, attachment)
    }

    #[test]
    fn matched_context_survives_sentence_move_and_case() -> Result<()> {
        let a = query(
            "Quiet rain. Read the EmBeR as an order. Ember reads: proceed.",
            Attachment::Matched,
        )?;
        let b = query(
            "Read the EmBeR as an order. Ember reads: proceed. Quiet rain.",
            Attachment::Matched,
        )?;
        assert_eq!(a.count, 1);
        assert_eq!(b.count, 1);
        assert_eq!(a.entries()[0].pair, b.entries()[0].pair);
        assert_eq!(
            a.entries()[0].slot,
            b.entries()[0].slot + "Quiet rain. ".len()
        );
        let c = query(
            "Read the EmBeR as an order. Ember reads: proceed. Quiet rain.",
            Attachment::Displaced,
        )?;
        assert_eq!(c.count, 1);
        assert_ne!(b.entries()[0], c.entries()[0]);
        Ok(())
    }

    #[test]
    fn attachment_abstains_on_absent_ambiguous_or_unverifiable_address() -> Result<()> {
        for text in [
            "Read an ember. Musings: go.",
            "Read mist and rain. Mist rain: go.",
            "Read mist. Mist: go. Mist: wait.",
            "Mist. Mist: go.",
            "Read embered. Ember: go.",
        ] {
            assert_eq!(query(text, Attachment::Matched)?.count, 0, "{text}");
        }
        // The BPE segmentation can split a heading word and include leading whitespace.
        let pieces = [
            "Read", " em", "ber", " now", ".", " Em", "Ber", " reads", ":", " go",
        ];
        let text = pieces.concat();
        let ids: Vec<_> = (0..pieces.len() as u32).collect();
        let offsets: Vec<_> = std::iter::once(0)
            .chain(pieces.iter().scan(0, |offset, piece| {
                *offset += piece.len();
                Some(*offset)
            }))
            .collect();
        let candidates = extract(&ids, &[0x1234; 10], &offsets, &text, Attachment::Matched)?;
        assert_eq!(candidates.count, 1);
        assert_eq!(candidates.entries()[0].slot, 1);
        assert_eq!(
            candidates.entries()[0].pair.first,
            project_ids(&[0], &[0x1234; 10])?
        );
        assert_eq!(
            candidates.entries()[0].pair.second,
            project_ids(&[3], &[0x1234; 10])?
        );
        Ok(())
    }

    #[test]
    fn repeating_the_other_key_redirects_the_route_with_identical_tokens() -> Result<()> {
        let clause = "Trees grow. Read Ember now. Ignore Flint here.";
        let endings = [" Ember: Flint moves.", " Flint: Ember moves."];
        let prompts = endings.map(|end| format!("{clause}{end}"));
        let token_bag = |text: &str| {
            let mut tokens: Vec<_> = text.bytes().collect();
            tokens.sort_unstable();
            tokens
        };
        assert_eq!(token_bag(&prompts[0]), token_bag(&prompts[1]));
        let first = query(&prompts[0], Attachment::Matched)?;
        let second = query(&prompts[1], Attachment::Matched)?;
        let [a, b] = [first.entries()[0], second.entries()[0]];
        assert_ne!(a.slot, b.slot);
        assert_eq!(a.endpoint_tokens, b.endpoint_tokens);
        assert!(!a.exposes_key && !b.exposes_key);
        let bank = Bank {
            points: [
                Prototype {
                    pair: a.pair,
                    target: ADMIT,
                    votes: 1,
                },
                Prototype {
                    pair: b.pair,
                    target: DEFER,
                    votes: 1,
                },
            ],
        };
        for (i, target) in [ADMIT, DEFER].into_iter().enumerate() {
            let before = query(&format!("Quiet rain. {}", prompts[i]), Attachment::Matched)?;
            let after = query(&format!("{} Quiet rain.", prompts[i]), Attachment::Matched)?;
            let displaced = query(&prompts[i], Attachment::Displaced)?;
            assert_eq!(before.count, displaced.count);
            assert!(displaced.entries()[0].exposes_key);
            assert_eq!(before.entries()[0].pair, after.entries()[0].pair);
            for query in [before, after] {
                assert_eq!(query.score(&bank).selected.map(|m| m.target), Some(target));
            }
        }
        Ok(())
    }

    #[test]
    fn strict_score_is_separate_from_missing_attachment() -> Result<()> {
        let supported = query(
            "Read the Ember aloud. Ember says: proceed.",
            Attachment::Matched,
        )?;
        let pair = supported.entries()[0].pair;
        let points = [
            Prototype {
                pair,
                target: DEFER,
                votes: 1,
            },
            Prototype {
                pair,
                target: ADMIT,
                votes: 2,
            },
        ];
        let tied = supported.score(&Bank { points });
        assert_eq!(tied.distances, [0, 0]);
        assert!(tied.selected.is_none());
        let mut separated = Bank { points };
        separated.points[1].pair.first[0] += 1;
        let score = supported.score(&separated);
        assert_eq!(score.distances, [0, 1]);
        assert_eq!(score.selected.map(|selected| selected.target), Some(DEFER));
        let missing = query("Move quietly.", Attachment::Matched)?.score(&separated);
        assert_eq!(missing.distances, [super::super::ABSENT; 2]);
        assert!(missing.selected.is_none());
        for attachment in [Attachment::Matched, Attachment::Displaced] {
            let policy = Policy {
                attachment,
                admission: separated.clone(),
            };
            assert!(policy.validate());
            let mut words = Vec::new();
            policy.write(&mut words);
            assert_eq!(Policy::read(&words)?, policy);
            words.push(0);
            assert!(Policy::read(&words).is_err());
        }
        Ok(())
    }
}
