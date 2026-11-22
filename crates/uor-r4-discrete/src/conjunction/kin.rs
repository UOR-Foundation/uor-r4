//! Word kinship: the word of a told statement a run of tokens stands near
//! in a wider stream than TRAIN.
//!
//! A reader places an asked turn at a told turn by a token it holds for
//! that turn. A question in words TRAIN never told holds none, and nothing
//! the reader holds can place it. What stands near what in a wider stream
//! can: `occupation` stands near `job` far more often than their counts
//! alone would give.
//!
//! A gram is a run of at most `longest` tokens the reader does not hold,
//! standing at least `least` times in the stream. A word is a token of the
//! reader's own told frames ([`super::Asked::told_with`]). A gram stands
//! near a word where a stand of the word begins within `window` tokens
//! before the gram's first token or after its last; each stand of the gram
//! is counted once a word. The gram is kin to the one word that, of the
//! words it stands near at least `least` times and more than `times` times
//! as often as chance
//! (`near * tokens > times * stands(gram) * stands(word) * 2 * window`), it stands
//! near most for that word's count: the greatest `near / stands(word)`,
//! compared by cross-multiplying whole numbers, the lower token on a tie.
//! Nothing is scaled, squashed or normalised, and no word is listed by
//! hand.
//!
//! At once chance a gram that stands everywhere is kin to a word that
//! stands everywhere: in the D87 slice `Do` stands near `in` about 3 times as
//! often as chance and ` a` near `has` under twice, where `occupation`,
//! `profession` and `earn` stand near `job` about 21, 10 and 11 times as
//! often. `times` is the bar between the two.
//!
//! The table holds each kin gram with its word, in gram order, and is kept
//! in a file of its own beside the reader: it is counted from another
//! stream than the reader's rows, for one reader's held tokens and words.

use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

const MAGIC: &[u8; 8] = b"UORKIN2\0";
/// Most words a count is made for: one bit a word in a window's mark.
pub const WORDS_MOST: usize = 32;
/// Longest gram a table may hold: six tokens of 17 bits in a key.
pub const LONGEST_MOST: usize = 6;

/// A hasher for gram keys: one multiply of the folded key.
#[derive(Default)]
struct Fold {
    folded: u64,
}

impl Hasher for Fold {
    fn finish(&self) -> u64 {
        self.folded
    }
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.folded = (self.folded ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    fn write_u128(&mut self, key: u128) {
        let folded = (key as u64) ^ ((key >> 64) as u64).rotate_left(29);
        self.folded = folded.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23);
    }
}

type Keyed<V> = HashMap<u128, V, BuildHasherDefault<Fold>>;

/// The key of a gram: 17 bits a token, the token plus one, so that grams
/// of different lengths have different keys.
fn key(gram: &[u16]) -> u128 {
    gram.iter()
        .fold(0u128, |key, &token| (key << 17) | (u128::from(token) + 1))
}

/// The kin table: every kin gram with its word, in gram order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kin {
    pub window: u32,
    pub least: u32,
    pub longest: u32,
    pub times: u32,
    grams: Vec<(Vec<u32>, u32)>,
}

/// What a count saw beside the table it made.
#[derive(Debug, Clone, Default)]
pub struct Counted {
    pub tokens: u64,
    pub words: Vec<u32>,
    pub word_stands: Vec<u64>,
    /// Grams standing at least `least` times, by length from one.
    pub frequent: Vec<u64>,
    /// Kin grams by word, in the order of `words`.
    pub kin_by_word: Vec<u64>,
}

/// Whether `near` of `stands` is more than `other_near` of `other_stands`.
fn more(near: u64, stands: u64, other_near: u64, other_stands: u64) -> bool {
    u128::from(near) * u128::from(other_stands) > u128::from(other_near) * u128::from(stands)
}

impl Kin {
    /// Counts the table from `tokens` for a reader that holds `held` and
    /// whose told frames have the words `words` (module doc).
    pub fn count(
        tokens: &[u16],
        held: &[u32],
        words: &[u32],
        window: usize,
        least: u32,
        longest: usize,
        times: u32,
    ) -> Result<(Self, Counted), String> {
        if words.is_empty() || words.len() > WORDS_MOST {
            return Err(format!(
                "{} words: 1 to {WORDS_MOST} are counted",
                words.len()
            ));
        }
        if longest == 0 || longest > LONGEST_MOST || window == 0 || least == 0 || times == 0 {
            return Err("window, least and times above 0, longest 1 to 6".into());
        }
        let many = usize::from(u16::MAX) + 1;
        let mut unheld = vec![true; many];
        for &token in held.iter().chain(words) {
            if let Some(mark) = unheld.get_mut(token as usize) {
                *mark = false;
            }
        }
        let mut word_of = vec![usize::MAX; many];
        for (index, &word) in words.iter().enumerate() {
            let at = usize::try_from(word).ok().filter(|&at| at < many);
            word_of[at.ok_or("a word is past the stream's ids")?] = index;
        }
        let mut word_stands = vec![0u64; words.len()];
        // How many tokens from each place on are unheld, to `longest`.
        let mut run = vec![0u8; tokens.len()];
        let mut ahead = 0u8;
        for place in (0..tokens.len()).rev() {
            let token = usize::from(tokens[place]);
            ahead = if unheld[token] {
                (ahead + 1).min(longest as u8)
            } else {
                0
            };
            run[place] = ahead;
            if word_of[token] != usize::MAX {
                word_stands[word_of[token]] += 1;
            }
        }
        // The grams that stand often, a length at a time: a gram is
        // counted only where the grams it begins and ends with stand often.
        let mut often: Vec<Keyed<u32>> = Vec::with_capacity(longest);
        for length in 1..=longest {
            let mut counts: Keyed<u32> = Keyed::default();
            for place in 0..tokens.len() {
                if usize::from(run[place]) < length {
                    continue;
                }
                let gram = &tokens[place..place + length];
                if length > 1 {
                    let shorter = &often[length - 2];
                    if !shorter.contains_key(&key(&gram[..length - 1]))
                        || !shorter.contains_key(&key(&gram[1..]))
                    {
                        continue;
                    }
                }
                *counts.entry(key(gram)).or_insert(0) += 1;
            }
            counts.retain(|_, count| *count >= least);
            counts.shrink_to_fit();
            often.push(counts);
        }
        // A number for every such gram, and its stands.
        let mut stands: Vec<u32> = Vec::new();
        let mut number: Vec<Keyed<u32>> = Vec::with_capacity(longest);
        for counts in &often {
            let mut numbers: Keyed<u32> = Keyed::default();
            numbers.reserve(counts.len());
            for (&gram, &count) in counts {
                numbers.insert(gram, stands.len() as u32);
                stands.push(count);
            }
            number.push(numbers);
        }
        let frequent: Vec<u64> = often.iter().map(|counts| counts.len() as u64).collect();
        drop(often);
        // The words that begin within `window` tokens from each place on.
        let mut marks = vec![0u32; tokens.len() + 1];
        let mut inside = vec![0u32; words.len()];
        let mut mark = 0u32;
        for place in (0..tokens.len()).rev() {
            let entering = word_of[usize::from(tokens[place])];
            if entering != usize::MAX {
                inside[entering] += 1;
                mark |= 1 << entering;
            }
            if place + window < tokens.len() {
                let leaving = word_of[usize::from(tokens[place + window])];
                if leaving != usize::MAX {
                    inside[leaving] -= 1;
                    if inside[leaving] == 0 {
                        mark &= !(1 << leaving);
                    }
                }
            }
            marks[place] = mark;
        }
        let before = |place: usize| -> u32 {
            if place >= window {
                return marks[place - window];
            }
            tokens[..place]
                .iter()
                .fold(0, |mark, &token| match word_of[usize::from(token)] {
                    usize::MAX => mark,
                    index => mark | (1 << index),
                })
        };
        let mut near = vec![0u32; stands.len() * words.len()];
        for place in 0..tokens.len() {
            for length in 1..=usize::from(run[place]) {
                let gram = key(&tokens[place..place + length]);
                let Some(&at) = number[length - 1].get(&gram) else {
                    break;
                };
                let mut mark = before(place) | marks[place + length];
                while mark != 0 {
                    let word = mark.trailing_zeros() as usize;
                    near[at as usize * words.len() + word] += 1;
                    mark &= mark - 1;
                }
            }
        }
        // The word each gram is kin to.
        let total = tokens.len() as u128;
        let mut order: Vec<usize> = (0..words.len()).collect();
        order.sort_by_key(|&index| words[index]);
        let mut grams: Vec<(Vec<u32>, u32)> = Vec::new();
        let mut kin_by_word = vec![0u64; words.len()];
        for (length, numbers) in number.iter().enumerate() {
            for (&gram, &at) in numbers {
                let gram_stands = u64::from(stands[at as usize]);
                let mut best: Option<(usize, u64)> = None;
                for &index in &order {
                    let count = u64::from(near[at as usize * words.len() + index]);
                    let chance = u128::from(gram_stands)
                        * u128::from(word_stands[index])
                        * 2
                        * window as u128
                        * u128::from(times);
                    if count < u64::from(least) || u128::from(count) * total <= chance {
                        continue;
                    }
                    let better = best.is_none_or(|(held, held_count)| {
                        more(count, word_stands[index], held_count, word_stands[held])
                    });
                    if better {
                        best = Some((index, count));
                    }
                }
                let Some((index, _)) = best else {
                    continue;
                };
                let mut read = vec![0u32; length + 1];
                let mut rest = gram;
                for slot in read.iter_mut().rev() {
                    *slot = (rest & 0x1_ffff) as u32 - 1;
                    rest >>= 17;
                }
                grams.push((read, words[index]));
                kin_by_word[index] += 1;
            }
        }
        grams.sort_unstable();
        let kin = Self {
            window: window as u32,
            least,
            longest: longest as u32,
            times,
            grams,
        };
        let counted = Counted {
            tokens: tokens.len() as u64,
            words: words.to_vec(),
            word_stands,
            frequent,
            kin_by_word,
        };
        Ok((kin, counted))
    }
    /// A table of these grams and words, whatever order they are given in.
    pub fn of(mut grams: Vec<(Vec<u32>, u32)>, longest: u32) -> Self {
        grams.sort_unstable();
        grams.dedup_by(|(later, _), (earlier, _)| later == earlier);
        Self {
            window: 0,
            least: 0,
            longest,
            times: 0,
            grams,
        }
    }
    pub fn len(&self) -> usize {
        self.grams.len()
    }
    pub fn is_empty(&self) -> bool {
        self.grams.is_empty()
    }
    /// The word `gram` is kin to.
    pub fn word(&self, gram: &[u32]) -> Option<u32> {
        let at = self
            .grams
            .binary_search_by(|(held, _)| held.as_slice().cmp(gram))
            .ok()?;
        let (_, word) = &self.grams[at];
        Some(*word)
    }
    /// The words the grams of `turn` are kin to, one a gram, in the order
    /// the grams stand: from each place the longest kin gram is taken and
    /// the read goes on after it; a token that begins none is passed over.
    pub fn words(&self, turn: &[u32]) -> Vec<u32> {
        let mut words = Vec::new();
        let mut place = 0;
        while place < turn.len() {
            let most = (self.longest as usize).min(turn.len() - place);
            let found = (1..=most)
                .rev()
                .find_map(|length| Some((length, self.word(&turn[place..place + length])?)));
            match found {
                Some((length, word)) => {
                    words.push(word);
                    place += length;
                }
                None => place += 1,
            }
        }
        words
    }
    /// The table as one file: the header, every gram with its word, and
    /// the sha256 of all before it.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        for word in [
            self.window,
            self.least,
            self.longest,
            self.times,
            self.grams.len() as u32,
        ] {
            bytes.extend(word.to_le_bytes());
        }
        for (gram, word) in &self.grams {
            bytes.extend((gram.len() as u32).to_le_bytes());
            for token in gram {
                bytes.extend(token.to_le_bytes());
            }
            bytes.extend(word.to_le_bytes());
        }
        let digest = Sha256::digest(&bytes);
        bytes.extend(digest);
        bytes
    }
    /// The table of a file written by [`Kin::to_bytes`]; a changed or cut
    /// file is refused.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let refused = || "not a kin table, or a changed one".to_string();
        let body = bytes
            .len()
            .checked_sub(32)
            .filter(|&body| body >= MAGIC.len() + 20)
            .ok_or_else(refused)?;
        if bytes[..MAGIC.len()] != MAGIC[..] || Sha256::digest(&bytes[..body])[..] != bytes[body..]
        {
            return Err(refused());
        }
        let mut at = MAGIC.len();
        let mut next = || -> Result<u32, String> {
            let word = bytes[..body].get(at..at + 4).ok_or_else(refused)?;
            at += 4;
            Ok(u32::from_le_bytes([word[0], word[1], word[2], word[3]]))
        };
        let (window, least, longest) = (next()?, next()?, next()?);
        let (times, count) = (next()?, next()?);
        let mut grams = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let length = next()?;
            if length == 0 || length > longest || longest as usize > LONGEST_MOST {
                return Err(refused());
            }
            let gram = (0..length)
                .map(|_| next())
                .collect::<Result<Vec<u32>, _>>()?;
            grams.push((gram, next()?));
        }
        if at != body
            || grams.windows(2).any(|pair| {
                let [(earlier, _), (later, _)] = pair else {
                    return true;
                };
                earlier >= later
            })
        {
            return Err(refused());
        }
        Ok(Self {
            window,
            least,
            longest,
            times,
            grams,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Kin;

    /// A stream where 50 51 stands beside 7 and 60 beside 8, each among
    /// tokens that stand everywhere.
    fn stream() -> Vec<u16> {
        let mut tokens = Vec::new();
        for round in 0..40u16 {
            tokens.extend([1, 2, 50, 51, 3, 7, 4, 2, 1, 3]);
            tokens.extend([20 + round % 9, 21, 22, 23, 24, 25, 26, 27]);
            tokens.extend([2, 8, 1, 60, 3, 4, 1, 2]);
            tokens.extend([30 + round % 7, 31, 32, 33, 34, 35, 36, 37]);
        }
        tokens
    }

    #[test]
    fn a_gram_is_kin_to_the_word_it_stands_near_beyond_chance() {
        let held = [1, 2, 3, 4, 7, 8];
        let (kin, counted) = Kin::count(&stream(), &held, &[7, 8], 3, 8, 3, 1).unwrap();
        // The run 50 51 stands three tokens before 7 and never near 8.
        assert_eq!(kin.word(&[50, 51]), Some(7));
        assert_eq!(kin.word(&[50]), Some(7));
        assert_eq!(kin.word(&[60]), Some(8));
        // A held token is in no gram, and a run past the window is no kin.
        assert_eq!(kin.word(&[3]), None);
        assert_eq!(kin.word(&[21, 22]), None);
        assert_eq!(counted.word_stands, [40, 40]);
        // The longest kin gram is taken from each place, one word a gram.
        assert_eq!(kin.words(&[9, 50, 51, 9, 60, 21]), [7, 8]);
        assert_eq!(kin.words(&[51, 50]), [7, 7]);
        // 50 51 stands near 7 five and two thirds times as often as chance:
        // kin at four times, no kin at eight.
        let (four, _) = Kin::count(&stream(), &held, &[7, 8], 3, 8, 3, 4).unwrap();
        assert_eq!(four.word(&[50, 51]), Some(7));
        let (eight, _) = Kin::count(&stream(), &held, &[7, 8], 3, 8, 3, 8).unwrap();
        assert_eq!(eight.word(&[50, 51]), None);
        assert!(eight.is_empty());
    }

    #[test]
    fn a_table_is_read_back_and_a_changed_one_refused() {
        let held = [1, 2, 3, 4, 7, 8];
        let (kin, _) = Kin::count(&stream(), &held, &[7, 8], 3, 8, 3, 1).unwrap();
        assert!(!kin.is_empty());
        let bytes = kin.to_bytes();
        assert_eq!(Kin::from_bytes(&bytes).unwrap(), kin);
        let mut changed = bytes.clone();
        changed[20] ^= 1;
        assert!(Kin::from_bytes(&changed).is_err());
        assert!(Kin::from_bytes(&bytes[..bytes.len() - 1]).is_err());
        // Counted twice, the same bytes.
        let (again, _) = Kin::count(&stream(), &held, &[7, 8], 3, 8, 3, 1).unwrap();
        assert_eq!(again.to_bytes(), bytes);
    }
}
