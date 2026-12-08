//! AR-007 independent saved-receipt verifier. Does not open the model or tokenizer.
use serde_json::{json, Value};
use std::{env, fs};
use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};

fn usize_field(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
fn arr(v: &Value) -> Vec<i32> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| i32::try_from(x.as_i64().unwrap()).unwrap())
        .collect()
}
fn signed(v: &Value) -> i128 {
    v.as_str().unwrap().parse::<i128>().unwrap()
}
fn d(a: &[i32], b: &[i32]) -> i128 {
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
fn get<'a>(
    rows: &'a [&Value],
    arm: &str,
    panel: &str,
    a: usize,
    sw: bool,
    rev: bool,
    side: Option<usize>,
) -> &'a Value {
    let m = rows
        .iter()
        .copied()
        .filter(|r| {
            r["arm"] == arm
                && r["panel"] == panel
                && r["article"] == a
                && r["swap"] == sw
                && r["reverse"] == rev
                && side.is_none_or(|j| r["side"] == j)
        })
        .collect::<Vec<_>>();
    assert_eq!(m.len(), 1, "unique receipt");
    m[0]
}
fn score(r: &Value) -> [i32; 2] {
    [
        i32::try_from(r["source_native_scores"][0].as_i64().unwrap()).unwrap(),
        i32::try_from(r["source_native_scores"][1].as_i64().unwrap()).unwrap(),
    ]
}
fn raw_pair(x: &Value, y: &Value) -> (i128, i128, i128) {
    assert_eq!(x["physical_key0"], y["physical_key0"]);
    assert_eq!(x["physical_key1"], y["physical_key1"]);
    assert_eq!(x["actual_writer_steps"], y["actual_writer_steps"]);
    let q0 = arr(&x["query64"]);
    let q1 = arr(&y["query64"]);
    let k0 = arr(&x["physical_key0"]);
    let k1 = arr(&x["physical_key1"]);
    let dk = sub(&k0, &k1);
    let b = d(&add(&q0, &q1), &dk);
    let discriminant = d(&sub(&q0, &q1), &dk);
    (b, discriminant, discriminant - b.abs())
}
fn run() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "audit AR007.jsonl AR005.jsonl");
    let parse = |p: &str| {
        fs::read_to_string(p)
            .unwrap()
            .lines()
            .map(|s| serde_json::from_str::<Value>(s).unwrap())
            .collect::<Vec<_>>()
    };
    let all = parse(&args[1]);
    let prior = parse(&args[2]);
    let by = |s: &str| all.iter().filter(|v| v["stage"] == s).collect::<Vec<_>>();
    let seal = by("seal");
    let reads = by("readout");
    let pairs = by("pair_margin");
    let summaries = by("panel_summary");
    let margins = by("margin_summary");
    let credits = by("credit");
    let ord = by("ordinary");
    let original_ord = by("original_ordinary");
    let old = prior
        .iter()
        .filter(|r| r["stage"] == "readout" && r["arm"] == "frozen")
        .collect::<Vec<_>>();
    assert_eq!(
        (
            seal.len(),
            reads.len(),
            pairs.len(),
            summaries.len(),
            margins.len(),
            credits.len(),
            ord.len(),
            original_ord.len(),
            old.len()
        ),
        (1, 224, 112, 12, 12, 3, 3, 1, 56)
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
    assert_eq!(seal[0]["source_address_training"], false);
    let groups: [(&str, &[usize]); 3] = [
        ("train24", &[0, 2, 3]),
        ("strict_heldout24", &[1, 4, 5]),
        ("extra8", &[6]),
    ];
    let arms = ["frozen", "balanced24", "first12", "second12"];
    let mut native_scores = 0;
    let mut same_passage = 0;
    let mut verified_pairs = 0;
    let mut frozen_matches = 0;
    let mut summary_cells = 0;
    let mut margin_cells = 0;
    let mut heldout_reciprocal = 0;
    let mut heldout_second = 0;
    for arm in arms {
        for (panel, articles) in groups {
            let mut first = 0;
            let mut right = 0;
            let mut first_greedy = 0;
            let mut second_greedy = 0;
            let mut reciprocal = 0;
            let mut aligned = 0;
            let mut dominates = 0;
            let mut second_positive = 0;
            let mut quot = Vec::new();
            let mut improved = 0;
            let mut degraded = 0;
            let mut unchanged = 0;
            let mut newpos = 0;
            let mut secondscore_improved = 0;
            let mut firstscore_improved = 0;
            for &a in articles {
                for sw in [false, true] {
                    for rev in [false, true] {
                        let x = get(&reads, arm, panel, a, sw, rev, Some(0));
                        let y = get(&reads, arm, panel, a, sw, rev, Some(1));
                        let (b, d, m) = raw_pair(x, y);
                        same_passage += 1;
                        let p = get(&pairs, arm, panel, a, sw, rev, None);
                        assert_eq!(signed(&p["raw_bias_two_B"]), b);
                        assert_eq!(signed(&p["raw_discrimination_two_D"]), d);
                        assert_eq!(signed(&p["raw_reciprocal_margin_two"]), m);
                        verified_pairs += 1;
                        let initial_x = get(&reads, "frozen", panel, a, sw, rev, Some(0));
                        let initial_y = get(&reads, "frozen", panel, a, sw, rev, Some(1));
                        let (_, _, prev) = raw_pair(initial_x, initial_y);
                        if arm != "frozen" {
                            assert_eq!(signed(&p["frozen_reciprocal_margin_two"]), prev);
                            if m > prev {
                                improved += 1;
                            } else if m < prev {
                                degraded += 1;
                            } else {
                                unchanged += 1;
                            }
                            if m > 0 && prev <= 0 {
                                newpos += 1;
                            }
                        } else {
                            assert!(p["frozen_reciprocal_margin_two"].is_null());
                        }
                        aligned += usize::from(d > 0);
                        dominates += usize::from(d > 0 && d.abs() > b.abs());
                        if b != 0 {
                            quot.push((d as f64 / b as f64).abs());
                        }
                        let sc0 = score(x);
                        let sc1 = score(y);
                        let episode = sc0[0] > sc0[1] && sc1[1] > sc1[0];
                        assert_eq!(p["real_reciprocal"], episode);
                        reciprocal += usize::from(episode);
                        for r in [x, y] {
                            assert_eq!(r["reference_fast_parity_all_tokens"], true);
                            let q = arr(&r["query64"]);
                            let qq: &[i32; KV_KEY_DIM] = q.as_slice().try_into().unwrap();
                            for j in 0..2 {
                                let field = if j == 0 {
                                    "physical_key0"
                                } else {
                                    "physical_key1"
                                };
                                let k = arr(&r[field]);
                                let kk: &[i32; KV_KEY_DIM] = k.as_slice().try_into().unwrap();
                                assert_eq!(kv_score(qq, kk), score(r)[j]);
                                native_scores += 1;
                            }
                            let actor = usize_field(&r["side"]);
                            let physical = usize_field(&r["first_side"]);
                            assert_eq!(
                                physical,
                                if usize_field(&r["actual_writer_steps"][0])
                                    < usize_field(&r["actual_writer_steps"][1])
                                {
                                    0
                                } else {
                                    1
                                }
                            );
                            first += usize::from(score(r)[physical] > score(r)[1 - physical]);
                            right += usize::from(score(r)[actor] > score(r)[1 - actor]);
                            let correct = r["greedy"] == r["expected"];
                            if actor == physical {
                                first_greedy += usize::from(correct);
                            } else {
                                second_greedy += usize::from(correct);
                                second_positive +=
                                    usize::from(r["source_sparse_positive"][actor] == true);
                            }
                            let original = get(&reads, "frozen", panel, a, sw, rev, Some(actor));
                            if arm != "frozen" {
                                let sc = score(r);
                                let prevsc = score(original);
                                let now = sc[actor] - sc[1 - actor];
                                let prior = prevsc[actor] - prevsc[1 - actor];
                                if now > prior {
                                    if actor == physical {
                                        firstscore_improved += 1;
                                    } else {
                                        secondscore_improved += 1;
                                    }
                                }
                            } else if let Some(old_match) = old.iter().find(|z| {
                                z["panel"] == panel
                                    && z["article"] == a
                                    && z["swap"] == sw
                                    && z["reverse"] == rev
                                    && z["side"] == actor
                            }) {
                                assert_eq!(r["query64"], old_match["query64"]);
                                assert_eq!(r["physical_key0"], old_match["physical_key0"]);
                                assert_eq!(r["physical_key1"], old_match["physical_key1"]);
                                assert_eq!(
                                    r["source_native_scores"],
                                    old_match["source_native_scores"]
                                );
                                assert_eq!(r["greedy"], old_match["greedy"]);
                                frozen_matches += 1;
                            } else {
                                panic!("missing AR005 baseline");
                            }
                        }
                    }
                }
            }
            let summary = summaries
                .iter()
                .find(|s| s["arm"] == arm && s["panel"] == panel)
                .unwrap();
            for (k, value) in [
                ("first_source_wins", first),
                ("correct_source_wins", right),
                ("correct_first_greedy", first_greedy),
                ("correct_second_greedy", second_greedy),
                ("second_source_positive", second_positive),
                ("reciprocal_pairs", reciprocal),
                ("positive_alignment_pairs", aligned),
                ("discrimination_dominates_pairs", dominates),
            ] {
                assert_eq!(
                    usize_field(&summary[k]),
                    value,
                    "wrong {k} arm={arm} panel={panel}"
                );
                summary_cells += 1;
            }
            quot.sort_by(f64::total_cmp);
            let med = if quot.len() % 2 == 0 {
                (quot[quot.len() / 2 - 1] + quot[quot.len() / 2]) / 2.0
            } else {
                quot[quot.len() / 2]
            };
            assert!((summary["median_abs_D_over_B"].as_f64().unwrap() - med).abs() < 1e-9);
            let ms = margins
                .iter()
                .find(|s| s["arm"] == arm && s["panel"] == panel)
                .unwrap();
            for (k, value) in [
                ("raw_reciprocal_margin_improved", improved),
                ("raw_reciprocal_margin_degraded", degraded),
                ("raw_reciprocal_margin_unchanged", unchanged),
                ("raw_margin_new_positive", newpos),
                ("native_second_source_margin_improved", secondscore_improved),
                ("native_first_source_margin_improved", firstscore_improved),
                ("native_correct_source_queries", right),
                ("native_reciprocal_pairs", reciprocal),
            ] {
                assert_eq!(
                    usize_field(&ms[k]),
                    value,
                    "wrong {k} arm={arm} panel={panel}"
                );
                margin_cells += 1;
            }
            if panel == "strict_heldout24" {
                heldout_reciprocal += reciprocal;
                heldout_second += second_greedy;
            }
        }
    }
    assert_eq!(native_scores, 448);
    assert_eq!(same_passage, 112);
    assert_eq!(verified_pairs, 112);
    assert_eq!(frozen_matches, 56);
    for arm in ["balanced24", "first12", "second12"] {
        let c = credits.iter().find(|r| r["arm"] == arm).unwrap();
        assert_eq!(c["source_address_training"], false);
        let size = if arm == "balanced24" { 24 } else { 12 };
        assert_eq!(usize_field(&c["train_rows"]), size);
        assert_eq!(c["parameter_change"]["non_wq_wk_state_unchanged"], true);
        assert_eq!(c["parameter_change"]["original_model_unchanged"], true);
        assert_eq!(c["parameter_change"]["updated_model_not_saved"], true);
        assert!(usize_field(&c["parameter_change"]["wq_wk_coordinates_changed"]) > 0);
        for gradient in ["raw_gradient", "mean_gradient"] {
            assert!(usize_field(&c[gradient]["wq_nonzero"]) > 0);
            assert!(usize_field(&c[gradient]["wk_nonzero"]) > 0);
        }
        let o = ord.iter().find(|r| r["arm"] == arm).unwrap();
        assert_eq!(o["checkpoint_saved"], false);
        assert_eq!(o["baseline4"], original_ord[0]["ordinary4_loss"]);
        assert_eq!(o["baseline16"], original_ord[0]["ordinary16_loss"]);
        assert_eq!(
            o["nondegrading4"],
            usize_field(&o["updated4"]) <= usize_field(&o["baseline4"])
        );
        assert_eq!(
            o["nondegrading16"],
            usize_field(&o["updated16"]) <= usize_field(&o["baseline16"])
        );
    }
    println!(
        "{}",
        json!({"stage":"independent_audit","schema":"ar007/original-saved-audit/1",
  "verdict":"PASS","exact_integer_scores":native_scores,"same_passage_source_key_pair_checks":same_passage,
  "signed_raw_B_D_and_margin_pair_checks":verified_pairs,"original_AR005_baseline_matches":frozen_matches,
  "native_panel_summary_cells":summary_cells,"margin_change_summary_cells":margin_cells,
  "strict_heldout_reciprocal_total_across_four_arms":heldout_reciprocal,
  "strict_heldout_second_greedy_total_across_four_arms":heldout_second,
  "source_address_training":false,"checkpoint_promoted":false,"s21_test_opened":false})
    );
}
fn main() {
    run();
}
