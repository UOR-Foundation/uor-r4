use serde::Serialize;
use uor_r4_native_vector::Q31FirstPickRead;

use crate::contract::Result;
use crate::probe::{Occurrence, Probe, Replay};

const POSITIONS: [usize; 5] = [3, 7, 9, 14, 20];
const KEYS: [i64; 5] = [0, 8, 30, 40, 40];

fn probe(width: usize, keys: &[i64], query: i64) -> Result<Probe> {
    let sites = POSITIONS
        .iter()
        .copied()
        .map(|prefix_index| Occurrence {
            prefix_index,
            token_id: 47,
        })
        .collect();
    let stream = keys
        .iter()
        .copied()
        .chain(std::iter::once(query))
        .flat_map(|value| {
            // A distinct value in every repeated fold lane makes a dropped
            // or repeated 16-coordinate block visible in the exact distances.
            (0..width).map(move |lane| {
                if lane % 16 == 0 {
                    value * (1 + (lane / 16) as i64) * 256
                } else {
                    0
                }
            })
        })
        .collect();
    Probe::new(24, sites, stream, width)
}

#[derive(Serialize)]
pub struct FiniteReceipt {
    pub widths: [usize; 3],
    pub planted_windows: usize,
    pub exact_candidate_distances: usize,
    pub original_position_checks: usize,
    pub distinct_gate_windows: usize,
}

pub fn controls(
    replay: impl Fn(&Probe, &Q31FirstPickRead) -> Result<Replay>,
) -> Result<FiniteReceipt> {
    let widths = [16, 48, 512];
    let mut planted_windows = 0;
    let mut exact_candidate_distances = 0;
    let mut original_position_checks = 0;
    for width in widths {
        let identity = vec![[1 << 31, 0, 0, 0]; width / 4];
        let read = Q31FirstPickRead::new(identity.clone(), identity.clone(), vec![0; width], 0)?;
        let read = Q31FirstPickRead::from_bytes(&read.to_bytes())?;
        let third = [0, 8, 5, 40, 40];
        for (keys, query, expected, expected_distances) in [
            (&KEYS, 0, 1, [0, 8, 30, 40, 40]),
            (&KEYS, 8, 2, [8, 0, 22, 32, 32]),
            (&KEYS, 4, 2, [4, 4, 26, 36, 36]),
            (&KEYS, 40, 5, [40, 32, 10, 0, 0]),
            (&third, 3, 3, [3, 5, 2, 37, 37]),
        ] {
            let probe = probe(width, keys, query)?;
            let device = replay(&probe, &read)?;
            let pick = probe.check(&device, &probe.portable(&read)?)?;
            let factor = (1..=width / 16).sum::<usize>() as u64 * 256;
            if pick != expected
                || device.distances != expected_distances.map(|value| value * factor)
                || probe.scored(&device)[(pick - 1) as usize].prefix_index
                    != POSITIONS[(expected - 1) as usize]
            {
                return Err(format!(
                    "planted pick, occurrence or exact L1 failed at width {width}"
                )
                .into());
            }
            planted_windows += 1;
            exact_candidate_distances += expected_distances.len();
            original_position_checks += 1;
        }

        let mut query_gates = identity.clone();
        query_gates[0] = [0, 1 << 31, 0, 0];
        let distinct = Q31FirstPickRead::new(query_gates, identity, vec![0; width], 0)?;
        let probe = probe(width, &KEYS, 8)?;
        let device = replay(&probe, &distinct)?;
        probe.check(&device, &probe.portable(&distinct)?)?;
        if device.query_words == device.key_words {
            return Err("distinct gate control produced identical folded addresses".into());
        }
        planted_windows += 1;
        exact_candidate_distances += KEYS.len();
    }
    Ok(FiniteReceipt {
        widths,
        planted_windows,
        exact_candidate_distances,
        original_position_checks,
        distinct_gate_windows: widths.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planted_ties_swaps_and_third_rival_are_exact() {
        let receipt = controls(Probe::portable).unwrap();
        assert_eq!(receipt.planted_windows, 18);
        assert_eq!(receipt.exact_candidate_distances, 90);
        assert_eq!(receipt.original_position_checks, 15);
    }

    #[test]
    fn corrupt_distance_and_stock_pick_are_detected_independently() {
        let probe = probe(16, &KEYS, 40).unwrap();
        let gates = vec![[1 << 31, 0, 0, 0]; 4];
        let read = Q31FirstPickRead::new(gates.clone(), gates, vec![0; 16], 0).unwrap();
        let expected = probe.portable(&read).unwrap();
        let mut actual = probe.portable(&read).unwrap();
        actual.distances[0] += 1;
        assert!(probe.check(&actual, &expected).is_err());
        actual.distances[0] -= 1;
        actual.read.picks[5] = 4;
        assert!(probe.check(&actual, &expected).is_err());
        actual.read.picks[5] = 5;
        actual.key_words[0] = 1;
        assert!(probe.check(&actual, &expected).is_err());
    }
}
