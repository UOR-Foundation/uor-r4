//! AR-015 research-only original integer geometric-to-lexical residual law.
//! This is a read-only counterfactual on previously archived native observations.
//! No model, target-conditioned source address or checkpoint is loaded.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_copy_coarse, kv_copy_fine, kv_mix_heads, kv_score},
    butterfly_rotor::{quat_conj_q15, quat_mul_q15, ACT_CLAMP, Q15_ONE},
};
const A13: &str = "44b6a1a1d5c310e5f0f7a6825f1ad8e5f9e71562b1e35d6c542390b0e33e2e35";
const A09: &str = "ceb35efe267cb812b537f8a8a3d3f2ce579c68aa6d83445bdb3c5ea497cf1eb1";
const Q8: [[i32; 4]; 8] = [
    [Q15_ONE, 0, 0, 0],
    [-Q15_ONE, 0, 0, 0],
    [0, Q15_ONE, 0, 0],
    [0, -Q15_ONE, 0, 0],
    [0, 0, Q15_ONE, 0],
    [0, 0, -Q15_ONE, 0],
    [0, 0, 0, Q15_ONE],
    [0, 0, 0, -Q15_ONE],
];
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn read(p: &str, expected: &str) -> Vec<Value> {
    let b = fs::read(p).unwrap();
    assert_eq!(sha(&b), expected, "pinned native evidence SHA");
    String::from_utf8(b)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}
fn i(v: &Value) -> i32 {
    i32::try_from(v.as_i64().unwrap()).unwrap()
}
fn u(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
fn v32(v: &Value) -> Vec<i32> {
    v.as_array().unwrap().iter().map(i).collect()
}
fn slots(v: &Value) -> Vec<(usize, i32)> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| (u(&r[0]), i(&r[1])))
        .collect()
}
fn rotate(x: &[i32], g: [i32; 4]) -> Vec<i32> {
    assert_eq!(x.len() % 4, 0);
    x.chunks_exact(4)
        .flat_map(|v| quat_mul_q15(g, [v[0], v[1], v[2], v[3]]))
        .collect()
}
fn score(x: &[i32], y: &[i32]) -> i32 {
    kv_score(x.try_into().unwrap(), y.try_into().unwrap())
}
fn round15(x: i64) -> i64 {
    (x + (1 << 14)) >> 15
}
fn argbest(x: &[i32], admissible: &[bool]) -> usize {
    assert_eq!(x.len(), 64);
    assert_eq!(admissible.len(), 64);
    (0..64)
        .filter(|&c| admissible[c])
        .max_by(|&a, &b| x[a].cmp(&x[b]).then_with(|| b.cmp(&a)))
        .unwrap()
}
fn lift(raw: &[i32], gates: &[i32], slots_per_head: &[Vec<(usize, i32)>], gain: i32) -> [i32; 64] {
    assert_eq!(raw.len(), 64);
    assert_eq!(gates.len(), slots_per_head.len());
    assert!(gain == 0 || gain == 1 || gain == 2);
    assert!(gates.iter().all(|&g| (0..=32768).contains(&g)));
    let c: Vec<[i32; 64]> = slots_per_head.iter().map(|s| kv_copy_coarse(s)).collect();
    let mut out = [0i32; 64];
    for cell in 0..64 {
        let mut weighted = 0i64;
        for (j, coarse) in c.iter().enumerate() {
            weighted += i64::from(gates[j]) * i64::from(coarse[cell]);
        }
        let boost = round15(weighted);
        out[cell] = (i64::from(raw[cell]) + i64::from(gain) * boost)
            .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    }
    out
}
fn invariance(a09: &[Value]) -> (usize, usize, usize) {
    let rows = a09
        .iter()
        .filter(|r| r["stage"] == "model_row")
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 24);
    let mut checks = 0;
    let mut nonclipped = 0;
    let mut relative = 0usize;
    for row in rows {
        let q = v32(&row["native_q64"]);
        for j in 0..2 {
            let k = v32(&row["native_k64"][j]);
            let baseline = score(&q, &k);
            assert_eq!(baseline, i(&row["native_source_scores"][j]));
            for g in Q8 {
                let a = rotate(&q, g);
                let b = rotate(&k, g);
                let safe = a.iter().chain(&b).all(|&x| x.abs() < ACT_CLAMP);
                assert!(safe);
                nonclipped += usize::from(safe);
                assert_eq!(score(&a, &b), baseline, "native Q8 common frame law");
                checks += 1;
            }
            for gq in Q8 {
                let qq = rotate(&q, gq);
                for gk in Q8 {
                    let kk = rotate(&k, gk);
                    let transport = quat_mul_q15(gq, quat_conj_q15(gk));
                    let restored = rotate(&kk, transport);
                    assert_eq!(
                        score(&qq, &restored),
                        baseline,
                        "independent Q8 writer reader frames restored exactly"
                    );
                    relative += 1;
                }
            }
        }
    }
    (checks, nonclipped, relative)
}
#[derive(Default)]
struct Aggregate {
    rows: usize,
    gain1_target: usize,
    gain2_target: usize,
    baseline_target: usize,
    original_mixed_target: usize,
    source_voted: usize,
    target_voted: usize,
    gain1_when_target_voted: usize,
    gain2_when_target_voted: usize,
    gain1_when_not_target_voted: usize,
    gain2_when_not_target_voted: usize,
    gain1_changed_from_raw: usize,
    gain2_changed_from_raw: usize,
    target_zero_support: usize,
    permutations: usize,
    fine_checks: usize,
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "AR015 AR013_EVIDENCE AR009_EVIDENCE");
    let a13 = read(&args[1], A13);
    let a09 = read(&args[2], A09);
    assert_eq!(a13.len(), 98);
    assert_eq!(a09.len(), 74);
    let (q8, unclipped, relative) = invariance(&a09);
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar015/geometric-lexical-law/1",
    "original_AR013_sha256":A13,"original_AR009_sha256":A09,
    "original_frozen_model_sha256":"672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e",
    "native_original_model_not_loaded":true,"sealed_S21_not_opened":true,
    "gains":[0,1,2],"new_checkpoint":false,"optimizer_steps":0,
    "new_generated_bpe_claim":false,"no_source_or_gold_target_routing":true})
    );
    println!(
        "{}",
        json!({"stage":"q8_summary",
    "exact_native_shared_q8_score_checks":q8,
    "nonclipped_native_pairs_checked":unclipped,"independent_frame_exact_restorations":relative,"verdict":"PASS"})
    );
    let rows = a13
        .iter()
        .filter(|r| r["stage"] == "native_attribution")
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 96);
    let mut by = BTreeMap::<(String, String), Aggregate>::new();
    let mut frame_pairs = BTreeMap::<(usize, bool, bool, String, usize), usize>::new();
    for r in &rows {
        let panel = r["panel"].as_str().unwrap().to_owned();
        let frame = r["frame_condition"].as_str().unwrap().to_owned();
        assert!(panel == "historical_train" || panel == "historical_gradient_unseen");
        assert!(frame == "original_null" || frame == "q8_frame2");
        assert_eq!(r["no_gold_source_used_by_model"], true);
        let raw = v32(&r["raw_coarse_scores"]);
        let original_mix = v32(&r["mixed_coarse_scores"]);
        let allowed = r["coarse_admissible"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_bool().unwrap())
            .collect::<Vec<_>>();
        let heads = r["per_head"].as_array().unwrap();
        let gates = v32(&r["copy_gates"]);
        assert_eq!(heads.len(), gates.len());
        assert!(!heads.is_empty());
        let mut s = Vec::<Vec<(usize, i32)>>::new();
        let mut total_coarse_votes = 0i64;
        let mut sum_tokens = 0i64;
        let mut fine_checks = 0usize;
        for (h, head) in heads.iter().enumerate() {
            assert_eq!(i(&head["gate_q15"]), gates[h]);
            let entries = slots(&head["actual_voted_slots"]);
            let mut rev = entries.clone();
            rev.reverse();
            let coarse = kv_copy_coarse(&entries);
            assert_eq!(coarse, kv_copy_coarse(&rev));
            let mass = entries.iter().map(|&(_, w)| i64::from(w)).sum::<i64>();
            assert_eq!(coarse.iter().map(|&x| i64::from(x)).sum::<i64>(), mass);
            assert!(entries.iter().all(|&(slot, w)| slot < 4096 && w >= 0));
            for cell in 0..64 {
                let fine = kv_copy_fine(&entries, cell);
                assert_eq!(
                    fine.iter().map(|&x| i64::from(x)).sum::<i64>(),
                    i64::from(coarse[cell])
                );
                fine_checks += 1;
            }
            total_coarse_votes += coarse.iter().map(|&x| i64::from(x)).sum::<i64>();
            sum_tokens += mass;
            s.push(entries);
        }
        assert_eq!(total_coarse_votes, sum_tokens);
        let zero = lift(&raw, &gates, &s, 0);
        assert_eq!(zero.to_vec(), raw);
        let zero_gates = vec![0i32; gates.len()];
        assert_eq!(lift(&raw, &zero_gates, &s, 2).to_vec(), raw);
        let empty = vec![Vec::<(usize, i32)>::new(); gates.len()];
        assert_eq!(lift(&raw, &gates, &empty, 2).to_vec(), raw);
        let one = lift(&raw, &gates, &s, 1);
        let two = lift(&raw, &gates, &s, 2);
        let mut reversed = s.clone();
        for h in &mut reversed {
            h.reverse();
        }
        assert_eq!(
            one,
            lift(&raw, &gates, &reversed, 1),
            "source tuple permutation invariance"
        );
        assert_eq!(two, lift(&raw, &gates, &reversed, 2));
        // Sanity-check original saved convex mixture with native primitive.
        for c in 0..64 {
            let terms = s
                .iter()
                .enumerate()
                .map(|(h, entries)| (kv_copy_coarse(entries)[c], gates[h]))
                .collect::<Vec<_>>();
            assert_eq!(original_mix[c], kv_mix_heads(raw[c], &terms));
        }
        let original_raw_top = argbest(&raw, &allowed);
        let original_mixed_top = argbest(&original_mix, &allowed);
        let gain1_top = argbest(&one, &allowed);
        let gain2_top = argbest(&two, &allowed);
        assert_eq!(original_raw_top, u(&r["actual_raw_no_copy"]["coarse"]));
        assert_eq!(original_mixed_top, u(&r["actual_with_copy"]["coarse"]));
        let actor = u(&r["actor"]);
        let target_slot = u(&r["target_slot"]);
        let target_coarse = target_slot / 64;
        assert_eq!(target_coarse, u(&r["target_coarse"]));
        let target_weight = s
            .iter()
            .flat_map(|e| e.iter())
            .filter(|&&(slot, w)| slot == target_slot && w > 0)
            .map(|&(_, w)| i64::from(w))
            .sum::<i64>();
        let has_target = target_weight > 0;
        assert_eq!(
            has_target,
            r["target_token_weighted_gate_votes"].as_str().unwrap() != "0"
        );
        let has_source = r["actor_source_sparse_positive"] == true;
        let agg = by.entry((panel.clone(), frame.clone())).or_default();
        agg.rows += 1;
        agg.source_voted += usize::from(has_source);
        agg.target_voted += usize::from(has_target);
        agg.baseline_target += usize::from(original_raw_top == target_coarse);
        agg.original_mixed_target += usize::from(original_mixed_top == target_coarse);
        agg.gain1_target += usize::from(gain1_top == target_coarse);
        agg.gain2_target += usize::from(gain2_top == target_coarse);
        agg.gain1_when_target_voted += usize::from(gain1_top == target_coarse && has_target);
        agg.gain2_when_target_voted += usize::from(gain2_top == target_coarse && has_target);
        agg.gain1_when_not_target_voted += usize::from(gain1_top == target_coarse && !has_target);
        agg.gain2_when_not_target_voted += usize::from(gain2_top == target_coarse && !has_target);
        agg.target_zero_support += usize::from(!has_target);
        agg.gain1_changed_from_raw += usize::from(gain1_top != original_raw_top);
        agg.gain2_changed_from_raw += usize::from(gain2_top != original_raw_top);
        agg.permutations += 2;
        agg.fine_checks += fine_checks;
        frame_pairs.insert(
            (
                u(&r["article"]),
                r["swap"].as_bool().unwrap(),
                r["reverse"].as_bool().unwrap(),
                frame.clone(),
                actor,
            ),
            gain2_top,
        );
        println!(
            "{}",
            json!({"stage":"case","panel":panel,"frame":frame,
     "article":u(&r["article"]),"swap":r["swap"],"reverse":r["reverse"],"actor":actor,
     "original_native_generated":r["actual_generated"],"original_native_expected":r["expected"],
     "original_native_correct_generated":r["correct_generated"],"target_coarse":target_coarse,
     "actual_target_copy_weight_q15":target_weight.to_string(),
     "actor_source_sparse_positive":has_source,"copy_gates":gates,
     "raw_coarse":raw,"archived_convex_coarse":original_mix,
     "residual_gain1_coarse":one.to_vec(),"residual_gain2_coarse":two.to_vec(),
     "raw_top":original_raw_top,"archived_convex_top":original_mixed_top,
     "gain1_top":gain1_top,"gain2_top":gain2_top,
     "gain1_target_coarse":gain1_top==target_coarse,
     "gain2_target_coarse":gain2_top==target_coarse,
     "target_gained_direct_positive_vote":has_target,
     "no_copy_gate_null_exact":true,"permutation_invariance":true,
     "fine_vote_partition_checks":fine_checks,
     "counterfactual_not_generated_BPE":true})
        );
    }
    let mut all = Aggregate::default();
    for ((panel, frame), n) in &by {
        assert_eq!(n.rows, 24);
        println!(
            "{}",
            json!({"stage":"group_summary","panel":panel,"frame":frame,
       "rows":n.rows,"source_voted":n.source_voted,
       "target_voted":n.target_voted,"raw_target":n.baseline_target,
       "original_convex_target":n.original_mixed_target,
       "residual_gain1_target":n.gain1_target,
       "residual_gain2_target":n.gain2_target,
       "gain1_target_without_direct_voted_target":n.gain1_when_not_target_voted,
       "gain2_target_without_direct_voted_target":n.gain2_when_not_target_voted,
       "gain1_top_changed":n.gain1_changed_from_raw,
       "gain2_top_changed":n.gain2_changed_from_raw,
       "source_permutation_checks":n.permutations,"fine_partition_checks":n.fine_checks})
        );
        all.rows += n.rows;
        all.gain1_target += n.gain1_target;
        all.gain2_target += n.gain2_target;
        all.target_voted += n.target_voted;
        all.source_voted += n.source_voted;
        all.fine_checks += n.fine_checks;
        all.permutations += n.permutations;
    }
    let mut reciprocal = 0usize;
    for a in [0usize, 2, 3, 1, 4, 5] {
        for sw in [false, true] {
            for rev in [false, true] {
                for frame in ["original_null", "q8_frame2"] {
                    // Both actor's *different* correct coarse output cells must win
                    // simultaneously to count an output-level coarse reciprocal pair.
                    let r0 = rows
                        .iter()
                        .find(|r| {
                            u(&r["article"]) == a
                                && r["swap"] == sw
                                && r["reverse"] == rev
                                && r["frame_condition"] == frame
                                && r["actor"] == 0
                        })
                        .unwrap();
                    let r1 = rows
                        .iter()
                        .find(|r| {
                            u(&r["article"]) == a
                                && r["swap"] == sw
                                && r["reverse"] == rev
                                && r["frame_condition"] == frame
                                && r["actor"] == 1
                        })
                        .unwrap();
                    let g0 = frame_pairs[&(a, sw, rev, frame.to_owned(), 0)];
                    let g1 = frame_pairs[&(a, sw, rev, frame.to_owned(), 1)];
                    reciprocal +=
                        usize::from(g0 == u(&r0["target_coarse"]) && g1 == u(&r1["target_coarse"]));
                }
            }
        }
    }
    println!(
        "{}",
        json!({"stage":"summary","actual_original_native_trace_rows":all.rows,
    "exact_q8_tests":q8,"independent_frame_exact_restorations":relative,"fine_partition_checks":all.fine_checks,
    "source_permutation_checks":all.permutations,"real_target_token_positive_vote_rows":all.target_voted,
    "real_correct_actor_source_sparse_rows":all.source_voted,
    "residual_gain1_target_coarse_upper_bound":all.gain1_target,
    "residual_gain2_target_coarse_upper_bound":all.gain2_target,
    "residual_gain2_coarse_reciprocal_pairs":reciprocal,
    "no_learned_model":true,"new_native_greedy_not_evaluated":true,
    "no_gold_target_cell_in_operator":true,"S21_sealed":true})
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn residual_lift_exact_mass_and_source_permutation() {
        let raw = [-100i32; 64];
        let g = [Q15_ONE];
        let slots = vec![vec![
            (44 * 64 + 1, 16384),
            (3 * 64 + 2, 16384),
            (53 * 64 + 2, 0),
        ]];
        let mut reversed = slots.clone();
        reversed[0].reverse();
        let c = lift(&raw, &g, &slots, 1);
        let d = lift(&raw, &g, &reversed, 1);
        assert_eq!(c, d);
        assert_eq!(c[44], 16284);
        assert_eq!(c[3], 16284);
        assert_eq!(c[2], -100);
        assert_eq!(lift(&raw, &[0], &slots, 2), raw);
        assert_eq!(lift(&raw, &g, &slots, 0), raw);
    }
    #[test]
    fn raw_head_is_not_suppressed_and_tie_is_stable() {
        let raw = [0i32; 64];
        let allowed = vec![true; 64];
        assert_eq!(argbest(&raw, &allowed), 0);
        let c = lift(&raw, &[32768], &[vec![(63 * 64, 32768)]], 2);
        assert_eq!(argbest(&c, &allowed), 63);
        assert_eq!(c[63], 65536);
    }
}
