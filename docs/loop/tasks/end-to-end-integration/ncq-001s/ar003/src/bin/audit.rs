//! Independent AR-003 evidence audit; does not execute the checkpoint or the forward model.
use serde_json::{json, Value};
use std::{env, fs};
use uor_r4_native_vector::butterfly_rotor::{clamp_act, round_shift_q15, Q15_ONE};
fn v32(v: &Value) -> Vec<i32> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|v| i32::try_from(v.as_i64().unwrap()).unwrap())
        .collect()
}
fn get<'a>(rs: &'a [&Value], a: i64, sw: bool, rev: bool, side: i64) -> &'a Value {
    let m = rs
        .iter()
        .filter(|r| {
            r["article"] == a && r["swap"] == sw && r["reverse"] == rev && r["side"] == side
        })
        .collect::<Vec<_>>();
    assert_eq!(m.len(), 1);
    m[0]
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
fn near(x: f64, y: f64) {
    assert!(
        (x - y).abs() <= 1e-10 * x.abs().max(1.0),
        "metric mismatch {x} {y}"
    );
}
fn run() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 2);
    let body = fs::read_to_string(&args[1]).unwrap();
    let lines = body
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .collect::<Vec<_>>();
    let by = |s: &str| lines.iter().filter(|v| v["stage"] == s).collect::<Vec<_>>();
    let seal = by("seal");
    let summary = by("summary");
    let rows = by("row");
    let ops = by("operator_row");
    let pairs = by("paired_election");
    let baseline = by("boundary_summary");
    assert_eq!(
        (
            seal.len(),
            summary.len(),
            rows.len(),
            ops.len(),
            pairs.len(),
            baseline.len()
        ),
        (1, 1, 24, 24, 12, 29)
    );
    assert_eq!(
        seal[0]["model_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seal[0]["tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(summary[0]["reference_parity_complete_rows"], 24);
    assert_eq!(summary[0]["reciprocal_pairs"], 0);
    assert_eq!(summary[0]["physical_first_wins"], 24);
    let stages = [
        "x_in",
        "n1",
        "shared",
        "h_prev",
        "rotated",
        "bound",
        "h_new",
        "observed",
        "x_after_rotor",
        "n2",
        "ffn_sum",
        "pkm_output",
    ];
    let mut gates_checked = 0;
    let mut reconstructed = 0;
    let mut adjacent = 0;
    let mut checks = 0;
    let mut zero_input = 0usize;
    let mut gate_attenuation = vec![Vec::<f64>::new(); 6];
    let mut rotation_ratio = vec![Vec::<f64>::new(); 6];
    let mut summaries = Vec::new();
    for row in &ops {
        let layers = row["layers"].as_array().unwrap();
        assert_eq!(layers.len(), 6);
        for (idx, l) in layers.iter().enumerate() {
            let hp = v32(&l["h_prev"]);
            let r = v32(&l["rotated"]);
            let bv = v32(&l["bound"]);
            let hn = v32(&l["h_new"]);
            let gs = v32(&l["gates"]);
            let x = v32(&l["x_in"]);
            let obs = v32(&l["observed"]);
            let xr = v32(&l["x_after_rotor"]);
            let ff = v32(&l["ffn_sum"]);
            let pkm = v32(&l["pkm_output"]);
            assert_eq!(gs.len() * 4, hp.len());
            for (q, &g) in gs.iter().enumerate() {
                assert!((0..=Q15_ONE).contains(&g));
                gates_checked += 1;
                for c in 0..4 {
                    let j = q * 4 + c;
                    assert_eq!(
                        round_shift_q15(
                            i64::from(Q15_ONE - g) * i64::from(r[j])
                                + i64::from(g) * i64::from(bv[j])
                        ),
                        hn[j]
                    );
                    assert_eq!(clamp_act(x[j] + obs[j]), xr[j]);
                    reconstructed += 1;
                }
            }
            if idx < 5 {
                let xn = v32(&l["x_next"]);
                assert_eq!(xn, v32(&layers[idx + 1]["x_in"]));
                for j in 0..x.len() {
                    assert_eq!(xn[j], clamp_act(xr[j] + ff[j] + pkm[j]));
                    adjacent += 1;
                }
            } else {
                assert!(l["x_next"].is_null());
            }
        }
    }
    for a in [1, 4, 5] {
        for sw in [false, true] {
            for rev in [false, true] {
                let x = get(&ops, a, sw, rev, 0);
                let y = get(&ops, a, sw, rev, 1);
                for layer in 0..6 {
                    let xv = &x["layers"][layer];
                    let yv = &y["layers"][layer];
                    let prev = rms(&v32(&xv["h_prev"]), &v32(&yv["h_prev"]));
                    let rot = rms(&v32(&xv["rotated"]), &v32(&yv["rotated"]));
                    let mixed = rms(&v32(&xv["h_new"]), &v32(&yv["h_new"]));
                    if prev > 0.0 {
                        rotation_ratio[layer].push(rot / prev);
                    } else {
                        zero_input += 1;
                    }
                    if rot > 0.0 {
                        gate_attenuation[layer].push(mixed / rot);
                    }
                }
            }
        }
    }
    for layer in 0..6 {
        let avg = |vs: &[f64]| vs.iter().sum::<f64>() / vs.len() as f64;
        println!(
            "{}",
            json!({"stage":"contrast_transport","layer":layer,
    "mean_rotated_over_previous_pair_distance":avg(&rotation_ratio[layer]),
    "mean_mixed_over_rotated_pair_distance":avg(&gate_attenuation[layer]),
    "n_rotation_nonzero":rotation_ratio[layer].len(),
    "n_gated_nonzero":gate_attenuation[layer].len()})
        );
    }
    for stage in stages {
        for layer in 0..6 {
            let mut bet = Vec::new();
            let mut within = Vec::new();
            for a in [1, 4, 5] {
                for sw in [false, true] {
                    for rev in [false, true] {
                        let x = get(&ops, a, sw, rev, 0);
                        let y = get(&ops, a, sw, rev, 1);
                        bet.push(rms(
                            &v32(&x["layers"][layer][stage]),
                            &v32(&y["layers"][layer][stage]),
                        ));
                    }
                    for side in [0, 1] {
                        let x = get(&ops, a, sw, false, side);
                        let y = get(&ops, a, sw, true, side);
                        within.push(rms(
                            &v32(&x["layers"][layer][stage]),
                            &v32(&y["layers"][layer][stage]),
                        ));
                    }
                }
            }
            assert_eq!((bet.len(), within.len()), (12, 12));
            let b = bet.iter().sum::<f64>() / 12.0;
            let w = within.iter().sum::<f64>() / 12.0;
            let ratio = if w > 0.0 { Some(b / w) } else { None };
            if stage == "h_new" {
                let record = baseline
                    .iter()
                    .find(|v| v["boundary"] == "final_carry" && v["layer"] == layer)
                    .unwrap();
                near(b, record["between_identity_rms"].as_f64().unwrap());
                near(
                    w,
                    record["within_identity_reverse_order_rms"]
                        .as_f64()
                        .unwrap(),
                );
                checks += 1;
            }
            summaries.push(
                json!({"stage":"operator_summary","operator":stage,"layer":layer,
   "between_identity_rms":b,"within_order_rms":w,"between_over_within":ratio}),
            );
        }
    }
    for v in summaries {
        println!("{}", v);
    }
    println!(
        "{}",
        json!({"stage":"audit","schema":"ar003/independent-rust/1","result":"PASS",
 "records":lines.len(),"traces":ops.len(),"operator_summaries":stages.len()*6,
 "gate_values_checked":gates_checked,"quaternion_coordinates_reconstructed":reconstructed,
 "layer_transitions_checked":adjacent,"baseline_final_carry_checks":checks,
 "reference_fast_parity_prompt_count":24,"zero_previous_contrast_cases":zero_input,"checkpoint_written":false,"s21_test_opened":false})
    );
}
fn main() {
    run()
}
