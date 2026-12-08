//! AR-016 independent saved-only Rust audit, NOT using coverage.rs or model weights.
//! Recomputes all original integer scores, Q15 coverage, finite score response
//! and source-value coarse/fine support directly from immutable receipts.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};
use uor_r4_native_vector::{
    butterfly_kvread::{
        kv_copy_coarse, kv_copy_fine, kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM,
    },
    butterfly_rotor::{quat_conj_q15, quat_mul_q15, ACT_CLAMP, Q15_ONE},
};
const FRAME: [[i32; 4]; 8] = [
    [Q15_ONE, 0, 0, 0],
    [-Q15_ONE, 0, 0, 0],
    [0, Q15_ONE, 0, 0],
    [0, -Q15_ONE, 0, 0],
    [0, 0, Q15_ONE, 0],
    [0, 0, -Q15_ONE, 0],
    [0, 0, 0, Q15_ONE],
    [0, 0, 0, -Q15_ONE],
];
fn i(v: &Value) -> i32 {
    i32::try_from(v.as_i64().unwrap()).unwrap()
}
fn n(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
fn vec32(v: &Value) -> Vec<i32> {
    v.as_array().unwrap().iter().map(i).collect()
}
fn vecbool(v: &Value) -> Vec<bool> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_bool().unwrap())
        .collect()
}
fn native(q: &[i32], k: &[i32]) -> i32 {
    let a: &[i32; KV_KEY_DIM] = q.try_into().unwrap();
    let b: &[i32; KV_KEY_DIM] = k.try_into().unwrap();
    kv_score(a, b)
}
fn rot(x: &[i32], g: [i32; 4]) -> Vec<i32> {
    x.chunks_exact(4)
        .flat_map(|a| quat_mul_q15(g, [a[0], a[1], a[2], a[3]]))
        .collect()
}
fn normalize(z: &[i32]) -> Vec<i32> {
    assert!(!z.is_empty() && z.len() <= 64);
    let baseline = i64::from(*z.iter().min().unwrap());
    let mut units = Vec::new();
    for &s in z {
        units.push(65536 + i64::from(s) - baseline);
    }
    let total = units.iter().sum::<i64>();
    let mut out = units
        .iter()
        .map(|u| (32768 * u / total) as i32)
        .collect::<Vec<_>>();
    let remain = (32768 - out.iter().map(|&x| i64::from(x)).sum::<i64>()) as usize;
    let mut order = (0..z.len()).collect::<Vec<_>>();
    order.sort_by(|&a, &b| {
        (32768 * units[b] % total)
            .cmp(&(32768 * units[a] % total))
            .then_with(|| a.cmp(&b))
    });
    for &j in order.iter().take(remain) {
        out[j] += 1;
    }
    assert!(out.iter().all(|&x| x > 0));
    assert_eq!(out.iter().sum::<i32>(), 32768);
    out
}
fn modify(z: &[i32], e: usize, delta: i32) -> Vec<i32> {
    let mut changed = z.to_vec();
    changed[e] = changed[e].checked_add(delta).unwrap();
    normalize(&changed)
}
fn run() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(
        args.len(),
        3,
        "audit AR016_EVIDENCE.jsonl AR009_ORIGINAL.jsonl"
    );
    let all = fs::read_to_string(&args[1])
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .collect::<Vec<_>>();
    let baseline_bytes = fs::read(&args[2]).unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(&baseline_bytes)),
        "ceb35efe267cb812b537f8a8a3d3f2ce579c68aa6d83445bdb3c5ea497cf1eb1"
    );
    let baseline_rows = String::from_utf8(baseline_bytes)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .filter(|v| v["stage"] == "model_row")
        .collect::<Vec<_>>();
    assert_eq!(baseline_rows.len(), 24);
    let seals = all
        .iter()
        .filter(|x| x["stage"] == "seal")
        .collect::<Vec<_>>();
    let rows = all
        .iter()
        .filter(|x| x["stage"] == "row")
        .collect::<Vec<_>>();
    let summaries = all
        .iter()
        .filter(|x| x["stage"] == "summary")
        .collect::<Vec<_>>();
    assert_eq!((seals.len(), rows.len(), summaries.len()), (1, 48, 1));
    assert_eq!(
        seals[0]["model_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seals[0]["tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(seals[0]["sealed_s21_test_not_opened"], true);
    assert_eq!(seals[0]["extra_article6_not_opened"], true);
    assert_eq!(seals[0]["no_training"], true);
    assert_eq!(
        seals[0]["original_native_next_bpe_credit_not_measured"],
        true
    );
    let mut seen = BTreeSet::new();
    let mut paired_sources = BTreeMap::new();
    let mut token_slots = BTreeMap::<u16, usize>::new();
    let mut inverse_slots = BTreeMap::<usize, u16>::new();
    let mut entries = 0usize;
    let mut all_covered = 0usize;
    let mut sparse_absent = 0usize;
    let mut plus_absent = 0usize;
    let mut minus_absent = 0usize;
    let mut both_absent = 0usize;
    let mut actor_original = 0usize;
    let mut actor_covered = 0usize;
    let mut actor_plus = 0usize;
    let mut actor_minus = 0usize;
    let mut q8 = 0usize;
    let mut relative = 0usize;
    let mut shifts = 0usize;
    let mut original_correct = 0usize;
    let mut full_correct = 0usize;
    let mut lexical_present = 0usize;
    let mut lexical_positive = 0usize;
    let mut minweight = i32::MAX;
    let mut maxweight = i32::MIN;
    let mut original_sparse_check = 0usize;
    let mut unique_fine_checks = 0usize;
    let mut positive_loser_rows = 0usize;
    let mut train = 0usize;
    let mut strict = 0usize;
    for r in rows {
        let a = n(&r["article"]);
        let sw = r["swap"].as_bool().unwrap();
        let rev = r["reverse"].as_bool().unwrap();
        let actor = n(&r["actor"]);
        assert!(actor < 2);
        if r["panel"] == "train24" {
            assert!([0, 2, 3].contains(&a));
            train += 1;
        } else {
            assert_eq!(r["panel"], "historical_strict24");
            assert!([1, 4, 5].contains(&a));
            strict += 1;
        }
        assert!(seen.insert((a, sw, rev, actor)));
        assert_eq!(r["all_visible_keys_included"], true);
        assert_eq!(r["source_value_from_original_memory"], true);
        assert_eq!(r["finite_score_credit_not_native_next_bpe_credit"], true);
        assert_eq!(r["model_unchanged"], true);
        assert_eq!(r["prefix_sha256"].as_str().unwrap().len(), 64);
        let q = vec32(&r["original_q64"]);
        let indices = r["memory_entry_indices"]
            .as_array()
            .unwrap()
            .iter()
            .map(n)
            .collect::<Vec<_>>();
        let keys = r["memory_keys64"]
            .as_array()
            .unwrap()
            .iter()
            .map(vec32)
            .collect::<Vec<_>>();
        let steps = r["memory_entry_steps"]
            .as_array()
            .unwrap()
            .iter()
            .map(n)
            .collect::<Vec<_>>();
        let tokens = r["memory_tokens"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| n(x) as u16)
            .collect::<Vec<_>>();
        let slots = r["lexical_slots_from_observed_values"]
            .as_array()
            .unwrap()
            .iter()
            .map(n)
            .collect::<Vec<_>>();
        let z = vec32(&r["native_original_scores"]);
        let original_sparse = vecbool(&r["native_original_sparse_positive"]);
        let weights = vec32(&r["native_full_coverage_q15"]);
        let plus_own = vecbool(&r["finite_plus1024_own_weight_changed"]);
        let minus_own = vecbool(&r["finite_minus1024_own_weight_changed"]);
        let plus_any = vecbool(&r["finite_plus1024_any_weight_changed"]);
        let minus_any = vecbool(&r["finite_minus1024_any_weight_changed"]);
        let count = indices.len();
        assert!(count >= 2 && count <= 64);
        assert_eq!(
            indices,
            (indices[0]..indices[0] + count).collect::<Vec<_>>()
        );
        for data in [
            keys.len(),
            steps.len(),
            tokens.len(),
            slots.len(),
            z.len(),
            original_sparse.len(),
            weights.len(),
            plus_own.len(),
            minus_own.len(),
            plus_any.len(),
            minus_any.len(),
        ] {
            assert_eq!(data, count);
        }
        let originals = keys
            .iter()
            .map(|k| {
                assert_eq!(k.len(), 64);
                native(&q, k)
            })
            .collect::<Vec<_>>();
        assert_eq!(originals, z);
        if r["panel"] == "train24" {
            let matched = baseline_rows
                .iter()
                .filter(|prior| {
                    prior["article"] == a
                        && prior["swap"] == sw
                        && prior["reverse"] == rev
                        && prior["actor"] == actor
                })
                .collect::<Vec<_>>();
            assert_eq!(
                matched.len(),
                1,
                "original frozen native AR009 identity must match"
            );
            let prior = matched[0];
            assert_eq!(prior["native_q64"], json!(q));
            assert_eq!(
                prior["native_source_scores"],
                r["native_original_actor_source_scores"]
            );
            assert_eq!(prior["writer_steps"], r["source_steps_offline"]);
            assert_eq!(prior["expected"], r["expected_offline_only"]);
            assert_eq!(prior["predicted"], r["native_original_greedy"]);
            let initial = indices[0];
            for j in 0..2 {
                let e = n(&r["source_entries_offline"][j]) - initial;
                assert_eq!(prior["native_k64"][j], json!(keys[e]));
            }
        }
        let native_top = kv_top_k(&z);
        let native_p = kv_sparsemax(&native_top.iter().map(|&(_, v)| v).collect::<Vec<_>>()).0;
        let mut active = vec![false; count];
        for (entry, (local, _)) in native_top.iter().enumerate() {
            if native_p[entry] > 0 {
                active[*local] = true;
            }
        }
        assert_eq!(active, original_sparse);
        original_sparse_check += count;
        let recomputed = normalize(&z);
        assert_eq!(weights, recomputed);
        let offset = z
            .iter()
            .map(|&x| x.checked_add(250000).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(normalize(&offset), weights);
        shifts += count;
        for ix in 0..count {
            let plus = modify(&z, ix, 1024);
            let minus = modify(&z, ix, -1024);
            assert_eq!(plus[ix] != weights[ix], plus_own[ix]);
            assert_eq!(minus[ix] != weights[ix], minus_own[ix]);
            assert_eq!(plus != weights, plus_any[ix]);
            assert_eq!(minus != weights, minus_any[ix]);
            if !original_sparse[ix] {
                sparse_absent += 1;
                plus_absent += usize::from(plus_any[ix]);
                minus_absent += usize::from(minus_any[ix]);
                both_absent += usize::from(plus_any[ix] && minus_any[ix]);
            }
            let old = token_slots.insert(tokens[ix], slots[ix]);
            if let Some(prev) = old {
                assert_eq!(
                    prev, slots[ix],
                    "same stored token must have same lexical slot"
                );
            }
            let old = inverse_slots.insert(slots[ix], tokens[ix]);
            if let Some(prev) = old {
                assert_eq!(prev, tokens[ix], "lexical permutation must be injective");
            }
        }
        for g in FRAME {
            let qr = rot(&q, g);
            let ks = keys.iter().map(|k| rot(k, g)).collect::<Vec<_>>();
            assert!(qr
                .iter()
                .chain(ks.iter().flatten())
                .all(|&x| x.abs() < ACT_CLAMP));
            let zs = ks.iter().map(|k| native(&qr, k)).collect::<Vec<_>>();
            assert_eq!(zs, z);
            assert_eq!(normalize(&zs), weights);
            q8 += count;
        }
        let qi = FRAME[2];
        let kj = FRAME[4];
        let relative_g = quat_mul_q15(qi, quat_conj_q15(kj));
        let qr = rot(&q, qi);
        let zs = keys
            .iter()
            .map(|k| native(&qr, &rot(&rot(k, kj), relative_g)))
            .collect::<Vec<_>>();
        assert_eq!(zs, z);
        assert_eq!(normalize(&zs), weights);
        relative += count;
        let votes = slots
            .iter()
            .copied()
            .zip(weights.iter().copied())
            .collect::<Vec<_>>();
        let coarse = kv_copy_coarse(&votes);
        assert_eq!(coarse.to_vec(), vec32(&r["lexical_coarse_mass_q15"]));
        assert_eq!(coarse.iter().sum::<i32>(), 32768);
        for cell in 0..64 {
            let fine = kv_copy_fine(&votes, cell);
            assert_eq!(fine.iter().sum::<i32>(), coarse[cell]);
            unique_fine_checks += 1;
        }
        let source_global = [
            n(&r["source_entries_offline"][0]),
            n(&r["source_entries_offline"][1]),
        ];
        let source_local = [source_global[0] - indices[0], source_global[1] - indices[0]];
        assert!(source_local.iter().all(|&ix| ix < count));
        let source_steps = [
            n(&r["source_steps_offline"][0]),
            n(&r["source_steps_offline"][1]),
        ];
        let source_keys = [keys[source_local[0]].clone(), keys[source_local[1]].clone()];
        let prior = paired_sources.insert((a, sw, rev), source_keys.clone());
        if let Some(old) = prior {
            assert_eq!(
                old, source_keys,
                "physically identical source passage must produce identical original keys"
            );
        }
        for ix in 0..2 {
            assert_eq!(steps[source_local[ix]], source_steps[ix]);
        }
        let actor_source = source_local[actor];
        let correct_token = n(&r["expected_offline_only"]) as u16;
        assert_eq!(tokens[actor_source], correct_token);
        let target_slot = slots[actor_source];
        let target_mass = votes
            .iter()
            .filter(|&&(slot, _)| slot == target_slot)
            .map(|&(_, w)| i64::from(w))
            .sum::<i64>();
        assert_eq!(r["positive_target_token_lexical_mass_offline"], target_mass);
        lexical_present += usize::from(slots.contains(&target_slot));
        lexical_positive += usize::from(target_mass > 0);
        assert_eq!(
            r["real_original_actor_source_positive"],
            original_sparse[actor_source]
        );
        assert_eq!(
            r["full_coverage_actor_source_positive"],
            weights[actor_source] > 0
        );
        actor_original += usize::from(original_sparse[actor_source]);
        actor_covered += usize::from(weights[actor_source] > 0);
        actor_plus += usize::from(plus_any[actor_source]);
        actor_minus += usize::from(minus_any[actor_source]);
        let sg = [z[source_local[0]], z[source_local[1]]];
        let wg = [weights[source_local[0]], weights[source_local[1]]];
        assert_eq!(r["native_original_actor_source_scores"], json!(sg));
        assert_eq!(r["full_coverage_actor_source_q15"], json!(wg));
        let orig_pref = if sg[0] > sg[1] {
            0
        } else if sg[1] > sg[0] {
            1
        } else {
            2
        };
        let full_pref = if wg[0] > wg[1] {
            0
        } else if wg[1] > wg[0] {
            1
        } else {
            2
        };
        assert_eq!(n(&r["native_original_actor_preference"]), orig_pref);
        assert_eq!(n(&r["full_coverage_actor_preference"]), full_pref);
        assert_eq!(orig_pref, full_pref);
        original_correct += usize::from(orig_pref == actor);
        full_correct += usize::from(full_pref == actor);
        positive_loser_rows +=
            usize::from(weights[actor_source] > 0 && !original_sparse[actor_source]);
        entries += count;
        all_covered += weights.iter().filter(|&&w| w > 0).count();
        minweight = minweight.min(*weights.iter().min().unwrap());
        maxweight = maxweight.max(*weights.iter().max().unwrap());
    }
    assert_eq!((train, strict), (24, 24));
    assert_eq!(seen.len(), 48);
    let summary = summaries[0];
    for (field, value) in [
        ("rows", 48),
        ("visible_original_memory_entries", entries),
        ("original_sparse_nonpositive_entries", sparse_absent),
        ("full_positive_coverage_entries", all_covered),
        (
            "original_nonpositive_entries_with_plus1024_any_weight_change",
            plus_absent,
        ),
        (
            "original_nonpositive_entries_with_minus1024_any_weight_change",
            minus_absent,
        ),
        (
            "original_nonpositive_entries_with_two_sided_any_weight_change",
            both_absent,
        ),
        ("actor_source_original_sparse_positive", actor_original),
        ("actor_source_full_cover_positive", actor_covered),
        ("actor_source_plus1024_weight_effect", actor_plus),
        ("actor_source_minus1024_weight_effect", actor_minus),
        ("exact_common_q8_scores", q8),
        ("exact_relative_i_j_source_scores", relative),
        ("integer_offset_invariance_scores", shifts),
        ("correct_actor_source_preference_original", original_correct),
        ("correct_actor_source_preference_coverage", full_correct),
        (
            "observed_target_memory_value_present_offline",
            lexical_present,
        ),
        (
            "covered_target_value_positive_lexical_mass_offline",
            lexical_positive,
        ),
    ] {
        assert_eq!(summary[field], value, "summary mismatch {field}");
    }
    assert_eq!(summary["minimum_positive_full_coverage_weight"], minweight);
    assert_eq!(summary["maximum_positive_full_coverage_weight"], maxweight);
    assert_eq!(summary["actual_original_next_bpe_learning_not_run"], true);
    assert_eq!(summary["no_new_greedy_generation_success_claim"], true);
    assert_eq!(summary["s21_test_unopened"], true);
    println!(
        "{}",
        json!({"stage":"independent_audit","verdict":"PASS",
        "original_archived_frozen_queries":seen.len(),
        "actual_original_native_key_score_cells_recomputed":entries,
        "actual_native_top8_sparsemax_checks":original_sparse_check,
        "original_AR009_frozen_train24_q_key_source_greedy_crosschecks":baseline_rows.len(),
        "original_native_zero_support_loser_entries_covered":sparse_absent,
        "zero_support_loser_entries_with_both_finite_difference_directions":both_absent,
        "originally_unselected_actor_source_entries_now_covered":positive_loser_rows,
        "native_q8_integer_score_checks":q8,
        "relative_i_j_frame_score_checks":relative,
        "native_score_offset_checks":shifts,
        "lexical_original_memory_value_source_slot_conservation_rows":seen.len(),
        "fine_mass_partition_checks":unique_fine_checks,
        "model_weights_not_loaded":true,
        "no_original_next_bpe_loss_credit_claim":true,
        "S21_sealed":true})
    );
}
fn main() {
    run()
}
