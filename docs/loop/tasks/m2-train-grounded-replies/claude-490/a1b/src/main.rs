//! claude-490 A1b: frame ring read by geometric alignment (see A1B-PROTOCOL.md).
//! Reuses the A1 scorer (prompt per Codex S59 `sample()`, frames per Codex S26 `case()`).
//! The read sees only: frames at every position, the two entries' writer steps, the `?` token.
//! Name positions are used only after scoring, to grade the winning alignment.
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
const J: usize = 6;
const W: usize = 12;
const QMARK: u16 = 33;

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
type V = [i64; D];
struct Case {
    article: usize,
    side: usize,
    reverse: bool,
    swap: bool,
    frames: Vec<F>,
    // seen by the read:
    writer: [usize; 2],
    qm: usize,
    // grading / instrument / diagnostics only:
    actor_end: [usize; 2],
    value_step: [usize; 2],
    q_end: usize,
    source_end: usize,
    last: usize,
    native: [i32; 2],
}
fn frame(v: &[i32]) -> F {
    v[..D].try_into().unwrap()
}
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
    let qm = end + one(&ids[end..], &[QMARK]);
    let last = ids.len() - 1;
    assert!(q_end < qm && qm < last && qm + 1 >= W);
    let mut sess = p.new_session();
    let mut frames = Vec::with_capacity(ids.len());
    let mut q_last = [0i32; D];
    for (pos, &id) in ids.iter().enumerate() {
        p.step_greedy(id, &mut sess).unwrap();
        let c = sess.kv_last.as_ref().expect("KV active");
        assert_eq!(c.step, pos);
        frames.push(frame(&c.n));
        if pos == last {
            q_last = c.q_out[..D].try_into().unwrap();
        }
    }
    let mem = &sess.kv_mem;
    let native = [0, 1].map(|s| {
        let e = (mem.start..mem.keys.len())
            .find(|&j| mem.entry_step[j] == value_step[s])
            .unwrap();
        assert_eq!(mem.tokens[e], ids[value_step[s]]);
        kv_score(&q_last, &mem.keys[e])
    });
    Case {
        article: a,
        side,
        reverse: rev,
        swap,
        frames,
        writer: [value_step[0] - 1, value_step[1] - 1],
        qm,
        actor_end,
        value_step,
        q_end,
        source_end: end,
        last,
        native,
    }
}
/// Φ: 16 blocks of 4, each scaled to a Q15 unit quaternion; zero blocks stay zero (A1 map).
fn phi(x: &V, zero_blocks: &mut usize) -> V {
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
            u[4 * b + c] = q + if 2 * rem.abs() >= r { n.signum() } else { 0 };
        }
    }
    u
}
fn widen(f: &F) -> V {
    std::array::from_fn(|i| i64::from(f[i]))
}
fn dot(a: &V, b: &V) -> i64 {
    (0..D).map(|i| a[i] * b[i]).sum()
}
fn centred(f: &F, m: &V) -> V {
    std::array::from_fn(|i| i64::from(f[i]) - m[i])
}
fn mean(sum: &V, n: i64) -> V {
    std::array::from_fn(|i| kv_floor_div(sum[i], n))
}
#[derive(Clone, Copy)]
struct Best {
    score: i64,
    t: usize,
    j: usize,
}
/// Gate read: entry score = max over (t in window, j < J) of <Φ(n_t − m), Φ(n_{w−j})>.
/// `t_min` restricts the window (D-q only); `same` turns on the self-pair exclusion.
fn entry_best(
    wc: &Case,
    rc: &Case,
    s: usize,
    m: &V,
    t_min: usize,
    same: bool,
    zb: &mut usize,
) -> Best {
    let w = rc.writer[s];
    let mut best = Best {
        score: i64::MIN,
        t: 0,
        j: 0,
    };
    for t in (wc.qm + 1 - W)..=wc.qm {
        if t < t_min {
            continue;
        }
        let q = phi(&centred(&wc.frames[t], m), zb);
        for j in 0..J {
            let kp = w - j;
            if same && t == kp {
                continue;
            }
            let sc = dot(&q, &phi(&widen(&rc.frames[kp]), zb));
            if sc > best.score {
                best = Best { score: sc, t, j };
            }
        }
    }
    best
}
#[derive(Default)]
struct Tally {
    gold: usize,
    exchanged: usize,
    ties: usize,
}
impl Tally {
    fn add(&mut self, g: i64, o: i64) -> bool {
        if g > o {
            self.gold += 1;
            true
        } else {
            if g < o {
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
    // Instrument gate (as A1): parity with Codex S26 archive.
    for c in &cases {
        let v = &s26[&(c.article, c.side, c.reverse, c.swap)];
        assert_eq!(
            arr(&v["question_after_actor"]["n"]),
            c.frames[c.q_end].to_vec()
        );
        assert_eq!(
            arr(&v["question_assistant_end"]["n"]),
            c.frames[c.last].to_vec()
        );
        assert_eq!(v["question_mark_step"].as_u64().unwrap() as usize, c.qm);
        for s in 0..2 {
            assert_eq!(v["writers"][s]["side"].as_u64().unwrap() as usize, s);
            assert_eq!(
                arr(&v["writers"][s]["source_actor_end"]["n"]),
                c.frames[c.actor_end[s]].to_vec()
            );
            assert_eq!(
                arr(&v["writers"][s]["writer"]["n"]),
                c.frames[c.writer[s]].to_vec()
            );
            assert_eq!(
                v["writers"][s]["native_source_score"].as_i64().unwrap() as i32,
                c.native[s]
            );
        }
    }
    eprintln!(
        "[a1b] instrument gate: {} cases match S26 archive byte-for-byte",
        cases.len()
    );

    let idx: HashMap<(usize, usize, bool, bool), usize> = cases
        .iter()
        .enumerate()
        .map(|(i, c)| ((c.article, c.side, c.reverse, c.swap), i))
        .collect();
    let sigma = |a: usize| match a {
        1 => 4,
        4 => 5,
        5 => 1,
        _ => unreachable!(),
    };
    let mut zb = 0usize;
    let (mut wsum, mut wn) = ([0i64; D], 0i64); // window-frame running mean (gate)
    let (mut asum, mut an) = ([0i64; D], 0i64); // A1 actor-end running mean (C1)
    let (mut gate, mut c1, mut c2, mut dq, mut train) = (
        Tally::default(),
        Tally::default(),
        Tally::default(),
        Tally::default(),
        Tally::default(),
    );
    let mut aligned = 0usize;
    let mut c1_lag_is_actor_end = 0usize;
    let mut pairs: HashMap<(usize, bool, usize), Vec<bool>> = HashMap::new();
    let mut rows = Vec::new();
    for c in &cases {
        let heldout = HELDOUT.contains(&c.article);
        if wn > 0 {
            let m = mean(&wsum, wn);
            let ma = mean(&asum, an);
            let (g, o) = (c.side, 1 - c.side);
            let bg = entry_best(c, c, g, &m, 0, true, &mut zb);
            let bo = entry_best(c, c, o, &m, 0, true, &mut zb);
            let (ws, wb) = if bg.score >= bo.score {
                (g, bg)
            } else {
                (o, bo)
            };
            let is_aligned = wb.t == c.q_end && c.writer[ws] - wb.j == c.actor_end[ws];
            // C1 fixed lag 3 before the value entry, query at the question's last name token.
            let qa = phi(&centred(&c.frames[c.q_end], &ma), &mut zb);
            let k1 = [0, 1].map(|s| {
                if c.value_step[s] - 3 == c.actor_end[s] {
                    c1_lag_is_actor_end += 1;
                }
                dot(&qa, &phi(&widen(&c.frames[c.value_step[s] - 3]), &mut zb))
            });
            let mut row = json!({"panel": if heldout {"strict_heldout"} else {"train"},
                "article":c.article,"side":c.side,"reverse":c.reverse,"swap":c.swap,
                "gate_margin":bg.score as i128 - bo.score as i128,
                "winner_entry": if ws == g {"gold"} else {"exchanged"},
                "winner_t_minus_qmark":wb.t as i64 - c.qm as i64,"winner_j":wb.j,
                "winner_is_name_end":is_aligned,
                "gold_best":{"t_minus_qmark":bg.t as i64 - c.qm as i64,"j":bg.j},
                "exchanged_best":{"t_minus_qmark":bo.t as i64 - c.qm as i64,"j":bo.j},
                "name_end_reference":{"q_end_minus_qmark":c.q_end as i64 - c.qm as i64,
                    "gold_writer_minus_actor_end":c.writer[g] - c.actor_end[g],
                    "exchanged_writer_minus_actor_end":c.writer[o] - c.actor_end[o]},
                "c1_margin":k1[g] - k1[o]});
            if heldout {
                let ok = gate.add(bg.score, bo.score);
                pairs
                    .entry((c.article, c.swap, c.side))
                    .or_default()
                    .push(ok);
                aligned += usize::from(is_aligned);
                c1.add(k1[g], k1[o]);
                // C2 shuffled name: window from article sigma(a), ring from article a.
                let sc = &cases[idx[&(sigma(c.article), c.side, c.reverse, c.swap)]];
                let s2g = entry_best(sc, c, g, &m, 0, false, &mut zb);
                let s2o = entry_best(sc, c, o, &m, 0, false, &mut zb);
                c2.add(s2g.score, s2o.score);
                // D-q: window restricted to frames after the passage (diagnostic).
                let dg = entry_best(c, c, g, &m, c.source_end, true, &mut zb);
                let dqo = entry_best(c, c, o, &m, c.source_end, true, &mut zb);
                dq.add(dg.score, dqo.score);
                row["c2_shuffled_margin"] = json!(s2g.score as i128 - s2o.score as i128);
                row["dq_margin"] = json!(dg.score as i128 - dqo.score as i128);
            } else {
                train.add(bg.score, bo.score);
            }
            rows.push(row);
        } else {
            rows.push(json!({"panel":"train","article":c.article,"side":c.side,
                "reverse":c.reverse,"swap":c.swap,"warmup_unscored":true}));
        }
        for t in (c.qm + 1 - W)..=c.qm {
            for i in 0..D {
                wsum[i] += i64::from(c.frames[t][i]);
            }
            wn += 1;
        }
        for i in 0..D {
            asum[i] += i64::from(c.frames[c.q_end][i]);
        }
        an += 1;
    }
    assert_eq!(gate.gold + gate.exchanged + gate.ties, 24);
    assert_eq!(pairs.len(), 12);
    let pairs_both = pairs
        .values()
        .filter(|v| v.len() == 2 && v[0] && v[1])
        .count();
    let verdict = if gate.gold <= 16 || aligned < 13 {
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
        json!({"summary":"claude-490 A1b","checkpoint_sha256":M_SHA,"tokenizer_sha256":T_SHA,
        "s26_archive_sha256":S26_SHA,"instrument_parity_cases":cases.len(),"J":J,"W":W,
        "gate_strict_heldout":gate.js(),"order_pairs_gold_both":pairs_both,"order_pairs":12,
        "winner_is_name_end":aligned,"verdict":verdict,
        "c1_fixed_lag3":c1.js(),"c1_lag3_is_actor_end_entries":c1_lag_is_actor_end,
        "c2_shuffled_name":c2.js(),"dq_question_only_window":dq.js(),
        "train_gate_read":train.js(),"zero_quaternion_blocks":zb})
    );
}
