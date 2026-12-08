//! Independent AR-010 native geometric law verifier on the saved output, with no model or original runner.
//! Recomputes group and descriptor counts independently and checks original AR009 physical scores.
use serde_json::{json, Value};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::kv_score,
    butterfly_rotor::{quat_conj_q15, quat_mul_q15, Q15_ONE},
};
const G: [[i32; 4]; 8] = [
    [Q15_ONE, 0, 0, 0],
    [-Q15_ONE, 0, 0, 0],
    [0, Q15_ONE, 0, 0],
    [0, -Q15_ONE, 0, 0],
    [0, 0, Q15_ONE, 0],
    [0, 0, -Q15_ONE, 0],
    [0, 0, 0, Q15_ONE],
    [0, 0, 0, -Q15_ONE],
];
fn mult(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    quat_mul_q15(a, b)
}
fn apply(g: [i32; 4], v: &[i32]) -> Vec<i32> {
    v.chunks_exact(4)
        .flat_map(|x| mult(g, [x[0], x[1], x[2], x[3]]))
        .collect()
}
fn score(x: &[i32], y: &[i32]) -> i32 {
    kv_score(x.try_into().unwrap(), y.try_into().unwrap())
}
fn v32(v: &Value) -> Vec<i32> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_i64().unwrap() as i32)
        .collect()
}
fn matching<'a>(xs: &'a [&Value], a: usize, sw: bool, rev: bool, actor: usize) -> &'a Value {
    let m = xs
        .iter()
        .filter(|r| {
            r["article"] == a && r["swap"] == sw && r["reverse"] == rev && r["actor"] == actor
        })
        .collect::<Vec<_>>();
    assert_eq!(m.len(), 1);
    m[0]
}
fn audit() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3);
    let read = |s: &str| {
        fs::read_to_string(s)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .collect::<Vec<_>>()
    };
    let original = read(&args[1]);
    let receipts = read(&args[2]);
    let old = original
        .iter()
        .filter(|x| x["stage"] == "model_row")
        .collect::<Vec<_>>();
    let seal = receipts
        .iter()
        .filter(|x| x["stage"] == "seal")
        .collect::<Vec<_>>();
    let rows = receipts
        .iter()
        .filter(|x| x["stage"] == "row")
        .collect::<Vec<_>>();
    let report = receipts
        .iter()
        .filter(|x| x["stage"] == "summary")
        .collect::<Vec<_>>();
    assert_eq!(
        (old.len(), seal.len(), rows.len(), report.len()),
        (24, 1, 24, 1)
    );
    assert_eq!(
        seal[0]["original_ar009_evidence_sha256"],
        "ceb35efe267cb812b537f8a8a3d3f2ce579c68aa6d83445bdb3c5ea497cf1eb1"
    );
    assert_eq!(seal[0]["no_model_or_tokenizer_loaded"], true);
    assert_eq!(seal[0]["no_gold_address_frame_inference"], true);
    assert_eq!(seal[0]["reserved_s21_sealed"], true);
    assert_eq!(seal[0]["q8_descriptor_bytes_per_entry_per_head"], 1);
    assert_eq!(seal[0]["kv_top_k"], 8);
    assert_eq!(seal[0]["kv_max_heads"], 4);
    let mut total = 0usize;
    let mut gauges = 0usize;
    let mut incoherent = 0usize;
    let mut absolute_changed = 0usize;
    let mut naive = 0usize;
    let mut already_wrong = 0usize;
    let mut original_wrong = 0usize;
    let mut first = 0usize;
    let mut second = 0usize;
    for &a in &[0, 2, 3] {
        for sw in [false, true] {
            for rev in [false, true] {
                for actor in 0..2 {
                    let r = matching(&rows, a, sw, rev, actor);
                    let o = matching(&old, a, sw, rev, actor);
                    let q = v32(&o["native_q64"]);
                    let keys = [v32(&o["native_k64"][0]), v32(&o["native_k64"][1])];
                    let native = [score(&q, &keys[0]), score(&q, &keys[1])];
                    assert_eq!(r["actual_native_scores"], json!(native));
                    let physically_first = if o["writer_steps"][0].as_u64().unwrap()
                        < o["writer_steps"][1].as_u64().unwrap()
                    {
                        0
                    } else {
                        1
                    };
                    assert_eq!(r["first_source_index"], physically_first);
                    first += usize::from(native[physically_first] > native[1 - physically_first]);
                    second +=
                        usize::from(actor != physically_first && native[actor] > native[1 - actor]);
                    let mut changed = 0usize;
                    for (key_index, key) in keys.iter().enumerate() {
                        let base = native[key_index];
                        for fq in G {
                            for fk in G {
                                let aq = apply(fq, &q);
                                let ak = apply(fk, key);
                                let transport = mult(fq, quat_conj_q15(fk));
                                assert_eq!(score(&aq, &apply(transport, &ak)), base);
                                total += 1;
                                for h in G {
                                    let global_q = apply(h, &aq);
                                    let global_k = apply(h, &ak);
                                    let rotated_transport =
                                        mult(mult(h, fq), quat_conj_q15(mult(h, fk)));
                                    assert_eq!(
                                        score(&global_q, &apply(rotated_transport, &global_k)),
                                        base
                                    );
                                    gauges += 1;
                                }
                                let fk_idx = G.iter().position(|&g| g == fk).unwrap();
                                let wrong_descriptor = G[(fk_idx + 1) % 8];
                                let distorted = score(
                                    &aq,
                                    &apply(mult(fq, quat_conj_q15(wrong_descriptor)), &ak),
                                );
                                incoherent += usize::from(distorted != base);
                                changed += usize::from(distorted != base);
                                naive += usize::from(score(&aq, &ak) != base);
                                absolute_changed +=
                                    usize::from(score(&apply(quat_conj_q15(fq), &aq), &ak) != base);
                                already_wrong += usize::from(
                                    actor != physically_first
                                        && key_index == actor
                                        && base < native[1 - key_index],
                                );
                            }
                        }
                    }
                    assert_eq!(r["mislabeled_descriptor_counterexamples"], changed);
                    assert_eq!(
                        r["original_selected_first"],
                        native[physically_first] > native[1 - physically_first]
                    );
                    original_wrong += usize::from(changed > 0);
                }
            }
        }
    }
    assert_eq!((total, gauges), (3072, 24576));
    for (field, measured) in [
        ("original_rows", 24),
        ("native_source_pairs", 48),
        ("exact_distinct_frame_relative_transport_checks", total),
        ("exact_shared_global_gauge_checks", gauges),
        ("incoherent_descriptor_score_changes", incoherent),
        ("untransported_independent_frame_score_changes", naive),
        ("incorrect_absolute_frame_score_changes", absolute_changed),
        (
            "coherent_transport_preserves_wrong_source_instances",
            already_wrong,
        ),
        ("original_source_ranking_first", first),
        ("original_correct_second_source_queries", second),
    ] {
        assert_eq!(report[0][field], measured, "saved summary {field} differs");
    }
    assert_eq!(
        report[0]["all_rows_have_incoherent_descriptor_falsifier"],
        original_wrong == 24
    );
    println!(
        "{}",
        json!({"stage":"independent_audit","schema":"ar010/independent-saved/1",
  "verdict":"PASS","saved_original_rows":24,
  "real_native_kv_score_crosschecks":48,
  "Q8_distinct_frame_relative_checks":total,
  "global_common_gauge_checks":gauges,
  "wrong_descriptor_counterexamples":incoherent,
  "no_transport_score_changes":naive,
  "original_wrong_second_source_cases_preserved":already_wrong,
  "no_model_loaded":true,"no_training":true,"S21_sealed":true})
    );
}
fn main() {
    audit()
}
