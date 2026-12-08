//! AR-009: strict native Q15 quaternion frame law and frozen original WQ/WK equivariance challenge.
//! Research harness only. No optimizer, source-address router or production changes.
#![recursion_limit = "512"]
mod roster;
use roster::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor::{
        quat_conj_q15, quat_mul_q15, unit_quat_from_tangent_q15, ACT_CLAMP, Q15_ONE,
    },
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TRAIN: [usize; 3] = [0, 2, 3];
const I: [i32; 4] = [0, Q15_ONE, 0, 0];
const J: [i32; 4] = [0, 0, Q15_ONE, 0];
#[cfg(test)]
const ID: [i32; 4] = [Q15_ONE, 0, 0, 0];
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

fn sha(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn tokens(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}
fn one(h: &[u16], n: &[u16]) -> usize {
    assert!(!n.is_empty());
    let all = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, w)| (w == n).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(all.len(), 1, "registered physical source span not unique");
    all[0]
}
fn rotate(x: &[i32], g: [i32; 4]) -> Vec<i32> {
    assert!(x.len().is_multiple_of(4), "quaternion lane width");
    let mut out = Vec::with_capacity(x.len());
    for chunk in x.chunks_exact(4) {
        out.extend_from_slice(&quat_mul_q15(g, [chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    out
}
fn key64(x: &[i32]) -> [i32; KV_KEY_DIM] {
    x[..KV_KEY_DIM].try_into().unwrap()
}
fn score(q: &[i32], k: &[i32]) -> i32 {
    kv_score(&key64(q), &key64(k))
}
fn dot(x: &[i32], y: &[i32]) -> i128 {
    assert_eq!(x.len(), y.len());
    x.iter()
        .zip(y)
        .map(|(&a, &b)| i128::from(a) * i128::from(b))
        .sum()
}
fn sqnorm(v: &[i32]) -> i128 {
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
fn maxabs(v: &[i32]) -> i32 {
    v.iter().map(|&x| x.abs()).max().unwrap_or(0)
}
fn bound_score_common_tangent(q: &[i32], k: &[i32], g: [i32; 4]) -> i32 {
    assert_eq!(q.len(), KV_KEY_DIM);
    assert_eq!(k.len(), KV_KEY_DIM);
    let unit_sq = sqnorm(&g) as f64 / f64::from(Q15_ONE).powi(2);
    let mut dot_bound = 0.0;
    for (a, b) in q.chunks_exact(4).zip(k.chunks_exact(4)) {
        let an = (a.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>()).sqrt();
        let bn = (b.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>()).sqrt();
        // Each Q15 product lane error <= 1/2; Euclidean four-coordinate rounding <= 1.
        // Nonclipped Hamilton multiplication has squared norm scale u.u / 2^30.
        dot_bound += (unit_sq - 1.0).abs() * an * bn + unit_sq.sqrt() * (an + bn) + 1.0;
    }
    (dot_bound / f64::from(1 << 18)).ceil() as i32 + 2
}
#[derive(Clone)]
struct Fixture {
    article: usize,
    sw: bool,
    rev: bool,
    actor: usize,
    expected: u16,
    ids: Vec<u16>,
    steps: [usize; 2],
    source_ids: [u16; 2],
    source_end: usize,
}
fn fixture(tok: &ByteBpeTokenizer, article: usize, sw: bool, rev: bool, actor: usize) -> Fixture {
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let body = text(article, actor, rev, sw);
    let enc = proto.bind(tok).unwrap().encode_assistant_prefix(&[Message {
        role: "user",
        content: &body,
    }]);
    assert_eq!(enc.special_token_occurrences, 0);
    let ids = enc
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let src = tokens(tok, &format!(" {}", passage(article, rev, sw)));
    let source_end = 4 + src.len();
    assert_eq!(&ids[4..source_end], src);
    let mut source_ids = [0u16; 2];
    let steps = std::array::from_fn(|j| {
        let a = tokens(tok, &format!(" {}", ACTORS[2 * article + j]));
        let v = tokens(
            tok,
            &format!(" {}", VALUES[2 * article + (j ^ usize::from(sw))]),
        );
        assert_eq!(v.len(), 1);
        source_ids[j] = v[0];
        let start = 4 + one(&ids[4..source_end], &a);
        let position = 4 + one(&ids[4..source_end], &v);
        assert!(start + a.len() < position);
        position
    });
    assert_ne!(steps[0], steps[1]);
    let query_actor = tokens(tok, &format!(" {}", ACTORS[2 * article + actor]));
    assert!(source_end + one(&ids[source_end..], &query_actor) + query_actor.len() <= ids.len());
    let expected = tokens(
        tok,
        &format!(" {}", VALUES[2 * article + (actor ^ usize::from(sw))]),
    )[0];
    Fixture {
        article,
        sw,
        rev,
        actor,
        expected,
        ids,
        steps,
        source_ids,
        source_end,
    }
}
#[derive(Default)]
struct Counters {
    cases: usize,
    score_tests: usize,
    q8_exact: usize,
    naive_frame_changed: usize,
    relative_restored: usize,
    tangent_tests: usize,
    tangent_exact: usize,
    tangent_max_error: i32,
    tangent_max_bound: i32,
    wq_noncommuting: usize,
    wk_noncommuting: usize,
    wq_l2: Vec<f64>,
    wk_l2: Vec<f64>,
    wq_max: Vec<i32>,
    wk_max: Vec<i32>,
}
fn case(model: &ButterflyV4Model, p: &ButterflyV4Prepared, f: &Fixture, counts: &mut Counters) {
    let kv = model.kv.as_ref().unwrap();
    let mut fast = p.new_session();
    let full_reference = f.article == 0 && !f.sw && !f.rev && f.actor == 0;
    let mut ref_session = if full_reference {
        Some(model.new_session())
    } else {
        None
    };
    let mut writer_n: [Option<Vec<i32>>; 2] = [None, None];
    let mut writer_k: [Option<Vec<i32>>; 2] = [None, None];
    let mut token_out = 0u16;
    for (i, &input) in f.ids.iter().enumerate() {
        token_out = p.step_greedy(input, &mut fast).unwrap();
        if let Some(r) = &mut ref_session {
            let out = model.step(input, r).unwrap();
            assert_eq!(out.greedy_token, token_out);
            assert_eq!(out.hidden_coarse_q15, fast.last_hidden_coarse_q15());
            assert_eq!(out.hidden_fine_q15, fast.last_hidden_fine_q15());
            assert_eq!(r.carry, fast.carry);
            assert_eq!(r.kv_mem, fast.kv_mem);
        }
        for j in 0..2 {
            if i + 1 == f.steps[j] {
                let cache = fast.kv_last.as_ref().unwrap();
                writer_n[j] = Some(cache.n.clone());
                writer_k[j] = Some(cache.c_out[..KV_KEY_DIM].to_vec());
            }
        }
    }
    let final_cache = fast.kv_last.as_ref().unwrap();
    let q = final_cache.q_out[..KV_KEY_DIM].to_vec();
    let nq = final_cache.n.clone();
    let (fq, _) = kv.wq.forward(&nq).unwrap();
    assert_eq!(
        &fq[..KV_KEY_DIM],
        q.as_slice(),
        "frozen original WQ provenance"
    );
    let mem = &fast.kv_mem;
    let entries: [usize; 2] = std::array::from_fn(|j| {
        (mem.start..mem.keys.len())
            .find(|&e| mem.entry_step[e] == f.steps[j])
            .unwrap()
    });
    let mut keys: [Vec<i32>; 2] = [Vec::new(), Vec::new()];
    for j in 0..2 {
        keys[j] = mem.keys[entries[j]].to_vec();
        assert_eq!(keys[j], writer_k[j].as_ref().unwrap().as_slice());
        let n = writer_n[j].as_ref().unwrap();
        let (wk, _) = kv.wk.forward(n).unwrap();
        assert_eq!(
            &wk[..KV_KEY_DIM],
            keys[j].as_slice(),
            "frozen original WK provenance"
        );
        assert_eq!(
            mem.tokens[entries[j]], f.source_ids[j],
            "physical writer provenance"
        );
    }
    let actual = [score(&q, &keys[0]), score(&q, &keys[1])];
    assert_eq!(actual[0], kv_score(&key64(&q), &mem.keys[entries[0]]));
    assert_eq!(actual[1], kv_score(&key64(&q), &mem.keys[entries[1]]));
    let ix = rotate(&nq, I);
    let (q_g_pre, _) = kv.wq.forward(&ix).unwrap();
    let q_g_after = rotate(&q, I);
    let q_from_before = q_g_pre[..KV_KEY_DIM].to_vec();
    let q_commute = l2(&q_from_before, &q_g_after);
    counts.wq_noncommuting += usize::from(q_from_before != q_g_after);
    counts.wq_l2.push(q_commute);
    counts.wq_max.push(
        q_from_before
            .iter()
            .zip(&q_g_after)
            .map(|(x, y)| (x - y).abs())
            .max()
            .unwrap(),
    );
    let mut key_pre = [Vec::new(), Vec::new()];
    for j in 0..2 {
        let transformed_input = rotate(writer_n[j].as_ref().unwrap(), I);
        let (wkg, _) = kv.wk.forward(&transformed_input).unwrap();
        key_pre[j] = wkg[..KV_KEY_DIM].to_vec();
        let after = rotate(&keys[j], I);
        counts.wk_noncommuting += usize::from(key_pre[j] != after);
        counts.wk_l2.push(l2(&key_pre[j], &after));
        counts.wk_max.push(
            key_pre[j]
                .iter()
                .zip(&after)
                .map(|(x, y)| (x - y).abs())
                .max()
                .unwrap(),
        );
    }
    println!(
        "{}",
        json!({"stage":"model_row",
       "article":f.article,"swap":f.sw,"reverse":f.rev,"actor":f.actor,
       "source_end":f.source_end,"writer_steps":f.steps,
       "expected":f.expected,"predicted":token_out,
       "input_sha256":sha(&f.ids.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>()),
       "reference_prepared_all_token_parity":full_reference,
       "native_source_scores":actual,
       "native_q64":q,"native_k64":[keys[0],keys[1]],
       "native_reader_n":nq,"native_writer_n0":writer_n[0],
       "native_writer_n1":writer_n[1],
       "wq_i_before_projection":q_from_before,
       "wk_i_before_projection":[key_pre[0],key_pre[1]],
       "wq_commutator_l2":q_commute,"original_model_unchanged":true})
    );
    let qg = rotate(&q, I);
    let rel = quat_mul_q15(I, quat_conj_q15(J));
    let tangent = unit_quat_from_tangent_q15(5000, -11000, 9000);
    for j in 0..2 {
        let k = &keys[j];
        for g in Q8 {
            let a = rotate(&q, g);
            let b = rotate(k, g);
            assert!(maxabs(&a) < ACT_CLAMP && maxabs(&b) < ACT_CLAMP);
            assert_eq!(score(&a, &b), actual[j], "Q8 shared gauge exact score");
            counts.q8_exact += 1;
        }
        let kj = rotate(k, J);
        let untransported = score(&qg, &kj);
        let fully_transported = rotate(&kj, rel);
        let restored = score(&qg, &fully_transported);
        assert_eq!(restored, actual[j], "relative Q8 transport exact score");
        counts.relative_restored += 1;
        counts.naive_frame_changed += usize::from(untransported != actual[j]);
        let tq = rotate(&q, tangent);
        let tk = rotate(k, tangent);
        assert!(
            maxabs(&tq) < ACT_CLAMP && maxabs(&tk) < ACT_CLAMP,
            "no tangent saturation"
        );
        let tangent_score = score(&tq, &tk);
        let difference = (tangent_score - actual[j]).abs();
        let tolerance = bound_score_common_tangent(&q, k, tangent);
        assert!(
            difference <= tolerance,
            "tangent error exceeds safe analytic Q15 bound"
        );
        counts.tangent_tests += 1;
        counts.tangent_exact += usize::from(difference == 0);
        counts.tangent_max_error = counts.tangent_max_error.max(difference);
        counts.tangent_max_bound = counts.tangent_max_bound.max(tolerance);
        counts.score_tests += 1;
        println!(
            "{}",
            json!({"stage":"gauge_score",
           "article":f.article,"swap":f.sw,"reverse":f.rev,"actor":f.actor,
           "source_side":j,"baseline":actual[j],
           "naive_distinct_frame":untransported,
           "relative_transport_restored":restored,
           "tangent_common_score":tangent_score,
           "tangent_error":difference,"tangent_analytic_bound":tolerance,
           "no_clip":true,"eight_exact_Q8_gauges":true})
        );
    }
    counts.cases += 1;
}
fn median(v: &[f64]) -> f64 {
    let mut x = v.to_vec();
    x.sort_by(f64::total_cmp);
    (x[x.len() / 2 - 1] + x[x.len() / 2]) / 2.0
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "AR009 FROZEN_MODEL TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&mb), MODEL);
    assert_eq!(sha(&tb), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&model.to_bytes()), MODEL);
    assert!(model.kv.is_some());
    let p = ButterflyV4Prepared::from_model(&model).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar009/quaternion-frame/1",
        "model_sha256":MODEL,"tokenizer_sha256":TOKENIZER,
        "original_hist_train_articles":TRAIN,"excluded_strict_heldout":[1,4,5,6],
        "sealed_s21_test_opened":false,"model_unchanged":true,
        "runtime_operator_modified":false,"checkpoint_written":false,
        "quaternion_exact_subgroup":"Q8",
        "reader_frame":"i","writer_frame":"j","tangent":[5000,-11000,9000],
        "expected_prompts":24,"expected_source_pairs":48})
    );
    let mut c = Counters::default();
    if let Ok(specific) = env::var("AR009_SINGLE_ROW") {
        assert_eq!(
            specific, "article0_swap0_reverse0_actor0",
            "only the preregistered frozen replay fixture is allowed"
        );
        case(&model, &p, &fixture(&tok, 0, false, false, 0), &mut c);
        assert_eq!(c.cases, 1);
        return;
    }
    for &a in &TRAIN {
        for sw in [false, true] {
            for rev in [false, true] {
                for actor in 0..2 {
                    case(&model, &p, &fixture(&tok, a, sw, rev, actor), &mut c);
                }
            }
        }
    }
    assert_eq!(c.cases, 24);
    assert_eq!(c.score_tests, 48);
    assert_eq!(c.q8_exact, 24 * 2 * 8);
    assert_eq!(c.relative_restored, 48);
    assert!(
        c.naive_frame_changed > 0,
        "independent frames negative control must be active"
    );
    assert!(
        c.wq_noncommuting > 0 && c.wk_noncommuting > 0,
        "native WQ/WK must be challenged"
    );
    assert_eq!(sha(&model.to_bytes()), MODEL, "model must remain unchanged");
    println!(
        "{}",
        json!({"stage":"summary","n_original_prompts":c.cases,
       "n_original_native_source_scores":c.score_tests,"exact_q8_common_gauge_tests":c.q8_exact,
       "exact_relative_transport_restorations":c.relative_restored,
       "naive_different_frame_score_changes":c.naive_frame_changed,
       "tangent_common_frame_samples":c.tangent_tests,
       "tangent_exact_score_matches":c.tangent_exact,
       "tangent_max_score_error":c.tangent_max_error,
       "tangent_max_conservative_bound":c.tangent_max_bound,
       "wq_native_commutator_nonzero":c.wq_noncommuting,
       "wk_native_commutator_nonzero":c.wk_noncommuting,
       "wq_median_l2":median(&c.wq_l2),"wk_median_l2":median(&c.wk_l2),
       "wq_max_coord_abs_difference":c.wq_max.into_iter().max().unwrap(),
       "wk_max_coord_abs_difference":c.wk_max.into_iter().max().unwrap(),
       "no_optimization":true,"model_sha256":MODEL,
       "strict_heldout_not_opened":true})
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn q8_exact_group_law() {
        let a = [123, -456, 789, 1234];
        let b = [-400, 350, 210, 17];
        for g in Q8 {
            assert_eq!(sqnorm(&rotate(&a, g)), sqnorm(&a));
            assert_eq!(dot(&rotate(&a, g), &rotate(&b, g)), dot(&a, &b));
            assert_eq!(rotate(&rotate(&a, g), quat_conj_q15(g)), a);
        }
        // Full discrete group table: closure, composition and relative
        // transport must hold for all 8x8 known gauge-frame combinations.
        for q_frame in Q8 {
            for k_frame in Q8 {
                let relative = quat_mul_q15(q_frame, quat_conj_q15(k_frame));
                assert!(Q8.contains(&relative), "Q8 subgroup must be closed");
                assert_eq!(
                    rotate(&rotate(&a, k_frame), relative),
                    rotate(&a, q_frame),
                    "asymmetric transport must reconstruct the query frame"
                );
                assert_eq!(
                    dot(
                        &rotate(&b, q_frame),
                        &rotate(&rotate(&a, k_frame), relative)
                    ),
                    dot(&a, &b)
                );
            }
        }
        let rel = quat_mul_q15(I, quat_conj_q15(J));
        assert_eq!(rotate(&rotate(&a, J), rel), rotate(&a, I));
        assert_eq!(quat_mul_q15(I, quat_conj_q15(I)), ID);
    }
    #[test]
    fn analytic_bound_and_negative_control() {
        let g = unit_quat_from_tangent_q15(5000, -11000, 9000);
        let q = vec![2000i32; 64];
        let k = (0..64).map(|i| i as i32 - 20).collect::<Vec<_>>();
        let v = score(&q, &k);
        let after = score(&rotate(&q, g), &rotate(&k, g));
        assert!((after - v).abs() <= bound_score_common_tangent(&q, &k, g));
        assert_ne!(score(&rotate(&q, I), &rotate(&k, J)), v);
    }
}
