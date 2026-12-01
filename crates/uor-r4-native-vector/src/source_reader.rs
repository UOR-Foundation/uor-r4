//! A bounded integer reader over the ordinal lattice of original source IDs.
//!
//! Exact token equality is an address contact. Neighborhoods are signed
//! intervals on the source lattice, and count distinct question addresses in
//! each interval. The question carries no annotated role, start, or end.
//! Training and replay share the site words and the integer scoring ABI below.

use crate::{Error, Result};
use std::ops::Range;

pub const MAX_SOURCE: usize = 512;
pub const MAX_QUESTION: usize = 64;
pub const MAX_RELEASE: usize = 31;
pub const WIDTH: usize = 8;
pub const PROTOTYPE_WORDS: usize = 2 * WIDTH;
pub const MAX_COORDINATE: i32 = 32;
pub const ARTIFACT_MAGIC: &[u8; 8] = b"UORQR003";
pub const ARTIFACT_LEN: usize = 8 + 32 + 32 + PROTOTYPE_WORDS * 8;

/// Device ABI: original ID, entry coordinates, address contact, and contact
/// prefix sum. The sum excludes the current site.
pub const SITE_WORDS: usize = 1 + WIDTH + 2;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceReader {
    tokenizer_sha256: [u8; 32],
    training_sha256: [u8; 32],
    entry: [i32; PROTOTYPE_WORDS],
    terminal: [i32; PROTOTYPE_WORDS],
}

/// The selected interval is immutable. The cursor advances only as original
/// source IDs are read back by the caller.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceCursor {
    start: usize,
    next: usize,
    end: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EntryDiagnostics {
    pub gold_margin: i32,
    pub best_margin: i32,
    pub better_sites: usize,
    pub tied_sites: usize,
    pub earlier_tied_sites: usize,
    pub identical_sites: usize,
}

impl SourceCursor {
    pub fn range(&self) -> Range<usize> {
        self.start..self.end
    }

    pub fn position(&self) -> usize {
        self.next
    }

    pub fn next(&mut self, source: &[u32]) -> Option<(usize, u32)> {
        if self.next >= self.end {
            return None;
        }
        let address = self.next;
        let id = *source.get(address)?;
        self.next += 1;
        Some((address, id))
    }
}

impl SourceReader {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != ARTIFACT_LEN || &bytes[..8] != ARTIFACT_MAGIC {
            return Err(Error::Invalid(
                "invalid source reader artifact header".into(),
            ));
        }
        let mut tokenizer_sha256 = [0; 32];
        tokenizer_sha256.copy_from_slice(&bytes[8..40]);
        let mut training_sha256 = [0; 32];
        training_sha256.copy_from_slice(&bytes[40..72]);
        let mut entry = [0; PROTOTYPE_WORDS];
        let mut terminal = [0; PROTOTYPE_WORDS];
        for (slot, word) in entry
            .iter_mut()
            .chain(&mut terminal)
            .zip(bytes[72..].chunks_exact(4))
        {
            *slot = i32::from_le_bytes([word[0], word[1], word[2], word[3]]);
            if !(-MAX_COORDINATE..=MAX_COORDINATE).contains(slot) {
                return Err(Error::Invalid(
                    "source reader prototype coordinate outside admitted range".into(),
                ));
            }
        }
        Ok(Self {
            tokenizer_sha256,
            training_sha256,
            entry,
            terminal,
        })
    }

    pub fn to_bytes(&self) -> [u8; ARTIFACT_LEN] {
        let mut bytes = [0; ARTIFACT_LEN];
        bytes[..8].copy_from_slice(ARTIFACT_MAGIC);
        bytes[8..40].copy_from_slice(&self.tokenizer_sha256);
        bytes[40..72].copy_from_slice(&self.training_sha256);
        for (word, slot) in self
            .entry
            .iter()
            .chain(&self.terminal)
            .zip(bytes[72..].chunks_exact_mut(4))
        {
            slot.copy_from_slice(&word.to_le_bytes());
        }
        bytes
    }

    pub fn tokenizer_sha256(&self) -> [u8; 32] {
        self.tokenizer_sha256
    }

    pub fn training_sha256(&self) -> [u8; 32] {
        self.training_sha256
    }

    /// Counts include the goal among score ties and identical sites.
    pub fn entry_diagnostics(
        &self,
        source: &[u32],
        question: &[u32],
        goal: usize,
    ) -> Option<EntryDiagnostics> {
        let sites = source_sites(source, question);
        let gold = sites.get(goal)?.entry;
        let gold_margin = metric(&self.entry, gold);
        let mut result = EntryDiagnostics {
            gold_margin,
            best_margin: gold_margin,
            better_sites: 0,
            tied_sites: 0,
            earlier_tied_sites: 0,
            identical_sites: 0,
        };
        for (address, site) in sites.iter().enumerate() {
            let margin = metric(&self.entry, site.entry);
            result.best_margin = result.best_margin.max(margin);
            result.better_sites += usize::from(margin > gold_margin);
            result.tied_sites += usize::from(margin == gold_margin);
            result.earlier_tied_sites += usize::from(margin == gold_margin && address < goal);
            result.identical_sites += usize::from(site.entry == gold);
        }
        Some(result)
    }

    pub fn select(&self, source: &[u32], question: &[u32]) -> Option<SourceCursor> {
        let sites = source_sites(source, question);
        let (start, _) = sites
            .iter()
            .enumerate()
            .map(|(index, site)| (index, metric(&self.entry, site.entry)))
            .filter(|&(_, score)| score > 0)
            .max_by_key(|&(index, score)| (score, std::cmp::Reverse(index)))?;
        let len = (1..=MAX_RELEASE.min(sites.len() - start)).max_by_key(|&len| {
            (
                metric(&self.terminal, terminal_coordinates(&sites, start, len)),
                std::cmp::Reverse(len),
            )
        })?;
        Some(SourceCursor {
            start,
            next: start,
            end: start + len,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceSite {
    id: u32,
    entry: [i32; WIDTH],
    contact: i32,
    preceding_contacts: i32,
}

impl SourceSite {
    pub fn to_words(self) -> [u32; SITE_WORDS] {
        let mut words = [0; SITE_WORDS];
        words[0] = self.id;
        for (word, coordinate) in words[1..=WIDTH].iter_mut().zip(self.entry) {
            *word = coordinate as u32;
        }
        words[WIDTH + 1] = self.contact as u32;
        words[WIDTH + 2] = self.preceding_contacts as u32;
        words
    }
}

/// Exact contact masks represent question positions. Duplicate IDs share the
/// first position so repeated text contributes at most one distinct address.
pub fn source_sites(source: &[u32], question: &[u32]) -> Vec<SourceSite> {
    if source.is_empty()
        || question.is_empty()
        || source.len() > MAX_SOURCE
        || question.len() > MAX_QUESTION
    {
        return Vec::new();
    }

    let mut masks = [0u64; MAX_SOURCE];
    let mut frequencies = [0u16; MAX_QUESTION];
    for (site, &token) in source.iter().enumerate() {
        if let Some(position) = question.iter().position(|&id| id == token) {
            masks[site] = 1 << position;
            frequencies[position] += 1;
        }
    }
    let rare = frequencies
        .iter()
        .enumerate()
        .fold(0, |bits, (index, &count)| {
            if count == 1 || count == 2 {
                bits | (1u64 << index)
            } else {
                bits
            }
        });
    let masks = &masks[..source.len()];
    let mut preceding_contacts = 0;
    source
        .iter()
        .enumerate()
        .map(|(index, &id)| {
            let union =
                |range: Range<usize>| masks[range].iter().fold(0, |bits, &mask| bits | mask);
            let left = union(index.saturating_sub(12)..index);
            let right = union(index + 1..(index + 13).min(source.len()));
            let near_left = union(index.saturating_sub(3)..index);
            let near_right = union(index + 1..(index + 4).min(source.len()));
            let contact = i32::from(masks[index] != 0);
            let entry = [
                1,
                left.count_ones() as i32,
                right.count_ones() as i32,
                near_left.count_ones() as i32,
                near_right.count_ones() as i32,
                ((left | right) & rare).count_ones() as i32,
                contact,
                (left & right).count_ones() as i32,
            ];
            let site = SourceSite {
                id,
                entry,
                contact,
                preceding_contacts,
            };
            preceding_contacts += contact;
            site
        })
        .collect()
}

// The endpoint uses the same lattice. Coordinates contrast contacts inside
// the proposed interval with contacts across the outgoing boundary.
fn terminal_coordinates(sites: &[SourceSite], start: usize, len: usize) -> [i32; WIDTH] {
    let end = start + len - 1;
    let last = sites[end];
    let next = sites.get(end + 1);
    let after_next = sites.get(end + 2);
    let inside = last.preceding_contacts + last.contact - sites[start].preceding_contacts;
    let boundary = next.map_or(0, |site| site.contact);
    let nearby = after_next.map_or(0, |site| site.contact);
    [
        len as i32,
        inside,
        last.contact,
        boundary,
        nearby,
        i32::from(next.is_none()),
        (len as i32 - 1) / 3,
        last.entry[2] - last.entry[1],
    ]
}

// Positive margin favors the support prototype over the rival prototype.
fn metric(prototypes: &[i32; PROTOTYPE_WORDS], coordinates: [i32; WIDTH]) -> i32 {
    coordinates
        .iter()
        .zip(prototypes[..WIDTH].iter().zip(&prototypes[WIDTH..]))
        .map(|(coordinate, (support, rival))| {
            (coordinate - rival).abs() - (coordinate - support).abs()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reader(entry: [i32; PROTOTYPE_WORDS], terminal: [i32; PROTOTYPE_WORDS]) -> SourceReader {
        SourceReader {
            tokenizer_sha256: [1; 32],
            training_sha256: [2; 32],
            entry,
            terminal,
        }
    }

    #[test]
    fn contact_selects_original_address_and_exchanges_with_question() {
        let mut entry = [0; PROTOTYPE_WORDS];
        entry[6] = 1;
        let reader = reader(entry, [0; PROTOTYPE_WORDS]);
        let source = [13, 7, 17, 7];
        let mut cursor = reader.select(&source, &[7]).unwrap();
        assert_eq!(cursor.range(), 1..2);
        assert_eq!(cursor.next(&source), Some((1, 7)));
        assert_eq!(cursor.next(&source), None);
        assert_eq!(cursor.position(), 2);
        assert_eq!(reader.select(&source, &[17]).unwrap().range(), 2..3);
        assert!(reader.select(&source, &[11]).is_none());
    }

    #[test]
    fn terminal_selects_variable_release_from_source_contacts() {
        let mut entry = [0; PROTOTYPE_WORDS];
        entry[6] = 1;
        let mut terminal = [0; PROTOTYPE_WORDS];
        terminal[3] = 1;
        let reader = reader(entry, terminal);
        assert_eq!(reader.select(&[9, 21, 22, 9], &[9]).unwrap().range(), 0..3);
        assert_eq!(reader.select(&[9, 21, 9, 22], &[9]).unwrap().range(), 0..2);
        assert!(reader.select(&[9; MAX_SOURCE + 1], &[9]).is_none());
    }

    #[test]
    fn terminal_accepts_31_ids_and_leaves_room_for_eos() {
        let mut entry = [0; PROTOTYPE_WORDS];
        entry[6] = 1;
        let mut terminal = [0; PROTOTYPE_WORDS];
        terminal[0] = 32;
        let reader = reader(entry, terminal);
        let mut source = [8; 40];
        source[0] = 7;
        let mut cursor = reader.select(&source, &[7]).unwrap();
        assert_eq!(cursor.range(), 0..31);
        for (address, &id) in source[..31].iter().enumerate() {
            assert_eq!(cursor.next(&source), Some((address, id)));
        }
        assert_eq!(cursor.next(&source), None);
        assert_eq!(cursor.position(), 31);
    }

    #[test]
    fn artifact_preserves_weights_and_rejects_foreign_words() {
        let mut entry = [0; PROTOTYPE_WORDS];
        entry[0] = -32;
        entry[2] = 3;
        let mut terminal = [0; PROTOTYPE_WORDS];
        terminal[1] = 17;
        let reader = reader(entry, terminal);
        let mut bytes = reader.to_bytes();
        assert_eq!(SourceReader::from_bytes(&bytes).unwrap(), reader);
        assert!(SourceReader::from_bytes(&bytes[..ARTIFACT_LEN - 1]).is_err());
        bytes[72..76].copy_from_slice(&33i32.to_le_bytes());
        assert!(SourceReader::from_bytes(&bytes).is_err());
    }
}
