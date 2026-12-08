//! Independent AR-009 saved-only verifier. Uses native quaternion and integer score primitives.
//! It deliberately does not load the checkpoint, tokenizer, or run learned WQ/WK.
use serde_json::{json, Value};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor::{
        quat_conj_q15, quat_mul_q15, unit_quat_from_tangent_q15, ACT_CLAMP, Q15_ONE,
    },
};
const I: [i32; 4] = [0, Q15_ONE, 0, 0];
const J: [i32; 4] = [0, 0, Q15_ONE, 0];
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
fn to_i(v: &Value) -> i32 {
    i32::try_from(v.as_i64().unwrap()).unwrap()
}
fn vec(v: &Value) -> Vec<i32> {
    v.as_array().unwrap().iter().map(to_i).collect()
}
fn n(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
fn score(q: &[i32], k: &[i32]) -> i32 {
    let a: &[i32; KV_KEY_DIM] = q.try_into().unwrap();
    let b: &[i32; KV_KEY_DIM] = k.try_into().unwrap();
    kv_score(a, b)
}
fn act(x: &[i32], g: [i32; 4]) -> Vec<i32> {
    assert!(x.len().is_multiple_of(4));
    let mut result = Vec::with_capacity(x.len());
    for v in x.chunks_exact(4) {
        result.extend_from_slice(&quat_mul_q15(g, [v[0], v[1], v[2], v[3]]));
    }
    result
}
fn dot(x: &[i32], y: &[i32]) -> i128 {
    assert_eq!(x.len(), y.len());
    x.iter()
        .zip(y)
        .map(|(&a, &b)| i128::from(a) * i128::from(b))
        .sum()
}
fn l2(x: &[i32], y: &[i32]) -> f64 {
    assert_eq!(x.len(), y.len());
    x.iter()
        .zip(y)
        .map(|(&a, &b)| {
            let d = f64::from(a) - f64::from(b);
            d * d
        })
        .sum::<f64>()
        .sqrt()
}
fn max_abs(v: &[i32]) -> i32 {
    v.iter().map(|&x| x.abs()).max().unwrap_or(0)
}
fn analytic_bound(q: &[i32], k: &[i32], g: [i32; 4]) -> i32 {
    let s = dot(&g, &g) as f64 / f64::from(Q15_ONE).powi(2);
    let mut error = 0.0;
    for (a, b) in q.chunks_exact(4).zip(k.chunks_exact(4)) {
        let an = a.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>().sqrt();
        let bn = b.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>().sqrt();
        error += (s - 1.0).abs() * an * bn + s.sqrt() * (an + bn) + 1.0;
    }
    (error / f64::from(1 << 18)).ceil() as i32 + 2
}
fn candidate<'a>(
    items: &'a [&Value],
    a: usize,
    swap: bool,
    reverse: bool,
    actor: usize,
) -> &'a Value {
    let matched = items
        .iter()
        .copied()
        .filter(|x| {
            x["article"] == a && x["swap"] == swap && x["reverse"] == reverse && x["actor"] == actor
        })
        .collect::<Vec<_>>();
    assert_eq!(matched.len(), 1, "original model-row key unique");
    matched[0]
}
fn gauge<'a>(
    items: &'a [&Value],
    a: usize,
    swap: bool,
    reverse: bool,
    actor: usize,
    source: usize,
) -> &'a Value {
    let matched = items
        .iter()
        .copied()
        .filter(|x| {
            x["article"] == a
                && x["swap"] == swap
                && x["reverse"] == reverse
                && x["actor"] == actor
                && x["source_side"] == source
        })
        .collect::<Vec<_>>();
    assert_eq!(matched.len(), 1, "original gauge-row key unique");
    matched[0]
}
fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 1e-9 * a.abs().max(1.0),
        "metric mismatch {a} {b}"
    );
}
fn run() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "audit AR009.jsonl AR005.jsonl");
    let parse = |p: &str| {
        fs::read_to_string(p)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .collect::<Vec<_>>()
    };
    let all = parse(&args[1]);
    let old = parse(&args[2]);
    let part = |stage: &str| {
        all.iter()
            .filter(|v| v["stage"] == stage)
            .collect::<Vec<_>>()
    };
    let seals = part("seal");
    let models = part("model_row");
    let gauges = part("gauge_score");
    let summaries = part("summary");
    let prior = old
        .iter()
        .filter(|v| v["stage"] == "readout" && v["arm"] == "frozen" && v["panel"] == "train24")
        .collect::<Vec<_>>();
    assert_eq!(
        (
            seals.len(),
            models.len(),
            gauges.len(),
            summaries.len(),
            prior.len()
        ),
        (1, 24, 48, 1, 24)
    );
    assert_eq!(
        seals[0]["model_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seals[0]["tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(seals[0]["sealed_s21_test_opened"], false);
    assert_eq!(seals[0]["runtime_operator_modified"], false);
    assert_eq!(seals[0]["checkpoint_written"], false);
    let tangent = unit_quat_from_tangent_q15(5000, -11000, 9000);
    let rel = quat_mul_q15(I, quat_conj_q15(J));
    let mut scores = 0;
    let mut q8tests = 0;
    let mut naives = 0;
    let mut restored = 0;
    let mut tangent_samples = 0;
    let mut tangent_exact = 0;
    let mut maxerror = 0;
    let mut maxbound = 0;
    let mut wq_bad = 0;
    let mut wk_bad = 0;
    let mut wq_l2 = Vec::new();
    let mut wk_l2 = Vec::new();
    let mut wq_max = 0;
    let mut wk_max = 0;
    let mut old_matches = 0;
    let mut naive_rank_flips = 0;
    for &a in &[0usize, 2, 3] {
        for sw in [false, true] {
            for rev in [false, true] {
                for actor in 0..2 {
                    let m = candidate(&models, a, sw, rev, actor);
                    assert_eq!(m["original_model_unchanged"], true);
                    assert_eq!(m["input_sha256"].as_str().unwrap().len(), 64);
                    let q = vec(&m["native_q64"]);
                    assert_eq!(q.len(), KV_KEY_DIM);
                    let keys = [vec(&m["native_k64"][0]), vec(&m["native_k64"][1])];
                    let nq = vec(&m["native_reader_n"]);
                    let nw = [vec(&m["native_writer_n0"]), vec(&m["native_writer_n1"])];
                    assert_eq!(nw[0].len(), nq.len());
                    assert_eq!(nw[1].len(), nq.len());
                    assert_eq!(nw[0].len() % 4, 0);
                    let qw = vec(&m["wq_i_before_projection"]);
                    assert_eq!(qw.len(), KV_KEY_DIM);
                    let qc = act(&q, I);
                    let qdiff = l2(&qw, &qc);
                    close(qdiff, m["wq_commutator_l2"].as_f64().unwrap());
                    wq_l2.push(qdiff);
                    wq_bad += usize::from(qw != qc);
                    wq_max = wq_max.max(
                        qw.iter()
                            .zip(&qc)
                            .map(|(&x, &y)| (x - y).abs())
                            .max()
                            .unwrap(),
                    );
                    let own = prior
                        .iter()
                        .filter(|r| {
                            r["article"] == a
                                && r["swap"] == sw
                                && r["reverse"] == rev
                                && r["side"] == actor
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(own.len(), 1);
                    let own = own[0];
                    assert_eq!(m["native_q64"], own["query64"]);
                    assert_eq!(m["native_k64"][0], own["physical_key0"]);
                    assert_eq!(m["native_k64"][1], own["physical_key1"]);
                    assert_eq!(m["native_source_scores"], own["source_native_scores"]);
                    assert_eq!(m["expected"], own["expected"]);
                    assert_eq!(m["predicted"], own["greedy"]);
                    assert_eq!(m["writer_steps"], own["actual_writer_steps"]);
                    old_matches += 1;
                    let mut naive_scores = [0i32; 2];
                    for j in 0..2 {
                        let k = &keys[j];
                        assert_eq!(k.len(), KV_KEY_DIM);
                        assert_eq!(score(&q, k), to_i(&m["native_source_scores"][j]));
                        scores += 1;
                        let original = score(&q, k);
                        let kg = act(k, I);
                        let kw = vec(&m["wk_i_before_projection"][j]);
                        assert_eq!(kw.len(), KV_KEY_DIM);
                        let discrepancy = l2(&kw, &kg);
                        wk_l2.push(discrepancy);
                        wk_bad += usize::from(kw != kg);
                        wk_max = wk_max.max(
                            kw.iter()
                                .zip(&kg)
                                .map(|(&x, &y)| (x - y).abs())
                                .max()
                                .unwrap(),
                        );
                        for g in Q8 {
                            let qa = act(&q, g);
                            let ka = act(k, g);
                            assert!(max_abs(&qa) < ACT_CLAMP && max_abs(&ka) < ACT_CLAMP);
                            assert_eq!(
                                score(&qa, &ka),
                                original,
                                "Q8 common frame score invariance"
                            );
                            q8tests += 1;
                        }
                        let qa = act(&q, I);
                        let kb = act(k, J);
                        let naive = score(&qa, &kb);
                        naive_scores[j] = naive;
                        naives += usize::from(naive != original);
                        let recovered = score(&qa, &act(&kb, rel));
                        assert_eq!(recovered, original);
                        restored += 1;
                        let tq = act(&q, tangent);
                        let tk = act(k, tangent);
                        assert!(max_abs(&tq) < ACT_CLAMP && max_abs(&tk) < ACT_CLAMP);
                        let current = score(&tq, &tk);
                        let bound = analytic_bound(&q, k, tangent);
                        assert!((current - original).abs() <= bound);
                        let receipt = gauge(&gauges, a, sw, rev, actor, j);
                        assert_eq!(receipt["baseline"], original);
                        assert_eq!(receipt["naive_distinct_frame"], naive);
                        assert_eq!(receipt["relative_transport_restored"], recovered);
                        assert_eq!(receipt["tangent_common_score"], current);
                        assert_eq!(receipt["tangent_error"], (current - original).abs());
                        assert_eq!(receipt["tangent_analytic_bound"], bound);
                        assert_eq!(receipt["no_clip"], true);
                        assert_eq!(receipt["eight_exact_Q8_gauges"], true);
                        tangent_samples += 1;
                        tangent_exact += usize::from(current == original);
                        maxerror = maxerror.max((current - original).abs());
                        maxbound = maxbound.max(bound);
                    }
                    let os = [
                        to_i(&m["native_source_scores"][0]),
                        to_i(&m["native_source_scores"][1]),
                    ];
                    naive_rank_flips +=
                        usize::from((os[0] > os[1]) != (naive_scores[0] > naive_scores[1]));
                }
            }
        }
    }
    assert_eq!(
        (scores, q8tests, restored, old_matches, tangent_samples),
        (48, 384, 48, 24, 48)
    );
    assert!(naives > 0 && wq_bad > 0 && wk_bad > 0);
    let s = summaries[0];
    for (field, num) in [
        ("n_original_prompts", 24),
        ("n_original_native_source_scores", scores),
        ("exact_q8_common_gauge_tests", q8tests),
        ("exact_relative_transport_restorations", restored),
        ("naive_different_frame_score_changes", naives),
        ("tangent_common_frame_samples", tangent_samples),
        ("tangent_exact_score_matches", tangent_exact),
        ("wq_native_commutator_nonzero", wq_bad),
        ("wk_native_commutator_nonzero", wk_bad),
    ] {
        assert_eq!(n(&s[field]), num, "summary {field} mismatch");
    }
    for (name, value) in [
        ("tangent_max_score_error", maxerror),
        ("tangent_max_conservative_bound", maxbound),
        ("wq_max_coord_abs_difference", wq_max),
        ("wk_max_coord_abs_difference", wk_max),
    ] {
        assert_eq!(to_i(&s[name]), value, "summary {name} mismatch");
    }
    fn med(a: &[f64]) -> f64 {
        let mut b = a.to_vec();
        b.sort_by(f64::total_cmp);
        (b[b.len() / 2 - 1] + b[b.len() / 2]) / 2.0
    }
    close(med(&wq_l2), s["wq_median_l2"].as_f64().unwrap());
    close(med(&wk_l2), s["wk_median_l2"].as_f64().unwrap());
    println!(
        "{}",
        json!({"stage":"independent_audit",
   "schema":"ar009/saved-only-audit/1","verdict":"PASS",
   "original_AR005_baseline_row_matches":old_matches,
   "original_native_integer_scores_checked":scores,
   "exact_Q8_shared_gauge_score_checks":q8tests,
   "distinct_frame_no_transport_score_changes":naives,
   "distinct_frame_native_rank_flips":naive_rank_flips,
   "relative_Q8_transport_exact_score_restorations":restored,
   "tangent_common_frame_samples_with_analytic_bounds":tangent_samples,
   "tangent_error_max":maxerror,
   "tangent_bound_max":maxbound,
   "WQ_projection_commutator_nonzero":wq_bad,
   "WK_projection_commutator_nonzero":wk_bad,
   "no_trained_model_loaded_in_auditor":true,
   "model_not_promoted":true,"sealed_s21_test_not_opened":true})
    );
}
fn main() {
    run()
}
