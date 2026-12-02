// Frozen native CPU diagnostic; truth is used only after inference.
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
fn ids(v: &Value) -> Vec<u16> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| u16::try_from(x.as_u64().unwrap()).unwrap())
        .collect()
}
fn l1(a: &[i32], b: &[i32]) -> i64 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(&x, &y)| (i64::from(x) - i64::from(y)).abs())
        .sum()
}
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let ck = std::env::args().nth(2).unwrap();
    let m = ButterflyV4Model::from_bytes(&fs::read(ck).unwrap()).unwrap();
    let m = ButterflyV4Prepared::from_model(&m).unwrap();
    let projection: Value =
        serde_json::from_slice(&fs::read(format!("{p}/projection.json")).unwrap()).unwrap();
    let truth: BTreeMap<u64, Value> = fs::read_to_string(format!("{p}/truth.jsonl"))
        .unwrap()
        .lines()
        .map(|s| {
            let v: Value = serde_json::from_str(s).unwrap();
            (v["id"].as_u64().unwrap(), v)
        })
        .collect();
    let prefixes: BTreeMap<_, _> = projection["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["id"].as_u64().unwrap(), ids(&r["prefix"])))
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
        for &x in &a[..common] {
            m.step_greedy(x, &mut base).unwrap();
        }
        let run = |p: &[u16]| {
            let mut s = base.clone();
            let mut next = None;
            for &x in &p[common..] {
                next = Some(m.step_greedy(x, &mut s).unwrap());
            }
            (s, next)
        };
        let (sa, na) = run(a);
        let (sb, nb) = run(b);
        // Causal intervention: insert two real content tokens after the role prefix,
        // shifting every original source occurrence by +2 without altering their IDs.
        // New insertion uses ordinary in-vocabulary content from the SAME prompt,
        // but guaranteed different from its existing first content ID.
        let foreign = a[6..common]
            .iter()
            .copied()
            .find(|&x| x != a[4] && x != a[5])
            .expect("independent ordinary insertion token");
        let pad: [u16; 2] = [foreign, foreign];
        assert_ne!(pad[0], a[4]);
        let shifted = |tokens: &[u16]| {
            let mut out = tokens[..4].to_vec();
            out.extend_from_slice(&pad);
            out.extend_from_slice(&tokens[4..]);
            out
        };
        let a_shift = shifted(a);
        let b_shift = shifted(b);
        let run_shift = |tokens: &[u16]| {
            let mut ss = m.new_session();
            let mut n = 0;
            for &x in tokens {
                n = m.step_greedy(x, &mut ss).unwrap();
            }
            (ss, n)
        };
        let (sa_shift, na_shift) = run_shift(&a_shift);
        let (sb_shift, nb_shift) = run_shift(&b_shift);
        let carry: i64 = sa.carry.iter().zip(&sb.carry).map(|(a, b)| l1(a, b)).sum();
        let shift: i64 = sa
            .shift_hist
            .iter()
            .zip(&sb.shift_hist)
            .map(|(a, b)| l1(a, b))
            .sum();
        let ga = t["aligned"]["absolute_tokens"]["start"].as_u64();
        let gb = truth[&j]["aligned"]["absolute_tokens"]["start"].as_u64();
        let mut margins = Vec::new();
        for (s, own, other, p, next, tr, shifted_s, shifted_next, shifted_p) in [
            (&sa, ga, gb, a, na, t, &sa_shift, na_shift, &a_shift),
            (
                &sb, gb, ga, b, nb, &truth[&j], &sb_shift, nb_shift, &b_shift,
            ),
        ] {
            let mut r = json!({"next":next,"gold_token":tr["original"][0],"opening_correct":next.map(|n|json!(n)==tr["original"][0])});
            if let (Some(g), Some(h), Some(k)) = (own, other, s.kv_last.as_ref()) {
                let (g, h) = (g as usize, h as usize);
                if g < common && h < common && g != h {
                    let lookup = |pos| {
                        s.kv_mem
                            .entry_step
                            .iter()
                            .enumerate()
                            .find(|(i, x)| **x == pos && *i >= s.kv_mem.start)
                            .map(|(i, _)| i)
                    };
                    if let (Some(i), Some(j)) = (lookup(g), lookup(h)) {
                        assert_eq!(s.kv_mem.tokens[i], p[g]);
                        assert_eq!(s.kv_mem.tokens[j], p[h]);
                        let q: &[i32; KV_KEY_DIM] = k.q_out[..KV_KEY_DIM].try_into().unwrap();
                        let score = |i| kv_score(q, &s.kv_mem.keys[i]);
                        let support = |i| {
                            k.picked
                                .iter()
                                .zip(&k.p)
                                .find(|(x, _)| **x == i)
                                .map_or(0, |(_, p)| *p)
                        };
                        let scores: Vec<_> =
                            (s.kv_mem.start..s.kv_mem.keys.len()).map(score).collect();
                        let top = kv_top_k(&scores);
                        let z: Vec<_> = top.iter().map(|&(_, v)| v).collect();
                        let (weights, _) = kv_sparsemax(&z);
                        assert_eq!(
                            top.iter()
                                .map(|&(a, _)| a + s.kv_mem.start)
                                .collect::<Vec<_>>(),
                            k.picked
                        );
                        assert_eq!(z, k.z);
                        assert_eq!(weights, k.p);
                        let rank = 1 + scores
                            .iter()
                            .enumerate()
                            .filter(|&(a, v)| {
                                *v > score(i) || (*v == score(i) && a + s.kv_mem.start < i)
                            })
                            .count();
                        let best = top[0].0 + s.kv_mem.start;
                        let q_norm2: i128 = q.iter().map(|&v| i128::from(v) * i128::from(v)).sum();
                        let key_norm2 = |index: usize| -> i128 {
                            s.kv_mem.keys[index]
                                .iter()
                                .map(|&v| i128::from(v) * i128::from(v))
                                .sum()
                        };
                        let dot = |index: usize| -> i128 {
                            q.iter()
                                .zip(&s.kv_mem.keys[index])
                                .map(|(&a, &b)| i128::from(a) * i128::from(b))
                                .sum()
                        };
                        let g_norm = key_norm2(i);
                        let b_norm = key_norm2(best);
                        let normalized_cmp = dot(i) * dot(i) * b_norm;
                        let normalized_other = dot(best) * dot(best) * g_norm;
                        let signed_cos = |index: usize| -> f64 {
                            let n = key_norm2(index);
                            if n == 0 || q_norm2 == 0 {
                                0.0
                            } else {
                                dot(index) as f64 / ((n as f64 * q_norm2 as f64).sqrt())
                            }
                        };
                        let key_norms: Vec<i128> = (s.kv_mem.start..s.kv_mem.keys.len())
                            .map(key_norm2)
                            .collect();
                        let rank_norm = 1 + key_norms
                            .iter()
                            .enumerate()
                            .filter(|&(idx, n)| {
                                *n > g_norm || (*n == g_norm && idx + s.kv_mem.start < i)
                            })
                            .count();
                        let higher_magnitude = key_norms.iter().filter(|&&n| n > g_norm).count();
                        r["q_norm2"] = json!(q_norm2.to_string());
                        r["gold_key_norm2"] = json!(g_norm.to_string());
                        r["best_key_norm2"] = json!(b_norm.to_string());
                        r["gold_key_magnitude_rank"] = json!(rank_norm);
                        r["higher_magnitude_keys"] = json!(higher_magnitude);
                        r["gold_cosine"] = json!(signed_cos(i));
                        r["best_cosine"] = json!(signed_cos(best));
                        r["gold_vs_best_cosine_higher"] = json!(signed_cos(i) > signed_cos(best));
                        r["gold_vs_best_norm_higher"] = json!(normalized_cmp > normalized_other);
                        // Diagnostic cosine-ranking across the ENTIRE visible memory, not merely
                        // comparing with the dot-product winner. f64 never enters native inference.
                        let angles: Vec<f64> = (s.kv_mem.start..s.kv_mem.keys.len())
                            .map(signed_cos)
                            .collect();
                        let ranked = |idx: usize| {
                            let value = angles[idx - s.kv_mem.start];
                            1 + angles
                                .iter()
                                .enumerate()
                                .filter(|&(j, &v)| {
                                    v > value || (v == value && j + s.kv_mem.start < idx)
                                })
                                .count()
                        };
                        let cosine_winner = (s.kv_mem.start..s.kv_mem.keys.len())
                            .max_by(|&a, &b| {
                                angles[a - s.kv_mem.start]
                                    .total_cmp(&angles[b - s.kv_mem.start])
                                    .then_with(|| b.cmp(&a))
                            })
                            .unwrap();
                        r["gold_cosine_rank"] = json!(ranked(i));
                        r["cosine_winner_step"] = json!(s.kv_mem.entry_step[cosine_winner]);
                        r["cosine_winner_token"] = json!(s.kv_mem.tokens[cosine_winner]);
                        r["cosine_winner_equals_native"] = json!(cosine_winner == best);
                        r["cosine_winner_norm2"] = json!(key_norm2(cosine_winner).to_string());
                        r["rank"] = json!(rank);
                        r["visible"] = json!(scores.len());
                        r["in_top_k"] = json!(k.picked.contains(&i));
                        r["best_step"] = json!(s.kv_mem.entry_step[best]);
                        r["best_token"] = json!(s.kv_mem.tokens[best]);
                        r["best_in_common_prefix"] = json!(s.kv_mem.entry_step[best] < common);
                        r["best_gap"] = json!(i64::from(score(best)) - i64::from(score(i)));
                        r["sparse_threshold"] = json!(i64::from(z[0]) - i64::from(weights[0]));
                        // Shifted run is an intervention, not a valid natural-language grade.
                        let sh = shifted_s.kv_last.as_ref().unwrap();
                        let qshift: &[i32; KV_KEY_DIM] = sh.q_out[..KV_KEY_DIM].try_into().unwrap();
                        let keys = &shifted_s.kv_mem;
                        let shift_scores: Vec<_> = (keys.start..keys.keys.len())
                            .map(|k| kv_score(qshift, &keys.keys[k]))
                            .collect();
                        let shift_top = kv_top_k(&shift_scores);
                        assert_eq!(
                            shift_top
                                .iter()
                                .map(|&(j, _)| j + keys.start)
                                .collect::<Vec<_>>(),
                            sh.picked
                        );
                        assert_eq!(shift_top.iter().map(|&(_, v)| v).collect::<Vec<_>>(), sh.z);
                        assert_eq!(kv_sparsemax(&sh.z).0, sh.p);
                        let shift_best = shift_top[0].0 + keys.start;
                        let shifted_gold_step = g + 2;
                        let shifted_gold = (keys.start..keys.keys.len())
                            .find(|&ii| keys.entry_step[ii] == shifted_gold_step)
                            .unwrap();
                        assert_eq!(keys.tokens[shifted_gold], shifted_p[shifted_gold_step]);
                        let shifted_score = shift_scores[shifted_gold - keys.start];
                        let shift_rank = 1 + shift_scores
                            .iter()
                            .enumerate()
                            .filter(|&(j, &v)| {
                                v > shifted_score
                                    || (v == shifted_score && j + keys.start < shifted_gold)
                            })
                            .count();
                        r["shifted_best_step"] = json!(keys.entry_step[shift_best]);
                        r["shifted_best_token"] = json!(keys.tokens[shift_best]);
                        r["shifted_gold_rank"] = json!(shift_rank);
                        r["shifted_gold_support"] = json!(sh
                            .picked
                            .iter()
                            .zip(&sh.p)
                            .find(|(idx, _)| **idx == shifted_gold)
                            .map_or(0, |(_, p)| *p));
                        r["shifted_first_content_token"] = json!(shifted_p[4]);
                        r["original_first_content_token"] = json!(p[4]);
                        r["shifted_winner_is_inserted"] = json!(
                            keys.entry_step[shift_best] == 4 || keys.entry_step[shift_best] == 5
                        );
                        r["shifted_winner_is_original_content_start"] =
                            json!(keys.entry_step[shift_best] == 6);
                        r["shifted_winner_same_token_as_original_start"] =
                            json!(keys.tokens[shift_best] == p[4]);
                        r["shifted_next"] = json!(shifted_next);
                        r["shifted_prefix_len"] = json!(shifted_p.len());
                        r["parity"] = json!(true);
                        r["margin"] = json!(i64::from(score(i)) - i64::from(score(j)));
                        r["gold_score"] = json!(score(i));
                        r["gold_support"] = json!(support(i));
                        r["partner_support"] = json!(support(j));
                        r["gate"] = json!(k.g);
                    }
                }
            }
            margins.push(r);
        }
        println!(
            "{}",
            json!({"id":id,"partner":j,"cohort":t["cohort"],"common":common,"lengths":[a.len(),b.len()],"carry_l1":carry,"shift_l1":shift,"coarse_l1":l1(sa.last_hidden_coarse_q15(),sb.last_hidden_coarse_q15()),"fine_l1":l1(sa.last_hidden_fine_q15(),sb.last_hidden_fine_q15()),"sides":margins})
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distance() {
        assert_eq!(l1(&[i32::MIN, 2], &[i32::MAX, 0]), 4294967297);
    }
}
