//! Independent AR-006 audit from original native receipts, not a model replay.
use serde_json::{json, Value};
use std::{env, fs};
use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};

fn n(v: &Value) -> i32 {
    i32::try_from(v.as_i64().unwrap()).unwrap()
}
fn u(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
fn v32(v: &Value) -> Vec<i32> {
    v.as_array().unwrap().iter().map(n).collect()
}
fn dot(a: &[i32], b: &[i32]) -> i128 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum()
}
fn norm(v: &[i32]) -> i128 {
    dot(v, v)
}
fn l2(a: &[i32], b: &[i32]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(&x, &y)| {
            let d = f64::from(x) - f64::from(y);
            d * d
        })
        .sum::<f64>()
        .sqrt()
}
fn cosine(a: &[i32], b: &[i32]) -> Option<f64> {
    let x = norm(a) as f64;
    let y = norm(b) as f64;
    if x > 0.0 && y > 0.0 {
        Some(dot(a, b) as f64 / (x * y).sqrt())
    } else {
        None
    }
}
fn find<'a>(
    xs: &'a [&Value],
    a: usize,
    sw: bool,
    rev: bool,
    side: usize,
    source: Option<usize>,
    mode: Option<&str>,
) -> &'a Value {
    let m = xs
        .iter()
        .filter(|r| {
            r["article"] == a
                && r["swap"] == sw
                && r["reverse"] == rev
                && r["side"] == side
                && source.map_or(true, |v| r["source_side"] == v)
                && mode.map_or(true, |v| r["mode"] == v)
        })
        .collect::<Vec<_>>();
    assert_eq!(m.len(), 1, "unique row");
    m[0]
}
fn check() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(
        args.len(),
        3,
        "audit AR006_ORIGINAL.jsonl AR005_ORIGINAL.jsonl"
    );
    let parse = |f: &str| {
        fs::read_to_string(f)
            .unwrap()
            .lines()
            .map(|s| serde_json::from_str::<Value>(s).unwrap())
            .collect::<Vec<_>>()
    };
    let all = parse(&args[1]);
    let prior = parse(&args[2]);
    let by = |s: &str| all.iter().filter(|r| r["stage"] == s).collect::<Vec<_>>();
    let prior_by = |s: &str| prior.iter().filter(|r| r["stage"] == s).collect::<Vec<_>>();
    let seal = by("seal");
    let baselines = by("baseline");
    let arms = by("intervention");
    let summary = by("summary");
    let prev = prior_by("readout");
    assert_eq!(
        (seal.len(), baselines.len(), arms.len(), summary.len()),
        (1, 24, 144, 6)
    );
    assert_eq!(
        seal[0]["model_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seal[0]["tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(seal[0]["s21_test_opened"], false);
    assert_eq!(seal[0]["no_training"], true);
    let mut int_scores = 0usize;
    let mut sham = 0usize;
    let mut baseline_match = 0usize;
    let mut same_pair_source_keys = 0usize;
    let mut measurements = 0usize;
    for a in [1, 4, 5] {
        for sw in [false, true] {
            for rev in [false, true] {
                let x = find(&baselines, a, sw, rev, 0, None, None);
                let y = find(&baselines, a, sw, rev, 1, None, None);
                assert_eq!(x["source_keys"], y["source_keys"]);
                assert_eq!(x["source_steps"], y["source_steps"]);
                let prior_baselines = prev
                    .iter()
                    .copied()
                    .filter(|r| {
                        r["arm"] == "frozen"
                            && r["panel"] == "strict_heldout24"
                            && r["article"] == a
                            && r["swap"] == sw
                            && r["reverse"] == rev
                    })
                    .collect::<Vec<_>>();
                assert_eq!(prior_baselines.len(), 2);
                for b in [x, y] {
                    assert_eq!(b["reference_fast_parity_every_token"], true);
                    let counterpart = prior_baselines
                        .iter()
                        .find(|r| r["side"] == b["side"])
                        .unwrap();
                    assert_eq!(b["target"], counterpart["expected"]);
                    assert_eq!(b["greedy"], counterpart["greedy"]);
                    assert_eq!(b["q"], counterpart["query64"]);
                    assert_eq!(b["source_keys"][0], counterpart["physical_key0"]);
                    assert_eq!(b["source_keys"][1], counterpart["physical_key1"]);
                    assert_eq!(b["scores"], counterpart["source_native_scores"]);
                    baseline_match += 1;
                    for source_side in 0..2 {
                        for mode in ["sham", "zero_carry", "reordered_same_step_carry"] {
                            let r = find(
                                &arms,
                                a,
                                sw,
                                rev,
                                u(&b["side"]),
                                Some(source_side),
                                Some(mode),
                            );
                            let query = v32(&r["query64"]);
                            let scores = [n(&r["scores"][0]), n(&r["scores"][1])];
                            for j in 0..2 {
                                let k = v32(&r["source_keys"][j]);
                                let q64: &[i32; KV_KEY_DIM] = query.as_slice().try_into().unwrap();
                                let k64: &[i32; KV_KEY_DIM] = k.as_slice().try_into().unwrap();
                                assert_eq!(kv_score(q64, k64), scores[j]);
                                int_scores += 1;
                            }
                            assert_eq!(r["source_steps"], b["source_steps"]);
                            assert_eq!(r["source_token_ids"], b["source_ids"]);
                            assert_eq!(r["target"], b["target"]);
                            assert_eq!(r["writer_value_step"], r["source_steps"][source_side]);
                            assert_eq!(u(&r["writer_index"]) + 1, u(&r["writer_value_step"]));
                            assert_eq!(r["source_address_training"], false);
                            assert_eq!(r["native_integer_score"], true);
                            let initial = v32(&b["source_keys"][source_side]);
                            let after = v32(&r["source_keys"][source_side]);
                            assert_eq!(r["target_source_key_changed"], initial != after);
                            assert!(
                                (r["source_key_distance_l2"].as_f64().unwrap()
                                    - l2(&after, &initial))
                                .abs()
                                    < 1e-6
                            );
                            if let Some(cos) = cosine(&after, &initial) {
                                assert!(
                                    (r["source_key_cosine"].as_f64().unwrap() - cos).abs() < 1e-9
                                );
                            } else {
                                assert!(r["source_key_cosine"].is_null());
                            }
                            if mode == "sham" {
                                assert_eq!(r["writer_carry_changed"], false);
                                assert_eq!(r["target_source_key_changed"], false);
                                assert_eq!(r["source_keys"], b["source_keys"]);
                                assert_eq!(r["query64"], b["q"]);
                                assert_eq!(r["scores"], b["scores"]);
                                assert_eq!(r["greedy"], b["greedy"]);
                                sham += 1;
                            }
                        }
                    }
                }
                for source_side in 0..2 {
                    for mode in ["sham", "zero_carry", "reordered_same_step_carry"] {
                        let r0 = find(&arms, a, sw, rev, 0, Some(source_side), Some(mode));
                        let r1 = find(&arms, a, sw, rev, 1, Some(source_side), Some(mode));
                        assert_eq!(
                            r0["source_keys"], r1["source_keys"],
                            "same source passage must have identical writer keys"
                        );
                        same_pair_source_keys += 1;
                    }
                }
            }
        }
    }
    for s in summary {
        let side = u(&s["source_side"]);
        let mode = s["mode"].as_str().unwrap();
        let rows = arms
            .iter()
            .copied()
            .filter(|r| r["source_side"] == side && r["mode"] == mode)
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), 24);
        let mut changed_keys = 0;
        let mut changed_q = 0;
        let mut first = 0;
        let mut right = 0;
        let mut first_greedy = 0;
        let mut second_greedy = 0;
        let mut second_pos = 0;
        let mut reciprocal = 0;
        for r in &rows {
            let b = find(
                &arms,
                u(&r["article"]),
                r["swap"].as_bool().unwrap(),
                r["reverse"].as_bool().unwrap(),
                u(&r["side"]),
                Some(side),
                Some("sham"),
            );
            changed_keys += usize::from(r["source_keys"][side] != b["source_keys"][side]);
            changed_q += usize::from(r["query64"] != b["query64"]);
            let f = u(&r["physical_first_side"]);
            let actor = u(&r["side"]);
            first += usize::from(n(&r["scores"][f]) > n(&r["scores"][1 - f]));
            right += usize::from(n(&r["scores"][actor]) > n(&r["scores"][1 - actor]));
            if actor == f {
                first_greedy += usize::from(r["greedy"] == r["target"]);
            } else {
                second_greedy += usize::from(r["greedy"] == r["target"]);
                second_pos += usize::from(r["positive"][actor] == true);
            }
        }
        for a in [1, 4, 5] {
            for sw in [false, true] {
                for rev in [false, true] {
                    let x = find(&rows, a, sw, rev, 0, Some(side), Some(mode));
                    let y = find(&rows, a, sw, rev, 1, Some(side), Some(mode));
                    reciprocal += usize::from(
                        n(&x["scores"][0]) > n(&x["scores"][1])
                            && n(&y["scores"][1]) > n(&y["scores"][0]),
                    );
                }
            }
        }
        for (key, v) in [
            ("source_key_changed", changed_keys),
            ("query_changed", changed_q),
            ("first_physical_source_wins", first),
            ("correct_source_wins", right),
            ("correct_first_greedy", first_greedy),
            ("correct_second_greedy", second_greedy),
            ("second_source_positive", second_pos),
            ("reciprocal_pairs", reciprocal),
        ] {
            assert_eq!(
                u(&s[key]),
                v,
                "summary check {key} mode {mode} source_side {side}"
            );
            measurements += 1;
        }
    }
    assert_eq!(int_scores, 288);
    assert_eq!(sham, 48);
    assert_eq!(baseline_match, 24);
    for side in 0..2 {
        for mode in ["zero_carry", "reordered_same_step_carry"] {
            let mut angles = Vec::new();
            let mut lengths = Vec::new();
            let mut score_deltas = Vec::new();
            for a in [1, 4, 5] {
                for sw in [false, true] {
                    for rev in [false, true] {
                        for query_side in 0..2 {
                            let b = find(&baselines, a, sw, rev, query_side, None, None);
                            let r = find(&arms, a, sw, rev, query_side, Some(side), Some(mode));
                            let before = v32(&b["source_keys"][side]);
                            let after = v32(&r["source_keys"][side]);
                            angles
                                .push(cosine(&before, &after).expect("nonzero native source keys"));
                            lengths.push(l2(&before, &after));
                            score_deltas
                                .push(i64::from(n(&r["scores"][side]) - n(&b["scores"][side])));
                        }
                    }
                }
            }
            angles.sort_by(f64::total_cmp);
            lengths.sort_by(f64::total_cmp);
            score_deltas.sort();
            println!(
                "{}",
                json!({"stage":"effect_audit",
                "source_side":side,"mode":mode,"n":angles.len(),
                "median_original_key_cosine":(angles[11]+angles[12])/2.0,
                "median_key_l2":(lengths[11]+lengths[12])/2.0,
                "median_target_source_score_delta":(score_deltas[11]+score_deltas[12]) as f64/2.0,
                "positive_target_score_deltas":score_deltas.iter().filter(|&&v|v>0).count(),
                "negative_target_score_deltas":score_deltas.iter().filter(|&&v|v<0).count()})
            );
        }
    }
    println!(
        "{}",
        json!({"stage":"audit","schema":"ar006/native-archive-audit/1",
      "verdict":"PASS","native_exact_integer_scores":int_scores,
      "sham_reference_equalities":sham,"ar005_frozen_baseline_matches":baseline_match,
      "same_passage_key_pair_checks":same_pair_source_keys,"summary_cells_verified":measurements,
      "source_address_training":false,"s21_test_opened":false})
    );
}
fn main() {
    check();
}
