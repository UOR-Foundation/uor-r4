//! AR-002: frozen, untrained-in-this-unit native distinction-transport diagnostic.
//! All floating calculations below are offline distance summaries, never serving operators.
#![recursion_limit = "512"]
mod roster;
use roster::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const ARTICLES_USED: [usize; 3] = [1, 4, 5];

fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn tokens(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&v| u16::try_from(v).unwrap())
        .collect()
}
fn unique(h: &[u16], n: &[u16]) -> usize {
    let v = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, w)| (w == n).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(v.len(), 1, "not unique: replay span");
    v[0]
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
fn dot(a: &[i32], b: &[i32]) -> i128 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum()
}
fn cosine(a: &[i32], b: &[i32]) -> Option<f64> {
    let an = dot(a, a);
    let bn = dot(b, b);
    if an == 0 || bn == 0 {
        None
    } else {
        Some(dot(a, b) as f64 / ((an as f64 * bn as f64).sqrt()))
    }
}
#[derive(Clone)]
struct Trace {
    article: usize,
    swap: bool,
    reverse: bool,
    side: usize,
    writer_carry: Vec<Vec<i32>>,
    pre_value_carry: Vec<Vec<i32>>,
    query_actor_carry: Vec<Vec<i32>>,
    final_carry: Vec<Vec<i32>>,
    writer_key: Vec<i32>,
    query_actor: Vec<i32>,
    final_query: Vec<i32>,
    final_reader_n: Vec<i32>,
    hidden_coarse: Vec<i32>,
    hidden_fine: Vec<i32>,
    actor_keys: [Vec<i32>; 2],
    actor_steps: [usize; 2],
    score: [i32; 2],
    positive: [bool; 2],
    predicted: u16,
    expected: u16,
}
fn run_row(
    model: &ButterflyV4Model,
    prep: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    article: usize,
    swap: bool,
    reverse: bool,
    side: usize,
    reference: bool,
) -> Trace {
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = proto.bind(tok).unwrap();
    let message = text(article, side, reverse, swap);
    let enc = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: &message,
    }]);
    assert_eq!(enc.special_token_occurrences, 0);
    let ids = enc
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let source = tokens(tok, &format!(" {}", passage(article, reverse, swap)));
    let source_end = 4 + source.len();
    assert_eq!(&ids[4..source_end], source);
    let actor = tokens(tok, &format!(" {}", ACTORS[2 * article + side]));
    assert!(actor.len() >= 2);
    let source_actor_end = 4 + unique(&ids[4..source_end], &actor) + actor.len();
    let query_actor_end = source_end + unique(&ids[source_end..], &actor) + actor.len();
    let steps: [usize; 2] = std::array::from_fn(|j| {
        let value = tokens(
            tok,
            &format!(" {}", VALUES[2 * article + (j ^ usize::from(swap))]),
        );
        assert_eq!(value.len(), 1);
        4 + unique(&ids[4..source_end], &value)
    });
    assert_ne!(steps[0], steps[1]);
    assert!(source_actor_end < steps[side]);
    let mut s = prep.new_session();
    // For AR-003 every final query-position forward is traced on a cloned,
    // unmodified original reference session. Full per-token reference parity
    // is retained for the preregistered first row.
    let mut reference_session = Some(model.new_session());
    let mut writer_carry = None;
    let mut pre_value_carry = None;
    let mut writer_key = None;
    let mut query_actor_carry = None;
    let mut query_actor = None;
    let mut prediction = 0u16;
    for (i, &id) in ids.iter().enumerate() {
        // Read the actual cached operator values on a cloned reference
        // state immediately before the last token, never affecting inference.
        if i + 1 == ids.len() {
            let r = reference_session.as_ref().unwrap();
            let before = r.clone();
            let snapshot = model.research_operator_trace(id, r).unwrap();
            assert_eq!(*r, before, "trace mutated reference session");
            assert_eq!(snapshot.layers.len(), model.cfg.layers);
            let fields = snapshot
                .layers
                .iter()
                .map(|l| {
                    json!({"x_in": l.x_in, "n1": l.n1, "shared": l.shared,
                "h_prev": l.h_prev, "rotated": l.rotated,
                "bound": l.bound, "gates": l.gates, "h_new": l.h_new,
                "observed": l.observed, "x_after_rotor": l.x_after_rotor,
                "n2": l.n2, "ffn_sum": l.ffn_sum, "pkm_output": l.pkm_output,
                "x_next": l.x_next})
                })
                .collect::<Vec<_>>();
            println!(
                "{}",
                json!({"stage":"operator_row","article":article,
                "swap":swap,"reverse":reverse,"side":side,
                "layers":fields,"token":id,"trace_nondestructive":true,
                "reference_parity_required":true})
            );
        }
        prediction = prep.step_greedy(id, &mut s).unwrap();
        if let Some(r) = &mut reference_session {
            let out = model.step(id, r).unwrap();
            assert_eq!(out.greedy_token, prediction, "native reference/fast token");
            assert_eq!(
                out.hidden_coarse_q15,
                s.last_hidden_coarse_q15(),
                "coarse hidden parity"
            );
            assert_eq!(
                out.hidden_fine_q15,
                s.last_hidden_fine_q15(),
                "fine hidden parity"
            );
            assert_eq!(r.carry, s.carry, "carry parity");
            assert_eq!(r.kv_mem, s.kv_mem, "memory parity");
        }
        if i + 1 == source_actor_end {
            writer_carry = Some(s.carry.clone());
        }
        if i + 1 == steps[side] {
            pre_value_carry = Some(s.carry.clone());
            writer_key = Some(s.kv_last.as_ref().unwrap().c_out[..KV_KEY_DIM].to_vec());
        }
        if i + 1 == query_actor_end {
            query_actor_carry = Some(s.carry.clone());
            query_actor = Some(s.kv_last.as_ref().unwrap().q_out[..KV_KEY_DIM].to_vec());
        }
    }
    let cache = s.kv_last.as_ref().unwrap();
    let q = cache.q_out[..KV_KEY_DIM].to_vec();
    let mut ks = [Vec::new(), Vec::new()];
    let mut scores = [0i32; 2];
    let mut positive = [false; 2];
    for j in 0..2 {
        let e = (s.kv_mem.start..s.kv_mem.keys.len())
            .find(|&e| s.kv_mem.entry_step[e] == steps[j])
            .expect("physical key");
        ks[j] = s.kv_mem.keys[e].to_vec();
        let qq: &[i32; KV_KEY_DIM] = q.as_slice().try_into().unwrap();
        scores[j] = kv_score(qq, &s.kv_mem.keys[e]);
        positive[j] = cache
            .picked
            .iter()
            .zip(&cache.p)
            .any(|(&v, &p)| v == e && p > 0);
    }
    assert_eq!(
        writer_key.as_ref().unwrap(),
        &ks[side],
        "previous-state key provenance"
    );
    let value = tokens(
        tok,
        &format!(" {}", VALUES[2 * article + (side ^ usize::from(swap))]),
    );
    let t = Trace {
        article,
        swap,
        reverse,
        side,
        writer_carry: writer_carry.unwrap(),
        pre_value_carry: pre_value_carry.unwrap(),
        query_actor_carry: query_actor_carry.unwrap(),
        final_carry: s.carry.clone(),
        writer_key: writer_key.unwrap(),
        query_actor: query_actor.unwrap(),
        final_query: q,
        final_reader_n: cache.n.clone(),
        hidden_coarse: s.last_hidden_coarse_q15().to_vec(),
        hidden_fine: s.last_hidden_fine_q15().to_vec(),
        actor_keys: ks,
        actor_steps: steps,
        score: scores,
        positive,
        predicted: prediction,
        expected: value[0],
    };
    println!(
        "{}",
        json!({"stage":"row","article":article,"swap":swap,
        "reverse":reverse,"side":side,"prefix_sha256":sha(&ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
        "writer_carry":t.writer_carry,"pre_value_carry":t.pre_value_carry,
        "query_actor_carry":t.query_actor_carry,"final_carry":t.final_carry,
        "writer_key":t.writer_key,"query_actor":t.query_actor,
        "final_query":t.final_query,"final_reader_n":t.final_reader_n,
        "hidden_coarse":t.hidden_coarse,"hidden_fine":t.hidden_fine,
        "actor_key_side0":t.actor_keys[0],"actor_key_side1":t.actor_keys[1],
        "source_steps":steps,"native_scores":scores,"native_sparse_positive":positive,
        "predicted":prediction,"expected":t.expected,"parity_checked":reference})
    );
    t
}
fn vector<'a>(t: &'a Trace, boundary: &str, layer: usize) -> &'a [i32] {
    match boundary {
        "writer_carry" => &t.writer_carry[layer],
        "pre_value_carry" => &t.pre_value_carry[layer],
        "query_actor_carry" => &t.query_actor_carry[layer],
        "final_carry" => &t.final_carry[layer],
        "query_actor" => &t.query_actor,
        "final_query" => &t.final_query,
        "final_reader_n" => &t.final_reader_n,
        "hidden_coarse" => &t.hidden_coarse,
        "hidden_fine" => &t.hidden_fine,
        _ => panic!("unknown boundary"),
    }
}
fn get(traces: &[Trace], article: usize, swap: bool, reverse: bool, side: usize) -> &Trace {
    traces
        .iter()
        .find(|t| t.article == article && t.swap == swap && t.reverse == reverse && t.side == side)
        .unwrap()
}
fn avg(a: &[f64]) -> f64 {
    a.iter().sum::<f64>() / a.len() as f64
}
fn run() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "ar003 FROZEN_MODEL TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&mb), MODEL);
    assert_eq!(sha(&tb), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&model.to_bytes()), MODEL, "roundtrip");
    assert!(model.kv.is_some(), "frozen KV");
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar003/operator-transport/1",
        "model_sha256":MODEL,"tokenizer_sha256":TOKENIZER,"checkpoint_written":false,
        "native_research_only":true,"sealed_s21_test_opened":false,
        "heldout_articles_exposed":ARTICLES_USED,"n_rows":24,
        "full_reference_parity_every_row":true,
        "no_training":true,"no_serving_change":true})
    );
    let mut traces = Vec::new();
    for &article in &ARTICLES_USED {
        for swap in [false, true] {
            for reverse in [false, true] {
                for side in 0..2 {
                    let reference = true;
                    traces.push(run_row(
                        &model, &prep, &tok, article, swap, reverse, side, reference,
                    ));
                }
            }
        }
    }
    assert_eq!(traces.len(), 24);
    let mut reciprocal = 0;
    let mut oriented = 0;
    let mut first = 0;
    let mut correct_first = 0;
    let mut correct_second = 0;
    for &a in &ARTICLES_USED {
        for sw in [false, true] {
            for rev in [false, true] {
                let x = get(&traces, a, sw, rev, 0);
                let y = get(&traces, a, sw, rev, 1);
                assert_eq!(x.actor_keys, y.actor_keys, "fixed same-passage actor keys");
                assert_eq!(x.actor_steps, y.actor_steps);
                let dq = x
                    .final_query
                    .iter()
                    .zip(&y.final_query)
                    .map(|(&v, &w)| v - w)
                    .collect::<Vec<_>>();
                let dk = x.actor_keys[0]
                    .iter()
                    .zip(&x.actor_keys[1])
                    .map(|(&v, &w)| v - w)
                    .collect::<Vec<_>>();
                let angle = cosine(&dq, &dk);
                if dot(&dq, &dk) > 0 {
                    oriented += 1;
                }
                let success = x.score[0] > x.score[1] && y.score[1] > y.score[0];
                reciprocal += usize::from(success);
                let first_side = if x.actor_steps[0] < x.actor_steps[1] {
                    0
                } else {
                    1
                };
                first += usize::from(x.score[first_side] > x.score[1 - first_side]);
                first += usize::from(y.score[first_side] > y.score[1 - first_side]);
                let (fs, ss) = if first_side == 0 { (x, y) } else { (y, x) };
                correct_first += usize::from(fs.predicted == fs.expected);
                correct_second += usize::from(ss.predicted == ss.expected);
                println!(
                    "{}",
                    json!({"stage":"paired_election","article":a,"swap":sw,"reverse":rev,
          "identity_contrast_key_cosine":angle,"identity_contrast_key_dot":dot(&dq,&dk).to_string(),
          "native_scores_side0":x.score,"native_scores_side1":y.score,
          "reciprocal":success,"first_physical_side":first_side,
          "first_correct":fs.predicted==fs.expected,"second_correct":ss.predicted==ss.expected})
                );
            }
        }
    }
    let mut boundaries = vec![
        "writer_carry",
        "pre_value_carry",
        "query_actor_carry",
        "final_carry",
        "query_actor",
        "final_query",
        "final_reader_n",
        "hidden_coarse",
        "hidden_fine",
    ];
    for boundary in boundaries.drain(..) {
        let layer_count = if boundary.ends_with("_carry") {
            model.cfg.layers
        } else {
            1
        };
        for layer in 0..layer_count {
            let mut between = Vec::new();
            let mut within = Vec::new();
            for &a in &ARTICLES_USED {
                for sw in [false, true] {
                    for rev in [false, true] {
                        between.push(rms(
                            vector(get(&traces, a, sw, rev, 0), boundary, layer),
                            vector(get(&traces, a, sw, rev, 1), boundary, layer),
                        ));
                    }
                    for side in 0..2 {
                        within.push(rms(
                            vector(get(&traces, a, sw, false, side), boundary, layer),
                            vector(get(&traces, a, sw, true, side), boundary, layer),
                        ));
                    }
                }
            }
            assert_eq!((between.len(), within.len()), (12, 12));
            let b = avg(&between);
            let w = avg(&within);
            println!(
                "{}",
                json!({"stage":"boundary_summary","boundary":boundary,"layer":layer,
                "between_identity_rms":b,"within_identity_reverse_order_rms":w,
                "between_over_within":if w>0.0 {Some(b/w)} else {None},
                "between_all":between,"within_all":within,
                "n_between":12,"n_within":12})
            );
        }
    }
    println!(
        "{}",
        json!({"stage":"summary","rows":traces.len(),"pairs":12,
        "reciprocal_pairs":reciprocal,"correctly_oriented_query_key_contrast":oriented,
        "physical_first_wins":first,"physical_first_checks":24,
        "correct_first_source_answers":correct_first,"correct_second_source_answers":correct_second,
        "reference_parity_complete_rows":24,"s21_test_opened":false})
    );
}
fn main() {
    run()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry_distance_does_not_imply_source_accessibility() {
        let q_a = [100, 0];
        let q_b = [99, 50];
        let k_a = [100, 0];
        let k_b = [0, 0];
        assert!(rms(&q_a, &q_b) > 0.0);
        assert!(
            dot(
                &q_a.iter().zip(&q_b).map(|(a, b)| a - b).collect::<Vec<_>>(),
                &k_a.iter().zip(&k_b).map(|(a, b)| a - b).collect::<Vec<_>>()
            ) > 0
        );
        assert!(dot(&q_a, &k_a) > dot(&q_a, &k_b));
        assert!(dot(&q_b, &k_a) > dot(&q_b, &k_b));
    }
    #[test]
    fn diagnostic_metrics_respect_identical_and_orthogonal_states() {
        assert_eq!(rms(&[12, -8], &[12, -8]), 0.0);
        assert_eq!(cosine(&[1, 0], &[0, 1]), Some(0.0));
        assert_eq!(cosine(&[0, 0], &[1, 0]), None);
    }
}
