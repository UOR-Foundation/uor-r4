//! AR-019e preregistered fixed physical-source margin, same passage and swapped query.
#[path = "../../../s49/src/roster.rs"]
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
const M_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const IRRELEVANT: &str = "The clock ticked quietly on the distant wall.";
const ORDINARY: [&str; 4] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
];
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn token_bytes(v: &[u16]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn ids(tok: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    tok.encode(s)
        .iter()
        .map(|&v| u16::try_from(v).unwrap())
        .collect()
}
fn one(h: &[u16], n: &[u16]) -> usize {
    let f = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, w)| (w == n).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(f.len(), 1, "unique S25 source token occurrence");
    f[0]
}
fn main() {
    let a: Vec<String> = env::args().collect();
    assert_eq!(a.len(), 3, "relational FROZEN_CHECKPOINT FROZEN_TOKENIZER");
    let checkpoint = fs::read(&a[1]).unwrap();
    let token_data = fs::read(&a[2]).unwrap();
    assert_eq!(sha(&checkpoint), M_SHA);
    assert_eq!(sha(&token_data), T_SHA);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&token_data).unwrap();
    let proto = DialogueProtocol::literal_roles_v2(&tok).unwrap();
    let enc = proto.bind(&tok).unwrap();
    let model = ButterflyV4Model::from_bytes(&checkpoint).unwrap();
    let fast = ButterflyV4Prepared::from_model(&model).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","model_sha256":M_SHA,"tokenizer_sha256":T_SHA,"irrelevant_sentence":IRRELEVANT,"ordinary_controls":ORDINARY,"total_relational_sessions":168,"no_training":true,"S21_TEST_unopened":true})
    );
    let mut runs = 0usize;
    let mut actual_steps = 0usize;
    for article in 0..ARTICLES {
        for reverse in [false, true] {
            for swap in [false, true] {
                for side in 0..2 {
                    let original_passage = passage(article, reverse, swap);
                    let gold = VALUES[2 * article + (side ^ usize::from(swap))];
                    let rival = VALUES[2 * article + ((1 - side) ^ usize::from(swap))];
                    let gold_token = ids(&tok, &format!(" {gold}"));
                    let rival_token = ids(&tok, &format!(" {rival}"));
                    assert_eq!(gold_token.len(), 1);
                    assert_eq!(rival_token.len(), 1);
                    assert_ne!(gold_token, rival_token);
                    let question = format!("What did {} carry?", ACTORS[2 * article + side]);
                    for condition in ["original", "irrelevant_before", "irrelevant_after"] {
                        let txt = match condition {
                            "original" => format!("{original_passage} {question}"),
                            "irrelevant_before" => {
                                format!("{IRRELEVANT} {original_passage} {question}")
                            }
                            "irrelevant_after" => {
                                format!("{original_passage} {IRRELEVANT} {question}")
                            }
                            _ => unreachable!(),
                        };
                        let encoded = enc.encode_assistant_prefix(&[Message {
                            role: "user",
                            content: &txt,
                        }]);
                        assert_eq!(encoded.special_token_occurrences, 0);
                        let input = encoded
                            .tokens
                            .iter()
                            .map(|&v| u16::try_from(v).unwrap())
                            .collect::<Vec<_>>();
                        assert_eq!(&input[..4], &[0, 55, 2728, 28]);
                        let rendered_facts = ids(&tok, &format!(" {original_passage}"));
                        let fact_start = 4 + if condition == "irrelevant_before" {
                            ids(&tok, &format!(" {IRRELEVANT}")).len()
                        } else {
                            0
                        };
                        assert_eq!(
                            &input[fact_start..fact_start + rendered_facts.len()],
                            rendered_facts
                        );
                        let fact_end = fact_start + rendered_facts.len();
                        let gold_rel = one(&input[fact_start..fact_end], &gold_token);
                        let rival_rel = one(&input[fact_start..fact_end], &rival_token);
                        let gold_step = fact_start + gold_rel;
                        let rival_step = fact_start + rival_rel;
                        let mut slow = model.new_session();
                        let mut speedy = fast.new_session();
                        let mut history = Vec::new();
                        for (i, &v) in input.iter().enumerate() {
                            let p = if i == input.len() - 1 {
                                let mut clone = slow.clone();
                                Some(
                                    model
                                        .research_native_target_loss_probe(
                                            v,
                                            gold_token[0],
                                            &mut clone,
                                        )
                                        .unwrap(),
                                )
                            } else {
                                None
                            };
                            let out = model.step(v, &mut slow).unwrap();
                            let greedy = fast.step_greedy(v, &mut speedy).unwrap();
                            assert_eq!(greedy, out.greedy_token);
                            assert_eq!(out.hidden_coarse_q15, speedy.last_hidden_coarse_q15());
                            assert_eq!(out.hidden_fine_q15, speedy.last_hidden_fine_q15());
                            assert_eq!(slow.carry, speedy.carry);
                            assert_eq!(slow.kv_mem, speedy.kv_mem);
                            history.push(speedy.kv_last.as_ref().unwrap().clone());
                            if let Some(probe) = p {
                                let last = history.last().unwrap();
                                let mem = &speedy.kv_mem;
                                let find = |step: usize| {
                                    (mem.start..mem.keys.len())
                                        .find(|&e| mem.entry_step[e] == step)
                                        .unwrap()
                                };
                                let eg = find(gold_step);
                                let er = find(rival_step);
                                assert_eq!(mem.tokens[eg], gold_token[0]);
                                assert_eq!(mem.tokens[er], rival_token[0]);
                                let q: [i32; KV_KEY_DIM] =
                                    last.q_out[..KV_KEY_DIM].try_into().unwrap();
                                let scores = (mem.start..mem.keys.len())
                                    .map(|e| (e, kv_score(&q, &mem.keys[e])))
                                    .collect::<Vec<_>>();
                                let gs = scores.iter().find(|(e, _)| *e == eg).unwrap().1;
                                let rs = scores.iter().find(|(e, _)| *e == er).unwrap().1;
                                let fixed0_step = fact_start
                                    + one(
                                        &input[fact_start..fact_end],
                                        &ids(
                                            &tok,
                                            &format!(
                                                " {}",
                                                VALUES[2 * article + usize::from(swap)]
                                            ),
                                        ),
                                    );
                                let fixed1_step = fact_start
                                    + one(
                                        &input[fact_start..fact_end],
                                        &ids(
                                            &tok,
                                            &format!(
                                                " {}",
                                                VALUES[2 * article + (1 ^ usize::from(swap))]
                                            ),
                                        ),
                                    );
                                let fixed0 = find(fixed0_step);
                                let fixed1 = find(fixed1_step);
                                let fixed0_score =
                                    scores.iter().find(|(e, _)| *e == fixed0).unwrap().1;
                                let fixed1_score =
                                    scores.iter().find(|(e, _)| *e == fixed1).unwrap().1;
                                let rank = 1 + scores
                                    .iter()
                                    .filter(|(e, s)| *s > gs || (*s == gs && *e < eg))
                                    .count();
                                let top8 = last.picked.contains(&eg);
                                let positive = last
                                    .picked
                                    .iter()
                                    .zip(&last.p)
                                    .any(|(&e, &w)| e == eg && w > 0);
                                let lag = mem.keys[eg][..KV_KEY_DIM]
                                    == history[gold_step - 1].c_out[..KV_KEY_DIM]
                                    && mem.keys[er][..KV_KEY_DIM]
                                        == history[rival_step - 1].c_out[..KV_KEY_DIM];
                                assert!(lag);
                                assert_eq!(probe.loss, probe.coarse_loss + probe.fine_loss);
                                println!(
                                    "{}",
                                    json!({"stage":"relational","article":article,"reverse":reverse,"swap":swap,"side":side,"condition":condition,"gold_id":gold_token[0],"rival_id":rival_token[0],"target":gold_token[0],"greedy":greedy,"correct":greedy==gold_token[0],"loss":probe.loss,"coarse_loss":probe.coarse_loss,"fine_loss":probe.fine_loss,"gold_source_step":gold_step,"rival_source_step":rival_step,"gold_rank":rank,"gold_top8":top8,"gold_positive":positive,"gold_score":gs,"rival_score":rs,"fixed_actor0_score":fixed0_score,"fixed_actor1_score":fixed1_score,"fixed_actor0_step":fixed0_step,"fixed_actor1_step":fixed1_step,"prefix_len":input.len(),"prefix_sha256":sha(&token_bytes(&input)),"source_text":txt,"query_q64":q.to_vec(),"writer_k64":&last.c_out[..64],"reference_prepared_exact":true,"physical_lag_exact":true,"s21_sealed":true})
                                );
                            }
                        }
                        runs += 1;
                        actual_steps += input.len();
                    }
                }
            }
        }
    }
    for (index, phrase) in ORDINARY.iter().enumerate() {
        let tokens = ids(&tok, phrase);
        assert!(tokens.len() > 2 && tokens.len() < 128);
        let mut slow = model.new_session();
        let mut speedy = fast.new_session();
        for (i, &v) in tokens[..tokens.len() - 1].iter().enumerate() {
            let p = if i == tokens.len() - 2 {
                let mut clone = slow.clone();
                Some(
                    model
                        .research_native_target_loss_probe(v, *tokens.last().unwrap(), &mut clone)
                        .unwrap(),
                )
            } else {
                None
            };
            let out = model.step(v, &mut slow).unwrap();
            let g = fast.step_greedy(v, &mut speedy).unwrap();
            assert_eq!(out.greedy_token, g);
            assert_eq!(out.hidden_coarse_q15, speedy.last_hidden_coarse_q15());
            assert_eq!(out.hidden_fine_q15, speedy.last_hidden_fine_q15());
            assert_eq!(slow.carry, speedy.carry);
            assert_eq!(slow.kv_mem, speedy.kv_mem);
            if let Some(p) = p {
                assert_eq!(p.loss, p.coarse_loss + p.fine_loss);
                println!(
                    "{}",
                    json!({"stage":"ordinary","id":index,"text":phrase,"target":tokens[tokens.len()-1],"greedy":g,"correct":g==tokens[tokens.len()-1],"loss":p.loss,"coarse_loss":p.coarse_loss,"fine_loss":p.fine_loss,"input_sha256":sha(&token_bytes(&tokens)),"parity":true})
                );
            }
        }
    }
    assert_eq!(runs, 168);
    assert_eq!(sha(&model.to_bytes()), M_SHA);
    println!(
        "{}",
        json!({"stage":"summary","relational_sessions":runs,"actual_native_relational_steps":actual_steps,"ordinary_controls":4,"frozen_model_unchanged":true,"no_training":true,"s21_sealed":true})
    );
}
