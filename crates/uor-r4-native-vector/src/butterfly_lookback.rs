//! Conversation look-back for the `UORBFY04` family.
//!
//! At each token the read finds the longest ending of the conversation so far (four, three or
//! two tokens) that also occurred earlier, takes its latest earlier occurrence, and returns the
//! token that followed it there. It is an exact integer table lookup with no learned state:
//! the trainer, the evaluators and the serving session all call the same code, so the read a
//! model was trained on is the read it is served with.

use std::collections::HashMap;

/// Shortest matched ending, in tokens.
pub const LOOKBACK_MIN_ORDER: usize = 2;
/// Longest matched ending, in tokens.
pub const LOOKBACK_MAX_ORDER: usize = 4;
/// One block of table rows per matched length.
pub const LOOKBACK_BUCKETS: usize = LOOKBACK_MAX_ORDER - LOOKBACK_MIN_ORDER + 1;
/// Row value meaning "nothing earlier matches".
pub const LOOKBACK_NO_ROW: u16 = u16::MAX;
/// Start-of-conversation token. Observing it clears the history first.
pub const LOOKBACK_BOS: u16 = 0;

/// One read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LookbackRead {
    /// Token that followed the matched ending at its latest earlier occurrence.
    pub token: u16,
    /// Length of the matched ending, `LOOKBACK_MIN_ORDER..=LOOKBACK_MAX_ORDER`.
    pub order: u8,
    /// Where `token` sits in the conversation, counted from its first token.
    pub source: u32,
}

/// The conversation so far and, for each matched length, where each ending was last followed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConversationLookback {
    history: Vec<u16>,
    followers: [HashMap<u64, u32>; LOOKBACK_BUCKETS],
}

fn pack(tokens: &[u16]) -> u64 {
    tokens
        .iter()
        .fold(0u64, |key, &t| (key << 16) | u64::from(t))
}

impl ConversationLookback {
    /// An empty conversation.
    pub fn new() -> Self {
        Self::default()
    }

    /// Forget the conversation.
    pub fn reset(&mut self) {
        self.history.clear();
        for map in &mut self.followers {
            map.clear();
        }
    }

    /// Tokens observed since the last reset.
    pub fn len(&self) -> usize {
        self.history.len()
    }

    /// Whether nothing has been observed since the last reset.
    pub fn is_empty(&self) -> bool {
        self.history.is_empty()
    }

    /// Record `token` and return the read for the position after it.
    pub fn observe(&mut self, token: u16) -> Option<LookbackRead> {
        if token == LOOKBACK_BOS {
            self.reset();
        }
        let idx = self.history.len();
        for order in LOOKBACK_MIN_ORDER..=LOOKBACK_MAX_ORDER {
            if idx >= order {
                let key = pack(&self.history[idx - order..idx]);
                self.followers[order - LOOKBACK_MIN_ORDER].insert(key, idx as u32);
            }
        }
        self.history.push(token);
        let len = self.history.len();
        for order in (LOOKBACK_MIN_ORDER..=LOOKBACK_MAX_ORDER).rev() {
            if len < order {
                continue;
            }
            let key = pack(&self.history[len - order..len]);
            if let Some(&source) = self.followers[order - LOOKBACK_MIN_ORDER].get(&key) {
                return Some(LookbackRead {
                    token: self.history[source as usize],
                    order: order as u8,
                    source,
                });
            }
        }
        None
    }
}

/// Rows in the look-back table of a model with `vocab` tokens.
pub const fn lookback_table_rows(vocab: usize) -> usize {
    LOOKBACK_BUCKETS * vocab
}

/// Table row for a read: block `order - LOOKBACK_MIN_ORDER`, row `token` inside it.
/// A read whose token is outside `vocab`, or no read, gives `LOOKBACK_NO_ROW`.
pub fn lookback_row(read: Option<LookbackRead>, vocab: usize) -> u16 {
    match read {
        Some(r)
            if usize::from(r.token) < vocab
                && lookback_table_rows(vocab) < usize::from(LOOKBACK_NO_ROW) =>
        {
            let bucket = usize::from(r.order) - LOOKBACK_MIN_ORDER;
            (bucket * vocab + usize::from(r.token)) as u16
        }
        _ => LOOKBACK_NO_ROW,
    }
}

/// Table rows for a whole token stream. The history restarts at every `LOOKBACK_BOS`, so a
/// row never depends on an earlier conversation or on how the stream is later cut into batches.
pub fn lookback_rows_for_stream(tokens: &[u16], vocab: usize) -> Vec<u16> {
    let mut look = ConversationLookback::new();
    tokens
        .iter()
        .map(|&t| lookback_row(look.observe(t), vocab))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reads(tokens: &[u16]) -> Vec<Option<(u16, u8)>> {
        let mut look = ConversationLookback::new();
        tokens
            .iter()
            .map(|&t| look.observe(t).map(|r| (r.token, r.order)))
            .collect()
    }

    #[test]
    fn nothing_is_read_before_an_ending_repeats() {
        assert!(reads(&[0, 5, 6, 7, 8, 9]).iter().all(Option::is_none));
    }

    #[test]
    fn a_told_fact_is_read_back_token_by_token() {
        // "job is A B ." ... "job is" -> A, then "is A" -> B, then the longer endings.
        let (job, is, a, b, dot, what) = (10u16, 11, 12, 13, 14, 15);
        let got = reads(&[0, job, is, a, b, dot, what, job, is, a, b]);
        assert_eq!(got[8], Some((a, 2)));
        assert_eq!(got[9], Some((b, 3)));
        assert_eq!(got[10], Some((dot, 4)));
    }

    #[test]
    fn the_latest_occurrence_wins() {
        let (x, y) = (20u16, 21);
        // "x y 30 ... x y 31 ... x y" reads 31, the follower of the later occurrence.
        let got = reads(&[0, x, y, 30, 40, x, y, 31, 41, x, y]);
        assert_eq!(got[10], Some((31, 2)));
    }

    #[test]
    fn the_longest_ending_wins_over_a_later_shorter_one() {
        // Four-token ending "1 2 3 4" was followed by 50; the later "3 4" alone by 60.
        let got = reads(&[0, 1, 2, 3, 4, 50, 9, 3, 4, 60, 1, 2, 3, 4]);
        assert_eq!(got[13], Some((50, 4)));
    }

    #[test]
    fn a_repeated_token_reads_itself() {
        let got = reads(&[0, 7, 7, 7, 7]);
        assert_eq!(got[3], Some((7, 2)));
        assert_eq!(got[4], Some((7, 3)));
    }

    #[test]
    fn a_new_conversation_forgets_the_last_one() {
        let got = reads(&[0, 1, 2, 3, 0, 1, 2]);
        assert_eq!(got[6], None);
        let mut look = ConversationLookback::new();
        for t in [0u16, 1, 2, 3] {
            look.observe(t);
        }
        assert_eq!(look.len(), 4);
        look.observe(LOOKBACK_BOS);
        assert_eq!(look.len(), 1);
    }

    #[test]
    fn the_source_points_at_the_copied_token() {
        let mut look = ConversationLookback::new();
        let tokens = [0u16, 10, 11, 12, 13, 10, 11];
        let mut last = None;
        for &t in &tokens {
            last = look.observe(t);
        }
        let r = last.expect("ending 10 11 occurred earlier");
        assert_eq!((r.token, r.order, r.source), (12, 2, 3));
        assert_eq!(tokens[r.source as usize], r.token);
    }

    #[test]
    fn rows_are_one_block_per_matched_length() {
        let vocab = 4096usize;
        assert_eq!(lookback_table_rows(vocab), 3 * 4096);
        let read = |order: u8| Some(LookbackRead { token: 5, order, source: 0 });
        assert_eq!(lookback_row(read(2), vocab), 5);
        assert_eq!(lookback_row(read(3), vocab), 4096 + 5);
        assert_eq!(lookback_row(read(4), vocab), 2 * 4096 + 5);
        assert_eq!(lookback_row(None, vocab), LOOKBACK_NO_ROW);
        let outside = Some(LookbackRead { token: 5000, order: 2, source: 0 });
        assert_eq!(lookback_row(outside, vocab), LOOKBACK_NO_ROW);
        // A vocabulary too large for a 16-bit row gives no row instead of a wrapped one.
        assert_eq!(lookback_row(read(2), 30_000), LOOKBACK_NO_ROW);
    }

    #[test]
    fn an_end_of_reply_token_does_not_start_a_new_conversation() {
        // A chat prefix holds end-of-reply tokens (id 1) between the turns of one conversation.
        // Only a start token (id 0) forgets: `5 6` was followed by the end token the first time.
        let mut look = ConversationLookback::new();
        let reads: Vec<Option<LookbackRead>> =
            [0u16, 5, 6, 1, 5, 6].iter().map(|&t| look.observe(t)).collect();
        assert!(reads[..5].iter().all(Option::is_none));
        assert_eq!(reads[5], Some(LookbackRead { token: 1, order: 2, source: 3 }));
    }

    #[test]
    fn stream_rows_equal_step_by_step_rows_and_ignore_what_came_before_a_start() {
        let tail = [0u16, 1, 2, 3, 1, 2, 3, 1, 2];
        let alone = lookback_rows_for_stream(&tail, 64);
        let mut joined = vec![0u16, 9, 1, 2, 8, 1, 2];
        joined.extend_from_slice(&tail);
        let together = lookback_rows_for_stream(&joined, 64);
        assert_eq!(&together[7..], &alone[..]);
        let mut look = ConversationLookback::new();
        let stepped: Vec<u16> = tail.iter().map(|&t| lookback_row(look.observe(t), 64)).collect();
        assert_eq!(stepped, alone);
        assert!(alone.iter().any(|&r| r != LOOKBACK_NO_ROW));
    }
}
