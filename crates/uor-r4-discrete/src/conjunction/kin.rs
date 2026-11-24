//! Word kinship: the word of a told statement a run of tokens stands near
//! in a wider stream than TRAIN.
//!
//! A reader places an asked turn at a told turn by a token it holds for
//! that turn. A question in words TRAIN never told holds none, and nothing
//! the reader holds can place it. What stands near what in a wider stream
//! can: `occupation` stands near `job` far more often than their counts
//! alone would give.
//!
//! A gram is a run of whole words the reader does not hold, of at most
//! `longest` tokens in all, standing at least `least` times in the stream.
//! A word is cut by the tokenizer's own mark ([`Marks`]): a token that
//! begins with a space begins a word and the tokens of letters after it
//! join it. The reader holds a word of one token where it holds the token,
//! and a word of more where the word stands whole in a kept turn or a frame
//! ([`Holds::whole`]); a word of several tokens is a gram though the reader
//! holds a piece of it (` care` of `career`). With no marks every token is
//! a word of its own and a gram is a run of tokens the reader does not hold. A word is a token of the
//! reader's own told frames ([`super::Asked::told_with`]) or, where the
//! count is given them, a word only the kept turns of one statement hold
//! ([`super::Asked::kin_asked`]); a gram is kin to such a word only where
//! no word of a told frame passes the bar for it. A gram stands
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
//! A count is made in `steps` steps. At the first a gram is kin to the word
//! it stands near. At each later step a gram kin to no word yet is kin, by
//! the same comparison, to the word whose family it stands near: the family
//! of a word is the word and every gram kin to it so far, and a stand of the
//! family is a place where the word or one of those grams begins. A family
//! that begins at more than one place in `times * 2 * window` can be stood
//! near beyond chance by no gram.
//!
//! Counted by values ([`Holds::values`]), the second step reads another
//! family: the words of the values TRAIN told with the word, as the reader's
//! own frames cut them from its told turns, and neither the word nor its kin.
//! A gram no word places is so kin to the statement whose values it stands
//! near: no value is listed by hand, they are the runs the reader was told.
//!
//! At once chance a gram that stands everywhere is kin to a word that
//! stands everywhere: in the D87 slice `Do` stands near `in` about 3 times as
//! often as chance, where `occupation`,
//! `profession` and `earn` stand near `job` about 21, 10 and 11 times as
//! often. `times` is the bar between the two.
//!
//! The table holds each kin gram with its word, in gram order, and is kept
//! in a file of its own beside the reader: it is counted from another
//! stream than the reader's rows, for one reader's held tokens and words.

use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

const MAGIC: &[u8; 8] = b"UORKIN6\0";
/// Most words a count is made for: one bit a word in a window's mark.
pub const WORDS_MOST: usize = 32;
/// Longest gram a table may hold: six tokens of 17 bits in a key.
pub const LONGEST_MOST: usize = 6;
/// Most steps a count is made in.
pub const STEPS_MOST: u32 = 4;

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

/// A token that is in no word: a mark, a number, a line end.
pub const OUTSIDE: u8 = 0;
/// A token that begins a word: a space and letters after it.
pub const BEGINS: u8 = 1;
/// A token of letters alone: it joins the word before it, or begins one
/// where no word stands before it.
pub const JOINS: u8 = 2;

/// How each token stands in a word, by token id, as the tokenizer wrote
/// it. With no marks every token is a word of its own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Marks {
    marks: Vec<u8>,
}

impl Marks {
    /// The marks of a tokenizer, one a token id.
    pub fn of(marks: Vec<u8>) -> Result<Self, String> {
        if marks.iter().any(|&mark| mark > JOINS) {
            return Err("a mark is 0 (outside), 1 (begins) or 2 (joins)".into());
        }
        Ok(Self { marks })
    }
    pub fn len(&self) -> usize {
        self.marks.len()
    }
    pub fn is_empty(&self) -> bool {
        self.marks.is_empty()
    }
    fn at(&self, token: u32) -> u8 {
        if self.marks.is_empty() {
            return BEGINS;
        }
        self.marks.get(token as usize).copied().unwrap_or(OUTSIDE)
    }
    /// For each of `count` places, how many tokens the word that begins
    /// there holds; 0 where no word begins. `token` gives the token at a
    /// place.
    pub fn lengths(&self, count: usize, token: impl Fn(usize) -> u32) -> Vec<u8> {
        let mut lengths = vec![0u8; count];
        let mut joined = 0u8;
        for place in (0..count).rev() {
            let begins = match self.at(token(place)) {
                BEGINS => true,
                JOINS => place == 0 || self.at(token(place - 1)) == OUTSIDE,
                _ => {
                    joined = 0;
                    continue;
                }
            };
            if begins {
                lengths[place] = joined.saturating_add(1);
                joined = 0;
            } else {
                joined = joined.saturating_add(1);
            }
        }
        lengths
    }
    /// The marks, one a token id.
    pub fn each(&self) -> &[u8] {
        &self.marks
    }
    /// Every word of `turn`, as it stands.
    pub fn words<'a>(&self, turn: &'a [u32]) -> Vec<&'a [u32]> {
        let lengths = self.lengths(turn.len(), |place| turn[place]);
        (0..turn.len())
            .filter(|&place| lengths[place] > 0)
            .map(|place| &turn[place..place + usize::from(lengths[place])])
            .collect()
    }
    /// The words of `turn` that hold more than one token, as they stand.
    pub fn whole<'a>(&self, turn: &'a [u32]) -> Vec<&'a [u32]> {
        let lengths = self.lengths(turn.len(), |place| turn[place]);
        (0..turn.len())
            .filter(|&place| lengths[place] > 1)
            .map(|place| &turn[place..place + usize::from(lengths[place])])
            .collect()
    }
}

/// What a reader holds, for a count: no gram holds a word of it.
#[derive(Debug, Clone, Copy)]
pub struct Holds<'a> {
    /// How the stream is cut into words.
    pub marks: &'a Marks,
    /// The tokens the reader holds: a word of one such token is held.
    pub held: &'a [u32],
    /// The words of more than one token the reader holds whole.
    pub whole: &'a [Vec<u32>],
    /// The words of the reader's told frames, and of its kept turns where
    /// the count is made for them, each one token.
    pub words: &'a [u32],
    /// For a word, the words of the values told with it (module doc); none
    /// for a count by the words and their kin alone.
    pub values: &'a [(u32, Vec<Vec<u32>>)],
    /// Those of `words` that are words of the kept turns and of no told
    /// frame: a gram is kin to one only where it is kin to no other word.
    pub asked: &'a [u32],
}

/// The kin table: every kin gram with its word, in gram order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kin {
    pub window: u32,
    pub least: u32,
    pub longest: u32,
    pub times: u32,
    /// How many steps the table is counted in (module doc).
    pub steps: u32,
    /// How many value words the second step is counted by; 0 where it is
    /// counted by the words and their kin.
    pub values: u32,
    /// How a turn is cut into words; kept with the table.
    pub marks: Marks,
    grams: Vec<(Vec<u32>, u32)>,
    /// The whole words of a joined table ([`Kin::joined`]), in gram order.
    whole: Vec<(Vec<u32>, u32)>,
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
    /// Kin grams found at each step, by word.
    pub kin_by_step: Vec<Vec<u64>>,
    /// Places where a family begins at each step, by word.
    pub family_stands: Vec<Vec<u64>>,
}

/// Whether `near` of `stands` is more than `other_near` of `other_stands`.
fn more(near: u64, stands: u64, other_near: u64, other_stands: u64) -> bool {
    u128::from(near) * u128::from(other_stands) > u128::from(other_near) * u128::from(stands)
}

impl Kin {
    /// Counts the table from `tokens` for a reader that holds `holds`
    /// (module doc).
    pub fn count(
        tokens: &[u16],
        holds: Holds<'_>,
        window: usize,
        least: u32,
        longest: usize,
        times: u32,
        steps: u32,
    ) -> Result<(Self, Counted), String> {
        let Holds {
            marks: cut,
            held,
            whole,
            words,
            values,
            asked,
        } = holds;
        if words.is_empty() || words.len() > WORDS_MOST {
            return Err(format!(
                "{} words: 1 to {WORDS_MOST} are counted",
                words.len()
            ));
        }
        if longest == 0
            || longest > LONGEST_MOST
            || window == 0
            || least == 0
            || times == 0
            || steps == 0
            || steps > STEPS_MOST
        {
            return Err("window, least, times and steps above 0, longest 1 to 6".into());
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
        // The value words of each word, by key: a bit a word.
        let mut valued: Keyed<u32> = Keyed::default();
        let mut value_words = 0u32;
        for (word, told) in values {
            let index = words.iter().position(|held| held == word);
            let index = index.ok_or("a value is told with a word that is not counted")?;
            for value in told.iter().filter(|value| value.len() <= LONGEST_MOST) {
                let value: Option<Vec<u16>> = value
                    .iter()
                    .map(|&token| u16::try_from(token).ok())
                    .collect();
                if let Some(value) = value.filter(|value| !value.is_empty()) {
                    *valued.entry(key(&value)).or_insert(0) |= 1 << index;
                    value_words += 1;
                }
            }
        }
        if !values.is_empty() && steps != 2 {
            return Err("a count by values is made in two steps".into());
        }
        let mut word_stands = vec![0u64; words.len()];
        // The words the reader holds whole, by key.
        let mut kept: Keyed<()> = Keyed::default();
        for word in whole.iter().filter(|word| word.len() <= longest) {
            let word: Option<Vec<u16>> = word
                .iter()
                .map(|&token| u16::try_from(token).ok())
                .collect();
            if let Some(word) = word {
                kept.insert(key(&word), ());
            }
        }
        // At each place where a word the reader does not hold begins, how
        // many tokens it holds; 0 elsewhere.

        let mut run = cut.lengths(tokens.len(), |place| u32::from(tokens[place]));
        // Where every word begins, held or not: a value word is held.
        let begins = if valued.is_empty() {
            Vec::new()
        } else {
            run.clone()
        };
        for place in 0..tokens.len() {
            let token = usize::from(tokens[place]);
            if word_of[token] != usize::MAX {
                word_stands[word_of[token]] += 1;
            }
            let length = usize::from(run[place]);
            let free = match length {
                0 => continue,
                1 => unheld[token],
                _ => length <= longest && !kept.contains_key(&key(&tokens[place..place + length])),
            };
            if !free {
                run[place] = 0;
            }
        }
        // Where the gram of `count` whole words from `place` ends, if each
        // is free and it holds at most `longest` tokens in all.
        let ends = |place: usize, count: usize| -> Option<usize> {
            let mut end = place;
            for _ in 0..count {
                let length = usize::from(*run.get(end)?);
                if length == 0 || end + length - place > longest {
                    return None;
                }
                end += length;
            }
            Some(end)
        };
        // The grams that stand often, a word more at a time: a gram is
        // counted only where the grams it begins and ends with stand often.
        let mut often: Vec<Keyed<u32>> = Vec::with_capacity(longest);
        for count in 1..=longest {
            let mut counts: Keyed<u32> = Keyed::default();
            for place in 0..tokens.len() {
                if run[place] == 0 {
                    continue;
                }
                let Some(end) = ends(place, count) else {
                    continue;
                };
                if count > 1 {
                    let shorter = &often[count - 2];
                    let second = place + usize::from(run[place]);
                    let Some(last) = ends(place, count - 1) else {
                        continue;
                    };
                    if !shorter.contains_key(&key(&tokens[place..last]))
                        || !shorter.contains_key(&key(&tokens[second..end]))
                    {
                        continue;
                    }
                }
                *counts.entry(key(&tokens[place..end])).or_insert(0) += 1;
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
        // The families that begin within `window` tokens of each stand of a
        // gram, before its first token or after its last: `class_at` marks
        // each place with the families that begin there.
        let near_of = |class_at: &[u32]| -> Vec<u32> {
            let mut marks = vec![0u32; tokens.len() + 1];
            let mut inside = vec![0u32; words.len()];
            let mut mark = 0u32;
            for place in (0..tokens.len()).rev() {
                let mut entering = class_at[place];
                while entering != 0 {
                    let family = entering.trailing_zeros() as usize;
                    inside[family] += 1;
                    mark |= 1 << family;
                    entering &= entering - 1;
                }
                if place + window < tokens.len() {
                    let mut leaving = class_at[place + window];
                    while leaving != 0 {
                        let family = leaving.trailing_zeros() as usize;
                        inside[family] -= 1;
                        if inside[family] == 0 {
                            mark &= !(1 << family);
                        }
                        leaving &= leaving - 1;
                    }
                }
                marks[place] = mark;
            }
            let before = |place: usize| -> u32 {
                if place >= window {
                    return marks[place - window];
                }
                class_at[..place].iter().fold(0, |mark, &at| mark | at)
            };
            let mut near = vec![0u32; stands.len() * words.len()];
            for place in 0..tokens.len() {
                let mut end = place;
                for numbers in &number {
                    let length = run.get(end).copied().map_or(0, usize::from);
                    if length == 0 || end + length - place > longest {
                        break;
                    }
                    end += length;
                    let Some(&at) = numbers.get(&key(&tokens[place..end])) else {
                        break;
                    };
                    let mut mark = before(place) | marks[end];
                    while mark != 0 {
                        let word = mark.trailing_zeros() as usize;
                        near[at as usize * words.len() + word] += 1;
                        mark &= mark - 1;
                    }
                }
            }
            near
        };
        // The word each gram is kin to, a step at a time: at the first step
        // a family is its word, and at each later step the word and every
        // gram kin to it so far; a gram kin to a word stays kin to it.
        let total = tokens.len() as u128;
        let mut order: Vec<usize> = (0..words.len()).collect();
        order.sort_by_key(|&index| words[index]);
        // A word of the kept turns is taken after every word of a frame.
        let later: Vec<bool> = words.iter().map(|word| asked.contains(word)).collect();
        let mut kin_of = vec![u32::MAX; stands.len()];
        let mut class_at = vec![0u32; tokens.len()];
        let mut family_stands: Vec<Vec<u64>> = Vec::with_capacity(steps as usize);
        let mut kin_by_step: Vec<Vec<u64>> = Vec::with_capacity(steps as usize);
        for step in 0..steps {
            let by_values = step > 0 && !valued.is_empty();
            let mut class_stands = vec![0u64; words.len()];
            for place in 0..tokens.len() {
                let mut mark = match word_of[usize::from(tokens[place])] {
                    usize::MAX => 0u32,
                    index => 1 << index,
                };
                if by_values {
                    let length = usize::from(begins[place]);
                    mark = match length {
                        0 => 0,
                        _ if length > longest => 0,
                        _ => valued
                            .get(&key(&tokens[place..place + length]))
                            .copied()
                            .unwrap_or(0),
                    };
                }
                let mut end = place;
                for numbers in number.iter().filter(|_| !by_values) {
                    let length = run.get(end).copied().map_or(0, usize::from);
                    if length == 0 || end + length - place > longest {
                        break;
                    }
                    end += length;
                    let Some(&at) = numbers.get(&key(&tokens[place..end])) else {
                        break;
                    };
                    if kin_of[at as usize] != u32::MAX {
                        mark |= 1 << kin_of[at as usize];
                    }
                }
                class_at[place] = mark;
                while mark != 0 {
                    class_stands[mark.trailing_zeros() as usize] += 1;
                    mark &= mark - 1;
                }
            }
            let near = near_of(&class_at);
            let mut found = vec![0u64; words.len()];
            for at in 0..stands.len() {
                if kin_of[at] != u32::MAX {
                    continue;
                }
                let gram_stands = u64::from(stands[at]);
                let mut best: Option<(usize, u64)> = None;
                for &index in &order {
                    let count = u64::from(near[at * words.len() + index]);
                    let chance = u128::from(gram_stands)
                        * u128::from(class_stands[index])
                        * 2
                        * window as u128
                        * u128::from(times);
                    if count < u64::from(least) || u128::from(count) * total <= chance {
                        continue;
                    }
                    let better = best.is_none_or(|(held, held_count)| {
                        if later[held] != later[index] {
                            return later[held];
                        }
                        more(count, class_stands[index], held_count, class_stands[held])
                    });
                    if better {
                        best = Some((index, count));
                    }
                }
                if let Some((index, _)) = best {
                    found[index] += 1;
                    kin_of[at] = index as u32;
                }
            }
            family_stands.push(class_stands);
            kin_by_step.push(found);
        }
        drop(class_at);
        let mut grams: Vec<(Vec<u32>, u32)> = Vec::new();
        let mut kin_by_word = vec![0u64; words.len()];
        for numbers in &number {
            for (&gram, &at) in numbers {
                let index = kin_of[at as usize];
                if index == u32::MAX {
                    continue;
                }
                let mut read = Vec::new();
                let mut rest = gram;
                while rest != 0 {
                    read.push((rest & 0x1_ffff) as u32 - 1);
                    rest >>= 17;
                }
                read.reverse();
                grams.push((read, words[index as usize]));
                kin_by_word[index as usize] += 1;
            }
        }
        grams.sort_unstable();
        let kin = Self {
            window: window as u32,
            least,
            longest: longest as u32,
            times,
            steps,
            values: value_words,
            marks: cut.clone(),
            grams,
            whole: Vec::new(),
        };
        let counted = Counted {
            tokens: tokens.len() as u64,
            words: words.to_vec(),
            word_stands,
            frequent,
            kin_by_word,
            kin_by_step,
            family_stands,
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
            steps: 0,
            values: 0,
            marks: Marks::default(),
            grams,
            whole: Vec::new(),
        }
    }
    /// This table with the grams of `other` it does not hold, kept as its
    /// whole words: beside the runs of tokens the reader does not hold
    /// (this table, a token at a time), the whole words that hold a piece
    /// the reader holds (`other`, a word at a time, whose marks are kept).
    /// A gram of both keeps the word of this table: a word at a time it is
    /// counted only where it stands whole, and may be kin to another word.
    /// Tables under different bars are refused. With `bare`, a gram of
    /// `other` is taken only where no run of its tokens is a gram of this
    /// table: a whole word is a gram where its pieces are kin to nothing.
    pub fn joined(mut self, other: &Self, bare: bool) -> Result<Self, String> {
        let bars = |kin: &Self| {
            [
                kin.window,
                kin.least,
                kin.longest,
                kin.times,
                kin.steps,
                kin.values,
            ]
        };
        if bars(&self) != bars(other) || !self.whole.is_empty() || !self.marks.is_empty() {
            return Err("the tables are counted under different bars".into());
        }
        self.whole = other
            .grams
            .iter()
            .filter(|(gram, _)| {
                self.word(gram).is_none() && !(bare && !self.words(gram).is_empty())
            })
            .cloned()
            .collect();
        self.marks = other.marks.clone();
        Ok(self)
    }
    /// This table with turns cut into words by `marks`.
    pub fn cut_by(mut self, marks: Marks) -> Self {
        self.marks = marks;
        self
    }
    pub fn len(&self) -> usize {
        self.grams.len() + self.whole.len()
    }
    pub fn is_empty(&self) -> bool {
        self.grams.is_empty() && self.whole.is_empty()
    }
    /// The word `gram` is kin to.
    pub fn word(&self, gram: &[u32]) -> Option<u32> {
        Self::word_of(&self.grams, gram)
    }
    /// The word the whole words `gram` are kin to ([`Kin::joined`]).
    pub fn whole_word(&self, gram: &[u32]) -> Option<u32> {
        Self::word_of(&self.whole, gram)
    }
    fn word_of(grams: &[(Vec<u32>, u32)], gram: &[u32]) -> Option<u32> {
        let at = grams
            .binary_search_by(|(held, _)| held.as_slice().cmp(gram))
            .ok()?;
        let (_, word) = &grams[at];
        Some(*word)
    }
    /// The words the grams of `turn` are kin to, one a gram, in the order
    /// the grams stand: from each place where a word begins the longest
    /// kin gram of whole words is taken and the read goes on after it; a
    /// word that begins none is passed over. A joined table
    /// ([`Kin::joined`]) reads its own grams a token at a time and its
    /// whole words only where a word begins and ends, the longer of the
    /// two from each place, its own on a tie.
    pub fn words(&self, turn: &[u32]) -> Vec<u32> {
        let cut = self.marks.lengths(turn.len(), |place| turn[place]);
        let longest = self.longest as usize;
        // The longest run of whole words from `place` in `grams`.
        let of_words = |grams: &[(Vec<u32>, u32)], place: usize| {
            let mut found = None;
            let mut end = place;
            while end < turn.len() && cut[end] > 0 {
                end += usize::from(cut[end]);
                if end - place > longest {
                    break;
                }
                if let Some(word) = Self::word_of(grams, &turn[place..end]) {
                    found = Some((end, word));
                }
            }
            found
        };
        // The longest run of tokens from `place` in `grams`.
        let of_tokens = |grams: &[(Vec<u32>, u32)], place: usize| {
            let most = longest.min(turn.len() - place);
            (1..=most).rev().find_map(|length| {
                let end = place + length;
                Some((end, Self::word_of(grams, &turn[place..end])?))
            })
        };
        let mut words = Vec::new();
        let mut place = 0;
        while place < turn.len() {
            let (found, pass) = if self.whole.is_empty() {
                (of_words(&self.grams, place), usize::from(cut[place]).max(1))
            } else {
                let own = of_tokens(&self.grams, place);
                let whole = of_words(&self.whole, place);
                let longer = match (own, whole) {
                    (Some((own_end, _)), Some((whole_end, _))) if whole_end > own_end => whole,
                    (None, whole) => whole,
                    (own, _) => own,
                };
                (longer, 1)
            };
            match found {
                Some((end, word)) => {
                    words.push(word);
                    place = end;
                }
                None => place += pass,
            }
        }
        words
    }
    /// The table as one file: the header, every gram with its word, the
    /// whole words of a joined table, the marks, and the sha256 of all
    /// before it.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        for word in [
            self.window,
            self.least,
            self.longest,
            self.times,
            self.steps,
            self.values,
        ] {
            bytes.extend(word.to_le_bytes());
        }
        for grams in [&self.grams, &self.whole] {
            bytes.extend((grams.len() as u32).to_le_bytes());
            for (gram, word) in grams {
                bytes.extend((gram.len() as u32).to_le_bytes());
                for token in gram {
                    bytes.extend(token.to_le_bytes());
                }
                bytes.extend(word.to_le_bytes());
            }
        }
        bytes.extend((self.marks.marks.len() as u32).to_le_bytes());
        bytes.extend(&self.marks.marks);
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
            .filter(|&body| body >= MAGIC.len() + 36)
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
        let (window, least, longest, times, steps) = (next()?, next()?, next()?, next()?, next()?);
        let values = next()?;
        let mut lists = Vec::with_capacity(2);
        for _ in 0..2 {
            let count = next()?;
            let mut grams = Vec::new();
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
            let unordered = grams.windows(2).any(|pair| {
                let [(earlier, _), (later, _)] = pair else {
                    return true;
                };
                earlier >= later
            });
            if unordered {
                return Err(refused());
            }
            lists.push(grams);
        }
        let many = next()? as usize;
        let marks = bytes[..body]
            .get(at..at.checked_add(many).ok_or_else(refused)?)
            .ok_or_else(refused)?;
        let marks = Marks::of(marks.to_vec()).map_err(|_| refused())?;
        let (Some(whole), Some(grams)) = (lists.pop(), lists.pop()) else {
            return Err(refused());
        };
        if at + many != body {
            return Err(refused());
        }
        Ok(Self {
            window,
            least,
            longest,
            times,
            steps,
            values,
            marks,
            grams,
            whole,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Holds, Kin, Marks, BEGINS, JOINS};

    /// A count where every token is a word of its own.
    fn count(held: &[u32], times: u32) -> Kin {
        let holds = Holds {
            marks: &Marks::default(),
            held,
            whole: &[],
            words: &[7, 8],
            values: &[],
            asked: &[],
        };
        let (kin, _) = Kin::count(&stream(), holds, 3, 8, 3, times, 1).unwrap();
        kin
    }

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
    fn a_word_of_the_kept_turns_is_taken_after_a_word_of_a_frame() {
        // 50 stands beside 7 and 9 at every stand; 7 stands twice more a
        // round away from it, so 50 stands near 9 for more of its count.
        // 60 stands beside 9 alone.
        let mut tokens: Vec<u16> = Vec::new();
        for round in 0..40u16 {
            tokens.extend([1, 2, 50, 3, 7, 9, 4, 2]);
            tokens.extend([20 + round % 9, 21, 22, 23, 24, 25, 26, 27]);
            tokens.extend([1, 7, 2, 3, 4, 7, 2, 3]);
            tokens.extend([30 + round % 7, 31, 32, 33, 34, 35, 36, 37]);
            tokens.extend([2, 9, 1, 60, 3, 4, 1, 2]);
            tokens.extend([40 + round % 5, 41, 42, 43, 44, 45, 46, 47]);
        }
        let held = [1, 2, 3, 4, 7, 9];
        let count = |asked: &[u32]| {
            let holds = Holds {
                marks: &Marks::default(),
                held: &held,
                whole: &[],
                words: &[7, 9],
                values: &[],
                asked,
            };
            Kin::count(&tokens, holds, 3, 8, 3, 1, 1).unwrap()
        };
        let (kin, counted) = count(&[]);
        assert_eq!(counted.word_stands, [120, 80]);
        assert_eq!(kin.word(&[50]), Some(9));
        // With 9 a word of the kept turns, 50 is kin to the word of the
        // frame, and 60, kin to no other word, stays kin to 9.
        let (kin, _) = count(&[9]);
        assert_eq!(kin.word(&[50]), Some(7));
        assert_eq!(kin.word(&[60]), Some(9));
    }

    #[test]
    fn a_gram_is_kin_to_the_word_it_stands_near_beyond_chance() {
        let held = [1, 2, 3, 4, 7, 8];
        let holds = Holds {
            marks: &Marks::default(),
            held: &held,
            whole: &[],
            words: &[7, 8],
            values: &[],
            asked: &[],
        };
        let (kin, counted) = Kin::count(&stream(), holds, 3, 8, 3, 1, 1).unwrap();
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
        let four = count(&held, 4);
        assert_eq!(four.word(&[50, 51]), Some(7));
        let eight = count(&held, 8);
        assert_eq!(eight.word(&[50, 51]), None);
        assert!(eight.is_empty());
    }

    #[test]
    fn a_table_is_read_back_and_a_changed_one_refused() {
        let held = [1, 2, 3, 4, 7, 8];
        let kin = count(&held, 1);
        assert!(!kin.is_empty());
        let bytes = kin.to_bytes();
        assert_eq!(Kin::from_bytes(&bytes).unwrap(), kin);
        let mut changed = bytes.clone();
        changed[20] ^= 1;
        assert!(Kin::from_bytes(&changed).is_err());
        assert!(Kin::from_bytes(&bytes[..bytes.len() - 1]).is_err());
        // Counted twice, the same bytes.
        assert_eq!(count(&held, 1).to_bytes(), bytes);
    }

    /// Cut into words, a word of two tokens is a gram though the reader
    /// holds its first token, and no gram where it holds the word whole.
    #[test]
    fn a_whole_word_is_a_gram_though_the_reader_holds_a_piece_of_it() {
        // 51 joins the word 50 begins; every other token begins a word.
        let mut marks = vec![BEGINS; 64];
        marks[51] = JOINS;
        let marks = Marks::of(marks).unwrap();
        assert!(Marks::of(vec![3]).is_err());
        assert_eq!(marks.whole(&[9, 50, 51, 60]), [&[50, 51][..]]);
        let held = [1, 2, 3, 4, 7, 8, 50];
        let count = |marks: &Marks, whole: &[Vec<u32>]| {
            let holds = Holds {
                marks,
                held: &held,
                whole,
                words: &[7, 8],
                values: &[],
                asked: &[],
            };
            Kin::count(&stream(), holds, 3, 8, 3, 1, 1).unwrap()
        };
        // A token at a time, the held 50 cuts the gram to its second token.
        let (pieces, _) = count(&Marks::default(), &[]);
        assert_eq!(pieces.word(&[50, 51]), None);
        assert_eq!(pieces.word(&[51]), Some(7));
        // A word at a time, the whole word is the gram and its piece none.
        let (words, _) = count(&marks, &[]);
        assert_eq!(words.word(&[50, 51]), Some(7));
        assert_eq!(words.word(&[51]), None);
        assert_eq!(words.word(&[50]), None);
        assert_eq!(words.word(&[60]), Some(8));
        assert_eq!(words.words(&[9, 50, 51, 9, 60, 21]), [7, 8]);
        // A piece that begins the turn is a word of its own and no gram.
        assert_eq!(words.words(&[51, 50, 51]), [7]);
        // Held whole, the word is in no gram.
        let (held_whole, _) = count(&marks, &[vec![50, 51]]);
        assert_eq!(held_whole.word(&[50, 51]), None);
        assert_eq!(held_whole.word(&[60]), Some(8));
        // The two as one: the whole word and the piece are both grams, read
        // a token at a time; tables under different bars are refused.
        let both = pieces.clone().joined(&words, false).unwrap();
        assert_eq!(both.whole_word(&[50, 51]), Some(7));
        assert_eq!(both.word(&[50, 51]), None);
        assert_eq!(both.word(&[51]), Some(7));
        assert_eq!(both.len(), pieces.len() + 1);
        assert_eq!(both.words(&[9, 50, 51, 9, 51, 60]), [7, 7, 8]);
        assert_eq!(Kin::from_bytes(&both.to_bytes()).unwrap(), both);
        assert!(pieces
            .clone()
            .joined(&Kin::of(Vec::new(), 3), false)
            .is_err());
        // A gram of both keeps the word of the first.
        let grams = vec![(vec![51], 8), (vec![50, 51], 8), (vec![40, 41], 8)];
        let mut other = Kin::of(grams, 3).cut_by(marks.clone());
        (other.window, other.least, other.times, other.steps) = (3, 8, 1, 1);
        let kept = pieces.clone().joined(&other, false).unwrap();
        assert_eq!(kept.word(&[51]), Some(7));
        assert_eq!(kept.whole_word(&[50, 51]), Some(8));
        // Bare, a word is taken only where its pieces are kin to nothing.
        let bare = pieces.clone().joined(&other, true).unwrap();
        assert_eq!(bare.whole_word(&[50, 51]), None);
        assert_eq!(bare.whole_word(&[40, 41]), Some(8));
        assert_eq!(bare.words(&[50, 51, 40, 41]), [7, 8]);
        // A whole word is read only where a word begins and ends: not as
        // the first tokens of a longer word, nor inside one.
        let mut longer = vec![BEGINS; 64];
        (longer[51], longer[52]) = (JOINS, JOINS);
        let word = Kin::of(vec![(vec![50, 51], 8)], 3).cut_by(Marks::of(longer).unwrap());
        let only = Kin::of(Vec::new(), 3).joined(&word, false).unwrap();
        assert_eq!(only.words(&[9, 50, 51, 9]), [8]);
        assert!(only.words(&[9, 50, 51, 52, 9]).is_empty());
        assert!(only.words(&[9, 52, 50, 51]).len() == 1);
        assert_eq!(Kin::from_bytes(&only.to_bytes()).unwrap(), only);
        // The marks are kept with the table.
        let read = Kin::from_bytes(&words.to_bytes()).unwrap();
        assert_eq!(read, words);
        assert_eq!(read.words(&[9, 50, 51, 9, 60, 21]), [7, 8]);
    }

    /// A gram that never stands near the word is kin to it at the second
    /// step, where it stands near a gram that is kin to the word.
    #[test]
    fn a_gram_is_kin_at_the_second_step_to_the_word_whose_kin_it_stands_near() {
        // 50 stands three tokens before 7; 70 stands two before 50 and
        // never within three of 7.
        let mut tokens: Vec<u16> = Vec::new();
        for round in 0..40u16 {
            tokens.extend([70, 1, 50, 2, 3, 7]);
            tokens.extend([20 + round % 4, 21, 22, 23, 24, 25, 26, 27]);
            tokens.extend([24 + round % 3, 21, 22, 23, 24, 25, 26, 27]);
        }
        let held = [1, 2, 3, 7, 20, 21, 22, 23, 24, 25, 26, 27];
        let count = |steps: u32| {
            let holds = Holds {
                marks: &Marks::default(),
                held: &held,
                whole: &[],
                words: &[7],
                values: &[],
                asked: &[],
            };
            Kin::count(&tokens, holds, 3, 8, 3, 1, steps).unwrap()
        };
        let (one, _) = count(1);
        assert_eq!(one.word(&[50]), Some(7));
        assert_eq!(one.word(&[70]), None);
        let (two, counted) = count(2);
        assert_eq!(two.word(&[50]), Some(7));
        assert_eq!(two.word(&[70]), Some(7));
        assert_eq!(counted.kin_by_step, [[1], [1]]);
        // The family of 7 is 7 alone, then 7 and 50.
        assert_eq!(counted.family_stands, [[40], [80]]);
        assert_eq!(Kin::from_bytes(&two.to_bytes()).unwrap(), two);
        // Tables counted in different steps are not joined, and no count
        // is made in no step.
        assert!(one.clone().joined(&two, false).is_err());
        let holds = Holds {
            marks: &Marks::default(),
            held: &held,
            whole: &[],
            words: &[7],
            values: &[],
            asked: &[],
        };
        assert!(Kin::count(&tokens, holds, 3, 8, 3, 1, 0).is_err());
    }

    /// Counted by values, a gram is kin at the second step to the word
    /// whose told values it stands near, and to no word by its kin.
    #[test]
    fn a_gram_is_kin_to_the_word_whose_told_values_it_stands_near() {
        // 50 stands three tokens before 7; 70 stands beside the value 90
        // and near neither 7 nor 50.
        let mut tokens: Vec<u16> = Vec::new();
        for round in 0..40u16 {
            tokens.extend([1, 50, 2, 3, 7]);
            tokens.extend([20 + round % 4, 21, 22, 23, 24, 25, 26, 27]);
            tokens.extend([70, 1, 90, 2]);
            tokens.extend([24 + round % 3, 21, 22, 23, 24, 25, 26, 27]);
        }
        let held = [1, 2, 3, 7, 20, 21, 22, 23, 24, 25, 26, 27, 90];
        let values = [(7, vec![vec![90]])];
        let count = |steps: u32, values: &[(u32, Vec<Vec<u32>>)]| {
            let holds = Holds {
                marks: &Marks::default(),
                held: &held,
                whole: &[],
                words: &[7],
                values,
                asked: &[],
            };
            Kin::count(&tokens, holds, 3, 8, 3, 1, steps)
        };
        let (kin_alone, _) = count(2, &[]).unwrap();
        assert_eq!(kin_alone.word(&[50]), Some(7));
        assert_eq!(kin_alone.word(&[70]), None);
        let (by_values, counted) = count(2, &values).unwrap();
        assert_eq!(by_values.word(&[50]), Some(7));
        assert_eq!(by_values.word(&[70]), Some(7));
        assert_eq!(by_values.values, 1);
        // The family at the second step is the value alone.
        assert_eq!(counted.family_stands, [[40], [40]]);
        assert_eq!(Kin::from_bytes(&by_values.to_bytes()).unwrap(), by_values);
        assert!(kin_alone.clone().joined(&by_values, false).is_err());
        // A count by values is made in two steps, for words it counts.
        assert!(count(1, &values).is_err());
        assert!(count(2, &[(9, vec![vec![90]])]).is_err());
    }
}
