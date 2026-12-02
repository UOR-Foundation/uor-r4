//! NCQ-001S.9: offline frozen-query/key counterfactual. NEVER mutates serving.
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
        .map(|x| u16::try_from(x.as_u64().unwrap()).unwrap())
        .collect()
}
fn address(s: &ButterflyV4FastSession, step: usize) -> usize {
    s.kv_mem
        .entry_step
        .iter()
        .enumerate()
        .find(|(i, x)| **x == step && *i >= s.kv_mem.start)
        .expect("original source address visible")
        .0
}
fn elected(scores: &[(usize, i32)]) -> Vec<(usize, i32)> {
    let mut ranked = scores.to_vec();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    ranked
}
fn rank(sorted: &[(usize, i32)], target: usize) -> usize {
    sorted.iter().position(|&(a, _)| a == target).unwrap() + 1
}
fn analyze(s: &ButterflyV4FastSession, gold: usize) -> Value {
    let k = s.kv_last.as_ref().unwrap();
    let q: &[i32; KV_KEY_DIM] = k.q_out[..KV_KEY_DIM].try_into().unwrap();
    let entries: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len())
        .map(|i| (i, kv_score(q, &s.kv_mem.keys[i])))
        .collect();
    let all = elected(&entries);
    let native = kv_top_k(&entries.iter().map(|&(_, z)| z).collect::<Vec<_>>());
    assert_eq!(
        native
            .iter()
            .map(|&(i, _)| i + s.kv_mem.start)
            .collect::<Vec<_>>(),
        k.picked
    );
    assert_eq!(native.iter().map(|&(_, z)| z).collect::<Vec<_>>(), k.z);
    assert_eq!(kv_sparsemax(&k.z).0, k.p);
    let target = address(s, gold);
    let frame = address(s, 4);
    let modified: Vec<_> = entries
        .iter()
        .copied()
        .filter(|&(i, _)| i != frame)
        .collect();
    let after = elected(&modified);
    let newtop: Vec<_> = after.iter().take(8).map(|&(_, v)| v).collect();
    let (weights, _) = kv_sparsemax(&newtop);
    let original_gold_support = k
        .picked
        .iter()
        .zip(&k.p)
        .find(|(i, _)| **i == target)
        .map_or(0, |(_, v)| *v);
    let modified_gold_support = after
        .iter()
        .take(8)
        .zip(&weights)
        .find(|((i, _), _)| *i == target)
        .map_or(0, |(_, v)| *v);
    let winner = |a: &[(usize, i32)]| s.kv_mem.entry_step[a[0].0];
    let top4: Vec<_> = all
        .iter()
        .take(4)
        .map(|&(i, z)| json!({"step":s.kv_mem.entry_step[i],"score":z}))
        .collect();
    json!({"gold_step":gold,"gold_is_frame":target==frame,"native_best_step":winner(&all),"ablate_best_step":winner(&after),
   "gold_rank_native":rank(&all,target),"gold_rank_ablate":if target==frame{Value::Null}else{json!(rank(&after,target))},
   "gold_support_native":original_gold_support,"gold_support_ablate":if target==frame{Value::Null}else{json!(modified_gold_support)},
   "native_top4":top4,"ablate_top8_steps":after.iter().take(8).map(|&(i,_)|s.kv_mem.entry_step[i]).collect::<Vec<_>>(),
   "ablate_winner_is_early":winner(&after)<=8,"native_weight_parity":true})
}
fn main() {
    let input = std::env::args().nth(1).expect("input directory");
    let ck = std::env::args().nth(2).expect("checkpoint");
    let m = ButterflyV4Prepared::from_model(
        &ButterflyV4Model::from_bytes(&fs::read(ck).unwrap()).unwrap(),
    )
    .unwrap();
    let p: Value =
        serde_json::from_slice(&fs::read(format!("{input}/projection.json")).unwrap()).unwrap();
    let prefixes: BTreeMap<u64, Vec<u16>> = p["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["id"].as_u64().unwrap(), tokens(&r["prefix"])))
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
        let mut base = m.new_session();
        for &tok in &a[..common] {
            m.step_greedy(tok, &mut base).unwrap();
        }
        let run = |p: &[u16]| {
            let mut s = base.clone();
            for &tok in &p[common..] {
                m.step_greedy(tok, &mut s).unwrap();
            }
            s
        };
        let sa = run(a);
        let sb = run(b);
        let golda = t["aligned"]["absolute_tokens"]["start"].as_u64().unwrap() as usize;
        let goldb = truth[&j]["aligned"]["absolute_tokens"]["start"]
            .as_u64()
            .unwrap() as usize;
        println!(
            "{}",
            json!({"id":id,"partner":j,"cohort":t["cohort"],"sides":[analyze(&sa,golda),analyze(&sb,goldb)]})
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordering() {
        let rows = elected(&[(2, 5), (0, 5), (1, 9)]);
        assert_eq!(rows, vec![(1, 9), (0, 5), (2, 5)]);
        assert_eq!(rank(&rows, 2), 3);
    }
}
