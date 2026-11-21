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
    /// Where the turn asked before `start` begins.
    pub fn turn_start(&self, tokens: &[u32], start: usize) -> usize {
        let low = start.saturating_sub(self.longest);
        (low..start)
            .rev()
            .find(|&place| tokens[place] == self.eos)
            .map_or(low, |place| place + 1)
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
}
