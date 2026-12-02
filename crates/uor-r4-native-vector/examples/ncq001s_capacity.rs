//! S.11: offline, label-conditioned geometry capacity ONLY. Never inference.
//! The oracle uses each frozen key as its own query; this explicitly leaks the
//! answer's source address and cannot support claims about question understanding.
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4FastSession, ButterflyV4Model, ButterflyV4Prepared},
};
fn ids(v: &Value) -> Vec<u16> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| u16::try_from(x.as_u64().unwrap()).unwrap())
        .collect()
}
fn source_idx(s: &ButterflyV4FastSession, step: usize) -> usize {
    s.kv_mem
        .entry_step
        .iter()
        .enumerate()
        .find(|(i, t)| **t == step && *i >= s.kv_mem.start)
        .expect("source occurrence present")
        .0
}
fn top_rank(scores: &[(usize, i32)], target: usize) -> usize {
    let score = scores.iter().find(|(i, _)| *i == target).unwrap().1;
    1 + scores
        .iter()
        .filter(|(i, s)| *s > score || (*s == score && *i < target))
        .count()
}
fn qscale(q: &[i32; KV_KEY_DIM], key: &[i32; KV_KEY_DIM]) -> i128 {
    q.iter()
        .zip(key)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum()
}
fn norm2(key: &[i32; KV_KEY_DIM]) -> i128 {
    qscale(key, key)
}
fn cosine(x: &[i32; KV_KEY_DIM], y: &[i32; KV_KEY_DIM]) -> f64 {
    let den = norm2(x) * norm2(y);
    if den == 0 {
        0.0
    } else {
        qscale(x, y) as f64 / (den as f64).sqrt()
    }
}
fn rank_cos(keys: &[(usize, [i32; KV_KEY_DIM])], gold: usize) -> usize {
    let q = keys.iter().find(|(step, _)| *step == gold).unwrap().1;
    let target = cosine(&q, &q);
    1 + keys
        .iter()
        .filter(|(step, key)| {
            cosine(&q, key) > target || (cosine(&q, key) == target && *step < gold)
        })
        .count()
}
fn oracle(
    s: &ButterflyV4FastSession,
    shared: &[(usize, [i32; KV_KEY_DIM])],
    gold: usize,
    partner: usize,
) -> Value {
    let k = shared.iter().find(|(step, _)| *step == gold).unwrap().1;
    let other = shared.iter().find(|(step, _)| *step == partner).unwrap().1;
    let n = shared.len();
    let exact_duplicates = shared
        .iter()
        .filter(|(_, candidate)| candidate == &k)
        .count();
    let other_exact = k == other;
    let q: &[i32; KV_KEY_DIM] = s.kv_last.as_ref().unwrap().q_out[..KV_KEY_DIM]
        .try_into()
        .unwrap();
    let actual_scores: Vec<_> = shared
        .iter()
        .map(|(i, key)| (*i, kv_score(q, key)))
        .collect();
    let actual_rank = top_rank(&actual_scores, gold);
    let inner = shared
        .iter()
        .map(|(i, candidate)| (*i, kv_score(&k, candidate)))
        .collect::<Vec<_>>();
    let scalar_rank = top_rank(&inner, gold);
    let normal_rank = rank_cos(shared, gold);
    // Exact integer maximum-margin control. Every other key is a distractor.
    // No learned parameters, gradients, synthetic semantic role or serving hook.
    let target_cos = cosine(&k, &k);
    let max_rival_cos = shared
        .iter()
        .filter(|(i, _)| *i != gold)
        .map(|(_, v)| cosine(&k, v))
        .fold(f64::NEG_INFINITY, f64::max);
    json!({"gold_step":gold,"partner_step":partner,"population":n,
  "gold_norm2":norm2(&k).to_string(),"exact_duplicate_keys":exact_duplicates,
  "partner_same_key":other_exact,"key_l1_partner":k.iter().zip(other.iter()).map(|(&x,&y)|(i64::from(x)-i64::from(y)).abs()).sum::<i64>(),
  "learned_query_rank":actual_rank,"self_dot_oracle_rank":scalar_rank,"cosine_oracle_rank":normal_rank,
  "cosine_target":target_cos,"max_rival_cosine":max_rival_cos,
  "cosine_margin":target_cos-max_rival_cos,
  "self_dot_target_score":inner.iter().find(|(i,_)|*i==gold).unwrap().1,
  "self_dot_best_step":inner.iter().max_by(|a,b|a.1.cmp(&b.1).then_with(||b.0.cmp(&a.0))).unwrap().0})
}
fn main() {
    let input = std::env::args().nth(1).expect("inputs");
    let ck = std::env::args().nth(2).expect("checkpoint");
    let model = ButterflyV4Prepared::from_model(
        &ButterflyV4Model::from_bytes(&fs::read(ck).unwrap()).unwrap(),
    )
    .unwrap();
    let projection: Value =
        serde_json::from_slice(&fs::read(format!("{input}/projection.json")).unwrap()).unwrap();
    let data: BTreeMap<u64, Vec<u16>> = projection["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["id"].as_u64().unwrap(), ids(&r["prefix"])))
        .collect();
    let truth: BTreeMap<u64, Value> = fs::read_to_string(format!("{input}/truth.jsonl"))
        .unwrap()
        .lines()
        .map(|r| {
            let v: Value = serde_json::from_str(r).unwrap();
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
        let a = &data[&id];
        let b = &data[&j];
        let common = a.iter().zip(b).take_while(|(x, y)| x == y).count();
        let ga = t["aligned"]["absolute_tokens"]["start"].as_u64().unwrap() as usize;
        let gb = truth[&j]["aligned"]["absolute_tokens"]["start"]
            .as_u64()
            .unwrap() as usize;
        assert!(ga < common && gb < common && ga != gb);
        let mut root = model.new_session();
        for &tok in &a[..common] {
            model.step_greedy(tok, &mut root).unwrap();
        }
        let run = |seq: &[u16]| {
            let mut s = root.clone();
            for &tok in &seq[common..] {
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
            .map(|(idx, step)| (*step, sa.kv_mem.keys[idx]))
            .collect();
        assert!(shared.len() >= 8);
        for (step, key) in &shared {
            let i = source_idx(&sb, *step);
            assert_eq!(*key, sb.kv_mem.keys[i]);
        }
        for s in [&sa, &sb] {
            let cache = s.kv_last.as_ref().unwrap();
            let q: &[i32; KV_KEY_DIM] = cache.q_out[..KV_KEY_DIM].try_into().unwrap();
            let scores: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len())
                .map(|i| kv_score(q, &s.kv_mem.keys[i]))
                .collect();
            let top = kv_top_k(&scores);
            assert_eq!(
                top.iter()
                    .map(|&(i, _)| i + s.kv_mem.start)
                    .collect::<Vec<_>>(),
                cache.picked
            );
            assert_eq!(top.iter().map(|&(_, s)| s).collect::<Vec<_>>(), cache.z);
            assert_eq!(kv_sparsemax(&cache.z).0, cache.p);
        }
        println!(
            "{}",
            json!({"id":id,"partner":j,"cohort":t["cohort"],"common":common,"fixed_keys":shared.len(),
  "a":oracle(&sa,&shared,ga,gb),"b":oracle(&sb,&shared,gb,ga)})
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_keys() {
        let keys = vec![(2, [1; KV_KEY_DIM]), (5, [-1; KV_KEY_DIM])];
        assert_eq!(rank_cos(&keys, 2), 1);
        assert_eq!(rank_cos(&keys, 5), 1);
    }
}
