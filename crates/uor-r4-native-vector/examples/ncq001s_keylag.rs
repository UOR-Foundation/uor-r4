//! Frozen CPU diagnostic: provenance of first-content memory key and later query.
//! The intervention replaces (does not insert) the original step-4 content token.
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4FastSession, ButterflyV4Model, ButterflyV4Prepared},
};
fn tokens(v: &Value) -> Vec<u16> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|v| u16::try_from(v.as_u64().unwrap()).unwrap())
        .collect()
}
fn index(s: &ButterflyV4FastSession, step: usize) -> usize {
    s.kv_mem
        .entry_step
        .iter()
        .enumerate()
        .find(|(i, x)| **x == step && *i >= s.kv_mem.start)
        .unwrap()
        .0
}
fn distance(a: &[i32], b: &[i32]) -> i64 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| (i64::from(x) - i64::from(y)).abs())
        .sum()
}
fn cosine(a: &[i32], b: &[i32]) -> f64 {
    let dot: i128 = a
        .iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum();
    let norm = |v: &[i32]| -> i128 { v.iter().map(|&x| i128::from(x) * i128::from(x)).sum() };
    let n = norm(a) * norm(b);
    if n == 0 {
        0.0
    } else {
        dot as f64 / (n as f64).sqrt()
    }
}
fn observe(s: &ButterflyV4FastSession, gold: usize, frame_key: &[i32]) -> Value {
    let kv = s.kv_last.as_ref().unwrap();
    let q: &[i32; KV_KEY_DIM] = kv.q_out[..KV_KEY_DIM].try_into().unwrap();
    let score = |i: usize| kv_score(q, &s.kv_mem.keys[i]);
    let scores: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len()).map(score).collect();
    let top = kv_top_k(&scores);
    assert_eq!(
        top.iter()
            .map(|&(i, _)| i + s.kv_mem.start)
            .collect::<Vec<_>>(),
        kv.picked
    );
    assert_eq!(top.iter().map(|&(_, z)| z).collect::<Vec<_>>(), kv.z);
    assert_eq!(kv_sparsemax(&kv.z).0, kv.p);
    let k4 = index(s, 4);
    let k5 = index(s, 5);
    assert_eq!(s.kv_mem.keys[k4], frame_key);
    let winner = top[0].0 + s.kv_mem.start;
    let g = index(s, gold);
    let gs = score(g);
    let rank = 1 + scores
        .iter()
        .enumerate()
        .filter(|&(j, &v)| v > gs || (v == gs && j + s.kv_mem.start < g))
        .count();
    json!({"winner_step":s.kv_mem.entry_step[winner],"winner_token":s.kv_mem.tokens[winner],
      "gold_rank":rank,"gold_support":kv.picked.iter().zip(&kv.p).find(|(&i,_)|i==g).map_or(0,|(_, &w)|w),
      "key4_score":score(k4),"key5_score":score(k5),"key4_cos":cosine(q,frame_key),
      "key5_cos":cosine(q,&s.kv_mem.keys[k5]),"gold_cos":cosine(q,&s.kv_mem.keys[g]),
      "key4_token":s.kv_mem.tokens[k4],"key5_token":s.kv_mem.tokens[k5],
      "key4_fingerprint":format!("{:?}",&s.kv_mem.keys[k4][..4]),
      "query_l1_to_key4":distance(q,frame_key),"key4_first_content":s.kv_mem.entry_step[k4]==4})
}
fn main() {
    let input = std::env::args().nth(1).expect("input directory");
    let ckpt = std::env::args().nth(2).expect("frozen checkpoint");
    let model = ButterflyV4Prepared::from_model(
        &ButterflyV4Model::from_bytes(&fs::read(ckpt).unwrap()).unwrap(),
    )
    .unwrap();
    let p: Value =
        serde_json::from_slice(&fs::read(format!("{input}/projection.json")).unwrap()).unwrap();
    let truth: BTreeMap<u64, Value> = fs::read_to_string(format!("{input}/truth.jsonl"))
        .unwrap()
        .lines()
        .map(|l| {
            let x: Value = serde_json::from_str(l).unwrap();
            (x["id"].as_u64().unwrap(), x)
        })
        .collect();
    let all: BTreeMap<u64, Vec<u16>> = p["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["id"].as_u64().unwrap(), tokens(&r["prefix"])))
        .collect();
    let frame_tokens = &all[&0][..4];
    let mut frame = model.new_session();
    for &t in frame_tokens {
        model.step_greedy(t, &mut frame).unwrap();
    }
    let frame_key = frame.kv_last.as_ref().unwrap().c_out[..KV_KEY_DIM].to_vec();
    assert!(frame_key.iter().any(|&v| v != 0));
    for (&id, t) in &truth {
        if t["domain"] != "squad" {
            continue;
        }
        let orig = &all[&id];
        assert_eq!(&orig[..4], frame_tokens);
        let gold = t["aligned"]["absolute_tokens"]["start"].as_u64().unwrap() as usize;
        let foreign = orig[6..]
            .iter()
            .copied()
            .find(|&x| x != orig[4] && x != orig[5])
            .unwrap();
        let mut changed = orig.clone();
        changed[4] = foreign;
        // Examine the key attached to the replacement token and the following token.
        let mut a = frame.clone();
        let mut b = frame.clone();
        model.step_greedy(orig[4], &mut a).unwrap();
        model.step_greedy(foreign, &mut b).unwrap();
        let k4a = index(&a, 4);
        let k4b = index(&b, 4);
        assert_eq!(&a.kv_mem.keys[k4a][..], &frame_key[..]);
        assert_eq!(a.kv_mem.keys[k4a], b.kv_mem.keys[k4b]);
        let first_carry_delta: i64 = a
            .carry
            .iter()
            .zip(&b.carry)
            .map(|(x, y)| distance(x, y))
            .sum();
        let first_query_delta = distance(
            &a.kv_last.as_ref().unwrap().q_out,
            &b.kv_last.as_ref().unwrap().q_out,
        );
        for pos in 5..orig.len() {
            model.step_greedy(orig[pos], &mut a).unwrap();
            model.step_greedy(changed[pos], &mut b).unwrap();
        }
        let k5a = index(&a, 5);
        let k5b = index(&b, 5);
        let o = observe(&a, gold, &frame_key);
        let r = observe(&b, gold, &frame_key);
        println!(
            "{}",
            json!({"id":id,"cohort":t["cohort"],"frame":frame_tokens,
            "first_token_original":orig[4],"first_token_replaced":foreign,"gold_address":gold,
            "gold_content_altered":gold==4,"same_first_content_key":a.kv_mem.keys[index(&a,4)]==b.kv_mem.keys[index(&b,4)],
            "key5_l1":distance(&a.kv_mem.keys[k5a],&b.kv_mem.keys[k5b]),
            "first_carry_l1":first_carry_delta,"first_query_l1":first_query_delta,
            "last_query_l1":distance(&a.kv_last.as_ref().unwrap().q_out,&b.kv_last.as_ref().unwrap().q_out),
            "original":o,"replacement":r})
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry() {
        assert_eq!(distance(&[1, -2], &[3, 4]), 8);
        assert!((cosine(&[1, 0], &[1, 0]) - 1.0).abs() < 1e-9);
    }
}
