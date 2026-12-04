//! Independent AR-008 signed gradient receipt audit.
//! No checkpoint, tokenizer, forward pass, or original BPTT accessed.
use serde_json::{json, Value};
use std::{collections::BTreeMap, env, fs};

fn uint(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
fn text128(v: &Value) -> i128 {
    v.as_str().unwrap().parse::<i128>().unwrap()
}
fn values(v: &Value) -> Vec<i64> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_i64().unwrap())
        .collect()
}
fn dot(a: &[i64], b: &[i64]) -> i128 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .try_fold(0i128, |acc, v| {
            acc.checked_add(v).ok_or("native signed dot overflow")
        })
        .unwrap()
}
fn norm(a: &[i64]) -> i128 {
    dot(a, a)
}
fn cos(a: &[i64], b: &[i64]) -> Option<f64> {
    let n = norm(a) as f64 * norm(b) as f64;
    if n <= 0.0 {
        None
    } else {
        Some(dot(a, b) as f64 / n.sqrt())
    }
}
fn mean(a: &[f64]) -> f64 {
    a.iter().sum::<f64>() / a.len() as f64
}
fn median(a: &[f64]) -> f64 {
    let mut s = a.to_vec();
    s.sort_by(f64::total_cmp);
    (s[5] + s[6]) / 2.0
}
fn near(x: f64, y: f64) {
    assert!(
        (x - y).abs() <= 1e-10 * x.abs().max(1.0),
        "saved metric differs {x} {y}"
    );
}
fn row<'a>(rows: &'a [&Value], article: usize, sw: bool, rev: bool, actor: usize) -> &'a Value {
    let all = rows
        .iter()
        .copied()
        .filter(|r| {
            r["article"] == article && r["swap"] == sw && r["reverse"] == rev && r["actor"] == actor
        })
        .collect::<Vec<_>>();
    assert_eq!(all.len(), 1, "registered row missing/duplicate");
    all[0]
}
fn source(r: &Value, param: &str) -> Vec<i64> {
    values(
        &r[if param == "wq" {
            "wq_gradient"
        } else {
            "wk_gradient"
        }],
    )
}
fn match_pair<'a>(
    rows: &'a [&Value],
    family: &str,
    a: usize,
    sw: bool,
    rev: bool,
    actor: usize,
    sw2: bool,
    rev2: bool,
    actor2: usize,
) -> &'a Value {
    let m = rows
        .iter()
        .copied()
        .filter(|r| {
            r["family"] == family
                && r["article"] == a
                && r["left"][0] == sw
                && r["left"][1] == rev
                && r["left"][2] == actor
                && r["right"][0] == sw2
                && r["right"][1] == rev2
                && r["right"][2] == actor2
        })
        .collect::<Vec<_>>();
    assert_eq!(m.len(), 1, "registered pair missing/duplicate");
    m[0]
}
fn check_pair(
    p: &Value,
    l: &Value,
    r: &Value,
    cosine_wq: &mut Vec<f64>,
    cosine_wk: &mut Vec<f64>,
    signs: &mut [usize; 2],
) {
    assert_eq!(p["article"], l["article"]);
    assert_eq!(
        p["target_equal"],
        l["correct_target"] == r["correct_target"]
    );
    assert_eq!(p["same_actor"], l["actor"] == r["actor"]);
    assert_eq!(
        p["same_physical_fact_order"],
        l["physical_first_actor"] == r["physical_first_actor"]
    );
    for (k, param) in ["wq", "wk"].iter().enumerate() {
        let a = source(l, param);
        let b = source(r, param);
        let prod = dot(&a, &b);
        assert_eq!(text128(&p[format!("{param}_dot")]), prod);
        assert_eq!(text128(&p[format!("{param}_norm2")][0]), norm(&a));
        assert_eq!(text128(&p[format!("{param}_norm2")][1]), norm(&b));
        let angle = cos(&a, &b).expect("registered WQ/WK gradients must be nonzero");
        near(angle, p[format!("{param}_cosine")].as_f64().unwrap());
        if k == 0 {
            cosine_wq.push(angle);
        } else {
            cosine_wk.push(angle);
        }
        signs[k] += usize::from(prod > 0);
    }
}
fn check() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 2, "audit SAVED_AR008_NATIVE.jsonl");
    let all = fs::read_to_string(&args[1])
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .collect::<Vec<_>>();
    let by = |s: &str| all.iter().filter(|v| v["stage"] == s).collect::<Vec<_>>();
    let seal = by("seal");
    let grads = by("gradient");
    let pairs = by("pair");
    let families = by("family_summary");
    let aggregates = by("physical_aggregate");
    let summaries = by("summary");
    assert_eq!(
        (
            seal.len(),
            grads.len(),
            pairs.len(),
            families.len(),
            aggregates.len(),
            summaries.len()
        ),
        (1, 24, 48, 4, 2, 1)
    );
    assert_eq!(
        seal[0]["model_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seal[0]["tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(seal[0]["reserved_s21_test_opened"], false);
    assert_eq!(seal[0]["no_optimization_step"], true);
    assert_eq!(seal[0]["no_gold_source_address_credit"], true);
    assert_eq!(
        seal[0]["excluded_gradient_heldout_articles"],
        json!([1, 4, 5, 6])
    );
    assert_eq!(seal[0]["original_train_examples"], 24);
    let mut verified_coordinates = 0usize;
    let mut verified_vectors = 0usize;
    let mut train_loss = 0u64;
    for &a in &[0usize, 2, 3] {
        for sw in [false, true] {
            for rev in [false, true] {
                for actor in 0..2 {
                    let r = row(&grads, a, sw, rev, actor);
                    assert_eq!(r["supervised_positions"], 1);
                    assert_eq!(r["no_source_address_loss"], true);
                    assert_eq!(r["original_weights_unchanged"], true);
                    assert_eq!(uint(&r["physical_first_actor"]), usize::from(rev));
                    assert!(r["prefix_sha256"].as_str().unwrap().len() == 64);
                    let step0 = uint(&r["source_steps"][0]);
                    let step1 = uint(&r["source_steps"][1]);
                    assert_eq!(step0 < step1, !rev);
                    train_loss = train_loss
                        .checked_add(r["native_next_bpe_loss"].as_u64().unwrap())
                        .unwrap();
                    for param in ["wq", "wk"] {
                        let v = source(r, param);
                        assert_eq!(v.len(), 11264);
                        assert_eq!(text128(&r[format!("{param}_norm2")]), norm(&v));
                        assert_eq!(
                            uint(&r[format!("{param}_nonzero")]),
                            v.iter().filter(|&&x| x != 0).count()
                        );
                        let l1: u128 = v.iter().map(|&x| u128::from(x.unsigned_abs())).sum();
                        assert_eq!(r[format!("{param}_l1")], l1.to_string());
                        verified_coordinates += v.len();
                        verified_vectors += 1;
                    }
                }
            }
        }
    }
    let mut recaps = BTreeMap::<String, (f64, f64)>::new();
    let mut audited_pairs = 0usize;
    for family in ["R", "Q", "V", "T"] {
        let mut qw = Vec::new();
        let mut kw = Vec::new();
        let mut signed = [0usize, 0usize];
        for &a in &[0usize, 2, 3] {
            match family {
                "R" => {
                    for sw in [false, true] {
                        for actor in 0..2 {
                            let l = row(&grads, a, sw, false, actor);
                            let r = row(&grads, a, sw, true, actor);
                            assert_eq!(l["correct_target"], r["correct_target"]);
                            let p =
                                match_pair(&pairs, family, a, sw, false, actor, sw, true, actor);
                            check_pair(p, l, r, &mut qw, &mut kw, &mut signed);
                            audited_pairs += 1;
                        }
                    }
                }
                "Q" => {
                    for sw in [false, true] {
                        for rev in [false, true] {
                            let l = row(&grads, a, sw, rev, 0);
                            let r = row(&grads, a, sw, rev, 1);
                            assert_ne!(l["correct_target"], r["correct_target"]);
                            let p = match_pair(&pairs, family, a, sw, rev, 0, sw, rev, 1);
                            check_pair(p, l, r, &mut qw, &mut kw, &mut signed);
                            audited_pairs += 1;
                        }
                    }
                }
                "V" => {
                    for rev in [false, true] {
                        for actor in 0..2 {
                            let l = row(&grads, a, false, rev, actor);
                            let r = row(&grads, a, true, rev, actor);
                            assert_ne!(l["correct_target"], r["correct_target"]);
                            let p =
                                match_pair(&pairs, family, a, false, rev, actor, true, rev, actor);
                            check_pair(p, l, r, &mut qw, &mut kw, &mut signed);
                            audited_pairs += 1;
                        }
                    }
                }
                "T" => {
                    for rev in [false, true] {
                        for actor in 0..2 {
                            let l = row(&grads, a, false, rev, actor);
                            let r = row(&grads, a, true, rev, 1 - actor);
                            assert_eq!(l["correct_target"], r["correct_target"]);
                            let p = match_pair(
                                &pairs,
                                family,
                                a,
                                false,
                                rev,
                                actor,
                                true,
                                rev,
                                1 - actor,
                            );
                            check_pair(p, l, r, &mut qw, &mut kw, &mut signed);
                            audited_pairs += 1;
                        }
                    }
                }
                _ => unreachable!(),
            }
        }
        assert_eq!((qw.len(), kw.len()), (12, 12));
        let saved = families
            .iter()
            .filter(|v| v["family"] == family)
            .collect::<Vec<_>>();
        assert_eq!(saved.len(), 1);
        let s = saved[0];
        assert_eq!(uint(&s["n"]), 12);
        assert_eq!(uint(&s["wq_positive_dots"]), signed[0]);
        assert_eq!(uint(&s["wk_positive_dots"]), signed[1]);
        for (k, vals) in [("wq", &qw), ("wk", &kw)] {
            near(mean(vals), s[format!("{k}_cos_mean")].as_f64().unwrap());
            near(median(vals), s[format!("{k}_cos_median")].as_f64().unwrap());
            let mut sorted = vals.clone();
            sorted.sort_by(f64::total_cmp);
            for (v, y) in sorted
                .iter()
                .zip(s[format!("{k}_cos_values_sorted")].as_array().unwrap())
            {
                near(*v, y.as_f64().unwrap());
            }
        }
        recaps.insert(family.to_string(), (median(&qw), median(&kw)));
    }
    assert_eq!(audited_pairs, 48);
    for param in ["wq", "wk"] {
        let mut first = vec![0i64; 11264];
        let mut second = vec![0i64; 11264];
        let mut n = [0usize, 0usize];
        for row in &grads {
            let f = uint(&row["actor"]) == uint(&row["physical_first_actor"]);
            n[usize::from(!f)] += 1;
            let target = if f { &mut first } else { &mut second };
            let v = source(row, param);
            for (dst, x) in target.iter_mut().zip(v) {
                *dst = dst.checked_add(x).unwrap();
            }
        }
        assert_eq!(n, [12, 12]);
        let s = aggregates
            .iter()
            .filter(|v| v["parameter"] == param)
            .collect::<Vec<_>>();
        assert_eq!(s.len(), 1);
        let s = s[0];
        assert_eq!(source_agg(s, "first_source_aggregate"), first);
        assert_eq!(source_agg(s, "second_source_aggregate"), second);
        assert_eq!(text128(&s["first_norm2"]), norm(&first));
        assert_eq!(text128(&s["second_norm2"]), norm(&second));
        assert_eq!(text128(&s["first_second_dot"]), dot(&first, &second));
        near(
            cos(&first, &second).unwrap(),
            s["first_second_cosine"].as_f64().unwrap(),
        );
        let common = first
            .iter()
            .zip(&second)
            .map(|(&a, &b)| a + b)
            .collect::<Vec<_>>();
        let contrast = first
            .iter()
            .zip(&second)
            .map(|(&a, &b)| a - b)
            .collect::<Vec<_>>();
        assert_eq!(text128(&s["common_norm2"]), norm(&common));
        assert_eq!(text128(&s["contrast_norm2"]), norm(&contrast));
        near(
            (norm(&contrast) as f64 / norm(&common) as f64).sqrt(),
            s["contrast_to_common_norm"].as_f64().unwrap(),
        );
    }
    assert_eq!(uint(&summaries[0]["gradient_rows"]), 24);
    assert_eq!(uint(&summaries[0]["paired_contrasts"]), 48);
    assert_eq!(summaries[0]["total_native_next_bpe_loss"], train_loss);
    assert_eq!(
        summaries[0]["model_unchanged_sha256"],
        seal[0]["model_sha256"]
    );
    assert_eq!(
        summaries[0]["excluded_strict_gradient_heldout_untouched"],
        true
    );
    for (label1, label2) in [("R", "Q"), ("R", "V"), ("R", "T")] {
        let a = recaps[label1];
        let b = recaps[label2];
        println!(
            "{}",
            json!({"stage":"contrast_audit","families":format!("{label1}_minus_{label2}"),
       "median_wq_cos_delta":a.0-b.0,"median_wk_cos_delta":a.1-b.1,
       "selection_bias_warning":"pair families differ in target, actor, and history"})
        );
    }
    println!(
        "{}",
        json!({"stage":"independent_audit","schema":"ar008/saved-gradient-audit/1",
    "verdict":"PASS","native_gradient_rows":24,"gradient_vectors":verified_vectors,
    "signed_original_coordinates_recomputed":verified_coordinates,
    "original_pair_dot_and_norm_checks":audited_pairs*2,
    "matched_pair_families":4,"real_native_next_token_loss_sum":train_loss,
    "original_model_and_tokenizer_not_opened":true,
    "no_optimizer_step":true,"strict_heldout_gradient_untouched":true,
    "reserved_s21_test_sealed":true})
    );
}
fn source_agg(s: &Value, key: &str) -> Vec<i64> {
    values(&s[key])
}
fn main() {
    check();
}
