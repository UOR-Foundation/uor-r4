//! Co-telling: a told turn read as the frame told with it that more kept
//! turns read.
//!
//! A reply finds its told turn through a token the asked turn shares with
//! it: a pointer stands on a token of the asked turn and reads after that
//! token's latest earlier stand. So a kept turn reads a statement only in
//! the wordings it shares a token with, and a statement TRAIN told in a
//! wording few asked turns share is read by few of them.
//!
//! Two frames are told together where a kept turn reads both: asked after
//! a run told in either, its reply holds the run whole and held rows alone
//! name every token of it. A told turn that stands as frame F is read as
//! frame G where every kept turn that reads F reads G and more kept turns
//! read G. Of those, the frame most kept turns read is taken, then the one
//! whose head shares most tokens with F's, then the earlier. G has F's
//! tail, so only the head is read anew. A frame no kept turn reads is told
//! with nothing and is left as it stands.
//!
//! The reads are the reader's own and are made once a reader, with one run
//! ([`Asked::binding_run`]) told in every frame and every kept turn asked
//! after it: nothing is kept in the file, and no token is named here. A
//! run that holds a token the reader holds as itself may be read another
//! way than that run is; its turn is bound as the frame is all the same.
use super::{Asked, Ladder};
use std::collections::HashMap;
use std::sync::Arc;

/// For every frame the frame its told turns are read as, kept beside a
/// reader by reply limit ([`Asked::bindings`]). Not saved; a copy of the
/// reader starts with none.
#[derive(Debug, Default)]
pub(super) struct Bound {
    kept: std::sync::Mutex<HashMap<usize, Told>>,
}

/// The frame each frame's told turns are read as, and whether each kept
/// turn reads each frame (`frame * kept turns + kept turn`).
type Told = (Arc<Vec<Option<usize>>>, Arc<Vec<bool>>);

impl Clone for Bound {
    fn clone(&self) -> Self {
        Self::default()
    }
}

/// Whether `reply` holds `run` whole.
pub fn holds(reply: &[u32], run: &[u32]) -> bool {
    !run.is_empty() && reply.windows(run.len()).any(|slice| slice == run)
}

/// The told turns of a prompt: each run of tokens closed by an EOS.
pub fn told_turns(prompt: &[u32], eos: u32) -> Vec<&[u32]> {
    let mut turns = Vec::new();
    let mut first = 0;
    for (place, &token) in prompt.iter().enumerate() {
        if token == eos {
            turns.push(&prompt[first..place]);
            first = place + 1;
        }
    }
    turns
}

/// The frame a told turn standing as frame `own` is read as, of `frames`
/// frames and `kept` kept turns: `reads(frame, turn)` tells whether the
/// kept turn reads the run told in that frame, `shared(frame)` the tokens
/// the frame's head shares with the turn's own, and `may(frame)` whether
/// the frame may stand for it at all. `None` where the turn is
/// left as it stands.
pub fn chosen(
    own: usize,
    frames: usize,
    kept: usize,
    reads: &dyn Fn(usize, usize) -> bool,
    shared: &dyn Fn(usize) -> u32,
    may: &dyn Fn(usize) -> bool,
) -> Option<usize> {
    let mine: Vec<bool> = (0..kept).map(|turn| reads(own, turn)).collect();
    let mine_count = mine.iter().filter(|&&read| read).count();
    if mine_count == 0 {
        return None;
    }
    let mut best: Option<(usize, u32, usize)> = None;
    for frame in (0..frames).filter(|&frame| frame != own && may(frame)) {
        let mut count = 0;
        let mut every = true;
        for (turn, &read) in mine.iter().enumerate() {
            let theirs = reads(frame, turn);
            count += usize::from(theirs);
            every &= theirs || !read;
        }
        if !every || count <= mine_count {
            continue;
        }
        let near = shared(frame);
        let more = match best {
            None => true,
            Some((held, nearest, _)) => count > held || (count == held && near > nearest),
        };
        if more {
            best = Some((count, near, frame));
        }
    }
    best.map(|(_, _, frame)| frame)
}

impl Asked {
    /// Whether any told turn can be bound: there are two frames and a kept
    /// turn.
    pub fn binds(&self) -> bool {
        self.frames().len() > 1 && !self.routes().is_empty()
    }
    /// The run the bindings are read with: the two lowest tokens no read
    /// of a kept turn holds as itself. Such a token is only stood on,
    /// copied or compared with its like ([`Asked::told_key`]), so where
    /// held rows alone name a reply every run of two such tokens is read
    /// as this one is.
    pub fn binding_run(&self) -> [u32; 2] {
        let held = self.held_tokens();
        let mut free = (0u32..).filter(|token| held.binary_search(token).is_err());
        [free.next().unwrap_or(0), free.next().unwrap_or(0)]
    }
    /// The prompts whose replies bind the frames: for every frame in turn,
    /// the binding run told in that frame and then each kept turn asked.
    /// Read `frame * kept turns + kept turn`.
    pub fn binding_asks(&self) -> Vec<Vec<u32>> {
        if !self.binds() {
            return Vec::new();
        }
        let frames = self.frames();
        let routes = self.routes();
        let run = self.binding_run();
        (0..frames.len())
            .flat_map(|frame| {
                let mut told = frames.read_as(frame, &run);
                told.push(self.eos);
                (0..routes.len()).map(move |kept| {
                    let mut prompt = told.clone();
                    prompt.extend(routes.turn(kept));
                    prompt
                })
            })
            .collect()
    }
    /// For every frame the frame its told turns are read as ([`chosen`]),
    /// `reads(frame, kept)` telling whether the kept turn reads the binding
    /// run told in that frame: its reply to that prompt of
    /// [`Asked::binding_asks`] holds the run whole and held rows alone
    /// named it.
    pub fn bindings_by(&self, reads: &dyn Fn(usize, usize) -> bool) -> Vec<Option<usize>> {
        let frames = self.frames();
        let kept = self.routes().len();
        (0..frames.len())
            .map(|own| {
                let shared = |frame: usize| frames.heads_shared(own, frame);
                let may = |frame: usize| frames.tails_alike(own, frame);
                chosen(own, frames.len(), kept, reads, &shared, &may)
            })
            .collect()
    }
    /// The prompt with every told turn that stands as a frame
    /// ([`super::route::Frames::stands`]) read as the frame `bindings`
    /// gives for that frame, and how many were.
    pub fn bound_with(&self, prompt: &[u32], bindings: &[Option<usize>]) -> (Vec<u32>, u32) {
        if bindings.iter().all(Option::is_none) {
            return (prompt.to_vec(), 0);
        }
        let frames = self.frames();
        let mut tokens = Vec::with_capacity(prompt.len());
        let mut bound = 0;
        let mut first = 0;
        for turn in told_turns(prompt, self.eos) {
            first += turn.len() + 1;
            let read = frames.stands(turn).and_then(|(frame, run)| {
                let read = bindings.get(frame).copied().flatten()?;
                Some(frames.read_as(read, run))
            });
            match read {
                Some(read) => {
                    tokens.extend(read);
                    bound += 1;
                }
                None => tokens.extend(turn),
            }
            tokens.push(self.eos);
        }
        tokens.extend(&prompt[first..]);
        (tokens, bound)
    }
    /// For every frame the frame its told turns are read as, by this
    /// reader's own reads, `limit` tokens a reply. Read once a limit and
    /// kept beside the reader.
    pub fn bindings(&self, ladder: &Ladder, limit: usize) -> Arc<Vec<Option<usize>>> {
        let (bindings, _) = self.cotold(ladder, limit);
        bindings
    }
    /// Whether each kept turn reads the binding run told in each frame, at
    /// `frame * kept turns + kept turn`, by this reader's own reads
    /// ([`Asked::bindings`]). Empty where nothing binds
    /// ([`Asked::binds`]).
    pub fn binding_reads(&self, ladder: &Ladder, limit: usize) -> Arc<Vec<bool>> {
        let (_, reads) = self.cotold(ladder, limit);
        reads
    }
    /// Whether the reply to `prompt` is left unread: the asked turn is a
    /// kept turn that reads told turns, and the one it asks of is not
    /// told. `prompt` is the prompt read in the end, its told turns as the
    /// frames they are read as, and `reads(frame, kept)` tells whether the
    /// kept turn reads a run told in that frame
    /// ([`Asked::binding_reads`]).
    ///
    /// A kept turn that reads no frame asks of no told turn, and is read
    /// as it is. One that reads a frame is told of where a told turn of
    /// the prompt stands as a frame it reads. Where none does the reply
    /// can hold no told value but by another reading, and it is kept only
    /// where it ends and holds whole a run some told turn tells
    /// ([`Asked::gives_told`]): a value read from what was told is never
    /// left unread, whatever the frames say.
    pub fn untold(
        &self,
        prompt: &[u32],
        reply: &[u32],
        reads: &dyn Fn(usize, usize) -> bool,
    ) -> bool {
        let routes = self.routes();
        let frames = self.frames();
        if !self.binds() {
            return false;
        }
        let turn = self.turn(prompt, prompt.len());
        let Some(kept) = (0..routes.len()).find(|&kept| routes.turn(kept) == turn) else {
            return false;
        };
        if !(0..frames.len()).any(|frame| reads(frame, kept)) {
            return false;
        }
        let told = &prompt[..prompt.len() - turn.len()];
        let stands: Vec<(usize, &[u32])> = told_turns(told, self.eos)
            .into_iter()
            .filter_map(|turn| frames.stands(turn))
            .collect();
        if stands.iter().any(|&(frame, _)| reads(frame, kept)) {
            return false;
        }
        !self.gives_told(told, reply)
    }
    /// Whether `reply` gives what a turn of `told` tells: it ends in the
    /// EOS and holds a told run whole ([`Asked::holds_told`]). A reply
    /// that runs to the limit gives nothing, whatever it holds.
    pub fn gives_told(&self, told: &[u32], reply: &[u32]) -> bool {
        reply.last() == Some(&self.eos) && self.holds_told(told, reply)
    }
    /// Whether `reply` holds whole a run some turn of `told` tells: the
    /// run of a told turn that stands as a frame, or one a frame reads
    /// ([`super::route::Frames::told_of`]).
    pub fn holds_told(&self, told: &[u32], reply: &[u32]) -> bool {
        let frames = self.frames();
        let tells = frames.told_of(told);
        told_turns(told, self.eos)
            .into_iter()
            .filter_map(|turn| frames.stands(turn))
            .map(|(_, run)| run)
            .chain(tells.iter().flat_map(|(_, runs)| runs.iter().copied()))
            .any(|run| holds(reply, run))
    }
    /// Whether the reply to `prompt` is left unread, its asked turn being
    /// one that is no kept turn and was given no route though a kept turn
    /// is placed at a told turn of the prompt ([`Asked::routed_or`]): the
    /// told turns are asked of by kept turns, and nothing the reader holds
    /// tells which of them this turn asks of, or that it asks of any. Its
    /// reply is kept only where it ends and holds whole a run some told turn
    /// tells ([`Asked::gives_told`]).
    pub fn unplaced_untold(&self, prompt: &[u32], reply: &[u32]) -> bool {
        let turn = self.turn(prompt, prompt.len());
        !self.gives_told(&prompt[..prompt.len() - turn.len()], reply)
    }
    /// The words told with the told turns of `told`
    /// ([`super::route::With`]). Two frames are told together where a kept
    /// turn reads both, and apart where kept turns read each and none
    /// reads both; `reads` is [`Asked::binding_reads`]. The words of a
    /// frame are the tokens of the heads of the frames told together with
    /// it, itself among them, that stand in the head of no frame told
    /// apart from it: a token every statement opens with names nothing. A
    /// word of one wording of a statement so names the statement told in
    /// another wording, by the reader's own reads and no list of words.
    ///
    /// Each told turn that stands as a frame is given the words of its
    /// frame, in the order of [`super::route::Frames::told_of`]. The words
    /// of a frame kept turns read that is told together with no told turn
    /// here are words of a statement that is not told (`elsewhere`), but
    /// for those a told turn here is given.
    pub fn told_with(&self, told: &[u32], reads: &[bool]) -> super::route::With {
        let frames = self.frames();
        let kept = self.routes().len();
        if reads.len() != frames.len() * kept {
            return super::route::With::default();
        }
        let read = |frame: usize| (0..kept).any(|turn| reads[frame * kept + turn]);
        let together = |left: usize, right: usize| {
            left == right
                || (0..kept).any(|turn| reads[left * kept + turn] && reads[right * kept + turn])
        };
        let words = |own: usize| {
            let mut apart: Vec<u32> = (0..frames.len())
                .filter(|&frame| read(frame) && !together(own, frame))
                .flat_map(|frame| frames.head_sorted(frame).iter().copied())
                .collect();
            apart.sort_unstable();
            let mut words: Vec<u32> = (0..frames.len())
                .filter(|&frame| together(own, frame))
                .flat_map(|frame| frames.head_sorted(frame).iter().copied())
                .filter(|token| apart.binary_search(token).is_err())
                .collect();
            words.sort_unstable();
            words.dedup();
            words
        };
        let mut each: Vec<(Vec<u32>, Vec<u32>)> = Vec::new();
        let mut here: Vec<usize> = Vec::new();
        for turn in told_turns(told, self.eos) {
            let Some((own, _)) = frames.stands(turn) else {
                continue;
            };
            here.push(own);
            let names = frames.names_of(own);
            let at = match each.iter().position(|(held, _)| *held == names) {
                Some(at) => at,
                None => {
                    each.push((names, Vec::new()));
                    each.len() - 1
                }
            };
            let (_, with) = &mut each[at];
            with.extend(words(own));
        }
        let each: Vec<Vec<u32>> = each
            .into_iter()
            .map(|(_, mut with)| {
                with.sort_unstable();
                with.dedup();
                with
            })
            .collect();
        let mut elsewhere: Vec<u32> = (0..frames.len())
            .filter(|&frame| read(frame) && !here.iter().any(|&own| together(own, frame)))
            .flat_map(words)
            .filter(|token| !each.iter().any(|with| with.binary_search(token).is_ok()))
            .collect();
        elsewhere.sort_unstable();
        elsewhere.dedup();
        super::route::With {
            each,
            elsewhere,
            kin: Vec::new(),
        }
    }
    /// [`Asked::told_with`] with the kin of the grams of the asked `turn`
    /// read from the reader's kin table ([`Asked::read_kin`]); none where
    /// it has no table.
    pub fn told_with_kin(&self, told: &[u32], reads: &[bool], turn: &[u32]) -> super::route::With {
        let mut with = self.told_with(told, reads);
        with.kin = self.kin.words(turn);
        with
    }
    /// The words of more than one token the reader holds whole
    /// ([`super::kin::Holds::whole`]): those of its kept turns and of the
    /// heads and tails of its frames, cut by `marks`, in order.
    pub fn kin_whole(&self, marks: &super::kin::Marks) -> Vec<Vec<u32>> {
        let routes = self.routes();
        let frames = self.frames();
        let mut whole: Vec<Vec<u32>> = (0..routes.len())
            .map(|kept| routes.turn(kept))
            .chain(frames.runs())
            .flat_map(|run| marks.whole(run))
            .map(<[u32]>::to_vec)
            .collect();
        whole.sort_unstable();
        whole.dedup();
        whole
    }
    /// For a word, the words of the values told with it
    /// ([`super::kin::Holds::values`]): every told turn of `train` (each
    /// closed by an EOS) that stands as a frame a kept turn reads gives the
    /// words of its run, cut by `marks`, to the lowest word told with that
    /// frame ([`Asked::told_with`]). In word order, each value word once.
    pub fn kin_values(
        &self,
        train: &[u32],
        reads: &[bool],
        marks: &super::kin::Marks,
    ) -> Vec<(u32, Vec<Vec<u32>>)> {
        let frames = self.frames();
        let mut word_of: Vec<Option<Option<u32>>> = vec![None; frames.len()];
        let mut values: Vec<(u32, Vec<Vec<u32>>)> = Vec::new();
        for turn in told_turns(train, self.eos) {
            let Some((own, run)) = frames.stands(turn) else {
                continue;
            };
            let word = *word_of[own].get_or_insert_with(|| {
                let mut told = turn.to_vec();
                told.push(self.eos);
                let with = self.told_with(&told, reads);
                with.each.first().and_then(|words| words.first().copied())
            });
            let Some(word) = word else {
                continue;
            };
            let at = match values.iter().position(|(held, _)| *held == word) {
                Some(at) => at,
                None => {
                    values.push((word, Vec::new()));
                    values.len() - 1
                }
            };
            let (_, told) = &mut values[at];
            told.extend(marks.words(run).into_iter().map(<[u32]>::to_vec));
        }
        for (_, told) in &mut values {
            told.sort_unstable();
            told.dedup();
        }
        values.sort_unstable();
        values
    }
    /// The words a kin table is counted for ([`super::kin::Kin::count`]):
    /// the words ([`Asked::told_with`]) of every frame a kept turn reads,
    /// in token order.
    pub fn kin_words(&self, reads: &[bool]) -> Vec<u32> {
        let frames = self.frames();
        let kept = self.routes().len();
        if reads.len() != frames.len() * kept {
            return Vec::new();
        }
        let read = |frame: usize| (0..kept).any(|turn| reads[frame * kept + turn]);
        let together = |left: usize, right: usize| {
            left == right
                || (0..kept).any(|turn| reads[left * kept + turn] && reads[right * kept + turn])
        };
        let mut words = Vec::new();
        for own in (0..frames.len()).filter(|&frame| read(frame)) {
            let mut apart: Vec<u32> = (0..frames.len())
                .filter(|&frame| read(frame) && !together(own, frame))
                .flat_map(|frame| frames.head_sorted(frame).iter().copied())
                .collect();
            apart.sort_unstable();
            words.extend(
                (0..frames.len())
                    .filter(|&frame| together(own, frame))
                    .flat_map(|frame| frames.head_sorted(frame).iter().copied())
                    .filter(|token| apart.binary_search(token).is_err()),
            );
        }
        words.sort_unstable();
        words.dedup();
        words
    }
    /// The words of the kept turns a kin table may be counted for beside
    /// [`Asked::kin_words`]: a word of one token, as `marks` cut the kept
    /// turn it stands in, that only kept turns of one statement hold. Every
    /// kept turn that holds the token reads a frame, the frames they read
    /// are told together each with each, and the token stands in the head
    /// of no frame told apart from them: `where` of the questions of the
    /// home. It is the word [`super::route::Routes::asks`] counts for a
    /// told turn where every kept turn that holds it is placed there, read
    /// from the reader's own reads and no list of words. In token order.
    pub fn kin_asked(&self, reads: &[bool], marks: &super::kin::Marks) -> Vec<u32> {
        let frames = self.frames();
        let routes = self.routes();
        let kept = routes.len();
        if reads.len() != frames.len() * kept {
            return Vec::new();
        }
        let read = |frame: usize| (0..kept).any(|turn| reads[frame * kept + turn]);
        let together = |left: usize, right: usize| {
            left == right
                || (0..kept).any(|turn| reads[left * kept + turn] && reads[right * kept + turn])
        };
        let mut words: Vec<u32> = (0..kept)
            .flat_map(|turn| marks.words(routes.turn(turn)))
            .filter(|word| word.len() == 1)
            .map(|word| word[0])
            .collect();
        words.sort_unstable();
        words.dedup();
        words.retain(|token| {
            let holders: Vec<usize> = (0..kept)
                .filter(|&turn| routes.turn(turn).contains(token))
                .collect();
            let of =
                |turn: usize| (0..frames.len()).filter(move |&frame| reads[frame * kept + turn]);
            let own: Vec<usize> = holders.iter().flat_map(|&turn| of(turn)).collect();
            holders.iter().all(|&turn| of(turn).next().is_some())
                && own
                    .iter()
                    .all(|&left| own.iter().all(|&right| together(left, right)))
                && !(0..frames.len()).any(|frame| {
                    read(frame)
                        && own.iter().any(|&held| !together(held, frame))
                        && frames.head_sorted(frame).binary_search(token).is_ok()
                })
        });
        words
    }
    /// The bindings ([`Asked::bindings`]) and the reads they are chosen
    /// by ([`Asked::binding_reads`]), read once a limit and kept beside
    /// the reader.
    fn cotold(&self, ladder: &Ladder, limit: usize) -> Told {
        let known = self.cotold.kept.lock().ok();
        if let Some(told) = known.and_then(|held| held.get(&limit).cloned()) {
            return told;
        }
        let kept = self.routes().len();
        let run = self.binding_run();
        let reads: Vec<bool> = self
            .binding_asks()
            .iter()
            .map(|ask| {
                let (reply, under_form, trace) = self.reply_traced(ladder, ask, limit);
                let rows = under_form && trace.iter().all(|named| named != "ladder");
                rows && holds(&reply, &run)
            })
            .collect();
        let bindings = if reads.is_empty() {
            Vec::new()
        } else {
            self.bindings_by(&|frame, turn| reads[frame * kept + turn])
        };
        let told: Told = (Arc::new(bindings), Arc::new(reads));
        if let Ok(mut known) = self.cotold.kept.lock() {
            known.insert(limit, told.clone());
        }
        told
    }
    /// The prompt with every told turn read as the frame told with it that
    /// more kept turns read ([`Asked::bindings`]), and how many were.
    pub fn bound(&self, ladder: &Ladder, prompt: &[u32], limit: usize) -> (Vec<u32>, u32) {
        self.bound_with(prompt, &self.bindings(ladder, limit))
    }
    /// The prompt with its told turns read as [`Asked::reply_routed`] reads
    /// them: each as its nearest frame ([`super::route::Frames::route`]),
    /// then as the frame told with it ([`Asked::bound`]); with how many of
    /// each were.
    pub fn told_read(&self, ladder: &Ladder, prompt: &[u32], limit: usize) -> (Vec<u32>, u32, u32) {
        let (prompt, told) = self.frames().route(prompt);
        let (prompt, bound) = self.bound(ladder, &prompt, limit);
        (prompt, told, bound)
    }
}

#[cfg(test)]
mod tests {
    use super::{chosen, holds, told_turns};

    /// Shared tokens that stand for a frame of another tail.
    const BARRED: u32 = u32::MAX;

    /// Which kept turns read each frame, a row a frame.
    fn pick(own: usize, table: &[&[u8]], shared: &[u32]) -> Option<usize> {
        let kept = table[0].len();
        chosen(
            own,
            table.len(),
            kept,
            &|frame, turn| table[frame][turn] == 1,
            &|frame| shared[frame],
            &|frame| shared[frame] != BARRED,
        )
    }

    #[test]
    fn a_turn_is_read_as_the_frame_more_kept_turns_read() {
        // Frame 0 is read by two of the turns that read frame 1.
        let table: [&[u8]; 3] = [&[1, 1, 0, 0, 0], &[1, 1, 1, 1, 0], &[0, 0, 0, 0, 1]];
        assert_eq!(pick(0, &table, &[0, 0, 0]), Some(1));
        // The frame every one of them reads is left as it stands.
        assert_eq!(pick(1, &table, &[0, 0, 0]), None);
    }

    #[test]
    fn frames_no_kept_turn_reads_both_are_not_told_together() {
        // Frame 1 is read by more turns and by none that reads frame 0.
        let apart: [&[u8]; 2] = [&[1, 0, 0, 0], &[0, 1, 1, 1]];
        assert_eq!(pick(0, &apart, &[0, 0]), None);
        // One turn reads both, and another reads frame 0 alone.
        let across: [&[u8]; 2] = [&[1, 1, 0, 0], &[0, 1, 1, 1]];
        assert_eq!(pick(0, &across, &[0, 0]), None);
        // A frame no kept turn reads is told with nothing.
        let unread: [&[u8]; 2] = [&[0, 0, 0, 0], &[1, 1, 1, 1]];
        assert_eq!(pick(0, &unread, &[0, 0]), None);
        // Frames the same turns read are both left.
        let level: [&[u8]; 2] = [&[1, 1, 0, 0], &[1, 1, 0, 0]];
        assert_eq!(pick(0, &level, &[0, 0]), None);
    }

    #[test]
    fn of_frames_as_many_read_the_nearer_head_then_the_earlier() {
        let table: [&[u8]; 4] = [&[1, 0, 0], &[1, 1, 0], &[1, 1, 0], &[1, 1, 1]];
        // Most kept turns first.
        assert_eq!(pick(0, &table, &[0, 9, 9, 0]), Some(3));
        let level: [&[u8]; 3] = [&[1, 0, 0], &[1, 1, 0], &[1, 0, 1]];
        assert_eq!(pick(0, &level, &[0, 1, 2]), Some(2));
        assert_eq!(pick(0, &level, &[0, 2, 2]), Some(1));
        // A frame of another tail stands for no turn of this one.
        assert_eq!(pick(0, &level, &[0, BARRED, 2]), Some(2));
        assert_eq!(pick(0, &level, &[0, BARRED, BARRED]), None);
    }

    #[test]
    fn a_reply_holds_a_run_whole_or_not_at_all() {
        assert!(holds(&[7, 3, 4, 9], &[3, 4]));
        assert!(!holds(&[7, 3, 9, 4], &[3, 4]));
        assert!(!holds(&[3], &[3, 4]));
        assert!(!holds(&[3, 4], &[]));
        assert_eq!(
            told_turns(&[5, 6, 1, 7, 1, 8], 1),
            vec![&[5, 6][..], &[7][..]]
        );
    }
}
