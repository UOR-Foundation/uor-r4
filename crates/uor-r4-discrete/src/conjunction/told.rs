//! Told turns no frame reads, read by two counts of a wider token stream.
//!
//! A reader reads a told turn as its nearest frame
//! ([`super::route::Frames::told`]): the frame's last word must stand in the
//! turn. "My money comes from being ▢." holds no such word, so nothing the
//! reader holds says where its value begins or which fact it tells. Two
//! counts of a wider stream can.
//!
//! **Where the value begins.** The body of the turn (the turn short of the
//! tail it ends in) is cut into words by the tokenizer's marks
//! ([`Marks`]). The anchor is the last word of one token the reader holds in
//! a frame or a kept turn ([`super::Asked::kin_held_told`]), or the body's
//! first place where there is none. A linking word is one what comes after
//! which is what comes after the last word of a frame, at or over a bar
//! times chance ([`super::follows::Follows::over`]). The value begins after
//! the first run of linking words that begins at or after the anchor; a
//! linking word is taken only with a word after it. No such run, and the
//! turn is not read.
//!
//! **Which fact it tells.** Each word of the body before that start that
//! holds no held token is a gram. For a gram `g` and a word `w` the table is
//! counted for, `near(g, w)` is the places `g` stands with a stand of `w`
//! beginning within `window` tokens before its first token or after its
//! last, each place counted once a word. The pair is kept where
//! `near >= least` and
//! `near * tokens > times * stands(g) * stands(w) * 2 * window`. Of the
//! kept pairs of the turn's grams the one of the greatest
//! `near / (stands(g) * stands(w))`, compared by cross-multiplying whole
//! numbers, names the word, and the turn is read under the first head
//! listed for that word that begins as the turn begins. Two pairs as near
//! as each other that name two words, and the turn is not read.
//!
//! **A word that names itself.** A word the questions ask by
//! ([`super::Asked::kin_asked`]) is held by the reader, so it is no gram
//! and no count places a statement that holds it: "The place we call home
//! became ▢." holds `home`. Such a word is listed with itself as a pair:
//! it stands with itself wherever it stands, `near = stands`, and is
//! weighed by the same measure, `1 / stands(w)`, so a common one weighs
//! little.
//!
//! **Two turns of one fact.** Of two turns of a prompt the table reads as
//! telling the same names, the one whose pair stands nearer keeps them and
//! the other is read again by its nearest pair that tells other names
//! ([`Told::place_by`], [`super::route::Frames::route_by`]).
//!
//! **A frame that cuts inside a word.** A frame meets a turn where its
//! head's last word stands in it, and by tokens alone ` in` stands in
//! ` instructor`: the frame "I live in" cut that value in two and read the
//! turn as a home. With a table a frame reads by the table's marks
//! ([`super::route::Frames::told_by`]): a cut inside a word of the turn is
//! no cut, the frame does not read the turn, and the table does.
//!
//! **A frame met by its wording alone.** A frame meets a turn where its
//! head's last word stands in it, and the last word of "My current job has
//! changed to" is ` to`: a statement of a home that ends in ` to`, or holds
//! it, was read as a job. With a table a head that tells names is
//! met only where the turn holds one of them at or before that word
//! ([`super::route::Frames::told_by`]); the frame does not read the turn,
//! and the table does. A head of the wording alone (` I am`) tells no name
//! and is met as before.
//!
//! **One word between two links.** A frame cuts a turn after its head's
//! last word, and in "Most mornings at the clinic I am greeted as ▢" that
//! word is ` am`: the frame read "greeted as ▢" for the value. ` am` links
//! and so does ` as`, and one word stands between them. With a table,
//! where one word that does not link stands at a frame's cut and a run of
//! linking words follows it, each taken only with a word after it, the
//! value begins after that run ([`Told::past_one_word`],
//! [`super::route::Frames::told_with`]). Two words before the link, or
//! none, and the cut stands. Nothing in the counts tells "greeted as ▢"
//! from a value whose second word links ("head of ▢"): such a value loses
//! its first two words. [`Told::place`] is not changed by this.
//!
//! **Withdrawn.** A second panel by another hand held seven values whose
//! second word links ("head of sales", "Port of Spain", "Hay on Wye"), and
//! under the grammar's own statements every row that asked for one of them
//! was answered without its first two words. No frame moves its cut now
//! ([`super::route::Frames::told_with`]) and "greeted as ▢" is read as it
//! was before the rule. [`Told::past_one_word`] still says where the rule
//! would cut; no reader calls it.
//!
//! **A frame of the wording alone.** A frame whose head is words of the
//! wording alone ("For work I ▢") tells no name and is met by its last
//! word, so it met every statement that holds ` I` and cut it there: "For
//! the past few years I have worked as ▢" was read as "For work I" and
//! "have worked as ▢", before the table was asked. With a table such a
//! frame does not take a turn the table reads
//! ([`super::route::Frames::route_by`]): the table's read stands, and the
//! frame's where the table reads nothing. A frame that tells names reads
//! its turn before the table, as before.
//!
//! **A link that takes the anchor.** The value is looked for after a run
//! of linking words at or after the anchor, and "The neighbours on my
//! street all call home ▢" ends in its anchor: ` call` links, the word it
//! is taken with is ` home`, a word that names itself, and no link stands
//! after it. The first link past the anchor was then one inside the value,
//! which was cut there, and a value that holds no link left the turn
//! unread. Where a linking word ends at the anchor and the anchor names
//! itself, the value begins after the anchor and the run of linking words
//! that follows it, if any ([`Told::place_by`]). An anchor that does not
//! name itself, or one no link ends at, is read as before. Nothing in the
//! counts tells "call home ▢" from "call home these days ▢": words between
//! the anchor and the value are read as the value's.
//!
//! The words are the reader's own ([`super::Asked::told_words`]): no word,
//! link or pair is listed by hand, and nothing is scaled, squashed or
//! normalised. The table is counted for one reader and kept in a file
//! beside it ([`super::Asked::read_told`]).

use super::follows::{key, word_of};
use super::kin::Marks;
use sha2::{Digest, Sha256};
use std::collections::HashMap;

const MAGIC: &[u8; 8] = b"UORTOLD1";
/// Most words a table is counted for.
pub const WORDS_MOST: usize = 32;
/// Longest gram or word: six tokens of 17 bits.
pub const LONGEST_MOST: usize = 6;
/// Most tokens a listed head holds.
const HEAD_MOST: usize = 64;

/// A word the table is counted for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    /// Its tokens.
    pub word: Vec<u32>,
    /// Places it stands in the stream, as a run of tokens.
    pub stands: u64,
    /// The heads a turn that tells it is read under, the first that begins
    /// as the turn begins.
    pub heads: Vec<Vec<u32>>,
}

/// A gram that stands near a word more often than the bar times chance.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Near {
    /// The gram: a whole word of the stream.
    pub gram: Vec<u32>,
    /// Index of the word in [`Told::words`].
    pub word: u32,
    /// Places the gram stands with the word near.
    pub near: u64,
    /// Places the gram stands.
    pub stands: u64,
}

/// The bars of a count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bars {
    /// Tokens before a gram and after it a word may begin in.
    pub window: u32,
    /// Fewest places a pair stands near.
    pub least: u32,
    /// Longest gram, in tokens.
    pub longest: u32,
    /// Times chance a kept pair stands over.
    pub times: u32,
}

/// How a body was read ([`Told::place`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed<'a> {
    /// Where the value begins in the body.
    pub cut: usize,
    /// The pair that names the word.
    pub by: &'a Near,
    /// The word.
    pub word: &'a Word,
}

impl Placed<'_> {
    /// How near the pair stands that names the word.
    pub fn nearness(&self) -> Nearness {
        Nearness {
            near: self.by.near,
            under: u128::from(self.by.stands) * u128::from(self.word.stands),
        }
    }
}

/// How near a pair stands: `near / (stands(gram) * stands(word))`, kept as
/// its two whole numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nearness {
    near: u64,
    under: u128,
}

impl Nearness {
    /// Whether this pair stands nearer than `other`, cross-multiplied.
    pub fn than(&self, other: &Nearness) -> std::cmp::Ordering {
        (u128::from(self.near) * other.under).cmp(&(u128::from(other.near) * self.under))
    }
}

/// The table: the reader's held tokens, the linking words, the words and
/// the pairs that stand near (module doc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    pub bars: Bars,
    /// Tokens of the counted stream.
    pub tokens: u64,
    marks: Marks,
    held: Vec<u32>,
    links: Vec<Vec<u32>>,
    words: Vec<Word>,
    near: Vec<Near>,
}

impl Told {
    /// Counts `tokens` for `words`, each with the heads it is read under.
    /// `held` are the tokens the reader holds in a frame or a kept turn and
    /// `links` the linking words (module doc).
    pub fn count(
        tokens: &[u16],
        marks: &Marks,
        mut held: Vec<u32>,
        mut links: Vec<Vec<u32>>,
        words: Vec<(Vec<u32>, Vec<Vec<u32>>)>,
        own: &[Vec<u32>],
        bars: Bars,
    ) -> Result<Self, String> {
        let longest = bars.longest as usize;
        if longest == 0 || longest > LONGEST_MOST {
            return Err(format!("longest is 1 to {LONGEST_MOST}"));
        }
        if bars.window == 0 || bars.times == 0 {
            return Err("the window and the times are at least 1".into());
        }
        if words.is_empty() || words.len() > WORDS_MOST {
            return Err(format!(
                "{} words: 1 to {WORDS_MOST} are counted",
                words.len()
            ));
        }
        let mut runs: Vec<Vec<u16>> = Vec::with_capacity(words.len());
        for (word, heads) in &words {
            if word.is_empty() || word.len() > longest {
                return Err(format!("a word holds 1 to {longest} tokens"));
            }
            if heads.iter().any(|head| head.len() > HEAD_MOST) {
                return Err(format!("a head holds at most {HEAD_MOST} tokens"));
            }
            let run: Vec<u16> = word
                .iter()
                .map(|&token| u16::try_from(token).map_err(|_| "a token is past 16 bits"))
                .collect::<Result<_, _>>()?;
            if runs.contains(&run) {
                return Err("a word is given twice".into());
            }
            runs.push(run);
        }
        held.sort_unstable();
        held.dedup();
        links.sort_unstable();
        links.dedup();
        // Where each word stands in the stream, in order.
        let mut starts: Vec<Vec<usize>> = vec![Vec::new(); runs.len()];
        let mut by_first: HashMap<u16, Vec<usize>> = HashMap::new();
        for (index, run) in runs.iter().enumerate() {
            by_first.entry(run[0]).or_default().push(index);
        }
        for (place, token) in tokens.iter().enumerate() {
            let Some(begun) = by_first.get(token) else {
                continue;
            };
            for &index in begun {
                if tokens[place..].starts_with(&runs[index]) {
                    starts[index].push(place);
                }
            }
        }
        let mut is_held = vec![false; usize::from(u16::MAX) + 1];
        for &token in &held {
            if let Ok(token) = u16::try_from(token) {
                is_held[usize::from(token)] = true;
            }
        }
        // Each gram: the places it stands and, a word, the places it stands
        // with the word near.
        let lengths = marks.lengths(tokens.len(), |place| u32::from(tokens[place]));
        let many = runs.len();
        let window = bars.window as usize;
        let mut ids: HashMap<u128, usize> = HashMap::new();
        let mut stands: Vec<u64> = Vec::new();
        let mut near: Vec<u32> = Vec::new();
        // For each word, the first of its stands at or after the place.
        let mut next = vec![0usize; many];
        for place in 0..tokens.len() {
            let length = usize::from(lengths[place]);
            let gram = &tokens[place..place + length];
            if length == 0 || length > longest {
                continue;
            }
            if gram.iter().any(|&token| is_held[usize::from(token)]) {
                continue;
            }
            let id = *ids.entry(key(gram)).or_insert_with(|| {
                stands.push(0);
                near.resize(near.len() + many, 0);
                stands.len() - 1
            });
            stands[id] += 1;
            let after = place + length;
            for word in 0..many {
                let of = &starts[word];
                while next[word] < of.len() && of[next[word]] < place {
                    next[word] += 1;
                }
                let before = next[word] > 0 && of[next[word] - 1] + window >= place;
                let mut later = next[word];
                while later < of.len() && of[later] < after {
                    later += 1;
                }
                if before || (later < of.len() && of[later] < after + window) {
                    near[id * many + word] = near[id * many + word].saturating_add(1);
                }
            }
        }
        let words: Vec<Word> = words
            .into_iter()
            .zip(&starts)
            .map(|((word, heads), starts)| Word {
                word,
                stands: starts.len() as u64,
                heads,
            })
            .collect();
        let mut kept: Vec<Near> = Vec::new();
        for (&gram, &id) in &ids {
            for (word, held) in words.iter().enumerate() {
                let count = u64::from(near[id * many + word]);
                let chance = u128::from(bars.times)
                    * u128::from(stands[id])
                    * u128::from(held.stands)
                    * 2
                    * u128::from(bars.window);
                if count >= u64::from(bars.least)
                    && u128::from(count) * tokens.len() as u128 > chance
                {
                    kept.push(Near {
                        gram: word_of(gram),
                        word: word as u32,
                        near: count,
                        stands: stands[id],
                    });
                }
            }
        }
        // A word that names itself stands with itself wherever it stands.
        for (index, word) in words.iter().enumerate() {
            if own.contains(&word.word) && word.stands >= u64::from(bars.least) {
                kept.retain(|pair| !(pair.word as usize == index && pair.gram == word.word));
                kept.push(Near {
                    gram: word.word.clone(),
                    word: index as u32,
                    near: word.stands,
                    stands: word.stands,
                });
            }
        }
        kept.sort_unstable();
        Ok(Self {
            bars,
            tokens: tokens.len() as u64,
            marks: marks.clone(),
            held,
            links,
            words,
            near: kept,
        })
    }
    /// The words the table is counted for.
    pub fn words(&self) -> &[Word] {
        &self.words
    }
    /// The kept pairs, in gram order.
    pub fn near(&self) -> &[Near] {
        &self.near
    }
    /// The linking words, in word order.
    pub fn links(&self) -> &[Vec<u32>] {
        &self.links
    }
    /// The tokens the reader holds in a frame or a kept turn, in order.
    pub fn held(&self) -> &[u32] {
        &self.held
    }
    /// The kept pairs of one gram, in word order.
    pub fn pairs(&self, gram: &[u32]) -> &[Near] {
        let from = self
            .near
            .partition_point(|pair| pair.gram.as_slice() < gram);
        let many = self.near[from..]
            .iter()
            .take_while(|pair| pair.gram.as_slice() == gram)
            .count();
        &self.near[from..from + many]
    }
    /// The marks the table cuts a body into words by.
    pub fn marks(&self) -> &Marks {
        &self.marks
    }
    /// Whether the first pair stands nearer than the second: the greater
    /// `near / (stands(gram) * stands(word))`, cross-multiplied.
    fn nearer(&self, first: &Near, second: &Near) -> std::cmp::Ordering {
        let under = |pair: &Near| {
            u128::from(pair.stands) * u128::from(self.words[pair.word as usize].stands)
        };
        (u128::from(first.near) * under(second)).cmp(&(u128::from(second.near) * under(first)))
    }
    /// Where the value of a told turn's body begins and the word it tells
    /// (module doc). `None` where no run of linking words begins at or
    /// after the anchor with a word after it and no link takes an
    /// anchor that names itself, where no gram before the
    /// start stands near a word, and where two pairs as near as each other
    /// name two words.
    pub fn place(&self, body: &[u32]) -> Option<Placed<'_>> {
        self.place_by(body, &|_, _| true)
    }
    /// [`Told::place`] among the pairs whose word `allow` takes, given
    /// where the value begins.
    pub fn place_by(
        &self,
        body: &[u32],
        allow: &dyn Fn(usize, &Word) -> bool,
    ) -> Option<Placed<'_>> {
        let lengths = self.marks.lengths(body.len(), |place| body[place]);
        let length = |place: usize| usize::from(lengths[place]);
        let held = (0..body.len())
            .rev()
            .find(|&place| length(place) == 1 && self.held.binary_search(&body[place]).is_ok());
        let anchor = held.unwrap_or(0);
        // A linking word, taken only with a word after it.
        let takes = |place: usize| {
            let end = place + length(place);
            length(place) > 0
                && end < body.len()
                && self
                    .links
                    .binary_search_by(|link| link.as_slice().cmp(&body[place..end]))
                    .is_ok()
        };
        // A link that takes the anchor, a word that names itself (module
        // doc): the value begins after the anchor.
        let own = held.is_some_and(|anchor| {
            let word = &body[anchor..anchor + 1];
            anchor + 1 < body.len()
                && (0..anchor).any(|place| place + length(place) == anchor && takes(place))
                && self
                    .pairs(word)
                    .iter()
                    .any(|pair| self.words[pair.word as usize].word == word)
        });
        let mut cut = if own {
            anchor + 1
        } else {
            let first = (anchor..body.len()).find(|&place| takes(place))?;
            first + length(first)
        };
        while cut < body.len() && takes(cut) {
            cut += length(cut);
        }
        let mut best: Option<&Near> = None;
        let mut tied = false;
        for place in (0..cut).filter(|&place| length(place) > 0) {
            let gram = &body[place..place + length(place)];
            let from = self
                .near
                .partition_point(|pair| pair.gram.as_slice() < gram);
            for pair in self.near[from..]
                .iter()
                .take_while(|pair| pair.gram.as_slice() == gram)
                .filter(|pair| allow(cut, &self.words[pair.word as usize]))
            {
                match best.map(|held| (held, self.nearer(pair, held))) {
                    Some((_, std::cmp::Ordering::Less)) => {}
                    Some((held, std::cmp::Ordering::Equal)) => tied |= held.word != pair.word,
                    _ => {
                        best = Some(pair);
                        tied = false;
                    }
                }
            }
        }
        let by = best.filter(|_| !tied)?;
        Some(Placed {
            cut,
            by,
            word: &self.words[by.word as usize],
        })
    }
    /// Where the value of `body` begins when a frame cuts it at `from`
    /// (module doc, "One word between two links"): past the run of linking
    /// words that follows the one word at `from`, each taken only with a
    /// word after it. `from` itself where the word there links, where no
    /// linking word follows it, and where `from` is no start of a word.
    /// Withdrawn: no reader calls this, since the one word and the link may
    /// be the first two words of the value.
    pub fn past_one_word(&self, body: &[u32], from: usize) -> usize {
        let lengths = self.marks.lengths(body.len(), |place| body[place]);
        let length = |place: usize| lengths.get(place).map_or(0, |&held| usize::from(held));
        let takes = |place: usize| {
            let end = place + length(place);
            length(place) > 0
                && end < body.len()
                && self
                    .links
                    .binary_search_by(|link| link.as_slice().cmp(&body[place..end]))
                    .is_ok()
        };
        if length(from) == 0 || takes(from) || !takes(from + length(from)) {
            return from;
        }
        let mut cut = from + length(from);
        while cut < body.len() && takes(cut) {
            cut += length(cut);
        }
        cut
    }
    /// The table as the bytes of its file, closed by their SHA-256.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        let Bars {
            window,
            least,
            longest,
            times,
        } = self.bars;
        for number in [window, least, longest, times] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.extend(self.tokens.to_le_bytes());
        let run = |bytes: &mut Vec<u8>, run: &[u32]| {
            bytes.extend((run.len() as u32).to_le_bytes());
            for token in run {
                bytes.extend(token.to_le_bytes());
            }
        };
        run(&mut bytes, &self.held);
        bytes.extend((self.links.len() as u32).to_le_bytes());
        for link in &self.links {
            run(&mut bytes, link);
        }
        bytes.extend((self.words.len() as u32).to_le_bytes());
        for word in &self.words {
            run(&mut bytes, &word.word);
            bytes.extend(word.stands.to_le_bytes());
            bytes.extend((word.heads.len() as u32).to_le_bytes());
            for head in &word.heads {
                run(&mut bytes, head);
            }
        }
        bytes.extend((self.near.len() as u32).to_le_bytes());
        for pair in &self.near {
            run(&mut bytes, &pair.gram);
            bytes.extend(pair.word.to_le_bytes());
            bytes.extend(pair.near.to_le_bytes());
            bytes.extend(pair.stands.to_le_bytes());
        }
        bytes.extend((self.marks.len() as u32).to_le_bytes());
        bytes.extend(self.marks.each());
        let digest = Sha256::digest(&bytes);
        bytes.extend(digest);
        bytes
    }
    /// The table of a file written by [`Told::to_bytes`]; a changed or cut
    /// file is refused.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let refused = || "not a told table, or a changed one".to_string();
        let body = bytes
            .len()
            .checked_sub(32)
            .filter(|&body| body >= MAGIC.len())
            .ok_or_else(refused)?;
        if bytes[..MAGIC.len()] != MAGIC[..] || Sha256::digest(&bytes[..body])[..] != bytes[body..]
        {
            return Err(refused());
        }
        let mut read = Read {
            bytes: &bytes[..body],
            at: MAGIC.len(),
        };
        let bars = Bars {
            window: read.short()?,
            least: read.short()?,
            longest: read.short()?,
            times: read.short()?,
        };
        if bars.longest as usize > LONGEST_MOST {
            return Err(refused());
        }
        let tokens = read.long()?;
        let held = read.run(usize::MAX)?;
        let mut links = Vec::new();
        for _ in 0..read.short()? {
            links.push(read.run(LONGEST_MOST)?);
        }
        let mut words = Vec::new();
        for _ in 0..read.short()? {
            let word = read.run(LONGEST_MOST)?;
            let stands = read.long()?;
            let mut heads = Vec::new();
            for _ in 0..read.short()? {
                heads.push(read.run(HEAD_MOST)?);
            }
            words.push(Word {
                word,
                stands,
                heads,
            });
        }
        let mut near = Vec::new();
        for _ in 0..read.short()? {
            near.push(Near {
                gram: read.run(LONGEST_MOST)?,
                word: read.short()?,
                near: read.long()?,
                stands: read.long()?,
            });
        }
        let many = read.short()? as usize;
        let marks = read
            .bytes
            .get(read.at..read.at.checked_add(many).ok_or_else(refused)?)
            .ok_or_else(refused)?;
        let marks = Marks::of(marks.to_vec()).map_err(|_| refused())?;
        let ordered = held.windows(2).all(|pair| pair[0] < pair[1])
            && links.windows(2).all(|pair| pair[0] < pair[1])
            && near.windows(2).all(|pair| pair[0] < pair[1]);
        if read.at + many != body
            || !ordered
            || words.len() > WORDS_MOST
            || near.iter().any(|pair| pair.word as usize >= words.len())
        {
            return Err(refused());
        }
        Ok(Self {
            bars,
            tokens,
            marks,
            held,
            links,
            words,
            near,
        })
    }
}

/// The bytes of a table's file, read in order.
struct Read<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Read<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let taken = self
            .at
            .checked_add(N)
            .and_then(|end| self.bytes.get(self.at..end))
            .and_then(|taken| <[u8; N]>::try_from(taken).ok())
            .ok_or_else(|| "not a told table, or a changed one".to_string())?;
        self.at += N;
        Ok(taken)
    }
    fn short(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take()?))
    }
    fn long(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take()?))
    }
    /// A run of at most `most` tokens.
    fn run(&mut self, most: usize) -> Result<Vec<u32>, String> {
        let many = self.short()? as usize;
        if many > most || many > self.bytes.len() {
            return Err("not a told table, or a changed one".into());
        }
        (0..many).map(|_| self.short()).collect()
    }
}

impl super::Asked {
    /// The words a told table is counted for, each with the heads a turn
    /// that tells it is read under.
    ///
    /// The heads are those of the frames a kept turn reads that no other
    /// such head goes on from: the head ends in the word a told value
    /// follows. The words are the words of those heads, cut by `marks`,
    /// that hold only tokens of [`super::Asked::kin_words`] (no token a
    /// frame told apart holds), each with the heads that hold it; and the
    /// words of the kept turns ([`super::Asked::kin_asked`]), each with the
    /// heads of the frames the kept turns that hold it read. A word's heads
    /// are in the order of most kept turns reading the frame, then the
    /// shortest head, then the table's order. `reads` is
    /// [`super::Asked::binding_reads`]. In word order.
    pub fn told_words(&self, reads: &[bool], marks: &Marks) -> Vec<(Vec<u32>, Vec<Vec<u32>>)> {
        let frames = self.frames();
        let routes = self.routes();
        let kept = routes.len();
        if kept == 0 || reads.len() != frames.len() * kept {
            return Vec::new();
        }
        let heads: Vec<&[u32]> = frames.each().map(|(head, _)| head).collect();
        let readers = |frame: usize| (0..kept).filter(|&turn| reads[frame * kept + turn]).count();
        let whole: Vec<usize> = (0..heads.len())
            .filter(|&frame| {
                readers(frame) > 0
                    && !(0..heads.len()).any(|other| {
                        readers(other) > 0
                            && heads[other].len() > heads[frame].len()
                            && heads[other].starts_with(heads[frame])
                    })
            })
            .collect();
        let own = self.kin_words(reads);
        let mut each: Vec<(Vec<u32>, Vec<usize>)> = Vec::new();
        let mut add = |word: &[u32], frame: usize| match each
            .iter_mut()
            .find(|(held, _)| held.as_slice() == word)
        {
            Some((_, of)) if of.contains(&frame) => {}
            Some((_, of)) => of.push(frame),
            None => each.push((word.to_vec(), vec![frame])),
        };
        for &frame in &whole {
            for word in marks.words(heads[frame]) {
                if word.iter().all(|token| own.binary_search(token).is_ok()) {
                    add(word, frame);
                }
            }
        }
        for token in self.kin_asked(reads, marks) {
            for turn in (0..kept).filter(|&turn| routes.turn(turn).contains(&token)) {
                for &frame in whole.iter().filter(|&&frame| reads[frame * kept + turn]) {
                    add(&[token][..], frame);
                }
            }
        }
        let mut words: Vec<(Vec<u32>, Vec<Vec<u32>>)> = each
            .into_iter()
            .map(|(word, mut of)| {
                of.sort_by_key(|&frame| {
                    (std::cmp::Reverse(readers(frame)), heads[frame].len(), frame)
                });
                let mut under: Vec<Vec<u32>> = Vec::new();
                for frame in of {
                    if !under.iter().any(|head| head.as_slice() == heads[frame]) {
                        under.push(heads[frame].to_vec());
                    }
                }
                (word, under)
            })
            .collect();
        words.sort_unstable();
        words
    }
}

#[cfg(test)]
mod tests {
    use super::super::route::Frames;
    use super::*;

    /// A stream where 70 stands beside 12 and 71 beside 40, far from each
    /// other, among tokens that stand once each.
    fn stream() -> Vec<u16> {
        let mut tokens = Vec::new();
        let mut filler = 1000u16;
        for round in 0..40 {
            let pair = if round % 2 == 0 { [70, 12] } else { [71, 40] };
            tokens.extend(pair);
            for _ in 0..30 {
                tokens.push(filler);
                filler += 1;
            }
        }
        tokens
    }

    fn bars() -> Bars {
        Bars {
            window: 2,
            least: 8,
            longest: 6,
            times: 4,
        }
    }

    fn table() -> Told {
        Told::count(
            &stream(),
            &Marks::default(),
            vec![1, 10, 11, 12, 13, 40, 20, 21],
            vec![vec![80], vec![81]],
            vec![
                (vec![12], vec![vec![10, 11, 12]]),
                (vec![40], vec![vec![10, 13, 40]]),
            ],
            &[],
            bars(),
        )
        .unwrap()
    }

    fn frames() -> Frames {
        Frames::of(
            [
                (vec![10, 11, 12], vec![20, 21]),
                (vec![10, 13, 40], vec![20, 21]),
            ]
            .into_iter(),
            1,
        )
    }

    /// [`stream`], then 11 alone ten times, then 72 beside 12 twelve times
    /// and beside 40 eight times.
    fn stream_own() -> Vec<u16> {
        let mut tokens = stream();
        let mut filler = 3000u16;
        let rounds = std::iter::repeat_n(&[11u16][..], 10)
            .chain(std::iter::repeat_n(&[72, 12][..], 12))
            .chain(std::iter::repeat_n(&[72, 40][..], 8));
        for run in rounds {
            tokens.extend(run);
            for _ in 0..30 {
                tokens.push(filler);
                filler += 1;
            }
        }
        tokens
    }

    /// A table where 11, a word of the first head, names itself.
    fn table_own() -> Told {
        Told::count(
            &stream_own(),
            &Marks::default(),
            vec![1, 10, 11, 12, 13, 40, 20, 21],
            vec![vec![80], vec![81]],
            vec![
                (vec![12], vec![vec![10, 11, 12]]),
                (vec![40], vec![vec![10, 13, 40]]),
                (vec![11], vec![vec![10, 11, 12]]),
            ],
            &[vec![11]],
            bars(),
        )
        .unwrap()
    }

    #[test]
    fn a_word_that_names_itself_is_a_pair_with_itself() {
        let (plain, table) = (table(), table_own());
        let own: Vec<(u32, u64, u64)> = table
            .pairs(&[11])
            .iter()
            .map(|pair| (pair.word, pair.near, pair.stands))
            .collect();
        assert_eq!(own, [(2, 10, 10)]);
        // 11 is held, 80 links: the body tells the word 11 itself.
        let placed = table.place(&[10, 11, 80, 5, 6]).unwrap();
        assert_eq!((placed.cut, placed.word.word.as_slice()), (3, &[11][..]));
        // No word names itself unless it is given as one.
        assert!(plain.pairs(&[12]).is_empty());
    }

    #[test]
    fn a_body_is_placed_among_the_words_allowed() {
        let table = table_own();
        // 72 stands nearer 12 than 40.
        let word = |placed: Option<Placed<'_>>| placed.map(|placed| placed.word.word.clone());
        assert_eq!(word(table.place(&[10, 72, 80, 5, 6])), Some(vec![12]));
        let but_12 = |_: usize, word: &Word| word.word != [12];
        assert_eq!(
            word(table.place_by(&[10, 72, 80, 5, 6], &but_12)),
            Some(vec![40])
        );
        assert_eq!(word(table.place_by(&[10, 70, 80, 5, 6], &but_12)), None);
    }

    #[test]
    fn of_two_turns_of_the_same_names_the_nearer_keeps_them() {
        let (frames, table) = (frames(), table_own());
        // The first turn holds 11 itself; the second's 72 stands nearest 12,
        // the same names, and next nearest 40.
        let prompt = [
            10, 11, 80, 5, 6, 20, 21, 1, 10, 72, 80, 7, 8, 20, 21, 1, 30, 31,
        ];
        assert_eq!(
            frames.route_by(&prompt, Some(&table)),
            (
                vec![10, 11, 12, 5, 6, 20, 21, 1, 10, 13, 40, 7, 8, 20, 21, 1, 30, 31],
                2
            )
        );
        // 70 stands near 12 alone: the nearer turn is read, the other left.
        let alone = [
            10, 70, 80, 7, 8, 20, 21, 1, 10, 11, 80, 5, 6, 20, 21, 1, 30, 31,
        ];
        assert_eq!(
            frames.route_by(&alone, Some(&table)),
            (
                vec![10, 70, 80, 7, 8, 20, 21, 1, 10, 11, 12, 5, 6, 20, 21, 1, 30, 31],
                1
            )
        );
    }

    #[test]
    fn a_gram_is_kept_with_the_word_it_stands_near() {
        let table = table();
        let pairs: Vec<(&[u32], u32, u64, u64)> = table
            .near()
            .iter()
            .map(|pair| (pair.gram.as_slice(), pair.word, pair.near, pair.stands))
            .collect();
        assert_eq!(pairs, [(&[70][..], 0, 20, 20), (&[71][..], 1, 20, 20)]);
        assert_eq!(table.words()[0].stands, 20);
    }

    #[test]
    fn the_value_begins_after_the_linking_words_past_the_anchor() {
        let table = table();
        // 10 is held, 80 and 81 link, 5 and 6 are the value.
        let placed = table.place(&[10, 70, 80, 81, 5, 6]).unwrap();
        assert_eq!((placed.cut, placed.word.word.as_slice()), (4, &[12][..]));
        // A linking word that ends the body is the value's, not a link.
        let placed = table.place(&[10, 71, 80, 81]).unwrap();
        assert_eq!((placed.cut, placed.word.word.as_slice()), (3, &[40][..]));
        // A link before the anchor is not the run: 10 stands after it.
        assert_eq!(table.place(&[70, 80, 10, 5, 6]), None);
        // No link, no gram near a word.
        assert_eq!(table.place(&[10, 70, 5, 6]), None);
        assert_eq!(table.place(&[10, 90, 80, 5, 6]), None);
        // Two grams as near as each other that name two words.
        assert_eq!(table.place(&[10, 70, 71, 80, 5, 6]), None);
    }

    #[test]
    fn a_table_is_read_back_from_its_bytes_and_a_changed_one_refused() {
        let table = table();
        let bytes = table.to_bytes();
        assert_eq!(Told::from_bytes(&bytes).unwrap(), table);
        let mut changed = bytes.clone();
        changed[MAGIC.len() + 1] ^= 1;
        assert!(Told::from_bytes(&changed).is_err());
        assert!(Told::from_bytes(&bytes[..bytes.len() - 1]).is_err());
    }

    #[test]
    fn a_told_turn_no_frame_reads_is_read_under_the_head_of_its_word() {
        let (frames, table) = (frames(), table());
        let prompt = [10, 70, 80, 5, 6, 20, 21, 1, 30, 31];
        // Without the table the turn is left as written.
        assert_eq!(frames.route(&prompt), (prompt.to_vec(), 0));
        assert_eq!(
            frames.route_by(&prompt, Some(&table)),
            (vec![10, 11, 12, 5, 6, 20, 21, 1, 30, 31], 1)
        );
        // A turn a frame reads is read as before, table or none.
        let framed = [10, 9, 12, 5, 6, 20, 21, 1, 30, 31];
        assert_eq!(
            frames.route_by(&framed, Some(&table)),
            frames.route(&framed)
        );
        // A turn that begins as no listed head begins is left as written.
        let other = [14, 70, 80, 5, 6, 20, 21, 1, 30, 31];
        assert_eq!(frames.route_by(&other, Some(&table)), (other.to_vec(), 0));
    }

    #[test]
    fn a_frame_does_not_cut_inside_a_word() {
        // 6 joins the token before it: `12 6` is one word, and the 12 in it
        // is not the word the first frame's head ends in.
        let mut marks = vec![1u8; 2300];
        marks[6] = 2;
        let marks = Marks::of(marks).unwrap();
        let joined = Told::count(
            &stream(),
            &marks,
            vec![1, 10, 11, 12, 13, 40, 20, 21],
            vec![vec![80], vec![81]],
            vec![
                (vec![12], vec![vec![10, 11, 12]]),
                (vec![40], vec![vec![10, 13, 40]]),
            ],
            &[],
            bars(),
        )
        .unwrap();
        let frames = frames();
        let turn = [10, 70, 80, 5, 12, 6, 20, 21];
        // By tokens alone the frame cuts after the 12 and keeps `6`.
        let cut = frames.told(&turn).map(|(read, _)| read);
        assert_eq!(cut, Some(vec![10, 11, 12, 6, 20, 21]));
        // By the marks that cut is inside a word and no frame reads the turn.
        assert_eq!(frames.told_by(&turn, Some(&marks)), None);
        // Where the 12 stands as a word of its own it is read as before.
        let whole = [10, 70, 80, 12, 5, 6, 20, 21];
        assert!(frames.told(&whole).is_some());
        assert_eq!(frames.told_by(&whole, Some(&marks)), frames.told(&whole));
        // With the table the turn is read by its counts, the value whole;
        // without it, as before.
        let prompt = [10, 70, 80, 5, 12, 6, 20, 21, 1, 30, 31];
        assert_eq!(
            frames.route(&prompt),
            (vec![10, 11, 12, 6, 20, 21, 1, 30, 31], 1)
        );
        assert_eq!(
            frames.route_by(&prompt, Some(&joined)),
            (vec![10, 11, 12, 5, 12, 6, 20, 21, 1, 30, 31], 1)
        );
        // A table with no marks leaves every cut as it was.
        assert_eq!(
            frames.route_by(&prompt, Some(&table())),
            frames.route(&prompt)
        );
    }

    #[test]
    fn a_frame_that_tells_a_name_is_not_met_by_its_wording_alone() {
        // 10 and 12 are of the wording alone: the first head tells 11.
        let frames = frames().telling(vec![10, 12, 20, 21]);
        let marks = Marks::default();
        // The turn holds the head's last word and not its name.
        let turn = [10, 70, 80, 12, 5, 6, 20, 21];
        let met = frames.told(&turn).map(|(read, _)| read);
        assert_eq!(met, Some(vec![10, 11, 12, 5, 6, 20, 21]));
        assert_eq!(frames.told_by(&turn, Some(&marks)), None);
        // Where the turn holds the name before the cut the frame meets it.
        let named = [10, 70, 11, 80, 12, 5, 6, 20, 21];
        assert!(frames.told(&named).is_some());
        assert_eq!(frames.told_by(&named, Some(&marks)), frames.told(&named));
        // A head of the wording alone tells no name and is met as before.
        let bare = self::frames().telling(vec![10, 11, 12, 20, 21]);
        assert!(bare.told(&turn).is_some());
        assert_eq!(bare.told_by(&turn, Some(&marks)), bare.told(&turn));
        // With a table the frame's read of the turn is not the routed read.
        let prompt = [10, 70, 80, 12, 5, 6, 20, 21, 1, 30, 31];
        let (alone, _) = frames.route(&prompt);
        assert_eq!(alone[..7], [10, 11, 12, 5, 6, 20, 21]);
        let (routed, _) = frames.route_by(&prompt, Some(&table()));
        assert_ne!(routed[..7], [10, 11, 12, 5, 6, 20, 21]);
    }

    #[test]
    fn a_frame_cut_stands_where_one_word_and_then_links_follow_it() {
        let (frames, table) = (frames(), table());
        // 12 ends the first head, 60 is one word, 80 links, 5 and 6 follow.
        // 60 80 may be words of the statement ("greeted as") or the first
        // two words of the value ("head of"): the frame's cut stands.
        let turn = [10, 9, 12, 60, 80, 5, 6, 20, 21];
        let alone = frames.told(&turn);
        let read = alone.as_ref().map(|(read, _)| read.clone());
        assert_eq!(read, Some(vec![10, 11, 12, 60, 80, 5, 6, 20, 21]));
        assert_eq!(frames.told_with(&turn, &table), alone);
        // A run of links, two words before the link, a link at the cut and
        // a link that ends the body: the cut stands on each.
        for turn in [
            &[10, 9, 12, 60, 80, 81, 5, 6, 20, 21][..],
            &[10, 9, 12, 60, 61, 80, 5, 20, 21],
            &[10, 9, 12, 80, 5, 6, 20, 21],
            &[10, 9, 12, 60, 80, 20, 21],
        ] {
            assert_eq!(frames.told_with(turn, &table), frames.told(turn));
        }
        // The table still says where the withdrawn rule would cut.
        assert_eq!(table.past_one_word(&turn[..7], 3), 5);
        assert_eq!(table.past_one_word(&turn[..7], 4), 4);
        // The routed read keeps the frame's cut with the table as without.
        let prompt = [10, 9, 12, 60, 80, 5, 6, 20, 21, 1, 30, 31];
        assert_eq!(
            frames.route_by(&prompt, Some(&table)),
            (vec![10, 11, 12, 60, 80, 5, 6, 20, 21, 1, 30, 31], 1)
        );
    }

    #[test]
    fn a_frame_of_the_wording_alone_does_not_take_a_turn_the_table_reads() {
        let heads = || {
            [
                (vec![10, 11, 12], vec![20, 21]),
                (vec![10, 13, 40], vec![20, 21]),
            ]
            .into_iter()
        };
        let table = table();
        // The first head is of the wording alone and tells no name: 12
        // meets it. 71 stands near 40, the word of the second head, and 80
        // links.
        let bare = Frames::of(heads(), 1).telling(vec![10, 11, 12]);
        let prompt = [10, 12, 71, 80, 5, 6, 20, 21, 1, 30, 31];
        assert_eq!(
            bare.route(&prompt),
            (vec![10, 11, 12, 71, 80, 5, 6, 20, 21, 1, 30, 31], 1)
        );
        assert_eq!(
            bare.route_by(&prompt, Some(&table)),
            (vec![10, 13, 40, 5, 6, 20, 21, 1, 30, 31], 1)
        );
        // Where the table reads nothing the frame reads the turn.
        let unread = [10, 12, 90, 80, 5, 6, 20, 21, 1, 30, 31];
        assert_eq!(
            bare.route_by(&unread, Some(&table)),
            (vec![10, 11, 12, 90, 80, 5, 6, 20, 21, 1, 30, 31], 1)
        );
        // A head that tells a name (12) reads its turn before the table.
        let named = Frames::of(heads(), 1).telling(vec![10, 11]);
        assert_eq!(
            named.route_by(&prompt, Some(&table)),
            (vec![10, 11, 12, 71, 80, 5, 6, 20, 21, 1, 30, 31], 1)
        );
    }

    #[test]
    fn a_link_that_takes_an_anchor_that_names_itself_ends_before_the_value() {
        let (plain, table) = (table(), table_own());
        // 80 links and ends at 11, the anchor, which names itself: the
        // value 5 6 begins after it, with no link past the anchor.
        let placed = table.place(&[10, 80, 11, 5, 6]).unwrap();
        assert_eq!((placed.cut, placed.word.word.as_slice()), (3, &[11][..]));
        // A link in the value is the value's.
        let placed = table.place(&[10, 80, 11, 5, 81, 6]).unwrap();
        assert_eq!((placed.cut, placed.word.word.as_slice()), (3, &[11][..]));
        // A run of links after the anchor is passed as before.
        let placed = table.place(&[10, 80, 11, 81, 5, 6]).unwrap();
        assert_eq!((placed.cut, placed.word.word.as_slice()), (4, &[11][..]));
        // No link ends at the anchor: read as before, by the link after it
        // or not at all.
        assert_eq!(table.place(&[80, 10, 11, 5, 6]), None);
        let placed = table.place(&[80, 10, 11, 5, 81, 6]).unwrap();
        assert_eq!(placed.cut, 5);
        // An anchor that ends the body has no value after it.
        assert_eq!(table.place(&[10, 80, 11]), None);
        // An anchor that does not name itself is read as before.
        assert_eq!(plain.place(&[10, 80, 11, 5, 6]), None);
    }

    #[test]
    fn two_turns_read_under_the_same_names_are_both_left_as_written() {
        let (frames, table) = (frames(), table());
        let prompt = [
            10, 70, 80, 5, 6, 20, 21, 1, 10, 70, 80, 7, 8, 20, 21, 1, 30, 31,
        ];
        assert_eq!(frames.route_by(&prompt, Some(&table)), (prompt.to_vec(), 0));
        // Two turns that tell two words are both read.
        let both = [
            10, 70, 80, 5, 6, 20, 21, 1, 10, 71, 80, 7, 8, 20, 21, 1, 30, 31,
        ];
        assert_eq!(
            frames.route_by(&both, Some(&table)),
            (
                vec![10, 11, 12, 5, 6, 20, 21, 1, 10, 13, 40, 7, 8, 20, 21, 1, 30, 31],
                2
            )
        );
    }
}
