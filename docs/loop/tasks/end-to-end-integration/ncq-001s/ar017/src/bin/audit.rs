//! AR-017 independent saved-only integer verifier of actual native
//! hierarchical loss_and_grad_64 under original and full-source copy votes.
//! Does NOT load original checkpoint or run a training optimizer.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};
use uor_r4_native_vector::{
    butterfly_kvread::{
        kv_copy_coarse, kv_copy_fine, kv_mix_heads, kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM,
    },
    butterfly_rotor::{loss_and_grad_64, LossKind},
};
const AR016: &str = "f8dff00d869b0e12cd4b111134471e44e6782a26f419542b565be47748c65d04";
const AR014: &str = "d24d73bd2370a18d8fa9c2564405857b52a33d4f96f4019569524e0175ab73d5";
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn load(p: &str) -> Vec<Value> {
    fs::read_to_string(p)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
fn i(v: &Value) -> i32 {
    i32::try_from(v.as_i64().unwrap()).unwrap()
}
fn u(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
fn arr(v: &Value) -> Vec<i32> {
    v.as_array().unwrap().iter().map(i).collect()
}
fn bools(v: &Value) -> Vec<bool> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_bool().unwrap())
        .collect()
}
fn pairs(v: &Value) -> Vec<(usize, i32)> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| (u(&x[0]), i(&x[1])))
        .collect()
}
fn scores(q: &[i32], keys: &[Vec<i32>]) -> Vec<i32> {
    let a: &[i32; KV_KEY_DIM] = q.try_into().unwrap();
    keys.iter()
        .map(|k| kv_score(a, k.as_slice().try_into().unwrap()))
        .collect()
}
fn norm(z: &[i32]) -> Vec<i32> {
    assert!(!z.is_empty() && z.len() <= 64);
    let lowest = i64::from(*z.iter().min().unwrap());
    let units = z
        .iter()
        .map(|&a| 65_536 + i64::from(a) - lowest)
        .collect::<Vec<_>>();
    let total = units.iter().sum::<i64>();
    assert!(total > 0);
    let mut w = units
        .iter()
        .map(|&v| (32768 * v / total) as i32)
        .collect::<Vec<_>>();
    let remain = (32768 - w.iter().map(|&x| i64::from(x)).sum::<i64>()) as usize;
    let mut order = (0..z.len()).collect::<Vec<_>>();
    order.sort_by(|&a, &b| {
        (32768 * units[b] % total)
            .cmp(&(32768 * units[a] % total))
            .then_with(|| a.cmp(&b))
    });
    for &j in order.iter().take(remain) {
        w[j] += 1;
    }
    assert!(w.iter().all(|&x| x > 0));
    assert_eq!(w.iter().sum::<i32>(), 32768);
    w
}
fn calc(
    raw_coarse: &[i32],
    raw_fine: &[i32],
    votes: &[(usize, i32)],
    gate: i32,
    target_c: usize,
    target_f: usize,
    kind: LossKind,
) -> (u64, u64, u64, Vec<i32>, Vec<i32>) {
    assert_eq!(raw_coarse.len(), 64);
    assert_eq!(raw_fine.len(), 64);
    assert!(gate >= 0 && gate <= 32768);
    let c = kv_copy_coarse(votes);
    let f = kv_copy_fine(votes, target_c);
    let mut mixed_c = [0i32; 64];
    let mut mixed_f = [0i32; 64];
    for j in 0..64 {
        mixed_c[j] = kv_mix_heads(raw_coarse[j], &[(c[j], gate)]);
        mixed_f[j] = kv_mix_heads(raw_fine[j], &[(f[j], gate)]);
    }
    let (lc, _) = loss_and_grad_64(&mixed_c, target_c, kind);
    let (lf, _) = loss_and_grad_64(&mixed_f, target_f, kind);
    (
        lc.saturating_add(lf),
        lc,
        lf,
        mixed_c.to_vec(),
        mixed_f.to_vec(),
    )
}
fn best(scores: &[i32], allowed: &[bool]) -> usize {
    assert_eq!(scores.len(), 64);
    assert_eq!(allowed.len(), 64);
    (0..64)
        .filter(|&j| allowed[j])
        .max_by(|&a, &b| scores[a].cmp(&scores[b]).then_with(|| b.cmp(&a)))
        .unwrap()
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(
        args.len(),
        4,
        "audit AR017_NATIVE AR016_NATIVE AR014_NATIVE"
    );
    let ar017 = load(&args[1]);
    let b16 = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&b16), AR016);
    let b14 = fs::read(&args[3]).unwrap();
    assert_eq!(sha(&b14), AR014);
    let original16 = String::from_utf8(b16)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|x| x["stage"] == "row")
        .collect::<Vec<_>>();
    let original14 = String::from_utf8(b14)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|x| x["stage"] == "actor_eval" && x["arm"] == "frozen")
        .collect::<Vec<_>>();
    assert_eq!(original16.len(), 48);
    assert_eq!(original14.len(), 56);
    let seal = ar017
        .iter()
        .filter(|r| r["stage"] == "seal")
        .collect::<Vec<_>>();
    let rows = ar017
        .iter()
        .filter(|r| r["stage"] == "actor_row")
        .collect::<Vec<_>>();
    let ordinary = ar017
        .iter()
        .filter(|r| r["stage"] == "ordinary_row")
        .collect::<Vec<_>>();
    let summary = ar017
        .iter()
        .filter(|r| r["stage"] == "summary")
        .collect::<Vec<_>>();
    assert_eq!(
        (seal.len(), rows.len(), ordinary.len(), summary.len()),
        (1, 48, 16, 1)
    );
    let s = seal[0];
    assert_eq!(
        s["original_model_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        s["original_tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(s["sealed_S21_not_opened"], true);
    assert_eq!(s["extra6_not_opened"], true);
    assert_eq!(s["no_training"], true);
    let kind = LossKind::from_code(
        s["loss_kind_code"].as_u64().unwrap() as u8,
        i(&s["loss_kind_parameter"]),
    )
    .unwrap();
    let mut seen = BTreeSet::new();
    let mut source_score_checks = 0usize;
    let mut finite_tests = 0usize;
    let mut original_excluded = 0usize;
    let mut excluded_any = 0usize;
    let mut excluded_coarse = 0usize;
    let mut excluded_fine = 0usize;
    let mut sum_original = BTreeMap::<String, u64>::new();
    let mut sum_full = BTreeMap::<String, u64>::new();
    let mut correct_original = BTreeMap::<String, usize>::new();
    let mut correct_full = BTreeMap::<String, usize>::new();
    let mut source_original_positive = 0usize;
    let mut original_frozen_correct = 0usize;
    let mut full_greedy_correct = 0usize;
    let mut native_controls = 0usize;
    for r in rows {
        let a = u(&r["article"]);
        let sw = r["swap"].as_bool().unwrap();
        let rev = r["reverse"].as_bool().unwrap();
        let actor = u(&r["actor"]);
        let panel = r["panel"].as_str().unwrap().to_owned();
        assert!(actor < 2 && (panel == "train24" || panel == "historical_strict24"));
        if panel == "train24" {
            assert!([0, 2, 3].contains(&a));
        } else {
            assert!([1, 4, 5].contains(&a));
        }
        assert!(seen.insert((a, sw, rev, actor)));
        assert_eq!(r["no_source_oracle_in_native_operator"], true);
        assert_eq!(
            r["earlier_hidden_KV_residual_remained_original_sparse"],
            true
        );
        assert_eq!(r["all_source_finite_score_not_parameter_gradient"], true);
        assert_eq!(r["original_model_checkpoint_unchanged"], true);
        let prior = original16
            .iter()
            .filter(|p| {
                p["article"] == a && p["swap"] == sw && p["reverse"] == rev && p["actor"] == actor
            })
            .collect::<Vec<_>>();
        assert_eq!(prior.len(), 1);
        let frozen = original14
            .iter()
            .filter(|p| {
                p["article"] == a && p["swap"] == sw && p["reverse"] == rev && p["actor"] == actor
            })
            .collect::<Vec<_>>();
        assert_eq!(frozen.len(), 1);
        let prior = prior[0];
        let frozen = frozen[0];
        assert_eq!(prior["original_q64"], r["query64"]);
        assert_eq!(prior["native_original_scores"], r["source_scores"]);
        assert_eq!(prior["memory_keys64"], r["memory_keys64"]);
        assert_eq!(
            prior["memory_tokens"],
            r["source_tokens_from_original_memory"]
        );
        assert_eq!(prior["native_original_greedy"], r["original_generated"]);
        assert_eq!(frozen["native_next_bpe_loss"], r["original_sparse_loss"]);
        assert_eq!(frozen["actual_native_greedy"], r["original_generated"]);
        assert_eq!(
            prior["expected_offline_only"],
            r["expected_for_native_loss_only"]
        );
        let q = arr(&r["query64"]);
        let keys = r["memory_keys64"]
            .as_array()
            .unwrap()
            .iter()
            .map(arr)
            .collect::<Vec<_>>();
        let score = arr(&r["source_scores"]);
        let tokens = r["source_tokens_from_original_memory"]
            .as_array()
            .unwrap()
            .iter()
            .map(u)
            .collect::<Vec<_>>();
        let source_full = arr(&r["source_full_weights"]);
        let excluded = bools(&r["original_sparse_positive"]);
        let n = score.len();
        assert!(n > 0 && n <= 64);
        assert_eq!(
            (keys.len(), tokens.len(), source_full.len(), excluded.len()),
            (n, n, n, n)
        );
        assert_eq!(scores(&q, &keys), score);
        source_score_checks += n;
        let top = kv_top_k(&score);
        let (weights, _) = kv_sparsemax(&top.iter().map(|&(_, v)| v).collect::<Vec<_>>());
        let mut positive = vec![false; n];
        for (&(j, _), &w) in top.iter().zip(&weights) {
            positive[j] = w > 0;
        }
        assert_eq!(positive, excluded);
        let full = norm(&score);
        assert_eq!(full, source_full);
        let original_votes = pairs(&r["original_sparse_votes"]);
        let votes = pairs(&r["source_lexical_votes"]);
        assert_eq!(votes.len(), n);
        for j in 0..n {
            assert_eq!(votes[j].1, full[j]);
            assert_eq!(votes[j].0, prior["lexical_slots_from_observed_values"][j]);
            assert_eq!(tokens[j], u(&prior["memory_tokens"][j]));
        }
        let raw_c = arr(&r["raw_coarse"]);
        let raw_f = arr(&r["raw_target_fine"]);
        let gate = i(&r["copy_gate_q15"]);
        let tc = u(&r["target_coarse"]);
        let tf = u(&r["target_fine"]);
        let original = calc(&raw_c, &raw_f, &original_votes, gate, tc, tf, kind);
        let full_calc = calc(&raw_c, &raw_f, &votes, gate, tc, tf, kind);
        assert_eq!(original.0, r["original_sparse_loss"]);
        assert_eq!(original.1, r["original_sparse_coarse_loss"]);
        assert_eq!(original.2, r["original_sparse_fine_loss"]);
        assert_eq!(original.3, arr(&r["original_sparse_coarse"]));
        assert_eq!(original.4, arr(&r["original_sparse_target_fine"]));
        assert_eq!(full_calc.0, r["full_source_loss"]);
        assert_eq!(full_calc.1, r["full_source_coarse_loss"]);
        assert_eq!(full_calc.2, r["full_source_fine_loss"]);
        assert_eq!(full_calc.3, arr(&r["full_source_coarse"]));
        assert_eq!(full_calc.4, arr(&r["full_source_target_fine"]));
        let allowed = bools(&r["admissible_coarse"]);
        assert_eq!(
            best(&original.3, &allowed),
            u(&r["original_sparse_chosen_coarse"])
        );
        assert_eq!(
            best(&full_calc.3, &allowed),
            u(&r["full_source_chosen_coarse"])
        );
        assert_eq!(
            best(&full_calc.3, &allowed),
            u(&r["full_source_copy_only_selected_coarse"])
        );
        let expected = u(&r["expected_for_native_loss_only"]);
        assert_eq!(
            r["original_correct_generated"],
            u(&r["original_generated"]) == expected
        );
        assert_eq!(
            r["full_source_copy_only_correct_generated"],
            u(&r["full_source_copy_only_greedy"]) == expected
        );
        let correct_slot_source = u(&r["source_entries_offline"][actor]) - u(&r["physical_start"]);
        assert!(correct_slot_source < n);
        assert_eq!(
            source_full[correct_slot_source],
            i(&r["actual_correct_source_full_weight"])
        );
        assert_eq!(
            excluded[correct_slot_source],
            r["actual_correct_source_original_sparse_positive"]
        );
        source_original_positive += usize::from(excluded[correct_slot_source]);
        let pert = r["perturb_all_sources"].as_array().unwrap();
        assert_eq!(pert.len(), n);
        let mut own_excl = 0;
        let mut changed_excl = 0;
        let mut coarse_excl = 0;
        let mut fine_excl = 0;
        for (j, receipt) in pert.iter().enumerate() {
            assert_eq!(u(&receipt["physical_entry"]), u(&r["physical_start"]) + j);
            assert_eq!(receipt["original_sparse_positive"], excluded[j]);
            assert_eq!(receipt["base_weight"], full[j]);
            let mut zp = score.clone();
            let mut zm = score.clone();
            zp[j] += 1024;
            zm[j] -= 1024;
            let wp = norm(&zp);
            let wm = norm(&zm);
            assert_eq!(receipt["plus_weight"], wp[j]);
            assert_eq!(receipt["minus_weight"], wm[j]);
            let vote_p = votes
                .iter()
                .zip(&wp)
                .map(|(&(slot, _), &w)| (slot, w))
                .collect::<Vec<_>>();
            let vote_m = votes
                .iter()
                .zip(&wm)
                .map(|(&(slot, _), &w)| (slot, w))
                .collect::<Vec<_>>();
            let p = calc(&raw_c, &raw_f, &vote_p, gate, tc, tf, kind);
            let m = calc(&raw_c, &raw_f, &vote_m, gate, tc, tf, kind);
            for (prefix, res) in [("plus", p), ("minus", m)] {
                assert_eq!(receipt[format!("{prefix}_loss")], res.0);
                assert_eq!(receipt[format!("{prefix}_coarse_loss")], res.1);
                assert_eq!(receipt[format!("{prefix}_fine_loss")], res.2);
            }
            finite_tests += 2;
            if !excluded[j] {
                own_excl += 1;
                changed_excl += usize::from(
                    receipt["plus_loss"] != full_calc.0 || receipt["minus_loss"] != full_calc.0,
                );
                coarse_excl += usize::from(
                    receipt["plus_coarse_loss"] != full_calc.1
                        || receipt["minus_coarse_loss"] != full_calc.1,
                );
                fine_excl += usize::from(
                    receipt["plus_fine_loss"] != full_calc.2
                        || receipt["minus_fine_loss"] != full_calc.2,
                );
            }
        }
        assert_eq!(r["excluded_source_count"], own_excl);
        assert_eq!(r["excluded_source_true_loss_changes"], changed_excl);
        assert_eq!(r["excluded_source_coarse_loss_changes"], coarse_excl);
        assert_eq!(r["excluded_source_fine_loss_changes"], fine_excl);
        original_excluded += own_excl;
        excluded_any += changed_excl;
        excluded_coarse += coarse_excl;
        excluded_fine += fine_excl;
        *sum_original.entry(panel.clone()).or_default() += original.0;
        *sum_full.entry(panel.clone()).or_default() += full_calc.0;
        *correct_original.entry(panel.clone()).or_default() +=
            usize::from(best(&original.3, &allowed) == tc);
        *correct_full.entry(panel).or_default() += usize::from(best(&full_calc.3, &allowed) == tc);
        original_frozen_correct += usize::from(u(&r["original_generated"]) == expected);
        full_greedy_correct += usize::from(u(&r["full_source_copy_only_greedy"]) == expected);
        native_controls += 1;
    }
    assert_eq!(seen.len(), 48);
    let mut seen_ordinary = BTreeSet::new();
    let mut ordinary_orig = 0u64;
    let mut ordinary_full = 0u64;
    let original_ord = String::from_utf8(fs::read(&args[3]).unwrap())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|x| x["stage"] == "ordinary_eval" && x["arm"] == "frozen")
        .collect::<Vec<_>>();
    assert_eq!(original_ord.len(), 16);
    for r in ordinary {
        let ix = u(&r["ordinary_index"]);
        assert!(seen_ordinary.insert(ix));
        assert_eq!(r["original_fast_reference_parity"], true);
        let frozen = original_ord
            .iter()
            .filter(|x| x["ordinary_index"] == ix)
            .collect::<Vec<_>>();
        assert_eq!(frozen.len(), 1);
        assert_eq!(r["original_loss"], frozen[0]["native_loss"]);
        ordinary_orig += r["original_loss"].as_u64().unwrap();
        ordinary_full += r["full_source_loss"].as_u64().unwrap();
        assert_eq!(
            r["full_source_loss"],
            r["full_source_coarse_loss"].as_u64().unwrap()
                + r["full_source_fine_loss"].as_u64().unwrap()
        );
    }
    assert_eq!(seen_ordinary.len(), 16);
    assert_eq!(ordinary_orig, 25_256_176);
    assert_eq!(summary[0]["actor_rows"], 48);
    assert_eq!(summary[0]["ordinary_rows"], 16);
    assert_eq!(
        summary[0]["no_parameter_gradient_or_learned_actor_claim"],
        true
    );
    assert_eq!(summary[0]["sealed_S21_test_opened"], false);
    println!(
        "{}",
        json!({"stage":"independent_audit","verdict":"PASS",
   "original_native_loss_kind_code":s["loss_kind_code"],
   "source_key_score_recomputations":source_score_checks,
   "genuine_original_native_hierarchical_loss_finite_perturbations":finite_tests,
   "original_native_sparse_sham_loss_parity_rows":native_controls,
   "originally_sparse_excluded_sources":original_excluded,
   "excluded_sources_with_true_next_bpe_loss_change":excluded_any,
   "excluded_sources_with_coarse_loss_change":excluded_coarse,
   "excluded_sources_with_fine_loss_change":excluded_fine,
   "train24_original_sparse_loss_sum":sum_original["train24"],
   "train24_full_copy_loss_sum":sum_full["train24"],
   "strict24_original_sparse_loss_sum":sum_original["historical_strict24"],
   "strict24_full_copy_loss_sum":sum_full["historical_strict24"],
   "correct_target_coarse_original_total":correct_original.values().sum::<usize>(),
   "correct_target_coarse_full_copy_total":correct_full.values().sum::<usize>(),
   "original_frozen_correct_generated":original_frozen_correct,
   "full_source_copy_only_correct_generated":full_greedy_correct,
   "ordinary16_frozen_loss":ordinary_orig,
   "ordinary16_full_copy_loss":ordinary_full,
   "AR016_exact_frozen_original_source_crosschecks":48,
   "AR014_original_native_loss_crosschecks":48,
   "no_model_or_optimizer_loaded":true,"no_model_trained":true,
   "score_not_parameter_credit":true,"S21_sealed":true})
    );
}
