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
    "Avery", "Blake", "Celine", "Drake", "Edith", "Flynn", "Giselle", "Holden", "Imani", "Jorah",
    "Kaia", "Lionel", "Maeve", "Nestor", "Olive", "Porter", "Quinn", "Reese", "Stella", "Tristan",
    "Unair", "Vance", "Willow", "Xander", "Yara", "Zubin", "Aria", "Bennett", "Clara", "Dorian",
    "Ember", "Finley", "Gloria", "Harlan", "Isla", "Jensen", "Kendra", "Levi", "Morgan", "Nolan",
    "Piper", "Quade", "Roslyn", "Serena", "Tate", "Una", "Vaughn", "Wren", "Xyla", "Yvette",
    "Zevin", "Alina", "Brody", "Corinne", "Declan", "Etta", "Ford", "Gemma", "Heath", "Ingrid",
];
const ITEMS: [&str; 60] = [
    "ticket",
    "marble",
    "pebble",
    "shell",
    "coin",
    "gem",
    "mug",
    "cup",
    "medal",
    "trophy",
    "helmet",
    "feather",
    "button",
    "carpet",
    "package",
    "envelope",
    "letter",
    "stamp",
    "folder",
    "paper",
    "eraser",
    "crayon",
    "chalk",
    "towel",
    "blanket",
    "pillow",
    "mattress",
    "curtain",
    "collar",
    "glove",
    "mitten",
    "jacket",
    "sweater",
    "vest",
    "zipper",
    "boot",
    "shoe",
    "brush",
    "comb",
    "soap",
    "lotion",
    "powder",
    "diary",
    "journal",
    "magazine",
    "newspaper",
    "novel",
    "poem",
    "story",
    "pan",
    "pot",
    "tray",
    "trunk",
    "chest",
    "jewel",
    "box",
    "cube",
    "needle",
    "pin",
    "cushion",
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
fn passage(i: usize) -> String {
    let f = |j: usize| format!("{} carried the {}.", ACTORS[2 * i + j], ITEMS[2 * i + j]);
    if i % 2 == 0 {
        format!("{} {}", f(0), f(1))
    } else {
        format!("{} {}", f(1), f(0))
    }
}
fn question(i: usize, side: usize) -> String {
    format!("What did {} carry?", ACTORS[2 * i + side])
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
fn capture(m: &ButterflyV4Prepared, tok: &ByteBpeTokenizer, i: usize, side: usize) -> State {
    let protocol = DialogueProtocol::literal_roles_v2(tok).expect("literal roles v2");
    let encoder = protocol.bind(tok).expect("tokenizer bound");
    let text = full_text(i, side);
    let rendered = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: &text,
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
    let addr = |word: &str| {
        let key: Vec<u16> = tok
            .encode(&format!(" {word}"))
            .into_iter()
            .map(|x| u16::try_from(x).unwrap())
            .collect();
        let hits = find(&ids[4..end], &key);
        assert_eq!(hits.len(), 1, "source value {word} must occur once");
        hits[0] + 4
    };
    let gold = addr(ITEMS[2 * i + side]);
    let rival = addr(ITEMS[2 * i + (1 - side)]);
    assert_ne!(gold, rival);
    let name_ids: Vec<u16> = tok
        .encode(&format!(" {}", ACTORS[2 * i + side]))
        .into_iter()
        .map(|x| u16::try_from(x).unwrap())
        .collect();
    let names = find(&ids[end..], &name_ids);
    assert_eq!(
        names.len(),
        1,
        "unique actor name in question suffix, article {i}, side {side}: {names:?}"
    );
    let name_start = end + names[0];
    let name_end = name_start + name_ids.len() - 1;
    let question_marks: Vec<usize> = ids
        .iter()
        .enumerate()
        .skip(end)
        .filter_map(|(idx, &x)| (x == 33).then_some(idx))
        .collect();
    assert_eq!(question_marks.len(), 1, "exactly one original '?' token");
    let mark = question_marks[0];
    assert!(end < name_start && name_end < mark && mark < ids.len() - 1);
    let positions = [end - 1, end, name_start - 1, name_end, mark, ids.len() - 1];
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "milestones strictly ordered: {positions:?}"
    );
    let mut s = m.new_session();
    let mut queries = [[0i32; D]; 6];
    let mut seen = [false; 6];
    for (pos, &token) in ids.iter().enumerate() {
        m.step_greedy(token, &mut s).unwrap();
        if positions.contains(&pos) {
            let c = s.kv_last.as_ref().unwrap();
            let q: [i32; D] = c.q_out[..D].try_into().unwrap();
            let scores: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len())
                .map(|j| kv_score(&q, &s.kv_mem.keys[j]))
                .collect();
            let top = kv_top_k(&scores);
            assert_eq!(
                top.iter()
                    .map(|&(j, _)| j + s.kv_mem.start)
                    .collect::<Vec<_>>(),
                c.picked
            );
            assert_eq!(top.iter().map(|&(_, z)| z).collect::<Vec<_>>(), c.z);
            assert_eq!(kv_sparsemax(&c.z).0, c.p);
            for (j, &milestone) in positions.iter().enumerate() {
                if milestone == pos {
                    queries[j] = q;
                    seen[j] = true;
                }
            }
        }
    }
    assert!(seen.into_iter().all(|v| v));
    let mut keys = Vec::new();
    let mut steps = Vec::new();
    for idx in s.kv_mem.start..s.kv_mem.keys.len() {
        let step = s.kv_mem.entry_step[idx];
        if step >= 4 && step < end {
            keys.push(s.kv_mem.keys[idx]);
            steps.push(step);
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
fn pair(m: &ButterflyV4Prepared, t: &ByteBpeTokenizer, i: usize) -> Pair {
    let a = capture(m, t, i, 0);
    let b = capture(m, t, i, 1);
    assert_eq!(
        a.keys, b.keys,
        "native source keys same for paired questions"
    );
    assert_eq!(a.steps, b.steps, "original source positions unchanged");
    assert_eq!(a.queries[0], b.queries[0], "passage state common");
    assert_eq!(a.positions[1], b.positions[1]);
    assert_eq!(a.positions[2], b.positions[2]);
    assert_eq!(a.queries[1], b.queries[1], "same first question token");
    assert_eq!(a.queries[2], b.queries[2], "same pre-actor question state");
    let ga = a.steps.iter().position(|&x| x == a.gold).unwrap();
    let gb = a.steps.iter().position(|&x| x == b.gold).unwrap();
    let dk = difference(&a.keys[ga], &a.keys[gb]);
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
    json!({"schema":"ncq001s17/1","roster_sha":roster_sha,"code_sha":code_sha,
      "checkpoint_sha":"672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e",
      "tokenizer_sha":"a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
      "train_articles":18,"dev_articles":6,"test_articles":6})
}
fn roster_digest() -> String {
    let text = (0..TOTAL)
        .flat_map(|i| {
            (0..2).map(move |side| {
                format!(
                    "{}|{i}|{side}|{}|{}|{}",
                    split(i),
                    ACTORS[2 * i + side],
                    ITEMS[2 * i + side],
                    full_text(i, side)
                )
            })
        })
        .collect::<Vec<_>>()
        .join("\n");
    sha(text.as_bytes())
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(
        args.len(),
        6,
        "USAGE: s17 preflight|test TOKENIZER CHECKPOINT SOURCE_PATH SCRATCH_DIR"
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
    let code_sha = sha(&source_bytes);
    let roster_sha = roster_digest();
    let expected = manifest(&roster_sha, &code_sha);
    let scratch = std::path::Path::new(&args[5]);
    fs::create_dir_all(scratch).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let m = ButterflyV4Prepared::from_model(&ButterflyV4Model::from_bytes(&cb).unwrap()).unwrap();
    let seal = scratch.join("S17-PREFLIGHT.json");
    if mode == "preflight" {
        assert!(!seal.exists(), "preflight already sealed; refuse re-run");
        for i in 0..TRAIN + DEV {
            let p = pair(&m, &tok, i);
            let unrelated = &p.delta_key;
            println!("{}", diagnostic(&p, unrelated));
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
        eprintln!("PRE-TEST-SEAL-SHA={}", sha(&bytes));
    } else if mode == "test" {
        let previous = fs::read(&seal).expect("preflight required before opening TEST");
        let v: serde_json::Value = serde_json::from_slice(&previous).unwrap();
        assert_eq!(v, expected, "source or roster drift after preflight");
        use std::io::Write;
        fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(scratch.join("TEST-OPENED.lock"))
            .expect("TEST already opened")
            .write_all(sha(&previous).as_bytes())
            .unwrap();
        for i in TRAIN + DEV..TOTAL {
            let p = pair(&m, &tok, i);
            println!("{}", diagnostic(&p, &p.delta_key));
        }
        eprintln!("TEST-SEAL-SHA={}", sha(&previous));
    } else {
        panic!("unsupported mode")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_difference() {
        assert_eq!(difference(&[7; D], &[7; D]), [0i64; D]);
    }
    #[test]
    fn cosine_collinear() {
        let mut a = [0i64; D];
        a[5] = 7;
        let mut b = [0i64; D];
        b[5] = 2;
        assert_eq!(cosine(&a, &b), 1.0);
    }
    #[test]
    fn source_ranks_tie() {
        let keys = [[32768; D], [32768; D], [65536; D]];
        let q = [32768; D];
        assert_eq!(source_rank(&q, &keys, 0).1, 2);
        assert_eq!(source_rank(&q, &keys, 1).1, 3);
    }
}
