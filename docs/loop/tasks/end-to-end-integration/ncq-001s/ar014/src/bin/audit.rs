//! Independent AR-014 saved-only audit; does not load checkpoint or tokenizer.
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};
use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};
fn u(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
fn vec32(v: &Value) -> Vec<i32> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| i32::try_from(x.as_i64().unwrap()).unwrap())
        .collect()
}
fn key(r: &Value) -> (usize, bool, bool, usize) {
    (
        u(&r["article"]),
        r["swap"].as_bool().unwrap(),
        r["reverse"].as_bool().unwrap(),
        u(&r["actor"]),
    )
}
fn audit() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 2, "audit AR014_NATIVE_EVIDENCE.jsonl");
    let records = fs::read_to_string(&args[1])
        .unwrap()
        .lines()
        .map(|x| serde_json::from_str::<Value>(x).unwrap())
        .collect::<Vec<_>>();
    let all = |stage: &str| {
        records
            .iter()
            .filter(|r| r["stage"] == stage)
            .collect::<Vec<_>>()
    };
    let seals = all("seal");
    let credits = all("credit");
    let changed = all("updated_slice");
    let eval = all("actor_eval");
    let ordinary = all("ordinary_eval");
    let sums = all("ordinary_summary");
    let ends = all("summary");
    assert_eq!(
        (
            seals.len(),
            credits.len(),
            changed.len(),
            eval.len(),
            ordinary.len(),
            sums.len(),
            ends.len()
        ),
        (1, 1, 2, 168, 48, 3, 1)
    );
    assert_eq!(
        seals[0]["original_model_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seals[0]["tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(seals[0]["historical_train_articles"], json!([0, 2, 3]));
    assert_eq!(
        seals[0]["gradient_unseen_not_fresh_articles"],
        json!([1, 4, 5])
    );
    assert_eq!(seals[0]["S21_test_sealed"], true);
    assert_eq!(seals[0]["no_gold_source_addresses"], true);
    assert_eq!(seals[0]["one_step_each"], true);
    assert_eq!(credits[0]["train_rows"], 24);
    assert_eq!(credits[0]["prediction_only"], true);
    assert_eq!(credits[0]["source_address_target"], false);
    let original_loss = credits[0]["original_next_bpe_loss"].as_u64().unwrap();
    assert_eq!(original_loss, 49_505_138);
    for (arm, field) in [
        ("coarse_only", "coarse_i16_coordinates_changed"),
        ("copy_gate_only", "copy_gate_coordinates_changed"),
    ] {
        let x = changed
            .iter()
            .filter(|x| x["arm"] == arm)
            .collect::<Vec<_>>();
        assert_eq!(x.len(), 1);
        let x = x[0];
        assert!(u(&x[field]) > 0);
        assert_eq!(x["optimizer_steps"], 1);
        assert_eq!(x["all_other_model_bytes_unchanged"], true);
        assert_eq!(x["original_serialized_model_unchanged"], true);
        assert_eq!(x["trained_checkpoint_saved"], false);
        if arm == "coarse_only" {
            assert_eq!(x["copy_gate_coordinates_changed"], 0);
        } else {
            assert_eq!(x["coarse_i16_coordinates_changed"], 0);
        }
    }
    let mut seen = BTreeSet::new();
    let mut physical_keys = BTreeMap::<(String, usize, bool, bool), [Vec<i32>; 2]>::new();
    let mut scores_checked = 0usize;
    let mut summary = BTreeMap::<(String, String), Vec<&Value>>::new();
    for r in &eval {
        let arm = r["arm"].as_str().unwrap().to_owned();
        let panel = r["panel"].as_str().unwrap().to_owned();
        assert!(["frozen", "coarse_only", "copy_gate_only"].contains(&arm.as_str()));
        assert!(["train24", "strict24", "extra8"].contains(&panel.as_str()));
        let (a, sw, rev, actor) = key(r);
        if panel == "train24" {
            assert!([0, 2, 3].contains(&a));
        }
        if panel == "strict24" {
            assert!([1, 4, 5].contains(&a));
        }
        if panel == "extra8" {
            assert_eq!(a, 6);
        }
        assert!(actor < 2);
        assert!(seen.insert((arm.clone(), panel.clone(), a, sw, rev, actor)));
        assert_eq!(r["per_token_reference_fast_parity"], true);
        let keys = [vec32(&r["source_keys"][0]), vec32(&r["source_keys"][1])];
        assert_eq!(keys[0].len(), 64);
        assert_eq!(keys[1].len(), 64);
        let q = vec32(&r["native_query64"]);
        let query: &[i32; KV_KEY_DIM] = q.as_slice().try_into().unwrap();
        let score = [
            kv_score(query, keys[0].as_slice().try_into().unwrap()),
            kv_score(query, keys[1].as_slice().try_into().unwrap()),
        ];
        assert_eq!(r["source_scores"], json!(score));
        scores_checked += 2;
        if let Some(old) = physical_keys.insert((panel.clone(), a, sw, rev), keys.clone()) {
            assert_eq!(
                old, keys,
                "same passage must have same physical keys across queries and model arms"
            );
        }
        let step0 = u(&r["source_steps"][0]);
        let step1 = u(&r["source_steps"][1]);
        let first = usize::from(step1 < step0);
        assert_eq!(r["first_physical_actor"], first);
        assert_eq!(
            r["correct_generated_next_bpe"],
            r["actual_native_greedy"] == r["expected"]
        );
        assert_eq!(r["copy_gates"].as_array().unwrap().len(), 1);
        let target = u(&r["target_coarse"]);
        let selected = u(&r["native_chosen_coarse"]);
        assert!(target < 64 && selected < 64);
        if target == selected {
            assert_eq!(r["target_mixed_coarse"], r["top_mixed_coarse"]);
        } else {
            assert!(
                r["top_mixed_coarse"].as_i64().unwrap()
                    >= r["target_mixed_coarse"].as_i64().unwrap()
            );
        }
        assert!(r["native_next_bpe_loss"].as_u64().unwrap() > 0);
        summary.entry((panel, arm)).or_default().push(r);
    }
    assert_eq!(seen.len(), 168);
    for (panel, expected) in [("train24", 24), ("strict24", 24), ("extra8", 8)] {
        for arm in ["frozen", "coarse_only", "copy_gate_only"] {
            let rows = &summary[&(panel.to_owned(), arm.to_owned())];
            assert_eq!(rows.len(), expected);
            let mut reciprocal = 0usize;
            let mut ncorrect = 0usize;
            let mut gen = 0usize;
            let mut sparse = 0usize;
            let mut votes = 0usize;
            let mut first = 0usize;
            let mut coarse = 0usize;
            let mut loss = 0u64;
            let mut second_gen = 0usize;
            for r in rows {
                let actor = u(&r["actor"]);
                let score = [
                    r["source_scores"][0].as_i64().unwrap(),
                    r["source_scores"][1].as_i64().unwrap(),
                ];
                let physical = u(&r["first_physical_actor"]);
                ncorrect += usize::from(score[actor] > score[1 - actor]);
                first += usize::from(score[physical] > score[1 - physical]);
                gen += usize::from(r["correct_generated_next_bpe"] == true);
                sparse += usize::from(r["correct_source_sparse_positive"] == true);
                votes += usize::from(r["correct_source_copy_vote"] == true);
                coarse += usize::from(r["target_coarse"] == r["native_chosen_coarse"]);
                loss += r["native_next_bpe_loss"].as_u64().unwrap();
                if actor != physical {
                    second_gen += usize::from(r["correct_generated_next_bpe"] == true);
                }
            }
            let articles = if panel == "train24" {
                vec![0, 2, 3]
            } else if panel == "strict24" {
                vec![1, 4, 5]
            } else {
                vec![6]
            };
            for a in articles {
                for sw in [false, true] {
                    for rev in [false, true] {
                        let x = rows
                            .iter()
                            .find(|r| {
                                r["article"] == a
                                    && r["swap"] == sw
                                    && r["reverse"] == rev
                                    && r["actor"] == 0
                            })
                            .unwrap();
                        let y = rows
                            .iter()
                            .find(|r| {
                                r["article"] == a
                                    && r["swap"] == sw
                                    && r["reverse"] == rev
                                    && r["actor"] == 1
                            })
                            .unwrap();
                        reciprocal += usize::from(
                            x["source_scores"][0].as_i64().unwrap()
                                > x["source_scores"][1].as_i64().unwrap()
                                && y["source_scores"][1].as_i64().unwrap()
                                    > y["source_scores"][0].as_i64().unwrap(),
                        );
                    }
                }
            }
            println!(
                "{}",
                json!({"stage":"actor_summary","arm":arm,"panel":panel,
        "rows":rows.len(),"native_next_bpe_loss_sum":loss,
        "source_correct":ncorrect,"physical_first_wins":first,
        "correct_generated_next_bpe":gen,"correct_second_generated":second_gen,
        "correct_reciprocal_source_pairs":reciprocal,
        "correct_sparse_source_positive":sparse,
        "correct_actor_copy_votes":votes,
        "target_coarse_selected":coarse})
            );
        }
    }
    for arm in ["frozen", "coarse_only", "copy_gate_only"] {
        let rows = ordinary
            .iter()
            .filter(|r| r["arm"] == arm)
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), 16);
        let mut loss4 = 0u64;
        let mut loss16 = 0u64;
        let mut ncorrect = 0usize;
        let mut seen = std::collections::BTreeSet::new();
        for r in rows {
            let idx = u(&r["ordinary_index"]);
            assert!(idx < 16 && seen.insert(idx));
            assert_eq!(r["original_fast_reference_parity"], true);
            assert_eq!(r["correct_next_bpe"], r["native_generated"] == r["target"]);
            let loss = r["native_loss"].as_u64().unwrap();
            loss16 += loss;
            if idx < 4 {
                loss4 += loss;
            }
            ncorrect += usize::from(r["correct_next_bpe"] == true);
        }
        let reported = sums.iter().find(|r| r["arm"] == arm).unwrap();
        assert_eq!(reported["ordinary16_loss"], loss16);
        println!(
            "{}",
            json!({"stage":"ordinary_summary_audit","arm":arm,"ordinary4":loss4,
      "ordinary16":loss16,"correct_next_bpe":ncorrect})
        );
    }
    assert_eq!(
        ends[0]["model_frozen_original_sha"],
        seals[0]["original_model_sha256"]
    );
    assert_eq!(ends[0]["S21_test_opened"], false);
    println!(
        "{}",
        json!({"stage":"audit","verdict":"PASS",
   "exact_original_integer_KV_scores":scores_checked,
   "original_actor_rows":seen.len(),
   "reported_one_step_slices":changed.len(),
   "ordinary_rows":ordinary.len(),
   "source_label_gradient":false,"frozen_model_not_loaded":true,"S21_sealed":true})
    );
}
fn main() {
    audit()
}
