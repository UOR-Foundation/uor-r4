//! NCQ-001S.19: frozen source-key/query-projection provenance audit on exposed S18b.
//! No parameter fitting, gradient steps, optimization, or serving alteration.
use serde_json::json;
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

const ACTORS: [&str; 20] = [
    "Emma", "Lily", "Peter", "Bella", "Daisy", "Jane", "John", "Lucy", "Mary", "Mia", "Molly",
    "Rose", "Sally", "Emily", "Anna", "Ella", "Amy", "Jill", "Kim", "Lisa",
];
const ITEMS: [&str; 20] = [
    "ball", "tree", "star", "rock", "bear", "frog", "picture", "rainbow", "doll", "rabbit",
    "squirrel", "flower", "kitchen", "garden", "boat", "truck", "stick", "cake", "book", "toy",
];
const TRAIN: usize = 6;
const DEV: usize = 2;
const TOTAL: usize = 10;
const D: usize = KV_KEY_DIM;
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn split(i: usize) -> &'static str {
    if i < TRAIN {
        "train"
    } else if i < TRAIN + DEV {
        "dev"
    } else {
        "test"
    }
}
fn passage(i: usize, reversed: bool) -> String {
    let f = |j: usize| format!("{} carried the {}.", ACTORS[2 * i + j], ITEMS[2 * i + j]);
    if reversed {
        format!("{} {}", f(1), f(0))
    } else {
        format!("{} {}", f(0), f(1))
    }
}
fn question(i: usize, side: usize) -> String {
    format!("What did {} carry?", ACTORS[2 * i + side])
}
fn full_text(i: usize, side: usize, reversed: bool) -> String {
    format!("{} {}", passage(i, reversed), question(i, side))
}
fn find(h: &[u16], n: &[u16]) -> Vec<usize> {
    if n.is_empty() || n.len() > h.len() {
        return vec![];
    }
    h.windows(n.len())
        .enumerate()
        .filter_map(|(i, x)| (x == n).then_some(i))
        .collect()
}

#[derive(Clone)]
struct State {
    queries: [[i32; D]; 6],
    positions: [usize; 6],
    keys: Vec<[i32; D]>,
    context_q: Vec<[i32; D]>,
    steps: Vec<usize>,
    gold: usize,
}
fn capture(
    m: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    i: usize,
    side: usize,
    reversed: bool,
) -> State {
    let protocol = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = protocol.bind(tok).unwrap();
    let content = full_text(i, side, reversed);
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
    let source: Vec<u16> = tok
        .encode(&format!(" {}", passage(i, reversed)))
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    let end = source.len() + 4;
    assert_eq!(&ids[4..end], source);
    let get = |word: &str| {
        let needle: Vec<u16> = tok
            .encode(&format!(" {word}"))
            .iter()
            .map(|&x| u16::try_from(x).unwrap())
            .collect();
        let pos = find(&ids[4..end], &needle);
        assert_eq!(
            pos.len(),
            1,
            "unambiguous value {word} at {i}, reverse {reversed}"
        );
        4 + pos[0]
    };
    let gold = get(ITEMS[2 * i + side]);
    let rival = get(ITEMS[2 * i + 1 - side]);
    let actor: Vec<u16> = tok
        .encode(&format!(" {}", ACTORS[2 * i + side]))
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    let actor_hits = find(&ids[end..], &actor);
    assert_eq!(actor_hits.len(), 1);
    let actor_start = end + actor_hits[0];
    let actor_end = actor_start + actor.len() - 1;
    let questions: Vec<_> = ids
        .iter()
        .enumerate()
        .skip(end)
        .filter_map(|(index, &v)| (v == 33).then_some(index))
        .collect();
    assert_eq!(questions.len(), 1);
    let qm = questions[0];
    assert!(end < actor_start && actor_end < qm && qm < ids.len() - 1);
    let positions = [end - 1, end, actor_start - 1, actor_end, qm, ids.len() - 1];
    assert!(positions.windows(2).all(|p| p[0] < p[1]));
    let mut queries = [[0i32; D]; 6];
    let mut seen = [false; 6];
    let mut session = m.new_session();
    let mut context_q = Vec::new();
    let mut context_c = Vec::new();
    let mut previous_q: Option<[i32; D]> = None;
    let mut previous_c: Option<[i32; D]> = None;
    for (pos, &token) in ids.iter().enumerate() {
        if pos >= 4 && pos < end {
            context_q.push(previous_q.expect("source entry has preceding query"));
            context_c.push(previous_c.expect("source entry has preceding key"));
        }
        m.step_greedy(token, &mut session).unwrap();
        let current = session.kv_last.as_ref().unwrap();
        previous_q = Some(current.q_out[..D].try_into().unwrap());
        previous_c = Some(current.c_out[..D].try_into().unwrap());
        if positions.contains(&pos) {
            let cache = session.kv_last.as_ref().unwrap();
            let q: [i32; D] = cache.q_out[..D].try_into().unwrap();
            let all: Vec<_> = (session.kv_mem.start..session.kv_mem.keys.len())
                .map(|j| kv_score(&q, &session.kv_mem.keys[j]))
                .collect();
            let top = kv_top_k(&all);
            assert_eq!(
                top.iter()
                    .map(|&(j, _)| j + session.kv_mem.start)
                    .collect::<Vec<_>>(),
                cache.picked
            );
            assert_eq!(top.iter().map(|&(_, z)| z).collect::<Vec<_>>(), cache.z);
            assert_eq!(kv_sparsemax(&cache.z).0, cache.p);
            for (index, &step) in positions.iter().enumerate() {
                if pos == step {
                    queries[index] = q;
                    seen[index] = true
                }
            }
        }
    }
    assert!(seen.into_iter().all(|x| x));
    let mut keys = vec![];
    let mut steps = vec![];
    for idx in session.kv_mem.start..session.kv_mem.keys.len() {
        let step = session.kv_mem.entry_step[idx];
        if step >= 4 && step < end {
            keys.push(session.kv_mem.keys[idx]);
            steps.push(step)
        }
    }
    assert!(keys.len() >= 8 && steps.contains(&gold) && steps.contains(&rival));
    assert_eq!(steps, (4..end).collect::<Vec<_>>());
    assert_eq!(
        keys, context_c,
        "native entry key must be wK of previous context"
    );
    assert_eq!(context_q.len(), keys.len());
    for (j, &step) in steps.iter().enumerate() {
        let index = session
            .kv_mem
            .entry_step
            .iter()
            .enumerate()
            .find(|(idx, &t)| t == step && *idx >= session.kv_mem.start)
            .unwrap()
            .0;
        assert_eq!(
            session.kv_mem.tokens[index], source[j],
            "stored original source token identity"
        );
    }
    State {
        queries,
        positions,
        keys,
        context_q,
        steps,
        gold,
    }
}
fn difference(a: &[i32; D], b: &[i32; D]) -> [i64; D] {
    let mut out = [0i64; D];
    for j in 0..D {
        out[j] = i64::from(a[j]) - i64::from(b[j]);
    }
    out
}
fn dot(a: &[i64; D], b: &[i64; D]) -> i128 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum()
}
fn norm2(a: &[i64; D]) -> i128 {
    dot(a, a)
}
fn source_rank(q: &[i32; D], keys: &[[i32; D]], goal: usize) -> (i64, usize) {
    let scores: Vec<_> = keys.iter().map(|key| kv_score(q, key)).collect();
    let z = scores[goal];
    let r = 1 + scores
        .iter()
        .enumerate()
        .filter(|&(j, &v)| v > z || (v == z && j < goal))
        .count();
    (i64::from(z), r)
}
#[derive(Clone)]
struct Pair {
    a: State,
    b: State,
}
fn pair(m: &ButterflyV4Prepared, t: &ByteBpeTokenizer, i: usize, reversed: bool) -> Pair {
    let a = capture(m, t, i, 0, reversed);
    let b = capture(m, t, i, 1, reversed);
    assert_eq!(a.keys, b.keys);
    assert_eq!(a.steps, b.steps);
    assert_eq!(
        a.context_q, b.context_q,
        "same source context query keys across paired questions"
    );
    for j in 0..3 {
        assert_eq!(
            a.queries[j], b.queries[j],
            "same text before actor must yield identical query"
        );
    }
    assert_eq!(
        a.positions[3], b.positions[3],
        "matched actor span length and address"
    );
    assert_eq!(
        a.positions[4], b.positions[4],
        "matched question-mark address"
    );
    assert_eq!(
        a.positions[5], b.positions[5],
        "matched assistant marker address"
    );
    let ka = a.steps.iter().position(|&x| x == a.gold).unwrap();
    let kb = a.steps.iter().position(|&x| x == b.gold).unwrap();
    let dk = difference(&a.keys[ka], &a.keys[kb]);
    assert!(norm2(&dk) > 0);
    Pair { a, b }
}
fn dot_i32(a: &[i32; D], b: &[i32; D]) -> i128 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum()
}
fn cosine_i32(a: &[i32; D], b: &[i32; D]) -> f64 {
    let n = dot_i32(a, a) as f64 * dot_i32(b, b) as f64;
    if n == 0.0 {
        0.0
    } else {
        dot_i32(a, b) as f64 / n.sqrt()
    }
}
fn rank_f64(scores: &[f64], target: usize) -> usize {
    let z = scores[target];
    1 + scores
        .iter()
        .enumerate()
        .filter(|(j, &v)| v.total_cmp(&z).is_gt() || (v.total_cmp(&z).is_eq() && *j < target))
        .count()
}
fn mode_metrics(pair: &Pair, mode: &str) -> serde_json::Value {
    let a = &pair.a;
    let b = &pair.b;
    let ga = a.steps.iter().position(|&x| x == a.gold).unwrap();
    let gb = b.steps.iter().position(|&x| x == b.gold).unwrap();
    assert_ne!(ga, gb);
    let query_a = &a.queries[5];
    let query_b = &b.queries[5];
    let keyset: &Vec<[i32; D]> = if mode == "same_context_wq" {
        &a.context_q
    } else {
        &a.keys
    };
    let scores = |q: &[i32; D]| -> Vec<f64> {
        keyset
            .iter()
            .map(|key| {
                if mode == "cosine_wk" {
                    cosine_i32(q, key)
                } else {
                    f64::from(kv_score(q, key))
                }
            })
            .collect()
    };
    let za = scores(query_a);
    let zb = scores(query_b);
    let ma = za[ga] - za[gb];
    let mb = zb[gb] - zb[ga];
    let ra = rank_f64(&za, ga);
    let rb = rank_f64(&zb, gb);
    if mode == "native_wk" {
        let (native_a, ar) = source_rank(query_a, &a.keys, ga);
        let (native_b, br) = source_rank(query_b, &b.keys, gb);
        assert_eq!((ra, rb), (ar, br));
        assert_eq!(za[ga], native_a as f64);
        assert_eq!(zb[gb], native_b as f64);
    }
    json!({"mode":mode,"population":keyset.len(),
        "A_gold_rank":ra,"B_gold_rank":rb,
        "A_margin":ma,"B_margin":mb,
        "A_positive":ma>0.0,"B_positive":mb>0.0,
        "reciprocal":ma>0.0&&mb>0.0,
        "both_top8":ra<=8&&rb<=8,
        "A_top8":ra<=8,"B_top8":rb<=8,
        "paired_contrast":ma+mb,"paired_positive":ma+mb>0.0})
}
fn causal_record(m: &ButterflyV4Prepared, t: &ByteBpeTokenizer, i: usize) -> serde_json::Value {
    let mut conditions = Vec::new();
    for reversed in [false, true] {
        let pair = pair(m, t, i, reversed);
        let q_cosines: Vec<f64> = pair
            .a
            .keys
            .iter()
            .zip(&pair.a.context_q)
            .map(|(wk, wq)| cosine_i32(wk, wq))
            .collect();
        let mean_cosine = q_cosines.iter().sum::<f64>() / q_cosines.len() as f64;
        let gold_a = pair.a.steps.iter().position(|&x| x == pair.a.gold).unwrap();
        let gold_b = pair.a.steps.iter().position(|&x| x == pair.b.gold).unwrap();
        let mut modes = Vec::new();
        for mode in ["native_wk", "cosine_wk", "same_context_wq"] {
            modes.push(mode_metrics(&pair, mode));
        }
        let mut sorted_cosines = q_cosines.clone();
        sorted_cosines.sort_by(|a, b| a.total_cmp(b));
        let median_cosine = sorted_cosines[sorted_cosines.len() / 2];
        conditions.push(json!({
            "source_order_reversed":reversed,
            "source_token_count":pair.a.keys.len(),
            "key_equals_prior_wk_count":pair.a.keys.len(),
            "prior_wq_equals_wk_count":pair.a.keys.iter().zip(&pair.a.context_q)
                .filter(|(a,b)|a==b).count(),
            "mean_cosine_prior_wq_vs_wk":mean_cosine,
            "median_cosine_prior_wq_vs_wk":median_cosine,
            "gold_A_prior_wq_wk_cosine":q_cosines[gold_a],
            "gold_B_prior_wq_wk_cosine":q_cosines[gold_b],
            "gold_A_step":pair.a.gold,"gold_B_step":pair.b.gold,
            "modes":modes
        }));
    }
    json!({"article":i,"split":split(i),"conditions":conditions})
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "USAGE: s19 TOKENIZER CHECKPOINT");
    let tb = fs::read(&args[1]).unwrap();
    let cb = fs::read(&args[2]).unwrap();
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
    for i in 0..TOTAL {
        println!("{}", causal_record(&model, &tok, i));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry_antisymmetric() {
        let a = [50; D];
        let b = [30; D];
        let da = difference(&a, &b);
        let db = difference(&b, &a);
        assert_eq!(dot(&da, &db), -norm2(&da));
    }
    #[test]
    fn roster_split() {
        assert_eq!((TRAIN, DEV, TOTAL), (6, 2, 10));
        assert_eq!(ACTORS.len(), ITEMS.len());
    }
    #[test]
    fn no_duplicate_roster() {
        use std::collections::BTreeSet;
        assert_eq!(ACTORS.iter().copied().collect::<BTreeSet<_>>().len(), 20);
        assert_eq!(ITEMS.iter().copied().collect::<BTreeSet<_>>().len(), 20);
    }
}
