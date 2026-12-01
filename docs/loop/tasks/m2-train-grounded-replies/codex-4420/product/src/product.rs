use super::search::Candidate;
use std::{array, cmp::Reverse};

pub type Cells = [[[i64; 16]; 16]; 4];
pub type Domains = [[Option<u16>; 16]; 4];
type Rank = (i64, Reverse<usize>);

#[derive(Clone, Copy, Debug)]
pub struct Witness {
    pub carry: u16,
    pub settings: [u16; 4],
    pub cost: u8,
}

#[derive(Clone, Copy)]
struct Entry {
    index: usize,
    partial: i64,
}

struct Search<'a> {
    candidates: &'a [Candidate],
    cells: &'a Cells,
    domains: &'a Domains,
    lower: [[[[i64; 16]; 4]; 5]; 2],
    witnesses: Vec<Option<Witness>>,
}

pub fn minimum_winners(
    candidates: &[Candidate],
    cells: &Cells,
    domains: &Domains,
    baseline: u16,
) -> Vec<Option<Witness>> {
    let lower = array::from_fn(|side| {
        array::from_fn(|depth| {
            array::from_fn(|bank| {
                array::from_fn(|root| {
                    if bank < depth {
                        return 0;
                    }
                    let values = cells[bank]
                        .iter()
                        .enumerate()
                        .filter(|(row, _)| domains[bank][*row].is_some())
                        .map(|(_, row)| row[root]);
                    if side == 0 {
                        values.min().unwrap()
                    } else {
                        values.max().unwrap()
                    }
                })
            })
        })
    });
    let entries: Vec<_> = candidates
        .iter()
        .enumerate()
        .map(|(index, candidate)| Entry {
            index,
            partial: candidate.prior,
        })
        .collect();
    let mut search = Search {
        candidates,
        cells,
        domains,
        lower,
        witnesses: vec![None; candidates.len()],
    };
    search.visit(
        0,
        Witness {
            carry: baseline,
            settings: [0; 4],
            cost: 0,
        },
        &entries,
    );
    search.witnesses
}

impl Search<'_> {
    fn bound(&self, entry: Entry, side: usize, depth: usize) -> Rank {
        let candidate = self.candidates[entry.index];
        let [a, b, c, d] = candidate.roots;
        let [r, s, t, u] = &self.lower[side][depth];
        (
            entry.partial
                + r[usize::from(a)]
                + s[usize::from(b)]
                + t[usize::from(c)]
                + u[usize::from(d)],
            Reverse(candidate.id),
        )
    }

    fn visit(&mut self, depth: usize, witness: Witness, entries: &[Entry]) {
        let floor = entries
            .iter()
            .map(|&entry| self.bound(entry, 0, depth))
            .max()
            .unwrap();
        let possible: Vec<_> = entries
            .iter()
            .copied()
            .filter(|&entry| self.bound(entry, 1, depth) >= floor)
            .collect();
        let improving = possible.iter().any(|entry| {
            self.candidates[entry.index].compatible
                && self.witnesses[entry.index].is_none_or(|best| best.cost > witness.cost)
        });
        if !improving {
            return;
        }
        if let [only] = possible.as_slice() {
            self.witnesses[only.index] = Some(witness);
            return;
        }
        assert!(depth < 4);
        let shift = depth * 4;
        let start = (witness.carry >> shift) & 15;
        let mut children = Vec::with_capacity(possible.len());
        for delta in 0..16 {
            let row = (start + delta) & 15;
            let Some(setting) = self.domains[depth][usize::from(row)] else {
                continue;
            };
            let mut child = witness;
            child.carry = (witness.carry & !(15 << shift)) | (row << shift);
            child.settings[depth] = setting;
            child.cost += u8::from(setting != 0);
            children.clear();
            children.extend(possible.iter().map(|entry| Entry {
                index: entry.index,
                partial: entry.partial
                    + self.cells[depth][usize::from(row)]
                        [usize::from(self.candidates[entry.index].roots[depth])],
            }));
            self.visit(depth + 1, child, &children);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::scalar_winner;

    #[test]
    fn all_minima_match_explicit_cartesian_product() {
        let domains = array::from_fn(|bank| {
            array::from_fn(|row| match row {
                0 => Some(0),
                1 | 2 | 3 => Some((240 * bank + row) as u16),
                _ => None,
            })
        });
        for seed in 0..16 {
            let cells = array::from_fn(|b| {
                array::from_fn(|r| {
                    array::from_fn(|i| {
                        ((r * (i + 1) * (b + 2) * (seed + 1) + i * i) % 29) as i64 - 15
                    })
                })
            });
            let candidates: Vec<_> = (1..14)
                .map(|id| Candidate {
                    id,
                    roots: array::from_fn(|b| ((id * (b + 1)) % 16) as u8),
                    prior: (id as i64 % 4) * 5,
                    compatible: id % 3 != 0,
                })
                .collect();
            let actual = minimum_winners(&candidates, &cells, &domains, 0);
            let mut expected = vec![None; candidates.len()];
            for a in 0..4u16 {
                for b in 0..4u16 {
                    for c in 0..4u16 {
                        for d in 0..4u16 {
                            let id =
                                scalar_winner(&candidates, a | b << 4 | c << 8 | d << 12, &cells)
                                    .1
                                     .0;
                            let cost = [a, b, c, d].iter().filter(|&&r| r != 0).count() as u8;
                            if candidates[id - 1].compatible
                                && expected[id - 1].is_none_or(|best| best > cost)
                            {
                                expected[id - 1] = Some(cost);
                            }
                        }
                    }
                }
            }
            assert_eq!(
                actual
                    .into_iter()
                    .map(|w| w.map(|v| v.cost))
                    .collect::<Vec<_>>(),
                expected
            );
        }
    }
}
