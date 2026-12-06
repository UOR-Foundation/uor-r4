//! Session rows: the candidate set a copy read may pick from, kept as a streaming state.
//!
//! Fed a conversation's token ids one at a time, [`SessionRows`] yields after each token at most
//! `k * w` earlier positions. It is the in-model form of the claude-509 census rule
//! (`docs/loop/tasks/m2-train-grounded-replies/claude-509/census/src/lib.rs`: `repeat_events_seg`,
//! `anchors_from`, `candidates`), extended to multi-message conversations:
//!
//! * Message content is the tokens after a complete user marker up to the start of the next
//!   marker. Marker tokens, reply tokens and tokens before the first user marker are not content.
//! * A repeat event at content position t is the longest run (1..=`max_run` content tokens of one
//!   user message) ending at t that also ended earlier wholly inside some user message's content;
//!   p is the latest such earlier end, its surprisal the sum of the run's table values.
//! * Only events after the latest `sentence_end` of the current user message may be anchors; the
//!   anchors are the `k` best by surprisal (ties to the later t) at or above `theta`, one per p.
//! * Candidates are p+1..=p+w of each anchor, clipped to the current position, sorted, unique.
//!   They are frozen when the assistant marker completes, cleared when the next user marker
//!   completes, and everything (including the memory of earlier messages) is cleared on `bos`.
//!
//! A token that may still turn out to be the start of a marker is held in a pending buffer (at
//! most one marker length minus one) and committed as content only once it cannot be; an event
//! at such a token therefore appears one or more steps late, never at a marker token.
//!
//! Integer only; no learned state.

use std::collections::HashMap;
use std::fmt;

/// Fraction bits of the surprisal scale: values are `-log2` times `2^SURPRISAL_SCALE_BITS`.
pub const SURPRISAL_SCALE_BITS: u32 = 20;
/// Longest run the packed 128-bit run key can hold (8 tokens of 16 bits).
pub const SESSION_ROWS_MAX_RUN_LIMIT: usize = 8;

/// Typed failures of the session-row state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionRowsError {
    /// Unigram counts sum to zero.
    ZeroCounts,
    /// Unigram counts overflow `u64` when summed.
    CountsOverflow,
    /// The surprisal table is empty or longer than the `u16` id space.
    TableLength(usize),
    /// `max_run` is outside `1..=SESSION_ROWS_MAX_RUN_LIMIT`.
    MaxRun(usize),
    /// A marker is empty, or the user and assistant markers are equal.
    Marker,
    /// A configured or observed token id is not below the table length.
    TokenOutOfRange { token: u16, vocab: usize },
    /// The stream since the last `bos` exceeds the `u32` position range.
    PositionOverflow,
}

impl fmt::Display for SessionRowsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCounts => f.write_str("unigram counts sum to zero"),
            Self::CountsOverflow => f.write_str("unigram total overflows u64"),
            Self::TableLength(n) => write!(f, "surprisal table length {n} is not in 1..=65536"),
            Self::MaxRun(n) => write!(f, "max_run {n} is not in 1..={SESSION_ROWS_MAX_RUN_LIMIT}"),
            Self::Marker => f.write_str("markers must be non-empty and distinct"),
            Self::TokenOutOfRange { token, vocab } => {
                write!(f, "token {token} is not below the table length {vocab}")
            }
            Self::PositionOverflow => f.write_str("stream position overflows u32"),
        }
    }
}

impl std::error::Error for SessionRowsError {}

/// `floor(2^20 * log2(num / den))` for `num >= den >= 1`: the integer part by bit length, the 20
/// fraction bits by repeated squaring of a 62-fraction-bit fixed-point mantissa (census port).
fn log2_ratio_scaled(num: u64, den: u64) -> u64 {
    const F: u32 = 62;
    let (n128, d128) = (u128::from(num), u128::from(den));
    let mut ip = 0u32;
    while (d128 << (ip + 1)) <= n128 {
        ip += 1;
    }
    let mut x: u128 = (n128 << F) / (d128 << ip); // in [2^62, 2^63)
    let mut r: u64 = u64::from(ip) << SURPRISAL_SCALE_BITS;
    for bit in (0..SURPRISAL_SCALE_BITS).rev() {
        x = (x * x) >> F;
        if x >= (2u128 << F) {
            x >>= 1;
            r |= 1u64 << bit;
        }
    }
    r
}

/// Surprisal table from unigram counts: `floor(2^20 * -log2(count / total))`; a never-seen token
/// gets the count-1 value (census `surprisal_table`).
pub fn surprisal_table(counts: &[u64]) -> Result<Vec<u64>, SessionRowsError> {
    let total = counts
        .iter()
        .try_fold(0u64, |a, &c| a.checked_add(c))
        .ok_or(SessionRowsError::CountsOverflow)?;
    if total == 0 {
        return Err(SessionRowsError::ZeroCounts);
    }
    Ok(counts
        .iter()
        .map(|&c| log2_ratio_scaled(total, c.max(1)))
        .collect())
}

/// Configuration of [`SessionRows`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionRowsConfig {
    /// Least anchor surprisal, 2^20-scaled.
    pub theta: u64,
    /// Anchors kept.
    pub k: usize,
    /// Candidate positions after each anchor's p.
    pub w: usize,
    /// Longest repeat run, in tokens.
    pub max_run: usize,
    /// Per-token surprisal, 2^20-scaled; its length is the vocabulary size.
    pub table: Vec<u64>,
    /// Full-stop token id.
    pub sentence_end: u16,
    /// Tokens that open a user message.
    pub user_marker: Vec<u16>,
    /// Tokens that open an assistant message.
    pub assistant_marker: Vec<u16>,
    /// Start-of-conversation token; observing it resets everything.
    pub bos: u16,
}

impl SessionRowsConfig {
    /// The defaults of the unit's ORDER (`theta` 18 bits, `k` 4, `w` 8, `max_run` 8, `bos` 0).
    pub fn new(
        table: Vec<u64>,
        sentence_end: u16,
        user_marker: Vec<u16>,
        assistant_marker: Vec<u16>,
    ) -> Self {
        Self {
            theta: 18 << SURPRISAL_SCALE_BITS,
            k: 4,
            w: 8,
            max_run: 8,
            table,
            sentence_end,
            user_marker,
            assistant_marker,
            bos: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Anchor {
    t: u32,
    p: u32,
    surprisal: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    /// Before the first user marker of the conversation.
    Preamble,
    /// Reading a user message's content.
    User,
    /// After the assistant marker: the candidate set is frozen.
    Reply,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Marker {
    User,
    Assistant,
}

/// Streaming candidate-set state for one conversation at a time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionRows {
    cfg: SessionRowsConfig,
    /// Position the next observed token takes.
    next_pos: u32,
    phase: Phase,
    /// Tokens (with positions) that are still a proper prefix of some marker.
    pending: Vec<(u16, u32)>,
    /// Content tokens of the current user message, the last `max_run` of them.
    recent: Vec<u16>,
    /// Content tokens of the current user message so far (the run may not cross its start).
    cont: usize,
    /// For each run length, the latest content position each run ended at.
    last_end: Vec<HashMap<u128, u32>>,
    /// Current anchors: the best eligible event of each of the top-k distinct p.
    anchors: Vec<Anchor>,
    /// The candidate set returned by the last `observe`.
    out: Vec<u32>,
}

fn pack(tokens: &[u16]) -> u128 {
    tokens
        .iter()
        .fold(0u128, |key, &t| (key << 16) | u128::from(t))
}

/// Higher rank first: greater surprisal, then later t (census `anchors_from` order).
fn outranks(a: &Anchor, b: &Anchor) -> bool {
    (a.surprisal, a.t) > (b.surprisal, b.t)
}

impl SessionRows {
    /// A fresh state; rejects a configuration the state cannot run.
    pub fn new(cfg: SessionRowsConfig) -> Result<Self, SessionRowsError> {
        let vocab = cfg.table.len();
        if vocab == 0 || vocab > usize::from(u16::MAX) + 1 {
            return Err(SessionRowsError::TableLength(vocab));
        }
        if cfg.max_run == 0 || cfg.max_run > SESSION_ROWS_MAX_RUN_LIMIT {
            return Err(SessionRowsError::MaxRun(cfg.max_run));
        }
        if cfg.user_marker.is_empty()
            || cfg.assistant_marker.is_empty()
            || cfg.user_marker == cfg.assistant_marker
        {
            return Err(SessionRowsError::Marker);
        }
        let configured = [cfg.sentence_end, cfg.bos];
        for &token in configured
            .iter()
            .chain(&cfg.user_marker)
            .chain(&cfg.assistant_marker)
        {
            if usize::from(token) >= vocab {
                return Err(SessionRowsError::TokenOutOfRange { token, vocab });
            }
        }
        let last_end = (0..cfg.max_run).map(|_| HashMap::new()).collect();
        Ok(Self {
            cfg,
            next_pos: 0,
            phase: Phase::Preamble,
            pending: Vec::new(),
            recent: Vec::new(),
            cont: 0,
            last_end,
            anchors: Vec::new(),
            out: Vec::new(),
        })
    }

    /// The configuration in use.
    pub fn config(&self) -> &SessionRowsConfig {
        &self.cfg
    }

    /// Forget the conversation; the next observed token takes position 0.
    pub fn reset(&mut self) {
        self.next_pos = 0;
        self.phase = Phase::Preamble;
        self.pending.clear();
        self.recent.clear();
        self.cont = 0;
        for map in &mut self.last_end {
            map.clear();
        }
        self.anchors.clear();
        self.out.clear();
    }

    /// Observe one token; returns the candidate positions for predicting the next token.
    pub fn observe(&mut self, token: u16) -> Result<&[u32], SessionRowsError> {
        let vocab = self.cfg.table.len();
        if usize::from(token) >= vocab {
            return Err(SessionRowsError::TokenOutOfRange { token, vocab });
        }
        if token == self.cfg.bos {
            self.reset();
            self.next_pos = 1; // bos itself is position 0
            return Ok(&self.out);
        }
        let pos = self.next_pos;
        self.next_pos = pos
            .checked_add(1)
            .ok_or(SessionRowsError::PositionOverflow)?;
        self.pending.push((token, pos));
        if let Some((marker, len)) = self.completed_marker() {
            let content_len = self.pending.len() - len;
            for i in 0..content_len {
                let (t, p) = self.pending[i];
                self.commit(t, p);
            }
            self.pending.clear();
            self.on_marker(marker, pos);
        } else {
            // Commit leading tokens until the rest is a proper prefix of some marker (or empty).
            let mut drop = 0;
            while drop < self.pending.len() && !self.is_marker_prefix(&self.pending[drop..]) {
                let (t, p) = self.pending[drop];
                self.commit(t, p);
                drop += 1;
            }
            self.pending.drain(..drop);
        }
        if self.phase == Phase::User {
            self.refresh_out(pos);
        }
        Ok(&self.out)
    }

    /// A marker that is a suffix of the pending buffer, with its length (user marker first).
    fn completed_marker(&self) -> Option<(Marker, usize)> {
        let ids: Vec<u16> = self.pending.iter().map(|&(t, _)| t).collect();
        [
            (Marker::User, &self.cfg.user_marker),
            (Marker::Assistant, &self.cfg.assistant_marker),
        ]
        .into_iter()
        .find(|(_, m)| ids.ends_with(m))
        .map(|(kind, m)| (kind, m.len()))
    }

    fn is_marker_prefix(&self, buf: &[(u16, u32)]) -> bool {
        [&self.cfg.user_marker, &self.cfg.assistant_marker]
            .into_iter()
            .any(|m| buf.len() < m.len() && buf.iter().zip(m.iter()).all(|(&(t, _), &x)| t == x))
    }

    fn on_marker(&mut self, marker: Marker, pos: u32) {
        match marker {
            Marker::User => {
                self.phase = Phase::User;
                self.recent.clear();
                self.cont = 0;
                self.anchors.clear();
                self.out.clear();
            }
            Marker::Assistant => {
                if self.phase == Phase::User {
                    self.refresh_out(pos);
                    self.phase = Phase::Reply;
                }
                // An assistant marker outside a user message changes nothing.
            }
        }
    }

    /// One committed content token (a token now known not to be part of a marker).
    fn commit(&mut self, token: u16, t: u32) {
        if self.phase != Phase::User {
            return;
        }
        let max_run = self.cfg.max_run;
        if self.recent.len() == max_run {
            self.recent.remove(0);
        }
        self.recent.push(token);
        self.cont += 1;
        let maxl = max_run.min(self.cont);
        let n = self.recent.len();
        let mut event = None;
        for len in (1..=maxl).rev() {
            let run = &self.recent[n - len..];
            if let Some(&p) = self.last_end[len - 1].get(&pack(run)) {
                let surprisal = run.iter().fold(0u64, |a, &x| {
                    a.saturating_add(self.cfg.table[usize::from(x)])
                });
                event = Some(Anchor { t, p, surprisal });
                break;
            }
        }
        for len in 1..=maxl {
            self.last_end[len - 1].insert(pack(&self.recent[n - len..]), t);
        }
        if token == self.cfg.sentence_end {
            // A new sentence starts: earlier events stop being eligible, this one never was.
            self.anchors.clear();
        } else if let Some(e) = event {
            if e.surprisal >= self.cfg.theta {
                self.admit(e);
            }
        }
    }

    /// Keep `anchors` equal to the top-k (by surprisal, then t) of the best event of each p.
    fn admit(&mut self, e: Anchor) {
        if let Some(held) = self.anchors.iter_mut().find(|a| a.p == e.p) {
            if outranks(&e, held) {
                *held = e;
            }
        } else if self.anchors.len() < self.cfg.k {
            self.anchors.push(e);
        } else if let Some(worst) = self
            .anchors
            .iter_mut()
            .min_by(|a, b| (a.surprisal, a.t).cmp(&(b.surprisal, b.t)))
        {
            if outranks(&e, worst) {
                *worst = e;
            }
        }
    }

    fn refresh_out(&mut self, tr: u32) {
        let w = u32::try_from(self.cfg.w).unwrap_or(u32::MAX);
        self.out.clear();
        for a in &self.anchors {
            let last = a.p.saturating_add(w).min(tr);
            self.out.extend(a.p + 1..=last);
        }
        self.out.sort_unstable();
        self.out.dedup();
    }
}

/// The candidate set after each token of `ids`, from a fresh state.
pub fn candidates_for_stream(
    cfg: &SessionRowsConfig,
    ids: &[u16],
) -> Result<Vec<Vec<u32>>, SessionRowsError> {
    let mut rows = SessionRows::new(cfg.clone())?;
    ids.iter()
        .map(|&t| rows.observe(t).map(<[u32]>::to_vec))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test vocabulary: 0 bos, 1 2 user marker, 3 4 assistant marker, 5 full stop, 6 '?'.
    const BOS: u16 = 0;
    const U: [u16; 2] = [1, 2];
    const A: [u16; 2] = [3, 4];
    const DOT: u16 = 5;
    const Q: u16 = 6;
    const BITS: u64 = 1 << SURPRISAL_SCALE_BITS;

    /// 64-token table with every token worth 10 bits, theta 18 bits: a one-token repeat (10) is
    /// below theta, a two-token repeat (20) is above.
    fn cfg() -> SessionRowsConfig {
        SessionRowsConfig::new(vec![10 * BITS; 64], DOT, U.to_vec(), A.to_vec())
    }

    fn stream(parts: &[&[u16]]) -> Vec<u16> {
        parts.concat()
    }

    fn range(lo: u32, hi: u32) -> Vec<u32> {
        (lo..=hi).collect()
    }

    #[test]
    fn surprisal_table_matches_census_values() {
        // total 4: count 1 -> log2(4) = 2 bits, count 2 -> 1 bit, count 0 -> the count-1 value.
        assert_eq!(
            surprisal_table(&[1, 2, 0, 1]),
            Ok(vec![2 * BITS, BITS, 2 * BITS, 2 * BITS])
        );
        // log2(3) = 1.584962500721156 -> floor(2^20 * that) = 1661953.
        assert_eq!(log2_ratio_scaled(3, 1), 1_661_953);
        assert_eq!(surprisal_table(&[0, 0]), Err(SessionRowsError::ZeroCounts));
        assert_eq!(
            surprisal_table(&[u64::MAX, 1]),
            Err(SessionRowsError::CountsOverflow)
        );
    }

    #[test]
    fn rejects_bad_config_and_out_of_range_tokens() {
        let mut c = cfg();
        c.max_run = 9;
        assert_eq!(SessionRows::new(c).err(), Some(SessionRowsError::MaxRun(9)));
        let mut c = cfg();
        c.assistant_marker = U.to_vec();
        assert_eq!(SessionRows::new(c).err(), Some(SessionRowsError::Marker));
        let mut c = cfg();
        c.sentence_end = 64;
        assert_eq!(
            SessionRows::new(c).err(),
            Some(SessionRowsError::TokenOutOfRange {
                token: 64,
                vocab: 64
            })
        );
        let mut rows = SessionRows::new(cfg()).unwrap();
        assert_eq!(
            rows.observe(64).err(),
            Some(SessionRowsError::TokenOutOfRange {
                token: 64,
                vocab: 64
            })
        );
        assert!(candidates_for_stream(&cfg(), &[0, 1, 2, 70]).is_err());
    }

    #[test]
    fn t1_single_message_freezes_after_assistant_marker() {
        // pos: 0 bos | 1 2 U | 3 A 4 B 5 x 6 y 7 . 8 z 9 A 10 B 11 ? | 12 13 A | 14.. reply
        // | 19 20 U.
        // At 10 the run [A B] ended earlier at 4 (20 bits >= 18): anchor p = 4, eligible (after
        // the full stop at 7). Candidates 5..=12, clipped to the position (10 at 10, 11 at 11).
        let ids = stream(&[
            &[BOS],
            &U,
            &[20, 21, 22, 23, DOT, 24, 20, 21, Q],
            &A,
            &[30, 31, 32, 33, 34],
            &U,
        ]);
        let out = candidates_for_stream(&cfg(), &ids).unwrap();
        assert!(
            out[..10].iter().all(Vec::is_empty),
            "[A] alone at 9 is 10 bits < theta"
        );
        assert_eq!(out[10], range(5, 10));
        assert_eq!(out[11], range(5, 11));
        assert_eq!(
            out[13],
            range(5, 12),
            "frozen at the marker, clipped to 13 (12 < 13)"
        );
        for (i, o) in out.iter().enumerate().take(19).skip(14) {
            assert_eq!(*o, range(5, 12), "reply step {i} keeps the frozen set");
        }
        assert!(out[20].is_empty(), "the next user marker clears the set");
    }

    #[test]
    fn t2_passage_repeat_is_not_eligible_but_is_an_earlier_occurrence() {
        // Case 1: pos 3 N1 4 N2 5 x 6 N1 7 N2 8 . 9 z 10 w 11 ? | 12 13 A. The passage repeat at
        // 7 (p = 4, 20 bits) lies before the full stop at 8, so it is never an anchor; the question
        // has no repeat: the set is empty.
        let ids = stream(&[&[BOS], &U, &[20, 21, 22, 20, 21, DOT, 23, 24, Q], &A]);
        let out = candidates_for_stream(&cfg(), &ids).unwrap();
        assert_eq!(
            out[7],
            range(5, 7),
            "eligible while the passage is the last sentence"
        );
        assert!(
            out[8].is_empty(),
            "the full stop restarts the eligible list"
        );
        assert!(out[13].is_empty());
        // Case 2: as case 1 but the question repeats N1 N2 at 10 11: the latest earlier end of
        // [N1 N2] is the passage's second occurrence at 7, so p = 7 and candidates are 8..=15
        // clipped to the marker end 14.
        let ids = stream(&[&[BOS], &U, &[20, 21, 22, 20, 21, DOT, 23, 20, 21, Q], &A]);
        let out = candidates_for_stream(&cfg(), &ids).unwrap();
        assert_eq!(out[14], range(8, 14));
    }

    #[test]
    fn t3_keeps_k_best_ties_to_later_t_one_anchor_per_p() {
        // w = 1, theta 1 bit; table value of token id i is i bits, except token 41 is 42 bits.
        // pos 3 x30 4 y31 5 e50 6 f10 7 a40 8 f11 9 b41 10 f12 11 c42 12 f13 13 d43 14 f14 15 .
        // question: 16 g15 17 d 18 g16 19 c 20 g17 21 b 22 g18 23 a 24 g19 25 y 26 e 27 g20 28 x
        // 29 y 30 e 31 ? | 32 33 A.
        // Eligible events (t >= 16): 17 d 43/p13, 19 c 42/p11, 21 b 42/p9, 23 a 40/p7, 25 y 31/p4,
        // 26 [y e] 81/p5, 28 x 30/p3, 29 [x y] 61/p4, 30 [x y e] 111/p5.
        // Order: 30(111,p5), 26(81,p5) skipped (p5 held), 29(61,p4), 17(43,p13), then the tie
        // 21 vs 19 at 42 goes to the later t = 21 (p9). Candidates p+1: 6 5 14 10.
        let mut c = cfg();
        c.w = 1;
        c.theta = BITS;
        c.table = (0..64u64).map(|i| i * BITS).collect();
        c.table[41] = 42 * BITS;
        let ids = stream(&[
            &[BOS],
            &U,
            &[30, 31, 50, 10, 40, 11, 41, 12, 42, 13, 43, 14, DOT],
            &[
                15, 43, 16, 42, 17, 41, 18, 40, 19, 31, 50, 20, 30, 31, 50, Q,
            ],
            &A,
        ]);
        let out = candidates_for_stream(&c, &ids).unwrap();
        assert_eq!(out[33], vec![5, 6, 10, 14]);
    }

    #[test]
    fn t4_event_below_theta_gives_no_candidates() {
        // pos 3 a 4 b 5 c 6 . 7 a 8 b 9 ? | 10 11 A. With a, b worth 9 bits the event [a b] at 8
        // (earlier end 4) has 18 bits, exactly theta: an anchor, candidates 5..=11 (clipped to 11).
        // At 8.5 bits each the sum is 17 bits < theta: no anchor, empty.
        let ids = stream(&[&[BOS], &U, &[20, 21, 22, DOT, 20, 21, Q], &A]);
        let mut c = cfg();
        c.table[20] = 9 * BITS;
        c.table[21] = 9 * BITS;
        assert_eq!(candidates_for_stream(&c, &ids).unwrap()[11], range(5, 11));
        c.table[20] = 8 * BITS + BITS / 2;
        c.table[21] = 8 * BITS + BITS / 2;
        assert!(candidates_for_stream(&c, &ids).unwrap()[11].is_empty());
    }

    #[test]
    fn t5_second_message_reads_the_first_never_across_boundaries() {
        // Markers 1 2 worth 20 bits, M (7) 5 bits, others 10.
        // 0 bos | 1 2 U | 3 M 4 N1 5 N2 6 x 7 . | 8 9 A | 10 N1 11 N2 12 y 13 . (reply)
        // | 14 15 U | 16 M 17 z 18 N1 19 N2 20 ? | 21 22 A.
        // At 16, ignoring boundaries the run [1 2 M] (45 bits) would match 1..=3; the rule only
        // admits [M] (5 bits < theta): empty. At 19, [N1 N2] (20 bits) last ended inside content
        // at 5 (the reply's 11 is not content): p = 5, candidates 6..=13.
        let mut c = cfg();
        c.table[1] = 20 * BITS;
        c.table[2] = 20 * BITS;
        c.table[7] = 5 * BITS;
        let ids = stream(&[
            &[BOS],
            &U,
            &[7, 20, 21, 22, DOT],
            &A,
            &[20, 21, 23, DOT],
            &U,
            &[7, 24, 20, 21, Q],
            &A,
        ]);
        let out = candidates_for_stream(&c, &ids).unwrap();
        assert!(out[..19].iter().all(Vec::is_empty));
        assert_eq!(out[19], range(6, 13));
        assert_eq!(out[22], range(6, 13));
    }

    #[test]
    fn t6_marker_tokens_never_create_events() {
        // Marker tokens 1..=4 worth 30 bits (a one-token repeat of one is above theta).
        // 0 bos | 1 2 U | 3 t7 4 t3 5 t8 6 t1 7 t9 8 . | 9 10 A | 11 reply | 12 13 U | 14 t12
        // 15 t13 | 16 17 U | 18 t1 19 t14 | 20 21 A.
        // 4 and 6 are marker prefixes committed as content one step late. At 9 the A marker's 3
        // would repeat content 3 at 4 (30 bits, after the full stop): it must not. At 16 the U
        // marker's 1 would repeat content 1 at 6: it must not. At 18 content 1 is pending; at 19 it
        // commits: [1] last ended in content at 6 (marker 1s at 12, 16 are not content), p = 6,
        // candidates 7..=14.
        let mut c = cfg();
        for t in 1..=4 {
            c.table[t] = 30 * BITS;
        }
        let ids = stream(&[
            &[BOS],
            &U,
            &[7, 3, 8, 1, 9, DOT],
            &A,
            &[10],
            &U,
            &[12, 13],
            &U,
            &[1, 14],
            &A,
        ]);
        let out = candidates_for_stream(&c, &ids).unwrap();
        for (i, o) in out.iter().enumerate().take(19) {
            assert!(o.is_empty(), "step {i}: {o:?}");
        }
        assert_eq!(out[19], range(7, 14));
        assert_eq!(out[21], range(7, 14));
    }

    #[test]
    fn t7_bos_forgets_the_previous_conversation() {
        // Conversation 1 holds N1 N2 in content. Conversation 2 (bos at position 0 again):
        // 1 2 U | 3 N1 4 N2 5 x 6 N1 7 N2 8 ? | 9 10 A. At 4 nothing earlier exists (without the
        // reset [N1 N2] would match conversation 1); at 7 p = 4, candidates 5..=10.
        let ids = stream(&[
            &[BOS],
            &U,
            &[20, 21, DOT],
            &A,
            &[40],
            &[BOS],
            &U,
            &[20, 21, 22, 20, 21, Q],
            &A,
        ]);
        let out = candidates_for_stream(&cfg(), &ids).unwrap();
        let second = &out[9..]; // ids[9] is the second bos, position 0
        assert!(second[..7].iter().all(Vec::is_empty));
        assert_eq!(second[7], range(5, 7));
        assert_eq!(second[10], range(5, 10));
        // reset() forgets everything too, and the next token takes position 0: conversation 2
        // without its bos is U 0 1 | 2 N1 3 N2 4 x 5 N1 6 N2 7 ? | 8 9 A, so p = 3, set 4..=9.
        let mut rows = SessionRows::new(cfg()).unwrap();
        for &t in &ids[..9] {
            rows.observe(t).unwrap();
        }
        rows.reset();
        let mut last = Vec::new();
        for &t in &ids[10..] {
            last = rows.observe(t).unwrap().to_vec();
        }
        assert_eq!(last, range(4, 9));
    }

    // ------------------------------------------------ census reference (non-streaming, literal)

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Event {
        t: usize,
        p: usize,
        surprisal: u64,
    }

    fn ref_repeat_events_seg(
        ids: &[u16],
        table: &[u64],
        seg: &[Option<usize>],
        max_run: usize,
    ) -> Vec<Event> {
        let mut last_end: Vec<HashMap<u128, usize>> =
            (0..max_run).map(|_| HashMap::new()).collect();
        let mut out = Vec::new();
        let mut cont = 0usize;
        for t in 0..ids.len() {
            cont = match seg[t] {
                None => 0,
                Some(_) if t > 0 && seg[t - 1] == seg[t] => cont + 1,
                Some(_) => 1,
            };
            let maxl = max_run.min(cont);
            for len in (1..=maxl).rev() {
                if let Some(&p) = last_end[len - 1].get(&pack(&ids[t + 1 - len..=t])) {
                    let surprisal = ids[t + 1 - len..=t]
                        .iter()
                        .map(|&x| table[usize::from(x)])
                        .sum();
                    out.push(Event { t, p, surprisal });
                    break;
                }
            }
            for len in 1..=maxl {
                last_end[len - 1].insert(pack(&ids[t + 1 - len..=t]), t);
            }
        }
        out
    }

    fn ref_anchors_from(
        events: &[Event],
        tr: usize,
        theta: u64,
        min_t: usize,
        k: usize,
    ) -> Vec<Event> {
        let mut c: Vec<Event> = events
            .iter()
            .filter(|e| e.t >= min_t && e.t <= tr && e.surprisal >= theta)
            .copied()
            .collect();
        c.sort_by(|a, b| b.surprisal.cmp(&a.surprisal).then(b.t.cmp(&a.t)));
        let mut out: Vec<Event> = Vec::with_capacity(k);
        for e in c {
            if out.len() == k {
                break;
            }
            if out.iter().all(|o| o.p != e.p) {
                out.push(e);
            }
        }
        out
    }

    fn ref_candidates(anchors: &[Event], tr: usize, w: usize) -> Vec<u32> {
        let mut v: Vec<usize> = anchors
            .iter()
            .flat_map(|a| (a.p + 1..=a.p + w).filter(move |&q| q <= tr))
            .collect();
        v.sort_unstable();
        v.dedup();
        v.into_iter().map(|q| q as u32).collect()
    }

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, n: u64) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) % n
        }
    }

    #[test]
    fn t8_matches_the_census_rule_on_single_message_streams() {
        // Vocabulary 40: 0 bos, 1 2 U, 3 4 A, 5 full stop; content draws from 6..40 so repeats are
        // common. The table comes from pseudo-random unigram counts (about 5 to 12 bits a token);
        // theta is lowered to 8 bits so that one rare token or any two-token run can anchor (at
        // the default 18 bits only 2 of 300 sets were non-empty).
        let mut rng = Lcg(0x5e55_1011_0509);
        let counts: Vec<u64> = (0..40).map(|_| 1 + rng.next(200)).collect();
        let mut c = SessionRowsConfig::new(
            surprisal_table(&counts).unwrap(),
            DOT,
            U.to_vec(),
            A.to_vec(),
        );
        c.theta = 8 * BITS;
        let (mut nonempty, mut eligibility_mattered) = (0, 0);
        for n in 0..300usize {
            let mut ids = vec![BOS];
            for _ in 0..rng.next(4) {
                ids.push(6 + rng.next(34) as u16); // preamble: not content
            }
            ids.extend_from_slice(&U);
            let cs = ids.len();
            let mut content: Vec<u16> = (0..10 + rng.next(60))
                .map(|_| 6 + rng.next(34) as u16)
                .collect();
            for _ in 0..[0, 1, 3][n % 3] {
                let at = rng.next(content.len() as u64 + 1) as usize;
                content.insert(at, DOT);
            }
            ids.extend_from_slice(&content);
            let ce = ids.len() - 1;
            ids.extend_from_slice(&A);
            let tr = ids.len() - 1;

            let seg: Vec<Option<usize>> = (0..ids.len())
                .map(|i| (cs..=ce).contains(&i).then_some(0))
                .collect();
            let events = ref_repeat_events_seg(&ids, &c.table, &seg, c.max_run);
            let min_t = (cs..=ce)
                .rev()
                .find(|&i| ids[i] == DOT)
                .map_or(cs, |i| i + 1);
            let expect =
                ref_candidates(&ref_anchors_from(&events, tr, c.theta, min_t, c.k), tr, c.w);
            let all = ref_candidates(&ref_anchors_from(&events, tr, c.theta, cs, c.k), tr, c.w);

            let out = candidates_for_stream(&c, &ids).unwrap();
            assert_eq!(out[tr], expect, "stream {n}: {ids:?}");
            nonempty += usize::from(!expect.is_empty());
            eligibility_mattered += usize::from(all != expect);
        }
        // The comparison is not vacuous: many sets are non-empty, and on many streams the
        // sentence_end eligibility rule changes the answer.
        assert!(nonempty >= 100, "non-empty sets: {nonempty}");
        assert!(
            eligibility_mattered >= 20,
            "eligibility mattered: {eligibility_mattered}"
        );
    }
}
