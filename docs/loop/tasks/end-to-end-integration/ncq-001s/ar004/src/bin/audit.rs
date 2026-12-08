//! Independent AR-004 audit from retained native receipts only; never runs checkpoint.
use serde_json::{json, Value};
use std::{env, fs};
use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};

fn number(v: &Value) -> i32 {
    i32::try_from(v.as_i64().unwrap()).unwrap()
}
fn idx(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
fn coords(v: &Value) -> [i32; KV_KEY_DIM] {
    let numbers = v.as_array().unwrap().iter().map(number).collect::<Vec<_>>();
    numbers.try_into().unwrap()
}
fn key(row: &Value, j: usize) -> [i32; KV_KEY_DIM] {
    coords(&row["source_keys"][j])
}
fn scores(row: &Value) -> [i32; 2] {
    [number(&row["scores"][0]), number(&row["scores"][1])]
}
fn positive(row: &Value) -> [bool; 2] {
    [
        row["positive"][0].as_bool().unwrap(),
        row["positive"][1].as_bool().unwrap(),
    ]
}
fn same(r: &Value, b: &Value) -> bool {
    ["article", "swap", "reverse", "side"]
        .iter()
        .all(|k| r[*k] == b[*k])
}
fn find<'a>(
    rs: &'a [&Value],
    a: usize,
    sw: bool,
    rev: bool,
    side: usize,
    l: usize,
    m: u8,
) -> &'a Value {
    let matched = rs
        .iter()
        .copied()
        .filter(|r| {
            r["article"] == a
                && r["swap"] == sw
                && r["reverse"] == rev
                && r["side"] == side
                && r["layer"] == l
                && r["mode"] == m
        })
        .collect::<Vec<_>>();
    assert_eq!(matched.len(), 1, "exactly one intervention per key");
    matched[0]
}
fn baseline<'a>(rs: &'a [&Value], a: usize, sw: bool, rev: bool, side: usize) -> &'a Value {
    let matched = rs
        .iter()
        .copied()
        .filter(|r| {
            r["article"] == a && r["swap"] == sw && r["reverse"] == rev && r["side"] == side
        })
        .collect::<Vec<_>>();
    assert_eq!(matched.len(), 1);
    matched[0]
}
fn inspect() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "audit AR004.jsonl AR003.jsonl");
    let parse = |name: &str| {
        fs::read_to_string(name)
            .unwrap()
            .lines()
            .map(|v| serde_json::from_str::<Value>(v).unwrap())
            .collect::<Vec<_>>()
    };
    let current = parse(&args[1]);
    let predecessor = parse(&args[2]);
    let c = |s: &str| {
        current
            .iter()
            .filter(|r| r["stage"] == s)
            .collect::<Vec<_>>()
    };
    let p = |s: &str| {
        predecessor
            .iter()
            .filter(|r| r["stage"] == s)
            .collect::<Vec<_>>()
    };
    let seals = c("seal");
    let baselines = c("baseline");
    let arms = c("intervention");
    let summaries = c("summary");
    let old = p("row");
    assert_eq!(
        (
            seals.len(),
            baselines.len(),
            arms.len(),
            summaries.len(),
            old.len()
        ),
        (1, 24, 432, 18, 24)
    );
    assert_eq!(
        seals[0]["checkpoint_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seals[0]["tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(seals[0]["sealed_s21_test_opened"], false);
    assert_eq!(seals[0]["no_training"], true);
    let mut exact_scores = 0usize;
    let mut sham_checks = 0usize;
    let mut old_baseline_checks = 0usize;
    let mut key_pair_checks = 0usize;
    for a in [1, 4, 5] {
        for sw in [false, true] {
            for rev in [false, true] {
                let b0 = baseline(&baselines, a, sw, rev, 0);
                let b1 = baseline(&baselines, a, sw, rev, 1);
                assert_eq!(b0["source_keys"], b1["source_keys"]);
                assert_eq!(b0["source_entries"], b1["source_entries"]);
                assert_eq!(b0["source_steps"], b1["source_steps"]);
                key_pair_checks += 1;
                for b in [b0, b1] {
                    assert_eq!(b["token_reference_fast_parity"], true);
                    let j = idx(&b["side"]);
                    let f = if idx(&b["source_steps"][0]) < idx(&b["source_steps"][1]) {
                        0
                    } else {
                        1
                    };
                    assert_eq!(idx(&b["first_side"]), f);
                    let q = coords(&b["query64"]);
                    for k in 0..2 {
                        assert_eq!(kv_score(&q, &key(b, k)), scores(b)[k]);
                        exact_scores += 1;
                    }
                    let prev = old
                        .iter()
                        .copied()
                        .filter(|r| same(r, b))
                        .collect::<Vec<_>>();
                    assert_eq!(prev.len(), 1);
                    let old_r = prev[0];
                    assert_eq!(old_r["predicted"], b["greedy"]);
                    assert_eq!(old_r["final_query"], b["query64"]);
                    assert_eq!(old_r["native_scores"], b["scores"]);
                    assert_eq!(old_r["actor_key_side0"], b["source_keys"][0]);
                    assert_eq!(old_r["actor_key_side1"], b["source_keys"][1]);
                    assert_eq!(old_r["expected"], b["expected"]);
                    old_baseline_checks += 1;
                    assert!(j < 2);
                    for layer in 0..6 {
                        for mode in 0..=2u8 {
                            let r = find(&arms, a, sw, rev, j, layer, mode);
                            assert_eq!(r["source_keys_fixed"], true);
                            assert_eq!(r["native_greedy"], true);
                            assert_eq!(r["expected"], b["expected"]);
                            assert_eq!(r["first_side"], b["first_side"]);
                            let iq = coords(&r["query64"]);
                            let actual = scores(r);
                            for k in 0..2 {
                                assert_eq!(kv_score(&iq, &key(b, k)), actual[k]);
                                exact_scores += 1;
                            }
                            assert_eq!(r["query_changed"].as_bool().unwrap(), iq != q);
                            if mode == 0 {
                                assert_eq!(r["sham_equal"], true);
                                assert_eq!(r["query_changed"], false);
                                assert_eq!(r["target_layer_carry_changed"], false);
                                assert_eq!(r["query64"], b["query64"]);
                                assert_eq!(r["scores"], b["scores"]);
                                assert_eq!(r["positive"], b["positive"]);
                                assert_eq!(r["greedy"], b["greedy"]);
                                sham_checks += 1;
                            } else {
                                assert_eq!(r["sham_equal"], false);
                            }
                        }
                    }
                }
            }
        }
    }
    let mut metric_checks = 0usize;
    for summary in &summaries {
        let layer = idx(&summary["layer"]);
        let mode = summary["mode"].as_u64().unwrap() as u8;
        assert!(layer < 6 && mode < 3);
        let mut first = 0;
        let mut right = 0;
        let mut correct_first = 0;
        let mut correct_second = 0;
        let mut reciprocal = 0;
        let mut query_changed = 0;
        let mut second_positive = 0;
        for a in [1, 4, 5] {
            for sw in [false, true] {
                for rev in [false, true] {
                    let x = find(&arms, a, sw, rev, 0, layer, mode);
                    let y = find(&arms, a, sw, rev, 1, layer, mode);
                    assert_eq!(x["first_side"], y["first_side"]);
                    reciprocal +=
                        usize::from(scores(x)[0] > scores(x)[1] && scores(y)[1] > scores(y)[0]);
                    for r in [x, y] {
                        let side = idx(&r["side"]);
                        let first_side = idx(&r["first_side"]);
                        let s = scores(r);
                        first += usize::from(s[first_side] > s[1 - first_side]);
                        right += usize::from(s[side] > s[1 - side]);
                        query_changed += usize::from(r["query_changed"].as_bool().unwrap());
                        let correct = r["greedy"] == r["expected"];
                        if side == first_side {
                            correct_first += usize::from(correct);
                        } else {
                            correct_second += usize::from(correct);
                            second_positive += usize::from(positive(r)[side]);
                        }
                    }
                }
            }
        }
        for (field, v) in [
            ("physical_first_wins", first),
            ("actual_source_correct", right),
            ("reciprocal_pairs", reciprocal),
            ("correct_first_fact_greedy", correct_first),
            ("correct_second_fact_greedy", correct_second),
            ("query_changed_from_baseline", query_changed),
            ("second_fact_sparse_positive", second_positive),
        ] {
            assert_eq!(
                idx(&summary[field]),
                v,
                "summary mismatch field {field} layer {layer} mode {mode}"
            );
            metric_checks += 1;
        }
    }
    assert_eq!(exact_scores, 48 + 432 * 2);
    assert_eq!(sham_checks, 24 * 6);
    println!(
        "{}",
        json!({"stage":"independent_audit","schema":"ar004/audit/1",
    "result":"PASS","native_integer_scores_verified":exact_scores,
    "sham_query_score_support_greedy_checks":sham_checks,
    "previous_ar003_baseline_matches":old_baseline_checks,
    "same_passage_writer_key_pairs":key_pair_checks,
    "summary_cells_recomputed":metric_checks,
    "intervention_rows":arms.len(),"native_rows":current.len(),
    "no_checkpoint":true,"s21_test_opened":false})
    );
}
fn main() {
    inspect()
}
