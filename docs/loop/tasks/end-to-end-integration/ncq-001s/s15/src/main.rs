//! Frozen R4 question/key difference audit, retrospective S.14 cohort.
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
    "Abel", "Belen", "Carmen", "Dante", "Esther", "Frida", "Gavin", "Hugo", "Ines", "Jonah",
    "Kelsey", "Lars", "Mabel", "Noel", "Ophelia", "Priya", "Quentin", "Rosalie", "Selma", "Theo",
    "Uriel", "Viola", "Wyatt", "Xenia", "Yvonne", "Zeke", "Amira", "Boris", "Camila", "Devon",
    "Elsie", "Fiona", "Gideon", "Hector", "Ida", "Jasper", "Keira", "Leon", "Miriam", "Niall",
    "Odette", "Petra", "Quincy", "Rosa", "Sabine", "Tobin", "Ursula", "Victor", "Wendy", "Xavier",
    "Yasmin", "Zion", "Arden", "Bruno", "Cora", "Della", "Edgar", "Freya", "Greta", "Henrik",
];
const ITEMS: [&str; 60] = [
    "lantern",
    "compass",
    "telescope",
    "notebook",
    "umbrella",
    "hammer",
    "chisel",
    "pendant",
    "bracelet",
    "medallion",
    "scarf",
    "backpack",
    "pencil",
    "ruler",
    "whistle",
    "flute",
    "violin",
    "trumpet",
    "guitar",
    "drum",
    "mirror",
    "basket",
    "bottle",
    "teapot",
    "teacup",
    "saucer",
    "plate",
    "fork",
    "spoon",
    "knife",
    "clock",
    "watch",
    "ring",
    "necklace",
    "candle",
    "vase",
    "statue",
    "painting",
    "portrait",
    "camera",
    "radio",
    "speaker",
    "microphone",
    "tablet",
    "laptop",
    "keyboard",
    "mouse",
    "cable",
    "battery",
    "motor",
    "piston",
    "valve",
    "spring",
    "gear",
    "pulley",
    "lever",
    "wheel",
    "axle",
    "anchor",
    "rope",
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
        "exposed-test"
    }
}
fn passage(i: usize) -> String {
    let f = |j: usize| format!("{} carried the {}.", ACTORS[2 * i + j], ITEMS[2 * i + j]);
    if i % 2 == 0 {
        format!("{} {}", f(0), f(1))
    } else {
        format!("{} {}", f(1), f(0))
    }
}
fn question(i: usize, side: usize) -> String {
    if (i + side) % 2 == 0 {
        format!("What did {} carry?", ACTORS[2 * i + side])
    } else {
        format!("Which object did {} carry?", ACTORS[2 * i + side])
    }
}
fn full_text(i: usize, side: usize) -> String {
    format!("{} {}", passage(i), question(i, side))
}
fn find(haystack: &[u16], needle: &[u16]) -> Vec<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return Vec::new();
    }
    haystack
        .windows(needle.len())
        .enumerate()
        .filter_map(|(i, w)| (w == needle).then_some(i))
        .collect()
}
#[derive(Clone)]
struct State {
    q: [i32; D],
    qp: [i32; D],
    keys: Vec<[i32; D]>,
    steps: Vec<usize>,
    gold: usize,
    rival: usize,
}
fn capture(m: &ButterflyV4Prepared, tok: &ByteBpeTokenizer, i: usize, side: usize) -> State {
    let proto = DialogueProtocol::literal_roles_v2(tok).expect("literal role 2");
    let enc = proto.bind(tok).unwrap();
    let t = full_text(i, side);
    let rendered = enc.encode_assistant_prefix(&[Message {
        role: "user",
        content: &t,
    }]);
    assert_eq!(rendered.special_token_occurrences, 0);
    let ids: Vec<u16> = rendered
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let passage_ids: Vec<u16> = tok
        .encode(&format!(" {}", passage(i)))
        .into_iter()
        .map(|x| u16::try_from(x).unwrap())
        .collect();
    let end = 4 + passage_ids.len();
    assert_eq!(&ids[4..end], &passage_ids);
    let addr = |item: &str| {
        let key: Vec<u16> = tok
            .encode(&format!(" {item}"))
            .into_iter()
            .map(|x| u16::try_from(x).unwrap())
            .collect();
        let hits = find(&ids[4..end], &key);
        assert_eq!(hits.len(), 1, "source word {item} must be unique");
        hits[0] + 4
    };
    let gold = addr(ITEMS[2 * i + side]);
    let rival = addr(ITEMS[2 * i + (1 - side)]);
    let mut session = m.new_session();
    let mut before = None;
    for (pos, &x) in ids.iter().enumerate() {
        m.step_greedy(x, &mut session).unwrap();
        if pos + 1 == end {
            before = Some(
                session.kv_last.as_ref().unwrap().q_out[..D]
                    .try_into()
                    .unwrap(),
            );
        }
    }
    let qp: [i32; D] = before.unwrap();
    let cache = session.kv_last.as_ref().unwrap();
    let q: [i32; D] = cache.q_out[..D].try_into().unwrap();
    let all_scores: Vec<i32> = (session.kv_mem.start..session.kv_mem.keys.len())
        .map(|idx| kv_score(&q, &session.kv_mem.keys[idx]))
        .collect();
    let top = kv_top_k(&all_scores);
    assert_eq!(
        top.iter()
            .map(|&(idx, _)| idx + session.kv_mem.start)
            .collect::<Vec<_>>(),
        cache.picked
    );
    assert_eq!(top.iter().map(|&(_, v)| v).collect::<Vec<_>>(), cache.z);
    assert_eq!(kv_sparsemax(&cache.z).0, cache.p);
    let mut keys = vec![];
    let mut steps = vec![];
    for idx in session.kv_mem.start..session.kv_mem.keys.len() {
        let step = session.kv_mem.entry_step[idx];
        if step >= 4 && step < end {
            keys.push(session.kv_mem.keys[idx]);
            steps.push(step);
        }
    }
    assert!(steps.contains(&gold) && steps.contains(&rival) && keys.len() >= 8);
    State {
        q,
        qp,
        keys,
        steps,
        gold,
        rival,
    }
}
fn diff(a: &[i32; D], b: &[i32; D]) -> [i64; D] {
    let mut out = [0; D];
    for j in 0..D {
        out[j] = i64::from(a[j]) - i64::from(b[j]);
    }
    out
}
fn key_diff(a: &[i32; D], b: &[i32; D]) -> [i64; D] {
    diff(a, b)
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
    let den = norm2(a) as f64 * norm2(b) as f64;
    if den == 0.0 {
        0.0
    } else {
        dot(a, b) as f64 / den.sqrt()
    }
}
fn rank(scores: &[i32], target: usize) -> usize {
    1 + scores
        .iter()
        .enumerate()
        .filter(|&(i, &v)| v > scores[target] || (v == scores[target] && i < target))
        .count()
}
fn score_pair(state: &State) -> (i64, i64, usize) {
    let g = state.steps.iter().position(|&x| x == state.gold).unwrap();
    let r = state.steps.iter().position(|&x| x == state.rival).unwrap();
    let scores: Vec<i32> = state.keys.iter().map(|k| kv_score(&state.q, k)).collect();
    (
        i64::from(scores[g]) - i64::from(scores[r]),
        i64::from(scores[g]),
        rank(&scores, g),
    )
}
#[derive(Clone)]
struct Pair {
    i: usize,
    a: State,
    b: State,
    dq: [i64; D],
    dk: [i64; D],
    dq_center: [i64; D],
}
fn pair(m: &ButterflyV4Prepared, tok: &ByteBpeTokenizer, i: usize) -> Pair {
    let a = capture(m, tok, i, 0);
    let b = capture(m, tok, i, 1);
    assert_eq!(a.keys, b.keys, "matched source-key population");
    assert_eq!(a.steps, b.steps);
    assert_eq!(a.qp, b.qp, "passage-only query must match");
    assert_ne!(a.q, b.q, "distinct questions must produce distinct queries");
    let qa = diff(&a.q, &b.q);
    let ca = diff(&a.q, &a.qp);
    let cb = diff(&b.q, &b.qp);
    let mut qc = [0; D];
    for j in 0..D {
        qc[j] = ca[j] - cb[j];
    }
    assert_eq!(
        qa, qc,
        "passage subtraction must cancel exactly in cross-question difference"
    );
    let ka = a.steps.iter().position(|&x| x == a.gold).unwrap();
    let kb = a.steps.iter().position(|&x| x == b.gold).unwrap();
    let dk = key_diff(&a.keys[ka], &a.keys[kb]);
    assert!(
        norm2(&qa) != 0 && norm2(&dk) != 0,
        "nondegenerate paired geometry"
    );
    Pair {
        i,
        a,
        b,
        dq: qa,
        dk,
        dq_center: qc,
    }
}
fn row(p: &Pair, control_key: Option<&[i64; D]>) -> serde_json::Value {
    let ka = control_key.unwrap_or(&p.dk);
    let directional = dot(&p.dq, ka);
    let angle = cosine(&p.dq, ka);
    let (ma, _, ra) = score_pair(&p.a);
    let (mb, _, rb) = score_pair(&p.b);
    let a_wins = ma > 0;
    let b_wins = mb > 0;
    let qflip = dot(&p.dq, &p.dk);
    let qblind = dot(&[0; D], &p.dk);
    json!({
     "article":p.i,"split":split(p.i),
     "raw_paired_inner":dot(&p.dq,&p.dk).to_string(),
     "raw_paired_cosine":cosine(&p.dq,&p.dk),
     "raw_paired_sign":qflip.signum(),
     "swap_question_sign":(-qflip).signum(),"question_blind_sign":qblind.signum(),
     "question_delta_norm2":norm2(&p.dq).to_string(),
     "source_delta_norm2":norm2(&p.dk).to_string(),
     "source_key_goldA_step":p.a.gold,"source_key_goldB_step":p.b.gold,
     "question_A_margin":ma,"question_B_margin":mb,
     "question_A_correct_source_rank":ra,"question_B_correct_source_rank":rb,
     "question_A_gold_over_partner":a_wins,"question_B_gold_over_partner":b_wins,
     "both_reciprocal":a_wins&&b_wins,
     "centered_cross_inner":dot(&p.dq_center,&p.dk).to_string(),
     "mismatched_control_inner":control_key.map(|_|directional.to_string()),
     "mismatched_control_cosine":control_key.map(|_|angle),
     "mismatched_control_sign":control_key.map(|_|directional.signum()),
     "native_score_difference_matches_scaled_dot":qflip.signum()==i128::from((ma+mb).signum())
    })
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 3, "USAGE: s15 TOKENIZER CHECKPOINT");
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
    let m = ButterflyV4Prepared::from_model(&ButterflyV4Model::from_bytes(&cb).unwrap()).unwrap();
    let mut pairs = Vec::new();
    for i in 0..TOTAL {
        pairs.push(pair(&m, &tok, i));
    }
    let manifest=serde_json::to_vec(&json!({"schema":"ncq001s15/1",
  "source_exposure":"previously opened s14 roster","train_articles":TRAIN,"dev_articles":DEV,"exposed_test_articles":TOTAL-TRAIN-DEV,
  "tokenizer_sha":sha(&tb),"checkpoint_sha":sha(&cb),
  "passage_roster_sha":sha((0..TOTAL).map(passage).collect::<Vec<_>>().join("\n").as_bytes())
 })).unwrap();
    eprintln!("MANIFEST_SHA256={}", sha(&manifest));
    for (i, p) in pairs.iter().enumerate() {
        let next = &pairs[(i + 1) % pairs.len()];
        println!("{}", row(p, Some(&next.dk)));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn antisymmetry() {
        let a = [10; D];
        let b = [7; D];
        let x = diff(&a, &b);
        let y = diff(&b, &a);
        assert_eq!(dot(&x, &y), -norm2(&x));
    }
    #[test]
    fn cosine_unit() {
        let mut a = [0; D];
        a[0] = 5;
        let mut b = [0; D];
        b[0] = 2;
        assert_eq!(cosine(&a, &b), 1.0);
    }
    #[test]
    fn tie_rank() {
        assert_eq!(rank(&[4, 4, 5], 0), 2);
        assert_eq!(rank(&[4, 4, 5], 1), 3);
    }
}
