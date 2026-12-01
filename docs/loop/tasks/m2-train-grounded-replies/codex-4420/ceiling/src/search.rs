use std::{array, cmp::Reverse};

pub const UNIT: i64 = 1 << 32;
pub type Roots = [u8; 4];
type LexicalDelta = [[[i64; 16]; 16]; 4];
type Rank = (i64, Reverse<usize>);

#[derive(Clone, Copy)]
pub struct Candidate {
    pub id: usize,
    pub roots: Roots,
    pub prior: i64,
    pub compatible: bool,
}

#[derive(Clone, Copy)]
struct Entry {
    index: usize,
    partial: i64,
}

struct Search<'a> {
    cells: &'a LexicalDelta,
    candidates: &'a [Candidate],
    minima: [[i64; 16]; 4],
    maxima: [[i64; 16]; 4],
    first_carry: Vec<Option<u16>>,
    preferred: u16,
}

pub fn lexical_delta(words: &[i16; 256], bfs: &[u8; 256]) -> LexicalDelta {
    array::from_fn(|bank| {
        array::from_fn(|carry| {
            array::from_fn(|root| {
                UNIT * i64::from(words[bank * 64 + usize::from(bfs[16 * carry + root])])
            })
        })
    })
}

pub fn score(candidate: Candidate, carry: u16, cells: &LexicalDelta) -> Rank {
    let mut score = candidate.prior;
    for (bank, rows) in cells.iter().enumerate() {
        let column = usize::from(candidate.roots[bank]);
        let row = usize::from((carry >> (4 * bank)) & 15);
        score += rows[row][column];
    }
    (score, Reverse(candidate.id))
}

pub fn scalar_winner(candidates: &[Candidate], carry: u16, cells: &LexicalDelta) -> Rank {
    candidates
        .iter()
        .map(|&candidate| score(candidate, carry, cells))
        .max()
        .unwrap()
}

pub fn strongest_uniform_rival(
    target: Candidate,
    candidates: &[Candidate],
    cells: &LexicalDelta,
) -> (usize, i64, i64) {
    let (adjusted_gap, Reverse(rival), raw_gap) = candidates
        .iter()
        .filter(|rival| rival.id != target.id)
        .map(|rival| {
            let mut minimum = rival.prior - target.prior;
            for (bank, rows) in cells.iter().enumerate() {
                let rival_root = usize::from(rival.roots[bank]);
                let target_root = usize::from(target.roots[bank]);
                minimum += rows
                    .iter()
                    .map(|row| row[rival_root] - row[target_root])
                    .min()
                    .unwrap();
            }
            let adjusted = minimum - i64::from(rival.id > target.id);
            (adjusted, Reverse(rival.id), minimum)
        })
        .max()
        .unwrap();
    (rival, raw_gap, adjusted_gap)
}

pub fn reachable_ids(
    candidates: &[Candidate],
    cells: &LexicalDelta,
    preferred: u16,
) -> Vec<Option<u16>> {
    let extrema = |pick_max| {
        array::from_fn(|bank| {
            array::from_fn(|root| {
                let column = cells[bank].iter().map(|row| row[root]);
                if pick_max {
                    column.max().unwrap()
                } else {
                    column.min().unwrap()
                }
            })
        })
    };
    let mut search = Search {
        cells,
        candidates,
        minima: extrema(false),
        maxima: extrema(true),
        first_carry: vec![None; candidates.len()],
        preferred,
    };
    let entries: Vec<_> = candidates
        .iter()
        .enumerate()
        .map(|(index, candidate)| Entry {
            index,
            partial: candidate.prior,
        })
        .collect();
    search.visit(0, 0, &entries);
    search.first_carry
}

impl Search<'_> {
    fn envelope(&self, entry: Entry, depth: usize, extrema: &[[i64; 16]; 4]) -> Rank {
        let candidate = self.candidates[entry.index];
        let mut score = entry.partial;
        for (bank, row) in extrema.iter().enumerate().skip(depth) {
            score += row[usize::from(candidate.roots[bank])];
        }
        (score, Reverse(candidate.id))
    }

    fn visit(&mut self, depth: usize, carry: u16, entries: &[Entry]) {
        let Some(lower) = entries
            .iter()
            .map(|&entry| self.envelope(entry, depth, &self.minima))
            .max()
        else {
            return;
        };
        let possible: Vec<_> = entries
            .iter()
            .copied()
            .filter(|&entry| self.envelope(entry, depth, &self.maxima) >= lower)
            .collect();
        if !possible.iter().any(|entry| {
            self.candidates[entry.index].compatible && self.first_carry[entry.index].is_none()
        }) {
            return;
        }
        if let [only] = possible.as_slice() {
            self.first_carry[only.index] = Some(carry);
            return;
        }
        assert!(
            depth < 4,
            "one original ID must uniquely win at a fixed carry"
        );

        let shift = 4 * depth;
        let start = (self.preferred >> shift) & 15;
        let mut child = Vec::with_capacity(possible.len());
        for delta in 0..16 {
            let root = (start + delta) & 15;
            let row = &self.cells[depth][usize::from(root)];
            child.clear();
            child.extend(possible.iter().map(|entry| Entry {
                index: entry.index,
                partial: entry.partial
                    + row[usize::from(self.candidates[entry.index].roots[depth])],
            }));
            self.visit(depth + 1, carry | (root << shift), &child);
        }
    }
}

pub fn permits_next(id: usize, bytes: &[u8], remaining: &[u8]) -> bool {
    if id == 1 {
        remaining.is_empty()
    } else {
        !bytes.is_empty() && remaining.starts_with(bytes)
    }
}

// Slow cross-check for the archived b/be ambiguity. Compare raw scores for
// every candidate, with no precomputed extrema or candidate elimination.
pub fn raw_scalar_reachable(
    candidates: &[Candidate],
    words: &[i16; 256],
    bfs: &[u8; 256],
) -> Vec<bool> {
    let mut reached = vec![false; candidates.len()];
    for carry in 0..=u16::MAX {
        let rows: [usize; 4] = array::from_fn(|bank| usize::from(carry >> (bank * 4) & 15) * 16);
        let mut best_score = i64::MIN;
        let mut best = 0;
        for (index, candidate) in candidates.iter().enumerate() {
            let mut writer_sum = 0;
            for bank in 0..4 {
                let root = usize::from(candidate.roots[bank]);
                let address = bank * 64 + usize::from(bfs[rows[bank] + root]);
                writer_sum += i64::from(words[address]);
            }
            let value = candidate.prior + (writer_sum << 32);
            if value > best_score || (value == best_score && candidate.id < candidates[best].id) {
                best_score = value;
                best = index;
            }
        }
        if candidates[best].compatible {
            reached[best] = true;
        }
    }
    reached
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_frontier_matches_independent_scalar() {
        let pieces: &[&[u8]] = &[b"", b"b", b"be", b"", b"by", b"bes", b"z", b"b"];
        let words = array::from_fn(|j| ((j * 313 % 197) as i16) - 98);
        let bfs = array::from_fn(|j| ((67 + 13 * (j / 16) + 7 * (j % 16)) % 64) as u8);
        let cells = lexical_delta(&words, &bfs);
        let mut candidates: Vec<_> = pieces
            .iter()
            .enumerate()
            .map(|(i, piece)| Candidate {
                id: i + 1,
                roots: array::from_fn(|n| ((i * i + (i + 3) * (n + 2)) % 16) as u8),
                prior: (18 * i as i64) * UNIT + i as i64,
                compatible: permits_next(i + 1, piece, b"bes"),
            })
            .collect();
        // Identical score functions, including the Q48 unit remainder.
        candidates[7].prior = candidates[1].prior;
        candidates[7].roots = candidates[1].roots;
        // A very strong incompatible reading that can still lose at some carries.
        candidates[6].prior = 164 * UNIT + 3;
        let actual = reachable_ids(&candidates, &cells, 0);
        let mut winners = [false; 8];
        for carry in 0..=u16::MAX {
            let mut winner = (i64::MIN, 0);
            for candidate in &candidates {
                let mut value = candidate.prior;
                for bank in 0..4 {
                    let carry_root = usize::from(carry >> (bank * 4) & 15);
                    let index =
                        usize::from(bfs[16 * carry_root + usize::from(candidate.roots[bank])]);
                    value += i64::from(words[bank * 64 + index]) * (1_i64 << 32);
                }
                if value > winner.0 || (value == winner.0 && candidate.id < winner.1) {
                    winner = (value, candidate.id);
                }
            }
            winners[winner.1 - 1] = true;
        }
        assert!(actual[1].is_some(), "lower ID must receive a witness");
        assert!(
            actual[2].is_some(),
            "alternative same-byte prefix must receive a witness"
        );
        assert!(actual[7].is_none(), "higher ID must lose exact ties");
        for (i, witness) in actual.into_iter().enumerate() {
            assert_eq!(witness.is_some(), candidates[i].compatible && winners[i]);
            if let Some(carry) = witness {
                assert_eq!(scalar_winner(&candidates, carry, &cells).1, Reverse(i + 1));
            }
        }
    }

    #[test]
    fn terminal_and_unreachable_bytes() {
        assert!(permits_next(1, b"<EOS>", b""));
        assert!(!permits_next(1, b"<EOS>", b"<EOS>"));
        assert!(!permits_next(2, b"", b""));
        assert!(!permits_next(2, b"two", b"tw"));
        assert!(permits_next(2, &[0xc3], &[0xc3, 0xa9]));
        let cells = [[[0; 16]; 16]; 4];
        let eos = Candidate {
            id: 1,
            roots: [0; 4],
            prior: 1,
            compatible: true,
        };
        let other = Candidate {
            id: 2,
            prior: 2,
            compatible: false,
            ..eos
        };
        assert_eq!(reachable_ids(&[eos, other], &cells, 0), [None, None]);
        assert_eq!(
            reachable_ids(&[eos, Candidate { prior: 1, ..other }], &cells, 0),
            [Some(0), None]
        );
    }
}
