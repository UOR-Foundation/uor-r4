//! The routed read ([`Asked::reply_routed`]) made a batch of prompts at a
//! time, by whatever reads a batch: the CUDA read kernel one thread a
//! prompt, or the host reader.
//!
//! Three steps. The told turns of every prompt are read as their nearest
//! frames. One batch then reads every prompt as given and, for the told
//! turns of every prompt whose asked turn may be routed, every kept turn in
//! the asked turn's place. From those replies each kept turn is placed and
//! the asked turn's route chosen, by the choice the host makes
//! ([`Asked::routed_by`]). A second batch reads the prompts that were
//! routed. Last, a reply to a turn whose told turn is not told is left
//! unread ([`Asked::untold`]), by the reads that bind the frames.
use super::{route, Asked};
use crate::Result;

/// What named the first id of a reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum First {
    /// A held row, in a pass that reads no row kept for an empty read, or
    /// a row that is not one of those.
    Row,
    /// A row kept for an empty read: whether another row answers the place
    /// in the first pass is not told by this read.
    EmptyRow,
    /// No held row: the ladder, nothing, or a prompt with no kept form.
    Other,
}

/// What a batch read tells of one prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen<'a> {
    pub reply: &'a [u32],
    pub first: First,
    /// The reader read every place: it did not stop where only the host
    /// reads on.
    pub whole: bool,
    /// Held rows alone named every token of the reply.
    pub rows: bool,
    /// A kept form met the prompt. Where none does the reply is left
    /// unread ([`route::Way::unread`]): the batch reader stops there and
    /// the host would read on from the ladder alone.
    pub formed: bool,
}

/// A batch of prompts read by routes.
#[derive(Debug, Clone)]
pub struct Batch<T> {
    /// The prompt each reply was read after, one a prompt given.
    pub prompts: Vec<Vec<u32>>,
    /// The reply to each prompt: the EOS alone where it was left unread
    /// ([`route::Way::unread`]), and what was read where it was not.
    pub replies: Vec<Vec<u32>>,
    /// The read of each prompt.
    pub reads: Vec<T>,
    pub ways: Vec<route::Way>,
    /// Prompts read to place the kept turns.
    pub placing: usize,
    /// Prompts read to bind the told turns.
    pub binding: usize,
    /// Prompts read again after their asked turn was routed.
    pub routed: usize,
    /// Prompts whose first place the host looked up, the batch read not
    /// telling ([`First::EmptyRow`]).
    pub looked_up: usize,
}

/// A reader of a batch of prompts, one read per prompt.
pub type ReadBatch<'r, T> = dyn FnMut(&[&[u32]]) -> Result<Vec<T>> + 'r;

/// Every prompt read by routes, `read` reading a batch of prompts and
/// `seen` telling what a read holds.
pub fn routed<T: Clone>(
    asked: &Asked,
    prompts: &[&[u32]],
    read: &mut ReadBatch<'_, T>,
    seen: &dyn Fn(&T) -> Seen<'_>,
) -> Result<Batch<T>> {
    let routes = asked.routes();
    let framed: Vec<(Vec<u32>, u32)> = prompts
        .iter()
        .map(|prompt| asked.route_told(prompt))
        .collect();
    // The frames bound ([`Asked::bindings`]) and which kept turn reads
    // which frame ([`Asked::binding_reads`]): one batch reads every kept
    // turn after the binding run told in every frame. A told turn that
    // stands as a frame is bound by them, and a reply to a kept turn is
    // left unread by them ([`Asked::untold`]).
    let binding = if framed.is_empty() {
        Vec::new()
    } else {
        asked.binding_asks()
    };
    let mut bindings: Vec<Option<usize>> = Vec::new();
    let mut binding_reads: Vec<bool> = Vec::new();
    if !binding.is_empty() {
        let asks: Vec<&[u32]> = binding.iter().map(Vec::as_slice).collect();
        let reads = read(&asks)?;
        if reads.len() != asks.len() {
            return Err(crate::Error::Invalid(
                "a batch read gave another count of reads".into(),
            ));
        }
        if reads.iter().any(|read| !seen(read).whole) {
            return Err(crate::Error::Invalid(
                "a kept turn was not read whole by the batch reader".into(),
            ));
        }
        let run = asked.binding_run();
        binding_reads = reads
            .iter()
            .map(|read| {
                let read = seen(read);
                read.rows && super::cotold::holds(read.reply, &run)
            })
            .collect();
        bindings = asked.bindings_by(&|frame, kept| binding_reads[frame * routes.len() + kept]);
    }
    let framed: Vec<(Vec<u32>, u32, u32)> = framed
        .iter()
        .map(|(prompt, told)| {
            let (prompt, bound) = asked.bound_with(prompt, &bindings);
            (prompt, *told, bound)
        })
        .collect();
    // The told turns to place the kept turns after, each once.
    let mut tolds: Vec<&[u32]> = framed
        .iter()
        .filter_map(|(prompt, _, _)| asked.routable(prompt))
        .map(|(told, _)| told)
        .collect();
    tolds.sort_unstable();
    tolds.dedup();
    let placing: Vec<Vec<u32>> = tolds
        .iter()
        .flat_map(|told| {
            (0..routes.len()).map(|kept| {
                let mut prompt = told.to_vec();
                prompt.extend(routes.turn(kept));
                prompt
            })
        })
        .collect();
    let first: Vec<&[u32]> = framed
        .iter()
        .map(|(prompt, _, _)| prompt.as_slice())
        .chain(placing.iter().map(Vec::as_slice))
        .collect();
    let mut reads = read(&first)?;
    if reads.len() != first.len() {
        return Err(crate::Error::Invalid(
            "a batch read gave another count of reads".into(),
        ));
    }
    let placed = reads.split_off(framed.len());
    if placed.iter().any(|read| !seen(read).whole) {
        return Err(crate::Error::Invalid(
            "a kept turn was not read whole by the batch reader".into(),
        ));
    }

    let mut looked_up = 0;
    let mut finals: Vec<Vec<u32>> = Vec::with_capacity(framed.len());
    let mut ways = Vec::with_capacity(framed.len());
    let mut again = Vec::new();
    let mut unplaced = vec![false; framed.len()];
    for (index, (prompt, told_frames, told_bound)) in framed.iter().enumerate() {
        let answered = match seen(&reads[index]).first {
            First::Row => true,
            First::Other => false,
            First::EmptyRow => {
                looked_up += 1;
                asked.first_answered(prompt)
            }
        };
        let mut none_placed = true;
        let how = (!answered)
            .then(|| asked.routable(prompt))
            .flatten()
            .and_then(|(told, turn)| {
                let at = tolds.binary_search(&told).ok()? * routes.len();
                let place = |kept: usize| asked.placed_at(told, seen(&placed[at + kept]).reply);
                let any = || (0..routes.len()).any(|kept| place(kept).is_some());
                none_placed = !any();
                let with = asked.told_with_kin(told, &binding_reads, turn);
                let how = asked.routed_by(turn, &asked.told_names(told), &with, &place, &any)?;
                let mut tokens = told.to_vec();
                tokens.extend(routes.turn(how.turn));
                Some((tokens, how))
            });
        // No route though a kept turn is placed ([`Asked::routed_or`]).
        unplaced[index] = how.is_none() && !none_placed;
        ways.push(route::Way {
            told: *told_frames,
            bound: *told_bound,
            asked: how.as_ref().map(|(_, how)| *how),
            unread: false,
        });
        match how {
            Some((tokens, _)) => {
                again.push(index);
                finals.push(tokens);
            }
            None => finals.push(prompt.clone()),
        }
    }
    let second: Vec<&[u32]> = again
        .iter()
        .map(|&index| finals[index].as_slice())
        .collect();
    if !second.is_empty() {
        let routed = read(&second)?;
        if routed.len() != second.len() {
            return Err(crate::Error::Invalid(
                "a batch read gave another count of reads".into(),
            ));
        }
        for (&index, read) in again.iter().zip(routed) {
            reads[index] = read;
        }
    }
    // A reply to a turn whose told turn is not told is left unread, and a
    // reply to a prompt no kept form meets.
    let mut replies = Vec::with_capacity(reads.len());
    for (index, read) in reads.iter().enumerate() {
        let reply = seen(read).reply;
        let unread = !seen(read).formed
            || (!binding_reads.is_empty()
                && asked.untold(&finals[index], reply, &|frame, kept| {
                    binding_reads[frame * routes.len() + kept]
                }))
            || (unplaced[index] && asked.unplaced_untold(&finals[index], reply));
        ways[index].unread = unread;
        replies.push(if unread {
            vec![asked.eos()]
        } else {
            reply.to_vec()
        });
    }
    Ok(Batch {
        prompts: finals,
        replies,
        reads,
        ways,
        placing: placing.len(),
        binding: binding.len(),
        routed: again.len(),
        looked_up,
    })
}

/// A prompt read by the host reader: the reply and its step words
/// ([`super::STEP_WORDS`] a reply id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostRead {
    pub reply: Vec<u32>,
    pub words: Vec<u32>,
    /// A kept form met the prompt.
    pub formed: bool,
}

impl HostRead {
    /// `prompt` read by `reader`. Where the reply is empty its words do
    /// not tell whether a form met the prompt, and the reader is asked.
    pub fn of(reader: &super::saved::Reader, prompt: &[u32], limit: usize) -> Self {
        let (reply, words, _) = reader.asked.reply_words(&reader.ladder, prompt, limit);
        let formed = match words.first() {
            Some(&kind) => kind != 3,
            None => {
                let (_, formed) = reader.asked.reply(&reader.ladder, prompt, limit);
                formed
            }
        };
        Self {
            reply,
            words,
            formed,
        }
    }
    /// What the read tells, from the words of its first step: the kind
    /// (2 the ladder, 3 no form) and whether the row was one kept for an
    /// empty read.
    pub fn seen(&self) -> Seen<'_> {
        let first = match self.words.first() {
            None | Some(2 | 3) => First::Other,
            Some(_) if self.words[4] == 1 => First::EmptyRow,
            Some(_) => First::Row,
        };
        Seen {
            reply: &self.reply,
            first,
            whole: true,
            rows: self.words.chunks(super::STEP_WORDS).all(|step| step[0] < 2),
            formed: self.formed,
        }
    }
}

/// [`routed`] by the host reader, a prompt at a time.
pub fn host(
    reader: &super::saved::Reader,
    prompts: &[&[u32]],
    limit: usize,
) -> Result<Batch<HostRead>> {
    let mut read = |batch: &[&[u32]]| {
        Ok(batch
            .iter()
            .map(|prompt| HostRead::of(reader, prompt, limit))
            .collect())
    };
    routed(&reader.asked, prompts, &mut read, &HostRead::seen)
}
