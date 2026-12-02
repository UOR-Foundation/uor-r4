//! Check the per-target CUDA distances and original projection slots.
use std::{fs, path::Path};

use uor_r4_integer::role_action::{
    instruction::{Features, Policy},
    window_pair,
    window_policy::{Entry, WindowPolicy},
    ABSENT,
};

use crate::{
    packet::{Anchor, Trajectory, Words},
    Result,
};

pub(super) fn read(batch: &Path, count: usize) -> Result<Vec<[u32; 6]>> {
    let raw = fs::read(batch.join("device.words.window-slots"))?;
    let mut words = Words::new(&raw);
    let mut slots = vec![[ABSENT; 6]; count];
    for row in &mut slots {
        for slot in row {
            *slot = words.word()?;
        }
    }
    words.finish()?;
    Ok(slots)
}

fn pair_distances(
    bank: &window_pair::Bank,
    features: &Features,
    mode: window_pair::Mode,
) -> [u32; 4] {
    let score = bank.score(features.windows(1), mode);
    let mut distances = [ABSENT; 4];
    for (point, distance) in bank.points.iter().zip(score.distances) {
        distances[point.target as usize] = distance;
    }
    distances
}

pub(super) fn compare(
    actual_slots: [u32; 6],
    ordinary_slots: [Option<u32>; 2],
    observed: &Trajectory,
    features: &Features,
    policy: &Policy,
    windows: &WindowPolicy,
    anchors: &[Anchor; 4],
) -> Result<()> {
    let [admission, opening] = ordinary_slots.map(|slot| slot.unwrap_or(ABSENT));
    if actual_slots[..2] != [admission, opening] {
        return Err("CUDA admission or opening slot differs from the ordinary trace".into());
    }
    let absent = [ABSENT; 4];
    let (admission_distances, opening_distances) = match windows.entry {
        Entry::Native => (
            std::array::from_fn(|i| {
                policy
                    .admission
                    .distance_by_target(features, i as u32)
                    .map_or(ABSENT, |m| m.distance)
            }),
            absent,
        ),
        entry => {
            let mode = if entry == Entry::Ordered {
                window_pair::Mode::Ordered
            } else {
                window_pair::Mode::Permuted
            };
            let opening = if observed.admitted && observed.has_declaration {
                pair_distances(&windows.role, features, mode)
            } else {
                absent
            };
            (pair_distances(&windows.admission, features, mode), opening)
        }
    };
    if observed.admission.distances != admission_distances
        || observed.opening.distances != opening_distances
    {
        return Err(
            "CUDA admission or opening target distances differ from native projection".into(),
        );
    }

    let mut ending_distances = absent;
    let mut ending_slots = absent;
    if observed.release_reached {
        let first = observed
            .verified_first
            .as_ref()
            .ok_or("release has no verified first copy")?;
        let phase = policy
            .released
            .iter()
            .find(|phase| anchors[phase.opening as usize].first == first.action)
            .ok_or("first copy has no signed release phase")?;
        for target in 0..4 {
            if let Some(hit) = windows.ending.nearest(&phase.bank, features, target as u32) {
                ending_distances[target] = hit.distance;
                ending_slots[target] = hit.offset;
            }
        }
    }
    if observed.release.distances != ending_distances || actual_slots[2..] != ending_slots {
        return Err(
            "CUDA ending target distances or original offsets differ from native projection".into(),
        );
    }
    Ok(())
}
