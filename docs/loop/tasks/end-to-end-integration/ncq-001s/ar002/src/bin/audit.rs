//! Independent verification of retained AR-002 JSONL without executing the checkpoint.
use serde_json::{json, Value};
use std::{env, fs};
use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};

fn i(v: &Value) -> i32 {
    i32::try_from(v.as_i64().unwrap()).unwrap()
}
fn vec32(v: &Value) -> Vec<i32> {
    v.as_array().unwrap().iter().map(i).collect()
}
fn dot(a: &[i32], b: &[i32]) -> i128 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum()
}
fn diff(a: &[i32], b: &[i32]) -> Vec<i32> {
    a.iter().zip(b).map(|(&x, &y)| x - y).collect()
}
fn sum(a: &[i32], b: &[i32]) -> Vec<i32> {
    a.iter().zip(b).map(|(&x, &y)| x + y).collect()
}
fn rms(a: &[i32], b: &[i32]) -> f64 {
    assert_eq!(a.len(), b.len());
    (a.iter()
        .zip(b)
        .map(|(&x, &y)| {
            let d = f64::from(x) - f64::from(y);
            d * d
        })
        .sum::<f64>()
        / a.len() as f64)
        .sqrt()
}
fn coords(r: &Value, field: &str, layer: usize) -> Vec<i32> {
    if field.ends_with("_carry") {
        vec32(&r[field][layer])
    } else {
        vec32(&r[field])
    }
}
fn get<'a>(rows: &'a [Value], a: usize, sw: bool, rev: bool, side: usize) -> &'a Value {
    let matched = rows
        .iter()
        .filter(|r| {
            r["article"] == a && r["swap"] == sw && r["reverse"] == rev && r["side"] == side
        })
        .collect::<Vec<_>>();
    assert_eq!(matched.len(), 1);
    matched[0]
}
fn near(x: f64, y: f64) {
    assert!(
        (x - y).abs() <= 1e-9 * x.abs().max(1.0),
        "metric changed: {x} != {y}"
    );
}
fn score(q: &[i32], k: &[i32]) -> i32 {
    let qq: &[i32; KV_KEY_DIM] = q.try_into().unwrap();
    let kk: &[i32; KV_KEY_DIM] = k.try_into().unwrap();
    kv_score(qq, kk)
}
fn run() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 2, "audit EVIDENCE.jsonl");
    let content = fs::read_to_string(&args[1]).unwrap();
    let all = content
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    let selected = |stage: &str| {
        all.iter()
            .filter(|v| v["stage"] == stage)
            .collect::<Vec<_>>()
    };
    let seal = selected("seal");
    let summary = selected("summary");
    let rows = selected("row").into_iter().cloned().collect::<Vec<_>>();
    let pairs = selected("paired_election");
    let boundaries = selected("boundary_summary");
    assert_eq!(
        (
            seal.len(),
            summary.len(),
            rows.len(),
            pairs.len(),
            boundaries.len()
        ),
        (1, 1, 24, 12, 29)
    );
    assert_eq!(
        seal[0]["model_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seal[0]["tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(seal[0]["no_training"], true);
    assert_eq!(seal[0]["sealed_s21_test_opened"], false);
    let mut ratios = Vec::new();
    let mut oriented = 0;
    let mut first = 0;
    let mut reciprocal = 0;
    let mut score_checks = 0;
    let mut provenance = 0;
    for &a in &[1, 4, 5] {
        for sw in [false, true] {
            for rev in [false, true] {
                let x = get(&rows, a, sw, rev, 0);
                let y = get(&rows, a, sw, rev, 1);
                for (side, r) in [(0, x), (1, y)] {
                    assert_eq!(
                        vec32(r.get(format!("actor_key_side{side}")).unwrap()),
                        vec32(&r["writer_key"])
                    );
                    provenance += 1;
                    let q = vec32(&r["final_query"]);
                    for j in 0..2 {
                        let k = vec32(r.get(format!("actor_key_side{j}")).unwrap());
                        assert_eq!(score(&q, &k), i(&r["native_scores"][j]));
                        score_checks += 1;
                    }
                }
                for j in 0..2 {
                    assert_eq!(
                        x.get(format!("actor_key_side{j}")),
                        y.get(format!("actor_key_side{j}"))
                    );
                }
                assert_eq!(x["source_steps"], y["source_steps"]);
                let q0 = vec32(&x["final_query"]);
                let q1 = vec32(&y["final_query"]);
                let k0 = vec32(&x["actor_key_side0"]);
                let k1 = vec32(&x["actor_key_side1"]);
                let d = dot(&diff(&q0, &q1), &diff(&k0, &k1));
                let b = dot(&sum(&q0, &q1), &diff(&k0, &k1));
                oriented += usize::from(d > 0);
                ratios.push(if b == 0 {
                    f64::INFINITY
                } else {
                    (d as f64 / b as f64).abs()
                });
                let f = if x["source_steps"][0].as_u64().unwrap()
                    < x["source_steps"][1].as_u64().unwrap()
                {
                    0
                } else {
                    1
                };
                for r in [x, y] {
                    first += usize::from(i(&r["native_scores"][f]) > i(&r["native_scores"][1 - f]));
                }
                let rec = i(&x["native_scores"][0]) > i(&x["native_scores"][1])
                    && i(&y["native_scores"][1]) > i(&y["native_scores"][0]);
                reciprocal += usize::from(rec);
                let p = pairs
                    .iter()
                    .find(|p| p["article"] == a && p["swap"] == sw && p["reverse"] == rev)
                    .unwrap();
                assert_eq!(p["reciprocal"], rec);
                assert_eq!(p["identity_contrast_key_dot"], d.to_string());
            }
        }
    }
    let mut distance_checks = 0;
    for b in boundaries {
        let name = b["boundary"].as_str().unwrap();
        let layer = b["layer"].as_u64().unwrap() as usize;
        let mut between = Vec::new();
        let mut within = Vec::new();
        for &a in &[1, 4, 5] {
            for sw in [false, true] {
                for rev in [false, true] {
                    between.push(rms(
                        &coords(get(&rows, a, sw, rev, 0), name, layer),
                        &coords(get(&rows, a, sw, rev, 1), name, layer),
                    ));
                }
                for side in 0..2 {
                    within.push(rms(
                        &coords(get(&rows, a, sw, false, side), name, layer),
                        &coords(get(&rows, a, sw, true, side), name, layer),
                    ));
                }
            }
        }
        for (computed, recorded) in [(&between, &b["between_all"]), (&within, &b["within_all"])] {
            for (x, y) in computed.iter().zip(recorded.as_array().unwrap()) {
                near(*x, y.as_f64().unwrap());
                distance_checks += 1;
            }
        }
        let bm = between.iter().sum::<f64>() / between.len() as f64;
        let wm = within.iter().sum::<f64>() / within.len() as f64;
        near(bm, b["between_identity_rms"].as_f64().unwrap());
        near(wm, b["within_identity_reverse_order_rms"].as_f64().unwrap());
        near(bm / wm, b["between_over_within"].as_f64().unwrap());
    }
    ratios.sort_by(f64::total_cmp);
    let median = (ratios[5] + ratios[6]) / 2.0;
    assert_eq!((first, reciprocal, oriented), (24, 0, 9));
    assert_eq!(summary[0]["physical_first_wins"], first);
    assert_eq!(summary[0]["reciprocal_pairs"], reciprocal);
    assert_eq!(
        summary[0]["correctly_oriented_query_key_contrast"],
        oriented
    );
    println!(
        "{}",
        json!({"schema":"ar002/independent-audit/1","audit":"PASS",
        "rows":24,"paired_queries":12,"native_scores_checked":score_checks,
        "writer_key_provenance_verified":provenance,
        "boundary_distance_cells_verified":distance_checks,
        "physical_first_preferences":first,"reciprocal_pairs":reciprocal,
        "oriented_identity_contrasts":oriented,
        "median_abs_discrimination_to_bias":median,
        "median_discrimination_percent_of_bias":100.0*median,
        "reference_fast_parity_rows":summary[0]["reference_parity_complete_rows"],
        "no_training":true,"s21_test_opened":false})
    );
}
fn main() {
    run()
}
