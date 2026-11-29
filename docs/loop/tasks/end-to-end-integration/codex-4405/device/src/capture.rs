use super::*;
use gpu::{Device, Mode, Outcome, Regime, State, HEAD_WIDTH};
use std::cmp::Reverse;

const GENERATION_CAP: usize = 32;
const ARMS: [Arm; 5] = [Arm::Identity, Arm::Carry, Arm::Shift, Arm::Full, Arm::Sham];

struct Job<'a> {
    id: usize,
    direction: Direction,
    arm: Arm,
    initial: State,
    suffix: &'a [u16],
    prompt_suffix: &'a [u16],
}

fn ranks(perm: &[u16], coarse: &[i32], fine: &[i32]) -> Vec<u16> {
    let mut eligible: Vec<_> = (1..perm.len()).collect();
    eligible.sort_unstable_by_key(|&id| {
        let slot = usize::from(perm[id]);
        let cell = slot / HEAD_WIDTH;
        (Reverse(coarse[cell]), cell, Reverse(fine[id]), slot)
    });
    let mut ranks = vec![0; perm.len()];
    for (index, id) in eligible.into_iter().enumerate() {
        ranks[id] = (index + 1) as u16;
    }
    ranks
}

fn check_stock(actual: &Outcome, stock: &Outcome, site: &str) -> Result<()> {
    require(
        actual.winner == stock.winner && actual.state == stock.state,
        &format!("restored identity and stock diverged at {site}"),
    )
}

pub fn capture(device: &Device<'_>, pairs: &[Pair]) -> Result<Vec<Row>> {
    let prefills: Vec<_> = pairs
        .iter()
        .flat_map(|pair| {
            [&pair.recipient_prefix, &pair.donor_prefix]
                .into_iter()
                .flat_map(|prefix| {
                    [
                        pair.sham_after,
                        pair.splice_after,
                        pair.prompt_len,
                        prefix.len(),
                    ]
                    .map(|at| Regime {
                        tokens: &prefix[..at],
                        initial: None,
                    })
                })
        })
        .collect();
    let stock = device.run(&prefills, Mode::Stock)?;
    let mut jobs = Vec::new();
    for (pair, controls) in pairs.iter().zip(stock.chunks_exact(8)) {
        require(
            controls[0].state == controls[4].state,
            "unequal pre-edit sham states",
        )?;
        for (direction, prefix, own, opposite) in [
            (Direction::Recipient, &pair.recipient_prefix, 0, 4),
            (Direction::Donor, &pair.donor_prefix, 4, 0),
        ] {
            for arm in ARMS {
                let (initial, cut) = match arm {
                    Arm::Identity => (controls[own + 1].state.clone(), pair.splice_after),
                    Arm::Carry => (
                        State {
                            carry: controls[opposite + 1].state.carry.clone(),
                            shift: controls[own + 1].state.shift.clone(),
                        },
                        pair.splice_after,
                    ),
                    Arm::Shift => (
                        State {
                            carry: controls[own + 1].state.carry.clone(),
                            shift: controls[opposite + 1].state.shift.clone(),
                        },
                        pair.splice_after,
                    ),
                    Arm::Full => (controls[opposite + 1].state.clone(), pair.splice_after),
                    Arm::Sham => (controls[opposite].state.clone(), pair.sham_after),
                };
                jobs.push(Job {
                    id: pair.id,
                    direction,
                    arm,
                    initial,
                    suffix: &prefix[cut..],
                    prompt_suffix: &prefix[cut..pair.prompt_len],
                });
            }
        }
    }
    let boundary_rows: Vec<_> = jobs
        .iter()
        .map(|job| Regime {
            tokens: job.suffix,
            initial: Some(&job.initial),
        })
        .collect();
    let opening_rows: Vec<_> = jobs
        .iter()
        .map(|job| Regime {
            tokens: job.prompt_suffix,
            initial: Some(&job.initial),
        })
        .collect();
    let boundaries = device.run(&boundary_rows, Mode::Sweep)?;
    let openings = device.run(&opening_rows, Mode::Replay)?;

    for (i, job) in jobs.iter().enumerate() {
        let pair = i / (ARMS.len() * 2);
        let controls = pair * 8;
        let own = if job.direction == Direction::Recipient {
            0
        } else {
            4
        };
        let control = match job.arm {
            Arm::Identity | Arm::Sham => Some(own),
            Arm::Full => Some(4 - own),
            Arm::Carry | Arm::Shift => None,
        };
        if let Some(side) = control {
            check_stock(&openings[i], &stock[controls + side + 2], "opening")?;
            check_stock(
                &boundaries[i],
                &stock[controls + side + 3],
                "forced boundary",
            )?;
        }
    }

    let mut rows = jobs
        .iter()
        .zip(boundaries)
        .map(|(job, boundary)| {
            let rank_by_original_id =
                ranks(&device.model.vocab_perm, &boundary.coarse, &boundary.fine);
            require(
                rank_by_original_id[boundary.winner as usize] == 1,
                "swept scores disagree with stock election",
            )?;
            Ok(Row {
                id: job.id,
                direction: job.direction,
                arm: job.arm,
                initial: job.initial.fingerprint(),
                boundary: Boundary {
                    winner: boundary.winner,
                    state: boundary.state.fingerprint(),
                    coarse_q15: boundary.coarse,
                    fine_q15_by_original_id: boundary.fine,
                    rank_by_original_id,
                },
                generated: Vec::new(),
                generated_states: Vec::new(),
            })
        })
        .collect::<Result<Vec<_>>>()?;

    let mut live: Vec<_> = openings.into_iter().enumerate().collect();
    for step in 0..GENERATION_CAP {
        for (i, outcome) in &live {
            rows[*i].generated.push(outcome.winner);
            rows[*i].generated_states.push(outcome.state.fingerprint());
        }
        live.retain(|(_, outcome)| outcome.winner != EOS);
        if live.is_empty() || step + 1 == GENERATION_CAP {
            break;
        }
        let feed: Vec<_> = live
            .iter()
            .map(|(_, outcome)| Regime {
                tokens: std::slice::from_ref(&outcome.winner),
                initial: Some(&outcome.state),
            })
            .collect();
        let next = device.run(&feed, Mode::Replay)?;
        for ((_, outcome), replacement) in live.iter_mut().zip(next) {
            *outcome = replacement;
        }
    }

    for pair in rows.chunks_exact(ARMS.len() * 2) {
        let [a, _, _, a_full, a_sham, b, _, _, b_full, b_sham] = pair else {
            return Err("wrong arm coverage".into());
        };
        for (row, expected) in [(a_full, b), (b_full, a), (a_sham, a), (b_sham, b)] {
            require(
                row.boundary == expected.boundary
                    && row.generated == expected.generated
                    && row.generated_states == expected.generated_states,
                &format!(
                    "pair {} {:?} {:?} failed exact replay",
                    row.id, row.direction, row.arm
                ),
            )?;
        }
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_ids_obey_cell_and_slot_priority() {
        let mut perm: Vec<u16> = (0..128).collect();
        perm.swap(1, 64);
        let mut fine = vec![0; 128];
        fine[0] = 99;
        fine[1] = i32::MAX;
        fine[2] = 1;
        fine[3] = 1;
        let ranked = ranks(&perm, &[2, 2], &fine);
        assert_eq!(
            (ranked[0], ranked[2], ranked[3], ranked[64], ranked[1]),
            (0, 1, 2, 3, 64)
        );
        assert_eq!(ranks(&perm, &[2, 3], &fine)[1], 1);
    }

    #[test]
    fn refuses_a_cut_that_does_not_bracket_edits() {
        let mut pair = Pair {
            id: 0,
            recipient_prefix: vec![0, 2, 3, 4, 5],
            donor_prefix: vec![0, 2, 9, 4, 5],
            sham_after: 2,
            splice_after: 3,
            prompt_len: 4,
        };
        assert!(pair.validate().is_ok());
        pair.splice_after = 4;
        assert!(pair.validate().is_err());
    }
}
