//! Conjunction memory (PLAN row 39, step 2): one row per token pair, addressed
//! by a prime product, holding a few pointer tokens with counts. A row changes
//! which tokens it points at only when the output was wrong.
//!
//! 1. **Address.** Unordered ([`Order::Unordered`]) is the rule of
//!    `uor-r4-integer`'s `fbs_pair_rows`: token `t` stands for the `t`-th prime
//!    and the pair of different tokens `a`, `b` has the address
//!    `primes[a] * primes[b]`, under 2^31. Ordered ([`Order::Ordered`]) gives
//!    the nearer token its own primes: `primes[a] * primes[vocabulary + b]`,
//!    under 2^32, so `a b` and `b a` have different rows and equal tokens have
//!    one. Unique factorisation keeps both free of collisions.
//! 2. **Pair of a target.** The two tokens before it, when the nearer one is
//!    not BOS (a window never crosses a record).
//! 3. **Read.** The output is the row's pointer with the largest count (the
//!    earliest slot on a tie) when the pair has one, else the model's output.
//! 4. **Write.** With no row: nothing when the model's output was right, else a
//!    new row pointing at the target. With a row: a slot that points at the
//!    target gains one count; otherwise the target takes an empty slot, and
//!    with none empty every slot loses one count and the target takes a slot
//!    that reached zero.
//!
//! 5. **Readout from the pick** (PLAN row 39, step 3). The copy read
//!    ([`copy_at`]) is the Pick read at distance zero: the token after the
//!    latest earlier place of the same pair in the window. Where it and the
//!    row output name different tokens, the row's two trust counts decide;
//!    each count is one side's wins on targets the row had not yet seen
//!    ([`Conjunction::judge`], [`Row::answer`]).
//!
//! Every step is an integer compare, add or table lookup.
#![forbid(unsafe_code)]
use crate::{Error, Result};
use std::collections::HashMap;

pub mod batch;
pub mod bind;
pub mod cotold;
pub mod flat;
pub mod follows;
pub mod free;
pub mod kin;
pub mod route;
pub mod saved;
pub mod told;
pub mod trained;
pub mod trunk_key;

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(format!("conjunction: {}", message.into()))
}

/// Most pointer slots a row holds.
pub const MAX_SLOTS: usize = 8;
pub const SCHEMA: &str = "uor-r4.discrete-conjunction-probe/3";

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    Unordered,
    Ordered,
}

/// A row: `count[s] == 0` marks slot `s` empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Row {
    pub pointer: [u32; MAX_SLOTS],
    pub count: [u32; MAX_SLOTS],
    /// Times the copy read was right against the row output, and the row
    /// output against the copy read, counted only where the two differed.
    pub trust: [u32; 2],
}
impl Row {
    /// The readout that answers from the pick: where the copy read names a
    /// token other than the row output, the side with more wins on this row
    /// answers (the copy read on a tie); else the row output; else the copy.
    pub fn answer(&self, copy: Option<u32>) -> Option<u32> {
        match (self.output(), copy) {
            (Some(output), Some(copy)) if copy != output => {
                Some(if self.trust[0] >= self.trust[1] {
                    copy
                } else {
                    output
                })
            }
            (Some(output), _) => Some(output),
            (None, copy) => copy,
        }
    }
    /// Counts which side was right where the copy read and the row output
    /// differ and one of them is the target. True when a count moved.
    pub fn judge(&mut self, copy: Option<u32>, target: u32) -> bool {
        let (Some(copy), Some(output)) = (copy, self.output()) else {
            return false;
        };
        if copy == output {
            return false;
        }
        let side = if copy == target {
            0
        } else if output == target {
            1
        } else {
            return false;
        };
        self.trust[side] = self.trust[side].saturating_add(1);
        true
    }
    /// Takes `target` into one of the first `slots` slots: a slot that points
    /// at it gains a count; else it takes an empty slot; with none empty every
    /// slot loses a count and the target takes one that reached zero.
    pub fn take(&mut self, slots: usize, target: u32) -> Written {
        for slot in 0..slots {
            if self.count[slot] > 0 && self.pointer[slot] == target {
                self.count[slot] = self.count[slot].saturating_add(1);
                return Written::Strengthened;
            }
        }
        let mut written = Written::Inserted;
        if (0..slots).all(|slot| self.count[slot] > 0) {
            for slot in 0..slots {
                self.count[slot] -= 1;
            }
            written = Written::Replaced;
        }
        match (0..slots).find(|&slot| self.count[slot] == 0) {
            Some(slot) => {
                self.pointer[slot] = target;
                self.count[slot] = 1;
                written
            }
            None => Written::Weakened,
        }
    }
    /// The pointer with the largest count, the earliest slot on a tie.
    pub fn output(&self) -> Option<u32> {
        let mut best: Option<usize> = None;
        for slot in 0..MAX_SLOTS {
            if self.count[slot] > best.map_or(0, |held| self.count[held]) {
                best = Some(slot);
            }
        }
        best.map(|slot| self.pointer[slot])
    }
}

/// What one write did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Written {
    /// The pair has no address.
    NoAddress,
    /// No row, and the model's output was right: nothing stored.
    NotNeeded,
    /// A new row, or an empty slot of a row, took the target.
    Inserted,
    Strengthened,
    /// Every slot lost one count and none reached zero.
    Weakened,
    /// Every slot lost one count and the target took one that reached zero.
    Replaced,
}

/// Counts of [`Written`] outcomes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub struct WriteTally {
    pub no_address: u64,
    pub not_needed: u64,
    pub inserted: u64,
    pub strengthened: u64,
    pub weakened: u64,
    pub replaced: u64,
}
impl WriteTally {
    pub fn add(&mut self, written: Written) {
        match written {
            Written::NoAddress => self.no_address += 1,
            Written::NotNeeded => self.not_needed += 1,
            Written::Inserted => self.inserted += 1,
            Written::Strengthened => self.strengthened += 1,
            Written::Weakened => self.weakened += 1,
            Written::Replaced => self.replaced += 1,
        }
    }
}

fn first_primes(count: usize) -> Vec<u32> {
    let mut primes: Vec<u32> = Vec::with_capacity(count);
    let mut candidate = 2u32;
    while primes.len() < count {
        let prime = primes
            .iter()
            .take_while(|&&p| u64::from(p) * u64::from(p) <= u64::from(candidate))
            .all(|&p| !candidate.is_multiple_of(p));
        if prime {
            primes.push(candidate);
        }
        candidate += 1;
    }
    primes
}

#[derive(Debug)]
pub struct Conjunction {
    vocabulary: usize,
    slots: usize,
    order: Order,
    primes: Vec<u32>,
    rows: HashMap<u32, Row>,
    /// One code a token the pair is addressed by ([`Ladder::with_pair_codes`]);
    /// empty: the token ids.
    codes: Vec<u32>,
}

impl Conjunction {
    pub fn new(vocabulary: u32, slots: usize, order: Order) -> Result<Self> {
        if vocabulary < 2 || !(1..=MAX_SLOTS).contains(&slots) {
            return Err(invalid("needs a vocabulary of at least 2 and 1..8 slots"));
        }
        let vocabulary = vocabulary as usize;
        let (count, limit) = match order {
            Order::Unordered => (vocabulary, 1u64 << 31),
            Order::Ordered => (2 * vocabulary, 1u64 << 32),
        };
        let primes = first_primes(count);
        let top = match order {
            Order::Unordered => {
                u64::from(primes[vocabulary - 1]) * u64::from(primes[vocabulary - 2])
            }
            Order::Ordered => u64::from(primes[vocabulary - 1]) * u64::from(primes[count - 1]),
        };
        if top >= limit {
            return Err(invalid(format!(
                "a vocabulary of {vocabulary} has the pair address {top}, past the address width"
            )));
        }
        Ok(Self {
            vocabulary,
            slots,
            order,
            primes,
            rows: HashMap::new(),
            codes: Vec::new(),
        })
    }
    pub fn len(&self) -> usize {
        self.rows.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    /// A token as the pair holds it: its code, else itself. A token past
    /// the table has no code.
    fn code(&self, token: u32) -> Option<u32> {
        match self.codes.is_empty() {
            true => Some(token),
            false => self.codes.get(token as usize).copied(),
        }
    }
    /// The address of the pair `a`, `b` (`b` the nearer token), each as the
    /// pair holds it.
    pub fn address(&self, a: u32, b: u32) -> Option<u32> {
        self.address_of(self.code(a)?, self.code(b)?)
    }
    /// The address of a pair of codes (of token ids where the pair has no
    /// code table).
    pub fn address_of(&self, a: u32, b: u32) -> Option<u32> {
        let (a, b) = (a as usize, b as usize);
        if a >= self.vocabulary || b >= self.vocabulary {
            return None;
        }
        match self.order {
            Order::Unordered if a == b => None,
            Order::Unordered => Some(self.primes[a] * self.primes[b]),
            Order::Ordered => Some(self.primes[a] * self.primes[self.vocabulary + b]),
        }
    }
    pub fn read(&self, a: u32, b: u32) -> Option<Row> {
        self.rows.get(&self.address(a, b)?).copied()
    }
    /// The row of a pair of codes ([`Conjunction::address_of`]).
    pub fn read_of(&self, a: u32, b: u32) -> Option<Row> {
        self.rows.get(&self.address_of(a, b)?).copied()
    }
    /// The row's output when the pair has one, else the model's output.
    pub fn output(&self, a: u32, b: u32, model: Option<u32>) -> Option<u32> {
        self.read(a, b).and_then(|row| row.output()).or(model)
    }
    /// Counts which side was right where the copy read and the row output
    /// differ and one of them is the target. Call before `write`, so the row
    /// is judged on a target it has not yet seen. True when a count moved.
    pub fn judge(&mut self, a: u32, b: u32, copy: Option<u32>, target: u32) -> bool {
        let (Some(address), Some(copy)) = (self.address(a, b), copy) else {
            return false;
        };
        self.rows
            .get_mut(&address)
            .is_some_and(|row| row.judge(Some(copy), target))
    }
    pub fn write(&mut self, a: u32, b: u32, model: Option<u32>, target: u32) -> Written {
        let Some(address) = self.address(a, b) else {
            return Written::NoAddress;
        };
        let slots = self.slots;
        let Some(row) = self.rows.get_mut(&address) else {
            if model == Some(target) {
                return Written::NotNeeded;
            }
            let mut row = Row::default();
            row.pointer[0] = target;
            row.count[0] = 1;
            self.rows.insert(address, row);
            return Written::Inserted;
        };
        row.take(slots, target)
    }
}

/// Longest suffix a [`Ladder`] row can be keyed by: twelve bits a token and a
/// leading length bit fit ten tokens in 128 bits.
pub const MAX_ORDER: usize = 20;

/// Rows keyed by longer context suffixes than the pair (PLAN row 39, step 4
/// on the host: the key reaches back to the asked turn). A suffix of `k`
/// tokens has the exact address `1 || t_1 || ... || t_k`, twelve bits a token,
/// so no two suffixes of any length share one. Each write goes to every order
/// the window is long enough for and to the pair row; a read takes the row of
/// the longest suffix that has one.
#[derive(Debug)]
pub struct Ladder {
    /// Suffix lengths above the pair, longest first.
    orders: Vec<usize>,
    slots: usize,
    rows: HashMap<[u128; 2], Row>,
    pair: Conjunction,
}

impl Ladder {
    pub fn new(vocabulary: u32, slots: usize, orders: &[usize]) -> Result<Self> {
        if vocabulary > 4_096 {
            return Err(invalid("a ladder address holds twelve bits a token"));
        }
        let mut orders = orders.to_vec();
        orders.sort_unstable_by(|a, b| b.cmp(a));
        orders.dedup();
        if orders.iter().any(|&k| !(3..=MAX_ORDER).contains(&k)) {
            return Err(invalid("ladder orders are 3..20; the pair row is order 2"));
        }
        Ok(Self {
            orders,
            slots,
            rows: HashMap::new(),
            pair: Conjunction::new(vocabulary, slots, Order::Ordered)?,
        })
    }
    /// Addresses the pair rows by one code a token (`codes`, one a token of
    /// the vocabulary, each below it) and compares the copy read by the
    /// same codes; the rows still name token ids. Empty leaves token ids.
    /// Before the first write, and with no suffix order above the pair.
    pub fn with_pair_codes(mut self, codes: Vec<u32>) -> Result<Self> {
        if codes.is_empty() {
            return Ok(self);
        }
        if !self.is_empty() {
            return Err(invalid("pair codes are set before the first write"));
        }
        self.set_pair_codes(codes)?;
        Ok(self)
    }
    /// As [`Ladder::with_pair_codes`], for a ladder whose pair rows already
    /// stand at the addresses of their codes (rows laid out from tables).
    pub fn set_pair_codes(&mut self, codes: Vec<u32>) -> Result<()> {
        if codes.is_empty() {
            return Ok(());
        }
        let vocabulary = self.pair.vocabulary;
        if !self.orders.is_empty() {
            return Err(invalid(
                "pair codes are for a ladder with no order above the pair",
            ));
        }
        if codes.len() != vocabulary || codes.iter().any(|&code| code as usize >= vocabulary) {
            return Err(invalid(
                "pair codes are one a token, each below the vocabulary",
            ));
        }
        self.pair.codes = codes;
        Ok(())
    }
    /// The pair code table; empty where the pair holds token ids.
    pub fn pair_codes(&self) -> &[u32] {
        &self.pair.codes
    }
    /// The copy read on `window`, the pair compared as the pair rows hold it.
    fn copy(&self, window: &[u32]) -> Option<u32> {
        copy_coded(window, &self.pair.codes)
    }
    pub fn len(&self) -> usize {
        self.rows.len() + self.pair.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Two words of ten tokens each, twelve bits a token under a leading one,
    /// so suffixes of different lengths never share an address.
    pub fn address(suffix: &[u32]) -> [u128; 2] {
        let pack = |part: &[u32]| {
            part.iter()
                .fold(1u128, |address, &token| (address << 12) | u128::from(token))
        };
        let cut = suffix.len().saturating_sub(10);
        [pack(&suffix[..cut]), pack(&suffix[cut..])]
    }
    /// The rows of the window's suffixes, longest first, the pair row last.
    fn held(&self, window: &[u32]) -> Vec<Row> {
        let mut held = Vec::new();
        for &k in &self.orders {
            if window.len() >= k {
                if let Some(row) = self.rows.get(&Self::address(&window[window.len() - k..])) {
                    held.push(*row);
                }
            }
        }
        if let [.., a, b] = *window {
            if let Some(row) = self.pair.read(a, b) {
                held.push(row);
            }
        }
        held
    }
    /// Writes `target` after `window` (which ends just before it and holds no
    /// BOS past its first place). Every row is judged against the copy read
    /// before it takes the target. Returns the trust counts moved.
    pub fn write(&mut self, window: &[u32], target: u32) -> u64 {
        let copy = self.copy(window);
        let mut judged = 0u64;
        let slots = self.slots;
        for &k in &self.orders {
            if window.len() >= k {
                let row = self
                    .rows
                    .entry(Self::address(&window[window.len() - k..]))
                    .or_default();
                judged += u64::from(row.judge(copy, target));
                row.take(slots, target);
            }
        }
        if let [.., a, b] = *window {
            judged += u64::from(self.pair.judge(a, b, copy, target));
            self.pair.write(a, b, None, target);
        }
        judged
    }
    /// The next token after `window`. The longest suffix with a row gives the
    /// output. Where the copy read names another token, the longest row with
    /// any trust count decides (the output on a tie or with no count at all).
    /// With no row the copy read answers. `use_copy` off reads the rows alone.
    pub fn next(&self, window: &[u32], use_copy: bool) -> Option<u32> {
        self.stepped(window, use_copy).next
    }
    /// One step as [`Ladder::next`] takes it, with what it read: the copy
    /// read, the output of the longest suffix with a row, the trust counts
    /// of the longest row with any, and every live slot of the pair row.
    pub fn stepped(&self, window: &[u32], use_copy: bool) -> Stepped {
        let copy = if use_copy { self.copy(window) } else { None };
        let held = self.held(window);
        let output = held.iter().find_map(Row::output);
        let trust = held
            .iter()
            .find(|row| row.trust != [0, 0])
            .map(|row| row.trust);
        let next = match (output, copy) {
            (None, copy) => copy,
            (Some(output), Some(copy)) if copy != output => Some(match trust {
                Some([copied, named]) if copied > named => copy,
                _ => output,
            }),
            (Some(output), _) => Some(output),
        };
        let pair = match *window {
            [.., a, b] => self.pair.read(a, b),
            _ => None,
        };
        Stepped {
            copy,
            output,
            trust,
            next,
            pair,
        }
    }
    /// The greedy reply to `prompt`, as [`reply`].
    pub fn reply(
        &self,
        prompt: &[u32],
        use_copy: bool,
        window: usize,
        bos: u32,
        eos: u32,
        limit: usize,
    ) -> Vec<u32> {
        let mut tokens = prompt.to_vec();
        let start = tokens.len();
        while tokens.len() - start < limit {
            let seen = window_at(&tokens, tokens.len(), window, bos);
            let Some(next) = self.next(seen, use_copy) else {
                break;
            };
            tokens.push(next);
            if next == eos {
                break;
            }
        }
        tokens.split_off(start)
    }
}

/// What one ladder step read ([`Ladder::stepped`]), for a trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stepped {
    pub copy: Option<u32>,
    pub output: Option<u32>,
    /// Times the copy read and the row output were each right where they
    /// differed, on the longest row with any count.
    pub trust: Option<[u32; 2]>,
    /// The token the step takes.
    pub next: Option<u32>,
    /// The pair row of the window's last two tokens.
    pub pair: Option<Row>,
}

/// Longest asked turn a question form holds, and the longest gap in it.
pub const FORM_TOKENS: usize = 30;
pub const FORM_GAP: usize = 12;
/// A question form is used once this many TRAIN replies stood under it.
pub const FORM_SEEN: u32 = 8;
/// Question tokens a pointer may anchor on, and places it may read ahead.
pub const POINTER_BACK: usize = 16;
pub const POINTER_AHEAD: usize = 4;
/// A pointer whose `back` is this or more anchors on the reply so far:
/// `back - REPLY_ANCHOR` ids before its end ([`Asked::with_reply_anchors`]).
/// Below it the anchor is a token before the reply.
pub const REPLY_ANCHOR: u8 = 128;
/// The most reply ids a pointer TRAIN writes may anchor on.
pub const REPLY_ANCHORS: usize = 8;
/// Kept forms of one turn a reply is written and read under.
pub const FORMS_HELD: usize = 6;
/// A held row answers once one of its slots has been right this often.
pub const ROW_RIGHT: u32 = 2;
/// Marks a form taken over class codes in place of tokens (in `gap_len`).
const CLASS_FORM: u8 = 0x80;
/// Marks a form of a turn with more left out than a gap holds: its opening
/// and closing tokens with everything between left out (in `gap_len`, over the closing
/// count).
const OPEN_FORM: u8 = 0x40;
/// Marks a form keyed by the trunk frame of its kept tokens; it never meets a
/// form over tokens or class codes.
const TRUNK_FORM: u8 = 0x20;
/// Opening and closing tokens an open form may keep, and the fewest opening
/// ones.
pub const OPEN_HEAD: usize = 16;
pub const OPEN_TAIL: usize = 8;
pub const OPEN_HEAD_LEAST: usize = 4;
/// Pointer slots one output error may add to a row.
const POINTERS_ADDED: usize = 3;
/// Previous-token symbols of a held row: the reply's first place, and any
/// place after a copied token whose own row is missing.
const AT_START: u32 = u32::MAX;
const AFTER_COPY: u32 = u32::MAX - 1;
/// The first of the numbers that stand for tokens the reader does not hold
/// in [`Asked::told_key`], above every token id.
const TOLD_UNHELD: u32 = 1 << 24;
/// The placements kept beside a reader at most; one more starts afresh.
const PLACEMENTS_KEPT: usize = 4_096;
/// The history of the row a copy reads by the token ahead alone (no reply
/// history is all zero: each word carries a leading one).
const ANY_HISTORY: [u128; 2] = [0; 2];

/// The asked turn with at most one run of tokens left out: up to thirty
/// tokens in three words (twelve bits each under a leading one) and the gap's
/// place. "What is ▢?" is one form whatever name fills the gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Form {
    words: [u128; 3],
    gap_at: u8,
    gap_len: u8,
}

impl Form {
    /// The form keyed by the trunk: the frame the trunk holds after the
    /// `count` kept tokens, under the count.
    fn framed(
        trunk: &trunk_key::TrunkKey,
        kept: impl Iterator<Item = u32>,
        count: usize,
        gap_at: u8,
        gap_len: u8,
    ) -> Self {
        let word = (1u128 << 40) | ((count as u128) << 24) | u128::from(trunk.frame(kept));
        Self {
            words: [word, 1, 1],
            gap_at,
            gap_len: gap_len | TRUNK_FORM,
        }
    }
    fn of(
        turn: &[u32],
        gap_at: usize,
        gap_len: usize,
        trunk: Option<&trunk_key::TrunkKey>,
    ) -> Self {
        let mut words = [1u128; 3];
        let kept = turn[..gap_at].iter().chain(&turn[gap_at + gap_len..]);
        let coded = trunk.filter(|trunk| !trunk.codes.is_empty());
        if let (Some(trunk), None) = (trunk, coded) {
            let count = turn.len() - gap_len;
            return Self::framed(trunk, kept.copied(), count, gap_at as u8, gap_len as u8);
        }
        for (place, &token) in kept.enumerate() {
            let code = coded.and_then(|trunk| trunk.code(token)).unwrap_or(token);
            let word = &mut words[place / 10];
            *word = (*word << 12) | u128::from(code);
        }
        Self {
            words,
            gap_at: gap_at as u8,
            gap_len: gap_len as u8 | if coded.is_some() { TRUNK_FORM } else { 0 },
        }
    }
    /// Every form of `turn`: the whole turn, then shorter gaps before longer.
    fn each<'a>(
        turn: &'a [u32],
        trunk: Option<&'a trunk_key::TrunkKey>,
    ) -> impl Iterator<Item = Self> + 'a {
        let gaps = (1..=FORM_GAP.min(turn.len())).flat_map(move |len| {
            (0..=turn.len() - len).map(move |at| Self::of(turn, at, len, trunk))
        });
        std::iter::once(Self::of(turn, 0, 0, trunk)).chain(gaps)
    }
    /// The form of a long turn that keeps its first `head` and last `tail`
    /// tokens: "Say exactly this: ▢" is one form whatever is to be said.
    fn open(turn: &[u32], head: usize, tail: usize, trunk: Option<&trunk_key::TrunkKey>) -> Self {
        let mut words = [1u128; 3];
        let kept = turn[..head].iter().chain(&turn[turn.len() - tail..]);
        let coded = trunk.filter(|trunk| !trunk.codes.is_empty());
        if let (Some(trunk), None) = (trunk, coded) {
            let gap_len = OPEN_FORM | tail as u8;
            return Self::framed(trunk, kept.copied(), head + tail, head as u8, gap_len);
        }
        for (place, &token) in kept.enumerate() {
            let code = coded.and_then(|trunk| trunk.code(token)).unwrap_or(token);
            let word = &mut words[place / 10];
            *word = (*word << 12) | u128::from(code);
        }
        Self {
            words,
            gap_at: head as u8,
            gap_len: OPEN_FORM | tail as u8 | if coded.is_some() { TRUNK_FORM } else { 0 },
        }
    }
    /// Every open form of a long `turn`, those that keep most first (the
    /// longer opening on a tie).
    fn each_open<'a>(
        turn: &'a [u32],
        trunk: Option<&'a trunk_key::TrunkKey>,
    ) -> impl Iterator<Item = Self> + 'a {
        let mut kept: Vec<(usize, usize)> = (OPEN_HEAD_LEAST..=OPEN_HEAD)
            .flat_map(|head| (0..=OPEN_TAIL).map(move |tail| (head, tail)))
            .filter(|&(head, tail)| head + tail + FORM_GAP < turn.len())
            .collect();
        kept.sort_by_key(|&(head, tail)| std::cmp::Reverse((head + tail, head)));
        kept.into_iter()
            .map(move |(head, tail)| Self::open(turn, head, tail, trunk))
    }
    /// The kept tokens, read back out of the three words.
    fn kept(&self) -> Vec<u32> {
        let mut tokens = Vec::new();
        for &word in &self.words {
            let places = (127 - word.leading_zeros()) / 12;
            for place in (0..places).rev() {
                tokens.push(((word >> (12 * place)) & 0xfff) as u32);
            }
        }
        tokens
    }
    /// The same form, marked as one over class codes: it never meets a form
    /// over tokens.
    fn classed(mut self) -> Self {
        self.gap_len |= CLASS_FORM;
        self
    }
}

/// How a held row's slot names the next token.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Entry {
    #[default]
    Empty,
    Token(u32),
    /// The Pick read with its query taken from the question: the token
    /// `ahead` places after the latest earlier stand of the question token
    /// `back` places before the reply (that token itself when `ahead` is 0).
    Pointer {
        back: u8,
        ahead: u8,
        /// The stand must match the question token before it as well (the
        /// Pick read's pair).
        wide: bool,
        /// The token that must stand just before the one read (the word a
        /// value follows: `is`, `to`, `in`). Unused when `ahead` is 0.
        before: u16,
    },
    /// The token after the one the last pointer, copy or `Next` read.
    Next,
    /// The exact copy read ([`copy_at`]).
    Copy,
}

/// A place in a reply: the tokens before the target, the first token the
/// reads may see, the reply's start, the place the last copy read and the
/// id that ends a reply.
#[derive(Debug, Clone, Copy)]
struct Place<'a> {
    tokens: &'a [u32],
    floor: usize,
    start: usize,
    cursor: Option<usize>,
    stand: &'a Stand,
    eos: u32,
}

/// How a pointer picks the stand it reads from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum StandBy {
    /// The latest earlier stand of the question token; the word before the
    /// value is checked after.
    #[default]
    Latest,
    /// The latest stand where the question token and the word before the
    /// value both hold: the value is bound to the pair.
    Pair,
    /// As `Pair`, with the pair compared by its octonion bind address.
    Octonion,
}

/// How held rows rank and gain their slots, and whether a copy has a row
/// for the token ahead alone. All off is the reader as first written.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub struct Reads {
    /// Slots rank by how often they were right of the times they named
    /// anything, a read before a token on a tie; off, by times right.
    pub precise: bool,
    /// A target only token slots named still adds the reads that name it,
    /// and a trusted token a read of the row also names is read from there.
    pub explain: bool,
    /// After a copied token, a row keyed by the token ahead alone is read
    /// between the place's own row and the row every copied token shares.
    pub tail_row: bool,
    /// A place is answered by the best-standing slot of any held form's
    /// row; off, by the first form (most specific first) whose row answers.
    pub across: bool,
    /// A token answered with no place it was read from takes the place a
    /// read in another held form's row names the same token from.
    pub agree: bool,
    /// A copy reads on from the place the token before was read from where
    /// the last two tokens stand there; off, always from their latest place.
    pub stay: bool,
    /// A reply id read from a place stands in the reply so far as its own
    /// token where a token slot of a row the place reads names it and was
    /// right at least as often as any read of that row that names it; off,
    /// every id read from a place stands as a copied one. So a token the
    /// reply always says is addressed the same whether the prompt held it
    /// or not.
    pub named: bool,
    /// A token a row reads from a place is read from the place after the
    /// last one a copy read wherever that place holds the same token, before
    /// the place of a higher-ranked pointer or copy read naming it; so a
    /// copied run goes on and the reply so far keeps one run where the next
    /// id of the run is the one read.
    pub carry: bool,
    /// As `carry`, only where the row holds a next-token slot that names
    /// the same token: the next-token read stands before the pointer or
    /// copy read that names it, whatever their rank.
    pub carry_held: bool,
    /// Where the first ranked slot that names a token here is a pointer and
    /// the row holds a next-token slot, right at least as often as the read
    /// trusts, that names another token, the next-token read answers: the
    /// next id of the run being read goes before a pointer naming another
    /// prompt's value, whatever their rank.
    pub next_first: bool,
    /// Under `next_first`, a pointer that names the end of the reply keeps
    /// its answer: the next-token read gives way only where the pointer
    /// names a value, so a reply still stops where the pointer says so.
    pub next_keeps_end: bool,
    /// Under `next_first`, a pointer keeps its answer where a token slot
    /// the read trusts in the same row names the same id: two slots agree on
    /// the value, so the next-token read does not overrule them.
    pub next_keeps_token: bool,
}

/// The stand choice and, for the octonion bind, its table.
#[derive(Debug, Clone, Default)]
pub struct Stand {
    by: StandBy,
    bind: bind::BindTable,
    reads: Reads,
    /// What of the trunk the reply so far, the tail and a pointer's word
    /// are read from ([`Asked::with_rest`]); none: they are token ids.
    rest: Option<trunk_key::Keyed>,
    /// One trunk code a token under `rest`, or empty.
    ones: Vec<u16>,
    /// The trunk tables under `rest`.
    trunk: Option<std::sync::Arc<trunk_key::TrunkKey>>,
    /// Which of the three are read so ([`KEY_HISTORY`], [`KEY_TAIL`],
    /// [`KEY_WORD`]); the others stay token ids.
    keys: u8,
    /// A token's address code, for a tail under [`KEY_TAIL_ADDRESS`] and a
    /// stand under [`KEY_STAND_ADDRESS`].
    tails: Vec<u16>,
    /// Question tokens a pointer TRAIN writes may anchor on and places it
    /// may read ahead ([`Asked::with_reach`]); 0 is [`POINTER_BACK`] and
    /// [`POINTER_AHEAD`]. A TRAIN choice, not saved: a slot holds its own.
    back: usize,
    ahead: usize,
    /// Whether TRAIN also writes a row its pointers at a target a next or
    /// copy slot already named and no pointer slot did
    /// ([`Asked::with_beside`]): 0 no, 1 yes, 2 yes and above the slot that
    /// named it. A TRAIN choice, not saved.
    beside: u8,
    /// How many of the reply's own last ids a pointer TRAIN writes may also
    /// anchor on ([`Asked::with_reply_anchors`]), and whether those are
    /// tried before the tokens of the question. A TRAIN choice, not saved: a
    /// slot holds its own `back`.
    reply: usize,
    reply_first: bool,
}

/// The reply so far, the tail and a pointer's word, as marks of
/// [`Asked::with_rest_keys`].
pub const KEY_HISTORY: u8 = 1;
pub const KEY_TAIL: u8 = 2;
pub const KEY_WORD: u8 = 4;
pub const KEYS_ALL: u8 = KEY_HISTORY | KEY_TAIL | KEY_WORD;
/// The tail read from the trunk address of its token, whatever `rest` is; not
/// with [`KEY_TAIL`].
pub const KEY_TAIL_ADDRESS: u8 = 8;
/// A pointer's stand, the question token compared with the tokens before it,
/// compared as `rest` codes a token; or, whatever `rest` is, as the trunk
/// address does. Not both.
pub const KEY_STAND: u8 = 16;
pub const KEY_STAND_ADDRESS: u8 = 32;
/// The two tokens a pair row is addressed by and the copy read compares,
/// coded as `rest` codes a token; or, whatever `rest` is, as the trunk
/// address does. Not both. The row still names token ids.
pub const KEY_PAIR: u8 = 64;
pub const KEY_PAIR_ADDRESS: u8 = 128;
/// Every mark [`Asked::with_rest_keys`] takes.
pub const KEYS_ANY: u8 =
    KEYS_ALL | KEY_TAIL_ADDRESS | KEY_STAND | KEY_STAND_ADDRESS | KEY_PAIR | KEY_PAIR_ADDRESS;
// Every bit of a `u8` is one of these marks, so no `keys` marks one past
// [`KEYS_ANY`]. A ninth mark would need a wider type and a check for it.
const _: () = assert!(KEYS_ANY == u8::MAX);

/// Whether `keys` marks at least one key and no key read two ways. None can
/// lie past [`KEYS_ANY`], which holds every bit.
pub fn keys_allowed(keys: u8) -> bool {
    let tails = KEY_TAIL | KEY_TAIL_ADDRESS;
    let stands = KEY_STAND | KEY_STAND_ADDRESS;
    let pairs = KEY_PAIR | KEY_PAIR_ADDRESS;
    keys != 0 && keys & tails != tails && keys & stands != stands && keys & pairs != pairs
}

impl Stand {
    fn pointer_back(&self) -> usize {
        if self.back == 0 {
            POINTER_BACK
        } else {
            self.back
        }
    }
    fn pointer_ahead(&self) -> usize {
        if self.ahead == 0 {
            POINTER_AHEAD
        } else {
            self.ahead
        }
    }
    /// Every `back` a pointer TRAIN writes is tried with, in the order
    /// tried: the tokens before the reply nearest first, and the reply's own
    /// last ids ([`REPLY_ANCHOR`] up) before or after them.
    fn pointer_backs(&self) -> Vec<u8> {
        let question = (0..self.pointer_back()).map(|back| back as u8);
        let reply = (0..self.reply).map(|back| REPLY_ANCHOR + back as u8);
        if self.reply_first {
            reply.chain(question).collect()
        } else {
            question.chain(reply).collect()
        }
    }
    /// The key the reply so far is read from, where it is read from the
    /// trunk.
    fn framed(&self) -> Option<trunk_key::Keyed> {
        self.rest.filter(|_| self.keys & KEY_HISTORY != 0)
    }
    /// A token as the reply so far, the tail and a pointer's word hold it:
    /// its trunk code under `rest`, else itself. A token past the table has
    /// the code of token zero.
    fn one(&self, token: u32, key: u8) -> u32 {
        let by_address = match key {
            KEY_TAIL => self.keys & KEY_TAIL_ADDRESS != 0,
            KEY_STAND => self.keys & KEY_STAND_ADDRESS != 0,
            KEY_PAIR => self.keys & KEY_PAIR_ADDRESS != 0,
            _ => false,
        };
        if let (true, Some(first)) = (by_address, self.tails.first()) {
            return u32::from(*self.tails.get(token as usize).unwrap_or(first));
        }
        match self.ones.first() {
            None => token,
            Some(_) if self.keys & key == 0 => token,
            Some(first) => u32::from(*self.ones.get(token as usize).unwrap_or(first)),
        }
    }
}

/// The held row that answered a place: its key apart from the form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Hit {
    own: bool,
    history: [u128; 2],
    tail: u32,
    empty: bool,
}

/// A slot's answer and, for a copying slot, the place it read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Named {
    token: u32,
    source: Option<usize>,
    /// The slot that named it ([`Entry::Empty`] for the ladder).
    by: Entry,
}

impl Place<'_> {
    /// The token after the one the last copy read, while it lies before the
    /// reply.
    fn ahead(&self) -> Option<u32> {
        let source = self.cursor? + 1;
        (source < self.start).then(|| self.tokens[source])
    }
}

/// The place a pointer anchors on: the token `back` places before the reply,
/// or from [`REPLY_ANCHOR`] up the reply's own id `back - REPLY_ANCHOR`
/// places before its end. None where no such token stands; a reply anchor
/// never falls back on the question.
fn anchor_place(at: &Place, back: u8) -> Option<usize> {
    match back.checked_sub(REPLY_ANCHOR) {
        None => at.start.checked_sub(1 + usize::from(back)),
        Some(back) => at
            .tokens
            .len()
            .checked_sub(1 + usize::from(back))
            .filter(|&anchor| anchor >= at.start),
    }
}

/// The place a pointer reads: `ahead` places after the latest earlier stand
/// of the token it anchors on ([`anchor_place`]).
/// `before` is the word that must stand just before the value; `None` takes
/// the latest stand whatever stands there.
fn pointer_source(
    at: &Place,
    back: u8,
    ahead: u8,
    wide: bool,
    before: Option<u16>,
) -> Option<usize> {
    let tokens = at.tokens;
    let anchor = anchor_place(at, back)?;
    let low = at.floor + usize::from(wide);
    if anchor < low {
        return None;
    }
    if ahead == 0 {
        return Some(anchor);
    }
    let reach = usize::from(ahead);
    let key = tokens[anchor];
    // The stand compares tokens as the reader's stand codes them.
    let coded = |place: usize| at.stand.one(tokens[place], KEY_STAND);
    let stood = |place: usize| coded(place) == coded(anchor);
    let wide_holds = |place: usize| !wide || coded(place - 1) == coded(anchor - 1);
    let by = match before {
        Some(_) => at.stand.by,
        None => StandBy::Latest,
    };
    let holds = |place: usize| match (by, before) {
        (StandBy::Pair, Some(word)) => {
            stood(place) && at.stand.one(tokens[place + reach - 1], KEY_WORD) == u32::from(word)
        }
        // One place ahead the word before the value is the stand itself.
        (StandBy::Octonion, Some(_)) if reach == 1 => tokens[place] == key,
        (StandBy::Octonion, Some(word)) => {
            let wanted = at.stand.bind.address(key, u32::from(word));
            wanted.is_some()
                && at
                    .stand
                    .bind
                    .address(tokens[place], tokens[place + reach - 1])
                    == wanted
        }
        _ => stood(place),
    };
    let source = match by {
        // The latest stand of the token, even one too near the question.
        StandBy::Latest => {
            let stand = (low..anchor)
                .rev()
                .find(|&place| wide_holds(place) && stood(place))?;
            stand + reach
        }
        _ => {
            (low..anchor)
                .rev()
                .filter(|&place| place + reach < anchor)
                .find(|&place| wide_holds(place) && holds(place))?
                + reach
        }
    };
    if source >= anchor {
        return None;
    }
    match before {
        Some(word)
            if by == StandBy::Latest
                && at.stand.one(tokens[source - 1], KEY_WORD) != u32::from(word) =>
        {
            None
        }
        _ => Some(source),
    }
}

impl Entry {
    /// The pointer of this `back`, `ahead`, `wide` that reads `target` here,
    /// bound to the token before it. Under [`StandBy::Latest`] only the
    /// latest stand is tried; otherwise the latest stand that reads `target`.
    fn pointer(at: &Place, back: u8, ahead: u8, wide: bool, target: u32) -> Option<Entry> {
        let tokens = at.tokens;
        let before = if ahead == 0 {
            pointer_source(at, back, ahead, wide, None)?;
            0
        } else if at.stand.by == StandBy::Latest {
            let source = pointer_source(at, back, ahead, wide, None)?;
            u16::try_from(at.stand.one(tokens[source - 1], KEY_WORD)).ok()?
        } else {
            let anchor = anchor_place(at, back)?;
            let low = at.floor + usize::from(wide);
            let reach = usize::from(ahead);
            let source = (low..anchor)
                .rev()
                .filter(|&place| place + reach < anchor)
                .find(|&place| {
                    let coded = |place: usize| at.stand.one(tokens[place], KEY_STAND);
                    coded(place) == coded(anchor)
                        && (!wide || coded(place - 1) == coded(anchor - 1))
                        && tokens[place + reach] == target
                })?
                + reach;
            u16::try_from(at.stand.one(tokens[source - 1], KEY_WORD)).ok()?
        };
        Some(Entry::Pointer {
            back,
            ahead,
            wide,
            before,
        })
    }
    fn name(self, at: &Place) -> Option<Named> {
        let tokens = at.tokens;
        let source = match self {
            Entry::Empty => return None,
            Entry::Token(token) => {
                return Some(Named {
                    token,
                    source: None,
                    by: self,
                })
            }
            Entry::Pointer {
                back,
                ahead,
                wide,
                before,
            } => pointer_source(at, back, ahead, wide, (ahead > 0).then_some(before))?,
            Entry::Next => {
                let source = at.cursor? + 1;
                if source >= at.start {
                    return None;
                }
                source
            }
            Entry::Copy => {
                let last = tokens.len().checked_sub(1)?;
                let stands = |place: usize| {
                    tokens[place - 1] == tokens[last - 1] && tokens[place] == tokens[last]
                };
                // The place the token before was read from, where the pair
                // stands there ([`Reads::stay`]); else the pair's latest.
                let held = at
                    .cursor
                    .filter(|&place| at.stand.reads.stay && place > at.floor && place < last)
                    .filter(|&place| stands(place));
                match held {
                    Some(place) => place + 1,
                    None => (at.floor + 1..last).rev().find(|&place| stands(place))? + 1,
                }
            }
        };
        Some(Named {
            token: tokens[source],
            source: Some(source),
            by: self,
        })
    }
}

/// An answering slot's record: times right, and times it named anything
/// plus one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Standing {
    right: u64,
    named: u64,
    token: bool,
}

impl Standing {
    /// Right more often of the times it spoke; level, a read before a token.
    fn beats(self, other: Self) -> bool {
        (self.right * other.named)
            .cmp(&(other.right * self.named))
            .then(other.token.cmp(&self.token))
            .is_gt()
    }
}

/// A row held under a question form: slots that name the next token, ranked
/// by how often each was right.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeldRow {
    entry: [Entry; MAX_SLOTS],
    count: [u32; MAX_SLOTS],
    /// Times a slot named a token that was not the target (kept under
    /// [`Reads::precise`]).
    wrong: [u32; MAX_SLOTS],
}

impl HeldRow {
    /// Live slots with their counts, most often right first (the lower slot
    /// on a tie).
    fn ranked(&self, precise: bool) -> impl Iterator<Item = (Entry, u32)> + '_ {
        let mut slots: [usize; MAX_SLOTS] = std::array::from_fn(|slot| slot);
        // Right of the times it named anything, with one doubt added so two
        // lucky reads do not outrank a long record.
        let named = |slot: usize| u64::from(self.count[slot]) + u64::from(self.wrong[slot]) + 1;
        let is_token = |slot: usize| matches!(self.entry[slot], Entry::Token(_));
        slots.sort_by(|&a, &b| {
            let by_count = self.count[b].cmp(&self.count[a]);
            if !precise {
                return by_count;
            }
            (u64::from(self.count[b]) * named(a))
                .cmp(&(u64::from(self.count[a]) * named(b)))
                .then(is_token(a).cmp(&is_token(b)))
                .then(by_count)
        });
        slots
            .into_iter()
            .filter(|&slot| self.count[slot] > 0)
            .map(|slot| (self.entry[slot], self.count[slot]))
    }
    /// Live slots with their counts, in no order: for what a row holds
    /// whatever its ranking.
    fn live(&self) -> impl Iterator<Item = (Entry, u32)> + '_ {
        (0..MAX_SLOTS)
            .filter(|&slot| self.count[slot] > 0)
            .map(|slot| (self.entry[slot], self.count[slot]))
    }
    /// The first ranked slot, right at least `least` times, that names
    /// anything here. Its place is the one any such slot read that token
    /// from, so a token slot a copy agrees with still carries the copy on.
    fn read(&self, at: &Place, least: u32) -> Option<Named> {
        let named = self
            .ranked(at.stand.reads.precise)
            .filter(|&(_, count)| count >= least)
            .find_map(|(entry, _)| entry.name(at))?;
        // Under `next_first` a pointer gives way to the row's next-token read
        // where that names another token; under `next_keeps_end`, not where
        // the pointer names the end; under `next_keeps_token`, not where a
        // trusted token slot names the pointer's id.
        let agrees = || {
            (0..MAX_SLOTS).any(|slot| {
                self.count[slot] >= least
                    && matches!(self.entry[slot], Entry::Token(token) if token == named.token)
            })
        };
        let keeps = (at.stand.reads.next_keeps_end && named.token == at.eos)
            || (at.stand.reads.next_keeps_token && agrees());
        let named = match named.by {
            Entry::Pointer { .. } if at.stand.reads.next_first && !keeps => (0..MAX_SLOTS)
                .any(|slot| self.count[slot] >= least && self.entry[slot] == Entry::Next)
                .then(|| Entry::Next.name(at))
                .flatten()
                .filter(|next| next.token != named.token)
                .unwrap_or(named),
            _ => named,
        };
        Some(Named {
            // Under `explain` a read right even once that names the same
            // token as the trusted slot is where the token was read.
            source: self.source_of(
                at,
                named.token,
                if at.stand.reads.explain { 1 } else { least },
            ),
            ..named
        })
    }
    /// The row's answer with the record of the slot that gave it.
    fn best(&self, at: &Place, least: u32) -> Option<(Named, Standing)> {
        let named = self.read(at, least)?;
        let slot =
            (0..MAX_SLOTS).find(|&slot| self.count[slot] > 0 && self.entry[slot] == named.by)?;
        let right = u64::from(self.count[slot]);
        Some((
            named,
            Standing {
                right,
                named: right + u64::from(self.wrong[slot]) + 1,
                token: matches!(named.by, Entry::Token(_)),
            },
        ))
    }
    /// True when the best slot (right at least `least` times) is a pointer
    /// or the copy read and it names nothing here: the row is about to
    /// answer from a lower slot for a fact the context does not hold.
    fn empty_read(&self, at: &Place, least: u32) -> bool {
        self.ranked(at.stand.reads.precise)
            .find(|&(_, count)| count >= least)
            .is_some_and(|(entry, _)| {
                matches!(entry, Entry::Pointer { .. } | Entry::Copy) && entry.name(at).is_none()
            })
    }
    /// How often this row's token slot for `token` was right, and how often
    /// its most-right read that names `token` here was ([`Reads::named`]).
    fn said(&self, at: &Place, token: u32) -> (u32, u32) {
        let mut own = 0u32;
        let mut read = 0u32;
        for slot in 0..MAX_SLOTS {
            if self.count[slot] == 0 {
                continue;
            }
            match self.entry[slot] {
                Entry::Token(held) if held == token => own = self.count[slot],
                Entry::Token(_) => {}
                entry => {
                    if entry.name(at).is_some_and(|named| named.token == token) {
                        read = read.max(self.count[slot]);
                    }
                }
            }
        }
        (own, read)
    }
    /// The place the first ranked copying slot, right at least `least`
    /// times, read `target` from.
    fn source_of(&self, at: &Place, target: u32, least: u32) -> Option<usize> {
        let source = self
            .ranked(at.stand.reads.precise)
            .filter(|&(_, count)| count >= least)
            .filter_map(|(entry, _)| entry.name(at))
            .find(|named| named.token == target && named.source.is_some())
            .and_then(|named| named.source)?;
        // Under `carry` the next-token read's place goes first where it
        // names the same token; under `carry_held` only where the row holds
        // a next-token slot.
        let reads = at.stand.reads;
        let held = || {
            (0..MAX_SLOTS).any(|slot| self.count[slot] >= least && self.entry[slot] == Entry::Next)
        };
        let next = (reads.carry || (reads.carry_held && held()))
            .then(|| Entry::Next.name(at))
            .flatten()
            .filter(|named| named.token == target)
            .and_then(|named| named.source);
        Some(next.unwrap_or(source))
    }
    fn insert(&mut self, entry: Entry) {
        self.insert_from(entry, 1);
    }
    /// As [`HeldRow::insert`], the slot starting at `count` times right.
    fn insert_from(&mut self, entry: Entry, count: u32) {
        if let Some(slot) = (0..MAX_SLOTS).find(|&slot| self.count[slot] == 0) {
            self.entry[slot] = entry;
            self.count[slot] = count;
            self.wrong[slot] = 0;
            return;
        }
        let weakest = (0..MAX_SLOTS)
            .rev()
            .min_by_key(|&slot| self.count[slot])
            .unwrap_or(0);
        self.count[weakest] -= 1;
        if self.count[weakest] == 0 {
            self.entry[weakest] = entry;
            self.count[weakest] = count;
            self.wrong[weakest] = 0;
        }
    }
    /// Every slot that names `target` grows. When none does (the output
    /// error), the token and each read that names it are added. Under
    /// [`Reads::explain`] the reads are added too when only token slots
    /// named it, so a row first met with one kind of value still learns
    /// where values are read. `pointers` holds this place's pointers once
    /// found: they are the same for every row written at it.
    fn take(&mut self, at: &Place, target: u32, pointers: &mut Option<Vec<Entry>>) {
        let reads = at.stand.reads;
        let right = |entry: Entry| entry.name(at).is_some_and(|named| named.token == target);
        let mut hit = false;
        let mut read_hit = false;
        let mut pointer_hit = false;
        // The most a next or copy slot that named the target has been right.
        let mut lead = 0u32;
        for slot in 0..MAX_SLOTS {
            if self.count[slot] == 0 {
                continue;
            }
            match self.entry[slot].name(at) {
                Some(named) if named.token == target => {
                    self.count[slot] = self.count[slot].saturating_add(1);
                    hit = true;
                    read_hit |= !matches!(self.entry[slot], Entry::Token(_));
                    pointer_hit |= matches!(self.entry[slot], Entry::Pointer { .. });
                    if matches!(self.entry[slot], Entry::Next | Entry::Copy) {
                        lead = lead.max(self.count[slot]);
                    }
                }
                Some(_) if reads.precise => {
                    self.wrong[slot] = self.wrong[slot].saturating_add(1);
                }
                _ => {}
            }
        }
        // Under `beside` a target a next or copy slot named, and no pointer
        // slot did, still gains its pointers: the row then holds a read that
        // finds the value where the question says, not only where it lay.
        let beside = at.stand.beside != 0 && lead > 0 && !pointer_hit;
        if hit && (read_hit || !reads.explain) && !beside {
            return;
        }
        if !beside {
            if !hit {
                self.insert(Entry::Token(target));
            }
            for entry in [Entry::Next, Entry::Copy] {
                if right(entry) {
                    self.insert(entry);
                }
            }
        }
        let from = if beside && at.stand.beside == 2 {
            lead.saturating_add(1)
        } else {
            1
        };
        // A wide pointer with no reach ahead is the narrow one; it is skipped.
        let reach = at.stand.pointer_ahead();
        let found = pointers.get_or_insert_with(|| {
            at.stand
                .pointer_backs()
                .into_iter()
                .flat_map(|back| {
                    (0..=reach).flat_map(move |ahead| {
                        [true, false].map(move |wide| (back, ahead as u8, wide))
                    })
                })
                .filter(|&(_, ahead, wide)| !(ahead == 0 && wide))
                .filter_map(|(back, ahead, wide)| Entry::pointer(at, back, ahead, wide, target))
                .filter(|&entry| right(entry))
                .take(POINTERS_ADDED)
                .collect()
        });
        for &entry in found.iter() {
            self.insert_from(entry, from);
        }
    }
}

/// A held row's address: the form, the reply so far, and after a copied
/// token the token the copy would read next ([`AT_START`] elsewhere,
/// [`AFTER_COPY`] for the row every copied token shares). The token ahead
/// is how a copy knows to stop: a comma, a full stop or a line end in the
/// source each has its own row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct HeldKey {
    form: u32,
    history: [u128; 2],
    tail: u32,
    /// The rows for replies whose first read came up empty.
    empty: bool,
}

fn slot_kind(entry: Entry) -> &'static str {
    match entry {
        Entry::Empty => "ladder",
        Entry::Token(_) => "token",
        Entry::Pointer { .. } => "pointer",
        Entry::Next => "next",
        Entry::Copy => "copy",
    }
}

/// The first place a reply leaves its reference ([`Asked::slot_trace`]).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SlotTrace {
    /// `exact`, `no form`, `stops short` (the reply ends with no id where
    /// the reference has one) or `departs`.
    pub outcome: &'static str,
    /// The reply was read from the rows for an empty read.
    pub empty_pass: bool,
    pub place: Option<usize>,
    pub wanted: Option<u32>,
    pub named: Option<u32>,
    /// `own`, `shared` or `ladder`.
    pub by_row: &'static str,
    /// `token`, `pointer`, `next`, `copy` or `ladder`.
    pub by_slot: &'static str,
    /// Held rows the place reads, under any form.
    pub rows_read: usize,
    /// The best slot of the answering row that names the wanted id.
    pub in_the_answering_row: Option<SlotSeen>,
    /// The first slot of another row the place reads that names it.
    pub in_another_row: Option<SlotSeen>,
    /// Reads TRAIN could have written here that name the wanted id.
    pub next_names_it: bool,
    pub copy_names_it: bool,
    pub a_pointer_names_it: bool,
    pub it_stands_in_the_prompt: bool,
    /// How far the wanted id stands from what a pointer anchors on.
    pub reach: Option<Reach>,
    /// The same for the reference's id at a place the reply got right, and
    /// the slot that named it there (a control).
    pub reach_at_the_control_place: Option<Reach>,
    pub control_by_slot: &'static str,
    /// Every pointer slot of the rows the first wrong place reads, and what
    /// each names there.
    pub pointers_held: Vec<PointerSeen>,
    /// The first pointers TRAIN's search would write there for the wanted
    /// id: tokens back, places ahead, wide (1) or not.
    pub pointers_searched: Vec<[u32; 3]>,
    /// What each of them anchors on.
    pub anchors_searched: Vec<AnchorSeen>,
    /// The pointer slots of the rows the control place reads.
    pub control_pointers_held: Vec<PointerSeen>,
    /// At the first wrong place: the held rows that share parts of the
    /// address the place reads.
    pub rows_elsewhere: Option<RowsElsewhere>,
    /// Per reply id before the first wrong place: 1 where the reader read
    /// it from a place in the prompt, 0 where a token slot or the ladder
    /// named it. The reply so far is addressed by this too.
    pub copied: Vec<u8>,
    /// The same before the control place.
    pub control_copied: Vec<u8>,
    /// Every slot of the row that answers the first wrong place, best
    /// first, with TRAIN's counts and what it names there.
    pub answering_row_slots: Vec<RowSlotSeen>,
    /// The same for the row that answers the control place.
    pub control_row_slots: Vec<RowSlotSeen>,
}

/// A slot of the row that answers a place ([`Asked::slot_trace`]).
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct RowSlotSeen {
    /// `token`, `pointer`, `next` or `copy`.
    pub kind: &'static str,
    /// Its place among the row's slots, best first.
    pub rank: usize,
    pub right: u32,
    pub wrong: u32,
    /// Right often enough for the reader to read it.
    pub read: bool,
    /// `nothing`, `the wanted id`, `the id the reply named` or `another id`.
    pub names: &'static str,
    /// A pointer's tokens back, places ahead, wide (1) or not, and the
    /// word before the value; a token slot's id.
    pub pointer: Option<[u32; 4]>,
    pub token: Option<u32>,
}

/// Held rows counted by how much of a place's address they share
/// ([`SlotTrace::rows_elsewhere`]): which part a place with no row misses.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RowsElsewhere {
    /// The forms the prompt is read under.
    pub forms_read: usize,
    /// The place's own tail: `at start`, `after copy` or `a token`.
    pub tail: &'static str,
    /// Rows keyed by the reply so far, under any form, tail and pass.
    pub same_history: usize,
    /// Of those, the rows with the place's own or shared tail.
    pub same_history_and_tail: usize,
    /// Of those, the rows under a form the prompt is read under.
    pub same_history_tail_and_form: usize,
}

/// A pointer slot of a row a place reads ([`Asked::slot_trace`]).
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct PointerSeen {
    pub own: bool,
    pub form: usize,
    pub for_an_empty_read: bool,
    pub answering_row: bool,
    /// Its place among the row's slots, best first.
    pub rank: usize,
    pub back: u8,
    pub ahead: u8,
    pub wide: bool,
    pub right: u32,
    pub wrong: u32,
    /// `nothing`, `the wanted id`, `the id the reply named` or `another id`.
    pub names: &'static str,
    pub anchor: Option<AnchorSeen>,
}

/// What a pointer anchors on at a place ([`Asked::slot_trace`]): the
/// question token `back` places before the reply and its earlier stands.
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct AnchorSeen {
    /// The question token's id.
    pub token: u32,
    /// Earlier places in the window the token stands at, as the reader's
    /// stand codes it (and, for a wide pointer, the token before it too).
    pub stands: usize,
    /// Of those, the stands with the pointer's word just before the value
    /// and the value before the anchor.
    pub stands_with_the_word: usize,
    /// The stand the pointer reads from, counted from the latest (0).
    pub read_from_latest: Option<usize>,
}

fn anchor_of(at: &Place, entry: Entry) -> Option<AnchorSeen> {
    let Entry::Pointer {
        back,
        ahead,
        wide,
        before,
    } = entry
    else {
        return None;
    };
    let tokens = at.tokens;
    let anchor = anchor_place(at, back)?;
    let low = at.floor + usize::from(wide);
    if anchor < low {
        return None;
    }
    let reach = usize::from(ahead);
    let coded = |place: usize| at.stand.one(tokens[place], KEY_STAND);
    let stood = |place: usize| {
        coded(place) == coded(anchor) && (!wide || coded(place - 1) == coded(anchor - 1))
    };
    let stands: Vec<usize> = (low..anchor).filter(|&place| stood(place)).collect();
    let source = pointer_source(at, back, ahead, wide, (ahead > 0).then_some(before));
    Some(AnchorSeen {
        token: tokens[anchor],
        stands: stands.len(),
        stands_with_the_word: stands
            .iter()
            .filter(|&&place| {
                reach > 0
                    && place + reach < anchor
                    && at.stand.one(tokens[place + reach - 1], KEY_WORD) == u32::from(before)
            })
            .count(),
        read_from_latest: source
            .filter(|_| reach > 0)
            .and_then(|source| source.checked_sub(reach))
            .map(|stand| stands.iter().filter(|&&place| place > stand).count()),
    })
}

/// Where an id stands against the pointers of a place: a pointer anchors on
/// the token `back` places before the reply, finds an earlier stand of that
/// token and reads the token `ahead` places after it.
#[derive(Debug, Clone, Copy, Default, serde::Serialize)]
pub struct Reach {
    /// `latest`, `pair` or `octonion`: how the reader picks the stand.
    pub stand_by: &'static str,
    /// Times the id stands in the window the reads may see, before the reply.
    pub stands: usize,
    /// Times it stands in the prompt before that window.
    pub stands_before_the_window: usize,
    /// Places the latest of them lies before the reply (0 the last prompt
    /// token); a pointer with no reach ahead reads it below [`POINTER_BACK`].
    pub back_of_the_latest: Option<usize>,
    /// Least reach ahead from an earlier stand of a token that an anchor
    /// below [`POINTER_BACK`] holds; a pointer exists up to [`POINTER_AHEAD`].
    pub least_ahead_within_back: Option<usize>,
    /// Least `back` of an anchor whose token stands within
    /// [`POINTER_AHEAD`] places before the id.
    pub least_back_within_ahead: Option<usize>,
    /// Least reach ahead from an earlier stand of any token of the prompt
    /// that also stands later, before the reply.
    pub least_ahead_any_back: Option<usize>,
}

fn least(held: &mut Option<usize>, new: usize) {
    *held = Some(held.map_or(new, |old| old.min(new)));
}

fn reach_of(at: &Place, wanted: u32) -> Reach {
    let tokens = at.tokens;
    let coded = |place: usize| at.stand.one(tokens[place], KEY_STAND);
    let stands: Vec<usize> = (at.floor..at.start)
        .filter(|&place| tokens[place] == wanted)
        .collect();
    let mut out = Reach {
        stand_by: match at.stand.by {
            StandBy::Latest => "latest",
            StandBy::Pair => "pair",
            StandBy::Octonion => "octonion",
        },
        stands: stands.len(),
        stands_before_the_window: tokens[..at.floor]
            .iter()
            .filter(|&&token| token == wanted)
            .count(),
        back_of_the_latest: stands.last().map(|&place| at.start - 1 - place),
        ..Reach::default()
    };
    for anchor in at.floor..at.start {
        let back = at.start - 1 - anchor;
        for &value in stands.iter().filter(|&&value| value < anchor) {
            for place in (at.floor..value).filter(|&place| coded(place) == coded(anchor)) {
                let ahead = value - place;
                least(&mut out.least_ahead_any_back, ahead);
                if back < at.stand.pointer_back() {
                    least(&mut out.least_ahead_within_back, ahead);
                }
                if ahead <= at.stand.pointer_ahead() {
                    least(&mut out.least_back_within_ahead, back);
                }
            }
        }
    }
    out
}

/// A slot that names the wanted id, in a row a place reads.
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct SlotSeen {
    pub kind: &'static str,
    pub right: u32,
    pub wrong: u32,
    /// Its place among the row's slots, best first.
    pub rank: usize,
    pub form: usize,
    pub own: bool,
    pub for_an_empty_read: bool,
    /// The row's best slot and whether it names anything here.
    pub first_slot_kind: &'static str,
    pub first_slot_names_anything: bool,
}

/// The key of a reply's first place ([`Asked::key_trace`]).
#[derive(Debug, Clone, serde::Serialize)]
pub struct KeyTrace {
    /// Tokens of the asked turn the forms are made of.
    pub turn_tokens: usize,
    /// `form`, `class`, `open`, or `none` where no form is kept.
    pub kind: &'static str,
    pub forms: Vec<FormMet>,
    pub own_tail: u32,
    pub shared_tail: Option<u32>,
    /// A held row answers the place.
    pub answered: bool,
    pub met_an_empty_read: bool,
    /// Every row at the place's own and shared tails, slot by slot.
    pub rows: Vec<String>,
}

/// The kept forms against a TRAIN stream ([`Asked::form_census`]).
#[derive(Debug, Clone, serde::Serialize)]
pub struct FormCensus {
    pub replies: usize,
    pub forms_kept: usize,
    pub forms_written_under_at_most: usize,
    pub turns_with_a_kept_form_past_them: u64,
    pub groups: Vec<FormGroup>,
    pub named: Vec<FormTurns>,
}

/// The kept forms of one kind and gap.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FormGroup {
    pub kind: &'static str,
    /// Tokens left out (for an open form, the tail it keeps).
    pub gap: u8,
    pub kept: u32,
    /// Forms that hold no row a saved reader keeps: none with a slot right
    /// [`ROW_RIGHT`] times.
    pub no_row: u32,
    pub no_row_met_only_past_them: u32,
    pub no_row_met_among_the_first: u32,
    pub no_row_met_by_no_turn: u32,
    /// Forms that hold a row, kept or not, though no TRAIN turn has them
    /// among the first.
    pub rows_though_never_among_the_first: u32,
    /// Forms with rows written and none a saved reader keeps (seen only in
    /// the reader TRAIN leaves in memory), and the TRAIN turns that have
    /// them among the first.
    pub no_row_though_written: u32,
    pub no_row_though_written_turns: u64,
    /// Forms among some turn's first with no row written at all.
    pub no_row_among_the_first_never_written: u32,
}

/// One kept form and the TRAIN turns that meet it.
#[derive(Debug, Clone, serde::Serialize)]
pub struct FormTurns {
    pub id: u32,
    pub kind: &'static str,
    pub gap: u8,
    pub gap_at: u8,
    pub rows: u32,
    pub rows_written: u32,
    pub turns_among_the_first: u32,
    pub turns_past_them: u32,
}

/// One form a reply is read under, most specific first.
#[derive(Debug, Clone, serde::Serialize)]
pub struct FormMet {
    pub id: u32,
    pub gap_at: u8,
    /// Tokens the form leaves out (for an open form, the tail it keeps).
    pub gap: u8,
    /// The form's kind bits: 0x20 keyed by the trunk, 0x40 open, 0x80 class.
    pub flags: u8,
    /// For a form keyed by a frame: the tokens kept and the frame.
    pub kept: u32,
    pub frame: u32,
    pub rows_under: usize,
    pub rows_for_an_empty_read: usize,
    /// Rows under the form at the address of an empty reply so far.
    pub rows_at_this_address: usize,
    pub tails_at_this_address: Vec<u32>,
}

/// One held row as [`Asked::rows_by_tail`] lists it: its tail and each live
/// slot as what it names, its times right and its times wrong.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TailRow {
    pub tail: u32,
    pub slots: Vec<TailSlot>,
}

/// One live slot of a [`TailRow`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TailSlot {
    pub names: String,
    pub right: u32,
    pub wrong: u32,
}

/// The reply so far as a held row sees it: each token, with a run of copied
/// tokens read in a row as one symbol, so a three-piece name and a one-piece number leave
/// the same history.
#[derive(Debug, Clone, Default)]
struct History {
    symbols: Vec<u32>,
    /// The place the last token was copied from.
    last: Option<usize>,
}

impl History {
    /// The symbol that stands for a run of copied tokens (one past the
    /// twelve-bit vocabulary).
    const COPIED: u32 = 4_096;

    fn copying(&self) -> bool {
        self.symbols.last() == Some(&Self::COPIED)
    }
    /// Takes the next reply token and the place it was copied from. A run
    /// goes on only while each token is read from the place after the last:
    /// a copy that jumps elsewhere starts a new run.
    /// `named`: the token stands as itself though it was read from a place
    /// ([`Reads::named`]); the place is kept for the next read. A token
    /// that carries a copied run on is part of the run whatever `named`
    /// says, so the place a copy stops is read as before.
    fn push(&mut self, token: u32, source: Option<usize>, named: bool) {
        match source {
            None => self.symbols.push(token),
            Some(place) => {
                let follows = self.last.is_some_and(|last| last + 1 == place);
                let run = self.copying() && follows;
                if named && !run {
                    self.symbols.push(token);
                } else if !run {
                    self.symbols.push(Self::COPIED);
                }
            }
        }
        self.last = source;
    }
    /// The last sixteen symbols, thirteen bits each under a leading one, a
    /// token as `stand` codes it. Read from the trunk frame, it is the frame
    /// the trunk holds after the tokens of the reply that were not copied,
    /// under the count of symbols and a mark of which of the last sixteen
    /// were copied runs.
    fn address(&self, stand: &Stand) -> [u128; 2] {
        let first = self.symbols.len().saturating_sub(16);
        if let (Some(trunk_key::Keyed::Frame), Some(trunk)) =
            (stand.framed(), stand.trunk.as_deref())
        {
            let own = self.symbols.iter().copied();
            let frame = trunk.frame(own.filter(|&symbol| symbol != Self::COPIED));
            let mut copied = 0u128;
            for &symbol in &self.symbols[first..] {
                copied = (copied << 1) | u128::from(symbol == Self::COPIED);
            }
            let count = self.symbols.len().min(0xffff) as u128;
            return [
                (1u128 << 64) | (count << 40) | (copied << 24) | u128::from(frame),
                1,
            ];
        }
        let mut words = [1u128; 2];
        for (place, &symbol) in self.symbols[first..].iter().enumerate() {
            let symbol = match symbol {
                Self::COPIED => symbol,
                token => stand.one(token, KEY_HISTORY),
            };
            let word = &mut words[place / 8];
            *word = (*word << 13) | u128::from(symbol);
        }
        words
    }
    /// The tail of this place's own row and, after a copied token, of the
    /// shared row. `ahead` is the token the copy would read next.
    fn tails(&self, ahead: Option<u32>, stand: &Stand) -> (u32, Option<u32>) {
        match ahead {
            Some(ahead) if self.copying() => (stand.one(ahead, KEY_TAIL), Some(AFTER_COPY)),
            None if self.copying() => (AFTER_COPY, None),
            _ => (AT_START, None),
        }
    }
}

/// Rows held under the asked turn's form for the whole reply (the question
/// carried across the reply), each keyed by the form and the reply so far.
#[derive(Debug, Clone)]
pub struct Asked {
    eos: u32,
    bos: u32,
    context: usize,
    /// One class code per token (its writer cell), or empty: a turn none of
    /// whose token forms is kept is then read under the forms of its codes.
    codes: Vec<u16>,
    /// Read choice, not saved: a turn whose most specific class form has a
    /// shorter gap than its most specific token form is read under its class
    /// forms.
    sharper: bool,
    /// Read choice, not saved: the trace also lists every row consulted,
    /// each slot with its right and wrong counts and what it names.
    dump: bool,
    /// First-pass choice, not saved: turns are also counted under their
    /// open forms. A read uses whatever forms are kept.
    open: bool,
    /// The trunk tables question forms are keyed by, or none: forms are then
    /// keyed by their tokens.
    trunk: Option<std::sync::Arc<trunk_key::TrunkKey>>,
    stand: std::sync::Arc<Stand>,
    seen: HashMap<Form, u32>,
    rows: HashMap<HeldKey, HeldRow>,
    /// The whole turns among the kept forms, read out on the first routed
    /// read. Not saved: the forms hold them.
    routes: std::sync::OnceLock<route::Routes>,
    /// The frames of the told turns among the kept forms, read out on the
    /// first routed read. Not saved: the forms and rows hold them.
    frames: std::sync::OnceLock<Scanned>,
    /// Every token a read of a kept turn holds as itself
    /// ([`Asked::told_key`]). Read out on the first routed read, not saved.
    held: std::sync::OnceLock<Vec<u32>>,
    /// Where the kept turns are placed after told turns already read
    /// ([`Asked::placed`]). Not saved.
    placements: Placements,
    /// The frame each told turn is bound to ([`Asked::bound`]). Not saved.
    cotold: cotold::Bound,
    /// The word each gram of an asked turn is kin to, counted from a wider
    /// stream than TRAIN ([`kin::Kin`]). Empty unless read in beside the
    /// reader ([`Asked::read_kin`]). Not saved.
    kin: kin::Kin,
    /// How a told turn no frame reads is read, counted from a wider stream
    /// than TRAIN ([`told::Told`]). None unless read in beside the reader
    /// ([`Asked::read_told`]). Not saved.
    told: Option<told::Told>,
}

/// Tokens marked as met, read back once each in order. A token past
/// [`TOLD_UNHELD`] is no id of the vocabulary and is kept apart.
#[derive(Debug, Default)]
struct Marks {
    bits: Vec<u64>,
    past: Vec<u32>,
}

impl Marks {
    fn mark(&mut self, token: u32) {
        if token >= TOLD_UNHELD {
            self.past.push(token);
            return;
        }
        let word = (token / 64) as usize;
        if word >= self.bits.len() {
            self.bits.resize(word + 1, 0);
        }
        self.bits[word] |= 1 << (token % 64);
    }
    fn sorted(mut self) -> Vec<u32> {
        self.past.sort_unstable();
        self.past.dedup();
        let mut tokens: Vec<u32> = (0..self.bits.len() as u32 * 64)
            .filter(|token| self.bits[(token / 64) as usize] >> (token % 64) & 1 == 1)
            .collect();
        tokens.extend(self.past);
        tokens
    }
}

/// What one pass over the rows reads out for the routed read
/// ([`Asked::scanned`]).
#[derive(Debug, Clone)]
struct Scanned {
    frames: route::Frames,
    /// Of the rows under the kept turns' forms: the tokens they give, the
    /// words their pointers name and the tokens ahead they are keyed by,
    /// in order.
    under: Vec<u32>,
}

/// By told key, for each kept turn: the told turn it is placed at
/// (`Some(Some(turn))`), none (`Some(None)`), or never asked (`None`).
type KeptPlacements = HashMap<Vec<u32>, Vec<Option<Option<usize>>>>;

/// The placements kept beside a reader, by [`Asked::told_key`]: for each
/// kept turn the told turn it is placed at, or that it was never asked
/// for. A copy of the reader starts with none.
#[derive(Debug, Default)]
struct Placements {
    kept: std::sync::Mutex<KeptPlacements>,
    reads: std::sync::atomic::AtomicU64,
}

impl Clone for Placements {
    fn clone(&self) -> Self {
        Self::default()
    }
}

/// The kept turns of one routed read, each placed the first time it is
/// asked for ([`Asked::placing`]).
struct Placing<'a> {
    asked: &'a Asked,
    ladder: &'a Ladder,
    told: &'a [u32],
    limit: usize,
    tells: Vec<(Vec<u32>, Vec<&'a [u32]>)>,
    key: Vec<u32>,
    /// Per kept turn: where it is placed, once known.
    cells: std::cell::RefCell<Vec<Option<Option<usize>>>>,
    /// Per kept turn: read here by held rows alone, so kept afterwards.
    keeps: std::cell::RefCell<Vec<bool>>,
}

impl Placing<'_> {
    /// The names of the told turns, each in token order.
    fn names(&self) -> Vec<Vec<u32>> {
        self.tells.iter().map(|(names, _)| names.clone()).collect()
    }
    /// The told turn kept turn `kept` is placed at, read now if it is not
    /// known yet.
    fn at(&self, kept: usize) -> Option<usize> {
        if let Some(known) = self.cells.borrow()[kept] {
            return known;
        }
        let (placed, held) =
            self.asked
                .placed_one(self.ladder, self.told, &self.tells, kept, self.limit);
        self.cells.borrow_mut()[kept] = Some(placed);
        self.keeps.borrow_mut()[kept] = held;
        placed
    }
    /// Whether any kept turn is placed: those already known are asked
    /// first, and the rest are read only until one is.
    fn any(&self) -> bool {
        let known = self.cells.borrow().clone();
        known.iter().any(|cell| matches!(cell, Some(Some(_))))
            || (0..known.len())
                .filter(|&kept| known[kept].is_none())
                .any(|kept| self.at(kept).is_some())
    }
    /// Keeps what was read here beside the reader. A read the ladder had a
    /// part in saw the tokens themselves, and is made again each time.
    fn keep(self) {
        let keeps = self.keeps.into_inner();
        if !keeps.contains(&true) {
            return;
        }
        let cells = self.cells.into_inner();
        if let Ok(mut kept) = self.asked.placements.kept.lock() {
            if kept.len() >= PLACEMENTS_KEPT && !kept.contains_key(&self.key) {
                kept.clear();
            }
            let row = kept
                .entry(self.key)
                .or_insert_with(|| vec![None; cells.len()]);
            for (at, cell) in cells.into_iter().enumerate() {
                if keeps[at] {
                    row[at] = cell;
                }
            }
        }
    }
}

impl Asked {
    pub fn new(context: usize, bos: u32, eos: u32) -> Self {
        Self {
            eos,
            bos,
            context,
            codes: Vec::new(),
            sharper: false,
            dump: false,
            open: false,
            trunk: None,
            stand: Default::default(),
            seen: HashMap::new(),
            rows: HashMap::new(),
            routes: Default::default(),
            frames: Default::default(),
            held: Default::default(),
            placements: Default::default(),
            cotold: Default::default(),
            kin: Default::default(),
            told: None,
        }
    }
    pub fn forms(&self) -> usize {
        self.seen.len()
    }
    pub fn rows(&self) -> usize {
        self.rows.len()
    }
    pub fn eos(&self) -> u32 {
        self.eos
    }
    pub fn bos(&self) -> u32 {
        self.bos
    }
    /// Tokens of context a window holds at most.
    pub fn context(&self) -> usize {
        self.context
    }
    /// Sets one class code per token, before the first pass. Codes must be
    /// below 4096 (a form holds twelve bits a place).
    pub fn with_codes(mut self, codes: Vec<u16>) -> Result<Self> {
        if codes.iter().any(|&code| code >= 4096) {
            return Err(invalid("a class code must be below 4096"));
        }
        self.codes = codes;
        Ok(self)
    }
    /// Keys question forms by the trunk frame of their kept tokens, before
    /// the first pass. Class codes are not read beside a trunk key.
    pub fn with_trunk(mut self, trunk: Option<trunk_key::TrunkKey>) -> Result<Self> {
        if trunk.is_some() && !self.codes.is_empty() {
            return Err(invalid("class codes are not read beside a trunk key"));
        }
        self.trunk = trunk
            .map(trunk_key::TrunkKey::checked)
            .transpose()?
            .map(std::sync::Arc::new);
        Ok(self)
    }
    pub fn trunk(&self) -> Option<&trunk_key::TrunkKey> {
        self.trunk.as_deref()
    }
    /// Reads the reply so far, the tail and a pointer's word from the trunk
    /// the forms are keyed by, before the first pass: by the frame (a single
    /// token by its step frames) or by the trunk address. None leaves them
    /// token ids.
    pub fn with_rest(self, rest: Option<trunk_key::Keyed>) -> Result<Self> {
        self.with_rest_keys(rest, KEYS_ALL)
    }
    /// As [`Asked::with_rest`], for those of the three keys `keys` marks.
    pub fn with_rest_keys(mut self, rest: Option<trunk_key::Keyed>, keys: u8) -> Result<Self> {
        if !keys_allowed(keys) {
            return Err(invalid(
                "the keys read from the trunk are at least one of four, none read two ways",
            ));
        }
        let (ones, trunk) = match (rest, self.trunk.as_ref()) {
            (None, _) => (Vec::new(), None),
            (Some(_), None) => {
                return Err(invalid(
                    "the other keys are read from the trunk the forms are keyed by",
                ))
            }
            (Some(by), Some(trunk)) => (trunk.ones(by)?, Some(std::sync::Arc::clone(trunk))),
        };
        let tails = match trunk.as_deref() {
            Some(trunk)
                if keys & (KEY_TAIL_ADDRESS | KEY_STAND_ADDRESS | KEY_PAIR_ADDRESS) != 0 =>
            {
                trunk.ones(trunk_key::Keyed::Address)?
            }
            _ => Vec::new(),
        };
        if rest.is_some() && self.stand.by == StandBy::Octonion {
            return Err(invalid("the octonion stand binds tokens, not trunk codes"));
        }
        self.stand = std::sync::Arc::new(Stand {
            rest,
            ones,
            trunk,
            keys: if rest.is_some() { keys } else { 0 },
            tails,
            ..(*self.stand).clone()
        });
        Ok(self)
    }
    pub fn rest(&self) -> Option<trunk_key::Keyed> {
        self.stand.rest
    }
    pub fn rest_keys(&self) -> u8 {
        self.stand.keys
    }
    /// One code a token of a vocabulary of `vocabulary` for the two tokens
    /// of a pair row, as the stand codes them ([`KEY_PAIR`],
    /// [`KEY_PAIR_ADDRESS`]); empty where the pair holds the token ids.
    pub fn pair_codes(&self, vocabulary: u32) -> Vec<u32> {
        let codes: Vec<u32> = (0..vocabulary)
            .map(|token| self.stand.one(token, KEY_PAIR))
            .collect();
        let plain = codes.iter().zip(0u32..).all(|(&code, token)| code == token);
        if plain {
            Vec::new()
        } else {
            codes
        }
    }
    /// What a file written beside a trunk names: the SHA-256 of the tables
    /// and the form key, and under [`Asked::with_rest`] of that and the key
    /// the other keys are read from.
    pub fn trunk_digest(&self) -> Option<[u8; 32]> {
        let tables = self.trunk.as_deref()?.sha256();
        Some(Self::digest_of(tables, self.stand.rest, self.stand.keys))
    }
    /// [`Asked::trunk_digest`] from the tables' own digest: itself where
    /// the other keys are token ids, so older files read as before.
    /// The marks of the keys are named where not all three are read so.
    pub fn digest_of(tables: [u8; 32], rest: Option<trunk_key::Keyed>, keys: u8) -> [u8; 32] {
        use sha2::Digest;
        let mark = match rest {
            None => return tables,
            Some(trunk_key::Keyed::Frame) => 0u8,
            Some(trunk_key::Keyed::Path) => 1,
            Some(trunk_key::Keyed::Address) => 2,
        };
        let mut hash = sha2::Sha256::new();
        hash.update(tables);
        hash.update(b"rest");
        hash.update([mark]);
        if keys != KEYS_ALL {
            hash.update([keys]);
        }
        hash.finalize().into()
    }
    /// Sets how pointers pick their stand, before the first pass. The
    /// octonion bind needs its table.
    pub fn with_stand(mut self, by: StandBy, bind: bind::BindTable) -> Result<Self> {
        if by == StandBy::Octonion && bind.words.is_empty() {
            return Err(invalid("the octonion stand needs a bind table"));
        }
        let reads = self.stand.reads;
        if by == StandBy::Octonion && self.stand.rest.is_some() {
            return Err(invalid("the octonion stand binds tokens, not trunk codes"));
        }
        self.stand = std::sync::Arc::new(Stand {
            by,
            bind,
            reads,
            ..(*self.stand).clone()
        });
        Ok(self)
    }
    /// Sets how far the pointers TRAIN writes may reach, before the first
    /// pass: the question tokens before the reply one may anchor on and the
    /// places after a stand it may read. 0 keeps [`POINTER_BACK`] or
    /// [`POINTER_AHEAD`]. Not saved; a reader read from a file holds the
    /// slots TRAIN wrote and reads them whatever their reach.
    pub fn with_reach(mut self, back: usize, ahead: usize) -> Result<Self> {
        if back > usize::from(REPLY_ANCHOR) || ahead > 255 {
            return Err(invalid(
                "a pointer reaches at most 128 tokens back and 255 places ahead",
            ));
        }
        self.stand = std::sync::Arc::new(Stand {
            back,
            ahead,
            ..(*self.stand).clone()
        });
        Ok(self)
    }
    /// Sets whether TRAIN also writes a row its pointers at a target a next
    /// or copy slot already named and no pointer slot did: 0 no, 1 yes, each
    /// new pointer right once, 2 yes, each new pointer right once more than
    /// that slot, so the row reads the pointer first until it is wrong. Not
    /// saved; the rows a pass wrote carry it.
    pub fn with_beside(mut self, beside: u8) -> Result<Self> {
        if beside > 2 {
            return Err(invalid("beside is 0, 1 or 2"));
        }
        self.stand = std::sync::Arc::new(Stand {
            beside,
            ..(*self.stand).clone()
        });
        Ok(self)
    }
    pub fn beside(&self) -> u8 {
        self.stand.beside
    }
    /// Sets how many of the reply's own last ids a pointer TRAIN writes may
    /// also anchor on, and whether they are tried before the tokens of the
    /// question (TRAIN keeps the first [`POINTERS_ADDED`] that read the
    /// target). The reply repeats words of the statement it answers from, so
    /// a value can be found after the word the reply has just said. 0 is
    /// none. Not saved; the slots a pass wrote carry their anchor, and the
    /// flat tables refuse a reader that holds one.
    pub fn with_reply_anchors(mut self, count: usize, first: bool) -> Result<Self> {
        if count > REPLY_ANCHORS {
            return Err(invalid("a pointer anchors on at most 8 reply ids"));
        }
        self.stand = std::sync::Arc::new(Stand {
            reply: count,
            reply_first: first && count > 0,
            ..(*self.stand).clone()
        });
        Ok(self)
    }
    /// The reply ids a pointer TRAIN writes may anchor on, and whether first.
    pub fn reply_anchors(&self) -> (usize, bool) {
        (self.stand.reply, self.stand.reply_first)
    }
    /// The reach of the pointers TRAIN writes: tokens back, places ahead.
    pub fn reach(&self) -> [usize; 2] {
        [self.stand.pointer_back(), self.stand.pointer_ahead()]
    }
    /// Sets how held rows rank and gain slots, before the first pass.
    pub fn with_reads(mut self, reads: Reads) -> Self {
        self.stand = std::sync::Arc::new(Stand {
            reads,
            ..(*self.stand).clone()
        });
        self
    }
    pub fn reads(&self) -> Reads {
        self.stand.reads
    }
    pub fn stand_by(&self) -> StandBy {
        self.stand.by
    }
    pub fn bind(&self) -> &bind::BindTable {
        &self.stand.bind
    }
    /// Counts long turns under their open forms, before the first pass.
    pub fn with_open_forms(mut self, on: bool) -> Self {
        self.open = on;
        self
    }
    pub fn trace_rows(&mut self, on: bool) {
        self.dump = on;
    }
    /// Every row a place could read under `forms`, slot by slot.
    fn rows_at(&self, forms: &[u32], history: &History, at: &Place, empty: bool) -> Vec<String> {
        let (own, shared) = history.tails(at.ahead(), at.stand);
        let words = history.address(at.stand);
        let mut lines = Vec::new();
        for (index, &form) in forms.iter().enumerate() {
            for (label, tail) in [("own", Some(own)), ("shared", shared)] {
                let Some(tail) = tail else { continue };
                let key = HeldKey {
                    form,
                    history: words,
                    tail,
                    empty,
                };
                let Some(row) = self.rows.get(&key) else {
                    continue;
                };
                let slots: Vec<String> = row
                    .ranked(at.stand.reads.precise)
                    .enumerate()
                    .map(|(slot, (entry, count))| {
                        let wrong = (0..MAX_SLOTS)
                            .find(|&s| row.entry[s] == entry && row.count[s] == count)
                            .map_or(0, |s| row.wrong[s]);
                        let names = entry.name(at).map(|named| named.token);
                        format!("{slot}: {entry:?} right {count} wrong {wrong} names {names:?}")
                    })
                    .collect();
                lines.push(format!(
                    "  rows: form {index} {label} [{}]",
                    slots.join("; ")
                ));
            }
        }
        lines
    }
    /// What the first place of a reply to `prompt` is keyed by, for a trace:
    /// the forms the reply is read under and, for each, the rows held under
    /// it, those at this place's reply-so-far address, and the rows at this
    /// place's own and shared tails slot by slot.
    pub fn key_trace(&self, prompt: &[u32]) -> KeyTrace {
        let start = prompt.len();
        let turn = self.turn(prompt, start);
        let kind = if !self.held(prompt, start).is_empty() {
            "form"
        } else if !self.held_classes(prompt, start).is_empty() {
            "class"
        } else if !self.held_open(prompt, start).is_empty() {
            "open"
        } else {
            "none"
        };
        let forms = self.read_under(prompt, start);
        let history = History::default();
        let at = self.place(&self.stand, prompt, start, None);
        let (own_tail, shared_tail) = history.tails(at.ahead(), at.stand);
        let address = history.address(at.stand);
        let mut missed = false;
        let answered = self
            .answer(&forms, &history, &at, false, &mut missed)
            .is_some();
        let met = forms
            .iter()
            .map(|&id| {
                let form = self.seen.iter().find(|(_, &held)| held == id);
                let (word, gap_at, gap_len) = form.map_or((0, 0, 0), |(form, _)| {
                    (form.words[0] as u64, form.gap_at, form.gap_len)
                });
                let under = self.rows.keys().filter(|key| key.form == id);
                let here = under.clone().filter(|key| key.history == address);
                FormMet {
                    id,
                    gap_at,
                    gap: gap_len & 0x1f,
                    flags: gap_len & 0xe0,
                    kept: ((word >> 24) & 0xffff) as u32,
                    frame: (word & 0xff_ffff) as u32,
                    rows_under: under.clone().count(),
                    rows_for_an_empty_read: under.filter(|key| key.empty).count(),
                    rows_at_this_address: here.clone().count(),
                    tails_at_this_address: here.map(|key| key.tail).collect(),
                }
            })
            .collect();
        KeyTrace {
            turn_tokens: turn.len(),
            kind,
            forms: met,
            own_tail,
            shared_tail,
            answered,
            met_an_empty_read: missed,
            rows: self.rows_at(&forms, &history, &at, false),
        }
    }
    /// The first place a reply to `prompt` leaves `reference`, for a trace:
    /// what named the id there, and whether a slot of a row the place reads,
    /// or a read TRAIN could have written, names the reference's id. The
    /// reply is read as [`Asked::reply_traced`] reads it (again from the rows
    /// for an empty read where the first pass met one).
    /// The pointer slots, right at least [`ROW_RIGHT`] times, of every row
    /// `answer` reads at a place, with what each names there. `answering`
    /// is the answering row's form, whether it is an own-tail row and
    /// whether it is a row for an empty read.
    #[allow(clippy::too_many_arguments)]
    /// Every slot of the row that answers a place (`answering`: the form's
    /// index, own tail or shared, kept for an empty read), best first.
    fn row_slots(
        &self,
        forms: &[u32],
        history: &History,
        at: &Place,
        answering: Option<(usize, bool, bool)>,
        wanted: u32,
        named: u32,
    ) -> Vec<RowSlotSeen> {
        let Some((index, is_own, for_empty)) = answering else {
            return Vec::new();
        };
        let (own, shared) = history.tails(at.ahead(), at.stand);
        let tail = if is_own { Some(own) } else { shared };
        let (Some(tail), Some(&form)) = (tail, forms.get(index)) else {
            return Vec::new();
        };
        let key = HeldKey {
            form,
            history: history.address(at.stand),
            tail,
            empty: for_empty,
        };
        let Some(row) = self.rows.get(&key) else {
            return Vec::new();
        };
        row.ranked(at.stand.reads.precise)
            .enumerate()
            .map(|(rank, (entry, right))| RowSlotSeen {
                kind: slot_kind(entry),
                rank,
                right,
                wrong: (0..MAX_SLOTS)
                    .find(|&slot| row.count[slot] > 0 && row.entry[slot] == entry)
                    .map_or(0, |slot| row.wrong[slot]),
                read: right >= ROW_RIGHT,
                names: match entry.name(at).map(|read| read.token) {
                    None => "nothing",
                    Some(token) if token == wanted => "the wanted id",
                    Some(token) if token == named => "the id the reply named",
                    Some(_) => "another id",
                },
                pointer: match entry {
                    Entry::Pointer {
                        back,
                        ahead,
                        wide,
                        before,
                    } => Some([
                        u32::from(back),
                        u32::from(ahead),
                        u32::from(wide),
                        u32::from(before),
                    ]),
                    _ => None,
                },
                token: match entry {
                    Entry::Token(token) => Some(token),
                    _ => None,
                },
            })
            .collect()
    }
    fn pointers_held(
        &self,
        forms: &[u32],
        history: &History,
        at: &Place,
        empty: bool,
        answering: Option<(usize, bool, bool)>,
        wanted: u32,
        named: u32,
    ) -> Vec<PointerSeen> {
        let mut out = Vec::new();
        let (own, shared) = history.tails(at.ahead(), at.stand);
        let words = history.address(at.stand);
        let passes: &[bool] = if empty { &[true, false] } else { &[false] };
        for &for_empty in passes {
            for (is_own, tail) in [(true, Some(own)), (false, shared)] {
                let Some(tail) = tail else { continue };
                for (index, &form) in forms.iter().enumerate() {
                    let key = HeldKey {
                        form,
                        history: words,
                        tail,
                        empty: for_empty,
                    };
                    let Some(row) = self.rows.get(&key) else {
                        continue;
                    };
                    let live = row
                        .ranked(at.stand.reads.precise)
                        .filter(|&(_, count)| count >= ROW_RIGHT);
                    for (rank, (entry, right)) in live.enumerate() {
                        let Entry::Pointer {
                            back, ahead, wide, ..
                        } = entry
                        else {
                            continue;
                        };
                        let wrong = (0..MAX_SLOTS)
                            .find(|&slot| row.count[slot] > 0 && row.entry[slot] == entry)
                            .map_or(0, |slot| row.wrong[slot]);
                        out.push(PointerSeen {
                            own: is_own,
                            form: index,
                            for_an_empty_read: for_empty,
                            answering_row: answering == Some((index, is_own, for_empty)),
                            rank,
                            back,
                            ahead,
                            wide,
                            right,
                            wrong,
                            names: match entry.name(at).map(|read| read.token) {
                                None => "nothing",
                                Some(token) if token == wanted => "the wanted id",
                                Some(token) if token == named => "the id the reply named",
                                Some(_) => "another id",
                            },
                            anchor: anchor_of(at, entry),
                        });
                    }
                }
            }
        }
        out
    }
    pub fn slot_trace(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        reference: &[u32],
        limit: usize,
        control: Option<usize>,
    ) -> SlotTrace {
        let mut out = SlotTrace::default();
        let forms = self.read_under(prompt, prompt.len());
        if forms.is_empty() {
            out.outcome = "no form";
            return out;
        }
        let (_, _, empty) = self.generate(ladder, &forms, prompt, limit, false, None);
        out.empty_pass = empty;
        let start = prompt.len();
        let mut tokens = prompt.to_vec();
        let mut cursor = None;
        let mut history = History::default();
        // Per reply id so far: 1 where it was read from a place, 0 where named.
        let mut copied: Vec<u8> = Vec::new();
        while tokens.len() - start < limit {
            let place = tokens.len() - start;
            let at = self.place(&self.stand, &tokens, start, cursor);
            let held = self.answer(&forms, &history, &at, empty, &mut false);
            let named = match held {
                Some((named, _, _)) => named,
                None => {
                    let seen = window_at(&tokens, tokens.len(), self.context, self.bos);
                    let Some(token) = ladder.next(seen, true) else {
                        break;
                    };
                    Named {
                        token,
                        source: None,
                        by: Entry::Empty,
                    }
                }
            };
            let wanted = reference.get(place).copied();
            if wanted == Some(named.token) {
                if control == Some(place) {
                    out.control_copied = copied.clone();
                    out.reach_at_the_control_place = Some(reach_of(&at, named.token));
                    out.control_by_slot = slot_kind(named.by);
                    out.control_pointers_held = self.pointers_held(
                        &forms,
                        &history,
                        &at,
                        empty,
                        held.map(|(_, at_form, hit)| (at_form, hit.own, hit.empty)),
                        named.token,
                        named.token,
                    );
                    out.control_row_slots = self.row_slots(
                        &forms,
                        &history,
                        &at,
                        held.map(|(_, at_form, hit)| (at_form, hit.own, hit.empty)),
                        named.token,
                        named.token,
                    );
                }
                cursor = named.source;
                copied.push(u8::from(cursor.is_some()));
                let as_token =
                    cursor.is_some() && self.named_here(&forms, &history, &at, empty, named.token);
                history.push(named.token, cursor, as_token);
                tokens.push(named.token);
                if named.token == self.eos {
                    break;
                }
                continue;
            }
            out.copied = copied.clone();
            out.outcome = "departs";
            out.place = Some(place);
            out.wanted = wanted;
            out.named = Some(named.token);
            out.by_slot = slot_kind(named.by);
            out.by_row = match held {
                Some((_, _, hit)) if hit.own => "own",
                Some(_) => "shared",
                None => "ladder",
            };
            let Some(wanted) = wanted else {
                return out;
            };
            out.it_stands_in_the_prompt = prompt.contains(&wanted);
            out.reach = Some(reach_of(&at, wanted));
            // Which part of a held row's address the place misses.
            let (own_tail, shared_tail) = history.tails(at.ahead(), at.stand);
            let spoken = history.address(at.stand);
            let mut elsewhere = RowsElsewhere {
                forms_read: forms.len(),
                tail: match own_tail {
                    AT_START => "at start",
                    AFTER_COPY => "after copy",
                    _ => "a token",
                },
                ..RowsElsewhere::default()
            };
            for key in self.rows.keys().filter(|key| key.history == spoken) {
                elsewhere.same_history += 1;
                if key.tail == own_tail || Some(key.tail) == shared_tail {
                    elsewhere.same_history_and_tail += 1;
                    if forms.contains(&key.form) {
                        elsewhere.same_history_tail_and_form += 1;
                    }
                }
            }
            out.rows_elsewhere = Some(elsewhere);
            let names = |entry: Entry| entry.name(&at).is_some_and(|read| read.token == wanted);
            out.next_names_it = names(Entry::Next);
            out.copy_names_it = names(Entry::Copy);
            let reach = at.stand.pointer_ahead();
            let searched: Vec<Entry> = at
                .stand
                .pointer_backs()
                .into_iter()
                .flat_map(|back| {
                    (0..=reach).flat_map(move |ahead| {
                        [true, false].map(move |wide| (back, ahead as u8, wide))
                    })
                })
                .filter(|&(_, ahead, wide)| !(ahead == 0 && wide))
                .filter_map(|(back, ahead, wide)| Entry::pointer(&at, back, ahead, wide, wanted))
                .filter(|&entry| names(entry))
                .take(POINTERS_ADDED)
                .collect();
            out.anchors_searched = searched
                .iter()
                .filter_map(|&entry| anchor_of(&at, entry))
                .collect();
            out.pointers_searched = searched
                .into_iter()
                .filter_map(|entry| match entry {
                    Entry::Pointer {
                        back, ahead, wide, ..
                    } => Some([u32::from(back), u32::from(ahead), u32::from(wide)]),
                    _ => None,
                })
                .collect();
            out.a_pointer_names_it = !out.pointers_searched.is_empty();
            out.pointers_held = self.pointers_held(
                &forms,
                &history,
                &at,
                empty,
                held.map(|(_, at_form, hit)| (at_form, hit.own, hit.empty)),
                wanted,
                named.token,
            );
            out.answering_row_slots = self.row_slots(
                &forms,
                &history,
                &at,
                held.map(|(_, at_form, hit)| (at_form, hit.own, hit.empty)),
                wanted,
                named.token,
            );
            // The rows `answer` reads at this place, in its order.
            let (own, shared) = history.tails(at.ahead(), at.stand);
            let words = history.address(at.stand);
            let passes: &[bool] = if empty { &[true, false] } else { &[false] };
            for &for_empty in passes {
                for (is_own, tail) in [(true, Some(own)), (false, shared)] {
                    let Some(tail) = tail else { continue };
                    for (index, &form) in forms.iter().enumerate() {
                        let key = HeldKey {
                            form,
                            history: words,
                            tail,
                            empty: for_empty,
                        };
                        let Some(row) = self.rows.get(&key) else {
                            continue;
                        };
                        out.rows_read += 1;
                        let answering = held.is_some_and(|(_, at_form, hit)| {
                            at_form == index && hit.own == is_own && hit.empty == for_empty
                        });
                        let wrong_of = |entry: Entry| {
                            (0..MAX_SLOTS)
                                .find(|&slot| row.count[slot] > 0 && row.entry[slot] == entry)
                                .map_or(0, |slot| row.wrong[slot])
                        };
                        let live = || {
                            row.ranked(at.stand.reads.precise)
                                .filter(|&(_, count)| count >= ROW_RIGHT)
                        };
                        let Some((rank, (entry, right))) =
                            live().enumerate().find(|&(_, (entry, _))| names(entry))
                        else {
                            continue;
                        };
                        let seen = SlotSeen {
                            kind: slot_kind(entry),
                            right,
                            wrong: wrong_of(entry),
                            rank,
                            form: index,
                            own: is_own,
                            for_an_empty_read: for_empty,
                            first_slot_kind: live()
                                .next()
                                .map_or("", |(first, _)| slot_kind(first)),
                            first_slot_names_anything: live()
                                .next()
                                .is_some_and(|(first, _)| first.name(&at).is_some()),
                        };
                        if answering {
                            out.in_the_answering_row = Some(seen);
                        } else if out.in_another_row.is_none() {
                            out.in_another_row = Some(seen);
                        }
                    }
                }
            }
            return out;
        }
        out.outcome = if tokens.len() - start == reference.len() {
            "exact"
        } else {
            "stops short"
        };
        out
    }
    /// The kept forms against a TRAIN stream, for a trace. A reply is
    /// written under the first [`FORMS_HELD`] kept forms of its turn, of each
    /// kind; the replies are those TRAIN makes of the targets `eligible`
    /// ([`trained::replies`]: runs of adjacent targets and told turns' EOS).
    /// By kind and gap: the forms kept, those that hold no row, and of those the forms every
    /// TRAIN turn meets past the first [`FORMS_HELD`], those some turn meets
    /// among them, and those no turn meets. `named` lists the forms of
    /// `ids` one by one.
    pub fn form_census(&self, tokens: &[u32], eligible: &[usize], ids: &[u32]) -> FormCensus {
        let runs = trained::replies(tokens, eligible, self.bos, self.eos);
        let kept = self.seen.len();
        // Rows a saved reader keeps (a slot right [`ROW_RIGHT`] times) and
        // every row written, which differ only in the reader TRAIN leaves
        // in memory.
        let mut rows = vec![0u32; kept];
        let mut written = vec![0u32; kept];
        for (key, row) in &self.rows {
            let at = key.form as usize;
            if let Some(count) = written.get_mut(at) {
                *count += 1;
            }
            if row.count.iter().any(|&count| count >= ROW_RIGHT) {
                if let Some(count) = rows.get_mut(at) {
                    *count += 1;
                }
            }
        }
        let mut among = vec![0u32; kept];
        let mut past = vec![0u32; kept];
        let trunk = self.trunk.as_deref();
        let mut turns_with_a_form_past = 0u64;
        for run in &runs {
            let start = run[0];
            let turn = self.turn(tokens, start);
            let mut lists: Vec<Vec<u32>> = vec![Form::each(turn, trunk)
                .filter_map(|form| self.seen.get(&form).copied())
                .collect()];
            if let Some(coded) = self.coded(turn) {
                lists.push(
                    Form::each(&coded, None)
                        .filter_map(|form| self.seen.get(&form.classed()).copied())
                        .collect(),
                );
            }
            if let Some(long) = self.long_turn(tokens, start) {
                lists.push(
                    Form::each_open(long, trunk)
                        .filter_map(|form| self.seen.get(&form).copied())
                        .collect(),
                );
            }
            let mut any_past = false;
            for list in &lists {
                for (place, &id) in list.iter().enumerate() {
                    let counts = if place < FORMS_HELD {
                        &mut among
                    } else {
                        any_past = true;
                        &mut past
                    };
                    if let Some(count) = counts.get_mut(id as usize) {
                        *count += 1;
                    }
                }
            }
            turns_with_a_form_past += u64::from(any_past);
        }
        let kind_of = |form: &Form| {
            if form.gap_len & CLASS_FORM != 0 {
                "class"
            } else if form.gap_len & OPEN_FORM != 0 {
                "open"
            } else {
                "form"
            }
        };
        let mut groups: std::collections::BTreeMap<(&'static str, u8), FormGroup> =
            std::collections::BTreeMap::new();
        let mut named = Vec::new();
        for (form, &id) in &self.seen {
            let at = id as usize;
            let (held, any, met_among, met_past) = (
                rows.get(at).copied().unwrap_or(0),
                written.get(at).copied().unwrap_or(0),
                among.get(at).copied().unwrap_or(0),
                past.get(at).copied().unwrap_or(0),
            );
            let gap = form.gap_len & 0x1f;
            let group = groups.entry((kind_of(form), gap)).or_insert(FormGroup {
                kind: kind_of(form),
                gap,
                ..FormGroup::default()
            });
            group.kept += 1;
            if held == 0 {
                group.no_row += 1;
                if met_among > 0 {
                    group.no_row_met_among_the_first += 1;
                } else if met_past > 0 {
                    group.no_row_met_only_past_them += 1;
                } else {
                    group.no_row_met_by_no_turn += 1;
                }
            }
            if any > 0 && met_among == 0 {
                group.rows_though_never_among_the_first += 1;
            }
            if held == 0 && any > 0 {
                group.no_row_though_written += 1;
                group.no_row_though_written_turns += u64::from(met_among);
            }
            if held == 0 && any == 0 && met_among > 0 {
                group.no_row_among_the_first_never_written += 1;
            }
            if ids.contains(&id) {
                named.push(FormTurns {
                    id,
                    kind: kind_of(form),
                    gap,
                    gap_at: form.gap_at,
                    rows: held,
                    rows_written: any,
                    turns_among_the_first: met_among,
                    turns_past_them: met_past,
                });
            }
        }
        named.sort_by_key(|form| form.id);
        FormCensus {
            replies: runs.len(),
            forms_kept: kept,
            forms_written_under_at_most: FORMS_HELD,
            turns_with_a_kept_form_past_them: turns_with_a_form_past,
            groups: groups.into_values().collect(),
            named,
        }
    }
    pub fn read_sharper_classes(&mut self, on: bool) {
        self.sharper = on;
    }
    /// A token as the tail of a held row holds it (for a trace).
    pub fn tail_code(&self, token: u32) -> u32 {
        self.stand.one(token, KEY_TAIL)
    }
    /// Every ordinary row held under the form `form` at the reply-so-far
    /// address `history`, by its tail in rising order: each live slot with
    /// its times right and wrong (for a trace).
    pub fn rows_by_tail(&self, form: u32, history: [u128; 2]) -> Vec<TailRow> {
        let mut rows: Vec<TailRow> = self
            .rows
            .iter()
            .filter(|(key, _)| key.form == form && key.history == history && !key.empty)
            .map(|(key, row)| TailRow {
                tail: key.tail,
                slots: (0..MAX_SLOTS)
                    .filter(|&slot| row.entry[slot] != Entry::Empty)
                    .map(|slot| TailSlot {
                        names: format!("{:?}", row.entry[slot]),
                        right: row.count[slot],
                        wrong: row.wrong[slot],
                    })
                    .collect(),
            })
            .collect();
        rows.sort_by_key(|row| row.tail);
        rows
    }
    pub fn codes(&self) -> &[u16] {
        &self.codes
    }
    /// The turn as class codes; `None` with no code table or a token past it.
    fn coded(&self, turn: &[u32]) -> Option<Vec<u32>> {
        if self.codes.is_empty() {
            return None;
        }
        turn.iter()
            .map(|&token| self.codes.get(token as usize).map(|&code| u32::from(code)))
            .collect()
    }
    /// The asked turn before a reply that starts at `start`: the tokens after
    /// the latest EOS, at most [`FORM_TOKENS`] of them.
    fn turn<'a>(&self, tokens: &'a [u32], start: usize) -> &'a [u32] {
        let floor = start - window_at(tokens, start, self.context, self.bos).len();
        let low = floor.max(start.saturating_sub(FORM_TOKENS));
        let first = (low..start)
            .rev()
            .find(|&place| tokens[place] == self.eos)
            .map_or(low, |place| place + 1);
        &tokens[first..start]
    }
    /// The whole asked turn before a reply that starts at `start`, when it is
    /// long enough to keep an opening and leave out more than a gap holds:
    /// the tokens after the latest EOS in the
    /// window (after the BOS where there is none).
    fn long_turn<'a>(&self, tokens: &'a [u32], start: usize) -> Option<&'a [u32]> {
        let floor = start - window_at(tokens, start, self.context, self.bos).len();
        let first = (floor..start)
            .rev()
            .find(|&place| tokens[place] == self.eos)
            .map_or(floor, |place| place + 1);
        let first = first + usize::from(first < start && tokens[first] == self.bos);
        (start - first > OPEN_HEAD_LEAST + FORM_GAP).then(|| &tokens[first..start])
    }
    /// First pass: counts every form of the turn asked before `start`.
    pub fn count(&mut self, tokens: &[u32], start: usize) {
        let turn = self.turn(tokens, start);
        let trunk = self.trunk.clone();
        for form in Form::each(turn, trunk.as_deref()) {
            *self.seen.entry(form).or_default() += 1;
        }
        if let Some(coded) = self.coded(turn) {
            for form in Form::each(&coded, None) {
                *self.seen.entry(form.classed()).or_default() += 1;
            }
        }
        if self.open {
            if let Some(long) = self.long_turn(tokens, start) {
                for form in Form::each_open(long, trunk.as_deref()) {
                    *self.seen.entry(form).or_default() += 1;
                }
            }
        }
    }
    /// Ends the first pass: forms seen fewer than [`FORM_SEEN`] times go, and
    /// each kept form's count becomes its row id.
    pub fn seal(&mut self) {
        self.seen.retain(|_, count| *count >= FORM_SEEN);
        let mut forms: Vec<Form> = self.seen.keys().copied().collect();
        forms.sort_by_key(|form| (form.words, form.gap_at, form.gap_len));
        for (id, form) in forms.into_iter().enumerate() {
            self.seen.insert(form, id as u32);
        }
    }
    /// The kept forms of the turn asked before `start`, most specific first,
    /// at most [`FORMS_HELD`].
    fn held(&self, tokens: &[u32], start: usize) -> Vec<u32> {
        Form::each(self.turn(tokens, start), self.trunk.as_deref())
            .filter_map(|form| self.seen.get(&form).copied())
            .take(FORMS_HELD)
            .collect()
    }
    /// The kept class forms of that turn, most specific first, at most
    /// [`FORMS_HELD`]. Empty with no code table.
    fn held_classes(&self, tokens: &[u32], start: usize) -> Vec<u32> {
        let Some(coded) = self.coded(self.turn(tokens, start)) else {
            return Vec::new();
        };
        Form::each(&coded, None)
            .filter_map(|form| self.seen.get(&form.classed()).copied())
            .take(FORMS_HELD)
            .collect()
    }
    /// The kept open forms of that turn when it is a long one, those that
    /// keep most first, at most [`FORMS_HELD`].
    fn held_open(&self, tokens: &[u32], start: usize) -> Vec<u32> {
        let Some(long) = self.long_turn(tokens, start) else {
            return Vec::new();
        };
        Form::each_open(long, self.trunk.as_deref())
            .filter_map(|form| self.seen.get(&form).copied())
            .take(FORMS_HELD)
            .collect()
    }
    /// The forms a reply to this turn is read under: its kept token forms,
    /// or its kept class forms when it has no token form (or, under the
    /// sharper read, when a class form leaves less of the turn out).
    fn read_under(&self, tokens: &[u32], start: usize) -> Vec<u32> {
        let forms = self.held(tokens, start);
        if forms.is_empty() {
            let classes = self.held_classes(tokens, start);
            if classes.is_empty() {
                return self.held_open(tokens, start);
            }
            return classes;
        }
        if self.sharper {
            if let (_, [Some(token), Some(class)]) = self.sharpest(&tokens[..start]) {
                if class < token {
                    return self.held_classes(tokens, start);
                }
            }
        }
        forms
    }
    /// The asked turn's length and the gap of its most specific kept form,
    /// over tokens and over class codes (`None` where no form is kept).
    pub fn sharpest(&self, prompt: &[u32]) -> (usize, [Option<u8>; 2]) {
        let turn = self.turn(prompt, prompt.len());
        let tokens = Form::each(turn, self.trunk.as_deref())
            .find(|form| self.seen.contains_key(form))
            .map(|form| form.gap_len);
        let classes = self.coded(turn).and_then(|coded| {
            Form::each(&coded, None)
                .find(|form| self.seen.contains_key(&form.classed()))
                .map(|form| form.gap_len)
        });
        (turn.len(), [tokens, classes])
    }
    /// True when a reply to `prompt` is read under class forms alone.
    pub fn reads_classes(&self, prompt: &[u32]) -> bool {
        self.held(prompt, prompt.len()).is_empty()
            && !self.held_classes(prompt, prompt.len()).is_empty()
    }
    /// True when a reply to `prompt` is read under open forms alone.
    pub fn reads_open(&self, prompt: &[u32]) -> bool {
        let end = prompt.len();
        self.held(prompt, end).is_empty()
            && self.held_classes(prompt, end).is_empty()
            && !self.held_open(prompt, end).is_empty()
    }
    /// `stand` is passed apart from `self` so rows can be written while a
    /// place is held.
    fn place<'a>(
        &self,
        stand: &'a Stand,
        tokens: &'a [u32],
        start: usize,
        cursor: Option<usize>,
    ) -> Place<'a> {
        let floor = tokens.len() - window_at(tokens, tokens.len(), self.context, self.bos).len();
        Place {
            tokens,
            floor,
            start,
            cursor,
            stand,
            eos: self.eos,
        }
    }
    /// The held answer at a place, the index of the form it came from and
    /// whether the row was the place's own: each form's own row, most
    /// specific form first, then each form's shared row. A row answers once
    /// a slot of it has been right [`ROW_RIGHT`] times. `empty` reads the
    /// rows written for replies whose first read came up empty, and falls to
    /// the ordinary rows where there is none. `missed` is set when a row
    /// consulted has a pointer or copy read as its best slot and that read
    /// names nothing.
    fn answer(
        &self,
        forms: &[u32],
        history: &History,
        at: &Place,
        empty: bool,
        missed: &mut bool,
    ) -> Option<(Named, usize, Hit)> {
        let (own, shared) = history.tails(at.ahead(), at.stand);
        let words = history.address(at.stand);
        let reads = at.stand.reads;
        let mut first = |history: [u128; 2], tail: u32, is_own: bool, empty: bool| {
            let row_of = |form: u32| {
                self.rows.get(&HeldKey {
                    form,
                    history,
                    tail,
                    empty,
                })
            };
            let mut found: Option<(Named, usize, Standing)> = None;
            for (index, &form) in forms.iter().enumerate() {
                let Some(row) = row_of(form) else { continue };
                *missed |= row.empty_read(at, ROW_RIGHT);
                let Some((named, standing)) = row.best(at, ROW_RIGHT) else {
                    continue;
                };
                if !reads.across {
                    found = Some((named, index, standing));
                    break;
                }
                // The earlier, more specific form keeps a tie.
                if found.is_none_or(|(_, _, held)| standing.beats(held)) {
                    found = Some((named, index, standing));
                }
            }
            let (mut named, index, _) = found?;
            if reads.agree && named.source.is_none() {
                named.source = forms
                    .iter()
                    .filter_map(|&form| row_of(form))
                    .find_map(|row| row.source_of(at, named.token, ROW_RIGHT));
            }
            let hit = Hit {
                own: is_own,
                history,
                tail,
                empty,
            };
            Some((named, index, hit))
        };
        let mut both = |empty: bool| {
            if let Some(found) = first(words, own, true, empty) {
                return Some(found);
            }
            let shared = shared?;
            if at.stand.reads.tail_row {
                if let Some(found) = first(ANY_HISTORY, own, false, empty) {
                    return Some(found);
                }
            }
            first(words, shared, false, empty)
        };
        if empty {
            if let Some(found) = both(true) {
                return Some(found);
            }
        }
        both(false)
    }
    /// Whether `token`, read from a place here, stands in the reply so far
    /// as its own token ([`Reads::named`]): a row the place reads under its
    /// own tail holds a token slot for it that leads the row's reads of it.
    fn named_here(
        &self,
        forms: &[u32],
        history: &History,
        at: &Place,
        empty: bool,
        token: u32,
    ) -> bool {
        if !at.stand.reads.named {
            return false;
        }
        let (own, _) = history.tails(at.ahead(), at.stand);
        let words = history.address(at.stand);
        let passes: &[bool] = if empty { &[true, false] } else { &[false] };
        // Counted over every row the place reads, so a row met once does
        // not speak against the rows that have met many values.
        let mut said = 0u64;
        let mut read = 0u64;
        for &pass in passes {
            for &form in forms {
                let key = HeldKey {
                    form,
                    history: words,
                    tail: own,
                    empty: pass,
                };
                if let Some(row) = self.rows.get(&key) {
                    let (row_said, row_read) = row.said(at, token);
                    said += u64::from(row_said);
                    read += u64::from(row_read);
                }
            }
        }
        said > 0 && said >= read
    }
    /// Second pass: writes the TRAIN reply `tokens[start..end]` under every
    /// held form. False when the turn has no kept form.
    pub fn write(&mut self, tokens: &[u32], start: usize, end: usize) -> bool {
        self.write_under(tokens, start, end, false)
    }
    /// Third pass, after every reply is written: where the reader's own
    /// reply to this TRAIN prompt meets an empty read, the true reply is
    /// written again under the rows for that case. True when it was.
    pub fn write_empty(
        &mut self,
        ladder: &Ladder,
        tokens: &[u32],
        start: usize,
        end: usize,
        limit: usize,
    ) -> bool {
        // The reader sees the prompt's own window, not the corpus before it.
        let floor = start - window_at(tokens, start, self.context, self.bos).len();
        let mut wrote = false;
        for forms in [
            self.held(tokens, start),
            self.held_classes(tokens, start),
            self.held_open(tokens, start),
        ] {
            if forms.is_empty() {
                continue;
            }
            let (_, _, missed) =
                self.generate(ladder, &forms, &tokens[floor..start], limit, false, None);
            if missed {
                self.write_forms(&forms, tokens, start, end, true);
                wrote = true;
            }
        }
        wrote
    }
    /// Writes the reply under the turn's token forms and, apart from them,
    /// under its class forms: a read uses one set or the other, never both.
    fn write_under(&mut self, tokens: &[u32], start: usize, end: usize, empty: bool) -> bool {
        let mut wrote = false;
        for forms in [
            self.held(tokens, start),
            self.held_classes(tokens, start),
            self.held_open(tokens, start),
        ] {
            if !forms.is_empty() {
                self.write_forms(&forms, tokens, start, end, empty);
                wrote = true;
            }
        }
        wrote
    }
    fn write_forms(
        &mut self,
        forms: &[u32],
        tokens: &[u32],
        start: usize,
        end: usize,
        empty: bool,
    ) {
        let stand = std::sync::Arc::clone(&self.stand);
        let mut cursor = None;
        let mut history = History::default();
        for position in start..end {
            let target = tokens[position];
            let at = self.place(&stand, &tokens[..position], start, cursor);
            // What the reader would answer here, before this write. Where it
            // is right its verdict (copied or not) stands, so TRAIN histories
            // are the histories the reader makes.
            let read = self.answer(forms, &history, &at, empty, &mut false);
            let (own, shared) = history.tails(at.ahead(), at.stand);
            let words = history.address(at.stand);
            let mut written = None;
            let mut pointers = None;
            let by_tail = (stand.reads.tail_row && shared.is_some()).then_some((ANY_HISTORY, own));
            let keys = [
                Some((words, own)),
                shared.map(|tail| (words, tail)),
                by_tail,
            ];
            for &form in forms {
                for (history, tail) in keys.into_iter().flatten() {
                    let key = HeldKey {
                        form,
                        history,
                        tail,
                        empty,
                    };
                    let row = self.rows.entry(key).or_default();
                    row.take(&at, target, &mut pointers);
                    written = written.or_else(|| row.source_of(&at, target, 1));
                }
            }
            cursor = match read {
                Some((named, _, _)) if named.token == target => named.source,
                _ => written,
            };
            let as_token = cursor.is_some() && self.named_here(forms, &history, &at, empty, target);
            history.push(target, cursor, as_token);
        }
    }
    /// The greedy reply to `prompt` and whether a form was held. A place no
    /// held row answers falls to `ladder` with its copy read.
    pub fn reply(&self, ladder: &Ladder, prompt: &[u32], limit: usize) -> (Vec<u32>, bool) {
        let (reply, under_form, _) = self.reply_traced(ladder, prompt, limit);
        (reply, under_form)
    }
    /// As [`Asked::reply`], with what named each token: the form's index, its
    /// own or the shared row and the slot (`ladder` where no held row
    /// answered). A reply that met an empty read is answered again from the
    /// rows for that case; its trace opens with `empty read`.
    pub fn reply_traced(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
    ) -> (Vec<u32>, bool, Vec<String>) {
        let forms = self.read_under(prompt, prompt.len());
        if forms.is_empty() {
            let reply = ladder.reply(prompt, true, self.context, self.bos, self.eos, limit);
            return (reply, false, Vec::new());
        }
        let (reply, trace, missed) = self.generate(ladder, &forms, prompt, limit, false, None);
        if !missed {
            return (reply, true, trace);
        }
        let (reply, mut trace, _) = self.generate(ladder, &forms, prompt, limit, true, None);
        trace.insert(0, "empty read".into());
        (reply, true, trace)
    }
    /// The turns TRAIN asked often: the kept forms that leave nothing of
    /// their turn out, each read back as its tokens. Empty beside a trunk
    /// key, whose forms hold codes and not tokens.
    pub fn routes(&self) -> &route::Routes {
        self.routes.get_or_init(|| {
            let turns = self
                .seen
                .keys()
                .filter(|form| form.gap_len == 0 && self.trunk.is_none())
                .map(Form::kept)
                .collect();
            route::Routes::of(turns, self.eos, FORM_TOKENS)
        })
    }
    /// The prompt to read in place of `prompt` when no held row answers its
    /// reply's first place: its asked turn replaced by a turn TRAIN asked
    /// often ([`route`]). `None` where a row answers and where the turn is
    /// itself a kept one.
    ///
    /// The told turn the asked turn asks of is found first, and the kept
    /// turn is the nearest of those that ask of it. A kept turn asks of the
    /// told turn whose run its own read of this prompt gives: each kept
    /// turn is read in the asked turn's place, `limit` tokens at most, and
    /// placed at the told turn whose run the reply holds whole. The asked
    /// turn is then placed by the names of the told turns and, failing
    /// them, by the tokens that part the kept turns
    /// ([`route::Routes::asks`]). `None` where two told turns are asked of
    /// as much as each other, and where no token places the turn while a
    /// kept turn is placed: a turn that asks of no told turn by anything
    /// the reader holds is not read as the one it merely stands nearest.
    /// Where no kept turn is placed, the nearest kept turn is read only
    /// where it stands alone
    /// ([`route::Routes::nearest_alone`]): none as near, and none sharing
    /// more tokens with the turn.
    pub fn routed(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
    ) -> Option<(Vec<u32>, route::Routed)> {
        let (routed, _) = self.routed_or(ladder, prompt, limit);
        routed
    }
    /// As [`Asked::routed`], and whether the turn was given no route
    /// though a kept turn is placed at a told turn of the prompt: a turn
    /// that is no kept turn, whose first place no held row answers.
    pub fn routed_or(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
    ) -> (Option<(Vec<u32>, route::Routed)>, bool) {
        if self.first_answered(prompt) {
            return (None, false);
        }
        let Some((told, turn)) = self.routable(prompt) else {
            return (None, false);
        };
        let placing = self.placing(ladder, told, limit);
        let with = self.told_with_kin(told, &self.binding_reads(ladder, limit), turn);
        let how = self.routed_by(
            turn,
            &placing.names(),
            &with,
            &|kept| placing.at(kept),
            &|| placing.any(),
        );
        let unplaced = how.is_none() && placing.any();
        placing.keep();
        let routed = how.map(|how| {
            let mut tokens = told.to_vec();
            tokens.extend(self.routes().turn(how.turn));
            (tokens, how)
        });
        (routed, unplaced)
    }
    /// Whether a held row answers the first place of the reply to `prompt`,
    /// read as the first pass reads it: no row kept for an empty read.
    pub fn first_answered(&self, prompt: &[u32]) -> bool {
        let start = prompt.len();
        let forms = self.read_under(prompt, start);
        if forms.is_empty() {
            return false;
        }
        let at = self.place(&self.stand, prompt, start, None);
        self.answer(&forms, &History::default(), &at, false, &mut false)
            .is_some()
    }
    /// The told turns and the asked turn of a prompt whose asked turn may
    /// be routed: there are kept turns and it is none of them.
    pub fn routable<'a>(&self, prompt: &'a [u32]) -> Option<(&'a [u32], &'a [u32])> {
        let turn = self.turn(prompt, prompt.len());
        let routes = self.routes();
        if routes.is_empty() || (0..routes.len()).any(|kept| routes.turn(kept) == turn) {
            return None;
        }
        Some((&prompt[..prompt.len() - turn.len()], turn))
    }
    /// The names of the told turns of `told`, each in token order
    /// ([`route::Frames::told_of`]).
    pub fn told_names(&self, told: &[u32]) -> Vec<Vec<u32>> {
        let tells = self.frames().told_of(told);
        tells.into_iter().map(|(names, _)| names).collect()
    }
    /// The kept turn an asked turn is read as, of told turns named `names`
    /// with kept turn `k` placed at `placed(k)`; `any` is whether any kept
    /// turn is placed. `told_with` are the names told with each told turn
    /// ([`Asked::told_with`]). The choice of [`Asked::routed`], whoever made the
    /// reads that place the kept turns.
    pub fn routed_by(
        &self,
        turn: &[u32],
        names: &[Vec<u32>],
        told_with: &route::With,
        placed: &dyn Fn(usize) -> Option<usize>,
        any: &dyn Fn() -> bool,
    ) -> Option<route::Routed> {
        let routes = self.routes();
        match routes.asks(turn, placed, names, told_with) {
            route::Asks::Of(asked) => routes.nearest_of(turn, placed, asked),
            route::Asks::Level => None,
            // Nothing places the turn. Where a kept turn is placed there
            // are told turns to part and nothing to part them by, and the
            // turn is left unread; where none is, the nearest kept turn is
            // read where it stands alone.
            route::Asks::Nothing if any() => None,
            route::Asks::Nothing => routes.nearest_alone(turn),
        }
    }
    /// The told turn of `told` a kept turn is placed at by `reply`, its
    /// reply read after `told`: the one told turn whose run the reply
    /// holds whole; `None` where it holds none or two.
    pub fn placed_at(&self, told: &[u32], reply: &[u32]) -> Option<usize> {
        Self::placed_among(&self.frames().told_of(told), reply)
    }
    fn placed_among(tells: &[(Vec<u32>, Vec<&[u32]>)], reply: &[u32]) -> Option<usize> {
        let mut holds = tells.iter().enumerate().filter(|(_, (_, runs))| {
            runs.iter()
                .any(|run| reply.windows(run.len()).any(|slice| slice == *run))
        });
        match (holds.next(), holds.next()) {
            (Some((at, _)), None) => Some(at),
            _ => None,
        }
    }
    /// The kept turns placed after `told` as they are asked for
    /// ([`Placing::at`]): a kept turn is read the first time its placement
    /// is asked, and one already kept for told turns that read alike
    /// ([`Asked::told_key`]) is not read at all.
    fn placing<'a>(&'a self, ladder: &'a Ladder, told: &'a [u32], limit: usize) -> Placing<'a> {
        let key = self.told_key(told, limit);
        let kept = self.routes().len();
        let cells = self
            .placements
            .kept
            .lock()
            .ok()
            .and_then(|held| held.get(&key).cloned())
            .unwrap_or_else(|| vec![None; kept]);
        Placing {
            asked: self,
            ladder,
            told,
            limit,
            tells: self.frames().told_of(told),
            key,
            cells: std::cell::RefCell::new(cells),
            keeps: std::cell::RefCell::new(vec![false; kept]),
        }
    }
    /// The names of the told turns of `told` that a frame reads
    /// ([`route::Frames::told_of`]), and for every kept turn the told turn
    /// it asks of in this prompt ([`Asked::placed_read`]). The reads are
    /// made once for told turns that read alike ([`Asked::told_key`]) and
    /// kept beside the reader, not saved. A routed read asks for fewer than
    /// all of them ([`Asked::routed`]); this asks for every one.
    pub fn placed(
        &self,
        ladder: &Ladder,
        told: &[u32],
        limit: usize,
    ) -> (Vec<Vec<u32>>, Vec<Option<usize>>) {
        let placing = self.placing(ladder, told, limit);
        let placed = (0..self.routes().len())
            .map(|kept| placing.at(kept))
            .collect();
        let names = placing.names();
        placing.keep();
        (names, placed)
    }
    /// How many told turns that read apart have placements kept beside the
    /// reader.
    pub fn placements_kept(&self) -> usize {
        self.placements.kept.lock().map_or(0, |kept| kept.len())
    }
    /// How many kept turns were read to place them since the reader was
    /// made.
    pub fn placement_reads(&self) -> u64 {
        self.placements
            .reads
            .load(std::sync::atomic::Ordering::Relaxed)
    }
    /// For every kept turn the told turn it asks of in this prompt, read
    /// afresh: the kept turn is read after `told`, `limit` tokens at most,
    /// and placed at the one told turn whose run the reply holds whole;
    /// `None` where it holds none or two.
    pub fn placed_read(&self, ladder: &Ladder, told: &[u32], limit: usize) -> Vec<Option<usize>> {
        let tells = self.frames().told_of(told);
        (0..self.routes().len())
            .map(|kept| {
                let (placed, _) = self.placed_one(ladder, told, &tells, kept, limit);
                placed
            })
            .collect()
    }
    /// Kept turn `kept` placed as in [`Asked::placed_read`], and whether
    /// held rows alone named every token of its read: no place fell to the
    /// ladder.
    fn placed_one(
        &self,
        ladder: &Ladder,
        told: &[u32],
        tells: &[(Vec<u32>, Vec<&[u32]>)],
        kept: usize,
        limit: usize,
    ) -> (Option<usize>, bool) {
        self.placements
            .reads
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut read = told.to_vec();
        read.extend(self.routes().turn(kept));
        let (reply, under_form, trace) = self.reply_traced(ladder, &read, limit);
        let held = under_form && trace.iter().all(|named| named != "ladder");
        (Self::placed_among(tells, &reply), held)
    }
    /// What of `told` a read of a kept turn can tell apart, and `limit`:
    /// every token such a read holds as itself, and every other token as
    /// the count of such tokens before its first place. A reply to a kept
    /// turn is read from the rows of that turn's forms, each addressed by
    /// the form, the reply so far and the token a copy would read next; a
    /// pointer stands on a token of the turn, after the word its slot
    /// names. So the tokens held are those of the kept turns and of the
    /// frames, and of the rows under the kept turns' forms the tokens they
    /// give, the words their pointers name and the tokens ahead they are
    /// keyed by. Any other token is only stood on, copied or compared with
    /// its like: two told prefixes of one key are read alike, token for
    /// token, the copied tokens apart, as long as no place falls to the
    /// ladder, which reads the tokens themselves.
    pub fn told_key(&self, told: &[u32], limit: usize) -> Vec<u32> {
        let held = self.held_tokens();
        let mut unheld: Vec<u32> = Vec::new();
        let mut key: Vec<u32> = told
            .iter()
            .map(|&token| {
                if held.binary_search(&token).is_ok() {
                    return token;
                }
                let at = unheld
                    .iter()
                    .position(|&seen| seen == token)
                    .unwrap_or_else(|| {
                        unheld.push(token);
                        unheld.len() - 1
                    });
                TOLD_UNHELD + at as u32
            })
            .collect();
        key.push(limit as u32);
        key
    }
    /// Reads a kin table in beside the reader: an asked turn nothing else
    /// places is placed by the kin of its grams ([`route::Routes::asks`]).
    pub fn read_kin(&mut self, kin: kin::Kin) {
        self.kin = kin;
    }
    /// Reads a told table in beside the reader: a told turn no frame reads
    /// is read by its counts ([`route::Frames::route_by`]).
    pub fn read_told(&mut self, told: told::Told) {
        self.told = Some(told);
    }
    /// The prompt with its told turns read as frames
    /// ([`route::Frames::route`]), and by the told table where one is read
    /// in ([`Asked::read_told`]); with how many were.
    pub fn route_told(&self, prompt: &[u32]) -> (Vec<u32>, u32) {
        self.frames().route_by(prompt, self.told.as_ref())
    }
    /// The tokens no gram of a kin table counted for this reader may hold
    /// ([`kin::Kin::count`]): those of [`Asked::told_key`].
    pub fn kin_held(&self) -> Vec<u32> {
        self.held_tokens().to_vec()
    }
    /// The tokens no gram of a kin table counted for this reader's told
    /// statements may hold: those of [`Asked::kin_held`] that stand in a
    /// frame or a kept turn. A token the reader holds only as one its rows
    /// give, a word TRAIN told as a value and nowhere else, places no turn
    /// and is left out, so such a table may list it.
    pub fn kin_held_told(&self) -> Vec<u32> {
        let routes = self.routes();
        let mut held = self.scanned().frames.tokens();
        for kept in 0..routes.len() {
            held.extend(routes.turn(kept));
        }
        held.extend([self.eos, self.bos]);
        held.sort_unstable();
        held.dedup();
        held
    }
    /// Every token a read of a kept turn holds as itself
    /// ([`Asked::told_key`]), in token order.
    fn held_tokens(&self) -> &[u32] {
        self.held.get_or_init(|| {
            let routes = self.routes();
            let scanned = self.scanned();
            let mut held = scanned.frames.tokens();
            for kept in 0..routes.len() {
                held.extend(routes.turn(kept));
            }
            held.extend(&scanned.under);
            held.extend([self.eos, self.bos]);
            held.sort_unstable();
            held.dedup();
            held
        })
    }
    /// The frames of the turns TRAIN told: the kept forms with a run left
    /// out whose reply TRAIN gave as nothing (the row at the reply's first
    /// place holds the EOS as a token, right [`ROW_RIGHT`] times), each read
    /// back as the tokens before the run and after it. The EOS need not be
    /// the row's first slot: after an earlier told turn the copy of that
    /// turn's EOS is as often right and stands before it. A reply is
    /// written under the most specific kept forms of its turn alone, so
    /// these are the frames that leave least out. Empty beside a trunk key.
    pub fn frames(&self) -> &route::Frames {
        &self.scanned().frames
    }
    /// The frames ([`Asked::frames`]) and what the rows under the kept
    /// turns' forms hold as itself ([`Asked::told_key`]), read out in one
    /// pass over the rows.
    fn scanned(&self) -> &Scanned {
        self.frames.get_or_init(|| {
            let start = History::default().address(&self.stand);
            let told = |form: u32| {
                let key = HeldKey {
                    form,
                    history: start,
                    tail: AT_START,
                    empty: false,
                };
                self.rows.get(&key).is_some_and(|row| {
                    row.ranked(self.stand.reads.precise)
                        .any(|(entry, count)| entry == Entry::Token(self.eos) && count >= ROW_RIGHT)
                })
            };
            let marks = CLASS_FORM | OPEN_FORM | TRUNK_FORM;
            let frames = self
                .seen
                .iter()
                .filter(|&(form, &id)| {
                    self.trunk.is_none()
                        && form.gap_len > 0
                        && form.gap_len & marks == 0
                        && told(id)
                })
                .map(|(form, _)| {
                    let mut head = form.kept();
                    let tail = head.split_off(usize::from(form.gap_at));
                    (head, tail)
                });
            let frames = route::Frames::of(frames, self.eos);
            // The forms a kept turn is read under.
            let routes = self.routes();
            let mut forms: Vec<u32> = (0..routes.len())
                .flat_map(|kept| {
                    let turn = routes.turn(kept);
                    self.read_under(turn, turn.len())
                })
                .collect();
            forms.sort_unstable();
            forms.dedup();
            // The wording alone: tokens the frames keep that no held row
            // gives as a token. A value is copied into the reply, so a
            // token TRAIN told and never gave was never seen in a value.
            // The same pass takes, of the rows under the kept turns' forms,
            // the tokens they give, the words their pointers name and the
            // tokens ahead they are keyed by.
            let mut given = Marks::default();
            let mut under = Marks::default();
            for (key, row) in &self.rows {
                let kept = forms.binary_search(&key.form).is_ok();
                if kept {
                    under.mark(key.tail);
                }
                for (entry, count) in row.live() {
                    match entry {
                        Entry::Token(token) => {
                            if count >= ROW_RIGHT {
                                given.mark(token);
                            }
                            if kept {
                                under.mark(token);
                            }
                        }
                        Entry::Pointer { before, .. } if kept => under.mark(u32::from(before)),
                        _ => {}
                    }
                }
            }
            let given = given.sorted();
            let under = under.sorted();
            let wording = frames
                .tokens()
                .into_iter()
                .filter(|token| given.binary_search(token).is_err())
                .collect();
            Scanned {
                frames: frames.telling(wording),
                under,
            }
        })
    }
    /// As [`Asked::reply_traced`] with the routes taken first, and the
    /// routes: every told turn is read as its nearest frame
    /// ([`route::Frames::route`]), then the asked turn as [`Asked::routed`]
    /// reads it. A reply to a turn whose told turn is not told
    /// ([`Asked::untold`]) is left unread: it is the EOS alone, and its
    /// trace opens with `unread`. So is a reply to a prompt no kept form
    /// meets (`unread`, `no form`): the ladder alone would name every
    /// token of it, and the batch readers stop there.
    pub fn reply_routed(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
    ) -> (Vec<u32>, Vec<String>, route::Way) {
        let (prompt, told, bound) = self.told_read(ladder, prompt, limit);
        let (routed, unplaced) = self.routed_or(ladder, &prompt, limit);
        let read = routed.as_ref().map_or(&prompt, |(tokens, _)| tokens);
        let (mut reply, formed, mut trace) = self.reply_traced(ladder, read, limit);
        let reads = self.binding_reads(ladder, limit);
        let kept = self.routes().len();
        let unread = !formed
            || self.untold(read, &reply, &|frame, turn| reads[frame * kept + turn])
            || (unplaced && self.unplaced_untold(read, &reply));
        if unread {
            reply = vec![self.eos];
            if !formed {
                trace.insert(0, "no form".into());
            }
            trace.insert(0, "unread".into());
        }
        let way = route::Way {
            told,
            bound,
            asked: routed.map(|(_, how)| how),
            unread,
        };
        (reply, trace, way)
    }
    /// As [`Asked::reply`], with the raw words of every step
    /// ([`STEP_WORDS`] a reply token) and whether the reply was read again
    /// from the rows for an empty read. The words are what a replay
    /// compares: the row's address, the slot read, the carried cursor and
    /// the token.
    pub fn reply_words(
        &self,
        ladder: &Ladder,
        prompt: &[u32],
        limit: usize,
    ) -> (Vec<u32>, Vec<u32>, bool) {
        let forms = self.read_under(prompt, prompt.len());
        let mut words = Vec::new();
        if forms.is_empty() {
            let reply = ladder.reply(prompt, true, self.context, self.bos, self.eos, limit);
            for &token in &reply {
                no_form_words(&mut words, token);
            }
            return (reply, words, false);
        }
        let (reply, _, missed) =
            self.generate(ladder, &forms, prompt, limit, false, Some(&mut words));
        if !missed {
            return (reply, words, false);
        }
        words.clear();
        let (reply, _, _) = self.generate(ladder, &forms, prompt, limit, true, Some(&mut words));
        (reply, words, true)
    }
    /// The read half of a TRAIN pass over `reply` given after `prompt`, with
    /// nothing written: at each place the held answer is read as
    /// [`Asked::write`] reads it before its write, and the given token is
    /// carried on. The words are those of [`Asked::reply_words`]; the count
    /// is of places whose held answer was absent or another token.
    pub fn forced_words(&self, prompt: &[u32], reply: &[u32], empty: bool) -> (Vec<u32>, u64) {
        let start = prompt.len();
        let forms = self.read_under(prompt, start);
        let mut words = Vec::new();
        if forms.is_empty() {
            for &token in reply {
                no_form_words(&mut words, token);
            }
            return (words, 0);
        }
        let mut unread = 0u64;
        let mut tokens = prompt.to_vec();
        let mut cursor = None;
        let mut history = History::default();
        for &target in reply {
            let at = self.place(&self.stand, &tokens, start, cursor);
            let read = self.answer(&forms, &history, &at, empty, &mut false);
            let held = read.filter(|(named, _, _)| named.token == target);
            let named = match held {
                Some((named, _, _)) => named,
                None => {
                    unread += 1;
                    Named {
                        token: target,
                        source: None,
                        by: Entry::Empty,
                    }
                }
            };
            step_words(&mut words, &forms, held, empty, &history, &at, named);
            cursor = named.source;
            let as_token =
                cursor.is_some() && self.named_here(&forms, &history, &at, empty, target);
            history.push(target, cursor, as_token);
            tokens.push(target);
        }
        (words, unread)
    }
    /// Every kept form's own words by its id: three key words as twelve
    /// u32, then the gap's place and length. A saved file numbers forms
    /// anew, so a replay compares these and never the id.
    pub fn forms_by_id(&self) -> HashMap<u32, [u32; 14]> {
        self.seen
            .iter()
            .map(|(form, &id)| {
                let mut words = [0u32; 14];
                for (place, word) in form.words.iter().enumerate() {
                    for part in 0..4 {
                        words[place * 4 + part] = (word >> (96 - 32 * part)) as u32;
                    }
                }
                words[12] = u32::from(form.gap_at);
                words[13] = u32::from(form.gap_len);
                (id, words)
            })
            .collect()
    }
    /// One greedy reply under `forms`, its trace and whether any place met
    /// an empty read.
    fn generate(
        &self,
        ladder: &Ladder,
        forms: &[u32],
        prompt: &[u32],
        limit: usize,
        empty: bool,
        mut words: Option<&mut Vec<u32>>,
    ) -> (Vec<u32>, Vec<String>, bool) {
        let start = prompt.len();
        let mut trace = Vec::new();
        let mut missed = false;
        let mut tokens = prompt.to_vec();
        let mut cursor = None;
        let mut history = History::default();
        while tokens.len() - start < limit {
            let at = self.place(&self.stand, &tokens, start, cursor);
            if self.dump {
                trace.extend(self.rows_at(forms, &history, &at, empty));
            }
            let held = self.answer(forms, &history, &at, empty, &mut missed);
            let named = match held {
                Some((named, index, hit)) => {
                    let row = if hit.own { "own" } else { "shared" };
                    trace.push(format!(
                        "form {index} {row} {:?} ahead {:?}",
                        named.by,
                        at.ahead()
                    ));
                    named
                }
                None => {
                    let seen = window_at(&tokens, tokens.len(), self.context, self.bos);
                    let Some(token) = ladder.next(seen, true) else {
                        break;
                    };
                    trace.push("ladder".into());
                    Named {
                        token,
                        source: None,
                        by: Entry::Empty,
                    }
                }
            };
            if let Some(words) = words.as_deref_mut() {
                step_words(words, forms, held, empty, &history, &at, named);
            }
            cursor = named.source;
            let as_token =
                cursor.is_some() && self.named_here(forms, &history, &at, empty, named.token);
            history.push(named.token, cursor, as_token);
            tokens.push(named.token);
            if named.token == self.eos {
                break;
            }
        }
        (tokens.split_off(start), trace, missed)
    }
}

/// Words a reply step is replayed by: the kind (0 a place's own row, 1 a
/// shared row, 2 the ladder, 3 no form held), the form's index among the
/// held forms and its id, whether the pass read the rows for an empty read
/// and whether the row was one of them, the row's tail and its history
/// address (eight words), the carried cursor, the token ahead of it, the
/// slot (five words), the place the slot read and the token.
pub const STEP_WORDS: usize = 23;
/// Stands for "none" in a step's words.
pub const NO_WORD: u32 = u32::MAX;

fn step_words(
    out: &mut Vec<u32>,
    forms: &[u32],
    held: Option<(Named, usize, Hit)>,
    empty: bool,
    history: &History,
    at: &Place,
    named: Named,
) {
    let place = |place: Option<usize>| place.map_or(NO_WORD, |place| place as u32);
    let (kind, index, form, row_empty, tail, address) = match held {
        Some((_, index, hit)) => (
            u32::from(!hit.own),
            index as u32,
            forms[index],
            u32::from(hit.empty),
            hit.tail,
            hit.history,
        ),
        None => (2, NO_WORD, NO_WORD, 0, NO_WORD, history.address(at.stand)),
    };
    out.extend([kind, index, form, u32::from(empty), row_empty, tail]);
    for word in address {
        for part in 0..4 {
            out.push((word >> (96 - 32 * part)) as u32);
        }
    }
    out.extend([place(at.cursor), at.ahead().unwrap_or(NO_WORD)]);
    out.extend(saved::entry_fields(named.by));
    out.extend([place(named.source), named.token]);
}

fn no_form_words(out: &mut Vec<u32>, token: u32) {
    out.push(3);
    out.extend([NO_WORD; STEP_WORDS - 2]);
    out.push(token);
}

/// The pair of the target at `position`: the two tokens before it, unless the
/// nearer one is BOS or the stream is too short.
pub fn pair_at(tokens: &[u32], position: usize, bos: u32) -> Option<[u32; 2]> {
    if position < 2 || position > tokens.len() {
        return None;
    }
    let near = tokens[position - 1];
    if near == bos {
        return None;
    }
    Some([tokens[position - 2], near])
}

/// One scored DEV target: its pair, its target token and the model's output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scored {
    pub pair: Option<[u32; 2]>,
    pub target: u32,
    pub model: Option<u32>,
    /// The model's ranked outputs, best first; a value past the vocabulary
    /// marks an unused place.
    pub ranked: [u32; 8],
    /// The exact copy read ([`copy_at`]) on the target's window.
    pub copy: Option<u32>,
    /// The token after the position the model's Pick read chose.
    pub picked: Option<u32>,
}

/// The exact copy read (the Pick read at distance zero, `kn_pick`'s
/// `exact_pair_pick`): `window` ends just before the target; the latest earlier
/// place where its last two tokens stood together gives the token that
/// followed them there.
pub fn copy_at(window: &[u32]) -> Option<u32> {
    if window.len() < 3 {
        return None;
    }
    let t = window.len() - 1;
    (1..t)
        .rev()
        .find(|&p| window[p - 1] == window[t - 1] && window[p] == window[t])
        .map(|p| window[p + 1])
}

/// The copy read with the pair compared by one code a token (`codes`; empty:
/// [`copy_at`]): the token after the latest earlier place where the codes of
/// the last two tokens stood. A token past the table is compared as itself.
pub fn copy_coded(window: &[u32], codes: &[u32]) -> Option<u32> {
    if codes.is_empty() {
        return copy_at(window);
    }
    if window.len() < 3 {
        return None;
    }
    let code = |token: u32| codes.get(token as usize).copied().unwrap_or(token);
    let t = window.len() - 1;
    (1..t)
        .rev()
        .find(|&p| code(window[p - 1]) == code(window[t - 1]) && code(window[p]) == code(window[t]))
        .map(|p| window[p + 1])
}

/// The window the copy read sees for the target at `position`: up to
/// `context` tokens before it, starting no earlier than its record's BOS.
pub fn window_at(tokens: &[u32], position: usize, context: usize, bos: u32) -> &[u32] {
    let position = position.min(tokens.len());
    let floor = position.saturating_sub(context);
    let mut start = position;
    while start > floor {
        start -= 1;
        if tokens[start] == bos {
            break;
        }
    }
    &tokens[start..position]
}

/// A pointer readout over scored targets: a context position (the exact copy
/// read, or the model's pick) names a token.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub struct Pointer {
    /// Scored targets where the position names a token.
    pub present: u64,
    /// Of those, the token is the target.
    pub right: u64,
    /// Covered targets whose row holds the named token in a slot.
    pub covered_in_row: u64,
    /// Of those, the named token is the target.
    pub covered_in_row_right: u64,
    /// Covered: the named token when the row holds it, else the row output.
    /// Not covered: the model's output.
    pub slot_top1: u64,
    /// The named token wherever there is one; else the row output where
    /// covered; else the model's output.
    pub first_top1: u64,
}

impl Pointer {
    fn add(&mut self, named: Option<u32>, item: &Scored, live: Option<(Row, u32)>) {
        let model_right = item.model == Some(item.target);
        let named_right = named == Some(item.target);
        self.present += u64::from(named.is_some());
        self.right += u64::from(named_right);
        match live {
            Some((row, output)) => {
                let in_row = named.is_some_and(|token| {
                    (0..MAX_SLOTS).any(|slot| row.count[slot] > 0 && row.pointer[slot] == token)
                });
                self.covered_in_row += u64::from(in_row);
                self.covered_in_row_right += u64::from(in_row && named_right);
                let slot = if in_row { named } else { Some(output) };
                self.slot_top1 += u64::from(slot == Some(item.target));
                self.first_top1 += u64::from(named.unwrap_or(output) == item.target);
            }
            None => {
                self.slot_top1 += u64::from(model_right);
                self.first_top1 += u64::from(if named.is_some() {
                    named_right
                } else {
                    model_right
                });
            }
        }
    }
}

/// A reading of the memory beside the model on scored targets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub struct Reading {
    pub rows: u64,
    pub scored_targets: u64,
    pub model_top1: u64,
    /// Targets whose pair has a row with an output.
    pub covered: u64,
    /// Covered targets whose row output is the target.
    pub covered_row_right: u64,
    /// Covered targets with the target in any slot of the row.
    pub covered_row_holds: u64,
    /// Covered targets the model alone had right.
    pub covered_model_right: u64,
    /// Row output where covered, model output elsewhere.
    pub combined_top1: u64,
    /// Covered targets where the model ranks at least one of the row's slots.
    pub covered_model_ranks_a_slot: u64,
    /// As `combined_top1`, but a covered target takes the row slot the model
    /// ranks first when it ranks any, else the row output.
    pub picked_top1: u64,
    /// Pointer readout from the exact copy read.
    pub copy: Pointer,
    /// Pointer readout from the model's Pick position.
    pub pick: Pointer,
    /// Targets where both name a token and the tokens agree.
    pub pick_agrees_with_copy: u64,
    /// Covered targets where the copy read names a token other than the row
    /// output.
    pub disagreements: u64,
    /// Of those, the row's trust counts gave the answer to the copy read.
    pub disagreements_to_copy: u64,
    /// [`Row::answer`] where covered; else the copy read; else the model.
    pub answered_top1: u64,
}

pub fn read_scored(memory: &Conjunction, scored: &[Scored]) -> Reading {
    let mut reading = Reading {
        rows: memory.len() as u64,
        scored_targets: scored.len() as u64,
        ..Reading::default()
    };
    for item in scored {
        let model_right = item.model == Some(item.target);
        reading.model_top1 += u64::from(model_right);
        let row = item.pair.and_then(|[a, b]| memory.read(a, b));
        let live = row.and_then(|row| row.output().map(|output| (row, output)));
        reading.copy.add(item.copy, item, live);
        reading.pick.add(item.picked, item, live);
        reading.pick_agrees_with_copy += u64::from(item.copy.is_some() && item.copy == item.picked);
        let answer = match live {
            Some((row, output)) => {
                let answer = row.answer(item.copy);
                if item.copy.is_some_and(|copy| copy != output) {
                    reading.disagreements += 1;
                    reading.disagreements_to_copy += u64::from(answer == item.copy);
                }
                answer
            }
            None => item.copy.or(item.model),
        };
        reading.answered_top1 += u64::from(answer == Some(item.target));
        match live {
            Some((row, output)) => {
                let right = output == item.target;
                let holds = (0..MAX_SLOTS)
                    .any(|slot| row.count[slot] > 0 && row.pointer[slot] == item.target);
                reading.covered += 1;
                reading.covered_row_right += u64::from(right);
                reading.covered_row_holds += u64::from(holds);
                reading.covered_model_right += u64::from(model_right);
                reading.combined_top1 += u64::from(right);
                let picked = item.ranked.iter().copied().find(|&token| {
                    (0..MAX_SLOTS).any(|slot| row.count[slot] > 0 && row.pointer[slot] == token)
                });
                reading.covered_model_ranks_a_slot += u64::from(picked.is_some());
                reading.picked_top1 += u64::from(picked.unwrap_or(output) == item.target);
            }
            None => {
                reading.combined_top1 += u64::from(model_right);
                reading.picked_top1 += u64::from(model_right);
            }
        }
    }
    reading
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// TRAIN targets written with the model's output read on the GPU.
    pub model_targets: u64,
    /// Further TRAIN targets written with no model output (the memory's own
    /// output error decides the write).
    pub bulk_targets: u64,
    pub slots: usize,
    pub order: Order,
    /// Last TRAIN targets kept out of every write and read as a second scored
    /// set from the training corpus itself.
    pub holdout: u64,
}

/// `conjunction-probe`: write the memory from TRAIN and read it beside the
/// model on DEV.
#[cfg(feature = "cuda")]
pub fn run(
    config: crate::training::DriverConfig,
    checkpoint: Option<&std::path::Path>,
    out: &std::path::Path,
    options: Options,
) -> Result<serde_json::Value> {
    use crate::training::{DriverCheckpoint, PreparedDriver};
    use serde_json::json;
    use std::time::Instant;

    if out.exists() {
        return Err(invalid(format!("{} already exists", out.display())));
    }
    config.validate()?;
    let vocabulary = config.spec.vocabulary;
    let context = config.spec.context;
    let blocks = config.spec.blocks as usize;
    let batch_rows = config.batch_rows;
    let bos = config.bos.id;
    if context < 2 {
        return Err(invalid("needs a context of at least 2"));
    }
    let mut memory = Conjunction::new(vocabulary, options.slots, options.order)?;
    let driver = PreparedDriver::load(config)?;
    let model = match checkpoint {
        Some(path) => {
            let bytes =
                std::fs::read(path).map_err(|e| invalid(format!("{}: {e}", path.display())))?;
            let stored: DriverCheckpoint =
                serde_json::from_slice(&bytes).map_err(|e| invalid(e.to_string()))?;
            let (model, _) = driver.restore(stored, 0)?;
            model
        }
        None => driver.new_model(0)?,
    };
    let model_output = |corpus: &crate::corpus::PreparedCorpus,
                        first: u64,
                        sink: &mut dyn FnMut(usize, u32, Option<u32>, [u32; 8])|
     -> Result<u64> {
        let batch = corpus.batch(first, context, batch_rows)?;
        let carried = model.carry_windows(&batch.windows)?;
        let evaluation = model.evaluate(&carried, &batch.targets)?;
        for ((row, position), target) in evaluation
            .rows
            .iter()
            .zip(&batch.target_positions)
            .zip(&batch.targets)
        {
            let top = row.top8[0];
            sink(
                *position as usize,
                *target,
                (top < vocabulary).then_some(top),
                row.top8,
            );
        }
        Ok(batch.next_target)
    };
    let window_mismatch = std::cell::Cell::new(0u64);
    // A scored set also takes the exact copy read on each window and, from the
    // forward trace, the token after the model's Pick position (first word of
    // a row's first block record; a Pick read only).
    let score = |corpus: &crate::corpus::PreparedCorpus,
                 first: u64,
                 scored: &mut Vec<Scored>|
     -> Result<u64> {
        let batch = corpus.batch(first, context, batch_rows)?;
        let carried = model.carry_windows(&batch.windows)?;
        let forward = model.forward_traced(&carried, &batch.targets)?;
        let picks = match (forward.read_trace()?, forward.trace_stride()) {
            (Some(words), Some(stride)) if model.read_spec() == crate::ReadSpec::Pick => {
                Some((words, stride * blocks))
            }
            _ => None,
        };
        drop(forward);
        let evaluation = model.evaluate(&carried, &batch.targets)?;
        for (index, row) in evaluation.rows.iter().enumerate() {
            let window: Vec<u32> = batch.windows[index]
                .iter()
                .map(|identity| identity.token)
                .collect();
            let picked = picks.as_ref().and_then(|(words, step)| {
                let pick = *words.get(index * step)? as usize;
                window.get(pick.checked_add(1)?).copied()
            });
            let host = window_at(
                corpus.tokens(),
                batch.target_positions[index] as usize,
                context as usize,
                bos,
            );
            if copy_at(host) != copy_at(&window) {
                window_mismatch.set(window_mismatch.get() + 1);
            }
            let top = row.top8[0];
            scored.push(Scored {
                pair: pair_at(corpus.tokens(), batch.target_positions[index] as usize, bos),
                target: batch.targets[index],
                model: (top < vocabulary).then_some(top),
                ranked: row.top8,
                copy: copy_at(&window),
                picked,
            });
        }
        Ok(batch.next_target)
    };

    let started = Instant::now();
    let dev = driver.dev();
    let mut scored = Vec::with_capacity(dev.eligible_len());
    let mut first = 0u64;
    while first < dev.eligible_len() as u64 {
        first = score(dev, first, &mut scored)?;
    }
    let dev_ms = started.elapsed().as_millis() as u64;

    let train = driver.train();
    let eligible = train.eligible_positions();
    let tokens = train.tokens();
    let write_limit = (eligible.len() as u64).saturating_sub(options.holdout);
    let model_end = options.model_targets.min(write_limit);
    let bulk_end = model_end
        .saturating_add(options.bulk_targets)
        .min(write_limit);
    let mut tail = Vec::new();
    let mut first = write_limit;
    while first < eligible.len() as u64 {
        first = score(train, first, &mut tail)?;
    }
    let empty = read_scored(&memory, &scored);

    let started = Instant::now();
    let mut judged = 0u64;
    let mut model_tally = WriteTally::default();
    let mut train_model_top1 = 0u64;
    let mut first = 0u64;
    while first < model_end {
        let mut pending = Vec::with_capacity(batch_rows as usize);
        let next = model_output(train, first, &mut |position, target, output, _| {
            pending.push((position, target, output));
        })?;
        for (index, (position, target, output)) in pending.into_iter().enumerate() {
            if first + index as u64 >= model_end {
                break;
            }
            train_model_top1 += u64::from(output == Some(target));
            if let Some([a, b]) = pair_at(tokens, position, bos) {
                let copy = copy_at(window_at(tokens, position, context as usize, bos));
                judged += u64::from(memory.judge(a, b, copy, target));
                model_tally.add(memory.write(a, b, output, target));
            }
        }
        first = next;
    }
    let model_ms = started.elapsed().as_millis() as u64;
    let after_model = read_scored(&memory, &scored);
    let tail_after_model = read_scored(&memory, &tail);

    let started = Instant::now();
    let mut bulk_tally = WriteTally::default();
    let mut curve = Vec::new();
    let mut mark = 1u64 << 20;
    for (done, &position) in eligible[model_end as usize..bulk_end as usize]
        .iter()
        .enumerate()
    {
        if let Some([a, b]) = pair_at(tokens, position, bos) {
            let copy = copy_at(window_at(tokens, position, context as usize, bos));
            judged += u64::from(memory.judge(a, b, copy, tokens[position]));
            bulk_tally.add(memory.write(a, b, None, tokens[position]));
        }
        if done as u64 + 1 == mark {
            curve.push(json!({
                "bulk_targets": mark,
                "dev": read_scored(&memory, &scored),
                "tail": read_scored(&memory, &tail),
            }));
            mark <<= 1;
        }
    }
    let bulk_ms = started.elapsed().as_millis() as u64;
    let after_bulk = read_scored(&memory, &scored);
    let tail_after_bulk = read_scored(&memory, &tail);

    let report = json!({
        "schema": SCHEMA,
        "order": options.order,
        "slots": options.slots,
        "pair_rule": "the two tokens before the target; none when the nearer is BOS",
        "lineage_sha256": driver.lineage_sha256()?,
        "checkpoint": checkpoint.map(|path| path.display().to_string()),
        "model_epoch": model.epoch()?,
        "train_eligible_targets": eligible.len(),
        "tail_rule": "the last TRAIN targets, never written",
        "tail_targets": tail.len(),
        "copy_rule": "the latest earlier place in the window where the pair stood; the token after it",
        "trust_writes": judged,
        "scored_copy_differs_between_host_and_batch_window": window_mismatch.get(),
        "dev_ms": dev_ms,
        "dev_empty_memory": empty,
        "model_written": {
            "targets": model_end,
            "train_model_top1": train_model_top1,
            "writes": model_tally,
            "ms": model_ms,
            "dev": after_model,
            "tail": tail_after_model,
        },
        "bulk_written": {
            "targets": bulk_end - model_end,
            "writes": bulk_tally,
            "ms": bulk_ms,
            "dev_curve": curve,
            "dev": after_bulk,
            "tail": tail_after_bulk,
        },
    });
    std::fs::write(
        out,
        serde_json::to_vec_pretty(&report).map_err(|e| invalid(e.to_string()))?,
    )
    .map_err(|e| invalid(format!("{}: {e}", out.display())))?;
    Ok(report)
}

/// Which parts answer when a reply is generated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Readout {
    /// The row output alone.
    Rows,
    /// The copy read alone.
    Copy,
    /// [`Row::answer`]: the copy read against the row, decided by trust.
    Both,
}

/// The next token after `tokens`, or none when nothing answers.
pub fn next_token(
    memory: &Conjunction,
    readout: Readout,
    tokens: &[u32],
    window: usize,
    bos: u32,
) -> Option<u32> {
    let position = tokens.len();
    let copy = match readout {
        Readout::Rows => None,
        Readout::Copy | Readout::Both => copy_at(window_at(tokens, position, window, bos)),
    };
    let row = match readout {
        Readout::Copy => None,
        Readout::Rows | Readout::Both => {
            pair_at(tokens, position, bos).and_then(|[a, b]| memory.read(a, b))
        }
    };
    match row {
        Some(row) => row.answer(copy),
        None => copy,
    }
}

/// The greedy reply to `prompt`: tokens are taken one at a time until EOS,
/// `limit` tokens, or a place where nothing answers.
pub fn reply(
    memory: &Conjunction,
    readout: Readout,
    prompt: &[u32],
    window: usize,
    bos: u32,
    eos: u32,
    limit: usize,
) -> Vec<u32> {
    let mut tokens = prompt.to_vec();
    let start = tokens.len();
    while tokens.len() - start < limit {
        let Some(next) = next_token(memory, readout, &tokens, window, bos) else {
            break;
        };
        tokens.push(next);
        if next == eos {
            break;
        }
    }
    tokens.split_off(start)
}

/// One panel row: a prompt and its reference reply, as token ids.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct PanelRow {
    pub prompt: Vec<u32>,
    pub reference: Vec<u32>,
}

/// Counts of one readout's greedy replies against the references.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub struct ReplyCount {
    pub rows: u64,
    /// The reply is the reference, id for id.
    pub exact: u64,
    /// The reply ends on EOS.
    pub ended: u64,
    /// The reply's first id is the reference's first id.
    pub first_right: u64,
    /// Reference ids, and how many the reply matches from the start.
    pub reference_ids: u64,
    pub prefix_ids: u64,
    /// Reply ids generated.
    pub reply_ids: u64,
}

pub fn count_replies(
    memory: &Conjunction,
    readout: Readout,
    panel: &[PanelRow],
    window: usize,
    bos: u32,
    eos: u32,
    limit: usize,
) -> (ReplyCount, Vec<Vec<u32>>) {
    count_replies_by(panel, eos, &|prompt| {
        reply(memory, readout, prompt, window, bos, eos, limit)
    })
}

/// Counts the replies `answer` gives to a panel.
pub fn count_replies_by(
    panel: &[PanelRow],
    eos: u32,
    answer: &dyn Fn(&[u32]) -> Vec<u32>,
) -> (ReplyCount, Vec<Vec<u32>>) {
    let mut count = ReplyCount::default();
    let mut replies = Vec::with_capacity(panel.len());
    for row in panel {
        let got = answer(&row.prompt);
        let prefix = got
            .iter()
            .zip(&row.reference)
            .take_while(|(a, b)| a == b)
            .count();
        count.rows += 1;
        count.exact += u64::from(got == row.reference);
        count.ended += u64::from(got.last() == Some(&eos));
        count.first_right += u64::from(prefix > 0);
        count.reference_ids += row.reference.len() as u64;
        count.prefix_ids += prefix as u64;
        count.reply_ids += got.len() as u64;
        replies.push(got);
    }
    (count, replies)
}

/// `conjunction-probe replies`: write rows and trust from every TRAIN target
/// with no model, then answer a panel's prompts greedily under each readout.
#[cfg(feature = "cuda")]
pub fn run_replies(
    config: crate::training::DriverConfig,
    panel_path: &std::path::Path,
    out: &std::path::Path,
    slots: usize,
    order: Order,
    window: usize,
    limit: usize,
    eos: u32,
    orders: &[usize],
) -> Result<serde_json::Value> {
    use crate::training::PreparedDriver;
    use serde_json::json;
    use std::time::Instant;

    if out.exists() {
        return Err(invalid(format!("{} already exists", out.display())));
    }
    config.validate()?;
    let vocabulary = config.spec.vocabulary;
    let context = config.spec.context as usize;
    let bos = config.bos.id;
    let bytes =
        std::fs::read(panel_path).map_err(|e| invalid(format!("{}: {e}", panel_path.display())))?;
    let panel: Vec<PanelRow> =
        serde_json::from_slice(&bytes).map_err(|e| invalid(e.to_string()))?;
    if panel
        .iter()
        .flat_map(|row| row.prompt.iter().chain(&row.reference))
        .any(|&id| id >= vocabulary)
    {
        return Err(invalid("a panel id is past the vocabulary"));
    }
    let mut memory = Conjunction::new(vocabulary, slots, order)?;
    let driver = PreparedDriver::load(config)?;
    let train = driver.train();
    let tokens = train.tokens();
    let started = Instant::now();
    let mut tally = WriteTally::default();
    let mut judged = 0u64;
    for &position in train.eligible_positions() {
        if let Some([a, b]) = pair_at(tokens, position, bos) {
            let copy = copy_at(window_at(tokens, position, context, bos));
            judged += u64::from(memory.judge(a, b, copy, tokens[position]));
            tally.add(memory.write(a, b, None, tokens[position]));
        }
    }
    let write_ms = started.elapsed().as_millis() as u64;
    let started = Instant::now();
    let mut readouts = serde_json::Map::new();
    let mut replies = serde_json::Map::new();
    for (name, readout) in [
        ("rows", Readout::Rows),
        ("copy", Readout::Copy),
        ("both", Readout::Both),
    ] {
        let (count, got) = count_replies(&memory, readout, &panel, window, bos, eos, limit);
        readouts.insert(name.into(), json!(count));
        replies.insert(name.into(), json!(got));
    }
    let mut ladder_rows = 0usize;
    let mut ladder_ms = 0u64;
    if !orders.is_empty() {
        let started = Instant::now();
        let mut ladder = Ladder::new(vocabulary, slots, orders)?;
        let mut ladder_judged = 0u64;
        for &position in train.eligible_positions() {
            ladder_judged +=
                ladder.write(window_at(tokens, position, context, bos), tokens[position]);
        }
        ladder_rows = ladder.len();
        ladder_ms = started.elapsed().as_millis() as u64;
        for (name, use_copy) in [("ladder_rows", false), ("ladder_both", true)] {
            let (count, got) = count_replies_by(&panel, eos, &|prompt| {
                ladder.reply(prompt, use_copy, window, bos, eos, limit)
            });
            readouts.insert(name.into(), json!(count));
            replies.insert(name.into(), json!(got));
        }
        readouts.insert("ladder_trust_writes".into(), json!(ladder_judged));

        // The held-question rows: one reply is one run of adjacent targets.
        let started = Instant::now();
        let eligible = train.eligible_positions();
        let mut runs: Vec<[usize; 2]> = Vec::new();
        for &position in eligible {
            match runs.last_mut() {
                Some(run) if run[1] == position => run[1] = position + 1,
                _ => runs.push([position, position + 1]),
            }
        }
        let mut asked = Asked::new(window, bos, eos);
        for run in &runs {
            asked.count(tokens, run[0]);
        }
        asked.seal();
        let mut written = 0u64;
        for run in &runs {
            written += u64::from(asked.write(tokens, run[0], run[1]));
        }
        let mut empty_reads = 0u64;
        for run in &runs {
            empty_reads += u64::from(asked.write_empty(&ladder, tokens, run[0], run[1], limit));
        }
        let held = std::cell::Cell::new(0u64);
        let traces = std::cell::RefCell::new(Vec::new());
        let (count, got) = count_replies_by(&panel, eos, &|prompt| {
            let (reply, under_form, trace) = asked.reply_traced(&ladder, prompt, limit);
            held.set(held.get() + u64::from(under_form));
            traces.borrow_mut().push(trace);
            reply
        });
        replies.insert("asked_trace".into(), json!(traces.into_inner()));
        readouts.insert("asked".into(), json!(count));
        replies.insert("asked".into(), json!(got));
        readouts.insert(
            "asked_memory".into(),
            json!({
                "train_replies": runs.len(),
                "train_replies_under_a_form": written,
                "train_replies_with_an_empty_read": empty_reads,
                "forms": asked.forms(),
                "rows": asked.rows(),
                "panel_replies_under_a_form": held.get(),
                "form_seen": FORM_SEEN,
                "form_gap": FORM_GAP,
                "ms": started.elapsed().as_millis() as u64,
            }),
        );
    }
    let report = json!({
        "schema": "uor-r4.discrete-conjunction-replies/1",
        "panel": panel_path.display().to_string(),
        "panel_sha256": crate::corpus::sha256(&bytes),
        "order": order,
        "slots": slots,
        "write_window": context,
        "reply_window": window,
        "reply_limit": limit,
        "eos": eos,
        "lineage_sha256": driver.lineage_sha256()?,
        "train_targets": train.eligible_len(),
        "memory_rows": memory.len(),
        "writes": tally,
        "trust_writes": judged,
        "write_ms": write_ms,
        "ladder_orders": orders,
        "ladder_rows": ladder_rows,
        "ladder_write_ms": ladder_ms,
        "reply_ms": started.elapsed().as_millis() as u64,
        "model": "none: rows and the copy read only",
        "readouts": readouts,
        "replies": replies,
    });
    std::fs::write(
        out,
        serde_json::to_vec(&report).map_err(|e| invalid(e.to_string()))?,
    )
    .map_err(|e| invalid(format!("{}: {e}", out.display())))?;
    Ok(json!({ "readouts": report["readouts"], "memory_rows": memory.len(), "write_ms": write_ms }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pointer from [`REPLY_ANCHOR`] up anchors on the reply's own ids and
    /// reads ahead of where that id stood before; it reads nothing before
    /// the reply has an id, and the pointers below it are as they were.
    #[test]
    fn a_pointer_anchors_on_the_reply_so_far() {
        let stand = Stand::default();
        // The prompt 5 6 7 9, then the reply 5 6 so far.
        let tokens = [5u32, 6, 7, 9, 5, 6];
        let place = |end: usize| Place {
            tokens: &tokens[..end],
            floor: 0,
            start: 4,
            cursor: None,
            stand: &stand,
            eos: 1,
        };
        let names = |at: &Place, back: u8, ahead: u8| {
            Entry::pointer(at, back, ahead, false, 7)
                .and_then(|entry| entry.name(at))
                .map(|named| named.token)
        };
        // The reply's last id is 6; 6 stood at place 1 and 7 is 1 ahead.
        assert_eq!(names(&place(6), REPLY_ANCHOR, 1), Some(7));
        // The id before it is 5; 5 stood at place 0 and 7 is 2 ahead.
        assert_eq!(names(&place(6), REPLY_ANCHOR + 1, 2), Some(7));
        // Two reply ids only: a third is not the question's last token.
        assert_eq!(anchor_place(&place(6), REPLY_ANCHOR + 2), None);
        // Before the reply's first id there is no reply anchor.
        assert_eq!(anchor_place(&place(4), REPLY_ANCHOR), None);
        assert_eq!(names(&place(4), REPLY_ANCHOR, 1), None);
        // A question anchor is the same place whatever the reply holds.
        assert_eq!(anchor_place(&place(4), 0), Some(3));
        assert_eq!(anchor_place(&place(6), 0), Some(3));
        assert_eq!(anchor_place(&place(6), 4), None);
        // TRAIN tries reply anchors only where asked, first or last.
        let backs = |reply, first| {
            Stand {
                back: 2,
                reply,
                reply_first: first,
                ..Stand::default()
            }
            .pointer_backs()
        };
        assert_eq!(backs(0, false), [0, 1]);
        assert_eq!(backs(2, false), [0, 1, REPLY_ANCHOR, REPLY_ANCHOR + 1]);
        assert_eq!(backs(2, true), [REPLY_ANCHOR, REPLY_ANCHOR + 1, 0, 1]);
    }

    #[test]
    fn a_whole_turn_form_gives_its_tokens_back() {
        let turn: Vec<u32> = (0..25).map(|place| 4095 - 163 * place).collect();
        assert_eq!(Form::of(&turn, 0, 0, None).kept(), turn);
        assert_eq!(Form::of(&turn[..10], 0, 0, None).kept(), turn[..10]);
        assert_eq!(Form::of(&[], 0, 0, None).kept(), [0u32; 0]);
    }

    #[test]
    fn a_turn_no_row_answers_is_read_as_the_nearest_kept_turn() {
        const EOS: u32 = 1;
        let mut tokens = Vec::new();
        let mut spans = Vec::new();
        for _ in 0..FORM_SEEN {
            for (turn, reply) in [(&[10u32, 11, 12, 13][..], 20u32), (&[10, 14, 15][..], 21)] {
                tokens.extend(turn);
                spans.push((tokens.len(), tokens.len() + 2));
                tokens.extend([reply, EOS]);
            }
        }
        let mut asked = Asked::new(64, 0, EOS);
        for &(start, _) in &spans {
            asked.count(&tokens, start);
        }
        asked.seal();
        for &(start, end) in &spans {
            asked.write(&tokens, start, end);
        }
        assert_eq!(asked.routes().len(), 2);
        // A kept turn is read as it stands: a held row answers it.
        let ladder = Ladder::new(64, 2, &[3]).unwrap();
        assert_eq!(asked.routed(&ladder, &[20, EOS, 10, 11, 12, 13], 8), None);
        // One token more, and no form meets the turn: the first kept turn is
        // one token away, the second four.
        // Nothing is told that a frame reads, so the nearest kept turn is
        // read alone.
        let (read, how) = asked
            .routed(&ladder, &[20, EOS, 10, 11, 77, 12, 13], 8)
            .unwrap();
        assert_eq!(read, [20, EOS, 10, 11, 12, 13]);
        assert_eq!((how.turn, how.distance, how.tied, how.next), (0, 1, 1, 6));
    }

    fn held(memory: &Conjunction, a: u32, b: u32) -> Vec<[u32; 2]> {
        let row = memory.read(a, b).unwrap_or_default();
        (0..MAX_SLOTS)
            .filter(|&slot| row.count[slot] > 0)
            .map(|slot| [row.pointer[slot], row.count[slot]])
            .collect()
    }

    #[test]
    fn marked_tokens_are_read_back_once_each_in_order() {
        let met = [70u32, 3, AT_START, 64, 3, 0, AT_START, 4_000, 63];
        let mut marks = Marks::default();
        for token in met {
            marks.mark(token);
        }
        let mut sorted = met.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(marks.sorted(), sorted);
        assert_eq!(Marks::default().sorted(), Vec::<u32>::new());
    }

    #[test]
    fn unordered_address_is_the_prime_product() -> Result<()> {
        let memory = Conjunction::new(4_096, 1, Order::Unordered)?;
        assert_eq!(memory.address(0, 1), Some(6));
        assert_eq!(memory.address(1, 0), Some(6));
        assert_eq!(memory.address(3, 3), None);
        assert_eq!(memory.address(0, 4_096), None);
        assert_eq!(memory.address(4_095, 4_094), Some(38_873 * 38_867));
        Ok(())
    }

    #[test]
    fn ordered_address_gives_the_nearer_token_its_own_primes() -> Result<()> {
        let memory = Conjunction::new(4, 1, Order::Ordered)?;
        // primes 2 3 5 7 for the farther token, 11 13 17 19 for the nearer.
        assert_eq!(memory.address(0, 1), Some(2 * 13));
        assert_eq!(memory.address(1, 0), Some(3 * 11));
        assert_eq!(memory.address(3, 3), Some(7 * 19));
        assert_eq!(memory.address(4, 0), None);
        let wide = Conjunction::new(4_096, 8, Order::Ordered)?;
        let mut seen = std::collections::HashSet::new();
        for a in [0u32, 1, 2, 4_094, 4_095] {
            for b in [0u32, 1, 2, 4_094, 4_095] {
                assert!(seen.insert(wide.address(a, b)));
            }
        }
        assert!(Conjunction::new(8_192, 1, Order::Ordered).is_err());
        Ok(())
    }

    #[test]
    fn a_row_is_stored_only_on_an_output_error() -> Result<()> {
        let mut memory = Conjunction::new(64, 1, Order::Unordered)?;
        assert_eq!(memory.write(1, 2, Some(9), 9), Written::NotNeeded);
        assert!(memory.is_empty());
        assert_eq!(memory.output(1, 2, Some(9)), Some(9));
        assert_eq!(memory.write(1, 2, Some(9), 7), Written::Inserted);
        assert_eq!(memory.output(2, 1, Some(9)), Some(7));
        assert_eq!(memory.write(5, 5, None, 7), Written::NoAddress);
        Ok(())
    }

    /// A token right half the times it spoke loses to a read right every
    /// time, though the token was right more often; two lucky reads do not
    /// outrank a long record; a read goes before a token of the same record.
    #[test]
    fn slots_rank_by_how_often_they_were_right_when_they_spoke() {
        let read = Entry::Next;
        let row = |token: [u32; 2], other: [u32; 2]| {
            let mut row = HeldRow::default();
            row.entry[0] = Entry::Token(7);
            row.entry[1] = read;
            [row.count[0], row.wrong[0]] = token;
            [row.count[1], row.wrong[1]] = other;
            row
        };
        let first =
            |row: &HeldRow, precise: bool| row.ranked(precise).next().map(|(entry, _)| entry);
        let half = row([10, 10], [6, 0]);
        assert_eq!(first(&half, false), Some(Entry::Token(7)));
        assert_eq!(first(&half, true), Some(read));
        let lucky = row([500, 10], [2, 0]);
        assert_eq!(first(&lucky, true), Some(Entry::Token(7)));
        let level = row([9, 1], [9, 1]);
        assert_eq!(first(&level, false), Some(Entry::Token(7)));
        assert_eq!(first(&level, true), Some(read));
    }

    /// A sparse row under the most specific form holds only a token; a
    /// broader form's row holds a read with a long clean record that names
    /// the same token from the context. Read form by form, the token comes
    /// with no place and no copy can follow it.
    #[test]
    fn a_sparse_specific_row_does_not_hide_a_read_under_another_form() {
        let (bos, eos) = (0u32, 1u32);
        let mut asked = Asked::new(192, bos, eos);
        let history = History::default();
        let key = |form: u32| HeldKey {
            form,
            history: history.address(&Stand::default()),
            tail: AT_START,
            empty: false,
        };
        let row = |slots: &[(Entry, u32, u32)]| {
            let mut row = HeldRow::default();
            for (slot, &(entry, right, wrong)) in slots.iter().enumerate() {
                row.entry[slot] = entry;
                row.count[slot] = right;
                row.wrong[slot] = wrong;
            }
            row
        };
        asked.rows.insert(key(10), row(&[(Entry::Token(7), 3, 1)]));
        asked.rows.insert(
            key(11),
            row(&[(Entry::Next, 50, 0), (Entry::Token(7), 5, 6)]),
        );
        asked
            .rows
            .insert(key(12), row(&[(Entry::Token(8), 400, 0)]));
        // The copy last read place 1, so `Next` reads place 2: token 7.
        let tokens = [bos, 5, 7, 9, 2];
        let answer = |reads: Reads, forms: &[u32]| {
            let stand = Stand {
                reads,
                ..Default::default()
            };
            let at = asked.place(&stand, &tokens, tokens.len(), Some(1));
            asked
                .answer(forms, &history, &at, false, &mut false)
                .map(|(named, index, _)| (named.token, named.source, index))
        };
        let off = Reads::default();
        assert_eq!(answer(off, &[10, 11]), Some((7, None, 0)));
        let agree = Reads { agree: true, ..off };
        assert_eq!(answer(agree, &[10, 11]), Some((7, Some(2), 0)));
        let across = Reads {
            across: true,
            ..off
        };
        assert_eq!(answer(across, &[10, 11]), Some((7, Some(2), 1)));
        // Across forms a better record may also change the token; an agreed
        // place never does.
        assert_eq!(answer(across, &[10, 12]), Some((8, None, 1)));
        assert_eq!(answer(agree, &[10, 12]), Some((7, None, 0)));
    }

    #[test]
    fn one_slot_gives_way_only_after_its_count_is_spent() -> Result<()> {
        let mut memory = Conjunction::new(64, 1, Order::Unordered)?;
        assert_eq!(memory.write(1, 2, None, 7), Written::Inserted);
        assert_eq!(memory.write(1, 2, None, 7), Written::Strengthened);
        assert_eq!(memory.write(1, 2, None, 8), Written::Weakened);
        assert_eq!(held(&memory, 1, 2), vec![[7, 1]]);
        assert_eq!(memory.write(1, 2, None, 8), Written::Replaced);
        assert_eq!(held(&memory, 1, 2), vec![[8, 1]]);
        Ok(())
    }

    #[test]
    fn slots_keep_the_commonest_pointer_through_other_targets() -> Result<()> {
        let mut memory = Conjunction::new(64, 2, Order::Ordered)?;
        // 7 is the commonest but never a majority of the stream.
        for target in [7u32, 8, 9, 7, 10, 11, 7, 12, 7, 13] {
            memory.write(1, 2, None, target);
        }
        assert_eq!(memory.output(1, 2, None), Some(7));
        assert_eq!(memory.output(2, 1, Some(3)), Some(3));
        let mut one = Conjunction::new(64, 1, Order::Ordered)?;
        for target in [7u32, 8, 9, 7, 10, 11, 7, 12, 7, 13] {
            one.write(1, 2, None, target);
        }
        assert_eq!(one.output(1, 2, None), Some(13));
        Ok(())
    }

    #[test]
    fn pair_and_reading_follow_the_stream() -> Result<()> {
        let bos = 0u32;
        let tokens = [0u32, 5, 6, 7, 0, 5, 6, 9];
        assert_eq!(pair_at(&tokens, 1, bos), None);
        assert_eq!(pair_at(&tokens, 2, bos), Some([0, 5]));
        assert_eq!(pair_at(&tokens, 3, bos), Some([5, 6]));
        assert_eq!(pair_at(&tokens, 5, bos), None);
        let mut memory = Conjunction::new(64, 2, Order::Unordered)?;
        memory.write(5, 6, None, 7);
        memory.write(5, 6, None, 7);
        memory.write(5, 6, None, 9);
        let scored = [
            Scored {
                pair: Some([5, 6]),
                target: 7,
                model: Some(1),
                ranked: [1, 7, 9, 64, 64, 64, 64, 64],
                copy: Some(9),
                picked: Some(7),
            },
            Scored {
                pair: Some([5, 6]),
                target: 9,
                model: Some(9),
                ranked: [9, 7, 64, 64, 64, 64, 64, 64],
                copy: Some(9),
                picked: None,
            },
            Scored {
                pair: None,
                target: 5,
                model: Some(5),
                ranked: [5, 64, 64, 64, 64, 64, 64, 64],
                copy: Some(5),
                picked: Some(3),
            },
        ];
        let reading = read_scored(&memory, &scored);
        assert_eq!(reading.model_top1, 2);
        assert_eq!(reading.covered, 2);
        assert_eq!(reading.covered_row_right, 1);
        assert_eq!(reading.covered_row_holds, 2);
        assert_eq!(reading.covered_model_right, 1);
        assert_eq!(reading.combined_top1, 2);
        // Row holds 7 (count 2) and 9 (count 1). The model ranks 7 before 9 on
        // the first target and 9 before 7 on the second, so the pick is right
        // on both; the third has no pair and keeps the model's output.
        assert_eq!(reading.covered_model_ranks_a_slot, 2);
        assert_eq!(reading.picked_top1, 3);
        // Copy names 9, 9, 5: wrong where the row also holds it (first
        // target), right on the second, right with no row on the third.
        assert_eq!(
            reading.copy,
            Pointer {
                present: 3,
                right: 2,
                covered_in_row: 2,
                covered_in_row_right: 1,
                slot_top1: 2,
                first_top1: 2,
            }
        );
        // The pick names 7, nothing, 3: the second target falls back to the
        // row output 7 (wrong), the third keeps the model under the slot rule.
        assert_eq!(
            reading.pick,
            Pointer {
                present: 2,
                right: 1,
                covered_in_row: 1,
                covered_in_row_right: 1,
                slot_top1: 2,
                first_top1: 1,
            }
        );
        assert_eq!(reading.pick_agrees_with_copy, 0);
        Ok(())
    }

    #[test]
    fn trust_counts_decide_between_the_copy_read_and_the_row() -> Result<()> {
        let mut memory = Conjunction::new(64, 2, Order::Ordered)?;
        assert!(!memory.judge(1, 2, Some(9), 9));
        memory.write(1, 2, None, 7);
        let row = |memory: &Conjunction| memory.read(1, 2).unwrap_or_default();
        assert_eq!(row(&memory).answer(None), Some(7));
        assert_eq!(row(&memory).answer(Some(7)), Some(7));
        // No evidence yet: the copy read answers.
        assert_eq!(row(&memory).answer(Some(9)), Some(9));
        // Agreement and a target neither side names move nothing.
        assert!(!memory.judge(1, 2, Some(7), 7));
        assert!(!memory.judge(1, 2, Some(9), 3));
        assert!(memory.judge(1, 2, Some(9), 7));
        assert_eq!(row(&memory).trust, [0, 1]);
        assert_eq!(row(&memory).answer(Some(9)), Some(7));
        assert!(memory.judge(1, 2, Some(9), 9));
        assert!(memory.judge(1, 2, Some(9), 9));
        assert_eq!(row(&memory).trust, [2, 1]);
        assert_eq!(row(&memory).answer(Some(9)), Some(9));
        assert_eq!(Row::default().answer(Some(4)), Some(4));
        assert_eq!(Row::default().answer(None), None);
        Ok(())
    }

    #[test]
    fn a_reply_is_generated_until_eos_the_limit_or_no_answer() -> Result<()> {
        let (bos, eos) = (0u32, 1u32);
        let mut memory = Conjunction::new(64, 2, Order::Ordered)?;
        memory.write(5, 6, None, 7);
        memory.write(6, 7, None, eos);
        let run =
            |readout, prompt: &[u32], limit| reply(&memory, readout, prompt, 192, bos, eos, limit);
        assert_eq!(run(Readout::Rows, &[0, 5, 6], 8), vec![7, 1]);
        assert_eq!(run(Readout::Rows, &[0, 5, 6], 1), vec![7]);
        assert_eq!(run(Readout::Rows, &[0, 9, 9], 8), Vec::<u32>::new());
        // The copy read repeats what followed the pair before; with no row for
        // (9, 4) and no earlier place of it, the reply stops.
        assert_eq!(
            run(Readout::Copy, &[0, 5, 6, 9, 4, 5, 6], 8),
            vec![9, 4, 5, 6, 9, 4, 5, 6]
        );
        assert_eq!(
            run(Readout::Copy, &[0, 5, 6, 9, 4, 8, 6], 8),
            Vec::<u32>::new()
        );
        // Both: the copy read names 9, the row 7, and no evidence favours the row.
        assert_eq!(run(Readout::Both, &[0, 5, 6, 9, 3, 5, 6], 1), vec![9]);
        let panel = [
            PanelRow {
                prompt: vec![0, 5, 6],
                reference: vec![7, 1],
            },
            PanelRow {
                prompt: vec![0, 5, 6],
                reference: vec![7, 8, 1],
            },
        ];
        let (count, replies) = count_replies(&memory, Readout::Rows, &panel, 192, bos, eos, 8);
        assert_eq!(replies, vec![vec![7, 1], vec![7, 1]]);
        assert_eq!(
            count,
            ReplyCount {
                rows: 2,
                exact: 1,
                ended: 2,
                first_right: 2,
                reference_ids: 5,
                prefix_ids: 3,
                reply_ids: 4,
            }
        );
        Ok(())
    }

    /// A pair row addressed by codes is one row for every pair of tokens
    /// with those codes, and the copy read compares the pair the same way;
    /// what a row names is still a token id.
    #[test]
    fn pair_codes_address_the_pair_rows_and_the_copy_read() -> Result<()> {
        // Tokens 5 and 9 share a code, and so do 6 and 10.
        let mut codes: Vec<u32> = (0..64).collect();
        codes[9] = 5;
        codes[10] = 6;
        let mut ladder = Ladder::new(64, 2, &[])?.with_pair_codes(codes.clone())?;
        assert_eq!(ladder.pair_codes(), &codes[..]);
        ladder.write(&[9, 10], 7);
        assert_eq!(ladder.len(), 1);
        assert_eq!(ladder.next(&[5, 6], false), Some(7));
        assert_eq!(ladder.next(&[5, 10], false), Some(7));
        assert_eq!(ladder.next(&[6, 5], false), None);
        ladder.write(&[5, 6], 7);
        assert_eq!(ladder.len(), 1);
        // By token ids the two pairs have a row each.
        let mut plain = Ladder::new(64, 2, &[])?;
        plain.write(&[9, 10], 7);
        assert_eq!(plain.next(&[5, 6], false), None);
        plain.write(&[5, 6], 7);
        assert_eq!(plain.len(), 2);
        // The copy read finds where the coded pair stood and names the
        // token that followed there.
        assert_eq!(copy_coded(&[9, 10, 3, 5, 6], &codes), Some(3));
        assert_eq!(copy_at(&[9, 10, 3, 5, 6]), None);
        assert_eq!(copy_coded(&[9, 10, 3, 5, 6], &[]), None);
        assert_eq!(ladder.next(&[9, 10, 3, 5, 6], true), Some(7));
        assert_eq!(ladder.next(&[9, 10, 3, 6, 5], true), None);
        // Codes are set on an empty ladder with no order above the pair, one
        // a token, each below the vocabulary.
        assert!(Ladder::new(64, 2, &[3])?
            .with_pair_codes(codes.clone())
            .is_err());
        assert!(Ladder::new(64, 2, &[])?
            .with_pair_codes(vec![0; 63])
            .is_err());
        assert!(Ladder::new(64, 2, &[])?
            .with_pair_codes(vec![64; 64])
            .is_err());
        assert!(plain.with_pair_codes(codes).is_err());
        Ok(())
    }

    #[test]
    fn a_ladder_reads_the_longest_suffix_and_backs_off_to_the_pair() -> Result<()> {
        assert_ne!(Ladder::address(&[0, 5]), Ladder::address(&[5]));
        assert_ne!(Ladder::address(&[0, 0, 5]), Ladder::address(&[0, 5]));
        assert!(Ladder::new(4_096, 8, &[21]).is_err());
        assert!(Ladder::new(8_192, 8, &[3]).is_err());
        let mut ladder = Ladder::new(64, 2, &[3])?;
        // After "9 5 6" comes 7; after "8 5 6" comes 3. The pair row (5, 6)
        // holds both, 7 first.
        ladder.write(&[0, 9, 5, 6], 7);
        ladder.write(&[0, 9, 5, 6], 7);
        ladder.write(&[0, 8, 5, 6], 3);
        assert_eq!(ladder.next(&[0, 9, 5, 6], false), Some(7));
        assert_eq!(ladder.next(&[0, 8, 5, 6], false), Some(3));
        // An unseen three-token suffix falls to the pair row.
        assert_eq!(ladder.next(&[0, 4, 5, 6], false), Some(7));
        assert_eq!(ladder.next(&[0, 4, 4, 4], false), None);
        // With no trust count the row output stands against the copy read;
        // with no row the copy read answers.
        assert_eq!(ladder.next(&[5, 6, 9, 9, 5, 6], true), Some(7));
        assert_eq!(ladder.next(&[4, 4, 9, 2, 4, 4], true), Some(9));
        // The copy read (2) wins a target the row output (7) misses twice.
        let window = [5u32, 6, 2, 9, 5, 6];
        assert_eq!(ladder.write(&window, 2), 2);
        assert_eq!(ladder.write(&window, 2), 2);
        assert_eq!(ladder.next(&window, true), Some(2));
        assert_eq!(ladder.reply(&[0, 9, 5, 6], false, 192, 0, 1, 4), vec![7]);
        Ok(())
    }

    #[test]
    fn a_pointer_is_bound_to_the_word_before_its_value() -> Result<()> {
        // Stated:  BOS JOB IS v DOT EOS WHAT JOB QM MARK | YOU GREW v DOT EOS
        // Changed: BOS JOB HAS TO v DOT EOS WHAT JOB QM MARK | YOU GREW v DOT EOS
        // The value stands two places after JOB in one wording and three in
        // the other, under the same question form. A turn of zero to three
        // FILL tokens before the question moves the value, so no fixed place
        // before the reply holds it.
        let [bos, eos, is, dot, what, qm, mark] = [0u32, 1, 2, 3, 4, 5, 6];
        let [you, grew, has, to, job, fill] = [8u32, 9, 10, 11, 12, 13];
        let record = |changed: bool, v: u32, filled: usize| {
            let mut tokens = vec![bos, job];
            tokens.extend(if changed { vec![has, to] } else { vec![is] });
            tokens.extend([v, dot, eos]);
            tokens.extend(std::iter::repeat_n(fill, filled));
            tokens.extend([eos, what, job, qm, mark, you, grew, v, dot, eos]);
            tokens
        };
        let mut tokens = Vec::new();
        let mut runs = Vec::new();
        for index in 0..48u32 {
            let at = tokens.len();
            tokens.extend(record(index % 2 == 1, 20 + index, (index as usize / 2) % 4));
            runs.push([tokens.len() - 5, tokens.len()]);
            assert_eq!(tokens[at], bos);
        }
        let ladder = Ladder::new(64, 2, &[3])?;
        let mut asked = Asked::new(192, bos, eos);
        for run in &runs {
            asked.count(&tokens, run[0]);
        }
        asked.seal();
        for run in &runs {
            assert!(asked.write(&tokens, run[0], run[1]));
        }
        for changed in [false, true] {
            let whole = record(changed, 14, 2);
            let prompt = &whole[..whole.len() - 5];
            assert_eq!(
                asked.reply(&ladder, prompt, 8),
                (vec![you, grew, 14, dot, eos], true),
                "changed {changed}"
            );
        }
        Ok(())
    }

    #[test]
    fn a_held_form_answers_a_name_it_never_saw_through_a_pointer() -> Result<()> {
        // Told:   BOS x IS v DOT EOS WHAT x QM MARK | YOU GREW v DOT EOS
        // Untold: BOS EOS WHAT x QM MARK | YOU NO EOS
        // A new x and v each record; the form "WHAT ▢ QM MARK" is in all.
        let [bos, eos, is, dot, what, qm, mark] = [0u32, 1, 2, 3, 4, 5, 6];
        let [no, you, grew] = [7u32, 8, 9];
        let told = |x: u32, v: u32| {
            vec![
                bos, x, is, v, dot, eos, what, x, qm, mark, you, grew, v, dot, eos,
            ]
        };
        let untold = |x: u32| vec![bos, eos, what, x, qm, mark, you, no, eos];
        let mut tokens = Vec::new();
        let mut runs = Vec::new();
        for index in 0..12u32 {
            let at = tokens.len();
            tokens.extend(told(20 + index, 40 + index));
            runs.push([at + 10, at + 15]);
        }
        for index in 0..9u32 {
            let at = tokens.len();
            tokens.extend(untold(32 + index));
            runs.push([at + 6, at + 9]);
        }
        let ladder = Ladder::new(64, 2, &[3])?;
        let mut asked = Asked::new(192, bos, eos);
        for run in &runs {
            asked.count(&tokens, run[0]);
        }
        asked.seal();
        assert!(asked.forms() > 0);
        for run in &runs {
            assert!(asked.write(&tokens, run[0], run[1]));
        }
        let prompt = told(60, 61)[..10].to_vec();
        assert_eq!(
            asked.reply(&ladder, &prompt, 8),
            (vec![you, grew, 61, dot, eos], true)
        );
        // A fact that was never told. The commoner told reply is begun, its
        // pointer names nothing, and no token slot was right twice: the
        // reply stops short.
        let asked_untold = untold(60)[..6].to_vec();
        assert_eq!(
            asked.reply(&ladder, &asked_untold, 8),
            (vec![you, grew], true)
        );
        // Third pass: TRAIN prompts whose reply meets an empty read write
        // their true reply under the rows for that case.
        let mut met = 0;
        for run in &runs {
            met += u32::from(asked.write_empty(&ladder, &tokens, run[0], run[1], 8));
        }
        assert_eq!(met, 9);
        assert_eq!(
            asked.reply(&ladder, &asked_untold, 8),
            (vec![you, no, eos], true)
        );
        assert_eq!(
            asked.reply(&ladder, &prompt, 8),
            (vec![you, grew, 61, dot, eos], true)
        );
        // A turn of no kept form falls to the ladder.
        let other = vec![bos, 7, 7, 7, eos, 8, 8, 8, 8, 8, 8, 8, 8, 8];
        let (_, under_form) = asked.reply(&ladder, &other, 8);
        assert!(!under_form);
        Ok(())
    }

    #[test]
    fn the_window_stops_at_the_record_start_and_the_context() {
        let tokens = [0u32, 5, 6, 7, 0, 5, 6, 9, 8];
        assert_eq!(window_at(&tokens, 3, 192, 0), &[0, 5, 6]);
        assert_eq!(window_at(&tokens, 8, 192, 0), &[0, 5, 6, 9]);
        assert_eq!(window_at(&tokens, 8, 2, 0), &[6, 9]);
        assert_eq!(window_at(&tokens, 0, 192, 0), &[] as &[u32]);
    }

    #[test]
    fn the_copy_read_takes_the_latest_earlier_place_of_the_pair() {
        assert_eq!(copy_at(&[5, 6]), None);
        assert_eq!(copy_at(&[1, 2, 3]), None);
        assert_eq!(copy_at(&[5, 6, 7, 1, 5, 6]), Some(7));
        assert_eq!(copy_at(&[5, 6, 7, 5, 6, 8, 5, 6]), Some(8));
        // The pair's own last place is not an earlier place.
        assert_eq!(copy_at(&[6, 5, 5, 6]), None);
    }

    /// Two told runs open with the same two tokens. A copy slot reads on
    /// from the run the token before was read from where the choice is on
    /// and the pair stands at that place; from the pair's latest place where
    /// it is off, where no place is carried, and where the carried place
    /// does not hold the pair.
    #[test]
    fn a_copy_slot_stays_on_the_place_it_was_reading() {
        let tokens = [9u32, 5, 6, 7, 1, 5, 6, 8, 2, 5, 6];
        let read = |stay: bool, cursor: Option<usize>| {
            let stand = Stand {
                reads: Reads {
                    stay,
                    ..Reads::default()
                },
                ..Stand::default()
            };
            let at = Place {
                tokens: &tokens,
                floor: 0,
                start: 9,
                cursor,
                stand: &stand,
                eos: 1,
            };
            Entry::Copy
                .name(&at)
                .map(|named| (named.token, named.source))
        };
        assert_eq!(read(true, Some(2)), Some((7, Some(3))));
        assert_eq!(read(false, Some(2)), Some((8, Some(7))));
        assert_eq!(read(true, None), Some((8, Some(7))));
        assert_eq!(read(true, Some(3)), Some((8, Some(7))));
        assert_eq!(read(true, Some(6)), Some((8, Some(7))));
    }

    /// A row's copy read names 8 from place 7. Under `carry` the token is
    /// read from the place after the last copied one where that place holds
    /// 8 too, so the run goes on; off, or where that place holds another
    /// token, or where only a token slot names 8, the place is as before.
    #[test]
    fn a_carried_read_goes_on_with_the_run_where_its_next_place_names_the_same_token() {
        let read = |carry: bool, cursor: Option<usize>, first: Entry| {
            read_held(carry, false, cursor, &[(first, 5)])
        };
        assert_eq!(read(false, Some(2), Entry::Copy), Some((8, Some(7))));
        assert_eq!(read(true, Some(2), Entry::Copy), Some((8, Some(3))));
        // The place after the last copied one holds 5.
        assert_eq!(read(true, Some(0), Entry::Copy), Some((8, Some(7))));
        assert_eq!(read(true, None, Entry::Copy), Some((8, Some(7))));
        // A token slot alone reads 8 from no place, with or without carry.
        assert_eq!(read(true, Some(2), Entry::Token(8)), Some((8, None)));
        assert_eq!(read(false, Some(2), Entry::Token(8)), Some((8, None)));
        // Under `carry_held` the place moves only where the row holds a
        // next-token slot, ranked below the copy read or not.
        let copy = (Entry::Copy, 5);
        let next = (Entry::Next, 2);
        assert_eq!(read_held(false, true, Some(2), &[copy]), Some((8, Some(7))));
        assert_eq!(
            read_held(false, true, Some(2), &[copy, next]),
            Some((8, Some(3)))
        );
        assert_eq!(
            read_held(false, true, Some(0), &[copy, next]),
            Some((8, Some(7)))
        );
        assert_eq!(
            read_held(false, false, Some(2), &[copy, next]),
            Some((8, Some(7)))
        );
    }

    /// A row ranks a pointer that names 5 from place 5 above its next-token
    /// slot. Under `next_first` the next-token read answers where it names
    /// another token (8 from place 3 after a copied run ending at place 2);
    /// off, where the row holds no next-token slot, or where the next-token
    /// read names the pointer's own token (5 from place 1), the pointer
    /// answers.
    #[test]
    fn a_next_token_read_goes_before_a_pointer_naming_another_token() {
        let tokens = [9u32, 5, 6, 8, 1, 5, 6, 8, 2, 5, 6];
        let stand = Stand::default();
        let at = Place {
            tokens: &tokens,
            floor: 0,
            start: 9,
            cursor: Some(2),
            stand: &stand,
            eos: 1,
        };
        let pointer = Entry::pointer(&at, 1, 2, false, 5).expect("a pointer reads 5");
        assert_eq!(
            pointer.name(&at).map(|named| (named.token, named.source)),
            Some((5, Some(5)))
        );
        let read = |next_first: bool, cursor: Option<usize>, slots: &[(Entry, u32)]| {
            let reads = Reads {
                next_first,
                ..Reads::default()
            };
            read_with(reads, cursor, slots)
        };
        let both = [(pointer, 5), (Entry::Next, 2)];
        assert_eq!(read(false, Some(2), &both), Some((5, Some(5))));
        assert_eq!(read(true, Some(2), &both), Some((8, Some(3))));
        assert_eq!(read(true, Some(2), &[(pointer, 5)]), Some((5, Some(5))));
        // After place 0 the next-token read names 5 too: the pointer answers.
        assert_eq!(read(true, Some(0), &both).map(|(token, _)| token), Some(5));
        // A copy read ranked first is not given way by the rule.
        assert_eq!(
            read(true, Some(0), &[(Entry::Copy, 5), (Entry::Next, 2)]),
            read(false, Some(0), &[(Entry::Copy, 5), (Entry::Next, 2)])
        );
    }

    /// Under `next_keeps_end` a pointer that names the end of the reply
    /// keeps its answer; one that names any other id still gives way to the
    /// next-token read, as under `next_first` alone.
    #[test]
    fn a_pointer_naming_the_end_keeps_its_answer() {
        let tokens = [9u32, 5, 6, 8, 1, 5, 6, 8, 2, 5, 6];
        let read = |next_keeps_end: bool, eos: u32| {
            let stand = Stand {
                reads: Reads {
                    next_first: true,
                    next_keeps_end,
                    ..Reads::default()
                },
                ..Stand::default()
            };
            let at = Place {
                tokens: &tokens,
                floor: 0,
                start: 9,
                cursor: Some(2),
                stand: &stand,
                eos,
            };
            let pointer = Entry::pointer(&at, 1, 2, false, 5).expect("a pointer reads 5");
            let mut row = HeldRow::default();
            row.entry[0] = pointer;
            row.count[0] = 5;
            row.entry[1] = Entry::Next;
            row.count[1] = 2;
            row.read(&at, 1).map(|named| (named.token, named.source))
        };
        // The pointer names 5. Where 5 ends a reply it keeps its answer.
        assert_eq!(read(true, 5), Some((5, Some(5))));
        // Where the end is another id, the next-token read answers.
        assert_eq!(read(true, 1), Some((8, Some(3))));
        // Without the choice the next-token read answers either way.
        assert_eq!(read(false, 5), Some((8, Some(3))));
    }

    /// Under `next_keeps_token` a pointer keeps its answer where a token slot
    /// the read trusts names the same id; a token slot naming another id, or
    /// one right too few times, leaves the next-token read to answer.
    #[test]
    fn a_pointer_a_token_slot_agrees_with_keeps_its_answer() {
        let tokens = [9u32, 5, 6, 8, 1, 5, 6, 8, 2, 5, 6];
        let read = |next_keeps_token: bool, token: u32, token_right: u32| {
            let stand = Stand {
                reads: Reads {
                    next_first: true,
                    next_keeps_token,
                    ..Reads::default()
                },
                ..Stand::default()
            };
            let at = Place {
                tokens: &tokens,
                floor: 0,
                start: 9,
                cursor: Some(2),
                stand: &stand,
                eos: 1,
            };
            let pointer = Entry::pointer(&at, 1, 2, false, 5).expect("a pointer reads 5");
            let mut row = HeldRow::default();
            row.entry[0] = pointer;
            row.count[0] = 5;
            row.entry[1] = Entry::Next;
            row.count[1] = 2;
            row.entry[2] = Entry::Token(token);
            row.count[2] = token_right;
            row.read(&at, 2).map(|named| named.token)
        };
        // A trusted token slot names 5 too: the pointer keeps 5.
        assert_eq!(read(true, 5, 3), Some(5));
        // A token slot naming another id: the next-token read answers.
        assert_eq!(read(true, 7, 3), Some(8));
        // A token slot right fewer times than the read trusts does not count.
        assert_eq!(read(true, 5, 1), Some(8));
        // Without the choice the next-token read answers.
        assert_eq!(read(false, 5, 3), Some(8));
    }

    /// [`HeldRow::read`] of a row of `slots` (entry, times right) at place
    /// 9 of `[9, 5, 6, 8, 1, 5, 6, 8, 2, 5, 6]` under the carry choices.
    fn read_held(
        carry: bool,
        carry_held: bool,
        cursor: Option<usize>,
        slots: &[(Entry, u32)],
    ) -> Option<(u32, Option<usize>)> {
        let reads = Reads {
            carry,
            carry_held,
            ..Reads::default()
        };
        read_with(reads, cursor, slots)
    }

    /// [`HeldRow::read`] of a row of `slots` (entry, times right) at place
    /// 9 of `[9, 5, 6, 8, 1, 5, 6, 8, 2, 5, 6]` under `reads`.
    fn read_with(
        reads: Reads,
        cursor: Option<usize>,
        slots: &[(Entry, u32)],
    ) -> Option<(u32, Option<usize>)> {
        let tokens = [9u32, 5, 6, 8, 1, 5, 6, 8, 2, 5, 6];
        let stand = Stand {
            reads,
            ..Stand::default()
        };
        let at = Place {
            tokens: &tokens,
            floor: 0,
            start: 9,
            cursor,
            stand: &stand,
            eos: 1,
        };
        let mut row = HeldRow::default();
        for (slot, &(entry, count)) in slots.iter().enumerate() {
            row.entry[slot] = entry;
            row.count[slot] = count;
        }
        row.read(&at, 1).map(|named| (named.token, named.source))
    }

    /// A reply id read from a place stands as a copied run, or as its own
    /// token where it is named: the named reply so far has the address of
    /// the same ids never read from a place, and the place is kept either
    /// way. A row's token slot leads only where it was right at least as
    /// often as the row's read of the same token.
    #[test]
    fn a_named_id_is_addressed_as_its_token() {
        let stand = Stand::default();
        let reply = |sources: [Option<usize>; 3], named: bool| {
            let mut history = History::default();
            for (token, source) in [617u32, 2097, 315].into_iter().zip(sources) {
                history.push(token, source, named && source.is_some());
            }
            history
        };
        let said = reply([None, None, None], false);
        let copied = reply([None, Some(4), Some(5)], false);
        let named = reply([None, Some(4), Some(5)], true);
        assert_ne!(copied.address(&stand), said.address(&stand));
        assert_eq!(named.address(&stand), said.address(&stand));
        assert!(copied.copying());
        assert!(!named.copying());
        assert_eq!(named.last, Some(5));
        assert_eq!(copied.last, Some(5));

        // The prompt holds 7 after the pair (5, 6) the reply stands on.
        let tokens = [9u32, 5, 6, 7, 1, 5, 6];
        let at = Place {
            tokens: &tokens,
            floor: 0,
            start: 5,
            cursor: None,
            stand: &stand,
            eos: 1,
        };
        assert_eq!(Entry::Copy.name(&at).map(|read| read.token), Some(7));
        let row = |own: u32, read: u32| {
            let mut row = HeldRow::default();
            row.entry[0] = Entry::Token(7);
            row.count[0] = own;
            row.entry[1] = Entry::Copy;
            row.count[1] = read;
            row
        };
        assert_eq!(row(3, 3).said(&at, 7), (3, 3));
        assert_eq!(row(3, 0).said(&at, 7), (3, 0));
        assert_eq!(row(2, 3).said(&at, 7), (2, 3));
        assert_eq!(row(0, 3).said(&at, 7), (0, 3));
        // Another token's slot does not speak for this one.
        assert_eq!(row(3, 0).said(&at, 8), (0, 0));

        // A fresh row takes the token and the read together, so a token
        // said every time keeps pace with the read; one first met after
        // the read was already right gains no token slot.
        let mut fresh = HeldRow::default();
        fresh.take(&at, 7, &mut None);
        fresh.take(&at, 7, &mut None);
        assert_eq!(fresh.said(&at, 7), (2, 2));
        let mut late = HeldRow::default();
        late.entry[0] = Entry::Copy;
        late.count[0] = 2;
        late.take(&at, 7, &mut None);
        assert_eq!(late.said(&at, 7), (0, 3));

        // A token that carries a copied run on stays in the run though it
        // is named, so the reply so far after a value of two pieces is the
        // one after a value of one.
        let value = |second: bool| {
            let mut history = reply([None, None, None], false);
            history.push(40, Some(8), false);
            history.push(41, Some(9), second);
            history
        };
        assert_eq!(value(true).address(&stand), value(false).address(&stand));
        assert!(value(true).copying());
    }
}
