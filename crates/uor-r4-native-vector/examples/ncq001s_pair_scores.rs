//! NCQ-001S.10: offline matched-question, fixed source-key geometry.
//! The frozen native CPU operator remains unchanged. Gold is used only after replay.
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4FastSession, ButterflyV4Model, ButterflyV4Prepared},
};
fn tokens(x: &Value) -> Vec<u16> {
    x.as_array()
        .unwrap()
        .iter()
        .map(|v| u16::try_from(v.as_u64().unwrap()).unwrap())
        .collect()
}
fn l1(a: &[i32], b: &[i32]) -> i64 {
    a.iter()
        .zip(b)
        .map(|(&a, &b)| (i64::from(a) - i64::from(b)).abs())
        .sum()
}
fn ranked(v: &[(usize, i32)]) -> Vec<(usize, i32)> {
    let mut out = v.to_vec();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}
fn rank(sorted: &[(usize, i32)], pos: usize) -> usize {
    1 + sorted.iter().position(|&(i, _)| i == pos).unwrap()
}
fn address(s: &ButterflyV4FastSession, step: usize) -> usize {
    s.kv_mem
        .entry_step
        .iter()
        .enumerate()
        .find(|(i, &t)| t == step && *i >= s.kv_mem.start)
        .unwrap()
        .0
}
fn check_native(s: &ButterflyV4FastSession) -> Vec<(usize, i32)> {
    let k = s.kv_last.as_ref().unwrap();
    let q: &[i32; KV_KEY_DIM] = k.q_out[..KV_KEY_DIM].try_into().unwrap();
    let scores: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len())
        .map(|i| kv_score(q, &s.kv_mem.keys[i]))
        .collect();
    let top = kv_top_k(&scores);
    assert_eq!(
        top.iter()
            .map(|&(i, _)| i + s.kv_mem.start)
            .collect::<Vec<_>>(),
        k.picked
    );
    assert_eq!(top.iter().map(|&(_, v)| v).collect::<Vec<_>>(), k.z);
    assert_eq!(kv_sparsemax(&k.z).0, k.p);
    ranked(
        &(s.kv_mem.start..s.kv_mem.keys.len())
            .zip(scores)
            .collect::<Vec<_>>(),
    )
}
fn side(
    s: &ButterflyV4FastSession,
    own: usize,
    other: usize,
    shared: &[(usize, [i32; KV_KEY_DIM])],
) -> Value {
    let native = check_native(s);
    let q: &[i32; KV_KEY_DIM] = s.kv_last.as_ref().unwrap().q_out[..KV_KEY_DIM]
        .try_into()
        .unwrap();
    let fixed: Vec<_> = shared
        .iter()
        .map(|(step, key)| (*step, kv_score(q, key)))
        .collect();
    let order = ranked(&fixed);
    let own_score = fixed.iter().find(|(i, _)| *i == own).unwrap().1;
    let other_score = fixed.iter().find(|(i, _)| *i == other).unwrap().1;
    let gap = order[0].1 - own_score;
    let native_own = address(s, own);
    let native_other = address(s, other);
    assert_eq!(s.kv_mem.entry_step[native_own], own);
    assert_eq!(s.kv_mem.entry_step[native_other], other);
    let k = s.kv_last.as_ref().unwrap();
    let support = |target: usize| {
        k.picked
            .iter()
            .zip(&k.p)
            .find(|(i, _)| **i == target)
            .map_or(0, |(_, v)| *v)
    };
    json!({"margin_own_vs_partner":i64::from(own_score)-i64::from(other_score),"score_own":own_score,"score_partner":other_score,
    "rank_own_fixed":rank(&order,own),"rank_partner_fixed":rank(&order,other),
    "rank_own_native":rank(&native,native_own),"rank_partner_native":rank(&native,native_other),
    "fixed_best_step":order[0].0,"fixed_best_gap":gap,"native_best_step":s.kv_mem.entry_step[native[0].0],
    "gold_top8_native":rank(&native,native_own)<=8,"gold_sparse_support":support(native_own),
    "partner_sparse_support":support(native_other),"query_norm2":q.iter().map(|&v|i128::from(v)*i128::from(v)).sum::<i128>().to_string(),
    "common_count":shared.len()})
}
fn main() {
    let input = std::env::args().nth(1).expect("input directory");
    let ck = std::env::args().nth(2).expect("checkpoint");
    let model = ButterflyV4Prepared::from_model(
        &ButterflyV4Model::from_bytes(&fs::read(ck).unwrap()).unwrap(),
    )
    .unwrap();
    let projection: Value =
        serde_json::from_slice(&fs::read(format!("{input}/projection.json")).unwrap()).unwrap();
    let prefixes: BTreeMap<u64, Vec<u16>> = projection["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["id"].as_u64().unwrap(), tokens(&r["prefix"])))
        .collect();
    let truth: BTreeMap<u64, Value> = fs::read_to_string(format!("{input}/truth.jsonl"))
        .unwrap()
        .lines()
        .map(|l| {
            let v: Value = serde_json::from_str(l).unwrap();
            (v["id"].as_u64().unwrap(), v)
        })
        .collect();
    for (&id, t) in &truth {
        if t["domain"] != "squad" {
            continue;
        }
        let j = t["partner_id"].as_u64().unwrap();
        if id >= j {
            continue;
        }
        let a = &prefixes[&id];
        let b = &prefixes[&j];
        let common = a.iter().zip(b).take_while(|(x, y)| x == y).count();
        let ga = t["aligned"]["absolute_tokens"]["start"].as_u64().unwrap() as usize;
        let gb = truth[&j]["aligned"]["absolute_tokens"]["start"]
            .as_u64()
            .unwrap() as usize;
        assert!(
            ga < common && gb < common && ga != gb,
            "the gold occurrences must be in shared causal prefix"
        );
        let mut base = model.new_session();
        for &tok in &a[..common] {
            model.step_greedy(tok, &mut base).unwrap();
        }
        let run = |p: &[u16]| {
            let mut s = base.clone();
            for &tok in &p[common..] {
                model.step_greedy(tok, &mut s).unwrap();
            }
            s
        };
        let sa = run(a);
        let sb = run(b);
        let shared: Vec<_> = sa
            .kv_mem
            .entry_step
            .iter()
            .enumerate()
            .filter(|(idx, step)| **step < common && *idx >= sa.kv_mem.start)
            .map(|(idx, &step)| (step, sa.kv_mem.keys[idx]))
            .collect();
        assert!(shared.iter().any(|(step, _)| *step == ga));
        assert!(shared.iter().any(|(step, _)| *step == gb));
        for &(step, key) in &shared {
            let ix = address(&sb, step);
            assert_eq!(key, sb.kv_mem.keys[ix]);
            assert_eq!(a[step], b[step]);
            assert_eq!(sa.kv_mem.tokens[address(&sa, step)], a[step]);
        }
        let ar = side(&sa, ga, gb, &shared);
        let br = side(&sb, gb, ga, &shared);
        let q_a = &sa.kv_last.as_ref().unwrap().q_out[..KV_KEY_DIM];
        let q_b = &sb.kv_last.as_ref().unwrap().q_out[..KV_KEY_DIM];
        let cross = |q: &[i32], step: usize| {
            let key = &shared.iter().find(|(i, _)| *i == step).unwrap().1;
            kv_score(q.try_into().unwrap(), key)
        };
        let a_self = cross(q_a, ga);
        let a_other = cross(q_b, ga);
        let b_self = cross(q_b, gb);
        let b_other = cross(q_a, gb);
        let rank_for = |q: &[i32], goal: usize| {
            let keyed: Vec<_> = shared
                .iter()
                .map(|(step, key)| (*step, kv_score(q.try_into().unwrap(), key)))
                .collect();
            rank(&ranked(&keyed), goal)
        };
        assert_eq!(ar["score_own"], json!(a_self));
        assert_eq!(br["score_own"], json!(b_self));
        println!(
            "{}",
            json!({"id":id,"partner":j,"cohort":t["cohort"],"common":common,"fixed_keys":shared.len(),"query_l1":l1(q_a,q_b),
     "a":ar,"b":br,"a_gold_score_under_partner":a_other,"b_gold_score_under_partner":b_other,
     "a_gold_rank_under_partner":rank_for(q_b,ga),"b_gold_rank_under_partner":rank_for(q_a,gb),
     "a_gold_rank_under_own":rank_for(q_a,ga),"b_gold_rank_under_own":rank_for(q_b,gb),
     "a_margin_under_a":i64::from(cross(q_a,ga))-i64::from(cross(q_a,gb)),
     "a_margin_under_b":i64::from(cross(q_b,ga))-i64::from(cross(q_b,gb)),
     "a_gold_score_gain":i64::from(a_self)-i64::from(a_other),"b_gold_score_gain":i64::from(b_self)-i64::from(b_other),
     "query_conditioned_pair_contrast":i64::from(cross(q_a,ga))-i64::from(cross(q_a,gb))-i64::from(cross(q_b,ga))+i64::from(cross(q_b,gb))})
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tie_order_and_rank() {
        let a = ranked(&[(5, 3), (2, 3), (7, 4)]);
        assert_eq!(a, vec![(7, 4), (2, 3), (5, 3)]);
        assert_eq!(rank(&a, 5), 3);
    }
}
