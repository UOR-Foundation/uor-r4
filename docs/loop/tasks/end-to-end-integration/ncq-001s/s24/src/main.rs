//! S24: inspect frozen native write-context and query actor geometry.
//! The actor/source addresses below are offline diagnostic labels, not serving features.
#[path = "../../s21b/src/roster.rs"]
#[allow(dead_code)]
mod roster;
use roster::{passage, text, ACTORS, TRAIN, VALUES};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KvStepCache, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const D: usize = KV_KEY_DIM;
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn find_one(h: &[u16], needle: &[u16]) -> usize {
    assert!(!needle.is_empty());
    let hits: Vec<usize> = h
        .windows(needle.len())
        .enumerate()
        .filter_map(|(j, x)| (x == needle).then_some(j))
        .collect();
    assert_eq!(
        hits.len(),
        1,
        "diagnostic span must have exactly one occurrence"
    );
    hits[0]
}
fn tokens(tok: &ByteBpeTokenizer, phrase: &str) -> Vec<u16> {
    tok.encode(phrase)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}
fn vectors(k: &KvStepCache) -> Value {
    json!({"n":k.n[..D].to_vec(),"q":k.q_out[..D].to_vec(),"k":k.c_out[..D].to_vec()})
}
fn native_rank(scores: &[(usize, i32)], entry: usize) -> usize {
    let z = scores
        .iter()
        .find(|&&(e, _)| e == entry)
        .expect("entry is visible")
        .1;
    1 + scores
        .iter()
        .filter(|&&(e, s)| s > z || (s == z && e < entry))
        .count()
}
fn case(
    model: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    article: usize,
    side: usize,
    reversed: bool,
) -> Value {
    let protocol = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = protocol.bind(tok).unwrap();
    let content = text(article, side, reversed);
    let encoded = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: &content,
    }]);
    assert_eq!(encoded.special_token_occurrences, 0);
    let ids: Vec<u16> = encoded
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let source = tokens(tok, &format!(" {}", passage(article, reversed)));
    let end = 4 + source.len();
    assert_eq!(&ids[4..end], source.as_slice());
    let mut writer_steps = [0usize; 2];
    let mut actor_steps = [0usize; 2];
    let mut actor_lengths = [0usize; 2];
    for actor_side in 0..2 {
        let needle = tokens(tok, &format!(" {}", ACTORS[2 * article + actor_side]));
        assert!(!needle.is_empty());
        actor_lengths[actor_side] = needle.len();
        let actor_start = 4 + find_one(&ids[4..end], &needle);
        actor_steps[actor_side] = actor_start + needle.len() - 1;
        let value = tokens(tok, &format!(" {}", VALUES[2 * article + actor_side]));
        assert_eq!(value.len(), 1, "original value must be atomic BPE");
        let value_step = 4 + find_one(&ids[4..end], &value);
        assert!(
            actor_steps[actor_side] < value_step,
            "source actor must precede value"
        );
        writer_steps[actor_side] = value_step - 1;
    }
    assert_ne!(writer_steps[0], writer_steps[1]);
    let actor_name = ACTORS[2 * article + side];
    let q_actor = tokens(tok, &format!(" {actor_name}"));
    let q_start = end + find_one(&ids[end..], &q_actor);
    let q_actor_end = q_start + q_actor.len() - 1;
    let qm: Vec<usize> = ids
        .iter()
        .enumerate()
        .skip(end)
        .filter_map(|(i, &id)| (id == 33).then_some(i))
        .collect();
    assert_eq!(qm.len(), 1);
    let qm = qm[0];
    let last = ids.len() - 1;
    assert!(end < q_start && q_actor_end < qm && qm < last);
    let mut session = model.new_session();
    let mut history = Vec::with_capacity(ids.len());
    for (pos, &id) in ids.iter().enumerate() {
        model.step_greedy(id, &mut session).unwrap();
        let cache = session.kv_last.as_ref().expect("KV must be active");
        assert_eq!(cache.step, pos);
        if matches!(pos, 0)
            || pos == last
            || pos == qm
            || pos == q_actor_end
            || writer_steps.contains(&pos)
        {
            let q: &[i32; D] = cache.q_out[..D].try_into().unwrap();
            let scores: Vec<i32> = session.kv_mem.keys[session.kv_mem.start..]
                .iter()
                .map(|key| kv_score(q, key))
                .collect();
            let picked = kv_top_k(&scores);
            assert_eq!(
                picked
                    .iter()
                    .map(|&(j, _)| j + session.kv_mem.start)
                    .collect::<Vec<_>>(),
                cache.picked
            );
            assert_eq!(picked.iter().map(|&(_, s)| s).collect::<Vec<_>>(), cache.z);
            assert_eq!(kv_sparsemax(&cache.z).0, cache.p);
        }
        history.push(cache.clone());
    }
    let cache = history.last().unwrap();
    let q: &[i32; D] = cache.q_out[..D].try_into().unwrap();
    let all: Vec<(usize, i32)> = (session.kv_mem.start..session.kv_mem.keys.len())
        .map(|e| (e, kv_score(q, &session.kv_mem.keys[e])))
        .collect();
    let writers: Vec<Value> = (0..2)
        .map(|actor_side| {
            let value_step = writer_steps[actor_side] + 1;
            let entry = (session.kv_mem.start..session.kv_mem.keys.len())
                .find(|&j| session.kv_mem.entry_step[j] == value_step)
                .expect("visible original source");
            assert_eq!(
                &session.kv_mem.keys[entry][..],
                &history[writer_steps[actor_side]].c_out[..D]
            );
            assert_eq!(session.kv_mem.tokens[entry], ids[value_step]);
            let source_weight = cache
                .picked
                .iter()
                .zip(&cache.p)
                .filter(|&(&e, _)| e == entry)
                .map(|(_, &w)| w)
                .sum::<i32>();
            json!({"side":actor_side,"actor":ACTORS[2*article+actor_side],
          "value":VALUES[2*article+actor_side],"actor_bpe_len":actor_lengths[actor_side],
          "source_actor_end_step":actor_steps[actor_side],
          "source_actor_end":vectors(&history[actor_steps[actor_side]]),
          "source_value_step":value_step,"writer_step":writer_steps[actor_side],
          "writer":vectors(&history[writer_steps[actor_side]]),
          "native_source_score":kv_score(q,&session.kv_mem.keys[entry]),
          "full_memory_rank":native_rank(&all,entry),
          "native_sparse_weight":source_weight,
          "source_token_id":ids[value_step]})
        })
        .collect();
    assert_eq!(writers.len(), 2);
    let ga = writers[side]["native_source_score"].as_i64().unwrap();
    let gb = writers[1 - side]["native_source_score"].as_i64().unwrap();
    json!({"article":article,"side":side,"reversed":reversed,"split":"train_exposed",
      "prompt_token_count":ids.len(),"source_end":end,
      "query_actor_bpe_len":q_actor.len(),"query_actor_end_step":q_actor_end,
      "question_mark_step":qm,"assistant_end_step":last,
      "question_after_actor":vectors(&history[q_actor_end]),
      "question_after_mark":vectors(&history[qm]),
      "question_assistant_end":vectors(cache),
      "writers":writers,
      "native_gold_margin":ga-gb,
      "native_gold_preferred":ga>gb,
      "native_full_memory_top8_gold":writers[side]["full_memory_rank"].as_u64().unwrap()<=8,
      "source_key_lag_parity":true,"native_score_top8_sparsemax_parity":true})
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    assert_eq!(a.len(), 3, "USAGE S24 TOKENIZER CHECKPOINT");
    let tb = fs::read(&a[1]).unwrap();
    let cb = fs::read(&a[2]).unwrap();
    assert_eq!(
        sha(&tb),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(
        sha(&cb),
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let model =
        ButterflyV4Prepared::from_model(&ButterflyV4Model::from_bytes(&cb).unwrap()).unwrap();
    for article in 0..TRAIN {
        for reversed in [false, true] {
            let a = case(&model, &tok, article, 0, reversed);
            let b = case(&model, &tok, article, 1, reversed);
            assert_eq!(
                a["writers"][0]["writer"], b["writers"][0]["writer"],
                "source writer state must be same regardless of the later question"
            );
            assert_eq!(a["writers"][1]["writer"], b["writers"][1]["writer"]);
            assert_eq!(
                a["writers"][0]["source_actor_end"],
                b["writers"][0]["source_actor_end"]
            );
            assert_eq!(
                a["writers"][1]["source_actor_end"],
                b["writers"][1]["source_actor_end"]
            );
            println!("{}", a);
            println!("{}", b);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_original_roster() {
        assert_eq!(TRAIN, 18);
        assert_eq!(VALUES.len(), 60);
        assert_eq!(ACTORS.len(), 60);
    }
    #[test]
    fn dot_tie_order() {
        let scores = [(5, 10), (7, 10), (9, 5)];
        assert_eq!(native_rank(&scores, 5), 1);
        assert_eq!(native_rank(&scores, 7), 2);
        assert_eq!(native_rank(&scores, 9), 3);
    }
}
