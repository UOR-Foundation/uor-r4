//! The reader's question forms and held rows as flat `u32` tables in key
//! order, for a reader that finds a row by binary search and holds no map
//! (the CUDA read kernel, `reader_read.cu`).
//!
//! Every wide key is cut into `u32` words, most significant first, so the
//! order of the words is the order of the key and the words are the ones a
//! replay compares ([`super::Asked::forms_by_id`], `step_words`).
//!
//! Only the read choices of the saved M2 readers are laid out: the pair
//! stand, slots ranked `precise`, a place answered `across` its forms, and
//! none of `explain`, `tail`, `agree`, with or without `stay` and `named`.
//! Any other reader is refused. A pointer anchored on the reply is laid out
//! as it is held, its `back` from [`super::REPLY_ANCHOR`] up.
//!
//! A reader keyed by a trunk is laid out with what the kernel needs to read
//! the same keys: one trunk code a token for forms keyed a token at a time,
//! or the step frames and the composition table for forms keyed by one
//! frame; and for the reply so far, the tail and a pointer's word, the frame
//! tables or one code a token, as the reader's stand codes them. The pair
//! rows stay keyed by the two token ids.
use super::saved::{entry_fields, Reader};
use super::trunk_key::{Keyed, BLOCKS, ROOTS};
use super::{
    invalid, Reads, StandBy, KEY_HISTORY, KEY_STAND, KEY_TAIL, KEY_WORD, MAX_SLOTS, ROW_RIGHT,
};
use crate::Result;

/// A form: its three key words as twelve `u32`, the gap's place, its length.
pub const FORM_WORDS: usize = 14;
/// A held row's key: form id, empty mark, tail, the history as eight `u32`.
pub const KEY_WORDS: usize = 11;
/// A slot: kind, back, ahead, wide, value, times right, times wrong.
pub const SLOT_WORDS: usize = 7;
/// A held row's slots; an unused slot is all zero.
pub const ROW_WORDS: usize = MAX_SLOTS * SLOT_WORDS;

/// One reader's tables. `forms` is in id order, which is key order;
/// `row_keys` rises strictly and `row_slots` follows it row for row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flat {
    pub vocabulary: u32,
    pub context: u32,
    pub bos: u32,
    pub eos: u32,
    pub forms: Vec<u32>,
    pub row_keys: Vec<u32>,
    pub row_slots: Vec<u32>,
    /// One class code a token, or empty; under `trunk`, one trunk code a
    /// token.
    pub codes: Vec<u32>,
    /// The forms are keyed by the trunk code of each kept token.
    pub trunk: bool,
    /// The forms are keyed by the one frame the trunk holds after their kept
    /// tokens (`steps`, `compose`).
    pub frame: bool,
    /// The reply so far is keyed by the frame the trunk holds after its
    /// tokens that were not copied (`steps`, `compose`).
    pub framed_history: bool,
    /// A token's four step frames, six bits a block, where a frame is read;
    /// else empty.
    pub steps: Vec<u32>,
    /// `compose[a * 64 + b]`, the frame `a` after `b`, where a frame is
    /// read; else empty.
    pub compose: Vec<u32>,
    /// One code a token for a token of the reply so far, for the tail and
    /// for a pointer's word, as the reader's stand codes each; empty where
    /// the key holds the token id.
    pub history_codes: Vec<u32>,
    pub tail_codes: Vec<u32>,
    pub word_codes: Vec<u32>,
    /// One code a token for the tokens a pointer's stand compares (the
    /// question token and the token before it with those before them);
    /// empty where the stand compares token ids.
    pub stand_codes: Vec<u32>,
    /// One code a token for the two tokens a pair row is addressed by and
    /// the copy read compares; empty where the pair holds token ids.
    pub pair_codes: Vec<u32>,
    /// The ladder's pair rows that have an output, `4096 * a + b` for the
    /// pair `a`, `b` (`b` the nearer token, each its pair code where there
    /// is a table), rising.
    pub pair_keys: Vec<u32>,
    /// [`PAIR_READ_WORDS`] a pair row: its output and its two trust counts.
    pub pair_reads: Vec<u32>,
    /// The ladder is the pair row and the copy read alone (no suffix order
    /// above the pair), so a place no held row answers can be read from
    /// `pair_keys`.
    pub ladder: bool,
    /// A copy slot stays on the place the token before was read from
    /// ([`Reads::stay`]).
    pub stay: bool,
    /// A token read from a place stands in the reply so far as itself where
    /// the rows say it at least as often as they read it ([`Reads::named`]).
    pub named: bool,
    /// A token read from a place is read from the place after the last
    /// copied one where that place holds it ([`Reads::carry`]).
    pub carry: bool,
    /// As `carry`, only where the row holds a next-token slot
    /// ([`Reads::carry_held`]).
    pub carry_held: bool,
    /// A pointer gives way to the row's next-token read where that names
    /// another token ([`Reads::next_first`]).
    pub next_first: bool,
    /// Not where the pointer names the end ([`Reads::next_keeps_end`]).
    pub next_keeps_end: bool,
    /// Not where a trusted token slot names the pointer's id
    /// ([`Reads::next_keeps_token`]).
    pub next_keeps_token: bool,
}

/// A pair row as a read needs it: output, copy-read trust, row trust.
pub const PAIR_READ_WORDS: usize = 3;

fn quarters(word: u128) -> [u32; 4] {
    std::array::from_fn(|part| (word >> (96 - 32 * part)) as u32)
}

/// The index of `key` among the `width`-word rows of a rising `table`.
pub fn find(table: &[u32], width: usize, key: &[u32]) -> Option<usize> {
    let mut low = 0;
    let mut high = table.len() / width;
    while low < high {
        let middle = low + (high - low) / 2;
        match table[middle * width..(middle + 1) * width].cmp(key) {
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
            std::cmp::Ordering::Equal => return Some(middle),
        }
    }
    None
}

/// A token's code in `table`, the code of token zero past its end; the token
/// itself where the table is empty.
fn code_of(table: &[u32], token: u32) -> u32 {
    match table.first() {
        None => token,
        Some(first) => *table.get(token as usize).unwrap_or(first),
    }
}

fn rises(table: &[u32], width: usize) -> bool {
    table
        .chunks_exact(width)
        .zip(table.chunks_exact(width).skip(1))
        .all(|(before, after)| before < after)
}

/// The tables of a reader keyed by a trunk beyond a code a kept token, as the
/// read kernel and the train kernels take them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrunkTables {
    /// Forms are keyed by one frame.
    pub frame: bool,
    /// The reply so far is keyed by one frame.
    pub framed_history: bool,
    /// A token's four step frames, six bits a block, where a frame is read;
    /// else empty.
    pub steps: Vec<u32>,
    /// `compose[a * 64 + b]`, the frame `a` after `b`, where a frame is
    /// read; else empty.
    pub compose: Vec<u32>,
    /// One code a token for a token of the reply so far, for the tail, for a
    /// pointer's word and for the tokens a pointer's stand compares, as the
    /// stand codes each; empty where the key holds the token id.
    pub history_codes: Vec<u32>,
    pub tail_codes: Vec<u32>,
    pub word_codes: Vec<u32>,
    pub stand_codes: Vec<u32>,
    /// One code a token for the two tokens a pair row is addressed by and
    /// the copy read compares; empty where the pair holds the token ids.
    pub pair_codes: Vec<u32>,
}

impl TrunkTables {
    /// The tables `asked` reads its keys by, for a vocabulary of `vocabulary`
    /// tokens.
    pub fn of(asked: &super::Asked, vocabulary: u32) -> Self {
        let frame = asked.trunk().is_some_and(|trunk| trunk.codes.is_empty());
        // The reply so far, the tail, a pointer's word and its stand, each
        // as the reader's own stand codes a token, so a kernel reads the key
        // the host reads. A key that holds the token id has no table.
        let stand = &asked.stand;
        let framed_history = stand.framed() == Some(Keyed::Frame) && stand.trunk.is_some();
        let coded = |key: u8| -> Vec<u32> {
            let codes: Vec<u32> = (0..vocabulary).map(|token| stand.one(token, key)).collect();
            let plain = codes.iter().zip(0u32..).all(|(&code, token)| code == token);
            if plain {
                Vec::new()
            } else {
                codes
            }
        };
        let history_codes = if framed_history {
            Vec::new()
        } else {
            coded(KEY_HISTORY)
        };
        let (steps, compose): (Vec<u32>, Vec<u32>) = match asked.trunk() {
            Some(trunk) if frame || framed_history => (
                (0..vocabulary as usize)
                    .map(|token| {
                        let roots = trunk.roots.get(token).unwrap_or(&trunk.roots[0]);
                        (0..BLOCKS).fold(0u32, |word, block| {
                            let step = trunk.steps[block * ROOTS + usize::from(roots[block])];
                            word | (u32::from(step) << (6 * block))
                        })
                    })
                    .collect(),
                trunk.compose.iter().map(|&held| u32::from(held)).collect(),
            ),
            _ => (Vec::new(), Vec::new()),
        };
        Self {
            frame,
            framed_history,
            steps,
            compose,
            history_codes,
            tail_codes: coded(KEY_TAIL),
            word_codes: coded(KEY_WORD),
            stand_codes: coded(KEY_STAND),
            pair_codes: asked.pair_codes(vocabulary),
        }
    }
}

impl Flat {
    /// The tables of `reader`, with the slots a read can reach (right at
    /// least [`ROW_RIGHT`] times), as its file holds them.
    pub fn of(reader: &Reader) -> Result<Self> {
        let asked = &reader.asked;
        let reads = asked.reads();
        let wanted = Reads {
            precise: true,
            across: true,
            stay: reads.stay,
            named: reads.named,
            carry: reads.carry,
            carry_held: reads.carry_held,
            next_first: reads.next_first,
            next_keeps_end: reads.next_keeps_end,
            next_keeps_token: reads.next_keeps_token,
            ..Reads::default()
        };
        if reads != wanted || asked.stand_by() != StandBy::Pair {
            return Err(invalid(
                "flat tables are laid out for the pair stand read precise,across, with or without stay, named, carry, carry_held, next_first, next_keeps_end and next_keeps_token",
            ));
        }
        // A form keyed a kept token at a time is found by the kernel with the
        // trunk codes in the place of token ids; one keyed by a single frame
        // with the step frames and the composition table.
        let frame = asked.trunk().is_some_and(|trunk| trunk.codes.is_empty());
        let trunk_codes: Vec<u32> = match asked.trunk() {
            Some(trunk) if !frame && trunk.codes.len() == reader.vocabulary as usize => {
                trunk.codes.iter().map(|&code| u32::from(code)).collect()
            }
            Some(_) if !frame => {
                return Err(invalid(
                    "flat tables hold one trunk code for every token of the vocabulary",
                ))
            }
            _ => Vec::new(),
        };
        let trunk = !trunk_codes.is_empty();
        let TrunkTables {
            frame: _,
            framed_history,
            steps,
            compose,
            history_codes,
            tail_codes,
            word_codes,
            stand_codes,
            pair_codes,
        } = TrunkTables::of(asked, reader.vocabulary);
        let mut by_id: Vec<(u32, [u32; FORM_WORDS])> = asked.forms_by_id().into_iter().collect();
        by_id.sort_by_key(|&(id, _)| id);
        let mut forms = Vec::with_capacity(by_id.len() * FORM_WORDS);
        for (place, (id, words)) in by_id.into_iter().enumerate() {
            if id as usize != place {
                return Err(invalid("form ids must count from zero"));
            }
            forms.extend(words);
        }
        let mut rows: Vec<([u32; KEY_WORDS], [u32; ROW_WORDS])> = Vec::new();
        for (key, row) in &asked.rows {
            let mut slots = [0u32; ROW_WORDS];
            let mut live = 0;
            for slot in 0..MAX_SLOTS {
                if row.count[slot] < ROW_RIGHT {
                    continue;
                }
                // A pointer anchored on the reply keeps its `back` from
                // REPLY_ANCHOR up; the kernel reads it so (`name`).
                let at = live * SLOT_WORDS;
                slots[at..at + 5].copy_from_slice(&entry_fields(row.entry[slot]));
                slots[at + 5] = row.count[slot];
                slots[at + 6] = row.wrong[slot];
                live += 1;
            }
            if live == 0 {
                continue;
            }
            let mut words = [0u32; KEY_WORDS];
            words[0] = key.form;
            words[1] = u32::from(key.empty);
            words[2] = key.tail;
            words[3..7].copy_from_slice(&quarters(key.history[0]));
            words[7..11].copy_from_slice(&quarters(key.history[1]));
            rows.push((words, slots));
        }
        rows.sort_by_key(|&(words, _)| words);
        let mut row_keys = Vec::with_capacity(rows.len() * KEY_WORDS);
        let mut row_slots = Vec::with_capacity(rows.len() * ROW_WORDS);
        for (words, slots) in rows {
            row_keys.extend(words);
            row_slots.extend(slots);
        }
        // The pair rows by the pair itself: the host's address is a product
        // of two primes, which a read here never needs. Every pair is asked
        // for in key order, so the table rises as built.
        let pair = &reader.ladder.pair;
        let mut pair_keys = Vec::new();
        let mut pair_reads = Vec::new();
        if reader.vocabulary <= 4_096 {
            for a in 0..reader.vocabulary {
                for b in 0..reader.vocabulary {
                    // Pairs of codes where the pair has a code table.
                    let Some(row) = pair.read_of(a, b) else {
                        continue;
                    };
                    let Some(output) = row.output() else {
                        continue;
                    };
                    pair_keys.push(4_096 * a + b);
                    pair_reads.extend([output, row.trust[0], row.trust[1]]);
                }
            }
        }
        let ladder = reader.ladder.orders.is_empty() && reader.vocabulary <= 4_096;
        if !rises(&forms, FORM_WORDS) || !rises(&row_keys, KEY_WORDS) || !rises(&pair_keys, 1) {
            return Err(invalid("flat tables must rise"));
        }
        Ok(Self {
            vocabulary: reader.vocabulary,
            context: asked.context as u32,
            bos: asked.bos,
            eos: asked.eos,
            forms,
            row_keys,
            row_slots,
            codes: if trunk {
                trunk_codes
            } else {
                asked.codes().iter().map(|&code| u32::from(code)).collect()
            },
            trunk,
            frame,
            framed_history,
            steps,
            compose,
            history_codes,
            tail_codes,
            word_codes,
            stand_codes,
            pair_codes,
            pair_keys,
            pair_reads,
            ladder,
            stay: reads.stay,
            named: reads.named,
            carry: reads.carry,
            carry_held: reads.carry_held,
            next_first: reads.next_first,
            next_keeps_end: reads.next_keeps_end,
            next_keeps_token: reads.next_keeps_token,
        })
    }
    /// The frames the trunk holds after `kept`, six bits a block, stepped as
    /// the read kernel steps them (`frame_step` of `reader_common.cuh`):
    /// [`super::trunk_key::TrunkKey::frame`] over the flat tables. A token
    /// past the table steps as token zero.
    pub fn frame_of(&self, kept: impl Iterator<Item = u32>) -> u32 {
        let mut held = [0u32; BLOCKS];
        for token in kept {
            let stepped = *self.steps.get(token as usize).unwrap_or(&self.steps[0]);
            for (block, frame) in held.iter_mut().enumerate() {
                let step = (stepped >> (6 * block)) & 63;
                *frame = self.compose[(step * 64 + *frame) as usize];
            }
        }
        (0..BLOCKS).fold(0, |word, block| word | (held[block] << (6 * block)))
    }
    /// The words of the form that keeps `kept`, keyed by one frame, as the
    /// kernel builds them (`form_key` with a composition table): the frame
    /// under the count of kept tokens, then the gap's place and its length
    /// with the form's marks.
    pub fn frame_form(&self, kept: &[u32], gap_at: u32, gap_len: u32) -> [u32; FORM_WORDS] {
        let count = kept.len() as u32;
        let mut words = [0u32; FORM_WORDS];
        words[2] = (1 << 8) | (count >> 8);
        words[3] = ((count & 0xff) << 24) | self.frame_of(kept.iter().copied());
        words[7] = 1;
        words[11] = 1;
        words[12] = gap_at;
        words[13] = gap_len;
        words
    }
    /// The reply so far as the kernel keys it, eight words: `symbols` are the
    /// reply's tokens with a run of copied ones as the one symbol 4096
    /// ([`super::History::address`]).
    pub fn history_words(&self, symbols: &[u32]) -> [u32; 8] {
        let run = super::History::COPIED;
        let last = &symbols[symbols.len().saturating_sub(16)..];
        if self.framed_history {
            let frame = self.frame_of(symbols.iter().copied().filter(|&symbol| symbol != run));
            let copied = last.iter().fold(0u32, |marks, &symbol| {
                (marks << 1) | u32::from(symbol == run)
            });
            let count = symbols.len().min(0xffff) as u32;
            let low = ((copied & 0xff) << 24) | frame;
            return [0, 1, (count << 8) | (copied >> 8), low, 0, 0, 0, 1];
        }
        let mut wide = [1u128; 2];
        for (place, &symbol) in last.iter().enumerate() {
            let symbol = if symbol == run {
                symbol
            } else {
                code_of(&self.history_codes, symbol)
            };
            wide[place / 8] = (wide[place / 8] << 13) | u128::from(symbol);
        }
        let mut words = [0u32; 8];
        words[..4].copy_from_slice(&quarters(wide[0]));
        words[4..].copy_from_slice(&quarters(wide[1]));
        words
    }
    /// The tail a copy's own row is keyed by where the token ahead is `ahead`.
    pub fn tail_of(&self, ahead: u32) -> u32 {
        code_of(&self.tail_codes, ahead)
    }
    /// A token as a pointer's word holds it.
    pub fn word_of(&self, token: u32) -> u32 {
        code_of(&self.word_codes, token)
    }
    /// A token as a pointer's stand compares it.
    pub fn stand_of(&self, token: u32) -> u32 {
        code_of(&self.stand_codes, token)
    }
    /// A token as a pair row is addressed by it.
    pub fn pair_of(&self, token: u32) -> u32 {
        code_of(&self.pair_codes, token)
    }
    /// The ladder's next id after `window` from the pair table, as the read
    /// kernel takes it (`ladder_next` of `reader_read.cu`): the pair row's
    /// output, against the copy read where the two differ and the row trusts
    /// the copy more; the copy read alone where the pair has no row.
    pub fn ladder_next(&self, window: &[u32]) -> Option<u32> {
        let copy = super::copy_coded(window, &self.pair_codes);
        if let [.., a, b] = *window {
            let key = 4_096 * self.pair_of(a) + self.pair_of(b);
            if let Some(found) = find(&self.pair_keys, 1, &[key]) {
                let row = &self.pair_reads[found * PAIR_READ_WORDS..][..PAIR_READ_WORDS];
                return Some(match copy {
                    Some(copy) if copy != row[0] && row[1] > row[2] => copy,
                    _ => row[0],
                });
            }
        }
        copy
    }
    pub fn form_count(&self) -> usize {
        self.forms.len() / FORM_WORDS
    }
    pub fn row_count(&self) -> usize {
        self.row_keys.len() / KEY_WORDS
    }
}

#[cfg(test)]
mod tests {
    use super::super::bind::BindTable;
    use super::*;

    /// TRAIN: sixteen told values, each asked for by "what name mark".
    fn stream() -> (Vec<u32>, Vec<usize>) {
        let [bos, eos, name, is, dot, what, mark] = [0u32, 1, 2, 3, 4, 5, 6];
        let mut tokens = Vec::new();
        let mut eligible = Vec::new();
        for index in 0..16u32 {
            let value = if index % 2 == 0 { 9 } else { 20 + index };
            tokens.extend([bos, name, is, value, dot, eos, what, name, mark]);
            let at = tokens.len();
            tokens.extend([value, dot, eos]);
            eligible.extend(at..at + 3);
        }
        (tokens, eligible)
    }

    fn train(reads: Reads, by: StandBy) -> Result<Reader> {
        train_beside(reads, by, None)
    }

    /// The TRAIN of [`train_beside`] with the reply so far, the tail and a
    /// pointer's word read from the trunk as `rest` and `keys` say.
    fn train_rest(
        reads: Reads,
        trunk: crate::conjunction::trunk_key::TrunkKey,
        rest: Keyed,
        keys: u8,
    ) -> Result<Reader> {
        let (tokens, eligible) = stream();
        let (reader, _) = Reader::train_rest(
            &tokens,
            &eligible,
            64,
            192,
            0,
            1,
            2,
            &[],
            8,
            &[],
            StandBy::Pair,
            BindTable::default(),
            false,
            reads,
            crate::conjunction::free::Update::InOrder,
            Some(trunk),
            Some(rest),
            keys,
        )?;
        Ok(reader)
    }

    fn train_beside(
        reads: Reads,
        by: StandBy,
        trunk: Option<crate::conjunction::trunk_key::TrunkKey>,
    ) -> Result<Reader> {
        let [bos, eos] = [0u32, 1];
        let (tokens, eligible) = stream();
        let (reader, _) = Reader::train_by(
            &tokens,
            &eligible,
            64,
            192,
            bos,
            eos,
            2,
            &[],
            8,
            &[],
            by,
            BindTable::default(),
            false,
            reads,
            crate::conjunction::free::Update::InOrder,
            trunk,
        )?;
        Ok(reader)
    }

    const READS: Reads = Reads {
        precise: true,
        explain: false,
        tail_row: false,
        across: true,
        agree: false,
        stay: false,
        named: false,
        carry: false,
        carry_held: false,
        next_first: false,
        next_keeps_end: false,
        next_keeps_token: false,
    };

    /// Every form and every saved row is found at its own index by the
    /// search the kernel uses, a key that is not held is not found, and the
    /// tables of the trained reader are those of its file.
    #[test]
    fn every_saved_row_is_found_by_its_key_words() -> Result<()> {
        let reader = train(READS, StandBy::Pair)?;
        let flat = Flat::of(&reader)?;
        let (bytes, saved) = reader.to_bytes(1);
        assert!(flat.form_count() > 0 && flat.row_count() > 0);
        assert_eq!(flat.form_count() as u64, saved.forms);
        assert_eq!(flat.row_count() as u64, saved.held_rows);
        let live = flat
            .row_slots
            .chunks_exact(SLOT_WORDS)
            .filter(|slot| slot[5] > 0)
            .count();
        assert_eq!(live as u64, saved.held_slots);
        assert_eq!(Flat::of(&Reader::from_bytes(&bytes)?)?, flat);
        for (index, key) in flat.forms.chunks_exact(FORM_WORDS).enumerate() {
            assert_eq!(find(&flat.forms, FORM_WORDS, key), Some(index));
        }
        for (index, key) in flat.row_keys.chunks_exact(KEY_WORDS).enumerate() {
            assert_eq!(find(&flat.row_keys, KEY_WORDS, key), Some(index));
            let mut other = key.to_vec();
            other[2] ^= 0x4000_0000;
            assert_eq!(find(&flat.row_keys, KEY_WORDS, &other), None);
        }
        Ok(())
    }

    /// A reader keyed a kept token at a time by the trunk is laid out with
    /// one trunk code a token and every form marked; one keyed by a single
    /// frame with the step frames and the composition table, and the form
    /// the kernel builds from them for the asked turn is one of its forms.
    #[test]
    fn a_reader_keyed_by_trunk_codes_is_laid_out_with_them() -> Result<()> {
        use crate::conjunction::trunk_key::{tests::toy, Keyed};
        let plain = Flat::of(&train(READS, StandBy::Pair)?)?;
        assert!(!plain.trunk && plain.codes.is_empty());
        for by in [Keyed::Path, Keyed::Address] {
            let key = toy(64).keyed(by)?;
            let flat = Flat::of(&train_beside(READS, StandBy::Pair, Some(key.clone()))?)?;
            assert!(flat.trunk);
            assert_eq!(flat.codes.len(), 64);
            assert_eq!(flat.codes[5], key.code(5).expect("a code"));
            assert_eq!(flat.form_count(), plain.form_count());
            assert!(flat
                .forms
                .chunks_exact(FORM_WORDS)
                .all(|form| form[13] & 0x20 != 0));
            for (index, form) in flat.forms.chunks_exact(FORM_WORDS).enumerate() {
                assert_eq!(find(&flat.forms, FORM_WORDS, form), Some(index));
            }
        }
        let key = toy(64);
        let flat = Flat::of(&train_beside(READS, StandBy::Pair, Some(key.clone()))?)?;
        assert!(flat.frame && !flat.trunk && flat.codes.is_empty());
        assert!(!flat.framed_history);
        assert!(flat.history_codes.is_empty() && flat.tail_codes.is_empty());
        assert!(flat.word_codes.is_empty() && flat.stand_codes.is_empty());
        assert_eq!((flat.steps.len(), flat.compose.len()), (64, 64 * 64));
        assert_eq!(flat.form_count(), plain.form_count());
        for kept in [vec![], vec![5], vec![5, 2, 6], vec![9, 9, 40, 63, 0, 1]] {
            assert_eq!(
                flat.frame_of(kept.iter().copied()),
                key.frame(kept.iter().copied())
            );
        }
        // Every form is a frame under a count, and marked.
        for form in flat.forms.chunks_exact(FORM_WORDS) {
            assert_eq!(form[..2], [0, 0]);
            assert_eq!(form[2] >> 8, 1);
            assert_eq!(form[4..12], [0, 0, 0, 1, 0, 0, 0, 1]);
            assert!(form[13] & 0x20 != 0);
        }
        // The asked turn of TRAIN is "what name mark"; its whole form and
        // the form that leaves the name out are kept.
        let whole = flat.frame_form(&[5, 2, 6], 0, 0x20);
        assert!(find(&flat.forms, FORM_WORDS, &whole).is_some());
        let gapped = flat.frame_form(&[5, 6], 1, 1 | 0x20);
        assert!(find(&flat.forms, FORM_WORDS, &gapped).is_some());
        // Another count is another form, and is not kept.
        let longer = flat.frame_form(&[5, 2, 6, 6], 0, 0x20);
        assert_ne!(longer, whole);
        assert!(find(&flat.forms, FORM_WORDS, &longer).is_none());
        Ok(())
    }

    /// A reader whose reply so far, tail and pointer's word are read from
    /// the trunk is laid out with the tables of exactly the keys it reads so,
    /// and the words the kernel builds for the reply so far are the host's
    /// address of the same reply.
    #[test]
    fn the_other_keys_are_laid_out_as_the_stand_codes_them() -> Result<()> {
        use crate::conjunction::trunk_key::tests::toy;
        use crate::conjunction::{
            keys_allowed, History, KEYS_ANY, KEY_PAIR, KEY_PAIR_ADDRESS, KEY_STAND_ADDRESS,
            KEY_TAIL_ADDRESS,
        };
        let run = History::COPIED;
        let replies: [Vec<u32>; 5] = [
            vec![],
            vec![7],
            vec![7, run, 9],
            vec![run],
            (0..20u32)
                .map(|at| if at % 3 == 0 { run } else { 20 + at })
                .collect(),
        ];
        let arms = Keyed::ALL
            .into_iter()
            .flat_map(|rest| (1..=KEYS_ANY).map(move |keys| (rest, keys)))
            .filter(|&(_, keys)| keys_allowed(keys));
        for (rest, keys) in arms {
            let reader = train_rest(READS, toy(64).keyed(rest)?, rest, keys)?;
            let flat = Flat::of(&reader)?;
            let stand = &reader.asked.stand;
            // The tables a TRAIN is given before any reader stands are the
            // tables of the reader it trains.
            let before = crate::conjunction::trained::trunk_tables(
                64,
                192,
                0,
                1,
                Some(toy(64).keyed(rest)?),
                Some(rest),
                keys,
            )?;
            assert_eq!(before, TrunkTables::of(&reader.asked, 64));
            assert_eq!(before.steps, flat.steps);
            assert_eq!(before.stand_codes, flat.stand_codes);
            assert_eq!(before.frame, flat.frame);
            let framed = rest == Keyed::Frame;
            assert_eq!(flat.frame, framed);
            assert_eq!(flat.trunk, !framed);
            assert_eq!(flat.framed_history, framed && keys & KEY_HISTORY != 0);
            assert_eq!(
                !flat.history_codes.is_empty(),
                !framed && keys & KEY_HISTORY != 0
            );
            assert_eq!(
                !flat.tail_codes.is_empty(),
                keys & (KEY_TAIL | KEY_TAIL_ADDRESS) != 0
            );
            assert_eq!(!flat.word_codes.is_empty(), keys & KEY_WORD != 0);
            assert_eq!(
                !flat.stand_codes.is_empty(),
                keys & (KEY_STAND | KEY_STAND_ADDRESS) != 0
            );
            assert_eq!(before.pair_codes, flat.pair_codes);
            assert_eq!(flat.pair_codes, reader.ladder.pair_codes());
            assert_eq!(
                !flat.pair_codes.is_empty(),
                keys & (KEY_PAIR | KEY_PAIR_ADDRESS) != 0
            );
            // The pair table reads what the host ladder reads, whatever the
            // pair is coded by.
            assert!(flat.ladder);
            for a in 0..64u32 {
                for b in [2u32, 5, 6, 9, 20, 41] {
                    for window in [vec![a, b], vec![b, a, 7, b, a], vec![a, b, 9, a, b]] {
                        assert_eq!(
                            flat.ladder_next(&window),
                            reader.ladder.next(&window, true),
                            "{rest:?} {keys} {window:?}"
                        );
                    }
                }
            }
            assert_eq!(flat.steps.is_empty(), !framed);
            for token in 0..64 {
                assert_eq!(flat.pair_of(token), stand.one(token, KEY_PAIR));
                assert_eq!(flat.tail_of(token), stand.one(token, KEY_TAIL));
                assert_eq!(flat.word_of(token), stand.one(token, KEY_WORD));
                assert_eq!(flat.stand_of(token), stand.one(token, KEY_STAND));
            }
            for symbols in &replies {
                let history = History {
                    symbols: symbols.clone(),
                    last: None,
                };
                let host: Vec<u32> = history
                    .address(stand)
                    .into_iter()
                    .flat_map(quarters)
                    .collect();
                assert_eq!(
                    flat.history_words(symbols).to_vec(),
                    host,
                    "{rest:?} {keys}"
                );
            }
            // Every saved row is still found by its key words.
            assert!(flat.row_count() > 0);
            for (index, key) in flat.row_keys.chunks_exact(KEY_WORDS).enumerate() {
                assert_eq!(find(&flat.row_keys, KEY_WORDS, key), Some(index));
            }
        }
        // The tail by the address is the place of a token's roots among the
        // distinct root rows. (On the toy trunk that is also its place by
        // the frame, so the two tables are not told apart here.)
        let by_address = Flat::of(&train_rest(READS, toy(64), Keyed::Frame, KEY_TAIL_ADDRESS)?)?;
        let ranks: Vec<u32> = toy(64)
            .ones(Keyed::Address)?
            .into_iter()
            .map(u32::from)
            .collect();
        assert_eq!(by_address.tail_codes, ranks);
        assert!(by_address.stand_codes.is_empty());
        // The stand by the address is the same table, and by the frame it is
        // the table a pointer's word has.
        let stood = Flat::of(&train_rest(
            READS,
            toy(64),
            Keyed::Frame,
            KEY_STAND_ADDRESS,
        )?)?;
        assert_eq!(stood.stand_codes, ranks);
        assert!(stood.tail_codes.is_empty() && stood.word_codes.is_empty());
        let both = Flat::of(&train_rest(
            READS,
            toy(64),
            Keyed::Frame,
            KEY_STAND | KEY_WORD,
        )?)?;
        assert_eq!(both.stand_codes, both.word_codes);
        Ok(())
    }

    /// The pair table holds every ladder pair row that has an output, and
    /// the next id read from it is the host ladder's at every window of a
    /// stream that repeats pairs with different followers (so the copy read
    /// and the row output differ at some places and the trust counts
    /// decide). A table with its trust counts swapped reads another id
    /// somewhere, so the comparison can fail.
    #[test]
    fn the_pair_table_reads_what_the_host_ladder_reads() -> Result<()> {
        let reader = train(READS, StandBy::Pair)?;
        let flat = Flat::of(&reader)?;
        assert!(flat.ladder && !flat.pair_keys.is_empty());
        assert_eq!(
            flat.pair_reads.len(),
            flat.pair_keys.len() * PAIR_READ_WORDS
        );
        let with_output = reader
            .ladder
            .pair
            .rows
            .values()
            .filter(|row| row.output().is_some())
            .count();
        assert_eq!(flat.pair_keys.len(), with_output);
        let mut stream = Vec::new();
        for index in 0..40u32 {
            let value = if index % 3 == 0 { 9 } else { 20 + index % 5 };
            stream.extend([0, 2, 3, value, 4, 1, 5, 2, 6, value, 4, 1]);
        }
        for end in 0..=stream.len() {
            let window = crate::conjunction::window_at(&stream, end, 192, 0);
            let host = reader.ladder.next(window, true);
            assert_eq!(flat.ladder_next(window), host, "window ending at {end}");
        }
        // The pair "name mark" has a row whose output is 9; here it stood
        // earlier before 30, so the copy read names 30. TRAIN never saw the
        // two differ, so the row has no trust count and its output stands.
        let differs = [0u32, 2, 6, 30, 2, 6];
        assert_eq!(crate::conjunction::copy_at(&differs), Some(30));
        assert_eq!(reader.ladder.next(&differs, false), Some(9));
        assert_eq!(reader.ladder.next(&differs, true), Some(9));
        assert_eq!(flat.ladder_next(&differs), Some(9));
        // The rule itself: the copy read answers only where the row trusts
        // it more than its own output.
        let at = find(&flat.pair_keys, 1, &[4_096 * 2 + 6]).expect("the pair row");
        for (trust, next) in [([1, 0], 30), ([1, 1], 9), ([0, 1], 9)] {
            let mut trusted = flat.clone();
            trusted.pair_reads[at * PAIR_READ_WORDS + 1..][..2].copy_from_slice(&trust);
            assert_eq!(trusted.ladder_next(&differs), Some(next));
        }
        // No pair row: the copy read alone, or nothing.
        assert_eq!(flat.ladder_next(&[0, 40, 41, 42, 40, 41]), Some(42));
        assert_eq!(flat.ladder_next(&[0, 40, 41]), None);
        Ok(())
    }

    #[test]
    fn a_reader_of_other_read_choices_is_refused() -> Result<()> {
        assert!(Flat::of(&train(READS, StandBy::Latest)?).is_err());
        assert!(Flat::of(&train(Reads::default(), StandBy::Pair)?).is_err());
        let explain = Reads {
            explain: true,
            ..READS
        };
        assert!(Flat::of(&train(explain, StandBy::Pair)?).is_err());
        Ok(())
    }

    /// The named choice is laid out and carried as a mark; the tables of a
    /// reader without it carry none.
    #[test]
    fn a_reader_of_the_named_choice_is_laid_out_with_its_mark() -> Result<()> {
        let named = Reads {
            named: true,
            ..READS
        };
        assert!(Flat::of(&train(named, StandBy::Pair)?)?.named);
        assert!(!Flat::of(&train(READS, StandBy::Pair)?)?.named);
        Ok(())
    }
}
