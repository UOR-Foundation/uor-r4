//! Routes an asked turn to the nearest turn TRAIN asked often.
//!
//! A question form meets only a turn of its own length (`Form::of` keys the
//! left-out span's place and length), so a question one word longer than any
//! TRAIN asked is read under no row. A route is taken before that: the turn
//! is compared with every turn TRAIN asked at least a set number of times,
//! and the nearest one is read in its place.
//!
//! The distance is the count of tokens the two turns do not share, each
//! token counted as often as it stands. With a prime a token, a turn is the
//! product of its primes and this is the count of prime factors of the two
//! turns outside their greatest common divisor: the distance on the divisor
//! lattice. It is found here by walking the two sorted turns, with no
//! product formed.

use std::collections::HashMap;

/// The turns TRAIN asked often, as asked and with their tokens sorted.
#[derive(Debug, Clone, Default)]
pub struct Routes {
    eos: u32,
    longest: usize,
    turns: Vec<Vec<u32>>,
    sorted: Vec<Vec<u32>>,
}

/// The nearest kept turn to an asked turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Routed {
    /// Index of the kept turn.
    pub turn: usize,
    /// Tokens the two turns do not share.
    pub distance: u32,
    /// Kept turns at that same distance, this one counted.
    pub tied: u32,
    /// Distance of the nearest kept turn past the tied ones, or `u32::MAX`.
    pub next: u32,
}

/// A turn TRAIN asked often with one run of its tokens left out: the tokens
/// kept before the run and after it. "My job is ▢." is one frame whatever
/// fills the run.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Frame {
    head: Vec<u32>,
    tail: Vec<u32>,
}

/// The frames of the kept forms, and each head with its tokens sorted.
#[derive(Debug, Clone, Default)]
pub struct Frames {
    eos: u32,
    frames: Vec<Frame>,
    sorted: Vec<Vec<u32>>,
    /// Tokens of the wording alone ([`Frames::telling`]), in token order.
    wording: Vec<u32>,
}

/// How a told turn met its nearest frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Framed {
    /// Index of the frame.
    pub frame: usize,
    /// Tokens the frame's head and the turn before the cut share.
    pub shared: u32,
    /// Tokens they do not share.
    pub distance: u32,
    /// Where the left-out run begins in the turn.
    pub cut: usize,
}

/// The words told with the told turns of a prompt
/// ([`super::Asked::told_with`]), each list in token order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct With {
    /// For each told turn, in the order of [`Frames::told_of`], the words
    /// of the frames told together with the frame it stands as.
    pub each: Vec<Vec<u32>>,
    /// The words of statements kept turns read that are not told here.
    pub elsewhere: Vec<u32>,
    /// The words the grams of the asked turn are kin to, one a gram
    /// ([`super::kin::Kin::words`]); empty where the reader has no kin
    /// table.
    pub kin: Vec<u32>,
}

/// What an asked turn asks of ([`Routes::asks`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asks {
    /// This told turn.
    Of(usize),
    /// Two told turns as much as each other.
    Level,
    /// No token of it counts for any told turn.
    Nothing,
}

/// The routes one read took: told turns read as their nearest frame, and the
/// asked turn's route.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Way {
    pub told: u32,
    /// Told turns read as a frame told with them ([`super::Asked::bound`]).
    pub bound: u32,
    pub asked: Option<Routed>,
    /// The reply was left unread: the turn read asks of told turns and the
    /// one it asks of is not told ([`super::Asked::untold`]).
    pub unread: bool,
}

/// Tokens two sorted turns share.
fn shared(left: &[u32], right: &[u32]) -> u32 {
    ((left.len() + right.len()) as u32 - apart(left, right)) / 2
}

impl Frames {
    /// Keeps every frame of the told turns that end at `ends` seen at least
    /// `least` times: the turn is the tokens after the latest EOS, at most
    /// `longest` of them, and a frame leaves out one run of at most `gap`
    /// tokens with tokens kept on both sides of it.
    pub fn count(
        tokens: &[u32],
        ends: impl Iterator<Item = usize>,
        eos: u32,
        longest: usize,
        gap: usize,
        least: u32,
    ) -> Self {
        let mut seen: HashMap<(&[u32], &[u32]), u32> = HashMap::new();
        for end in ends {
            let low = end.saturating_sub(longest);
            let first = (low..end)
                .rev()
                .find(|&place| tokens[place] == eos)
                .map_or(low, |place| place + 1);
            let turn = &tokens[first..end];
            for len in 1..=gap.min(turn.len()) {
                for at in 1..turn.len() - len {
                    *seen.entry((&turn[..at], &turn[at + len..])).or_default() += 1;
                }
            }
        }
        let kept = seen
            .into_iter()
            .filter(|&(_, count)| count >= least)
            .map(|((head, tail), _)| (head.to_vec(), tail.to_vec()));
        Self::of(kept, eos)
    }
    /// The table of these frames, each given as its head and its tail, in
    /// token order whatever order they are given in. A frame with no head
    /// or no tail is not kept: the head ends in the word the run follows and
    /// the tail is where the turn ends.
    pub fn of(frames: impl Iterator<Item = (Vec<u32>, Vec<u32>)>, eos: u32) -> Self {
        let mut frames: Vec<Frame> = frames
            .filter(|(head, tail)| !head.is_empty() && !tail.is_empty())
            .map(|(head, tail)| Frame { head, tail })
            .collect();
        frames.sort_unstable();
        frames.dedup();
        let sorted = frames
            .iter()
            .map(|frame| {
                let mut sorted = frame.head.clone();
                sorted.sort_unstable();
                sorted
            })
            .collect();
        Self {
            eos,
            frames,
            sorted,
            wording: Vec::new(),
        }
    }
    pub fn len(&self) -> usize {
        self.frames.len()
    }
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
    /// Every token a frame keeps, in token order.
    pub fn tokens(&self) -> Vec<u32> {
        let mut tokens: Vec<u32> = self
            .frames
            .iter()
            .flat_map(|frame| frame.head.iter().chain(&frame.tail).copied())
            .collect();
        tokens.sort_unstable();
        tokens.dedup();
        tokens
    }
    /// These frames with `wording` as the tokens of the wording alone:
    /// tokens the frames keep that are never part of what a run holds. A
    /// told turn's run is read from after any such tokens that follow the
    /// frame's last word ([`Frames::told`]).
    pub fn telling(mut self, mut wording: Vec<u32>) -> Self {
        wording.sort_unstable();
        wording.dedup();
        self.wording = wording;
        self
    }
    pub fn wording(&self) -> &[u32] {
        &self.wording
    }
    /// Every frame as its head and its tail, in table order.
    pub fn each(&self) -> impl Iterator<Item = (&[u32], &[u32])> {
        self.frames
            .iter()
            .map(|frame| (&frame.head[..], &frame.tail[..]))
    }
    /// A told turn read as its nearest frame: the frame's head, the run the
    /// turn holds after the head's last word, and the frame's tail.
    ///
    /// A frame meets the turn where the turn ends in the frame's tail and
    /// the head's last word stands in it with tokens after it; the cut is
    /// taken after that word and after the tokens of the wording alone that
    /// follow it ([`Frames::telling`]), short of the run's last token. Of
    /// the cuts, the one whose turn before it
    /// shares most tokens with the head is taken, the nearer on a tie.
    /// `None` where no frame meets the turn, where the turn read that way is
    /// the turn itself, and where two frames as near as each other read it
    /// two ways.
    pub fn told(&self, turn: &[u32]) -> Option<(Vec<u32>, Framed)> {
        self.told_by(turn, None)
    }
    /// [`Frames::told`] with the turn cut into words by `marks`: a cut is
    /// not taken inside a word of the turn. The head's last word stands in
    /// the turn where a word of the turn ends with it; a token that is a
    /// piece of a longer word (` in` of ` instructor`) is not that word, and
    /// a run does not begin inside a word. With no marks every token is a
    /// word of its own and every cut is taken as before.
    ///
    /// With marks a head that tells names ([`Frames::names_of`]) meets the
    /// turn only where the turn holds one of them at or before the head's
    /// last word: a word of the wording alone (` to`, ` has`) names nothing,
    /// and a turn met by it alone would be read as telling a name it does
    /// not say. A head of the wording alone is met as before.
    pub fn told_by(
        &self,
        turn: &[u32],
        marks: Option<&super::kin::Marks>,
    ) -> Option<(Vec<u32>, Framed)> {
        self.told_in(turn, marks)
    }
    /// [`Frames::told_by`] with the marks of `table`. The cut is the frame's:
    /// it is not moved past one word and the linking words after it
    /// ([`super::told::Told::past_one_word`], withdrawn), since "I am head
    /// of ▢" would lose "head of" as "I am greeted as ▢" lost "greeted as".
    pub fn told_with(&self, turn: &[u32], table: &super::told::Told) -> Option<(Vec<u32>, Framed)> {
        self.told_in(turn, Some(table.marks()))
    }
    fn told_in(
        &self,
        turn: &[u32],
        marks: Option<&super::kin::Marks>,
    ) -> Option<(Vec<u32>, Framed)> {
        let inside = marks.map_or(Vec::new(), |marks| inside(marks, turn));
        let inside = |cut: usize| inside.get(cut).copied().unwrap_or(false);
        let mut best: Option<(Vec<u32>, Framed)> = None;
        let mut tied = false;
        for (index, frame) in self.frames.iter().enumerate() {
            let Some(body) = turn.len().checked_sub(frame.tail.len()) else {
                continue;
            };
            if turn[body..] != frame.tail[..] {
                continue;
            }
            let last = frame.head[frame.head.len() - 1];
            let names = marks.map(|_| self.names_of(index));
            let mut before: Vec<u32> = Vec::with_capacity(body);
            for place in 0..body.saturating_sub(1) {
                let token = turn[place];
                let at = before.partition_point(|&held| held < token);
                before.insert(at, token);
                if token != last {
                    continue;
                }
                // A head that tells names is met by one of them, not by a
                // word of its wording alone.
                if let Some(names) = &names {
                    let named = |held: &u32| names.binary_search(held).is_ok();
                    if !names.is_empty() && !before.iter().any(named) {
                        continue;
                    }
                }
                // The run begins after the tokens of the wording alone that
                // follow the head's last word; its last token is never
                // taken for one.
                let mut from = place + 1;
                while from + 1 < body && self.wording.binary_search(&turn[from]).is_ok() {
                    from += 1;
                }
                if inside(place + 1) || inside(from) {
                    continue;
                }
                let shared = shared(&before, &self.sorted[index]);
                let how = Framed {
                    frame: index,
                    shared,
                    distance: (before.len() + frame.head.len()) as u32 - 2 * shared,
                    cut: from,
                };
                let read = || {
                    let mut read = frame.head.clone();
                    read.extend(&turn[from..]);
                    read
                };
                let nearer = |held: &Framed| {
                    how.shared > held.shared
                        || (how.shared == held.shared && how.distance < held.distance)
                };
                match &best {
                    Some((_, held)) if !nearer(held) => {
                        let level = how.shared == held.shared && how.distance == held.distance;
                        if level && best.as_ref().is_some_and(|(kept, _)| *kept != read()) {
                            tied = true;
                        }
                    }
                    _ => {
                        best = Some((read(), how));
                        tied = false;
                    }
                }
            }
        }
        best.filter(|(read, _)| !tied && read[..] != *turn)
    }
    /// What a told turn tells: its names and the run it holds. The frame
    /// is the one of the longest head the turn begins with, the turn ending
    /// in its tail with a run between (the longest tail of those). The
    /// names are the head's tokens that are not of the wording alone, in
    /// token order: told and also given in replies, as "job is" and "live
    /// in" are. `None` where no frame reads the turn.
    pub fn tells<'a>(&self, turn: &'a [u32]) -> Option<(Vec<u32>, &'a [u32])> {
        let (index, run) = self.stands(turn)?;
        Some((self.names_of(index), run))
    }
    /// The names of frame `index`: its head's tokens that are not of the
    /// wording alone, in token order.
    pub fn names_of(&self, index: usize) -> Vec<u32> {
        let mut names: Vec<u32> = self.frames[index]
            .head
            .iter()
            .copied()
            .filter(|token| self.wording.binary_search(token).is_err())
            .collect();
        names.sort_unstable();
        names.dedup();
        names
    }
    /// The head and the tail of every frame, as they stand.
    pub fn runs(&self) -> impl Iterator<Item = &[u32]> {
        self.frames
            .iter()
            .flat_map(|frame| [frame.head.as_slice(), frame.tail.as_slice()])
    }
    /// The tokens of the head of frame `index`, sorted.
    pub fn head_sorted(&self, index: usize) -> &[u32] {
        &self.sorted[index]
    }
    /// The frame a told turn stands as, and the run it holds: the frame of
    /// the longest head the turn begins with, the turn ending in its tail
    /// with a run between (the longest tail of those).
    pub fn stands<'a>(&self, turn: &'a [u32]) -> Option<(usize, &'a [u32])> {
        let reads = |frame: &Frame| {
            turn.len() > frame.head.len() + frame.tail.len()
                && turn.starts_with(&frame.head)
                && turn.ends_with(&frame.tail)
        };
        let (index, frame) = self
            .frames
            .iter()
            .enumerate()
            .filter(|(_, frame)| reads(frame))
            .max_by_key(|(_, frame)| (frame.head.len(), frame.tail.len()))?;
        let run = &turn[frame.head.len()..turn.len() - frame.tail.len()];
        Some((index, run))
    }
    /// A run told in frame `frame`: its head, the run and its tail.
    pub fn read_as(&self, frame: usize, run: &[u32]) -> Vec<u32> {
        let frame = &self.frames[frame];
        let mut read = frame.head.clone();
        read.extend(run);
        read.extend(&frame.tail);
        read
    }
    /// Tokens the heads of two frames share.
    pub fn heads_shared(&self, left: usize, right: usize) -> u32 {
        shared(&self.sorted[left], &self.sorted[right])
    }
    /// Whether two frames end in the same tail.
    pub fn tails_alike(&self, left: usize, right: usize) -> bool {
        self.frames[left].tail == self.frames[right].tail
    }
    /// What the turns of `told` (each closed by an EOS) tell, as
    /// [`Frames::tells`] reads them: each set of names once, with the runs
    /// told under it. Two told turns of the same names are one told of
    /// twice, whatever their runs.
    pub fn told_of<'a>(&self, told: &'a [u32]) -> Vec<(Vec<u32>, Vec<&'a [u32]>)> {
        let mut each: Vec<(Vec<u32>, Vec<&[u32]>)> = Vec::new();
        let mut first = 0;
        for (place, &token) in told.iter().enumerate() {
            if token != self.eos {
                continue;
            }
            if let Some((names, run)) = self.tells(&told[first..place]) {
                match each.iter_mut().find(|(held, _)| *held == names) {
                    Some((_, runs)) if runs.contains(&run) => {}
                    Some((_, runs)) => runs.push(run),
                    None => each.push((names, vec![run])),
                }
            }
            first = place + 1;
        }
        each
    }
    /// The prompt with every told turn read as its nearest frame, and how
    /// many were. A told turn is one answered with nothing: it runs from one
    /// EOS (or the prompt's start) to the next. The asked turn, after the
    /// last EOS, is left as it is.
    ///
    /// A set of names is told by the nearest turn alone. Where two told
    /// turns are read as telling names one of which holds the other's, a
    /// turn read as a frame is left as it was written if the other is a
    /// frame as it stands, or shares more tokens with its frame, or as many
    /// at a shorter distance; two as near as each other are both left. A
    /// turn that only holds a frame's last word in what it tells is so not
    /// read over the turn that tells those names.
    pub fn route(&self, prompt: &[u32]) -> (Vec<u32>, u32) {
        self.route_by(prompt, None)
    }
    /// A told turn no frame reads, read by the counts of `table`
    /// ([`super::told::Told::place`]): the head listed first for the word
    /// the turn tells that begins as the turn begins and is a frame's with
    /// a tail the turn ends in, then the turn from where its value begins.
    /// The body the table reads is the turn short of the longest tail it
    /// ends in. Such a read shares nothing with its frame and stands at the
    /// greatest distance: a turn a frame reads tells its names before it,
    /// and of two such reads of the same names the nearer keeps them
    /// ([`Frames::route_by`]).
    ///
    /// With `barred` names the turn is read by its nearest pair whose word
    /// has such a head and whose read tells names that neither hold nor are
    /// held in a barred set: how a turn is read again when a nearer turn
    /// keeps the names its nearest pair tells.
    fn placed(
        &self,
        turn: &[u32],
        table: &super::told::Told,
        barred: &[Vec<u32>],
    ) -> Option<(Vec<u32>, Framed, super::told::Nearness)> {
        let tail = self
            .frames
            .iter()
            .filter(|frame| turn.len() > frame.tail.len() && turn.ends_with(&frame.tail))
            .map(|frame| frame.tail.len())
            .max()?;
        let frame_of = |word: &super::told::Word| {
            word.heads
                .iter()
                .filter(|head| head.first() == turn.first())
                .find_map(|head| {
                    self.frames
                        .iter()
                        .position(|frame| frame.head == *head && turn.ends_with(&frame.tail))
                })
        };
        let read_of = |frame: usize, cut: usize| {
            let mut read = self.frames[frame].head.clone();
            read.extend(&turn[cut..]);
            read
        };
        let body = &turn[..turn.len() - tail];
        let placed = if barred.is_empty() {
            table.place(body)?
        } else {
            table.place_by(body, &|cut, word| {
                frame_of(word).is_some_and(|frame| {
                    let names = self
                        .tells(&read_of(frame, cut))
                        .map_or(Vec::new(), |(names, _)| names);
                    !names.is_empty()
                        && !barred
                            .iter()
                            .any(|held| within(&names, held) || within(held, &names))
                })
            })?
        };
        let frame = frame_of(placed.word)?;
        let how = Framed {
            frame,
            shared: 0,
            distance: u32::MAX,
            cut: placed.cut,
        };
        Some((read_of(frame, placed.cut), how, placed.nearness()))
    }
    /// [`Frames::route`] with a told turn no frame reads, and that is no
    /// frame as it stands, read by the counts of `table` where one is given
    /// ([`super::told`]).
    ///
    /// Of two turns the table reads as telling names one of which holds the
    /// other's, the one whose pair stands nearer keeps them, and the other
    /// is read again by its nearest pair that tells other names; with no
    /// such pair it is left as written. The nearest turn is settled first.
    /// Two as near as each other are both left.
    ///
    /// With a table a frame reads a turn by the table's marks
    /// ([`Frames::told_by`]): a turn a frame would cut inside a word is no
    /// turn that frame reads, and the table reads it ([`Frames::told_with`]).
    ///
    /// A frame whose head is of the wording alone tells no name and is met
    /// by its last word alone ("For work I ▢" by any ` I`). With a table
    /// such a frame does not take a turn the table reads: the table's read
    /// stands, and the frame's where the table reads nothing. A frame that
    /// tells names reads its turn before the table, as before.
    pub fn route_by(&self, prompt: &[u32], table: Option<&super::told::Told>) -> (Vec<u32>, u32) {
        // Each told turn: where it stands, how a frame reads it, and the
        // names it then tells.
        type ToldTurn = (usize, usize, Option<(Vec<u32>, Framed)>, Vec<u32>);
        let mut turns: Vec<ToldTurn> = Vec::new();
        // How near the pair stands that names a turn the table reads.
        let mut nears: Vec<Option<super::told::Nearness>> = Vec::new();
        let mut first = 0;
        for (place, &token) in prompt.iter().enumerate() {
            if token != self.eos {
                continue;
            }
            let turn = &prompt[first..place];
            let mut near = None;
            let framed = match table {
                Some(table) => self.told_with(turn, table),
                None => self.told(turn),
            };
            // A frame that tells no name is met by a word of the wording
            // alone: the table reads such a turn first, and the frame reads
            // it where the table does not.
            let named = framed
                .as_ref()
                .is_some_and(|(_, how)| !self.names_of(how.frame).is_empty());
            let read = if named {
                framed
            } else {
                let by_table = table
                    .filter(|_| self.tells(turn).is_none())
                    .and_then(|table| self.placed(turn, table, &[]));
                match by_table {
                    Some((read, how, by)) => {
                        near = Some(by);
                        Some((read, how))
                    }
                    None => framed,
                }
            };
            let names = match &read {
                Some((read, _)) => self.tells(read),
                None => self.tells(turn),
            }
            .map_or(Vec::new(), |(names, _)| names);
            turns.push((first, place, read, names));
            nears.push(near);
            first = place + 1;
        }
        if let Some(table) = table {
            use std::cmp::Ordering;
            let mut order: Vec<usize> = (0..turns.len())
                .filter(|&index| nears[index].is_some())
                .collect();
            order.sort_by(|&left, &right| match (&nears[left], &nears[right]) {
                (Some(left), Some(right)) => right.than(left),
                _ => Ordering::Equal,
            });
            let mut settled: Vec<usize> = Vec::new();
            for index in order {
                let Some(near) = nears[index] else { continue };
                let meets = |other: &usize| {
                    let (_, _, _, names) = &turns[index];
                    let (_, _, _, held) = &turns[*other];
                    within(names, held) || within(held, names)
                };
                let met: Vec<usize> = settled.iter().copied().filter(meets).collect();
                let as_near = met
                    .iter()
                    .any(|&other| nears[other].is_some_and(|held| held.than(&near).is_eq()));
                if !met.is_empty() && !as_near {
                    let barred: Vec<Vec<u32>> = settled
                        .iter()
                        .map(|&other| {
                            let (_, _, _, names) = &turns[other];
                            names.clone()
                        })
                        .collect();
                    let (from, to, _, _) = turns[index];
                    match self.placed(&prompt[from..to], table, &barred) {
                        Some((read, how, by)) => {
                            let names = self.tells(&read).map_or(Vec::new(), |(names, _)| names);
                            turns[index] = (from, to, Some((read, how)), names);
                            nears[index] = Some(by);
                        }
                        None => {
                            turns[index] = (from, to, None, Vec::new());
                            nears[index] = None;
                            continue;
                        }
                    }
                }
                settled.push(index);
            }
        }
        let left_out: Vec<bool> = (0..turns.len())
            .map(|index| {
                let (_, _, Some((read, how)), names) = &turns[index] else {
                    return false;
                };
                turns.iter().enumerate().any(|(other, held)| {
                    let (_, _, other_read, other_names) = held;
                    if other == index || !(within(names, other_names) || within(other_names, names))
                    {
                        return false;
                    }
                    match other_read {
                        None => true,
                        Some((other_read, other_how)) => {
                            other_how.shared > how.shared
                                || (other_how.shared == how.shared
                                    && (other_how.distance < how.distance
                                        || (other_how.distance == how.distance
                                            && other_read != read)))
                        }
                    }
                })
            })
            .collect();
        let mut tokens = Vec::with_capacity(prompt.len());
        let mut told = 0;
        for ((from, to, read, _), left) in turns.iter().zip(left_out) {
            match read {
                Some((read, _)) if !left => {
                    tokens.extend(read);
                    told += 1;
                }
                _ => tokens.extend(&prompt[*from..*to]),
            }
            tokens.push(self.eos);
        }
        tokens.extend(&prompt[first..]);
        (tokens, told)
    }
}

/// For each place of `turn`, and the place past its end, whether a cut
/// before it falls inside a word, as `marks` cut the turn into words.
fn inside(marks: &super::kin::Marks, turn: &[u32]) -> Vec<bool> {
    let lengths = marks.lengths(turn.len(), |place| turn[place]);
    let mut inside = vec![false; turn.len() + 1];
    for (place, &length) in lengths.iter().enumerate() {
        let cuts = inside.iter_mut().take(place + usize::from(length));
        for cut in cuts.skip(place + 1) {
            *cut = true;
        }
    }
    inside
}

/// Whether every name of `left`, which holds one, is a name of `right`.
fn within(left: &[u32], right: &[u32]) -> bool {
    !left.is_empty() && left.iter().all(|name| right.binary_search(name).is_ok())
}

/// Tokens two sorted turns do not share.
fn apart(left: &[u32], right: &[u32]) -> u32 {
    let (mut i, mut j, mut shared) = (0, 0, 0);
    while i < left.len() && j < right.len() {
        match left[i].cmp(&right[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                shared += 1;
                i += 1;
                j += 1;
            }
        }
    }
    (left.len() + right.len() - 2 * shared) as u32
}

impl Routes {
    /// Keeps every turn asked before a reply start at least `least` times:
    /// the tokens after the latest EOS, at most `longest` of them. Kept
    /// turns stand in token order, so the same stream gives the same table.
    pub fn count(
        tokens: &[u32],
        starts: impl Iterator<Item = usize>,
        eos: u32,
        longest: usize,
        least: u32,
    ) -> Self {
        let routes = Self {
            eos,
            longest,
            ..Self::default()
        };
        let mut seen: HashMap<&[u32], u32> = HashMap::new();
        for start in starts {
            let first = routes.turn_start(tokens, start);
            *seen.entry(&tokens[first..start]).or_default() += 1;
        }
        let turns = seen
            .into_iter()
            .filter(|&(turn, count)| count >= least && !turn.is_empty())
            .map(|(turn, _)| turn.to_vec())
            .collect();
        Self::of(turns, eos, longest)
    }
    /// The table of these kept turns, in token order whatever order they
    /// are given in.
    pub fn of(mut turns: Vec<Vec<u32>>, eos: u32, longest: usize) -> Self {
        turns.sort_unstable();
        turns.dedup();
        let sorted = turns
            .iter()
            .map(|turn| {
                let mut sorted = turn.clone();
                sorted.sort_unstable();
                sorted
            })
            .collect();
        Self {
            eos,
            longest,
            turns,
            sorted,
        }
    }
    pub fn len(&self) -> usize {
        self.turns.len()
    }
    pub fn is_empty(&self) -> bool {
        self.turns.is_empty()
    }
    pub fn turn(&self, index: usize) -> &[u32] {
        &self.turns[index]
    }
    /// Tokens `turn` and each kept turn do not share, in table order.
    pub fn apart(&self, turn: &[u32]) -> Vec<u32> {
        let mut sorted = turn.to_vec();
        sorted.sort_unstable();
        self.sorted
            .iter()
            .map(|kept| apart(&sorted, kept))
            .collect()
    }
    /// Which told turn an asked turn asks of, of told turns whose names
    /// are `names` (each in token order) with kept turn `k` placed at told
    /// turn `placed(k)`: the one a read of that kept turn gives the run of,
    /// or `None`. A placement is asked only of a kept turn that holds a
    /// token of the asked turn, and no further than settles the count, so
    /// `placed` may read as it is asked.
    ///
    /// The names are asked first. A name counts for its told turn where no
    /// kept turn placed elsewhere, or nowhere, holds it: "is" stands in
    /// kept turns of both and names neither. The told turn with most of the
    /// asked turn's tokens so counted is the one; two as many is no answer.
    /// With no name counted the kept turns are asked: a token counts for a
    /// told turn where every kept turn that holds it is placed there, as
    /// the first word of the questions of one told turn may be. A kept
    /// turn placed nowhere that holds the token leaves it uncounted, and
    /// where the asked turn holds a token that only kept turns placed
    /// nowhere hold, nothing places it: that token speaks for a told turn
    /// that is not here. A token is counted once.
    ///
    /// Where no token of a kept turn counts either, the names in
    /// `told_with` are asked as the names are: for each told turn the words
    /// of the frames told together with the frame it stands as
    /// ([`super::Asked::told_with`]), so a word of one wording of a
    /// statement names the statement told in another. Such a word counts
    /// only for a told turn some kept turn is placed at. Where the asked
    /// turn holds a word of a statement that is not told here, nothing
    /// places it.
    ///
    /// Last of all the kin are asked (`told_with.kin`): the word each gram
    /// of the asked turn stands near in a wider stream than TRAIN. A gram
    /// counts for a told turn its word is told with and some kept turn is
    /// placed at; a gram whose word is of a statement not told here leaves
    /// the turn unplaced. A gram's word may also be a word of the kept
    /// turns ([`super::Asked::kin_asked`]): it counts for the told turn
    /// every kept turn that holds it is placed at, as a token of the asked
    /// turn would, and where those kept turns are placed nowhere the turn
    /// is unplaced.
    pub fn asks(
        &self,
        turn: &[u32],
        placed: &dyn Fn(usize) -> Option<usize>,
        names: &[Vec<u32>],
        told_with: &With,
    ) -> Asks {
        let mut tokens = turn.to_vec();
        tokens.sort_unstable();
        tokens.dedup();
        let holds = |kept: usize, token: u32| self.sorted[kept].binary_search(&token).is_ok();
        // What was asked of `placed` here, so that no kept turn is asked
        // twice and one known not to fit spares the others a read.
        let seen = std::cell::RefCell::new(vec![None; self.turns.len()]);
        let at = |kept: usize| {
            if let Some(known) = seen.borrow()[kept] {
                return known;
            }
            let found = placed(kept);
            seen.borrow_mut()[kept] = Some(found);
            found
        };
        // Whether every kept turn that holds `token` is placed as `fits`
        // asks. Those already asked are tried first.
        let every = |token: u32, fits: &dyn Fn(Option<usize>) -> bool| {
            let holders = || (0..self.turns.len()).filter(|&kept| holds(kept, token));
            let known = seen.borrow().clone();
            !holders().any(|kept| known[kept].is_some_and(|found| !fits(found)))
                && holders().all(|kept| fits(at(kept)))
        };
        let held = |token: u32| (0..self.turns.len()).any(|kept| holds(kept, token));
        // The told turn most tokens count for, or that two are level.
        let most_of = |over: &[u32], counts: &dyn Fn(usize, u32) -> bool| {
            let mut best: Option<(usize, usize)> = None;
            let mut level = false;
            for told in 0..names.len() {
                let count = over.iter().filter(|&&token| counts(told, token)).count();
                match best {
                    Some((held, _)) if count < held => {}
                    Some((held, _)) if count == held => level = true,
                    _ => {
                        best = Some((count, told));
                        level = false;
                    }
                }
            }
            best.filter(|&(count, _)| count > 0)
                .map(|(_, told)| (told, level))
        };
        let most = |counts: &dyn Fn(usize, u32) -> bool| most_of(&tokens, counts);
        let named = |told: usize, token: u32| {
            names[told].binary_search(&token).is_ok() && every(token, &|found| found == Some(told))
        };
        if let Some((told, level)) = most(&named) {
            return if level { Asks::Level } else { Asks::Of(told) };
        }
        // A token only kept turns placed nowhere hold speaks for a told
        // turn that is not here: the turn is placed by no other token.
        let absent = |token: u32| held(token) && every(token, &|found| found.is_none());
        if tokens.iter().any(|&token| absent(token)) {
            return Asks::Nothing;
        }
        let parts =
            |told: usize, token: u32| held(token) && every(token, &|found| found == Some(told));
        // Last, the words told with the told turn: those of the frames told
        // together with the frame it stands as.
        let with = |told: usize, token: u32| {
            told_with
                .each
                .get(told)
                .is_some_and(|names| names.binary_search(&token).is_ok())
                && every(token, &|found| found == Some(told))
                && (0..self.turns.len()).any(|kept| at(kept) == Some(told))
        };
        if let Some(found) = most(&parts) {
            return match found {
                (_, true) => Asks::Level,
                (told, false) => Asks::Of(told),
            };
        }
        // A word of a statement that is not told here speaks for it as a
        // token of a kept turn placed nowhere does.
        let elsewhere = |token: &u32| told_with.elsewhere.binary_search(token).is_ok();
        if tokens.iter().any(elsewhere) {
            return Asks::Nothing;
        }
        match most(&with) {
            Some((_, true)) => return Asks::Level,
            Some((told, false)) => return Asks::Of(told),
            None => {}
        }
        // Last of all, the kin of the turn's grams.
        if told_with
            .kin
            .iter()
            .any(|word| elsewhere(word) || absent(*word))
        {
            return Asks::Nothing;
        }
        let kin = |told: usize, word: u32| {
            parts(told, word)
                || told_with
                    .each
                    .get(told)
                    .is_some_and(|names| names.binary_search(&word).is_ok())
                    && (0..self.turns.len()).any(|kept| at(kept) == Some(told))
        };
        match most_of(&told_with.kin, &kin) {
            Some((_, true)) => Asks::Level,
            Some((told, false)) => Asks::Of(told),
            None => Asks::Nothing,
        }
    }
    /// The nearest kept turn of those placed at `told`, the earliest in the
    /// table on a tie; `tied` and `next` are counted among them. The kept
    /// turns are asked nearest first, and no further than the first one
    /// placed at `told` past the nearest distance: `placed` may read as it
    /// is asked.
    pub fn nearest_of(
        &self,
        turn: &[u32],
        placed: &dyn Fn(usize) -> Option<usize>,
        told: usize,
    ) -> Option<Routed> {
        let apart = self.apart(turn);
        let mut order: Vec<usize> = (0..apart.len()).collect();
        order.sort_by_key(|&index| apart[index]);
        let mut found: Option<Routed> = None;
        for index in order {
            let distance = apart[index];
            if found.is_some_and(|held| distance > held.distance && held.next != u32::MAX) {
                break;
            }
            if placed(index) != Some(told) {
                continue;
            }
            found = Some(match found {
                None => Routed {
                    turn: index,
                    distance,
                    tied: 1,
                    next: u32::MAX,
                },
                Some(held) if distance == held.distance => Routed {
                    tied: held.tied + 1,
                    ..held
                },
                Some(held) => Routed {
                    next: distance,
                    ..held
                },
            });
        }
        found
    }
    /// Where the turn asked before `start` begins.
    pub fn turn_start(&self, tokens: &[u32], start: usize) -> usize {
        let low = start.saturating_sub(self.longest);
        (low..start)
            .rev()
            .find(|&place| tokens[place] == self.eos)
            .map_or(low, |place| place + 1)
    }
    /// The nearest kept turn where it stands alone: no other kept turn is
    /// as near, and none shares more tokens with `turn`. The distance
    /// counts what a longer kept turn holds besides; the shared count does
    /// not, and where the two name different kept turns neither is read.
    pub fn nearest_alone(&self, turn: &[u32]) -> Option<Routed> {
        let how = self.nearest(turn).filter(|how| how.tied == 1)?;
        let apart = self.apart(turn);
        // Twice the shared count: the two lengths less the distance.
        let twice = |kept: usize| (turn.len() + self.turns[kept].len()) as u32 - apart[kept];
        let most = (0..self.turns.len()).map(twice).max()?;
        (twice(how.turn) == most).then_some(how)
    }
    /// The nearest kept turn, the earliest in the table on a tie. `None`
    /// with no kept turn or when `turn` is itself a kept turn.
    pub fn nearest(&self, turn: &[u32]) -> Option<Routed> {
        if self.turns.iter().any(|kept| kept == turn) {
            return None;
        }
        let mut sorted = turn.to_vec();
        sorted.sort_unstable();
        let mut found: Option<Routed> = None;
        for (index, kept) in self.sorted.iter().enumerate() {
            let distance = apart(&sorted, kept);
            found = Some(match found {
                None => Routed {
                    turn: index,
                    distance,
                    tied: 1,
                    next: u32::MAX,
                },
                Some(held) if distance < held.distance => Routed {
                    turn: index,
                    distance,
                    tied: 1,
                    next: held.distance,
                },
                Some(held) if distance == held.distance => Routed {
                    tied: held.tied + 1,
                    ..held
                },
                Some(held) => Routed {
                    next: held.next.min(distance),
                    ..held
                },
            });
        }
        found
    }
    /// The prompt with its asked turn replaced by the nearest kept turn.
    pub fn route(&self, prompt: &[u32]) -> Option<(Vec<u32>, Routed)> {
        let first = self.turn_start(prompt, prompt.len());
        let routed = self.nearest(&prompt[first..])?;
        let mut tokens = prompt[..first].to_vec();
        tokens.extend(&self.turns[routed.turn]);
        Some((tokens, routed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EOS: u32 = 1;
    const FIRST: [u32; 4] = [10, 11, 12, 20];
    const SECOND: [u32; 3] = [10, 13, 30];
    const THIRD: [u32; 4] = [10, 15, 16, 20];

    /// Three questions asked three times each, and one asked once.
    fn routes() -> Routes {
        let mut tokens = Vec::new();
        let mut starts = Vec::new();
        for _ in 0..3 {
            for turn in [&FIRST[..], &SECOND[..], &THIRD[..]] {
                tokens.extend(turn);
                starts.push(tokens.len());
                tokens.extend([99, EOS]);
            }
        }
        tokens.extend([10, 14, 40, 41]);
        starts.push(tokens.len());
        tokens.extend([99, EOS]);
        Routes::count(&tokens, starts.into_iter(), EOS, 30, 3)
    }

    /// Two told turns, each told with three values and answered with
    /// nothing: `10 11 12 ▢ ▢ 20 21` and `10 13 14 ▢ ▢ 20 21`.
    fn frames() -> Frames {
        let mut tokens = Vec::new();
        let mut ends = Vec::new();
        for value in [[50u32, 51], [52, 53], [54, 55]] {
            for head in [&[10u32, 11, 12][..], &[10, 13, 14][..]] {
                tokens.extend(head);
                tokens.extend(value);
                tokens.extend([20, 21]);
                ends.push(tokens.len());
                tokens.push(EOS);
            }
        }
        Frames::count(&tokens, ends.into_iter(), EOS, 30, 4, 3)
    }

    #[test]
    fn a_told_turn_is_read_as_its_nearest_frame() {
        let frames = frames();
        // Told as TRAIN told it, with a value TRAIN never gave: left as it
        // is.
        assert_eq!(frames.told(&[10, 11, 12, 60, 61, 20, 21]), None);
        // Two words more before the word the value follows.
        let (read, how) = frames.told(&[10, 77, 11, 78, 12, 60, 61, 20, 21]).unwrap();
        assert_eq!(read, [10, 11, 12, 60, 61, 20, 21]);
        assert_eq!((how.shared, how.distance, how.cut), (3, 2, 5));
        // The word the value follows is gone: the frames that still meet
        // the turn read it as it stands.
        assert_eq!(frames.told(&[10, 11, 77, 60, 61, 20, 21]), None);
        // A turn that does not end as a told turn ends meets no frame.
        assert_eq!(frames.told(&[10, 11, 12, 60, 61, 20]), None);
    }

    #[test]
    fn a_run_begins_after_the_wording_that_follows_the_frame() {
        // 13 is of the wording alone; 14 and 20 are not.
        let frames = frames().telling(vec![13]);
        assert_eq!(frames.wording(), [13]);
        // A word of the wording between the frame's last word and the run.
        let (read, how) = frames.told(&[10, 11, 12, 13, 60, 61, 20, 21]).unwrap();
        assert_eq!(read, [10, 11, 12, 60, 61, 20, 21]);
        assert_eq!(how.cut, 4);
        // Two of them.
        let (read, _) = frames.told(&[10, 11, 12, 13, 13, 60, 20, 21]).unwrap();
        assert_eq!(read, [10, 11, 12, 60, 20, 21]);
        // A run that opens with a word the frames keep and the wording
        // alone does not hold is left whole.
        assert_eq!(frames.told(&[10, 11, 12, 14, 60, 61, 20, 21]), None);
        assert_eq!(frames.told(&[10, 11, 12, 20, 60, 20, 21]), None);
        // A run of that one word is the run.
        assert_eq!(frames.told(&[10, 11, 12, 13, 20, 21]), None);
        // With no wording named the run begins after the frame's last word.
        let plain = self::frames();
        assert_eq!(plain.told(&[10, 11, 12, 13, 60, 61, 20, 21]), None);
    }

    #[test]
    fn told_turns_are_routed_and_the_asked_turn_is_left() {
        let frames = frames();
        let prompt = [
            10, 77, 11, 12, 60, 61, 20, 21, EOS, 10, 13, 14, 62, 63, 20, 21, EOS, 10, 77, 11, 12,
            60, 61, 20, 21,
        ];
        let (read, told) = frames.route(&prompt);
        let wanted = [
            10, 11, 12, 60, 61, 20, 21, EOS, 10, 13, 14, 62, 63, 20, 21, EOS, 10, 77, 11, 12, 60,
            61, 20, 21,
        ];
        assert_eq!(read, wanted);
        assert_eq!(told, 1);
        assert_eq!(Frames::default().route(&prompt), (prompt.to_vec(), 0));
    }

    #[test]
    fn names_are_told_by_the_nearest_turn_alone() {
        let frames = frames();
        // A reworded turn of the first frame, and a turn of other wording
        // that only holds the frame's last word in what it tells.
        let near = [10, 77, 11, 12, 60, 61, 20, 21];
        let far = [10, 80, 81, 82, 12, 62, 20, 21];
        let asked = [10, 90];
        let prompt = |turns: &[&[u32]]| {
            let mut tokens = Vec::new();
            for turn in turns {
                tokens.extend(*turn);
                tokens.push(EOS);
            }
            tokens.extend(asked);
            tokens
        };
        // Alone, each is read as the frame.
        let read_near = [10, 11, 12, 60, 61, 20, 21];
        let read_far = [10, 11, 12, 62, 20, 21];
        assert_eq!(frames.route(&prompt(&[&far])), (prompt(&[&read_far]), 1));
        // Together, in either order, only the nearer one is.
        assert_eq!(
            frames.route(&prompt(&[&near, &far])),
            (prompt(&[&read_near, &far]), 1)
        );
        assert_eq!(
            frames.route(&prompt(&[&far, &near])),
            (prompt(&[&far, &read_near]), 1)
        );
        // Beside a turn that is the frame as it stands, it is left too.
        let exact = [10, 11, 12, 64, 65, 20, 21];
        assert_eq!(
            frames.route(&prompt(&[&exact, &far])),
            (prompt(&[&exact, &far]), 0)
        );
        // Two as near as each other that tell two things are both left.
        let other = [10, 80, 81, 82, 12, 63, 20, 21];
        assert_eq!(
            frames.route(&prompt(&[&far, &other])),
            (prompt(&[&far, &other]), 0)
        );
        // A turn of the other frame's names is no rival.
        let second = [10, 78, 13, 14, 66, 67, 20, 21];
        let read_second = [10, 13, 14, 66, 67, 20, 21];
        assert_eq!(
            frames.route(&prompt(&[&far, &second])),
            (prompt(&[&read_far, &read_second]), 2)
        );
    }

    #[test]
    fn a_turn_is_kept_once_asked_often() {
        let routes = routes();
        assert_eq!(routes.len(), 3);
        assert_eq!(routes.turn(0), FIRST);
        assert_eq!(routes.turn(1), SECOND);
        assert_eq!(routes.turn(2), THIRD);
    }

    #[test]
    fn a_longer_turn_routes_to_the_turn_it_holds() {
        let routes = routes();
        // One token more than the first kept turn, in another order.
        let (routed, how) = routes.route(&[7, 8, EOS, 10, 12, 11, 55, 20]).unwrap();
        assert_eq!(routed, [7, 8, EOS, 10, 11, 12, 20]);
        let nearest = Routed {
            turn: 0,
            distance: 1,
            tied: 1,
            next: 5,
        };
        assert_eq!(how, nearest);
        // A kept turn is not routed.
        assert_eq!(routes.route(&[7, EOS, 10, 13, 30]), None);
    }

    #[test]
    fn a_tie_is_counted_and_keeps_the_earlier_turn() {
        let routes = routes();
        // [10, 20] is two apart from the first and third turns, three from
        // the second.
        let tied = Routed {
            turn: 0,
            distance: 2,
            tied: 2,
            next: 3,
        };
        assert_eq!(routes.nearest(&[10, 20]), Some(tied));
        // A nearer turn met after a tie ends the tie.
        let nearer = Routed {
            turn: 2,
            distance: 1,
            tied: 1,
            next: 3,
        };
        assert_eq!(routes.nearest(&[10, 15, 20]), Some(nearer));
        assert_eq!(Routes::default().nearest(&[10]), None);
    }

    #[test]
    fn a_word_told_with_a_told_turn_places_the_turn_last() {
        // Two kept turns of each of two told turns; 9 closes all four.
        let turns = vec![
            vec![30, 31, 9],
            vec![30, 32, 9],
            vec![40, 41, 9],
            vec![40, 42, 9],
        ];
        let routes = Routes::of(turns, EOS, 30);
        let names = [vec![50], vec![51]];
        let placed = |kept: usize| Some(kept / 2);
        let with = With {
            each: vec![vec![31, 60, 61], vec![62]],
            elsewhere: vec![70],
            kin: vec![],
        };
        let none = With::default();
        // A word told with the first told turn places a turn nothing else
        // does; without the words nothing places it.
        assert_eq!(
            routes.asks(&[60, 33], &placed, &names, &none),
            Asks::Nothing
        );
        assert_eq!(routes.asks(&[60, 33], &placed, &names, &with), Asks::Of(0));
        assert_eq!(routes.asks(&[62, 33], &placed, &names, &with), Asks::Of(1));
        // A word of each is no answer, and two of one outweigh one.
        assert_eq!(routes.asks(&[60, 62], &placed, &names, &with), Asks::Level);
        assert_eq!(
            routes.asks(&[60, 61, 62], &placed, &names, &with),
            Asks::Of(0)
        );
        // A name or a token of the kept turns is asked first.
        assert_eq!(routes.asks(&[60, 51], &placed, &names, &with), Asks::Of(1));
        assert_eq!(routes.asks(&[60, 40], &placed, &names, &with), Asks::Of(1));
        // A word of a statement that is not told here leaves the turn
        // unplaced, whatever other word it holds.
        assert_eq!(
            routes.asks(&[60, 70], &placed, &names, &with),
            Asks::Nothing
        );
        // A word counts only for a told turn some kept turn is placed at.
        let second_alone = |kept: usize| (kept >= 2).then_some(1);
        assert_eq!(
            routes.asks(&[60, 33], &second_alone, &names, &with),
            Asks::Nothing
        );
        // A kept turn that holds the word and is placed at the other told
        // turn is believed over the word.
        let crossed = |kept: usize| Some(usize::from(kept >= 1));
        let held = With {
            each: vec![vec![32], vec![]],
            elsewhere: vec![],
            kin: vec![],
        };
        assert_eq!(routes.asks(&[32, 33], &crossed, &names, &held), Asks::Of(1));
    }

    #[test]
    fn the_kin_of_a_turns_grams_place_it_last_of_all() {
        let turns = vec![
            vec![30, 31, 9],
            vec![30, 32, 9],
            vec![40, 41, 9],
            vec![40, 42, 9],
        ];
        let routes = Routes::of(turns, EOS, 30);
        let names = [vec![50], vec![51]];
        let placed = |kept: usize| Some(kept / 2);
        let with = |kin: &[u32]| With {
            each: vec![vec![60, 61], vec![62]],
            elsewhere: vec![70],
            kin: kin.to_vec(),
        };
        // A turn of tokens nothing holds is placed by the word its gram is
        // kin to, and by nothing without it.
        let turn = [33, 34];
        assert_eq!(
            routes.asks(&turn, &placed, &names, &with(&[])),
            Asks::Nothing
        );
        assert_eq!(
            routes.asks(&turn, &placed, &names, &with(&[61])),
            Asks::Of(0)
        );
        assert_eq!(
            routes.asks(&turn, &placed, &names, &with(&[62])),
            Asks::Of(1)
        );
        // A gram of each is no answer; two of one outweigh one.
        let level = with(&[61, 62]);
        assert_eq!(routes.asks(&turn, &placed, &names, &level), Asks::Level);
        let two = with(&[60, 62, 61]);
        assert_eq!(routes.asks(&turn, &placed, &names, &two), Asks::Of(0));
        // A gram kin to a word of a statement not told here leaves the
        // turn unplaced, and a word told with no told turn counts for none.
        let untold = with(&[61, 70]);
        assert_eq!(routes.asks(&turn, &placed, &names, &untold), Asks::Nothing);
        assert_eq!(
            routes.asks(&turn, &placed, &names, &with(&[77])),
            Asks::Nothing
        );
        // A name, a token of a kept turn or a word told with a told turn
        // is believed over the kin.
        let other = with(&[62]);
        assert_eq!(routes.asks(&[33, 50], &placed, &names, &other), Asks::Of(0));
        assert_eq!(routes.asks(&[33, 31], &placed, &names, &other), Asks::Of(0));
        assert_eq!(routes.asks(&[33, 60], &placed, &names, &other), Asks::Of(0));
        // A gram counts only for a told turn some kept turn is placed at.
        let second_alone = |kept: usize| (kept >= 2).then_some(1);
        assert_eq!(
            routes.asks(&turn, &second_alone, &names, &with(&[61])),
            Asks::Nothing
        );
    }

    #[test]
    fn a_gram_kin_to_a_word_of_the_kept_turns_places_the_turn() {
        // Two kept turns of each of two told turns; 9 closes all four.
        let turns = vec![
            vec![30, 31, 9],
            vec![30, 32, 9],
            vec![40, 41, 9],
            vec![40, 42, 9],
        ];
        let routes = Routes::of(turns, EOS, 30);
        let names = [vec![50], vec![51]];
        let placed = |kept: usize| Some(kept / 2);
        let with = |kin: &[u32]| With {
            each: vec![vec![60], vec![62]],
            elsewhere: vec![],
            kin: kin.to_vec(),
        };
        let turn = [33, 34];
        // A gram kin to a word only the kept turns of one told turn hold
        // counts for that told turn, though it is told with none.
        let of = |kin: &[u32]| routes.asks(&turn, &placed, &names, &with(kin));
        assert_eq!(of(&[40]), Asks::Of(1));
        assert_eq!(of(&[31]), Asks::Of(0));
        // A word kept turns of both hold counts for neither.
        assert_eq!(of(&[9]), Asks::Nothing);
        // It counts as a word told with a told turn does.
        assert_eq!(of(&[40, 60]), Asks::Level);
        assert_eq!(of(&[40, 41, 60]), Asks::Of(1));
        // Where every kept turn that holds it is placed nowhere the turn
        // is unplaced, whatever other gram it holds.
        let first_alone = |kept: usize| (kept < 2).then_some(0);
        assert_eq!(
            routes.asks(&turn, &first_alone, &names, &with(&[40, 60])),
            Asks::Nothing
        );
        assert_eq!(
            routes.asks(&turn, &first_alone, &names, &with(&[60])),
            Asks::Of(0)
        );
    }

    #[test]
    fn a_placement_is_asked_only_where_it_settles_the_turn() {
        // Two kept turns of each of two told turns; 9 closes all four.
        let turns = vec![
            vec![30, 31, 9],
            vec![30, 32, 9],
            vec![40, 41, 9],
            vec![40, 42, 9],
        ];
        let routes = Routes::of(turns, EOS, 30);
        let names = [vec![50], vec![51]];
        let asked = std::cell::RefCell::new(Vec::new());
        let placed = |kept: usize| {
            asked.borrow_mut().push(kept);
            Some(kept / 2)
        };
        let seen = || {
            let mut seen = std::mem::take(&mut *asked.borrow_mut());
            seen.sort_unstable();
            seen.dedup();
            seen
        };
        // A name no kept turn holds places the turn with no placement asked.
        assert_eq!(
            routes.asks(&[50, 33], &placed, &names, &With::default()),
            Asks::Of(0)
        );
        assert_eq!(seen(), Vec::<usize>::new());
        // 30 parts the turn: the last kept turn of the other told turn is
        // never asked, for the third already leaves 9 uncounted.
        assert_eq!(
            routes.asks(&[30, 33, 9], &placed, &names, &With::default()),
            Asks::Of(0)
        );
        assert_eq!(seen(), [0, 1, 2]);
        // A kept turn already known to be placed elsewhere leaves a token
        // uncounted with no more read: the second kept turn is never asked.
        assert_eq!(
            routes.asks(&[40, 9], &placed, &names, &With::default()),
            Asks::Of(1)
        );
        assert_eq!(seen(), [0, 2, 3]);
        // Nearest first, and no further than the next distance.
        let nearest = Routed {
            turn: 0,
            distance: 2,
            tied: 1,
            next: 4,
        };
        assert_eq!(routes.nearest_of(&[30, 31, 33], &placed, 0), Some(nearest));
        assert_eq!(seen(), [0, 1]);
        // A tie with nothing past it is asked to the end, and counted as
        // the whole table read in order would count it.
        let tied = Routed {
            turn: 2,
            distance: 3,
            tied: 2,
            next: u32::MAX,
        };
        assert_eq!(routes.nearest_of(&[30, 9], &placed, 1), Some(tied));
        assert_eq!(seen(), [0, 1, 2, 3]);
    }
}
