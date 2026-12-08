//! AR-005 independent original evidence audit; no model checkpoint or gradient calls.
use serde_json::{json, Value};
use std::{env, fs};
use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};
fn v32(x: &Value) -> Vec<i32> {
    x.as_array()
        .unwrap()
        .iter()
        .map(|v| i32::try_from(v.as_i64().unwrap()).unwrap())
        .collect()
}
fn i(x: &Value) -> usize {
    x.as_u64().unwrap() as usize
}
fn dot(a: &[i32], b: &[i32]) -> i128 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum()
}
fn sub(a: &[i32], b: &[i32]) -> Vec<i32> {
    a.iter().zip(b).map(|(&x, &y)| x - y).collect()
}
fn add(a: &[i32], b: &[i32]) -> Vec<i32> {
    a.iter().zip(b).map(|(&x, &y)| x + y).collect()
}
fn find<'a>(
    rs: &'a [&Value],
    arm: &str,
    panel: &str,
    a: usize,
    swap: bool,
    reverse: bool,
    side: usize,
) -> &'a Value {
    let hits = rs
        .iter()
        .copied()
        .filter(|r| {
            r["arm"] == arm
                && r["panel"] == panel
                && r["article"] == a
                && r["swap"] == swap
                && r["reverse"] == reverse
                && r["side"] == side
        })
        .collect::<Vec<_>>();
    assert_eq!(hits.len(), 1);
    hits[0]
}
fn audit() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 2);
    let all = fs::read_to_string(&args[1])
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .collect::<Vec<_>>();
    let by = |stage: &str| {
        all.iter()
            .filter(|r| r["stage"] == stage)
            .collect::<Vec<_>>()
    };
    let seal = by("seal");
    let reads = by("readout");
    let pairs = by("query_pair");
    let summaries = by("panel_summary");
    let orders = by("order_counterfactual");
    let order_summaries = by("order_summary");
    let credit = by("training_credit");
    let change = by("native_update");
    let ordinary = by("ordinary_heldout");
    assert_eq!(
        (
            seal.len(),
            reads.len(),
            pairs.len(),
            summaries.len(),
            orders.len(),
            order_summaries.len(),
            credit.len(),
            change.len(),
            ordinary.len()
        ),
        (1, 112, 56, 6, 56, 6, 1, 1, 1)
    );
    assert_eq!(
        seal[0]["checkpoint_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seal[0]["tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(seal[0]["s21_test_opened"], false);
    assert_eq!(seal[0]["source_address_supervision"], false);
    let mut native = 0;
    let mut same_keys = 0;
    let mut order_ch = 0;
    let mut correct_recip = 0;
    let mut correct_second = 0;
    let panels = [
        ("train24", &[0usize, 2, 3][..]),
        ("strict_heldout24", &[1usize, 4, 5][..]),
        ("extra8", &[6usize][..]),
    ];
    for arm in ["frozen", "one_step_copy_only"] {
        for (panel, articles) in panels {
            let mut first = 0;
            let mut right = 0;
            let mut pairs_good = 0;
            let mut after_first = 0;
            let mut after_second = 0;
            let mut aligned = 0;
            let mut dominates = 0;
            let mut second_positive = 0;
            let mut quot = Vec::new();
            let mut zero_bias = 0;
            for &a in articles {
                for swap in [false, true] {
                    for reverse in [false, true] {
                        let x = find(&reads, arm, panel, a, swap, reverse, 0);
                        let y = find(&reads, arm, panel, a, swap, reverse, 1);
                        assert_eq!(x["physical_key0"], y["physical_key0"]);
                        assert_eq!(x["physical_key1"], y["physical_key1"]);
                        same_keys += 1;
                        assert_eq!(x["actual_writer_steps"], y["actual_writer_steps"]);
                        for r in [x, y] {
                            assert_eq!(r["reference_fast_parity_all_tokens"], true);
                            let q = v32(&r["query64"]);
                            let keys = [v32(&r["physical_key0"]), v32(&r["physical_key1"])];
                            let qq: &[i32; KV_KEY_DIM] = q.as_slice().try_into().unwrap();
                            for k in 0..2 {
                                let kk: &[i32; KV_KEY_DIM] = keys[k].as_slice().try_into().unwrap();
                                assert_eq!(
                                    kv_score(qq, kk),
                                    r["source_native_scores"][k].as_i64().unwrap() as i32
                                );
                                native += 1;
                            }
                            let side = i(&r["side"]);
                            let physical = i(&r["first_side"]);
                            first += usize::from(
                                r["source_native_scores"][physical].as_i64().unwrap()
                                    > r["source_native_scores"][1 - physical].as_i64().unwrap(),
                            );
                            right += usize::from(
                                r["source_native_scores"][side].as_i64().unwrap()
                                    > r["source_native_scores"][1 - side].as_i64().unwrap(),
                            );
                            if side == physical {
                                after_first += usize::from(r["greedy"] == r["expected"]);
                            } else {
                                after_second += usize::from(r["greedy"] == r["expected"]);
                                second_positive +=
                                    usize::from(r["source_sparse_positive"][side] == true);
                            }
                        }
                        let dq = sub(&v32(&x["query64"]), &v32(&y["query64"]));
                        let dk = sub(&v32(&x["physical_key0"]), &v32(&x["physical_key1"]));
                        let d = dot(&dq, &dk);
                        let b = dot(&add(&v32(&x["query64"]), &v32(&y["query64"])), &dk);
                        aligned += usize::from(d > 0);
                        dominates += usize::from(d > 0 && d.abs() > b.abs());
                        if b != 0 {
                            quot.push((d as f64 / b as f64).abs());
                        } else {
                            zero_bias += 1;
                        }
                        pairs_good += usize::from(
                            x["source_native_scores"][0].as_i64().unwrap()
                                > x["source_native_scores"][1].as_i64().unwrap()
                                && y["source_native_scores"][1].as_i64().unwrap()
                                    > y["source_native_scores"][0].as_i64().unwrap(),
                        );
                        let match_pair = pairs
                            .iter()
                            .filter(|r| {
                                r["arm"] == arm
                                    && r["panel"] == panel
                                    && r["article"] == a
                                    && r["swap"] == swap
                                    && r["reverse"] == reverse
                            })
                            .collect::<Vec<_>>();
                        assert_eq!(match_pair.len(), 1);
                        assert_eq!(match_pair[0]["raw_bias_two_B"], b.to_string());
                        assert_eq!(match_pair[0]["raw_discrimination_two_D"], d.to_string());
                        assert_eq!(
                            match_pair[0]["native_reciprocal"],
                            x["source_native_scores"][0].as_i64().unwrap()
                                > x["source_native_scores"][1].as_i64().unwrap()
                                && y["source_native_scores"][1].as_i64().unwrap()
                                    > y["source_native_scores"][0].as_i64().unwrap()
                        );
                    }
                }
            }
            quot.sort_by(f64::total_cmp);
            let median = if quot.is_empty() {
                None
            } else {
                Some(if quot.len() % 2 == 0 {
                    (quot[quot.len() / 2 - 1] + quot[quot.len() / 2]) / 2.0
                } else {
                    quot[quot.len() / 2]
                })
            };
            let matching = summaries
                .iter()
                .filter(|r| r["arm"] == arm && r["panel"] == panel)
                .collect::<Vec<_>>();
            assert_eq!(matching.len(), 1);
            let s = matching[0];
            for (name, n) in [
                ("first_source_wins", first),
                ("correct_source_wins", right),
                ("reciprocal_pairs", pairs_good),
                ("correct_first_greedy", after_first),
                ("correct_second_greedy", after_second),
                ("second_source_positive", second_positive),
                ("positive_alignment_pairs", aligned),
                ("discrimination_dominates_pairs", dominates),
                ("zero_bias_pairs", zero_bias),
                ("finite_bias_pairs", quot.len()),
            ] {
                assert_eq!(i(&s[name]), n, "wrong summary {name} on {arm} {panel}");
            }
            if let Some(med) = median {
                assert!((med - s["median_abs_D_over_B"].as_f64().unwrap()).abs() < 1e-9);
            }
            if panel == "strict_heldout24" {
                correct_recip += pairs_good;
                correct_second += after_second;
            }
            let summary_order = order_summaries
                .iter()
                .filter(|r| r["arm"] == arm && r["panel"] == panel)
                .collect::<Vec<_>>();
            assert_eq!(summary_order.len(), 1);
            let mut changed = 0;
            let mut compared = 0;
            for &a in articles {
                for swap in [false, true] {
                    for side in 0..2 {
                        let normal = find(&reads, arm, panel, a, swap, false, side);
                        let reversed = find(&reads, arm, panel, a, swap, true, side);
                        assert_eq!(normal["expected"], reversed["expected"]);
                        let flags = [
                            normal["physical_key0"] != reversed["physical_key0"],
                            normal["physical_key1"] != reversed["physical_key1"],
                        ];
                        changed += flags.iter().filter(|&&v| v).count();
                        compared += 2;
                        let o = orders
                            .iter()
                            .filter(|r| {
                                r["arm"] == arm
                                    && r["panel"] == panel
                                    && r["article"] == a
                                    && r["swap"] == swap
                                    && r["side"] == side
                            })
                            .collect::<Vec<_>>();
                        assert_eq!(o.len(), 1);
                        assert_eq!(o[0]["source_key0_changed"], flags[0]);
                        assert_eq!(o[0]["source_key1_changed"], flags[1]);
                    }
                }
            }
            order_ch += changed;
            assert_eq!(i(&summary_order[0]["source_keys_changed"]), changed);
            assert_eq!(i(&summary_order[0]["source_keys_compared"]), compared);
        }
    }
    assert_eq!(native, 224);
    assert_eq!(same_keys, 56);
    assert_eq!(credit[0]["source_address_training"], false);
    assert_eq!(i(&credit[0]["training_rows"]), 24);
    for mode in ["combined", "copy_only"] {
        assert!(i(&credit[0][mode]["wq_nonzero"]) > 0);
        assert!(i(&credit[0][mode]["wk_nonzero"]) > 0);
    }
    assert_eq!(change[0]["changes"]["non_wq_wk_state_unchanged"], true);
    assert_eq!(change[0]["changes"]["original_model_unchanged"], true);
    assert!(i(&change[0]["changes"]["wq_wk_coordinates_changed"]) > 0);
    assert_eq!(change[0]["updated_model_checkpoint_written"], false);
    assert_eq!(ordinary[0]["nondegrading"], false);
    assert_eq!(ordinary[0]["checkpoint_written"], false);
    println!(
        "{}",
        json!({"stage":"independent_audit","schema":"ar005/independent-audit/1","result":"PASS",
  "actual_native_scores_verified":native,"same_passage_writer_key_equalities":same_keys,
  "reversed_order_keys_changed":order_ch,"heldout_reciprocal_total_across_2_arms":correct_recip,
  "heldout_second_greedy_total_across_2_arms":correct_second,
  "training_gradient_nonzero":true,"wqwk_only_native_update":true,
  "ordinary4_non_degrading":false,"model_checkpoint_promoted":false,"s21_test_opened":false})
    );
}
fn main() {
    audit()
}
