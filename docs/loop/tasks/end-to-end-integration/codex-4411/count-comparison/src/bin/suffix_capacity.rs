//! A consistency bound on labeled TRAIN transitions. It never opens a count table.
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    env, fs, io,
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const PROJECTION: &str = "3755e47496c5eb59d092c19b4e2cba9950772adef53626673ccdc36a2f74e6d5";
const TRUTH: &str = "4ed4b6cb556f1aa55a63d7224b04b9fffe62ed2996149f6b17b8fdc544176f5c";

#[derive(Deserialize)]
struct Roster<T> {
    rows: Vec<T>,
}
#[derive(Deserialize)]
struct Prompt {
    id: usize,
    prefix: Vec<u16>,
}
#[derive(Deserialize)]
struct Label {
    id: usize,
    group_id: String,
    version: usize,
    slot: usize,
    edited_slot: usize,
    prefix_u16le_sha256: String,
    target: Vec<u16>,
}
struct Event {
    group: usize,
    history: Vec<u16>,
    target: u16,
}
fn need(ok: bool, msg: &str) -> Result<()> {
    if !ok {
        return Err(io::Error::new(io::ErrorKind::InvalidData, msg).into());
    }
    Ok(())
}
fn pinned<T: serde::de::DeserializeOwned>(p: &Path, hash: &str) -> Result<T> {
    let bytes = fs::read(p)?;
    need(
        format!("{:x}", Sha256::digest(&bytes)) == hash,
        "unregistered TRAIN input",
    )?;
    Ok(serde_json::from_slice(&bytes)?)
}
fn suffix(ids: &[u16], depth: usize) -> &[u16] {
    &ids[ids.len().saturating_sub(depth)..]
}
// A conflict edge joins two articles that need different targets for the same key.
// An optimal subset either includes the first remaining vertex or excludes it.
fn best(active: u32, edges: &[u32], memo: &mut HashMap<u32, u32>) -> u32 {
    if active == 0 {
        return 0;
    }
    if let Some(&answer) = memo.get(&active) {
        return answer;
    }
    let i = active.trailing_zeros() as usize;
    let bit = 1 << i;
    let others = active ^ bit;
    let with = bit | best(others & !edges[i], edges, memo);
    let answer = if with.count_ones() >= others.count_ones() || edges[i] & others == 0 {
        with
    } else {
        let without = best(others, edges, memo);
        if without.count_ones() > with.count_ones() {
            without
        } else {
            with
        }
    };
    memo.insert(active, answer);
    answer
}
fn capacity(events: &[Event], groups: usize, depth: usize) -> Result<Value> {
    let mut keys: BTreeMap<&[u16], BTreeMap<u16, (usize, u32)>> = BTreeMap::new();
    for e in events {
        let (count, seen) = keys
            .entry(suffix(&e.history, depth))
            .or_default()
            .entry(e.target)
            .or_default();
        *count += 1;
        *seen |= 1 << e.group;
    }
    let mut edges = vec![0; groups];
    let mut forced_out = 0;
    let mut correct = 0;
    let mut conflicts = 0;
    for alternatives in keys.values() {
        correct += alternatives.values().map(|(n, _)| n).max().unwrap();
        if alternatives.len() > 1 {
            conflicts += 1;
        }
        let mut seen = 0;
        for &(_, articles) in alternatives.values() {
            forced_out |= seen & articles;
            for (i, adj) in edges.iter_mut().enumerate() {
                let bit = 1 << i;
                if articles & bit != 0 {
                    *adj |= seen & !bit;
                }
                if seen & bit != 0 {
                    *adj |= articles & !bit;
                }
            }
            seen |= articles;
        }
    }
    let eligible = ((1u32 << groups) - 1) & !forced_out;
    let chosen = best(eligible, &edges, &mut HashMap::new());
    for labels in keys.values() {
        need(
            labels.values().filter(|(_, g)| chosen & g != 0).count() <= 1,
            "inconsistent witness subset",
        )?;
    }
    Ok(
        json!({"depth":depth,"distinct_contexts":keys.len(),"contexts_with_incompatible_labels":conflicts,
        "teacher_forced_max_correct":correct,"target_events":events.len(),
        "individually_consistent_groups":eligible.count_ones(),"maximum_simultaneous_complete_groups":chosen.count_ones(),
        "witness_group_ordinals":(0..groups).filter(|i|chosen & (1<<i)!=0).collect::<Vec<_>>()}),
    )
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    need(
        args.len() == 1,
        "usage: suffix_capacity SEALED_4411_TRAIN_DIR",
    )?;
    let dir = Path::new(&args[0]);
    let p: Roster<Prompt> = pinned(&dir.join("projection.json"), PROJECTION)?;
    let t: Roster<Label> = pinned(&dir.join("truth.json"), TRUTH)?;
    need(
        p.rows.len() == 96 && t.rows.len() == 96,
        "wrong TRAIN roster",
    )?;
    let mut events = Vec::new();
    for (i, (p, t)) in p.rows.iter().zip(&t.rows).enumerate() {
        let mut digest = Sha256::new();
        for id in &p.prefix {
            digest.update(id.to_le_bytes());
        }
        need(
            p.id == i
                && t.id == i
                && t.slot == i % 2
                && t.version == i % 4 / 2
                && t.edited_slot < 2
                && format!("{:x}", digest.finalize()) == t.prefix_u16le_sha256
                && p.prefix.first() == Some(&0)
                && !p.prefix[1..].contains(&0)
                && t.target.last() == Some(&1)
                && t.target[..t.target.len() - 1]
                    .iter()
                    .all(|&id| id > 1 && id < 4096),
            "invalid role prefix or target",
        )?;
        let mut history = p.prefix.clone();
        for &id in &t.target {
            events.push(Event {
                group: i / 4,
                history: history.clone(),
                target: id,
            });
            history.push(id);
        }
    }
    need(events.len() == 654, "incorrect number of label events")?;
    let mut edit_depths = Vec::new();
    for g in 0..24 {
        let b = g * 4;
        need(
            t.rows[b..b + 4].iter().all(|r| {
                r.group_id == t.rows[b].group_id && r.edited_slot == t.rows[b].edited_slot
            }),
            "invalid article join",
        )?;
        let a = b + t.rows[b].edited_slot;
        let z = a + 2;
        let left = &t.rows[a].target;
        let right = &t.rows[z].target;
        let split = left
            .iter()
            .zip(right)
            .position(|(l, r)| l != r)
            .ok_or("missing required answer flip")?;
        let shared = p.rows[a]
            .prefix
            .iter()
            .rev()
            .zip(p.rows[z].prefix.iter().rev())
            .take_while(|(l, r)| l == r)
            .count();
        need(
            shared < p.rows[a].prefix.len() && shared < p.rows[z].prefix.len(),
            "identical original histories",
        )?;
        edit_depths.push((shared + 1, shared + split + 1));
    }
    let all_consistent = |depth| -> Result<bool> {
        Ok(capacity(&events, 24, depth)?["contexts_with_incompatible_labels"] == 0)
    };
    let mut lo = 0;
    let mut hi = events.iter().map(|e| e.history.len()).max().unwrap();
    need(
        all_consistent(hi)?,
        "even complete input histories conflict",
    )?;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if all_consistent(mid)? {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    let depths = [0, 1, 2, 4, 8, 16, 24, 32, 64, 128, 256, 512];
    let by_depth = depths
        .into_iter()
        .map(|d| capacity(&events, 24, d))
        .collect::<Result<Vec<_>>>()?;
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"schema":"uor-r4.4411-train-suffix-capacity/1",
            "projection_sha256":PROJECTION,"truth_sha256":TRUTH,"groups":24,"count_max_deployed_depth":64,
            "minimum_depth_for_all_in_sample_transitions":lo,"by_depth":by_depth,
            "edits_indistinguishable_at_opening_depth64":edit_depths.iter().filter(|(d,_)|*d>64).count(),
            "edits_indistinguishable_at_gold_branch_depth64":edit_depths.iter().filter(|(_,d)|*d>64).count(),
            "minimum_depth_for_edits_at_gold_branch":edit_depths.iter().map(|(_,d)|d).collect::<Vec<_>>()
        }))?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn e(group: usize, history: &[u16], target: u16) -> Event {
        Event {
            group,
            history: history.to_vec(),
            target,
        }
    }
    #[test]
    fn internal_and_cross_group_collisions() {
        let events = [
            e(0, &[0, 2, 5], 8),
            e(0, &[0, 3, 5], 9),
            e(1, &[0, 10, 4], 6),
            e(2, &[0, 11, 4], 7),
        ];
        let small = capacity(&events, 3, 1).unwrap();
        assert_eq!(small["teacher_forced_max_correct"], 2);
        assert_eq!(small["individually_consistent_groups"], 2);
        assert_eq!(small["maximum_simultaneous_complete_groups"], 1);
        assert_eq!(
            capacity(&events, 3, 2).unwrap()["maximum_simultaneous_complete_groups"],
            3
        );
    }
    #[test]
    fn earlier_choice_can_lose_two_compatible_groups() {
        let events = [e(0, &[1], 2), e(0, &[3], 4), e(1, &[1], 5), e(2, &[3], 6)];
        assert_eq!(
            capacity(&events, 3, 1).unwrap()["witness_group_ordinals"],
            json!([1, 2])
        );
    }
}
