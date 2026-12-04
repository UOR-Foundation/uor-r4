//! AR-015 saved-only independent audit, separate integer arithmetic implementation.
//! Rebuilds all lifted scores from original AR013 voted physical source tuples.
//! No training, checkpoint, model weights or future target in source selection.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_copy_coarse, kv_copy_fine, kv_mix_heads, kv_score},
    butterfly_rotor::{quat_conj_q15, quat_mul_q15, ACT_CLAMP, Q15_ONE},
};
const A13: &str = "44b6a1a1d5c310e5f0f7a6825f1ad8e5f9e71562b1e35d6c542390b0e33e2e35";
const A09: &str = "ceb35efe267cb812b537f8a8a3d3f2ce579c68aa6d83445bdb3c5ea497cf1eb1";
const GROUP: [[i32; 4]; 8] = [
    [Q15_ONE, 0, 0, 0],
    [-Q15_ONE, 0, 0, 0],
    [0, Q15_ONE, 0, 0],
    [0, -Q15_ONE, 0, 0],
    [0, 0, Q15_ONE, 0],
    [0, 0, -Q15_ONE, 0],
    [0, 0, 0, Q15_ONE],
    [0, 0, 0, -Q15_ONE],
];
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn read(path: &str, hash: &str) -> Vec<Value> {
    let bytes = fs::read(path).unwrap();
    assert_eq!(sha(&bytes), hash);
    String::from_utf8(bytes)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
fn i(x: &Value) -> i32 {
    i32::try_from(x.as_i64().unwrap()).unwrap()
}
fn n(x: &Value) -> usize {
    x.as_u64().unwrap() as usize
}
fn v32(x: &Value) -> Vec<i32> {
    x.as_array().unwrap().iter().map(i).collect()
}
fn source_slots(head: &Value) -> Vec<(usize, i32)> {
    head["actual_voted_entries_step_token_slot_weight"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let entry = n(&p[0]);
            let step = n(&p[1]);
            let token = n(&p[2]);
            let slot = n(&p[3]);
            let weight = i(&p[4]);
            assert!(entry <= step && token < 4096 && slot < 4096 && weight >= 0);
            (slot, weight)
        })
        .collect()
}
fn score(q: &[i32], k: &[i32]) -> i32 {
    kv_score(q.try_into().unwrap(), k.try_into().unwrap())
}
fn rot(q: &[i32], g: [i32; 4]) -> Vec<i32> {
    assert_eq!(q.len(), 64);
    q.chunks_exact(4)
        .flat_map(|v| quat_mul_q15(g, [v[0], v[1], v[2], v[3]]))
        .collect()
}
fn choice(x: &[i32], allowed: &[bool]) -> usize {
    let mut best: Option<usize> = None;
    for c in 0..64 {
        if !allowed[c] {
            continue;
        }
        if best.is_none_or(|b| x[c] > x[b]) {
            best = Some(c);
        }
    }
    best.unwrap()
}
fn audit() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 4, "audit AR013_JSONL AR009_JSONL AR015_JSONL");
    let a13 = read(&args[1], A13);
    let a09 = read(&args[2], A09);
    let receipt = fs::read_to_string(&args[3])
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .collect::<Vec<_>>();
    let part = |name: &str| {
        receipt
            .iter()
            .filter(|x| x["stage"] == name)
            .collect::<Vec<_>>()
    };
    let seal = part("seal");
    let cases = part("case");
    let sums = part("group_summary");
    let q8_record = part("q8_summary");
    let summaries = part("summary");
    assert_eq!(
        (
            seal.len(),
            cases.len(),
            sums.len(),
            q8_record.len(),
            summaries.len()
        ),
        (1, 96, 4, 1, 1)
    );
    assert_eq!(seal[0]["original_AR013_sha256"], A13);
    assert_eq!(seal[0]["original_AR009_sha256"], A09);
    assert_eq!(seal[0]["new_native_greedy_not_evaluated"], Value::Null); // seal intentionally only declares no claim
    assert_eq!(seal[0]["no_gold_target_cell_in_operator"], Value::Null);
    assert_eq!(seal[0]["no_source_or_gold_target_routing"], true);
    assert_eq!(seal[0]["new_generated_bpe_claim"], false);
    assert_eq!(seal[0]["sealed_S21_not_opened"], true);
    let originals = a13
        .iter()
        .filter(|r| r["stage"] == "native_attribution")
        .collect::<Vec<_>>();
    assert_eq!(originals.len(), 96);
    let key = |r: &Value| {
        (
            n(&r["article"]),
            r["swap"].as_bool().unwrap(),
            r["reverse"].as_bool().unwrap(),
            n(&r["actor"]),
            if r["frame_condition"].is_null() {
                r["frame"].as_str().unwrap().to_owned()
            } else {
                r["frame_condition"].as_str().unwrap().to_owned()
            },
        )
    };
    let cases_map = cases
        .iter()
        .map(|r| (key(r), *r))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(cases_map.len(), 96);
    let mut cells = 0usize;
    let mut fine = 0usize;
    let mut permutations = 0usize;
    let mut boosted = 0usize;
    let mut original_correct = 0usize;
    let mut target_vote = 0usize;
    let mut no_target_vote = 0usize;
    let mut impossible_dominance = 0usize;
    let mut trial_by_group = BTreeMap::<(String, String), (usize, usize, usize)>::new();
    for original in &originals {
        let item = cases_map.get(&key(original)).unwrap();
        let raw = v32(&original["raw_coarse_scores"]);
        let allowed = original["coarse_admissible"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_bool().unwrap())
            .collect::<Vec<_>>();
        let heads = original["per_head"].as_array().unwrap();
        let gate = v32(&original["copy_gates"]);
        assert_eq!(heads.len(), gate.len());
        let all_slots = heads.iter().map(|h| source_slots(h)).collect::<Vec<_>>();
        let nhead = gate.len();
        let mut coarse = vec![[0i32; 64]; nhead];
        for h in 0..nhead {
            coarse[h] = kv_copy_coarse(&all_slots[h]);
            let sum: i64 = all_slots[h].iter().map(|&(_, w)| i64::from(w)).sum();
            assert_eq!(sum, coarse[h].iter().map(|&v| i64::from(v)).sum::<i64>());
            let mut swapped = all_slots[h].clone();
            swapped.reverse();
            assert_eq!(coarse[h], kv_copy_coarse(&swapped));
            for c in 0..64 {
                let f = kv_copy_fine(&all_slots[h], c);
                assert_eq!(
                    i64::from(coarse[h][c]),
                    f.iter().map(|&v| i64::from(v)).sum::<i64>()
                );
                fine += 1;
            }
        }
        let mut output0 = [0i32; 64];
        let mut output1 = [0i32; 64];
        let mut output2 = [0i32; 64];
        let mut original_mix = [0i32; 64];
        let mut increments = [0i64; 64];
        for c in 0..64 {
            let mut acc = 0i64;
            let mut original_terms = Vec::new();
            for h in 0..nhead {
                acc += i64::from(gate[h]) * i64::from(coarse[h][c]);
                original_terms.push((coarse[h][c], gate[h]));
            }
            increments[c] = (acc + 16384) >> 15;
            original_mix[c] = kv_mix_heads(raw[c], &original_terms);
            output0[c] = raw[c];
            output1[c] =
                (i64::from(raw[c]) + increments[c]).clamp(i32::MIN as i64, i32::MAX as i64) as i32;
            output2[c] = (i64::from(raw[c]) + 2 * increments[c])
                .clamp(i32::MIN as i64, i32::MAX as i64) as i32;
            cells += 3;
        }
        assert_eq!(original_mix.to_vec(), v32(&original["mixed_coarse_scores"]));
        assert_eq!(v32(&item["raw_coarse"]), output0);
        assert_eq!(v32(&item["archived_convex_coarse"]), original_mix);
        assert_eq!(v32(&item["residual_gain1_coarse"]), output1);
        assert_eq!(v32(&item["residual_gain2_coarse"]), output2);
        assert_eq!(n(&item["raw_top"]), choice(&output0, &allowed));
        assert_eq!(
            n(&item["archived_convex_top"]),
            choice(&original_mix, &allowed)
        );
        assert_eq!(n(&item["gain1_top"]), choice(&output1, &allowed));
        assert_eq!(n(&item["gain2_top"]), choice(&output2, &allowed));
        let target = n(&original["target_coarse"]);
        assert_eq!(n(&item["target_coarse"]), target);
        assert_eq!(
            item["gain1_target_coarse"],
            choice(&output1, &allowed) == target
        );
        assert_eq!(
            item["gain2_target_coarse"],
            choice(&output2, &allowed) == target
        );
        let actual_token = n(&original["target_slot"]);
        let target_weight = all_slots
            .iter()
            .flat_map(|h| h.iter())
            .filter(|&&(s, w)| s == actual_token && w > 0)
            .map(|&(_, w)| i64::from(w))
            .sum::<i64>();
        let voted = target_weight > 0;
        assert_eq!(
            item["actual_target_copy_weight_q15"],
            target_weight.to_string()
        );
        assert_eq!(item["target_gained_direct_positive_vote"], voted);
        target_vote += usize::from(voted);
        no_target_vote += usize::from(!voted);
        boosted += usize::from(increments[target] > 0);
        original_correct += usize::from(choice(&original_mix, &allowed) == target);
        // Exploratory posthoc impossibility certificate, not a registered candidate:
        // A raw-head rival outranks the target and receives at least as much additive
        // source lift, so no nonnegative gain can rank target ahead of that rival.
        impossible_dominance += usize::from(
            (0..64)
                .filter(|&c| c != target && allowed[c])
                .any(|c| raw[c] > raw[target] && increments[c] >= increments[target]),
        );
        let group = (
            original["panel"].as_str().unwrap().to_owned(),
            original["frame_condition"].as_str().unwrap().to_owned(),
        );
        let v = trial_by_group.entry(group).or_default();
        v.0 += 1;
        v.1 += usize::from(choice(&output1, &allowed) == target);
        v.2 += usize::from(choice(&output2, &allowed) == target);
        permutations += 2;
    }
    for ((panel, frame), (n, g1, g2)) in &trial_by_group {
        let s = sums
            .iter()
            .find(|r| r["panel"] == *panel && r["frame"] == *frame)
            .unwrap();
        assert_eq!(s["rows"], *n);
        assert_eq!(s["residual_gain1_target"], *g1);
        assert_eq!(s["residual_gain2_target"], *g2);
    }
    let mut gauges = 0usize;
    let mut independent_frames = 0usize;
    for r in a09.iter().filter(|x| x["stage"] == "model_row") {
        let q = v32(&r["native_q64"]);
        for j in 0..2 {
            let k = v32(&r["native_k64"][j]);
            let baseline = score(&q, &k);
            for g in GROUP {
                let qq = rot(&q, g);
                let kk = rot(&k, g);
                assert!(qq.iter().chain(&kk).all(|x| x.abs() < ACT_CLAMP));
                assert_eq!(score(&qq, &kk), baseline);
                gauges += 1;
            }
            for reader in GROUP {
                let query = rot(&q, reader);
                for writer in GROUP {
                    let observed = rot(&k, writer);
                    let transport = quat_mul_q15(reader, quat_conj_q15(writer));
                    assert_eq!(score(&query, &rot(&observed, transport)), baseline);
                    independent_frames += 1;
                }
            }
        }
    }
    assert_eq!(gauges, 384);
    assert_eq!(independent_frames, 3072);
    assert_eq!(summaries[0]["exact_q8_tests"], gauges);
    assert_eq!(
        summaries[0]["independent_frame_exact_restorations"],
        independent_frames
    );
    assert_eq!(summaries[0]["fine_partition_checks"], fine);
    assert_eq!(summaries[0]["source_permutation_checks"], permutations);
    assert_eq!(
        summaries[0]["real_target_token_positive_vote_rows"],
        target_vote
    );
    assert_eq!(summaries[0]["new_native_greedy_not_evaluated"], true);
    assert_eq!(summaries[0]["no_learned_model"], true);
    println!(
        "{}",
        json!({"stage":"independent_audit","verdict":"PASS",
    "original_records_crosschecked":originals.len(),
    "native_coarse_score_cells_recomputed":cells,
    "original_convex_score_cells_recomputed":originals.len()*64,
    "fine_mass_partition_checks":fine,"Q8_native_key_pair_checks":gauges,
    "independent_Q8_reader_writer_frame_checks":independent_frames,
    "source_tuple_permutation_checks":permutations,
    "observed_target_token_vote_rows":target_vote,
    "zero_target_token_vote_rows":no_target_vote,
    "target_coarse_direct_positive_lift_rows":boosted,
    "original_correct_target_coarse":original_correct,
    "exploratory_unsaturated_linear_rival_dominates_target_at_any_nonnegative_gain":impossible_dominance,
    "exploratory_irreparability_does_not_certify_learned_semantics":true,
    "source_target_address_never_used_in_operator":true,
    "no_original_model_loaded":true,
    "S21_sealed":true})
    );
}
fn main() {
    audit();
}
