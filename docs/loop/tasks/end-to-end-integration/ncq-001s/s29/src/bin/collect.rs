//! Original frozen native V4 trace collection for S29 online learned event-gate experiment.
//! Literal actor labels are used ONLY for regression/audit; online latch never reads them.
#[path = "../roster.rs"]
#[allow(dead_code)]
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const D: usize = KV_KEY_DIM;
const CARRIED: u16 = 2591;
const ARTICLE: u16 = 265;
const CARRY: u16 = 2028;
fn digest(x: &[u8]) -> String {
    format!("{:x}", Sha256::digest(x))
}
fn toks(tok: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    tok.encode(s)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}
fn one(hay: &[u16], needle: &[u16]) -> usize {
    let hits: Vec<_> = hay
        .windows(needle.len())
        .enumerate()
        .filter_map(|(i, x)| (x == needle).then_some(i))
        .collect();
    assert_eq!(hits.len(), 1, "unique labeled training span");
    hits[0]
}
fn case(
    tok: &ByteBpeTokenizer,
    p: &ButterflyV4Prepared,
    article: usize,
    side: usize,
    reversed: bool,
    swapped: bool,
) -> Value {
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = proto.bind(tok).unwrap();
    let message = text(article, side, reversed, swapped);
    let out = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: &message,
    }]);
    assert_eq!(out.special_token_occurrences, 0);
    let ids: Vec<u16> = out
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let src = toks(tok, &format!(" {}", passage(article, reversed, swapped)));
    let src_end = 4 + src.len();
    assert_eq!(&ids[4..src_end], src);
    let source_cues: Vec<_> = ids
        .iter()
        .enumerate()
        .filter_map(|(i, &x)| (x == CARRIED).then_some(i))
        .collect();
    let article_cues: Vec<_> = ids
        .iter()
        .enumerate()
        .filter_map(|(i, &x)| (x == ARTICLE).then_some(i))
        .collect();
    let query_cues: Vec<_> = ids
        .iter()
        .enumerate()
        .filter_map(|(i, &x)| (x == CARRY).then_some(i))
        .collect();
    assert_eq!(source_cues.len(), 2);
    assert_eq!(article_cues.len(), 2);
    assert_eq!(query_cues.len(), 1);
    assert!(source_cues.iter().all(|&i| i < src_end));
    assert!(article_cues.iter().all(|&i| i < src_end));
    assert!(query_cues[0] > src_end);
    let mut actor_end = [0usize; 2];
    let mut value_step = [0usize; 2];
    let mut actual_ids = [0u16; 2];
    let mut last_token = [0u16; 2];
    for actor in 0..2 {
        let name = toks(tok, &format!(" {}", ACTORS[2 * article + actor]));
        assert!(!name.is_empty());
        last_token[actor] = *name.last().unwrap();
        actor_end[actor] = 4 + one(&ids[4..src_end], &name) + name.len() - 1;
        let val = toks(
            tok,
            &format!(" {}", VALUES[2 * article + (actor ^ usize::from(swapped))]),
        );
        assert_eq!(val.len(), 1);
        value_step[actor] = 4 + one(&ids[4..src_end], &val);
        actual_ids[actor] = ids[value_step[actor]];
        assert_eq!(ids[actor_end[actor] + 1], CARRIED);
        assert_eq!(ids[value_step[actor] - 1], ARTICLE);
        assert!(actor_end[actor] < value_step[actor] - 1);
    }
    assert_eq!(
        last_token[0], last_token[1],
        "registered shared final BPE actors"
    );
    let query_actor = toks(tok, &format!(" {}", ACTORS[2 * article + side]));
    let qstart = src_end + one(&ids[src_end..], &query_actor);
    let q_actor_end = qstart + query_actor.len() - 1;
    assert_eq!(ids[q_actor_end + 1], CARRY);
    assert_eq!(q_actor_end + 1, query_cues[0]);
    let mut sess = p.new_session();
    let mut n = Vec::with_capacity(ids.len());
    let mut original_keys = Vec::with_capacity(ids.len());
    for (t, &token) in ids.iter().enumerate() {
        p.step_greedy(token, &mut sess).unwrap();
        let last = sess.kv_last.as_ref().unwrap();
        assert_eq!(last.step, t);
        n.push(last.n[..D].to_vec());
        original_keys.push(last.c_out[..D].to_vec());
    }
    let final_cache = sess.kv_last.as_ref().unwrap();
    let q: &[i32; D] = final_cache.q_out[..D].try_into().unwrap();
    let scores: Vec<i32> = sess.kv_mem.keys[sess.kv_mem.start..]
        .iter()
        .map(|k| kv_score(q, k))
        .collect();
    let selected = kv_top_k(&scores);
    assert_eq!(
        selected
            .iter()
            .map(|&(i, _)| i + sess.kv_mem.start)
            .collect::<Vec<_>>(),
        final_cache.picked
    );
    assert_eq!(
        selected.iter().map(|&(_, z)| z).collect::<Vec<_>>(),
        final_cache.z
    );
    assert_eq!(kv_sparsemax(&final_cache.z).0, final_cache.p);
    let mut source_scores = [0i32; 2];
    let mut original_sparse = [0i32; 2];
    for actor in 0..2 {
        let e = (sess.kv_mem.start..sess.kv_mem.keys.len())
            .find(|&e| sess.kv_mem.entry_step[e] == value_step[actor])
            .expect("actual native source");
        assert_eq!(sess.kv_mem.tokens[e], actual_ids[actor]);
        assert_eq!(
            sess.kv_mem.keys[e].as_slice(),
            &original_keys[value_step[actor] - 1][..]
        );
        source_scores[actor] = kv_score(q, &sess.kv_mem.keys[e]);
        original_sparse[actor] = final_cache
            .picked
            .iter()
            .zip(final_cache.p.iter())
            .filter(|&(&idx, _)| idx == e)
            .map(|(_, &weight)| weight)
            .sum();
    }
    json!({"schema":"ncq001s29/original-native-trace","article":article,"side":side,"reversed":reversed,
   "swapped_assignment":swapped,"ids":ids,"n":n,"source_end":src_end,
   "source_actor_end":actor_end,"source_value_step":value_step,
   "actual_value_token_ids":actual_ids,"source_relation_cues":source_cues,
   "article_cues":article_cues,"query_cues":query_cues,
   "query_actor_end":q_actor_end,"gold_value_token_id":actual_ids[side],
   "original_source_scores":source_scores,"original_sparse_weights":original_sparse,
   "native_key_lag_and_score_parity":true,
   "original_pair_correct":source_scores[side]>source_scores[1-side]})
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    assert_eq!(a.len(), 3, "usage: collect PINNED_TOKENIZER PINNED_MODEL");
    let tb = fs::read(&a[1]).unwrap();
    let cb = fs::read(&a[2]).unwrap();
    assert_eq!(
        digest(&tb),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(
        digest(&cb),
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    assert_eq!(toks(&tok, " carried"), [CARRIED]);
    assert_eq!(toks(&tok, " the"), [ARTICLE]);
    assert_eq!(toks(&tok, " carry"), [CARRY]);
    let p = ButterflyV4Prepared::from_model(&ButterflyV4Model::from_bytes(&cb).unwrap()).unwrap();
    for article in 0..ARTICLES {
        for reversed in [false, true] {
            for swapped in [false, true] {
                let x = case(&tok, &p, article, 0, reversed, swapped);
                let y = case(&tok, &p, article, 1, reversed, swapped);
                assert_eq!(x["source_value_step"], y["source_value_step"]);
                assert_eq!(x["source_actor_end"], y["source_actor_end"]);
                assert_eq!(
                    x["n"].as_array().unwrap()[..x["source_end"].as_u64().unwrap() as usize],
                    y["n"].as_array().unwrap()[..y["source_end"].as_u64().unwrap() as usize]
                );
                println!("{}", x);
                println!("{}", y);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registered_roster() {
        assert_eq!(ACTORS.len(), 14);
        assert_eq!(VALUES.len(), 14);
    }
}
