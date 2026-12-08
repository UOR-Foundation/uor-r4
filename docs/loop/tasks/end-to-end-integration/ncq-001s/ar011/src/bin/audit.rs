//! AR-011 independent saved-only archive audit; no model/tokenizer loaded.
//! Recomputes every original native integer kv_score and actual top-8 ordering
//! for all rival memory entries under every one of 192 Q8 candidates.
use serde_json::{json, Value};
use std::{collections::BTreeMap, env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM},
    butterfly_rotor::{quat_mul_q15, Q15_ONE},
};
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
fn v32(v: &Value) -> Vec<i32> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| i32::try_from(x.as_i64().unwrap()).unwrap())
        .collect()
}
fn vpair(v: &Value) -> Vec<(usize, i32)> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| {
            (
                x[0].as_u64().unwrap() as usize,
                i32::try_from(x[1].as_i64().unwrap()).unwrap(),
            )
        })
        .collect()
}
fn ids(v: &Value) -> Vec<usize> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_u64().unwrap() as usize)
        .collect()
}
fn qframe(q: &[i32], g: [i32; 4]) -> Vec<i32> {
    q.chunks_exact(4)
        .flat_map(|c| quat_mul_q15(g, [c[0], c[1], c[2], c[3]]))
        .collect()
}
fn score(q: &[i32], k: &[i32]) -> i32 {
    kv_score(q.try_into().unwrap(), k.try_into().unwrap())
}
fn audit() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 2);
    let all = fs::read_to_string(&args[1])
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .collect::<Vec<_>>();
    let seal = all
        .iter()
        .filter(|r| r["stage"] == "seal")
        .collect::<Vec<_>>();
    let rows = all
        .iter()
        .filter(|r| r["stage"] == "row")
        .collect::<Vec<_>>();
    let summaries = all
        .iter()
        .filter(|r| r["stage"] == "summary")
        .collect::<Vec<_>>();
    assert_eq!((seal.len(), rows.len(), summaries.len()), (1, 24, 1));
    assert_eq!(
        seal[0]["model_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seal[0]["tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(seal[0]["train_articles"], json!([0, 2, 3]));
    assert_eq!(seal[0]["no_training"], true);
    assert_eq!(seal[0]["reader_only_frame_cut"], true);
    assert_eq!(seal[0]["frame_descriptor_inferred"], false);
    assert_eq!(seal[0]["sealed_s21_test_not_opened"], true);
    let mut done = BTreeMap::<(usize, bool, bool, usize), bool>::new();
    let mut exact_prefix_target = BTreeMap::<String, u64>::new();
    let mut visible_reader_target = BTreeMap::<String, u64>::new();
    let mut matching_prefixes = 0usize;
    let mut matching_reader_observations = 0usize;
    let mut frame_loss_sums = [0u64; 8];
    let mut frame_source_correct = [0usize; 8];
    let mut frame_physical_first_wins = [0usize; 8];
    let mut frame_preferences = BTreeMap::<(usize, bool, bool, usize), [i8; 8]>::new();
    let mut posthoc_best_sum = 0u64;
    let mut all_score_checks = 0usize;
    let mut exact_picks = 0usize;
    let mut original_identity = 0usize;
    let mut rows_with_loss = 0usize;
    let mut rows_with_picks = 0usize;
    let mut rows_with_score = 0usize;
    let mut rows_with_lower = 0usize;
    let mut native_loss_sum = 0u64;
    let mut counterfactual_loss_sum = 0u64;
    let mut n_score_entries = 0usize;
    let mut total_positive = 0usize;
    let mut null_pairs = 0usize;
    let mut neg_pairs = 0usize;
    for r in rows {
        let article = r["article"].as_u64().unwrap() as usize;
        assert!([0, 2, 3].contains(&article));
        let side = r["side"].as_u64().unwrap() as usize;
        let sw = r["swap"].as_bool().unwrap();
        let reverse = r["reverse"].as_bool().unwrap();
        assert!(side < 2);
        assert!(done.insert((article, sw, reverse, side), true).is_none());
        let target = r["expected"].as_u64().unwrap();
        let prefix_key = r["prefix_sha256"].as_str().unwrap().to_owned();
        if let Some(prior) = exact_prefix_target.insert(prefix_key, target) {
            assert_eq!(
                prior, target,
                "REFUSE contradictory next token for identical causal prefix"
            );
            matching_prefixes += 1;
        }
        // Q64 + all original physical source keys are observable, but are
        // not asserted to contain all necessary information for a language model.
        let feature_key =
            serde_json::to_string(&[&r["original_query64"], &r["original_visible_keys_head0"]])
                .unwrap();
        if let Some(prior) = visible_reader_target.insert(feature_key, target) {
            assert_eq!(
                prior, target,
                "REFUSE contradictory targets with same observed reader geometry"
            );
            matching_reader_observations += 1;
        }
        assert_eq!(r["sham_matches_original_native"], true);
        assert_eq!(r["source_keys_unchanged"], true);
        assert_eq!(r["no_source_address_training"], true);
        assert_eq!(r["all_original_fast_reference_tokens_match"], true);
        assert_eq!(r["prefix_sha256"].as_str().unwrap().len(), 64);
        let n = r["original_visible_rivals"].as_u64().unwrap() as usize;
        assert!(n >= r["source_entries"].as_array().unwrap().len());
        let q = v32(&r["original_query64"]);
        assert_eq!(q.len(), 64);
        let original_loss = r["native_original_loss"].as_u64().unwrap();
        assert_eq!(
            original_loss,
            r["native_original_coarse_loss"].as_u64().unwrap()
                + r["native_original_fine_loss"].as_u64().unwrap()
        );
        let losses = r["frame_native_total_next_bpe_losses"].as_array().unwrap();
        assert_eq!(losses.len(), 8);
        assert_eq!(losses[0], original_loss);
        let best = losses.iter().map(|x| x.as_u64().unwrap()).min().unwrap();
        assert_eq!(r["frame_best_loss"], best);
        let indices = losses
            .iter()
            .enumerate()
            .filter_map(|(i, x)| (x.as_u64().unwrap() == best).then_some(i))
            .collect::<Vec<_>>();
        assert_eq!(ids(&r["posthoc_best_frame_indices"]), indices);
        let picks = r["frame_actual_sparse_picks"].as_array().unwrap();
        let support = r["frame_actual_sparse_positive"].as_array().unwrap();
        let queries = r["frame_query64"].as_array().unwrap();
        let scores = r["frame_actual_all_rival_scores"].as_array().unwrap();
        for s in [&picks, &support, &queries, &scores] {
            assert_eq!(s.len(), 8);
        }
        let mut sample_loss_diff = 0;
        let mut sample_pick_diff = 0;
        let mut sample_score_diff = 0;
        let raw = vpair(&scores[0]);
        assert_eq!(raw.len(), n);
        let original_keys = r["original_visible_keys_head0"].as_array().unwrap();
        assert_eq!(original_keys.len(), n);
        let original_picks = ids(&r["original_sparse_picks"]);
        assert_eq!(ids(&picks[0]), original_picks);
        assert_eq!(ids(&support[0]), ids(&r["original_sparse_positive"]));
        let original_source = [
            r["native_original_source_scores"][0].as_i64().unwrap() as i32,
            r["native_original_source_scores"][1].as_i64().unwrap() as i32,
        ];
        for j in 0..2 {
            let entry = r["source_entries"][j].as_u64().unwrap() as usize;
            assert_eq!(
                original_source[j],
                raw.iter().find(|&&(e, _)| e == entry).unwrap().1
            );
        }
        let mut preferences = [-1i8; 8];
        let e0 = r["source_entries"][0].as_u64().unwrap() as usize;
        let e1 = r["source_entries"][1].as_u64().unwrap() as usize;
        let physical_first = r["first_physical_source_side"].as_u64().unwrap() as usize;
        for i in 0..8 {
            let actual_query = v32(&queries[i]);
            assert_eq!(actual_query, qframe(&q, Q8[i]));
            let f = vpair(&scores[i]);
            assert_eq!(f.len(), n);
            for (j, &(entry, score_value)) in f.iter().enumerate() {
                assert_eq!(entry, raw[j].0);
                // Independently recompute the original signed integer score from
                // saved frozen keys and the precisely rotated query, not score text.
                let key_row = &original_keys[j];
                assert_eq!(entry, key_row[0].as_u64().unwrap() as usize);
                let key = v32(&key_row[1]);
                assert_eq!(key.len(), KV_KEY_DIM);
                assert_eq!(score_value, score(&actual_query, &key));
                assert_eq!(
                    score_value,
                    i32::try_from(scores[i][j][1].as_i64().unwrap()).unwrap()
                );
                all_score_checks += 1;
            }
            let s0 = f.iter().find(|&&(e, _)| e == e0).unwrap().1;
            let s1 = f.iter().find(|&&(e, _)| e == e1).unwrap().1;
            preferences[i] = if s0 > s1 {
                0
            } else if s1 > s0 {
                1
            } else {
                2
            };
            frame_source_correct[i] += usize::from(preferences[i] == side as i8);
            frame_physical_first_wins[i] += usize::from(preferences[i] == physical_first as i8);
            frame_loss_sums[i] += losses[i].as_u64().unwrap();
            let top = kv_top_k(&f.iter().map(|x| x.1).collect::<Vec<_>>());
            let expected = top.iter().map(|&(j, _)| f[j].0).collect::<Vec<_>>();
            assert_eq!(ids(&picks[i]), expected, "native top8 mismatch");
            exact_picks += 1;
            let z = top.iter().map(|&(_, value)| value).collect::<Vec<_>>();
            let (weights, _support_count) = kv_sparsemax(&z);
            let positive = expected
                .iter()
                .zip(weights.iter())
                .filter_map(|(&entry, &weight)| (weight > 0).then_some(entry))
                .collect::<Vec<_>>();
            assert_eq!(
                ids(&support[i]),
                positive,
                "native sparsemax positive-source mismatch"
            );
            total_positive += positive.len();
            if i == 0 {
                original_identity += 1;
            } else {
                sample_loss_diff += usize::from(losses[i] != losses[0]);
                sample_pick_diff += usize::from(picks[i] != picks[0]);
                sample_score_diff += usize::from(scores[i] != scores[0]);
            }
            counterfactual_loss_sum =
                counterfactual_loss_sum.saturating_add(losses[i].as_u64().unwrap());
        }
        assert!(frame_preferences
            .insert((article, sw, reverse, side), preferences)
            .is_none());
        posthoc_best_sum += best;
        assert_eq!(r["frame_next_bpe_loss_changes"], sample_loss_diff);
        assert_eq!(r["frame_sparse_pick_changes"], sample_pick_diff);
        assert_eq!(r["frame_score_changes"], sample_score_diff);
        rows_with_loss += usize::from(sample_loss_diff > 0);
        rows_with_picks += usize::from(sample_pick_diff > 0);
        rows_with_score += usize::from(sample_score_diff > 0);
        rows_with_lower += usize::from(best < original_loss);
        native_loss_sum += original_loss;
        n_score_entries += n;
        // A Q8 global negation is a sign flip of query head0. Its pairwise
        // original native scores negate except for rounding. Track rather than
        // asserting exact negation across rounded signed division.
        for &(entry, s) in &raw {
            let neg = vpair(&scores[1])
                .iter()
                .find(|&&(e, _)| e == entry)
                .unwrap()
                .1;
            neg_pairs += 1;
            null_pairs += usize::from(s == 0 && neg == 0);
        }
    }
    assert_eq!(done.len(), 24);
    let s = summaries[0];
    for (field, value) in [
        ("original_rows", 24),
        ("native_counterfactuals", 192),
        ("rows_with_true_next_bpe_loss_difference", rows_with_loss),
        ("rows_with_native_sparse_picks_changed", rows_with_picks),
        ("rows_with_native_source_scores_changed", rows_with_score),
        (
            "rows_with_posthoc_lower_real_next_bpe_loss",
            rows_with_lower,
        ),
    ] {
        assert_eq!(s[field], value, "summary mismatch {field}");
    }
    assert_eq!(s["model_still_original_sha"], seal[0]["model_sha256"]);
    assert_eq!(s["frame_selection_learned"], false);
    assert_eq!(s["checkpoint_written"], false);
    assert_eq!(s["source_label_gradient"], false);
    for i in 0..8 {
        let mut reciprocal = 0usize;
        for a in [0usize, 2, 3] {
            for sw in [false, true] {
                for rev in [false, true] {
                    let q0 = &frame_preferences[&(a, sw, rev, 0)];
                    let q1 = &frame_preferences[&(a, sw, rev, 1)];
                    reciprocal += usize::from(q0[i] == 0 && q1[i] == 1);
                }
            }
        }
        println!(
            "{}",
            json!({"stage":"fixed_frame_diagnostic",
          "frame":i,"native_next_bpe_loss_sum":frame_loss_sums[i],
          "native_correct_actor_source_queries":frame_source_correct[i],
          "native_first_physical_source_wins":frame_physical_first_wins[i],
          "native_reciprocal_source_pairs":reciprocal,
          "evaluated_on_same_historical_training_panel":true,
          "not_learned_or_deployed":true})
        );
    }
    println!(
        "{}",
        json!({"stage":"independent_audit","schema":"ar011/saved-native-frame-loss-audit/1",
   "verdict":"PASS","rows":24,"actual_native_target_losses_checked":192,
   "independently_recomputed_actual_native_integer_scores":all_score_checks,
   "exact_native_top8_pick_checks":exact_picks,
   "sham_rows":original_identity,"posthoc_lower_true_ntp_loss_rows":rows_with_lower,
   "posthoc_oracle_best_loss_sum_not_a_selector":posthoc_best_sum,
   "native_baseline_target_loss_sum":native_loss_sum,
   "all_candidate_target_loss_sum":counterfactual_loss_sum,
   "native_visible_rivals_total_across_rows":n_score_entries,
   "positive_sparse_source_entries_checked":total_positive,
   "q8_sign_flip_score_pairs":neg_pairs,"exact_zero_null_score_pairs":null_pairs,
   "identical_causal_prefix_collisions":matching_prefixes,
   "identical_reader_feature_collisions":matching_reader_observations,
   "semantic_state_sufficiency_proven":false,
   "no_source_label_training":true,"no_model_loaded":true,"S21_sealed":true})
    );
}
fn main() {
    audit();
}
