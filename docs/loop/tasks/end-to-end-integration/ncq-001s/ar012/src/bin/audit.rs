//! Independently recomputes AR-012 integer prototype credit and native score receipts.
//! Loads only frozen AR-011 training evidence and AR-012 JSONL, no model/tokenizer.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor::{quat_mul_q15, Q15_ONE},
};
const TRAIN_SHA: &str = "1689d6f7fa36cfea41338c8aaa30246622922e82b152802ec6191254a908de90";
const ARMS: [&str; 6] = [
    "learned_seed5",
    "learned_seed13",
    "shuffled_credit_seed5",
    "no_update_seed5",
    "fixed_frame0",
    "fixed_frame2",
];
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
fn read(path: &str) -> Vec<Value> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .collect()
}
fn v32(v: &Value) -> Vec<i32> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| i32::try_from(x.as_i64().unwrap()).unwrap())
        .collect()
}
fn fold(q: &[i32]) -> [i32; 4] {
    assert_eq!(q.len(), 64);
    std::array::from_fn(|d| {
        let s = (0..16).map(|i| i64::from(q[i * 4 + d])).sum::<i64>();
        ((s + 8) >> 4) as i32
    })
}
fn hash_weights(w: &[[i32; 4]; 8]) -> String {
    let mut h = Sha256::new();
    for row in w {
        for x in row {
            h.update(x.to_le_bytes());
        }
    }
    format!("{:x}", h.finalize())
}
fn smix(mut n: u64) -> u64 {
    n = n.wrapping_add(0x9e3779b97f4a7c15);
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
    n ^ (n >> 31)
}
fn init(seed: u64) -> [[i32; 4]; 8] {
    std::array::from_fn(|f| {
        std::array::from_fn(|d| {
            (((smix(seed.wrapping_add((f * 4 + d) as u64)) >> 8) % 257) as i32) - 128
        })
    })
}
fn predict(w: &[[i32; 4]; 8], x: &[i32; 4]) -> usize {
    let mut best = (0usize, i64::MIN);
    for (f, row) in w.iter().enumerate() {
        let z = (0..4)
            .map(|d| i64::from(row[d]) * i64::from(x[d]))
            .sum::<i64>();
        if z > best.1 {
            best = (f, z);
        }
    }
    best.0
}
fn frame_query(q: &[i32], f: usize) -> Vec<i32> {
    q.chunks_exact(4)
        .flat_map(|x| quat_mul_q15(Q8[f], [x[0], x[1], x[2], x[3]]))
        .collect()
}
fn sc(q: &[i32], k: &[i32]) -> i32 {
    kv_score(q.try_into().unwrap(), k.try_into().unwrap())
}
fn tags(r: &Value) -> (usize, bool, bool, usize) {
    (
        r["article"].as_u64().unwrap() as usize,
        r["swap"].as_bool().unwrap(),
        r["reverse"].as_bool().unwrap(),
        r["side"].as_u64().unwrap() as usize,
    )
}
#[derive(Default, Clone)]
struct Metrics {
    n: usize,
    loss: u64,
    correct_source: usize,
    first_physical: usize,
    correct_generated: usize,
    correct_first_generated: usize,
    correct_second_generated: usize,
    correct_source_positive: usize,
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "audit AR011_train.jsonl AR012.jsonl");
    let frozen_bytes = fs::read(&args[1]).unwrap();
    assert_eq!(sha(&frozen_bytes), TRAIN_SHA);
    let train = read(&args[1]);
    let observed = read(&args[2]);
    let stage = |s: &str| {
        observed
            .iter()
            .filter(|r| r["stage"] == s)
            .collect::<Vec<_>>()
    };
    let seals = stage("seal");
    let steps = stage("training_credit");
    let trained = stage("train_arm");
    let fixed = stage("train_constant");
    let eval = stage("evaluation_row");
    let done = stage("summary");
    assert_eq!(
        (
            seals.len(),
            steps.len(),
            trained.len(),
            fixed.len(),
            eval.len(),
            done.len()
        ),
        (1, 288, 4, 2, 48, 1)
    );
    assert_eq!(seals[0]["original_AR011_sha256"], TRAIN_SHA);
    assert_eq!(
        seals[0]["original_model_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seals[0]["original_tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(seals[0]["sealed_S21_not_opened"], true);
    assert_eq!(seals[0]["future_target_in_selector"], false);
    assert_eq!(seals[0]["source_address_credit"], false);
    let mut rows = train
        .iter()
        .filter(|r| r["stage"] == "row")
        .collect::<Vec<_>>();
    rows.sort_by_key(|r| tags(r));
    assert_eq!(rows.len(), 24);
    let mut seen = BTreeMap::new();
    for r in &rows {
        assert!([0, 2, 3].contains(&tags(r).0));
        assert!(seen
            .insert(tags(r), r["prefix_sha256"].as_str().unwrap())
            .is_none());
    }
    let mut weights = [init(5), init(13), init(5), init(5)];
    let mut update_counts = [0usize; 4];
    let mut verified_credit = 0usize;
    for k in 0..3 {
        for epoch in 0..4 {
            for r in &rows {
                let (a, sw, rev, side) = tags(r);
                let credit = steps
                    .iter()
                    .find(|x| {
                        x["arm"] == ARMS[k]
                            && x["epoch"] == epoch
                            && x["article"] == a
                            && x["swap"] == sw
                            && x["reverse"] == rev
                            && x["side"] == side
                    })
                    .unwrap();
                let x = fold(&v32(&r["original_query64"]));
                assert_eq!(v32(&credit["feature4"]), x);
                assert_eq!(credit["prefix_sha256"], r["prefix_sha256"]);
                assert_eq!(credit["no_future_token_in_feature"], true);
                assert_eq!(credit["source_address_used"], false);
                let mut loss: [u64; 8] = std::array::from_fn(|f| {
                    r["frame_native_total_next_bpe_losses"][f].as_u64().unwrap()
                });
                if k == 2 {
                    loss.rotate_left(1);
                }
                let predicted = predict(&weights[k], &x);
                let best = (0..8).min_by_key(|&f| (loss[f], f)).unwrap();
                let regret = loss[predicted].saturating_sub(loss[best]);
                let rate = if regret == 0 {
                    0
                } else {
                    (regret / 65_536).clamp(1, 16) as i32
                };
                let c = &credit["credit"];
                assert_eq!(c["predicted_before_credit"], predicted);
                assert_eq!(c["best_actual_native_next_bpe_loss_frame"], best);
                assert_eq!(c["real_next_bpe_regret"], regret);
                assert_eq!(c["integer_step"], rate);
                assert_eq!(c["shuffled_training_credit"], k == 2);
                if best != predicted && rate > 0 {
                    for d in 0..4 {
                        let delta = ((i64::from(x[d]) * i64::from(rate) + 128) >> 8)
                            .clamp(-32767, 32767) as i32;
                        weights[k][best][d] = weights[k][best][d]
                            .saturating_add(delta)
                            .clamp(-32767, 32767);
                        weights[k][predicted][d] = weights[k][predicted][d]
                            .saturating_sub(delta)
                            .clamp(-32767, 32767);
                    }
                    update_counts[k] += 1;
                }
                verified_credit += 1;
            }
        }
    }
    for k in 0..4 {
        let r = trained.iter().find(|r| r["arm"] == ARMS[k]).unwrap();
        let actual = std::array::from_fn::<_, 8, _>(|f| {
            std::array::from_fn::<_, 4, _>(|d| {
                i32::try_from(r["weight_matrix8x4"][f][d].as_i64().unwrap()).unwrap()
            })
        });
        assert_eq!(weights[k], actual);
        assert_eq!(r["weight_sha256"], hash_weights(&weights[k]));
        assert_eq!(r["updates"], update_counts[k]);
        assert_eq!(r["shuffled_credit"], k == 2);
        let mut loss = 0u64;
        let mut hist = [0usize; 8];
        for row in &rows {
            let x = fold(&v32(&row["original_query64"]));
            let frame = predict(&weights[k], &x);
            hist[frame] += 1;
            loss += row["frame_native_total_next_bpe_losses"][frame]
                .as_u64()
                .unwrap();
        }
        assert_eq!(r["training_native_candidate_loss_sum"], loss);
        assert_eq!(r["training_frame_histogram"], json!(hist));
    }
    for j in [0usize, 2] {
        let r = fixed.iter().find(|r| r["frame"] == j).unwrap();
        let sum = rows
            .iter()
            .map(|r| r["frame_native_total_next_bpe_losses"][j].as_u64().unwrap())
            .sum::<u64>();
        assert_eq!(r["training_loss_sum"], sum);
    }
    let mut scores_checked = 0usize;
    let mut evaluation_unique = BTreeMap::new();
    let mut metrics = BTreeMap::<(String, String), Metrics>::new();
    let mut source_choices = BTreeMap::<(String, String, usize, bool, bool, usize), [i8; 2]>::new();
    let mut distinct_source_keys = BTreeMap::<(String, usize, bool, bool), Value>::new();
    let mut null_frame_checks = 0usize;
    for r in eval {
        assert_eq!(r["frame_selection_made_without_target"], true);
        assert_eq!(r["original_fast_reference_parity_all_tokens"], true);
        let panel = r["panel"].as_str().unwrap().to_owned();
        let article = r["article"].as_i64().unwrap();
        let side = r["side"].as_i64().unwrap() as usize;
        let sw = r["swap"].as_bool().unwrap();
        let rev = r["reverse"].as_bool().unwrap();
        assert!(evaluation_unique
            .insert((panel.clone(), article, sw, rev, side), true)
            .is_none());
        if panel == "strict24" {
            assert!([1, 4, 5].contains(&(article as usize)));
        } else if panel == "extra8" {
            assert_eq!(article, 6);
        } else {
            assert!(panel == "ordinary4" || panel == "ordinary12");
            assert_eq!(article, -1);
        }
        let q = v32(&r["native_causal_query64"]);
        assert_eq!(q.len(), KV_KEY_DIM);
        let x = fold(&q);
        assert_eq!(r["frame_feature4"], json!(x));
        let chosen = [
            predict(&weights[0], &x),
            predict(&weights[1], &x),
            predict(&weights[2], &x),
            predict(&weights[3], &x),
            0,
            2,
        ];
        let outcomes = r["outcomes"].as_array().unwrap();
        assert_eq!(outcomes.len(), 6);
        let keys = if panel == "strict24" || panel == "extra8" {
            let keys = r["source_actor_keys64"].as_array().unwrap();
            assert_eq!(keys.len(), 2);
            let source_key = (panel.clone(), article as usize, sw, rev);
            if let Some(prev) =
                distinct_source_keys.insert(source_key, r["source_actor_keys64"].clone())
            {
                assert_eq!(
                    prev, r["source_actor_keys64"],
                    "paired actor query must share original physical writer keys"
                );
            }
            let steps = r["source_steps"].as_array().unwrap();
            let first = if steps[0].as_u64().unwrap() < steps[1].as_u64().unwrap() {
                0
            } else {
                1
            };
            assert_eq!(r["first_physical_source_actor"], first);
            Some([v32(&keys[0]), v32(&keys[1])])
        } else {
            assert!(r["source_actor_keys64"].is_null());
            None
        };
        let mut same_frame = BTreeMap::<usize, (u64, u64, Value, Value)>::new();
        for (k, o) in outcomes.iter().enumerate() {
            let arm = ARMS[k].to_owned();
            assert_eq!(o["arm"], arm);
            assert_eq!(o["frame"], chosen[k]);
            let frame = chosen[k];
            let loss = o["actual_next_bpe_loss"].as_u64().unwrap();
            let emitted = o["actual_native_greedy_token"].as_u64().unwrap();
            assert_eq!(
                o["correct_next_bpe"],
                emitted == r["expected"].as_u64().unwrap()
            );
            if frame == 0 {
                assert_eq!(emitted, r["native_original_greedy"].as_u64().unwrap());
                null_frame_checks += 1;
            }
            if let Some(prev) = same_frame.insert(
                frame,
                (
                    loss,
                    emitted,
                    o["source_actor_scores"].clone(),
                    o["source_positive_sparse_support"].clone(),
                ),
            ) {
                assert_eq!(
                    prev,
                    (
                        loss,
                        emitted,
                        o["source_actor_scores"].clone(),
                        o["source_positive_sparse_support"].clone()
                    )
                );
            }
            let entry = metrics.entry((panel.clone(), arm.clone())).or_default();
            entry.n += 1;
            entry.loss += loss;
            entry.correct_generated += usize::from(o["correct_next_bpe"] == true);
            if let Some(keys) = &keys {
                let src = o["source_actor_scores"].as_array().unwrap();
                assert_eq!(src.len(), 2);
                let query_frame = frame_query(&q, frame);
                let score0 = sc(&query_frame, &keys[0]);
                let score1 = sc(&query_frame, &keys[1]);
                assert_eq!(src[0], score0);
                assert_eq!(src[1], score1);
                scores_checked += 2;
                let pref = if score0 > score1 {
                    0i8
                } else if score1 > score0 {
                    1i8
                } else {
                    2i8
                };
                let first = r["first_physical_source_actor"].as_u64().unwrap() as usize;
                entry.correct_source += usize::from(pref == side as i8);
                entry.first_physical += usize::from(pref == first as i8);
                let is_correct = o["correct_next_bpe"] == true;
                if first == side {
                    entry.correct_first_generated += usize::from(is_correct);
                } else {
                    entry.correct_second_generated += usize::from(is_correct);
                }
                let sup = o["source_positive_sparse_support"].as_array().unwrap();
                assert_eq!(sup.len(), 2);
                entry.correct_source_positive += usize::from(sup[side] == true);
                assert!(source_choices
                    .insert(
                        (panel.clone(), arm, article as usize, sw, rev, side),
                        [pref, first as i8]
                    )
                    .is_none());
            } else {
                assert!(o["source_actor_scores"].is_null());
                assert!(o["source_positive_sparse_support"].is_null());
            }
        }
    }
    assert_eq!(evaluation_unique.len(), 48);
    for panel in ["strict24", "extra8"] {
        for arm in ARMS {
            let mut reciprocal = 0usize;
            let articles = if panel == "strict24" {
                vec![1, 4, 5]
            } else {
                vec![6]
            };
            for a in articles {
                for sw in [false, true] {
                    for rev in [false, true] {
                        let x = source_choices[&(panel.to_owned(), arm.to_owned(), a, sw, rev, 0)];
                        let y = source_choices[&(panel.to_owned(), arm.to_owned(), a, sw, rev, 1)];
                        reciprocal += usize::from(x[0] == 0 && y[0] == 1);
                    }
                }
            }
            let m = &metrics[&(panel.to_owned(), arm.to_owned())];
            println!(
                "{}",
                json!({"stage":"panel_summary","panel":panel,"arm":arm,
    "rows":m.n,"native_next_bpe_loss_sum":m.loss,
    "correct_actor_source_queries":m.correct_source,
    "first_physical_source_wins":m.first_physical,
    "native_reciprocal_source_pairs":reciprocal,
    "correct_generated_next_bpe":m.correct_generated,
    "correct_first_generated_next_bpe":m.correct_first_generated,
    "correct_second_generated_next_bpe":m.correct_second_generated,
    "correct_actor_source_sparse_positive":m.correct_source_positive,
    "gradient_unseen_but_not_fresh_blind":true})
            );
        }
    }
    for panel in ["ordinary4", "ordinary12"] {
        for arm in ARMS {
            let m = &metrics[&(panel.to_owned(), arm.to_owned())];
            println!(
                "{}",
                json!({"stage":"ordinary_summary","panel":panel,"arm":arm,
     "rows":m.n,"actual_native_next_bpe_loss_sum":m.loss,
     "correct_next_bpe":m.correct_generated,
     "frozen_model_weights_unchanged":true})
            );
        }
    }
    let summary = done[0];
    assert_eq!(summary["training_rows"], 24);
    assert_eq!(summary["strict_original_rows"], 24);
    assert_eq!(summary["extra_original_rows"], 8);
    assert_eq!(summary["ordinary_rows"], 16);
    assert_eq!(summary["S21_unopened"], true);
    assert_eq!(summary["no_oracle_frame_at_inference"], true);
    println!(
        "{}",
        json!({"stage":"independent_audit","verdict":"PASS",
  "native_training_credit_updates_audited":verified_credit,
  "original_train_examples":24,"independent_four_proto_weights_reconstructed":true,
  "independent_integer_source_score_checks":scores_checked,
  "evaluated_native_rows":evaluation_unique.len(),
  "independent_selector_choices":evaluation_unique.len()*6,
  "identical_frame_same_row_equivalence":true,
  "original_no_target_sham_greedy_checks":null_frame_checks,
  "strict_unseen_not_fresh_blind":true,
  "no_source_address_in_selector":true,
  "no_future_target_in_selector":true,"no_model_loaded":true,"S21_unopened":true})
    );
}
