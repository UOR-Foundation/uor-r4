//! AR-004 | Frozen native single-token gate intervention, no training or serving changes.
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
const M: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const T: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const ARTICLES_USED: [usize; 3] = [1, 4, 5];
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn tok(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&n| u16::try_from(n).unwrap())
        .collect()
}
fn unique(h: &[u16], n: &[u16]) -> usize {
    assert!(!n.is_empty());
    let matches = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, v)| (v == n).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(matches.len(), 1, "source actor/value appears uniquely");
    matches[0]
}
#[derive(Clone, Debug)]
struct RowResult {
    a: usize,
    sw: bool,
    rev: bool,
    side: usize,
    layer: usize,
    mode: u8,
    score: [i32; 2],
    first_side: usize,
    predicted: u16,
    expected: u16,
    query64: Vec<i32>,
    positive: [bool; 2],
}
fn run_row(
    model: &ButterflyV4Model,
    prep: &ButterflyV4Prepared,
    tokenizer: &ByteBpeTokenizer,
    article: usize,
    swap: bool,
    reverse: bool,
    side: usize,
) -> Vec<RowResult> {
    let proto = DialogueProtocol::literal_roles_v2(tokenizer).unwrap();
    let enc = proto
        .bind(tokenizer)
        .unwrap()
        .encode_assistant_prefix(&[Message {
            role: "user",
            content: &text(article, side, reverse, swap),
        }]);
    assert_eq!(enc.special_token_occurrences, 0);
    let ids = enc
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let source = tok(tokenizer, &format!(" {}", passage(article, reverse, swap)));
    let source_end = 4 + source.len();
    assert_eq!(&ids[4..source_end], source);
    let steps: [usize; 2] = std::array::from_fn(|j| {
        let value = tok(
            tokenizer,
            &format!(" {}", VALUES[2 * article + (j ^ usize::from(swap))]),
        );
        assert_eq!(value.len(), 1);
        4 + unique(&ids[4..source_end], &value)
    });
    let actor = tok(tokenizer, &format!(" {}", ACTORS[2 * article + side]));
    assert!(actor.len() >= 2);
    assert!(source_end + unique(&ids[source_end..], &actor) < ids.len());
    assert_ne!(steps[0], steps[1]);
    let expected = tok(
        tokenizer,
        &format!(" {}", VALUES[2 * article + (side ^ usize::from(swap))]),
    )[0];
    let first_side = if steps[0] < steps[1] { 0 } else { 1 };
    let mut fast = prep.new_session();
    let mut ref_s = model.new_session();
    let mut keys_by_side = [None::<Vec<i32>>, None::<Vec<i32>>];
    let mut outputs = Vec::new();
    for (i, &id) in ids.iter().enumerate() {
        let prior = ref_s.clone();
        let native_fast = prep.step_greedy(id, &mut fast).unwrap();
        let native_ref = model.step(id, &mut ref_s).unwrap();
        assert_eq!(
            native_fast, native_ref.greedy_token,
            "fast/reference greedy"
        );
        assert_eq!(fast.carry, ref_s.carry, "fast/reference carry");
        assert_eq!(fast.kv_mem, ref_s.kv_mem, "fast/reference source keys");
        assert_eq!(fast.last_hidden_coarse_q15(), native_ref.hidden_coarse_q15);
        assert_eq!(fast.last_hidden_fine_q15(), native_ref.hidden_fine_q15);
        for j in 0..2 {
            if i + 1 == steps[j] {
                keys_by_side[j] = Some(fast.kv_last.as_ref().unwrap().c_out[..KV_KEY_DIM].to_vec());
            }
        }
        if i + 1 != ids.len() {
            continue;
        }
        let mem = &fast.kv_mem;
        let entries: [usize; 2] = std::array::from_fn(|j| {
            (mem.start..mem.keys.len())
                .find(|&e| mem.entry_step[e] == steps[j])
                .unwrap()
        });
        assert_ne!(entries[0], entries[1]);
        for j in 0..2 {
            assert_eq!(
                mem.keys[entries[j]].as_slice(),
                keys_by_side[j].as_ref().unwrap().as_slice()
            );
            let token = tok(
                tokenizer,
                &format!(" {}", VALUES[2 * article + (j ^ usize::from(swap))]),
            )[0];
            assert_eq!(mem.tokens[entries[j]], token);
        }
        let baseline_cache = fast.kv_last.as_ref().unwrap();
        let baseline_q = baseline_cache.q_out[..KV_KEY_DIM].to_vec();
        let baseline_scores: [i32; 2] = std::array::from_fn(|j| {
            let query: &[i32; KV_KEY_DIM] = baseline_q.as_slice().try_into().unwrap();
            kv_score(query, &mem.keys[entries[j]])
        });
        let baseline_positive: [bool; 2] = std::array::from_fn(|j| {
            baseline_cache
                .picked
                .iter()
                .zip(&baseline_cache.p)
                .any(|(&e, &p)| e == entries[j] && p > 0)
        });
        println!(
            "{}",
            json!({"stage":"baseline","article":article,"swap":swap,"reverse":reverse,
       "side":side,"first_side":first_side,"prefix_sha256":sha(&ids.iter()
       .flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),"expected":expected,
       "greedy":native_fast,"scores":baseline_scores,"positive":baseline_positive,
       "query64":baseline_q,"source_steps":steps,"source_entries":entries,
       "source_keys":[mem.keys[entries[0]].to_vec(),mem.keys[entries[1]].to_vec()],
       "token_reference_fast_parity":true})
        );
        for layer in 0..model.cfg.layers {
            for mode in 0..=2u8 {
                let before = prior.clone();
                let effect = model
                    .research_gate_counterfactual(id, &prior, layer, mode)
                    .unwrap();
                assert_eq!(prior, before, "counterfactual changed caller");
                let scores: [i32; 2] = std::array::from_fn(|j| {
                    let found = effect
                        .head0_scores
                        .iter()
                        .find(|&&(e, _)| e == entries[j])
                        .unwrap()
                        .1;
                    let original_key = &mem.keys[entries[j]];
                    assert_eq!(found, kv_score(&effect.query_head0, original_key));
                    found
                });
                let positive: [bool; 2] =
                    std::array::from_fn(|j| effect.positive_entries.contains(&entries[j]));
                if mode == 0 {
                    assert_eq!(
                        effect.query_head0.as_slice(),
                        baseline_q,
                        "sham query mismatch"
                    );
                    assert_eq!(scores, baseline_scores, "sham scores mismatch");
                    assert_eq!(positive, baseline_positive, "sham sparse support mismatch");
                    assert_eq!(effect.greedy_token, native_fast, "sham token mismatch");
                    assert_eq!(effect.hidden_coarse_q15, native_ref.hidden_coarse_q15);
                    assert_eq!(effect.hidden_fine_q15, native_ref.hidden_fine_q15);
                    assert_eq!(effect.resulting_carry, ref_s.carry);
                } else {
                    for earlier in 0..layer {
                        assert_eq!(
                            effect.resulting_carry[earlier], ref_s.carry[earlier],
                            "earlier recurrent layer changed under later-layer gate cut"
                        );
                    }
                }
                let changed = effect.query_head0.as_slice() != baseline_q;
                let target_changed = effect.resulting_carry[layer] != ref_s.carry[layer];
                println!(
                    "{}",
                    json!({"stage":"intervention","article":article,"swap":swap,
          "reverse":reverse,"side":side,"layer":layer,"mode":mode,
          "scores":scores,"query64":effect.query_head0.to_vec(),"positive":positive,
          "expected":expected,"greedy":effect.greedy_token,
          "first_side":first_side,"query_changed":changed,
          "target_layer_carry_changed":target_changed,
          "sham_equal":mode==0,"source_keys_fixed":true,
          "native_greedy":true})
                );
                outputs.push(RowResult {
                    a: article,
                    sw: swap,
                    rev: reverse,
                    side,
                    layer,
                    mode,
                    score: scores,
                    first_side,
                    predicted: effect.greedy_token,
                    expected,
                    query64: effect.query_head0.to_vec(),
                    positive,
                });
            }
        }
    }
    assert_eq!(outputs.len(), model.cfg.layers * 3);
    outputs
}
fn selected<'a>(
    rows: &'a [RowResult],
    a: usize,
    sw: bool,
    rev: bool,
    side: usize,
    l: usize,
    m: u8,
) -> &'a RowResult {
    let xs = rows
        .iter()
        .filter(|r| {
            r.a == a && r.sw == sw && r.rev == rev && r.side == side && r.layer == l && r.mode == m
        })
        .collect::<Vec<_>>();
    assert_eq!(xs.len(), 1);
    xs[0]
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "AR004 MODEL TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&mb), M);
    assert_eq!(sha(&tb), T);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&model.to_bytes()), M);
    assert!(model.kv.is_some());
    assert_eq!(model.cfg.layers, 6);
    let prepared = ButterflyV4Prepared::from_model(&model).unwrap();
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar004/native-gate-causal/1",
   "checkpoint_sha256":M,"tokenizer_sha256":T,"no_training":true,
   "sealed_s21_test_opened":false,"native_cores_unchanged":true,
   "research_feature_only":true,"layers":[0,1,2,3,4,5],
   "modes":{"0":"sham","1":"zero-write","2":"half-write"},
   "historical_exposed_articles":ARTICLES_USED,
   "expected_prompts":24,"expected_interventions":432})
    );
    let mut rows = Vec::new();
    for a in ARTICLES_USED {
        for sw in [false, true] {
            for rev in [false, true] {
                for side in 0..2 {
                    rows.extend(run_row(&model, &prepared, &tokenizer, a, sw, rev, side));
                }
            }
        }
    }
    assert_eq!(rows.len(), 432);
    for layer in 0..6 {
        for mode in 0..=2 {
            let mut reciprocal = 0usize;
            let mut correct_second = 0usize;
            let mut correct_first = 0usize;
            let mut first_wins = 0usize;
            let mut q_changes = 0usize;
            let mut positive_second = 0usize;
            let mut source_right = 0usize;
            for a in ARTICLES_USED {
                for sw in [false, true] {
                    for rev in [false, true] {
                        let x = selected(&rows, a, sw, rev, 0, layer, mode);
                        let y = selected(&rows, a, sw, rev, 1, layer, mode);
                        assert_eq!(x.first_side, y.first_side);
                        assert_ne!(x.query64, y.query64, "actor queries still distinct");
                        for r in [x, y] {
                            let correct = r.score[r.side] > r.score[1 - r.side];
                            source_right += usize::from(correct);
                            first_wins +=
                                usize::from(r.score[r.first_side] > r.score[1 - r.first_side]);
                            let baseline = selected(&rows, a, sw, rev, r.side, layer, 0);
                            q_changes += usize::from(r.query64 != baseline.query64);
                            if r.side == r.first_side {
                                correct_first += usize::from(r.predicted == r.expected);
                            } else {
                                correct_second += usize::from(r.predicted == r.expected);
                                positive_second += usize::from(r.positive[r.side]);
                            }
                        }
                        reciprocal +=
                            usize::from(x.score[0] > x.score[1] && y.score[1] > y.score[0]);
                    }
                }
            }
            println!(
                "{}",
                json!({"stage":"summary","layer":layer,"mode":mode,
      "reciprocal_pairs":reciprocal,"actual_source_correct":source_right,
      "physical_first_wins":first_wins,"correct_first_fact_greedy":correct_first,
      "correct_second_fact_greedy":correct_second,
      "second_fact_sparse_positive":positive_second,
      "query_changed_from_baseline":q_changes,
      "prompt_count":24,"pair_count":12,"no_checkpoint":true})
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_unique_source_span() {
        assert_eq!(unique(&[1, 2, 3, 4], &[2, 3]), 1);
    }
    #[test]
    #[should_panic(expected = "source actor/value appears uniquely")]
    fn ambiguous_source_span_is_rejected() {
        unique(&[1, 2, 1, 2], &[1, 2]);
    }
}
