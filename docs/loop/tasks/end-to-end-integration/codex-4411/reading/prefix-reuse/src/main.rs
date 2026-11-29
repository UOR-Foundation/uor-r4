use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ALIGNED: &str = "6a30dd373a16340e809ee2fd2da3a47d7b09474b5d51a2ed358085e315317e37";
const EXCHANGED: &str = "9591f9124a15aa0548b5be9d2353bbc338e69fcbd3fa9eead7d4fe0162a5c1d1";
const EPOCHS: usize = 32;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    group_id: String,
    lanes: [Lane; 4],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lane {
    id: usize,
    input_ids: Vec<u16>,
    response_mask: Vec<u8>,
}

impl Lane {
    fn forward(&self) -> &[u16] {
        &self.input_ids[..self.input_ids.len() - 1]
    }

    fn answer_start(&self) -> Result<usize> {
        let tokens = &self.input_ids;
        let mask = &self.response_mask;
        let start = mask
            .iter()
            .position(|&x| x == 1)
            .ok_or("missing response")?;
        need(
            tokens.len() == mask.len()
                && (3..=2048).contains(&tokens.len())
                && tokens.first() == Some(&0)
                && tokens.last() == Some(&1)
                && tokens[1..tokens.len() - 1]
                    .iter()
                    .all(|&x| (2..4096).contains(&x))
                && start > 0
                && (2..=32).contains(&(tokens.len() - start))
                && mask[..start].iter().all(|&x| x == 0)
                && mask[start..].iter().all(|&x| x == 1),
            "invalid original-ID stream, natural EOS, or answer mask",
        )?;
        Ok(start)
    }
}

fn need(ok: bool, why: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(why.into())
    }
}

fn load(path: &str, expected: &str) -> Result<Vec<Group>> {
    let bytes = fs::read(path)?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    need(digest == expected, "released TRAIN tape digest mismatch")?;
    let rows = std::str::from_utf8(&bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<Vec<Group>, _>>()?;
    need(
        rows.len() == 24 && rows.windows(2).all(|ab| ab[0].group_id < ab[1].group_id),
        "released TRAIN article order differs",
    )?;
    let mut ids = std::collections::BTreeSet::new();
    let mut targets = 0;
    for lane in rows.iter().flat_map(|g| &g.lanes) {
        targets += lane.input_ids.len() - lane.answer_start()?;
        need(ids.insert(lane.id), "repeated TRAIN response ID")?;
    }
    need(
        targets == 654 && ids.len() == 96,
        "TRAIN target or response count differs",
    )?;
    Ok(rows)
}

fn validate_exchange(aligned: &[Group], exchanged: &[Group]) -> Result<()> {
    for (a, b) in aligned.iter().zip(exchanged) {
        need(a.group_id == b.group_id, "TRAIN group join differs")?;
        for (i, (own, swapped)) in a.lanes.iter().zip(&b.lanes).enumerate() {
            let other = &a.lanes[i ^ 1];
            let start = own.answer_start()?;
            let swap_start = swapped.answer_start()?;
            let other_start = other.answer_start()?;
            need(
                own.id == swapped.id
                    && own.input_ids[..start] == swapped.input_ids[..swap_start]
                    && other.input_ids[other_start..] == swapped.input_ids[swap_start..],
                "exchanged TRAIN does not preserve the prompt and swap the complete answer",
            )?;
        }
    }
    Ok(())
}

#[derive(Default)]
struct Node {
    visits: usize,
    supervised: usize,
    // A different label can follow a shared causal state.
    next_target: Option<u16>,
    target_disagrees: bool,
}

#[derive(Default, Serialize)]
struct Counters {
    forward_transitions: usize,
    distinct_forward_prefixes: usize,
    duplicate_forward_transitions: usize,
    unique_prefixes_by_lane_count: [usize; 4],
    longest_lane_transitions: usize,
    padded_forward_slots_not_executed: usize,
    supervised_head_events: usize,
    shared_prefixes_with_supervised_uses: usize,
    duplicate_supervised_head_events: usize,
    shared_prefixes_with_masked_and_supervised_uses: usize,
    shared_prefixes_with_different_supervised_target_ids: usize,
}

fn lcp(a: &[u16], b: &[u16]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

fn measure(group: &Group) -> Result<Counters> {
    let mut nodes = vec![Node::default()]; // The empty prefix is not a transition.
    let mut edges = BTreeMap::new();
    for lane in &group.lanes {
        lane.answer_start()?;
        let mut current = 0;
        for (at, &id) in lane.forward().iter().enumerate() {
            current = *edges.entry((current, id)).or_insert_with(|| {
                let next = nodes.len();
                nodes.push(Node::default());
                next
            });
            let node = &mut nodes[current];
            node.visits += 1;
            if lane.response_mask[at + 1] == 1 {
                node.supervised += 1;
                let target = lane.input_ids[at + 1];
                node.target_disagrees |= *node.next_target.get_or_insert(target) != target;
            }
        }
    }
    let mut sorted = group.lanes.each_ref().map(Lane::forward);
    sorted.sort_unstable();
    let transitions = sorted.iter().map(|row| row.len()).sum::<usize>();
    let longest = sorted
        .iter()
        .map(|row| row.len())
        .max()
        .ok_or("empty article")?;
    let duplicate = sorted.windows(2).map(|w| lcp(w[0], w[1])).sum::<usize>();
    let distinct = nodes.len() - 1;
    need(
        transitions >= duplicate && transitions - duplicate == distinct,
        "prefix trie and adjacent sorted LCP disagree",
    )?;
    let mut result = Counters {
        forward_transitions: transitions,
        distinct_forward_prefixes: distinct,
        duplicate_forward_transitions: duplicate,
        longest_lane_transitions: longest,
        padded_forward_slots_not_executed: 4 * longest - transitions,
        ..Counters::default()
    };
    for node in nodes.iter().skip(1) {
        result.unique_prefixes_by_lane_count[node.visits - 1] += 1;
        result.supervised_head_events += node.supervised;
        result.shared_prefixes_with_supervised_uses +=
            usize::from(node.visits > 1 && node.supervised > 0);
        result.duplicate_supervised_head_events += node.supervised.saturating_sub(1);
        result.shared_prefixes_with_masked_and_supervised_uses +=
            usize::from(node.supervised > 0 && node.supervised < node.visits);
        result.shared_prefixes_with_different_supervised_target_ids +=
            usize::from(node.target_disagrees);
    }
    need(
        result
            .unique_prefixes_by_lane_count
            .iter()
            .enumerate()
            .map(|(i, n)| (i + 1) * n)
            .sum::<usize>()
            == transitions,
        "lane multiplicity does not sum to the number of forward transitions",
    )?;
    Ok(result)
}

fn aggregate(tape: &[Group]) -> Result<serde_json::Value> {
    let mut sum = Counters::default();
    let mut min = usize::MAX;
    let mut max = 0;
    for row in tape {
        let m = measure(row)?;
        min = min.min(m.duplicate_forward_transitions);
        max = max.max(m.duplicate_forward_transitions);
        sum.forward_transitions += m.forward_transitions;
        sum.distinct_forward_prefixes += m.distinct_forward_prefixes;
        sum.duplicate_forward_transitions += m.duplicate_forward_transitions;
        for (a, b) in sum
            .unique_prefixes_by_lane_count
            .iter_mut()
            .zip(m.unique_prefixes_by_lane_count)
        {
            *a += b;
        }
        sum.longest_lane_transitions += m.longest_lane_transitions;
        sum.padded_forward_slots_not_executed += m.padded_forward_slots_not_executed;
        sum.supervised_head_events += m.supervised_head_events;
        sum.shared_prefixes_with_supervised_uses += m.shared_prefixes_with_supervised_uses;
        sum.duplicate_supervised_head_events += m.duplicate_supervised_head_events;
        sum.shared_prefixes_with_masked_and_supervised_uses +=
            m.shared_prefixes_with_masked_and_supervised_uses;
        sum.shared_prefixes_with_different_supervised_target_ids +=
            m.shared_prefixes_with_different_supervised_target_ids;
    }
    need(
        sum.supervised_head_events == 654,
        "TRAIN forward head event count differs",
    )?;
    Ok(serde_json::json!({
        "one_epoch":sum,
        "duplicate_transition_range_per_article":[min,max],
        "per_fit":{
            "updates":tape.len()*EPOCHS,
            "forward_transitions":sum.forward_transitions*EPOCHS,
            "distinct_forward_prefixes_within_updates":sum.distinct_forward_prefixes*EPOCHS,
            "duplicate_forward_transitions_within_updates":sum.duplicate_forward_transitions*EPOCHS
        }
    }))
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [aligned_path, exchanged_path] = args.as_slice() else {
        return Err(
            "usage: v4-4411-prefix-reuse RELEASED_ALIGNED_TRAIN RELEASED_EXCHANGED_TRAIN".into(),
        );
    };
    let aligned = load(aligned_path, ALIGNED)?;
    let exchanged = load(exchanged_path, EXCHANGED)?;
    validate_exchange(&aligned, &exchanged)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "schema":"uor-r4.4411-train-prefix-reuse/1","cohort":"train","articles":24,
            "lanes_per_update":4,"epochs_per_fit":EPOCHS,"trie_and_sorted_lcp_agree_in_every_article":true,
            "input_sha256":{"aligned":ALIGNED,"exchanged":EXCHANGED},
            "aligned":aggregate(&aligned)?,
            "exchanged":aggregate(&exchanged)?,
            "gpu_or_timing_measured":false
        }))?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lane(input_ids: &[u16], start: usize) -> Lane {
        Lane {
            id: 0,
            input_ids: input_ids.to_vec(),
            response_mask: (0..input_ids.len()).map(|i| u8::from(i >= start)).collect(),
        }
    }

    #[test]
    fn common_prefix_strict_prefix_and_supervised_branch() {
        let group = Group {
            group_id: "fixture".into(),
            lanes: [
                lane(&[0, 2, 3, 4, 1], 3),
                lane(&[0, 2, 3, 5, 1], 3),
                lane(&[0, 2, 3, 1], 2),
                lane(&[0, 6, 7, 1], 2),
            ],
        };
        let m = measure(&group).unwrap();
        assert_eq!(m.forward_transitions, 14);
        assert_eq!(m.distinct_forward_prefixes, 7);
        assert_eq!(m.duplicate_forward_transitions, 7);
        assert_eq!(m.unique_prefixes_by_lane_count, [4, 0, 2, 1]);
        assert_eq!(m.padded_forward_slots_not_executed, 2);
        assert_eq!(m.supervised_head_events, 8);
        assert_eq!(m.shared_prefixes_with_supervised_uses, 2);
        assert_eq!(m.duplicate_supervised_head_events, 2);
        assert_eq!(m.shared_prefixes_with_masked_and_supervised_uses, 1);
        assert_eq!(m.shared_prefixes_with_different_supervised_target_ids, 1);
    }

    #[test]
    fn identical_lanes_count_once_and_eos_is_only_a_target() {
        let mut group = Group {
            group_id: "fixture".into(),
            lanes: std::array::from_fn(|_| lane(&[0, 2, 3, 1], 2)),
        };
        let original = measure(&group).unwrap();
        assert_eq!(original.forward_transitions, 12);
        assert_eq!(original.distinct_forward_prefixes, 3);
        assert_eq!(original.unique_prefixes_by_lane_count, [0, 0, 0, 3]);
        group.lanes[2].response_mask = vec![0, 1, 1, 1];
        group.lanes.reverse();
        let permuted = measure(&group).unwrap();
        assert_eq!(
            permuted.distinct_forward_prefixes,
            original.distinct_forward_prefixes
        );
        assert_eq!(
            permuted.duplicate_forward_transitions,
            original.duplicate_forward_transitions
        );
        assert_eq!(permuted.supervised_head_events, 9);
    }
}
