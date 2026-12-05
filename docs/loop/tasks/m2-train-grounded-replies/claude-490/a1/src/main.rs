//! claude-490 A1: actor-end frame read on the frozen UORBFY04 checkpoint (see A1-PROTOCOL.md).
//! Prompt construction follows Codex S59 `sample()`; frame extraction follows Codex S26 `case()`.
//! Integer only: no softmax, no matmul, no trained parameter, no gold index in the score.
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_floor_div, kv_score, KV_KEY_DIM},
    butterfly_rotor::isqrt_u64,
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const D: usize = KV_KEY_DIM;
const M_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const S26_SHA: &str = "e435196d057944ce5c390cdfa42116f4d11c2717ecb8769d61e9cd365489cce6";
const TRAIN: [usize; 3] = [0, 2, 3];
const HELDOUT: [usize; 3] = [1, 4, 5];
const ONE_Q15: i64 = 1 << 15;

fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn one(h: &[u16], n: &[u16]) -> usize {
    let f: Vec<_> = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, x)| (x == n).then_some(i))
        .collect();
    assert_eq!(f.len(), 1, "registered span must be unique");
    f[0]
}
fn tokenize(tok: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    tok.encode(s)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}

type F = [i32; D];
struct Case {
    article: usize,
    side: usize,
    reverse: bool,
    swap: bool,
    write: [F; 2],    // actor-end frame per actor side
    read: F,          // question actor-end frame
    final_n: F,       // assistant-end frame (D1)
    native: [i32; 2], // native kv_score of q_out at assistant end vs stored value keys (D3)
}
fn frame(v: &[i32]) -> F {
    v[..D].try_into().unwrap()
}

/// S59 `sample()` prompt + S26 `case()` frame extraction on the frozen model.
fn run_case(
    p: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    a: usize,
    side: usize,
    rev: bool,
    swap: bool,
) -> Case {
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let enc = proto.bind(tok).unwrap();
    let e = enc.encode_assistant_prefix(&[Message {
        role: "user",
        content: &text(a, side, rev, swap),
    }]);
    assert_eq!(e.special_token_occurrences, 0);
    let ids: Vec<u16> = e
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let src = tokenize(tok, &format!(" {}", passage(a, rev, swap)));
    let end = 4 + src.len();
    assert_eq!(&ids[4..end], src.as_slice());
    let mut actor_end = [0usize; 2];
    let mut value_step = [0usize; 2];
    let mut last_tok = [0u16; 2];
    for s in 0..2 {
        let name = tokenize(tok, &format!(" {}", ACTORS[2 * a + s]));
        let word = tokenize(
            tok,
            &format!(" {}", VALUES[2 * a + (s ^ usize::from(swap))]),
        );
        assert_eq!(word.len(), 1, "value must be single BPE");
        actor_end[s] = 4 + one(&ids[4..end], &name) + name.len() - 1;
        value_step[s] = 4 + one(&ids[4..end], &word);
        assert!(actor_end[s] < value_step[s]);
        last_tok[s] = *name.last().unwrap();
    }
    assert_eq!(last_tok[0], last_tok[1], "shared final actor subtoken");
    let qname = tokenize(tok, &format!(" {}", ACTORS[2 * a + side]));
    let q_end = end + one(&ids[end..], &qname) + qname.len() - 1;
    let last = ids.len() - 1;
    assert!(q_end < last);
    let mut sess = p.new_session();
    let mut hist = Vec::with_capacity(ids.len());
    for (pos, &id) in ids.iter().enumerate() {
        p.step_greedy(id, &mut sess).unwrap();
        let c = sess.kv_last.as_ref().expect("KV active");
        assert_eq!(c.step, pos);
        hist.push(c.clone());
    }
    let q: &F = hist[last].q_out[..D].try_into().unwrap();
    let mem = &sess.kv_mem;
    let native = [0, 1].map(|s| {
        let e = (mem.start..mem.keys.len())
            .find(|&j| mem.entry_step[j] == value_step[s])
            .unwrap();
        assert_eq!(mem.tokens[e], ids[value_step[s]]);
        kv_score(q, &mem.keys[e])
    });
    Case {
        article: a,
        side,
        reverse: rev,
        swap,
        write: [frame(&hist[actor_end[0]].n), frame(&hist[actor_end[1]].n)],
        read: frame(&hist[q_end].n),
        final_n: frame(&hist[last].n),
        native,
    }
}

/// Φ: 16 blocks of 4, each scaled to a Q15 unit quaternion; zero blocks stay zero.
fn phi(x: &[i64; D], zero_blocks: &mut usize) -> [i64; D] {
    let mut u = [0i64; D];
    for b in 0..D / 4 {
        let blk = &x[4 * b..4 * b + 4];
        let s: u64 = blk.iter().map(|&v| (v * v) as u64).sum();
        let r = isqrt_u64(s) as i64;
        if r == 0 {
            *zero_blocks += 1;
            continue;
        }
        for c in 0..4 {
            let n = blk[c] * ONE_Q15;
            let (q, rem) = (n / r, n % r);
            // round half away from zero
            u[4 * b + c] = q + if 2 * rem.abs() >= r { n.signum() } else { 0 };
        }
    }
    u
}
fn widen(f: &F) -> [i64; D] {
    std::array::from_fn(|i| i64::from(f[i]))
}
fn dot(a: &[i64; D], b: &[i64; D]) -> i64 {
    (0..D).map(|i| a[i] * b[i]).sum()
}

fn load_s26(path: &str) -> HashMap<(usize, usize, bool, bool), Value> {
    let b = fs::read(path).unwrap();
    assert_eq!(sha(&b), S26_SHA, "S26 archive sha");
    b.split(|&c| c == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| {
            let v: Value = serde_json::from_slice(l).unwrap();
            let k = (
                v["article"].as_u64().unwrap() as usize,
                v["side"].as_u64().unwrap() as usize,
                v["reversed"].as_bool().unwrap(),
                v["swapped_assignment"].as_bool().unwrap(),
            );
            (k, v)
        })
        .collect()
}
fn arr(v: &Value) -> Vec<i32> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_i64().unwrap() as i32)
        .collect()
}

#[derive(Default)]
struct Tally {
    gold: usize,
    exchanged: usize,
    ties: usize,
}
impl Tally {
    fn add(&mut self, sg: i64, so: i64) -> bool {
        if sg > so {
            self.gold += 1;
            true
        } else {
            if sg < so {
                self.exchanged += 1
            } else {
                self.ties += 1
            }
            false
        }
    }
    fn js(&self) -> Value {
        json!({"gold":self.gold,"exchanged":self.exchanged,"ties":self.ties})
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    assert_eq!(a.len(), 4, "USAGE CHECKPOINT TOKENIZER S26_NATIVE56_JSONL");
    let mb = fs::read(&a[1]).unwrap();
    let tb = fs::read(&a[2]).unwrap();
    assert_eq!(sha(&mb), M_SHA);
    assert_eq!(sha(&tb), T_SHA);
    let s26 = load_s26(&a[3]);
    assert_eq!(s26.len(), 56);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();

    // Stream: TRAIN then strict heldout, each in (article, reverse, swap, side) order.
    let mut cases = Vec::new();
    for &arts in &[&TRAIN[..], &HELDOUT[..]] {
        for &art in arts {
            for rev in [false, true] {
                for swap in [false, true] {
                    for side in [0, 1] {
                        cases.push(run_case(&prep, &tok, art, side, rev, swap));
                    }
                }
            }
        }
    }
    // Instrument gate: parity with Codex S26 archive frames.
    for c in &cases {
        let v = &s26[&(c.article, c.side, c.reverse, c.swap)];
        assert_eq!(
            arr(&v["question_after_actor"]["n"]),
            c.read.to_vec(),
            "S26 read-frame parity"
        );
        assert_eq!(
            arr(&v["question_assistant_end"]["n"]),
            c.final_n.to_vec(),
            "S26 final-frame parity"
        );
        for s in 0..2 {
            assert_eq!(v["writers"][s]["side"].as_u64().unwrap() as usize, s);
            assert_eq!(
                arr(&v["writers"][s]["source_actor_end"]["n"]),
                c.write[s].to_vec(),
                "S26 write-frame parity"
            );
            assert_eq!(
                v["writers"][s]["native_source_score"].as_i64().unwrap() as i32,
                c.native[s],
                "S26 native-score parity"
            );
        }
    }
    eprintln!(
        "[a1] instrument gate: {} cases match S26 archive byte-for-byte",
        cases.len()
    );

    let mut zero_blocks = 0usize;
    let mut sum = [0i64; D];
    let mut count = 0i64;
    let mut rows = Vec::new();
    let (mut gate, mut d1, mut d2, mut d3, mut d4) = (
        Tally::default(),
        Tally::default(),
        Tally::default(),
        Tally::default(),
        Tally::default(),
    );
    let mut d1_sum = [0i64; D];
    let mut gold_by_pair: HashMap<(usize, bool, usize), Vec<bool>> = HashMap::new();
    for c in &cases {
        let heldout = HELDOUT.contains(&c.article);
        let keys = [
            phi(&widen(&c.write[0]), &mut zero_blocks),
            phi(&widen(&c.write[1]), &mut zero_blocks),
        ];
        let r = widen(&c.read);
        let f = widen(&c.final_n);
        let scored = count > 0;
        let row_base = json!({"article":c.article,"side":c.side,"reverse":c.reverse,"swap":c.swap,
            "panel": if heldout {"strict_heldout"} else {"train"}});
        if scored {
            let m: [i64; D] = std::array::from_fn(|i| kv_floor_div(sum[i], count));
            let mf: [i64; D] = std::array::from_fn(|i| kv_floor_div(d1_sum[i], count));
            let q = phi(&std::array::from_fn(|i| r[i] - m[i]), &mut zero_blocks);
            let q_nomean = phi(&r, &mut zero_blocks);
            let q_final = phi(&std::array::from_fn(|i| f[i] - mf[i]), &mut zero_blocks);
            let (g, o) = (c.side, 1 - c.side);
            let s = [dot(&q, &keys[0]), dot(&q, &keys[1])];
            let s2 = [dot(&q_nomean, &keys[0]), dot(&q_nomean, &keys[1])];
            let s1 = [dot(&q_final, &keys[0]), dot(&q_final, &keys[1])];
            let mut row = row_base.clone();
            if heldout {
                let ok = gate.add(s[g], s[o]);
                gold_by_pair
                    .entry((c.article, c.swap, c.side))
                    .or_default()
                    .push(ok);
                d1.add(s1[g], s1[o]);
                d2.add(s2[g], s2[o]);
                d3.add(i64::from(c.native[g]), i64::from(c.native[o]));
            } else {
                d4.add(s[g], s[o]);
            }
            row["score_gold"] = json!(s[g]);
            row["score_exchanged"] = json!(s[o]);
            row["margin"] = json!(s[g] - s[o]);
            row["d1_final_margin"] = json!(s1[g] - s1[o]);
            row["d2_nomean_margin"] = json!(s2[g] - s2[o]);
            row["d3_native_margin"] = json!(i64::from(c.native[g]) - i64::from(c.native[o]));
            rows.push(row);
        } else {
            let mut row = row_base.clone();
            row["warmup_unscored"] = json!(true);
            rows.push(row);
        }
        for i in 0..D {
            sum[i] += r[i];
            d1_sum[i] += f[i];
        }
        count += 1;
    }
    assert_eq!(gate.gold + gate.exchanged + gate.ties, 24);
    assert_eq!(gold_by_pair.len(), 12);
    let pairs_both = gold_by_pair
        .values()
        .filter(|v| v.len() == 2 && v[0] && v[1])
        .count();
    let control_close = (gate.gold as i64 - gate.exchanged as i64).abs() <= 2;
    let verdict = if gate.gold <= 16 || control_close {
        "KILL"
    } else if gate.gold >= 20 && pairs_both >= 10 {
        "PASS"
    } else {
        "UNRESOLVED"
    };
    for r in &rows {
        println!("{}", r);
    }
    println!(
        "{}",
        json!({"summary":"claude-490 A1","checkpoint_sha256":M_SHA,"tokenizer_sha256":T_SHA,
        "s26_archive_sha256":S26_SHA,"instrument_parity_cases":cases.len(),
        "gate_strict_heldout":gate.js(),"order_pairs_gold_both":pairs_both,"order_pairs":12,
        "exchanged_control_within_2":control_close,"verdict":verdict,
        "d1_final_frame":d1.js(),"d2_no_mean":d2.js(),"d3_native_kv_score":d3.js(),
        "d4_train_gate_map":d4.js(),"zero_quaternion_blocks":zero_blocks})
    );
}
