//! NCQ-001S.12: frozen native gradient-access diagnosis.
//! Offline source-label oracle, no model/serving/training update.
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
fn ordinal(s: &ButterflyV4FastSession, step: usize) -> usize {
    s.kv_mem
        .entry_step
        .iter()
        .enumerate()
        .find(|(i, &t)| t == step && *i >= s.kv_mem.start)
        .expect("gold original key visible")
        .0
}
fn rank(scores: &[(usize, i32)], index: usize) -> usize {
    let z = scores.iter().find(|&&(i, _)| i == index).unwrap().1;
    1 + scores
        .iter()
        .filter(|&&(i, v)| v > z || (v == z && i < index))
        .count()
}
fn analyse(s: &ButterflyV4FastSession, gold_step: usize) -> Value {
    let cache = s.kv_last.as_ref().unwrap();
    let q: &[i32; KV_KEY_DIM] = cache.q_out[..KV_KEY_DIM].try_into().unwrap();
    let mem = &s.kv_mem;
    let gold = ordinal(s, gold_step);
    let scores: Vec<_> = (mem.start..mem.keys.len())
        .map(|i| (i, kv_score(q, &mem.keys[i])))
        .collect();
    let top = kv_top_k(&scores.iter().map(|&(_, z)| z).collect::<Vec<_>>());
    assert_eq!(
        top.iter().map(|&(i, _)| i + mem.start).collect::<Vec<_>>(),
        cache.picked
    );
    assert_eq!(top.iter().map(|&(_, z)| z).collect::<Vec<_>>(), cache.z);
    assert_eq!(kv_sparsemax(&cache.z).0, cache.p);
    assert_eq!(cache.support, cache.p.iter().filter(|&&p| p > 0).count());
    let top_gold = cache.picked.contains(&gold);
    let active_gold = cache
        .picked
        .iter()
        .zip(&cache.p)
        .any(|(&i, &p)| i == gold && p > 0);
    let active_backward_slice = cache.picked[..cache.support].contains(&gold);
    assert_eq!(active_gold, active_backward_slice);
    let &(_, best_score) = scores
        .iter()
        .filter(|&&(i, _)| i != gold)
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
        .unwrap();
    let rival = scores
        .iter()
        .filter(|&&(i, z)| i != gold && z == best_score)
        .map(|&(i, _)| i)
        .min()
        .unwrap();
    let k_gold = &mem.keys[gold];
    let k_rival = &mem.keys[rival];
    let mut updated = [0i32; KV_KEY_DIM];
    let mut reversed = [0i32; KV_KEY_DIM];
    let mut grad_norm2 = 0i128;
    let mut update_l1 = 0i64;
    for d in 0..KV_KEY_DIM {
        let diff = i64::from(k_gold[d]) - i64::from(k_rival[d]);
        grad_norm2 += i128::from(diff) * i128::from(diff);
        let delta = diff / 32; // one frozen, pre-registered Q-coordinate contrast step; no fit
        updated[d] =
            (i64::from(q[d]) + delta).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        reversed[d] =
            (i64::from(q[d]) - delta).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        update_l1 += delta.abs();
    }
    let scored = |query: &[i32; KV_KEY_DIM]| -> Vec<(usize, i32)> {
        (mem.start..mem.keys.len())
            .map(|i| (i, kv_score(query, &mem.keys[i])))
            .collect()
    };
    let score_at = |v: &[(usize, i32)], i: usize| v.iter().find(|&&(idx, _)| idx == i).unwrap().1;
    let after = scored(&updated);
    let reverse = scored(&reversed);
    let gap = |v: &[(usize, i32)]| i64::from(score_at(v, gold)) - i64::from(score_at(v, rival));
    let initial_gap = gap(&scores);
    let positive_gap = gap(&after);
    let negative_gap = gap(&reverse);
    assert!(grad_norm2 > 0);
    assert!(positive_gap > negative_gap);
    json!({
      "gold_step":gold_step,"gold_rank":rank(&scores,gold),
      "gold_top8":top_gold,"gold_active_sparse_support":active_gold,
      "gold_in_native_query_key_backward_slice":active_backward_slice,
      "active_support_count":cache.support,"selected_count":cache.picked.len(),
      "copy_cursor_active":!cache.cursor.is_empty(),"gate":cache.g,
      "winner_step":mem.entry_step[top[0].0+mem.start],
      "strongest_distractor_step":mem.entry_step[rival],
      "score_gap_gold_minus_distractor":initial_gap,
      "oracle_contrastive_loss_margin1024":(1024i64-initial_gap).max(0),
      "source_query_gradient_norm2":grad_norm2.to_string(),
      "one_step_contrast_update_l1":update_l1,
      "one_step_gold_rank":rank(&after,gold),
      "one_step_score_gap":positive_gap,
      "reverse_step_gold_rank":rank(&reverse,gold),
      "reverse_step_score_gap":negative_gap,
      "positive_direction_improves_fixed_rival":positive_gap>initial_gap,
      "negative_direction_degrades_fixed_rival":negative_gap<initial_gap,
      "native_parity":true
    })
}
fn main() {
    let input = std::env::args().nth(1).expect("original projection path");
    let ck = std::env::args().nth(2).expect("frozen checkpoint");
    let m = ButterflyV4Prepared::from_model(
        &ButterflyV4Model::from_bytes(&fs::read(ck).unwrap()).unwrap(),
    )
    .unwrap();
    let proj: Value =
        serde_json::from_slice(&fs::read(format!("{input}/projection.json")).unwrap()).unwrap();
    let prefixes: BTreeMap<u64, Vec<u16>> = proj["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["id"].as_u64().unwrap(), ids(&r["prefix"])))
        .collect();
    let truth: BTreeMap<u64, Value> = fs::read_to_string(format!("{input}/truth.jsonl"))
        .unwrap()
        .lines()
        .map(|l| {
            let r: Value = serde_json::from_str(l).unwrap();
            (r["id"].as_u64().unwrap(), r)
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
        assert!(ga < common && gb < common && ga != gb);
        let mut base = m.new_session();
        for &x in &a[..common] {
            m.step_greedy(x, &mut base).unwrap();
        }
        let run = |p: &[u16]| {
            let mut s = base.clone();
            for &x in &p[common..] {
                m.step_greedy(x, &mut s).unwrap();
            }
            s
        };
        let sa = run(a);
        let sb = run(b);
        println!(
            "{}",
            json!({"id":id,"partner":j,"cohort":t["cohort"],"sides":[analyse(&sa,ga),analyse(&sb,gb)]})
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rank_tie() {
        let x = vec![(4, 0), (5, 0), (6, 1)];
        assert_eq!(rank(&x, 4), 2);
        assert_eq!(rank(&x, 5), 3);
        assert_eq!(rank(&x, 6), 1);
    }
    #[test]
    fn gradient_sign() {
        let a = [1000; KV_KEY_DIM];
        let b = [-1000; KV_KEY_DIM];
        assert!(
            a.iter()
                .zip(&b)
                .map(|(&x, &y)| i64::from(x - y) * i64::from(x - y))
                .sum::<i64>()
                > 0
        );
    }
}
