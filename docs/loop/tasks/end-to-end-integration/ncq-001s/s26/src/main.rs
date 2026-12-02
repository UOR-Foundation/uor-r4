//! S26: frozen native write/query projection causal offline interventions.
//! Both value assignments and source orders crossed; original V4 unchanged.
const ARTICLES: usize = 7;
const ACTORS: [&str; 14] = [
    "Adela", "Annika", "Aurelia", "Cordelia", "Callahan", "Fintan", "Avalon", "Halcyon", "Bastian",
    "Cillian", "Celina", "Evelina", "Delphine", "Emmeline",
];
const VALUES: [&str; 14] = [
    "arrow",
    "balloon",
    "barrel",
    "baseball",
    "beach",
    "bicycle",
    "bookshelf",
    "branch",
    "bridge",
    "bucket",
    "cabinet",
    "castle",
    "chair",
    "cloth",
];
fn passage(i: usize, reversed: bool, swapped: bool) -> String {
    let fact = |side: usize| {
        format!(
            "{} carried the {}.",
            ACTORS[2 * i + side],
            VALUES[2 * i + (side ^ usize::from(swapped))]
        )
    };
    if reversed {
        format!("{} {}", fact(1), fact(0))
    } else {
        format!("{} {}", fact(0), fact(1))
    }
}
fn text(i: usize, side: usize, reversed: bool, swapped: bool) -> String {
    format!(
        "{} What did {} carry?",
        passage(i, reversed, swapped),
        ACTORS[2 * i + side]
    )
}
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
    kv: &uor_r4_native_vector::butterfly_kvread::KvRead,
    tok: &ByteBpeTokenizer,
    article: usize,
    side: usize,
    reversed: bool,
    swapped: bool,
) -> Value {
    let protocol = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = protocol.bind(tok).unwrap();
    let content = text(article, side, reversed, swapped);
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
    let source = tokens(tok, &format!(" {}", passage(article, reversed, swapped)));
    let end = 4 + source.len();
    assert_eq!(&ids[4..end], source.as_slice());
    let mut writer_steps = [0usize; 2];
    let mut actor_steps = [0usize; 2];
    let mut actor_lengths = [0usize; 2];
    let mut actor_last_tokens = [0u16; 2];
    for actor_side in 0..2 {
        let needle = tokens(tok, &format!(" {}", ACTORS[2 * article + actor_side]));
        assert!(!needle.is_empty());
        actor_lengths[actor_side] = needle.len();
        actor_last_tokens[actor_side] = *needle.last().unwrap();
        let actor_start = 4 + find_one(&ids[4..end], &needle);
        actor_steps[actor_side] = actor_start + needle.len() - 1;
        let value = tokens(
            tok,
            &format!(
                " {}",
                VALUES[2 * article + (actor_side ^ usize::from(swapped))]
            ),
        );
        assert_eq!(value.len(), 1, "original value must be atomic BPE");
        let value_step = 4 + find_one(&ids[4..end], &value);
        assert!(
            actor_steps[actor_side] < value_step,
            "source actor must precede value"
        );
        writer_steps[actor_side] = value_step - 1;
    }
    assert_ne!(writer_steps[0], writer_steps[1]);
    assert_eq!(
        actor_last_tokens[0], actor_last_tokens[1],
        "registered pair must share last source BPE token"
    );
    let actor_name = ACTORS[2 * article + side];
    let q_actor = tokens(tok, &format!(" {actor_name}"));
    assert_eq!(*q_actor.last().unwrap(), actor_last_tokens[side]);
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
          "value":VALUES[2*article+(actor_side^usize::from(swapped))],"actor_bpe_len":actor_lengths[actor_side],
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
    let source_actors: Vec<Vec<i32>> = (0..2).map(|i| history[actor_steps[i]].n.clone()).collect();
    let pre_values: Vec<Vec<i32>> = (0..2).map(|i| history[writer_steps[i]].n.clone()).collect();
    let final_query_n = &history[last].n;
    let actor_query_n = &history[q_actor_end].n;
    let qs = [
        ("final_wq", kv.wq.forward(final_query_n).unwrap().0),
        ("actor_wq", kv.wq.forward(actor_query_n).unwrap().0),
        (
            "source_actor_wq_oracle",
            kv.wq.forward(&source_actors[side]).unwrap().0,
        ),
    ];
    let k_modes = [
        (
            "original_wk",
            pre_values
                .iter()
                .map(|v| kv.wk.forward(v).unwrap().0)
                .collect::<Vec<_>>(),
        ),
        (
            "writer_wq",
            pre_values
                .iter()
                .map(|v| kv.wq.forward(v).unwrap().0)
                .collect::<Vec<_>>(),
        ),
        (
            "actor_wk",
            source_actors
                .iter()
                .map(|v| kv.wk.forward(v).unwrap().0)
                .collect::<Vec<_>>(),
        ),
        (
            "actor_wk_swapped_control",
            [1usize, 0]
                .iter()
                .map(|&i| kv.wk.forward(&source_actors[i]).unwrap().0)
                .collect::<Vec<_>>(),
        ),
    ];
    assert_eq!(
        &qs[0].1[..D],
        &history[last].q_out[..D],
        "same native query projection"
    );
    for i in 0..2 {
        assert_eq!(
            &k_modes[0].1[i][..D],
            &history[writer_steps[i]].c_out[..D],
            "same native key projection"
        );
        let e = (session.kv_mem.start..session.kv_mem.keys.len())
            .find(|&j| session.kv_mem.entry_step[j] == writer_steps[i] + 1)
            .unwrap();
        assert_eq!(
            &k_modes[0].1[i][..D],
            &session.kv_mem.keys[e][..],
            "no-op full memory parity"
        );
    }
    let mut interventions = Vec::new();
    for (qname, qvec) in qs {
        let qa: &[i32; D] = qvec[..D].try_into().unwrap();
        for (kname, keys) in &k_modes {
            let sc: Vec<i32> = keys
                .iter()
                .map(|k| {
                    let ka: &[i32; D] = k[..D].try_into().unwrap();
                    kv_score(qa, ka)
                })
                .collect();
            assert_eq!(sc.len(), 2);
            if qname == "final_wq" && *kname == "original_wk" {
                assert_eq!(
                    sc[side],
                    writers[side]["native_source_score"].as_i64().unwrap() as i32
                );
                assert_eq!(
                    sc[1 - side],
                    writers[1 - side]["native_source_score"].as_i64().unwrap() as i32
                );
            }
            interventions.push(json!({"query":qname,"key":kname,"scores":sc,
                "gold_margin":i64::from(sc[side])-i64::from(sc[1-side]),
                "gold_preferred":sc[side]>sc[1-side]}));
        }
    }
    let ga = writers[side]["native_source_score"].as_i64().unwrap();
    let gb = writers[1 - side]["native_source_score"].as_i64().unwrap();
    json!({ "article":article,"side":side,"reversed":reversed,
      "swapped_assignment":swapped,"split":"train_exposed_counterfactual",
      "same_final_subtoken":actor_last_tokens[0]==actor_last_tokens[1],
      "same_final_subtoken_id":actor_last_tokens[side],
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
      "source_key_lag_parity":true,"native_score_top8_sparsemax_parity":true,
      "interventions":interventions})
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    assert_eq!(a.len(), 3, "USAGE S25 TOKENIZER CHECKPOINT");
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
    let original = ButterflyV4Model::from_bytes(&cb).unwrap();
    let kv = original
        .kv
        .as_ref()
        .expect("original model must have native KV reader");
    let model = ButterflyV4Prepared::from_model(&original).unwrap();
    for article in 0..ARTICLES {
        for reversed in [false, true] {
            let mut first_writer_states = Vec::new();
            let mut first_source_values = Vec::new();
            for swapped in [false, true] {
                let q_a = case(&model, kv, &tok, article, 0, reversed, swapped);
                let q_b = case(&model, kv, &tok, article, 1, reversed, swapped);
                for i in 0..2 {
                    assert_eq!(q_a["writers"][i]["writer"], q_b["writers"][i]["writer"]);
                    assert_eq!(
                        q_a["writers"][i]["source_actor_end"],
                        q_b["writers"][i]["source_actor_end"]
                    );
                }
                let first_side = if reversed { 1 } else { 0 };
                first_writer_states.push(q_a["writers"][first_side]["writer"].clone());
                first_source_values.push(q_a["writers"][first_side]["source_token_id"].clone());
                println!("{}", q_a);
                println!("{}", q_b);
            }
            assert_eq!(
                first_writer_states[0], first_writer_states[1],
                "causal preceding value key must be invariant to unseen different value token"
            );
            assert_ne!(
                first_source_values[0], first_source_values[1],
                "source values must actually exchange under assignment swap"
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pairing() {
        assert_eq!(ARTICLES, 7);
        assert_eq!(ACTORS.len(), 14);
        assert_eq!(VALUES.len(), 14);
        assert!(ACTORS.iter().all(|s| !s.is_empty()));
    }
}
