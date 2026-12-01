//! Words a value follows: the words of a wider stream that stand where the
//! last word of a told frame stands.
//!
//! A reader cuts a told turn after the last word of a frame's head: `is`
//! in "My job is ▢." A statement in words TRAIN never told ends in another
//! word (`as`, `at`, `being`), and nothing the reader holds says a value
//! follows it. What comes after a word in a wider stream can: the words
//! that come after `at` are the words that come after `in` far more often
//! than the words that come after any place.
//!
//! A word is cut by the tokenizer's own mark ([`Marks`]). A pair is two
//! words of at most `longest` tokens each, the second beginning where the
//! first ends. For a last word `l` and a word `w`, `alike(w, l)` is, summed
//! over the pairs `w` stands first in, how many pairs `l` stands first in
//! before the same second word. At chance a pair's second word comes after
//! `l` in `chance(l) / pairs` pairs, `chance(l)` being the same sum over
//! every pair of the stream. `w` stands as `l` where it stands first in at
//! least `least` pairs and
//! `alike(w, l) * pairs > times * first(w) * chance(l)`; of the last words
//! it so stands as, it is listed under the one of the greatest
//! `alike(w, l) / chance(l)`, compared by cross-multiplying whole numbers,
//! the earlier last word on a tie. Nothing is scaled, squashed or
//! normalised, and no word is listed by hand.
//!
//! This is a count of the stream for one reader's last words. No reader
//! reads it yet.

use super::kin::Marks;
use std::collections::HashMap;

/// Most last words a count is made for.
pub const LASTS_MOST: usize = 8;
/// Longest word a count may key: six tokens of 17 bits.
pub const LONGEST_MOST: usize = 6;

/// The key of a word: 17 bits a token, the token plus one, so that words
/// of different lengths have different keys.
pub(super) fn key(word: &[u16]) -> u128 {
    word.iter()
        .fold(0u128, |key, &token| (key << 17) | (u128::from(token) + 1))
}

/// The word of a key.
pub(super) fn word_of(mut key: u128) -> Vec<u32> {
    let mut word = Vec::new();
    while key != 0 {
        word.push((key & 0x1ffff) as u32 - 1);
        key >>= 17;
    }
    word.reverse();
    word
}

/// What the count saw of one word.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Seen {
    /// Pairs the word stands first in.
    pub first: u64,
    /// For each last word, `alike` (module doc).
    pub alike: [u64; LASTS_MOST],
}

/// The count: every word that stands first in a pair, with what was seen
/// of it.
#[derive(Debug, Clone, Default)]
pub struct Follows {
    pub least: u32,
    pub longest: u32,
    pub times: u32,
    /// Pairs in the stream.
    pub pairs: u64,
    /// The last words, as given.
    pub lasts: Vec<Vec<u32>>,
    /// For each last word, `chance` (module doc).
    pub chance: Vec<u128>,
    seen: HashMap<u128, Seen>,
}

impl Follows {
    /// Counts `tokens`, cut into words by `marks`, for the last words
    /// `lasts` (module doc).
    pub fn count(
        tokens: &[u16],
        marks: &Marks,
        lasts: &[Vec<u32>],
        least: u32,
        longest: usize,
        times: u32,
    ) -> Result<Self, String> {
        if lasts.is_empty() || lasts.len() > LASTS_MOST {
            return Err(format!(
                "{} last words: 1 to {LASTS_MOST} are counted",
                lasts.len()
            ));
        }
        if longest == 0 || longest > LONGEST_MOST {
            return Err(format!("longest is 1 to {LONGEST_MOST}"));
        }
        let mut last_keys = Vec::with_capacity(lasts.len());
        for last in lasts {
            if last.is_empty() || last.len() > longest {
                return Err(format!("a last word holds 1 to {longest} tokens"));
            }
            let word: Vec<u16> = last
                .iter()
                .map(|&token| u16::try_from(token).map_err(|_| "a token is past 16 bits"))
                .collect::<Result<_, _>>()?;
            let key = key(&word);
            if last_keys.contains(&key) {
                return Err("a last word is given twice".into());
            }
            last_keys.push(key);
        }
        let lengths = marks.lengths(tokens.len(), |place| u32::from(tokens[place]));
        // Every pair of the stream as the keys of its two words.
        let pairs_of = || {
            (0..tokens.len()).filter_map(|place| {
                let len = usize::from(lengths[place]);
                let next = place + len;
                if len == 0 || len > longest || next >= tokens.len() {
                    return None;
                }
                let after = usize::from(lengths[next]);
                if after == 0 || after > longest {
                    return None;
                }
                Some((key(&tokens[place..next]), key(&tokens[next..next + after])))
            })
        };
        // How often each word stands second, and second after each last
        // word.
        let mut second: HashMap<u128, u64> = HashMap::new();
        let mut after: HashMap<u128, [u64; LASTS_MOST]> = HashMap::new();
        let mut pairs = 0u64;
        for (first, next) in pairs_of() {
            pairs += 1;
            *second.entry(next).or_default() += 1;
            if let Some(last) = last_keys.iter().position(|&held| held == first) {
                after.entry(next).or_default()[last] += 1;
            }
        }
        let mut chance = vec![0u128; lasts.len()];
        for (next, counts) in &after {
            let stands = u128::from(second[next]);
            for (last, &count) in counts.iter().take(lasts.len()).enumerate() {
                chance[last] += u128::from(count) * stands;
            }
        }
        let mut seen: HashMap<u128, Seen> = HashMap::new();
        for (first, next) in pairs_of() {
            let held = seen.entry(first).or_default();
            held.first += 1;
            if let Some(counts) = after.get(&next) {
                for (alike, &count) in held.alike.iter_mut().zip(counts) {
                    *alike = alike.saturating_add(count);
                }
            }
        }
        Ok(Self {
            least,
            longest: longest as u32,
            times,
            pairs,
            lasts: lasts.to_vec(),
            chance,
            seen,
        })
    }
    /// How many words stand first in a pair.
    pub fn len(&self) -> usize {
        self.seen.len()
    }
    pub fn is_empty(&self) -> bool {
        self.seen.is_empty()
    }
    /// What the count saw of `word`; `None` where it stands first in no
    /// pair.
    pub fn seen(&self, word: &[u32]) -> Option<Seen> {
        if word.is_empty() || word.len() > self.longest as usize {
            return None;
        }
        let word: Vec<u16> = word
            .iter()
            .map(|&token| u16::try_from(token).ok())
            .collect::<Option<_>>()?;
        self.seen.get(&key(&word)).copied()
    }
    /// How many hundredths of chance `seen` stands as last word `last`:
    /// `100 * alike * pairs / (first * chance)`, a whole number for a
    /// report. 0 where the last word stands first in no pair.
    pub fn hundredths(&self, seen: &Seen, last: usize) -> u64 {
        let under = u128::from(seen.first) * self.chance[last];
        if under == 0 {
            return 0;
        }
        let over = 100 * u128::from(seen.alike[last]) * u128::from(self.pairs);
        u64::try_from(over / under).unwrap_or(u64::MAX)
    }
    /// Every word that stands first in at least `least` pairs and stands as
    /// some last word at or over `over` to `under` of chance:
    /// `alike * pairs * under >= over * first * chance`. In word order.
    pub fn over(&self, over: u32, under: u32) -> Vec<Vec<u32>> {
        let passes = |seen: &Seen| {
            seen.first >= u64::from(self.least)
                && (0..self.lasts.len()).any(|last| {
                    seen.alike[last] > 0
                        && u128::from(seen.alike[last]) * u128::from(self.pairs) * u128::from(under)
                            >= u128::from(over) * u128::from(seen.first) * self.chance[last]
                })
        };
        let mut words: Vec<Vec<u32>> = self
            .seen
            .iter()
            .filter(|&(_, seen)| passes(seen))
            .map(|(&key, _)| word_of(key))
            .collect();
        words.sort_unstable();
        words
    }
    /// The last word `seen` is listed under (module doc).
    pub fn stands_as(&self, seen: &Seen) -> Option<usize> {
        if seen.first < u64::from(self.least) {
            return None;
        }
        let passes = |last: usize| {
            u128::from(seen.alike[last]) * u128::from(self.pairs)
                > u128::from(self.times) * u128::from(seen.first) * self.chance[last]
        };
        let mut best: Option<usize> = None;
        for last in (0..self.lasts.len()).filter(|&last| passes(last)) {
            let more = best.is_none_or(|held| {
                u128::from(seen.alike[last]) * self.chance[held]
                    > u128::from(seen.alike[held]) * self.chance[last]
            });
            if more {
                best = Some(last);
            }
        }
        best
    }
    /// Every listed word with the last word it is listed under, in word
    /// order.
    pub fn listed(&self) -> Vec<(Vec<u32>, usize)> {
        let mut listed: Vec<(Vec<u32>, usize)> = self
            .seen
            .iter()
            .filter_map(|(&key, seen)| Some((word_of(key), self.stands_as(seen)?)))
            .collect();
        listed.sort_unstable();
        listed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 5 is the last word: 7 and 8 come after it. 6 is followed by 7 and 8
    /// as 5 is; 9 is followed by 3 alone. Each token is a word of its own.
    fn stream() -> Vec<u16> {
        let mut tokens = Vec::new();
        for _ in 0..4 {
            tokens.extend([5, 7, 2, 5, 8, 2, 6, 7, 2, 6, 8, 2, 9, 3, 2, 9, 3, 2]);
        }
        tokens
    }

    #[test]
    fn a_word_followed_as_the_last_word_is_stands_as_it() {
        let tokens = stream();
        let follows = Follows::count(&tokens, &Marks::default(), &[vec![5]], 4, 1, 2).unwrap();
        // 72 tokens, each a word, so 71 pairs.
        assert_eq!(follows.pairs, 71);
        // 5 stands before 7 four times and before 8 four times; 7 and 8
        // stand second 8 times each: chance is 4 * 8 + 4 * 8.
        assert_eq!(follows.chance, [64]);
        let six = follows.seen(&[6]).unwrap();
        assert_eq!(six.first, 8);
        assert_eq!(six.alike[0], 32);
        // 32 * 71 > 2 * 8 * 64.
        assert_eq!(follows.stands_as(&six), Some(0));
        assert_eq!(follows.hundredths(&six, 0), 100 * 32 * 71 / (8 * 64));
        let nine = follows.seen(&[9]).unwrap();
        assert_eq!(nine.first, 8);
        assert_eq!(nine.alike[0], 0);
        assert_eq!(follows.stands_as(&nine), None);
        // 2 is followed by 5, 6 and 9: never by what follows 5.
        assert_eq!(follows.stands_as(&follows.seen(&[2]).unwrap()), None);
        assert_eq!(follows.seen(&[4]), None);
        assert_eq!(follows.listed(), [(vec![5], 0), (vec![6], 0)]);
    }

    #[test]
    fn a_word_is_listed_under_the_last_word_it_is_most_alike() {
        // 5 is followed by 7, 4 by 8; 6 is followed by 8 three times in
        // four and by 7 once.
        let mut tokens: Vec<u16> = Vec::new();
        for _ in 0..4 {
            tokens.extend([5, 7, 2, 4, 8, 2, 6, 8, 2, 6, 8, 2, 6, 8, 2, 6, 7, 2]);
        }
        let lasts = [vec![5], vec![4]];
        let follows = Follows::count(&tokens, &Marks::default(), &lasts, 4, 1, 1).unwrap();
        let six = follows.seen(&[6]).unwrap();
        assert_eq!(six.first, 16);
        // After 5 comes 7 (4 times), after 4 comes 8 (4 times).
        assert_eq!(&six.alike[..2], [4 * 4, 12 * 4]);
        // 7 stands second 8 times, 8 stands second 16 times.
        assert_eq!(follows.chance, [4 * 8, 4 * 16]);
        assert_eq!(follows.stands_as(&six), Some(1));
        // Under a bar no word passes, none is listed.
        let barred = Follows::count(&tokens, &Marks::default(), &lasts, 4, 1, 1000).unwrap();
        assert!(barred.listed().is_empty());
        // A word seen less than `least` times is not listed.
        let rare = Follows::count(&tokens, &Marks::default(), &lasts, 17, 1, 1).unwrap();
        assert_eq!(rare.stands_as(&rare.seen(&[6]).unwrap()), None);
    }

    #[test]
    fn a_word_of_several_tokens_is_one_word() {
        // 10 begins a word and 11 joins it; 2 is outside every word.
        let mut marks = vec![1u8; 12];
        marks[11] = 2;
        marks[2] = 0;
        let marks = Marks::of(marks).unwrap();
        let mut tokens: Vec<u16> = Vec::new();
        for _ in 0..4 {
            tokens.extend([5, 7, 2, 10, 11, 7, 2, 9, 3, 2]);
        }
        let follows = Follows::count(&tokens, &marks, &[vec![5]], 4, 2, 1).unwrap();
        // The pairs are (5, 7), (10 11, 7) and (9, 3), four times each: 2
        // parts them.
        assert_eq!(follows.pairs, 12);
        let whole = follows.seen(&[10, 11]).unwrap();
        assert_eq!(whole.first, 4);
        assert_eq!(whole.alike[0], 16);
        assert_eq!(follows.seen(&[10]), None);
        assert_eq!(follows.listed(), [(vec![5], 0), (vec![10, 11], 0)]);
        // A word longer than `longest` is in no pair.
        let short = Follows::count(&tokens, &marks, &[vec![5]], 4, 1, 1).unwrap();
        assert_eq!(short.pairs, 8);
        assert!(Follows::count(&tokens, &marks, &[], 4, 1, 1).is_err());
        assert!(Follows::count(&tokens, &marks, &[vec![5], vec![5]], 4, 1, 1).is_err());
    }
}
