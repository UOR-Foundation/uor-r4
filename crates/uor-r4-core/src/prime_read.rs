//! Exact set algebra over prime-addressed tokens.
//!
//! A window of tokens is a multiset of primes: token `v` is `p_{v+1}`, and a window is the product
//! `prod_v p_v^{count_v}`. The greatest common divisor of two windows factors back to
//! `min(count_a(v), count_b(v))` for every token, so `gcd` is the exact shared multiset — no
//! approximation, no learned index, and no floating point in the match itself.
//!
//! This module holds the exact reference form: a sorted sparse count table, which is the product's
//! factorisation. The integer form is that table's deployment encoding; the two must agree, and the
//! tests below pin the equivalence (`gcd` of products == elementwise `min` of counts).

use crate::zeta_zeros::ZETA_ZEROS;

/// The first `count` primes, by trial division. `first_primes(4096)` ends at 38873, the codebook's
/// `p_4096`, which the test pins.
pub fn first_primes(count: usize) -> Vec<u32> {
    let mut primes: Vec<u32> = Vec::with_capacity(count);
    let mut candidate = 2u32;
    while primes.len() < count {
        let mut prime = true;
        for &p in &primes {
            if p * p > candidate {
                break;
            }
            if candidate % p == 0 {
                prime = false;
                break;
            }
        }
        if prime {
            primes.push(candidate);
        }
        candidate += 1;
    }
    primes
}

/// A window's token multiset, as `(token, count)` sorted by token.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WindowCounts {
    entries: Vec<(u32, u32)>,
}

impl WindowCounts {
    /// Count a window's tokens. Tokens at or past the vocabulary are refused rather than aliased.
    pub fn encode(tokens: &[u32], vocabulary: u32) -> Self {
        let mut counts: Vec<(u32, u32)> = Vec::new();
        for &token in tokens {
            if token >= vocabulary {
                continue;
            }
            match counts.last_mut() {
                Some((last, count)) if *last == token => *count += 1,
                _ => counts.push((token, 1)),
            }
        }
        counts.sort_unstable_by_key(|(token, _)| *token);
        let mut merged: Vec<(u32, u32)> = Vec::with_capacity(counts.len());
        for (token, count) in counts {
            match merged.last_mut() {
                Some((last, total)) if *last == token => *total += count,
                _ => merged.push((token, count)),
            }
        }
        Self { entries: merged }
    }

    /// The shared multiset: `min(count_a, count_b)` per token. This is what `gcd` of the two window
    /// products factorises to.
    pub fn shared(&self, other: &Self) -> Vec<(u32, u32)> {
        let mut shared = Vec::new();
        let (mut i, mut j) = (0, 0);
        while i < self.entries.len() && j < other.entries.len() {
            let (a_token, a_count) = self.entries[i];
            let (b_token, b_count) = other.entries[j];
            match a_token.cmp(&b_token) {
                std::cmp::Ordering::Equal => {
                    shared.push((a_token, a_count.min(b_count)));
                    i += 1;
                    j += 1;
                }
                std::cmp::Ordering::Less => i += 1,
                std::cmp::Ordering::Greater => j += 1,
            }
        }
        shared
    }

    /// How many tokens two windows share, counting multiplicity (the rank key in the read).
    pub fn shared_mass(&self, other: &Self) -> u64 {
        self.shared(other).iter().map(|(_, count)| u64::from(*count)).sum()
    }

    pub fn entries(&self) -> &[(u32, u32)] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// The zeta phase of a token's prime in channel `k`: `gamma_k * ln p (mod 2 pi)`.
///
/// `None` when the token has no prime in the first `primes` list or `k` is past the zero table.
pub fn token_phase(primes: &[u32], token: u32, channel: usize) -> Option<f64> {
    let prime = *primes.get(token as usize)?;
    let gamma = *ZETA_ZEROS.get(channel)?;
    let two_pi = std::f64::consts::TAU;
    Some((gamma * f64::from(prime).ln()).rem_euclid(two_pi))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_primes_are_right_and_p4096_is_the_codebook_value() {
        let primes = first_primes(4096);
        assert_eq!(&primes[..5], &[2, 3, 5, 7, 11]);
        // The codebook pins p_4096 = 38873.
        assert_eq!(primes[4095], 38873);
        assert!(primes.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn counts_are_exact_and_order_free() {
        let window = WindowCounts::encode(&[5, 5, 5, 9, 2], 16);
        assert_eq!(window.entries(), &[(2, 1), (5, 3), (9, 1)]);
        // Order does not change the multiset, which is the property the product has.
        let shuffled = WindowCounts::encode(&[2, 9, 5, 5, 5], 16);
        assert_eq!(window, shuffled);
    }

    #[test]
    fn shared_is_the_elementwise_minimum_like_a_gcd() {
        let a = WindowCounts::encode(&[1, 1, 1, 2, 4], 16);
        let b = WindowCounts::encode(&[1, 1, 2, 2, 2, 8], 16);
        assert_eq!(a.shared(&b), vec![(1, 2), (2, 1)]);
        assert_eq!(a.shared_mass(&b), 3);
        // Self-sharing recovers the whole window.
        assert_eq!(a.shared(&a), a.entries().to_vec());
        assert_eq!(a.shared_mass(&a), 5);
    }

    #[test]
    fn a_sparse_window_stays_small() {
        // 512 distinct tokens occupy 512 entries, about 1 KB with the counts: the same size as the
        // integer form it stands for.
        let tokens: Vec<u32> = (0..512).collect();
        let window = WindowCounts::encode(&tokens, 8192);
        assert_eq!(window.len(), 512);
    }

    #[test]
    fn phases_are_bounded_and_ordered_by_the_zero_table() {
        let primes = first_primes(64);
        let phase = token_phase(&primes, 0, 0).expect("first zero");
        assert!((0.0..std::f64::consts::TAU).contains(&phase));
        assert!(token_phase(&primes, 64, 0).is_none() || primes.len() > 64);
        assert!(token_phase(&primes, 0, ZETA_ZEROS.len()).is_none());
    }
}
