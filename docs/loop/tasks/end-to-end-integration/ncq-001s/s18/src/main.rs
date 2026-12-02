//! NCQ-001S.16: semantic-boundary query geometry, historically exposed S.14 corpus.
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

const ACTORS: [&str; 60] = [
    "Adrian",
    "Bianca",
    "Celeste",
    "Damien",
    "Evelyn",
    "Gabriel",
    "Helena",
    "Isabelle",
    "Julian",
    "Katherine",
    "Lucille",
    "Matilda",
    "Nathaniel",
    "Penelope",
    "Rafael",
    "Sebastian",
    "Theresa",
    "Valerie",
    "William",
    "Zachary",
    "Alexandra",
    "Beatrice",
    "Caroline",
    "Dominic",
    "Eleanor",
    "Florence",
    "Gregory",
    "Harrison",
    "Josephine",
    "Lawrence",
    "Madeline",
    "Nicholas",
    "Patricia",
    "Rebecca",
    "Samuel",
    "Theodore",
    "Vanessa",
    "Benjamin",
    "Cecilia",
    "Daniel",
    "Edward",
    "Frances",
    "George",
    "Harriet",
    "James",
    "Jennifer",
    "Kevin",
    "Laura",
    "Margaret",
    "Michael",
    "Olivia",
    "Patrick",
    "Rachel",
    "Sarah",
    "Thomas",
    "Victoria",
    "Walter",
    "Alexander",
    "Bridget",
    "Catherine",
];
const ITEMS: [&str; 60] = [
    "diamond",
    "acorn",
    "peanut",
    "cocoa",
    "tea",
    "sugar",
    "salt",
    "flour",
    "wheat",
    "oat",
    "rice",
    "corn",
    "apple",
    "banana",
    "orange",
    "lemon",
    "lime",
    "peach",
    "pear",
    "melon",
    "strawberry",
    "tomato",
    "carrot",
    "potato",
    "onion",
    "pepper",
    "cookie",
    "pastry",
    "muffin",
    "chocolate",
    "candy",
    "honey",
    "jam",
    "jelly",
    "cream",
    "cheese",
    "yogurt",
    "butter",
    "milk",
    "juice",
    "water",
    "soup",
    "pizza",
    "pasta",
    "spaghetti",
    "bread",
    "sandwich",
    "salad",
    "steak",
    "turkey",
    "chicken",
    "fish",
    "shrimp",
    "oyster",
    "crab",
    "waffle",
    "cereal",
    "pie",
    "avocado",
    "broccoli",
];
const TRAIN: usize = 18;
const DEV: usize = 6;
const TOTAL: usize = 30;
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

const STAGES: [&str; 6] = [
    "passage_end",
    "question_open",
    "before_actor",
    "actor_end",
    "question_mark",
    "assistant_end",
];
#[derive(Clone)]
struct State {
    queries: [[i32; D]; 6],
    positions: [usize; 6],
    keys: Vec<[i32; D]>,
    steps: Vec<usize>,
    gold: usize,
    rival: usize,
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
    for (pos, &token) in ids.iter().enumerate() {
        m.step_greedy(token, &mut session).unwrap();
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
    State {
        queries,
        positions,
        keys,
        steps,
        gold,
        rival,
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
fn cosine(a: &[i64; D], b: &[i64; D]) -> f64 {
    let x = norm2(a) as f64 * norm2(b) as f64;
    if x == 0.0 {
        0.0
    } else {
        dot(a, b) as f64 / x.sqrt()
    }
}
fn l1(a: &[i32; D], b: &[i32; D]) -> i64 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| (i64::from(x) - i64::from(y)).abs())
        .sum()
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
    i: usize,
    a: State,
    b: State,
    delta_key: [i64; D],
}
fn pair(m: &ButterflyV4Prepared, t: &ByteBpeTokenizer, i: usize, reversed: bool) -> Pair {
    let a = capture(m, t, i, 0, reversed);
    let b = capture(m, t, i, 1, reversed);
    assert_eq!(a.keys, b.keys);
    assert_eq!(a.steps, b.steps);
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
    Pair {
        i,
        a,
        b,
        delta_key: dk,
    }
}
fn diagnostic(pair: &Pair, unrelated: &[i64; D]) -> serde_json::Value {
    let a = &pair.a;
    let b = &pair.b;
    let a_gold = a.steps.iter().position(|&x| x == a.gold).unwrap();
    let b_gold = b.steps.iter().position(|&x| x == b.gold).unwrap();
    let a_other = a.steps.iter().position(|&x| x == a.rival).unwrap();
    let b_other = b.steps.iter().position(|&x| x == b.rival).unwrap();
    assert_eq!(a_gold, b_other);
    assert_eq!(b_gold, a_other);
    let mut stages = Vec::new();
    for j in 0..6 {
        let da = difference(&a.queries[j], &b.queries[j]);
        let inner = dot(&da, &pair.delta_key);
        let (ags, ar) = source_rank(&a.queries[j], &a.keys, a_gold);
        let (ars, _) = source_rank(&a.queries[j], &a.keys, a_other);
        let (bgs, br) = source_rank(&b.queries[j], &b.keys, b_gold);
        let (brs, _) = source_rank(&b.queries[j], &b.keys, b_other);
        let ma = ags - ars;
        let mb = bgs - brs;
        let ql1 = l1(&a.queries[j], &b.queries[j]);
        let la = if j == 0 {
            0
        } else {
            l1(&a.queries[j], &a.queries[j - 1])
        };
        let lb = if j == 0 {
            0
        } else {
            l1(&b.queries[j], &b.queries[j - 1])
        };
        stages.push(json!({
          "stage":STAGES[j],"step_A":a.positions[j],"step_B":b.positions[j],
          "query_difference_l1":ql1,
          "query_A_change_from_previous_stage_l1":la,
          "query_B_change_from_previous_stage_l1":lb,
          "paired_dot":inner.to_string(),
          "paired_dot_sign":inner.signum(),
          "paired_cosine":cosine(&da,&pair.delta_key),
          "A_margin_gold_minus_other":ma,"B_margin_gold_minus_other":mb,
          "A_gold_rank":ar,"B_gold_rank":br,
          "both_reciprocal":ma>0&&mb>0,
          "both_gold_top8":ar<=8&&br<=8,
          "question_swapped_sign":(-inner).signum(),
          "question_blind_sign":0,
          "unrelated_key_dot":dot(&da,unrelated).to_string(),
          "unrelated_key_cosine":cosine(&da,unrelated)
        }));
    }
    json!({"article":pair.i,"split":split(pair.i),
      "gold_A_step":a.gold,"gold_B_step":b.gold,
      "question_actor_boundary_steps":[a.positions[3],b.positions[3]],
      "source_delta_norm2":norm2(&pair.delta_key).to_string(),
      "stages":stages})
}
fn manifest(roster_sha: &str, code_sha: &str) -> serde_json::Value {
    json!({"schema":"ncq001s18/1","roster_sha":roster_sha,"code_sha":code_sha,
  "tokenizer_sha":"a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
  "checkpoint_sha":"672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e",
  "train_articles":TRAIN,"dev_articles":DEV,"test_articles":TOTAL-TRAIN-DEV})
}
fn roster_digest() -> String {
    let text = (0..TOTAL)
        .flat_map(|i| {
            (0..2).flat_map(move |side| {
                (0..2).map(move |order| {
                    format!(
                        "{}|{i}|{side}|{order}|{}|{}|{}",
                        split(i),
                        ACTORS[2 * i + side],
                        ITEMS[2 * i + side],
                        full_text(i, side, order == 1)
                    )
                })
            })
        })
        .collect::<Vec<_>>()
        .join("\n");
    sha(text.as_bytes())
}
fn causal_record(m: &ButterflyV4Prepared, t: &ByteBpeTokenizer, i: usize) -> serde_json::Value {
    let mut observations = Vec::new();
    for reversed in [false, true] {
        let p = pair(m, t, i, reversed);
        let q0 = &p.a.queries[3];
        let q1 = &p.b.queries[3];
        let original = diagnostic(&p, &p.delta_key);
        // The full original native prompt is deterministic and cannot be modified by
        // a hypothetical suffix without changing its causal future. Actor-end state is
        // the exact same state used by the downstream native punctuation and marker.
        let d_actor = l1(q0, q1);
        assert!(d_actor > 0);
        let entry = serde_json::json!({"reversed":reversed,"actor_pair_l1":d_actor,
     "actor_A_step":p.a.positions[3],"actor_B_step":p.b.positions[3],
     "suffix_actor_to_question_A_l1":l1(&p.a.queries[3],&p.a.queries[4]),
     "suffix_actor_to_question_B_l1":l1(&p.b.queries[3],&p.b.queries[4]),
     "suffix_question_to_assistant_A_l1":l1(&p.a.queries[4],&p.a.queries[5]),
     "suffix_question_to_assistant_B_l1":l1(&p.b.queries[4],&p.b.queries[5]),
     "trace":original});
        observations.push(entry);
    }
    let rec0 = &observations[0]["trace"]["stages"];
    let rec1 = &observations[1]["trace"]["stages"];
    let order_a0 = rec0[3]["A_margin_gold_minus_other"].as_i64().unwrap() > 0;
    let order_a1 = rec1[3]["A_margin_gold_minus_other"].as_i64().unwrap() > 0;
    let end0 = rec0[5]["both_reciprocal"].as_bool().unwrap();
    let end1 = rec1[5]["both_reciprocal"].as_bool().unwrap();
    json!({"article":i,"split":split(i),"conditions":observations,
  "both_source_orders_final_reciprocal":end0&&end1,
  "actor_A_preference_flips_under_order":order_a0!=order_a1})
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(
        args.len(),
        6,
        "USAGE: s18 preflight|test TOKENIZER CHECKPOINT SOURCE_PATH SCRATCH"
    );
    let mode = &args[1];
    let tb = fs::read(&args[2]).unwrap();
    let cb = fs::read(&args[3]).unwrap();
    assert_eq!(
        sha(&tb),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(
        sha(&cb),
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    let source_bytes = fs::read(&args[4]).unwrap();
    let expected = manifest(&roster_digest(), &sha(&source_bytes));
    let scratch = std::path::Path::new(&args[5]);
    fs::create_dir_all(scratch).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let m = ButterflyV4Prepared::from_model(&ButterflyV4Model::from_bytes(&cb).unwrap()).unwrap();
    let seal = scratch.join("S18-PREFLIGHT.json");
    if mode == "preflight" {
        assert!(!seal.exists(), "preflight already sealed");
        for i in 0..TRAIN + DEV {
            println!("{}", causal_record(&m, &tok, i));
        }
        use std::io::Write;
        let mut bytes = serde_json::to_vec_pretty(&expected).unwrap();
        bytes.push(b'\n');
        fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&seal)
            .unwrap()
            .write_all(&bytes)
            .unwrap();
        eprintln!("PRETEST_SHA={}", sha(&bytes));
    } else if mode == "test" {
        let bytes = fs::read(&seal).expect("preflight seal missing");
        let prior: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(prior, expected);
        use std::io::Write;
        fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(scratch.join("TEST-OPENED.lock"))
            .expect("TEST already opened")
            .write_all(sha(&bytes).as_bytes())
            .unwrap();
        for i in TRAIN + DEV..TOTAL {
            println!("{}", causal_record(&m, &tok, i));
        }
        eprintln!("TEST_SHA={}", sha(&bytes));
    } else {
        panic!("unknown mode");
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
        assert_eq!((TRAIN, DEV, TOTAL), (18, 6, 30));
        assert_ne!(roster_digest(), "");
    }
    #[test]
    fn no_duplicate_roster() {
        use std::collections::BTreeSet;
        assert_eq!(ACTORS.iter().copied().collect::<BTreeSet<_>>().len(), 60);
        assert_eq!(ITEMS.iter().copied().collect::<BTreeSet<_>>().len(), 60);
    }
}
