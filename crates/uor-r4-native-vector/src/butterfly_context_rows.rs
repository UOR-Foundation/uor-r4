//! Computed-address context rows for the `UORBFY04` family (claude-508).
//!
//! At the position whose input token is `x_t`, for each context length `n` in 2..=4 the window
//! `(x_{t-n+1}, …, x_t)` is read only when it lies inside the current record: no start token
//! (`CONTEXT_ROWS_BOS`) in it except in its oldest slot. Its exact code is the sum of
//! `x_i * 4096^i` (`i = 0` oldest, `i = n - 1` for `x_t`, raw token ids), and its two rows are
//! `splitmix64(code ^ seed(n, p)) >> 46` for probes `p = 0, 1`, inside block `n - 2` of one table
//! of `3 * 2^18` rows. Integer only and free of learned state: the trainer, the evaluators, the
//! scorer and the serving session all call this code, so the rows a model is trained on are the
//! rows it is served with.

use crate::butterfly_rotor::splitmix64;

/// Shortest context length, in tokens.
pub const CONTEXT_ROWS_MIN_ORDER: usize = 2;
/// Longest context length, in tokens.
pub const CONTEXT_ROWS_MAX_ORDER: usize = 4;
/// Probes (row reads) per context length.
pub const CONTEXT_ROWS_PROBES: usize = 2;
/// Row reads per position: one per context length and probe, index `(n - 2) * 2 + p`.
pub const CONTEXT_ROWS_PER_POSITION: usize =
    (CONTEXT_ROWS_MAX_ORDER - CONTEXT_ROWS_MIN_ORDER + 1) * CONTEXT_ROWS_PROBES;
/// Bits of a row number inside its block. 18 in every ordinary build. The non-default
/// `butterfly-context-rows-2p22` (22) and `butterfly-context-rows-2p21` (21) features are
/// claude-521's table-size measurement only: a build with one of them reads and writes model
/// files with the larger table and cannot open an ordinary one, and no served model uses it.
#[cfg(not(any(feature = "butterfly-context-rows-2p21", feature = "butterfly-context-rows-2p22")))]
pub const CONTEXT_ROWS_BLOCK_BITS: u32 = 18;
/// See the default definition.
#[cfg(feature = "butterfly-context-rows-2p22")]
pub const CONTEXT_ROWS_BLOCK_BITS: u32 = 22;
/// See the default definition.
#[cfg(all(feature = "butterfly-context-rows-2p21", not(feature = "butterfly-context-rows-2p22")))]
pub const CONTEXT_ROWS_BLOCK_BITS: u32 = 21;
/// Address bits of the state-addressed side arm (claude-508 arm S), which exists only for the
/// ordinary table: its rows are `(i / 2) * 2^18 + bits`.
pub const CONTEXT_ROWS_STATE_BITS: u32 = 18;
/// Rows per context length.
pub const CONTEXT_ROWS_BLOCK_ROWS: usize = 1 << CONTEXT_ROWS_BLOCK_BITS;
/// Rows in the whole table.
pub const CONTEXT_ROWS_TABLE_ROWS: usize =
    (CONTEXT_ROWS_MAX_ORDER - CONTEXT_ROWS_MIN_ORDER + 1) * CONTEXT_ROWS_BLOCK_ROWS;
/// Numbers per row.
pub const CONTEXT_ROWS_WIDTH: usize = 30;
/// Q15 entries in the whole table: 23,592,960 in an ordinary build.
pub const CONTEXT_ROWS_TABLE_LEN: usize = CONTEXT_ROWS_TABLE_ROWS * CONTEXT_ROWS_WIDTH;
/// Row value meaning "window not admitted".
pub const CONTEXT_ROWS_NONE: u32 = u32::MAX;
/// Start-of-record token. Observing it clears the history first.
pub const CONTEXT_ROWS_BOS: u16 = 0;
/// Radix of the window code.
const CODE_RADIX: u64 = 4096;
/// Base of the seed numbers.
const SEED_BASE: u64 = 0xC508_0000;

/// Seed of context length `n` and probe `p`: `splitmix64(0xC508_0000 + 2n + p)`.
pub fn seed(n: usize, p: usize) -> u64 {
    splitmix64(SEED_BASE + 2 * n as u64 + p as u64)
}

/// Sign of coordinate `d` for length `n` and probe `p`: -1 when bit 63 of
/// `splitmix64(seed(n, p) ^ d)` is set, +1 otherwise.
pub fn sign(n: usize, p: usize, d: usize) -> i32 {
    if splitmix64(seed(n, p) ^ d as u64) >> 63 == 1 {
        -1
    } else {
        1
    }
}

/// Exact code of a window, oldest token first.
pub fn window_code(window: &[u16]) -> u64 {
    window
        .iter()
        .rev()
        .fold(0u64, |code, &t| code * CODE_RADIX + u64::from(t))
}

/// Global table row of a window's code for length `n` and probe `p`.
pub fn row_of_code(code: u64, n: usize, p: usize) -> u32 {
    let within = row_within_block(code, n, p, CONTEXT_ROWS_BLOCK_BITS);
    ((n - CONTEXT_ROWS_MIN_ORDER) * CONTEXT_ROWS_BLOCK_ROWS) as u32 + within
}

/// Row of a window's code inside a block of `2^bits` rows: the top `bits` bits of
/// `splitmix64(code ^ seed(n, p))`. So the row in a smaller block is the row in a larger one
/// shifted right: a `2^18` block is a `2^22` block with every sixteen neighbouring rows merged.
pub fn row_within_block(code: u64, n: usize, p: usize, bits: u32) -> u32 {
    (splitmix64(code ^ seed(n, p)) >> (64 - bits)) as u32
}

/// The last `CONTEXT_ROWS_MAX_ORDER` tokens of the current record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContextRowHistory {
    last: [u16; CONTEXT_ROWS_MAX_ORDER],
    len: usize,
}

impl ContextRowHistory {
    /// An empty history.
    pub fn new() -> Self {
        Self::default()
    }

    /// Forget the record.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Tokens held (at most `CONTEXT_ROWS_MAX_ORDER`).
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether nothing is held.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Record `token` and return the six rows for the position whose input it is.
    pub fn observe(&mut self, token: u16) -> [u32; CONTEXT_ROWS_PER_POSITION] {
        if token == CONTEXT_ROWS_BOS {
            self.reset();
        }
        if self.len == CONTEXT_ROWS_MAX_ORDER {
            self.last.copy_within(1.., 0);
            self.last[CONTEXT_ROWS_MAX_ORDER - 1] = token;
        } else {
            self.last[self.len] = token;
            self.len += 1;
        }
        let held = &self.last[..self.len];
        let mut rows = [CONTEXT_ROWS_NONE; CONTEXT_ROWS_PER_POSITION];
        for n in CONTEXT_ROWS_MIN_ORDER..=CONTEXT_ROWS_MAX_ORDER {
            if held.len() < n {
                continue;
            }
            let window = &held[held.len() - n..];
            if window[1..].contains(&CONTEXT_ROWS_BOS) {
                continue;
            }
            let code = window_code(window);
            for p in 0..CONTEXT_ROWS_PROBES {
                rows[(n - CONTEXT_ROWS_MIN_ORDER) * CONTEXT_ROWS_PROBES + p] = row_of_code(code, n, p);
            }
        }
        rows
    }

    /// Rows for `tokens`, continuing this history (a chunk of a longer stream).
    pub fn rows_for(&mut self, tokens: &[u16]) -> Vec<[u32; CONTEXT_ROWS_PER_POSITION]> {
        tokens.iter().map(|&t| self.observe(t)).collect()
    }
}

/// Rows for a whole token stream, one entry per position. The history restarts at every
/// `CONTEXT_ROWS_BOS`, so a row never depends on an earlier record or on how the stream is cut.
pub fn context_rows_for_stream(tokens: &[u16]) -> Vec<[u32; CONTEXT_ROWS_PER_POSITION]> {
    ContextRowHistory::new().rows_for(tokens)
}

/// Offset of the coordinate draws of the state-addressed side arm.
const STATE_COORD_BASE: u64 = 0x5_0000;

/// Coordinates of the first layer's carry that address row slot `i = (n - 2) * 2 + p` in the
/// state-addressed side arm (claude-508 arm S): the first `CONTEXT_ROWS_STATE_BITS` distinct
/// values of `splitmix64(seed(n, p) ^ (0x50000 + j)) % dim` for `j = 0, 1, 2, …`. `dim` must be
/// at least `CONTEXT_ROWS_STATE_BITS`.
pub fn state_coords(i: usize, dim: usize) -> [usize; CONTEXT_ROWS_STATE_BITS as usize] {
    let s = seed(CONTEXT_ROWS_MIN_ORDER + i / CONTEXT_ROWS_PROBES, i % CONTEXT_ROWS_PROBES);
    let mut out = [0usize; CONTEXT_ROWS_STATE_BITS as usize];
    let mut have = 0;
    let mut j = 0u64;
    while have < out.len() {
        let c = (splitmix64(s ^ (STATE_COORD_BASE + j)) % dim as u64) as usize;
        j += 1;
        if !out[..have].contains(&c) {
            out[have] = c;
            have += 1;
        }
    }
    out
}

/// Rows of the state-addressed side arm for a position whose first-layer carry, as it stands
/// when the position starts, is `carry0`: slot `i` reads row `(i / 2) * 2^18 + bits`, where bit
/// `k` of `bits` is 1 when `carry0[state_coords(i)[k]] > 0`. Every slot reads a row at every
/// position; no gradient goes to the address. `None` when `carry0` is shorter than 18, and
/// always in a build whose table is not the ordinary one (the side arm is refused there).
pub fn state_rows(carry0: &[i32]) -> Option<[u32; CONTEXT_ROWS_PER_POSITION]> {
    if carry0.len() < CONTEXT_ROWS_STATE_BITS as usize || CONTEXT_ROWS_BLOCK_BITS != CONTEXT_ROWS_STATE_BITS {
        return None;
    }
    let mut rows = [0u32; CONTEXT_ROWS_PER_POSITION];
    for (i, row) in rows.iter_mut().enumerate() {
        let mut bits = 0u32;
        for (k, &c) in state_coords(i, carry0.len()).iter().enumerate() {
            if carry0[c] > 0 {
                bits |= 1 << k;
            }
        }
        *row = ((i / CONTEXT_ROWS_PROBES) * CONTEXT_ROWS_BLOCK_ROWS) as u32 + bits;
    }
    Some(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE6: [u32; 6] = [CONTEXT_ROWS_NONE; 6];

    fn stream() -> Vec<u16> {
        let mut s = vec![0u16, 5, 6, 7, 8, 9, 4095, 1, 6, 7];
        s.extend([0, 5, 6, 7, 0, 0, 3, 3, 3, 3, 3, 0, 12]);
        s.extend((0..40u16).map(|i| (i * 37 + 11) % 4096));
        s.extend([0, 9, 8]);
        s
    }

    #[test]
    #[cfg_attr(
        any(feature = "butterfly-context-rows-2p21", feature = "butterfly-context-rows-2p22"),
        ignore = "pins the ordinary 2^18 table"
    )]
    fn table_shape_matches_the_order() {
        assert_eq!(CONTEXT_ROWS_TABLE_LEN, 23_592_960);
        assert_eq!(CONTEXT_ROWS_PER_POSITION, 6);
        assert_eq!(seed(2, 0), splitmix64(0xC508_0004));
        assert_eq!(seed(4, 1), splitmix64(0xC508_0009));
    }

    #[test]
    fn stream_rows_equal_step_by_step_and_chunked_rows() {
        let s = stream();
        let whole = context_rows_for_stream(&s);
        let mut h = ContextRowHistory::new();
        let stepped: Vec<_> = s.iter().map(|&t| h.observe(t)).collect();
        assert_eq!(stepped, whole);
        // Cuts inside records (including mid-window) with the history carried across.
        for cuts in [vec![1usize, 3, 7], vec![2, 9, 15, 30, 31], vec![5, 12, 18, 40, 60]] {
            let mut h = ContextRowHistory::new();
            let mut chunked = Vec::new();
            let mut from = 0;
            for &c in cuts.iter().chain(std::iter::once(&s.len())) {
                chunked.extend(h.rows_for(&s[from..c]));
                from = c;
            }
            assert_eq!(chunked, whole, "cuts {cuts:?}");
        }
    }

    #[test]
    fn windows_never_cross_a_start_token_except_in_the_oldest_slot() {
        let s = stream();
        let rows = context_rows_for_stream(&s);
        for (t, r) in rows.iter().enumerate() {
            let start = s[..=t].iter().rposition(|&x| x == CONTEXT_ROWS_BOS).unwrap();
            let in_record = t - start + 1;
            for n in 2..=4usize {
                for p in 0..2 {
                    let got = r[(n - 2) * 2 + p];
                    if in_record < n {
                        assert_eq!(got, CONTEXT_ROWS_NONE, "t {t} n {n}");
                    } else {
                        let code = window_code(&s[t + 1 - n..=t]);
                        assert_eq!(got, row_of_code(code, n, p));
                        assert!((got as usize) / CONTEXT_ROWS_BLOCK_ROWS == n - 2);
                    }
                }
            }
            if s[t] == CONTEXT_ROWS_BOS {
                assert_eq!(*r, NONE6, "first position of a record at {t}");
            }
        }
        // A record's second position reads only the two-token window holding the start token.
        assert_eq!(rows[1][2..], NONE6[2..]);
        assert_ne!(rows[1][0], CONTEXT_ROWS_NONE);
    }

    #[test]
    #[cfg_attr(
        any(feature = "butterfly-context-rows-2p21", feature = "butterfly-context-rows-2p22"),
        ignore = "pins the ordinary 2^18 table"
    )]
    fn one_window_per_length_by_hand() {
        let mut h = ContextRowHistory::new();
        for t in [0u16, 5, 6, 7] {
            h.observe(t);
        }
        let r = h.observe(8);
        // n = 2: (7, 8) -> 7 + 8 * 4096; n = 3: (6, 7, 8); n = 4: (5, 6, 7, 8).
        let codes = [
            7 + 8 * 4096u64,
            6 + 7 * 4096 + 8 * 4096 * 4096,
            5 + 6 * 4096 + 7 * 4096 * 4096 + 8 * 4096 * 4096 * 4096,
        ];
        assert_eq!(codes, [32_775, 134_246_406, 549_873_278_981]);
        for (i, &code) in codes.iter().enumerate() {
            let n = i + 2;
            for p in 0..2 {
                let s = splitmix64(0xC508_0000 + 2 * n as u64 + p as u64);
                let want = (i << 18) as u32 + (splitmix64(code ^ s) >> 46) as u32;
                assert_eq!(r[i * 2 + p], want);
            }
        }
        assert_ne!(r[0], r[1]);
    }

    /// claude-521: a smaller table is the larger one with neighbouring rows merged, for every
    /// window length and probe, so a run at 2^22 rows differs from one at 2^18 in crowding only.
    #[test]
    fn a_smaller_block_is_the_larger_block_with_neighbouring_rows_merged() {
        let mut distinct = std::collections::BTreeSet::new();
        for k in 0..20_000u64 {
            let code = splitmix64(0xC521 + k) % (4096u64 * 4096 * 4096 * 4096);
            for n in CONTEXT_ROWS_MIN_ORDER..=CONTEXT_ROWS_MAX_ORDER {
                for p in 0..CONTEXT_ROWS_PROBES {
                    let big = row_within_block(code, n, p, 22);
                    assert!(big < 1 << 22);
                    assert_eq!(big >> 4, row_within_block(code, n, p, 18));
                    assert_eq!(big >> 1, row_within_block(code, n, p, 21));
                    distinct.insert(big & 15);
                    let base = ((n - CONTEXT_ROWS_MIN_ORDER) * CONTEXT_ROWS_BLOCK_ROWS) as u32;
                    assert_eq!(row_of_code(code, n, p), base + row_within_block(code, n, p, CONTEXT_ROWS_BLOCK_BITS));
                }
            }
        }
        // The four extra bits are live: all sixteen sub-rows of a merged row occur.
        assert_eq!(distinct.len(), 16);
    }

    #[test]
    fn signs_are_mixed_and_fixed() {
        for n in 2..=4 {
            for p in 0..2 {
                let neg = (0..1024).filter(|&d| sign(n, p, d) < 0).count();
                assert!((400..624).contains(&neg), "n {n} p {p} neg {neg}");
                assert_eq!(sign(n, p, 3), if splitmix64(seed(n, p) ^ 3) >> 63 == 1 { -1 } else { 1 });
            }
        }
    }

    #[test]
    fn state_coordinates_match_the_protocol_table() {
        // PROTOCOL.md section 7, first and last rows of the table.
        assert_eq!(
            state_coords(0, 1024),
            [248, 573, 991, 786, 476, 901, 731, 156, 223, 925, 1020, 518, 953, 820, 9, 935, 368, 37]
        );
        assert_eq!(
            state_coords(5, 1024),
            [483, 847, 784, 312, 638, 555, 378, 267, 957, 107, 207, 53, 796, 759, 385, 206, 291, 499]
        );
        for i in 0..CONTEXT_ROWS_PER_POSITION {
            for dim in [32usize, 256, 1024] {
                let c = state_coords(i, dim);
                assert!(c.iter().all(|&v| v < dim));
                assert!((0..c.len()).all(|a| !c[..a].contains(&c[a])));
            }
        }
    }

    #[test]
    #[cfg_attr(
        any(feature = "butterfly-context-rows-2p21", feature = "butterfly-context-rows-2p22"),
        ignore = "pins the ordinary 2^18 table"
    )]
    fn state_rows_read_the_signs_of_the_named_coordinates() {
        assert_eq!(state_rows(&[0; 17]), None);
        let zero = state_rows(&[0; 1024]).unwrap();
        assert_eq!(zero, [0, 0, 1 << 18, 1 << 18, 2 << 18, 2 << 18]);
        let mut carry = vec![-5i32; 1024];
        carry[state_coords(3, 1024)[7]] = 1;
        let rows = state_rows(&carry).unwrap();
        // Coordinates are shared between slots, so compare against the definition.
        for (i, &r) in rows.iter().enumerate() {
            let mut bits = 0u32;
            for (k, &c) in state_coords(i, 1024).iter().enumerate() {
                bits |= u32::from(carry[c] > 0) << k;
            }
            assert_eq!(r, ((i / 2) << 18) as u32 + bits);
        }
        assert_eq!(rows[3] & 0x3ffff, 1 << 7);
        let all = state_rows(&[1; 1024]).unwrap();
        assert!(all.iter().enumerate().all(|(i, &r)| r == ((i / 2) << 18) as u32 + 0x3ffff));
    }
}
