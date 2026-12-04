//! AR-006: exact original native writer-predecessor state-component intervention.
//! All interventions run solely on copied reference sessions. No learned or serving changes.
#![recursion_limit = "512"]
mod roster;
use roster::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared, ButterflyV4Session},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const ARTICLES_USED: [usize; 3] = [1, 4, 5];
const MODES: [&str; 3] = ["sham", "zero_carry", "reordered_same_step_carry"];

fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn tok(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}
fn one(h: &[u16], n: &[u16]) -> usize {
    assert!(!n.is_empty());
    let found = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, x)| (x == n).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "source span is not unique");
    found[0]
}
fn norm(x: &[i32]) -> i128 {
    x.iter().map(|&v| i128::from(v) * i128::from(v)).sum()
}
fn dot(x: &[i32], y: &[i32]) -> i128 {
    assert_eq!(x.len(), y.len());
    x.iter()
        .zip(y)
        .map(|(&a, &b)| i128::from(a) * i128::from(b))
        .sum()
}
fn cosine(x: &[i32], y: &[i32]) -> Option<f64> {
    let a = norm(x) as f64;
    let b = norm(y) as f64;
    if a == 0.0 || b == 0.0 {
        None
    } else {
        Some(dot(x, y) as f64 / (a * b).sqrt())
    }
}
fn l2(x: &[i32], y: &[i32]) -> f64 {
    assert_eq!(x.len(), y.len());
    x.iter()
        .zip(y)
        .map(|(&a, &b)| {
            let diff = f64::from(a) - f64::from(b);
            diff * diff
        })
        .sum::<f64>()
        .sqrt()
}
#[derive(Clone)]
struct Fixture {
    article: usize,
    swap: bool,
    reverse: bool,
    side: usize,
    ids: Vec<u16>,
    steps: [usize; 2],
    source_ids: [u16; 2],
    target: u16,
    source_end: usize,
}
fn frame(t: &ByteBpeTokenizer, article: usize, swap: bool, reverse: bool, side: usize) -> Fixture {
    let proto = DialogueProtocol::literal_roles_v2(t).unwrap();
    let content = text(article, side, reverse, swap);
    let encoding = proto.bind(t).unwrap().encode_assistant_prefix(&[Message {
        role: "user",
        content: &content,
    }]);
    assert_eq!(encoding.special_token_occurrences, 0);
    let ids = encoding
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let passage = tok(t, &format!(" {}", passage(article, reverse, swap)));
    let source_end = 4 + passage.len();
    assert_eq!(&ids[4..source_end], passage);
    let mut source_ids = [0u16; 2];
    let steps = std::array::from_fn(|j| {
        let name = tok(t, &format!(" {}", ACTORS[2 * article + j]));
        let value = tok(
            t,
            &format!(" {}", VALUES[2 * article + (j ^ usize::from(swap))]),
        );
        assert_eq!(value.len(), 1);
        let actor = 4 + one(&ids[4..source_end], &name);
        let val = 4 + one(&ids[4..source_end], &value);
        assert!(actor + name.len() < val);
        assert!(val > 0);
        source_ids[j] = value[0];
        val
    });
    assert_ne!(steps[0], steps[1]);
    let target = source_ids[side];
    Fixture {
        article,
        swap,
        reverse,
        side,
        ids,
        steps,
        source_ids,
        target,
        source_end,
    }
}
fn before_tokens(model: &ButterflyV4Model, ids: &[u16]) -> Vec<ButterflyV4Session> {
    let mut s = model.new_session();
    let mut states = Vec::with_capacity(ids.len());
    for &id in ids {
        states.push(s.clone()); // state BEFORE the token at this index
        model.step(id, &mut s).unwrap();
    }
    states
}
#[derive(Clone)]
struct ResultRow {
    article: usize,
    swap: bool,
    reverse: bool,
    side: usize,
    source_side: usize,
    mode: usize,
    key: [Vec<i32>; 2],
    q: Vec<i32>,
    scores: [i32; 2],
    predicted: u16,
    expected: u16,
    first_side: usize,
    positive: [bool; 2],
}
fn evaluate(
    model: &ButterflyV4Model,
    f: &Fixture,
    source_side: usize,
    mode: usize,
    baseline_states: &[ButterflyV4Session],
    donor_states: &[ButterflyV4Session],
    baseline_keys: &[Vec<i32>; 2],
    baseline_scores: [i32; 2],
    baseline_q: &[i32],
    baseline_pred: u16,
) -> ResultRow {
    assert!(source_side < 2 && mode < MODES.len());
    let writer_index = f.steps[source_side] - 1;
    assert!(writer_index + 1 < f.source_end);
    assert_eq!(baseline_states.len(), f.ids.len());
    assert_eq!(donor_states.len(), f.ids.len());
    let baseline_at_write = &baseline_states[writer_index];
    let donor = &donor_states[writer_index];
    let mut session = baseline_at_write.clone();
    let carry_before = session.carry.clone();
    let unchanged_shift = session.shift_hist.clone();
    let unchanged_kv = session.kv_mem.clone();
    let unchanged_lookback = session.lookback.clone();
    match mode {
        0 => {}
        1 => {
            for layer in &mut session.carry {
                layer.fill(0);
            }
        }
        2 => {
            session.carry.clone_from(&donor.carry);
        }
        _ => unreachable!(),
    }
    assert_eq!(session.shift_hist, unchanged_shift);
    assert_eq!(session.kv_mem, unchanged_kv);
    assert_eq!(session.lookback, unchanged_lookback);
    let carry_changed = session.carry != carry_before;
    let mut source_keys = [None::<Vec<i32>>, None::<Vec<i32>>];
    // The physical value source key is written in KV memory by the actual
    // unmodified key-projection operator at the token BEFORE the value.
    // Re-execute the genuine native reference from the intervention cut.
    for i in writer_index..f.ids.len() - 1 {
        let id = f.ids[i];
        model.step(id, &mut session).unwrap();
        for j in 0..2 {
            if i == f.steps[j] {
                let entry = (session.kv_mem.start..session.kv_mem.keys.len())
                    .find(|&e| session.kv_mem.entry_step[e] == f.steps[j])
                    .unwrap();
                source_keys[j] = Some(session.kv_mem.keys[entry].to_vec());
            }
        }
    }
    // For source value steps preceding the intervention, their original
    // entries are already preserved in the cloned immutable KV memory.
    for (j, key) in source_keys.iter_mut().enumerate() {
        if key.is_none() {
            let entry = (session.kv_mem.start..session.kv_mem.keys.len())
                .find(|&e| session.kv_mem.entry_step[e] == f.steps[j])
                .unwrap();
            *key = Some(session.kv_mem.keys[entry].to_vec());
        }
    }
    let last = *f.ids.last().unwrap();
    let final_cut = model
        .research_gate_counterfactual(last, &session, 0, 0)
        .unwrap();
    let query = final_cut.query_head0.to_vec();
    let entries: [usize; 2] = std::array::from_fn(|j| {
        (session.kv_mem.start..session.kv_mem.keys.len())
            .find(|&e| session.kv_mem.entry_step[e] == f.steps[j])
            .unwrap()
    });
    let keys: [Vec<i32>; 2] = std::array::from_fn(|j| {
        assert_eq!(session.kv_mem.tokens[entries[j]], f.source_ids[j]);
        let key = session.kv_mem.keys[entries[j]].to_vec();
        assert_eq!(key, source_keys[j].as_ref().unwrap().to_vec());
        key
    });
    let scores = std::array::from_fn(|j| {
        let q64: &[i32; KV_KEY_DIM] = query.as_slice().try_into().unwrap();
        let k64: &[i32; KV_KEY_DIM] = keys[j].as_slice().try_into().unwrap();
        let real = kv_score(q64, k64);
        assert_eq!(
            real,
            final_cut
                .head0_scores
                .iter()
                .find(|&&(e, _)| e == entries[j])
                .unwrap()
                .1
        );
        real
    });
    let positive = std::array::from_fn(|j| final_cut.positive_entries.contains(&entries[j]));
    if mode == 0 {
        assert!(!carry_changed);
        assert_eq!(query, baseline_q);
        assert_eq!(keys, *baseline_keys);
        assert_eq!(scores, baseline_scores);
        assert_eq!(final_cut.greedy_token, baseline_pred);
    }
    let first_side = if f.steps[0] < f.steps[1] { 0 } else { 1 };
    let distance = l2(&keys[source_side], &baseline_keys[source_side]);
    let cos = cosine(&keys[source_side], &baseline_keys[source_side]);
    println!(
        "{}",
        json!({"stage":"intervention",
        "article":f.article,"swap":f.swap,"reverse":f.reverse,"side":f.side,
        "source_side":source_side,"mode":MODES[mode],"mode_code":mode,
        "writer_index":writer_index,"writer_value_step":f.steps[source_side],
        "source_end":f.source_end,"prefix_length":f.ids.len(),
        "physical_first_side":first_side,"source_token_ids":f.source_ids,
        "source_steps":f.steps,"target":f.target,"greedy":final_cut.greedy_token,
        "writer_carry_changed":carry_changed,
        "target_source_key_changed":keys[source_side]!=baseline_keys[source_side],
        "source_key_distance_l2":distance,
        "source_key_cosine":cos,
        "source_keys":[keys[0],keys[1]],"query64":query,
        "scores":scores,"positive":positive,
        "native_integer_score":true,"source_address_training":false})
    );
    ResultRow {
        article: f.article,
        swap: f.swap,
        reverse: f.reverse,
        side: f.side,
        source_side,
        mode,
        key: keys,
        q: query,
        scores,
        predicted: final_cut.greedy_token,
        expected: f.target,
        first_side,
        positive,
    }
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "AR006 MODEL TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&mb), MODEL);
    assert_eq!(sha(&tb), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&model.to_bytes()), MODEL);
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar006/native-writer-predecessor/1",
        "model_sha256":MODEL,"tokenizer_sha256":TOKENIZER,
        "s21_test_opened":false,"no_training":true,"checkpoint_written":false,
        "historical_exposed_articles":ARTICLES_USED,"n_prompts":24,
        "registered_modes":MODES,"no_gold_address_in_intervention":true})
    );
    let mut results = Vec::new();
    for article in ARTICLES_USED {
        for swap in [false, true] {
            for reverse in [false, true] {
                for side in 0..2 {
                    let f = frame(&tokenizer, article, swap, reverse, side);
                    let alternate = frame(&tokenizer, article, swap, !reverse, side);
                    // BPE streams use same positions for donor, but different
                    // passage order. If length differs, stop rather than infer
                    // an invalid donor position.
                    assert_eq!(f.ids.len(), alternate.ids.len(), "donor stream length");
                    let donor_states = before_tokens(&model, &alternate.ids);
                    let baseline_states = before_tokens(&model, &f.ids);
                    let mut reference = model.new_session();
                    let mut fast = prep.new_session();
                    let mut expected_keys = [None::<Vec<i32>>, None::<Vec<i32>>];
                    let mut original_pred = 0u16;
                    for (i, &id) in f.ids.iter().enumerate() {
                        original_pred = prep.step_greedy(id, &mut fast).unwrap();
                        let out = model.step(id, &mut reference).unwrap();
                        assert_eq!(out.greedy_token, original_pred);
                        assert_eq!(reference.carry, fast.carry);
                        assert_eq!(reference.kv_mem, fast.kv_mem);
                        assert_eq!(out.hidden_coarse_q15, fast.last_hidden_coarse_q15());
                        assert_eq!(out.hidden_fine_q15, fast.last_hidden_fine_q15());
                        for j in 0..2 {
                            if i + 1 == f.steps[j] {
                                expected_keys[j] = Some(
                                    fast.kv_last.as_ref().unwrap().c_out[..KV_KEY_DIM].to_vec(),
                                );
                            }
                        }
                    }
                    let key = [
                        expected_keys[0].clone().unwrap(),
                        expected_keys[1].clone().unwrap(),
                    ];
                    let q = fast.kv_last.as_ref().unwrap().q_out[..KV_KEY_DIM].to_vec();
                    let mem = &fast.kv_mem;
                    let entry: [usize; 2] = std::array::from_fn(|j| {
                        (mem.start..mem.keys.len())
                            .find(|&e| mem.entry_step[e] == f.steps[j])
                            .unwrap()
                    });
                    for j in 0..2 {
                        assert_eq!(mem.keys[entry[j]].as_slice(), key[j].as_slice());
                    }
                    let scores: [i32; 2] = std::array::from_fn(|j| {
                        let q64: &[i32; KV_KEY_DIM] = q.as_slice().try_into().unwrap();
                        kv_score(q64, &mem.keys[entry[j]])
                    });
                    println!(
                        "{}",
                        json!({"stage":"baseline",
                        "article":article,"swap":swap,"reverse":reverse,"side":side,
                        "prefix_sha256":sha(&f.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
                        "target":f.target,"greedy":original_pred,
                        "source_steps":f.steps,"source_ids":f.source_ids,
                        "source_keys":[key[0],key[1]],"q":q,"scores":scores,
                        "reference_fast_parity_every_token":true})
                    );
                    for source_side in 0..2 {
                        for mode in 0..MODES.len() {
                            results.push(evaluate(
                                &model,
                                &f,
                                source_side,
                                mode,
                                &baseline_states,
                                &donor_states,
                                &key,
                                scores,
                                &q,
                                original_pred,
                            ));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(results.len(), 144);
    for source_side in 0..2 {
        for mode in 0..MODES.len() {
            let arm = results
                .iter()
                .filter(|r| r.source_side == source_side && r.mode == mode)
                .collect::<Vec<_>>();
            assert_eq!(arm.len(), 24);
            let changed_keys = arm
                .iter()
                .filter(|r| {
                    let f = results
                        .iter()
                        .find(|b| {
                            b.article == r.article
                                && b.swap == r.swap
                                && b.reverse == r.reverse
                                && b.side == r.side
                                && b.source_side == source_side
                                && b.mode == 0
                        })
                        .unwrap();
                    r.key[source_side] != f.key[source_side]
                })
                .count();
            let changed_queries = arm
                .iter()
                .filter(|r| {
                    let f = results
                        .iter()
                        .find(|b| {
                            b.article == r.article
                                && b.swap == r.swap
                                && b.reverse == r.reverse
                                && b.side == r.side
                                && b.source_side == source_side
                                && b.mode == 0
                        })
                        .unwrap();
                    r.q != f.q
                })
                .count();
            let first = arm
                .iter()
                .filter(|r| r.scores[r.first_side] > r.scores[1 - r.first_side])
                .count();
            let correct = arm
                .iter()
                .filter(|r| r.scores[r.side] > r.scores[1 - r.side])
                .count();
            let correct_first = arm
                .iter()
                .filter(|r| r.side == r.first_side && r.predicted == r.expected)
                .count();
            let correct_second = arm
                .iter()
                .filter(|r| r.side != r.first_side && r.predicted == r.expected)
                .count();
            let second_positive = arm
                .iter()
                .filter(|r| r.side != r.first_side && r.positive[r.side])
                .count();
            let mut reciprocal = 0usize;
            for &a in &ARTICLES_USED {
                for sw in [false, true] {
                    for rev in [false, true] {
                        let x = arm
                            .iter()
                            .find(|r| {
                                r.article == a && r.swap == sw && r.reverse == rev && r.side == 0
                            })
                            .unwrap();
                        let y = arm
                            .iter()
                            .find(|r| {
                                r.article == a && r.swap == sw && r.reverse == rev && r.side == 1
                            })
                            .unwrap();
                        if x.scores[0] > x.scores[1] && y.scores[1] > y.scores[0] {
                            reciprocal += 1;
                        }
                    }
                }
            }
            println!(
                "{}",
                json!({"stage":"summary","source_side":source_side,
            "mode":MODES[mode],"mode_code":mode,"prompts":24,
            "source_key_changed":changed_keys,"query_changed":changed_queries,
            "first_physical_source_wins":first,"correct_source_wins":correct,
            "correct_first_greedy":correct_first,"correct_second_greedy":correct_second,
            "second_source_positive":second_positive,"reciprocal_pairs":reciprocal,
            "no_checkpoint":true})
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_token_lookup_unique() {
        assert_eq!(one(&[10, 20, 30, 40], &[20, 30]), 1);
    }
    #[test]
    fn cosine_equal() {
        assert_eq!(cosine(&[1, 0], &[1, 0]), Some(1.0));
        assert_eq!(cosine(&[0, 0], &[1, 0]), None);
    }
}
