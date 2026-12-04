//! AR-010 formal inferred Q8 descriptor law gate on original frozen AR009 TRAIN receipts.
//! Research design harness, not a frame model. No tokenizer, original checkpoint or training.
#![forbid(unsafe_code)]
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM, KV_MAX_HEADS, KV_TOP_K},
    butterfly_rotor::{quat_conj_q15, quat_mul_q15, ACT_CLAMP, Q15_ONE},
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
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn v32(v: &Value) -> Vec<i32> {
    v.as_array()
        .expect("saved frozen array")
        .iter()
        .map(|x| i32::try_from(x.as_i64().unwrap()).unwrap())
        .collect()
}
fn left(g: [i32; 4], x: &[i32]) -> Vec<i32> {
    assert_eq!(x.len() % 4, 0);
    let mut out = Vec::with_capacity(x.len());
    for a in x.chunks_exact(4) {
        out.extend_from_slice(&quat_mul_q15(g, [a[0], a[1], a[2], a[3]]));
    }
    out
}
fn sc(a: &[i32], b: &[i32]) -> i32 {
    let q: &[i32; KV_KEY_DIM] = a.try_into().unwrap();
    let k: &[i32; KV_KEY_DIM] = b.try_into().unwrap();
    kv_score(q, k)
}
fn inverse(a: [i32; 4]) -> [i32; 4] {
    quat_conj_q15(a)
}
fn mul(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    quat_mul_q15(a, b)
}
fn frame(i: usize) -> [i32; 4] {
    assert!(i < 8);
    Q8[i]
}
fn frame_index(a: [i32; 4]) -> usize {
    Q8.iter()
        .position(|&x| x == a)
        .expect("Q8 composition closed")
}
fn rel_score(query: &[i32], key: &[i32], fq: usize, fk: usize) -> i32 {
    let relative = mul(frame(fq), inverse(frame(fk)));
    sc(query, &left(relative, key))
}
fn coherent(q0: &[i32], k0: &[i32], fq: usize, fk: usize) -> i32 {
    let q = left(frame(fq), q0);
    let k = left(frame(fk), k0);
    rel_score(&q, &k, fq, fk)
}
fn dishonest_same_frame(q0: &[i32], k0: &[i32], fq: usize, fk: usize, wrong_fk: usize) -> i32 {
    let q = left(frame(fq), q0);
    let k = left(frame(fk), k0);
    rel_score(&q, &k, fq, wrong_fk)
}
#[derive(Default)]
struct Counts {
    cases: usize,
    sources: usize,
    full_matrix: usize,
    common_gauge: usize,
    incoherent: usize,
    naive: usize,
    abs_label_mismatch: usize,
    coherent_original_wrong: usize,
    first_bias: usize,
    second_correct: usize,
    match_checks: usize,
}
fn run() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 2, "AR010 ARCHIVED_AR009_NATIVE_JSONL");
    let bytes = fs::read(&args[1]).unwrap();
    let all = String::from_utf8(bytes.clone())
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(all.len(), 74);
    let seal = all
        .iter()
        .filter(|v| v["stage"] == "seal")
        .collect::<Vec<_>>();
    assert_eq!(seal.len(), 1);
    assert_eq!(
        seal[0]["model_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seal[0]["tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(seal[0]["sealed_s21_test_opened"], false);
    let rows = all
        .iter()
        .filter(|v| v["stage"] == "model_row")
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 24);
    let gauge = all
        .iter()
        .filter(|v| v["stage"] == "gauge_score")
        .collect::<Vec<_>>();
    assert_eq!(gauge.len(), 48);
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar010/frame-descriptor-design/1",
  "original_ar009_evidence_sha256":sha(&bytes),
  "original_checkpoint_sha256":seal[0]["model_sha256"],
  "original_tokenizer_sha256":seal[0]["tokenizer_sha256"],
  "saved_train_rows":rows.len(),"no_model_or_tokenizer_loaded":true,
  "no_gold_address_frame_inference":true,"no_training":true,
  "strict_gradient_heldout_not_opened":true,"reserved_s21_sealed":true,
  "q8_descriptor_bytes_per_entry_per_head":1,
  "q8_entropy_bits_per_entry_per_head":3,
  "kv_top_k":KV_TOP_K,"kv_max_heads":KV_MAX_HEADS})
    );
    let mut count = Counts::default();
    let mut flipped_group_cases = 0usize;
    for row in rows {
        let a = row["article"].as_u64().unwrap() as usize;
        assert!(
            [0, 2, 3].contains(&a),
            "only original exposed TRAIN actor articles"
        );
        let sw = row["swap"].as_bool().unwrap();
        let rev = row["reverse"].as_bool().unwrap();
        let actor = row["actor"].as_u64().unwrap() as usize;
        assert!(actor < 2);
        let q = v32(&row["native_q64"]);
        let keys = [v32(&row["native_k64"][0]), v32(&row["native_k64"][1])];
        let reference = [sc(&q, &keys[0]), sc(&q, &keys[1])];
        for j in 0..2 {
            assert_eq!(
                reference[j],
                row["native_source_scores"][j].as_i64().unwrap() as i32
            );
        }
        let first = if row["writer_steps"][0].as_u64().unwrap()
            < row["writer_steps"][1].as_u64().unwrap()
        {
            0
        } else {
            1
        };
        count.first_bias += usize::from(reference[first] > reference[1 - first]);
        count.second_correct +=
            usize::from(actor != first && reference[actor] > reference[1 - actor]);
        let mut family_corruption = 0usize;
        for j in 0..2 {
            let k = &keys[j];
            let baseline = reference[j];
            for fq in 0..8 {
                for fk in 0..8 {
                    let qf = left(frame(fq), &q);
                    let kf = left(frame(fk), k);
                    assert!(qf.iter().chain(&kf).all(|x| x.abs() < ACT_CLAMP));
                    let repaired = rel_score(&qf, &kf, fq, fk);
                    assert_eq!(
                        repaired, baseline,
                        "all Q8 writer reader frames must transport exactly"
                    );
                    // Transformation of *both observed coordinate representations* and
                    // their descriptors by a common left gauge is a true symmetry.
                    for global in 0..8 {
                        let h = frame(global);
                        let q_h = left(h, &qf);
                        let k_h = left(h, &kf);
                        let fq_h = frame_index(mul(h, frame(fq)));
                        let fk_h = frame_index(mul(h, frame(fk)));
                        assert_eq!(rel_score(&q_h, &k_h, fq_h, fk_h), baseline);
                        count.common_gauge += 1;
                    }
                    count.full_matrix += 1;
                    let mismatched = rel_score(&qf, &kf, fq, (fk + 1) % 8);
                    let naive = sc(&qf, &kf);
                    let absolute_labels = sc(&left(inverse(frame(fq)), &qf), &kf);
                    count.incoherent += usize::from(mismatched != baseline);
                    count.naive += usize::from(naive != baseline);
                    count.abs_label_mismatch += usize::from(absolute_labels != baseline);
                    family_corruption += usize::from(mismatched != baseline);
                    // Saved original scores don't become more actor-correct under correct frame transport.
                    count.coherent_original_wrong += usize::from(
                        baseline == repaired
                            && actor != first
                            && baseline < reference[1 - j]
                            && j == actor,
                    );
                }
            }
            let original_gauge = gauge
                .iter()
                .filter(|x| {
                    x["article"] == a
                        && x["swap"] == sw
                        && x["reverse"] == rev
                        && x["actor"] == actor
                        && x["source_side"] == j
                })
                .collect::<Vec<_>>();
            assert_eq!(original_gauge.len(), 1);
            assert_eq!(original_gauge[0]["baseline"], baseline);
            count.match_checks += 1;
        }
        flipped_group_cases += usize::from(family_corruption > 0);
        println!(
            "{}",
            json!({"stage":"row","article":a,"swap":sw,"reverse":rev,"actor":actor,
    "actual_native_scores":reference,"original_selected_first":reference[first]>reference[1-first],
    "original_correct_second_fact":actor!=first&&reference[actor]>reference[1-actor],
    "Q8_exact_pair_checks_per_original_source":64,
    "observed_frame_global_gauge_checks_per_source":512,
    "mislabeled_descriptor_counterexamples":family_corruption,
    "first_source_index":first})
        );
        count.cases += 1;
        count.sources += 2;
    }
    assert_eq!(count.cases, 24);
    assert_eq!(count.sources, 48);
    assert_eq!(count.full_matrix, 24 * 2 * 8 * 8);
    assert_eq!(count.common_gauge, 24 * 2 * 8 * 8 * 8);
    assert!(count.incoherent > 0 && count.naive > 0 && count.abs_label_mismatch > 0);
    assert!(count.coherent_original_wrong > 0);
    println!(
        "{}",
        json!({"stage":"summary",
  "original_rows":count.cases,"native_source_pairs":count.sources,
  "exact_distinct_frame_relative_transport_checks":count.full_matrix,
  "exact_shared_global_gauge_checks":count.common_gauge,
  "incoherent_descriptor_score_changes":count.incoherent,
  "untransported_independent_frame_score_changes":count.naive,
  "incorrect_absolute_frame_score_changes":count.abs_label_mismatch,
  "original_source_ranking_first":count.first_bias,
  "original_correct_second_source_queries":count.second_correct,
  "coherent_transport_preserves_wrong_source_instances":count.coherent_original_wrong,
  "all_rows_have_incoherent_descriptor_falsifier":flipped_group_cases==count.cases,
  "original_ar009_gauge_rows_crosschecked":count.match_checks,
  "no_training_or_checkpoint":true,
  "model_or_tokenizer_not_loaded":true,
  "strict_heldout_and_s21_unopened":true})
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn group_common_gauge_and_wrong_descriptor() {
        let q = vec![300, 400, -500, 200].repeat(16);
        let k = vec![-450, 700, 600, 250].repeat(16);
        for fq in 0..8 {
            for fk in 0..8 {
                let original = sc(&q, &k);
                assert_eq!(coherent(&q, &k, fq, fk), original);
                for h in 0..8 {
                    let q_h = left(frame(h), &left(frame(fq), &q));
                    let k_h = left(frame(h), &left(frame(fk), &k));
                    let fq_h = frame_index(mul(frame(h), frame(fq)));
                    let fk_h = frame_index(mul(frame(h), frame(fk)));
                    assert_eq!(rel_score(&q_h, &k_h, fq_h, fk_h), original);
                }
            }
        }
        assert_ne!(dishonest_same_frame(&q, &k, 2, 4, 3), sc(&q, &k));
    }
    #[test]
    fn absolute_frame_unidentifiable_from_pairing() {
        let q = vec![123, 456, -999, 72].repeat(16);
        let k = vec![-88, 62, 37, 451].repeat(16);
        let a = coherent(&q, &k, 0, 0);
        for qf in 0..8 {
            for kf in 0..8 {
                assert_eq!(coherent(&q, &k, qf, kf), a);
            }
        }
        // Global frame choice is unobservable through scalar pairing; describing
        // every correct frame as the identity cannot recover a rotated key.
        assert_ne!(dishonest_same_frame(&q, &k, 2, 4, 0), a);
    }
}

fn main() {
    run();
}
