//! claude-491: the claude-490 name-end probe on Stage 2's fresh trunk (see A1-FRESH-PROTOCOL.md).
//! R1 = A1 (name ends given), R2 = A1b (window max, positions not given),
//! R3 = averaged state (window mean vs writer-span mean, positions not given).
//! Prompt per Codex S59 `sample()`, frames per Codex S26 `case()`, as claude-490.
//! Integer only: no softmax, no matmul, no trained parameter, no gold index in any score.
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
const OLD_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const STAGE_SHA: [&str; 3] = [
    "13af7f6dbb326c739c49f75ee21e8a983e2a4cf0f74f3892ce21fce55c4f3f36",
    "cbde35a27887222d3c83202813ee2c1e4401afd3c26511853abb4bc2a9067607",
    "c35f974e302c6fdd48e6b50aa72bb23814a589ae32fb1d11df55b835a18dba1a",
];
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
struct Case {
    article: usize,
    side: usize,
    reverse: bool,
    swap: bool,
    /// Full `KvStepCache.n` at every position; reads take the first `d` coordinates.
    frames: Vec<Vec<i32>>,
    // seen by the position-free reads:
    writer: [usize; 2],
    qm: usize,
    // R1 positions, grading, instrument and diagnostics:
    actor_end: [usize; 2],
    value_step: [usize; 2],
    q_end: usize,
    source_end: usize,
    last: usize,
    native: Option<[i32; 2]>,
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
        let c = sess.kv_last.as_ref().expect("model must carry a KV read");
        assert_eq!(c.step, pos);
        assert!(c.n.len() >= D);
        frames.push(c.n.to_vec());
        if pos == last {
            q_last = c.q_out[..D].try_into().unwrap();
        }
    }
    let mem = &sess.kv_mem;
    let found = [0, 1].map(|s| {
        (mem.start..mem.keys.len())
            .find(|&j| mem.entry_step[j] == value_step[s] && mem.tokens[j] == ids[value_step[s]])
    });
    let native = match found {
        [Some(e0), Some(e1)] => Some([
            kv_score(&q_last, &mem.keys[e0]),
            kv_score(&q_last, &mem.keys[e1]),
        ]),
        _ => None,
    };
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
/// Φ: blocks of 4, each scaled to a Q15 unit quaternion; zero blocks stay zero (A1 map).
fn phi(x: &[i64], zero_blocks: &mut usize) -> Vec<i64> {
    let mut u = vec![0i64; x.len()];
    for b in 0..x.len() / 4 {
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
fn widen(f: &[i32], d: usize) -> Vec<i64> {
    f[..d].iter().map(|&v| i64::from(v)).collect()
}
fn centred(f: &[i32], m: &[i64]) -> Vec<i64> {
    m.iter().enumerate().map(|(i, &mi)| i64::from(f[i]) - mi).collect()
}
fn sub(a: &[i64], m: &[i64]) -> Vec<i64> {
    a.iter().zip(m).map(|(x, y)| x - y).collect()
}
fn dot(a: &[i64], b: &[i64]) -> i64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
fn mean(sum: &[i64], n: i64) -> Vec<i64> {
    sum.iter().map(|&s| kv_floor_div(s, n)).collect()
}
fn add_to(sum: &mut [i64], f: &[i32]) {
    for (s, &v) in sum.iter_mut().zip(f) {
        *s += i64::from(v);
    }
}
/// Integer floor mean of raw frames `ts` (first `d` coordinates).
fn span_mean(c: &Case, ts: impl Iterator<Item = usize>, d: usize) -> Vec<i64> {
    let mut s = vec![0i64; d];
    let mut n = 0i64;
    for t in ts {
        add_to(&mut s, &c.frames[t][..d]);
        n += 1;
    }
    mean(&s, n)
}
fn window(c: &Case) -> std::ops::RangeInclusive<usize> {
    (c.qm + 1 - W)..=c.qm
}
#[derive(Clone, Copy)]
struct Best {
    score: i64,
    t: usize,
    j: usize,
}
/// R2 (A1b gate read): max over (t in window, j < J) of <Φ(n_t − m), Φ(n_{w−j})>.
fn entry_best(
    wc: &Case,
    rc: &Case,
    s: usize,
    m: &[i64],
    d: usize,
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
    for t in window(wc) {
        if t < t_min {
            continue;
        }
        let q = phi(&centred(&wc.frames[t][..d], m), zb);
        for j in 0..J {
            let kp = w - j;
            if same && t == kp {
                continue;
            }
            let sc = dot(&q, &phi(&widen(&rc.frames[kp], d), zb));
            if sc > best.score {
                best = Best { score: sc, t, j };
            }
        }
    }
    best
}
/// R3 key: Φ of the raw floor mean of the J frames ending at the writer step.
fn r3_key(c: &Case, s: usize, d: usize, zb: &mut usize) -> Vec<i64> {
    let w = c.writer[s];
    phi(&span_mean(c, (w + 1 - J)..=w, d), zb)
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
#[derive(Default)]
struct Read {
    gate: Tally,
    c2: Tally,
    train: Tally,
    pairs: HashMap<(usize, bool, usize), Vec<bool>>,
}
impl Read {
    fn pairs_both(&self) -> usize {
        self.pairs
            .values()
            .filter(|v| v.len() == 2 && v[0] && v[1])
            .count()
    }
    fn js(&self) -> Value {
        json!({"gate_strict_heldout":self.gate.js(),"order_pairs_gold_both":self.pairs_both(),
            "c2_shuffled_name":self.c2.js(),"train":self.train.js()})
    }
}
fn sigma(a: usize) -> usize {
    match a {
        1 => 4,
        4 => 5,
        5 => 1,
        _ => unreachable!(),
    }
}
/// Every read on one model at frame width `d`. Returns (summary, per-case rows).
fn score(cases: &[Case], d: usize) -> (Value, Vec<Value>) {
    let idx: HashMap<(usize, usize, bool, bool), usize> = cases
        .iter()
        .enumerate()
        .map(|(i, c)| ((c.article, c.side, c.reverse, c.swap), i))
        .collect();
    let mut zb = 0usize;
    let (mut asum, mut an) = (vec![0i64; d], 0i64); // R1: question name-end frames
    let (mut wsum, mut wn) = (vec![0i64; d], 0i64); // R2: every window frame
    let (mut rsum, mut rn) = (vec![0i64; d], 0i64); // R3: window means
    let (mut r1, mut r2, mut r3) = (Read::default(), Read::default(), Read::default());
    let (mut dq, mut d3) = (Tally::default(), Tally::default());
    let mut d3_missing = 0usize;
    let mut aligned = 0usize;
    let mut rows = Vec::new();
    for c in cases {
        let heldout = HELDOUT.contains(&c.article);
        let abar = span_mean(c, window(c), d);
        let mut row = json!({"panel": if heldout {"strict_heldout"} else {"train"},
            "article":c.article,"side":c.side,"reverse":c.reverse,"swap":c.swap});
        if an > 0 {
            let (ma, mw, mr) = (mean(&asum, an), mean(&wsum, wn), mean(&rsum, rn));
            let (g, o) = (c.side, 1 - c.side);
            // R1: A1, name ends given.
            let k1 = [0, 1].map(|s| phi(&widen(&c.frames[c.actor_end[s]], d), &mut zb));
            let q1 = phi(&centred(&c.frames[c.q_end][..d], &ma), &mut zb);
            let s1 = [dot(&q1, &k1[0]), dot(&q1, &k1[1])];
            // R2: A1b, window max, self-pairs excluded.
            let bg = entry_best(c, c, g, &mw, d, 0, true, &mut zb);
            let bo = entry_best(c, c, o, &mw, d, 0, true, &mut zb);
            let (ws, wb) = if bg.score >= bo.score { (g, bg) } else { (o, bo) };
            let is_aligned = wb.t == c.q_end && c.writer[ws] - wb.j == c.actor_end[ws];
            // R3: averaged state.
            let k3 = [0, 1].map(|s| r3_key(c, s, d, &mut zb));
            let q3 = phi(&sub(&abar, &mr), &mut zb);
            let s3 = [dot(&q3, &k3[0]), dot(&q3, &k3[1])];
            row["r1_margin"] = json!(s1[g] as i128 - s1[o] as i128);
            row["r2_margin"] = json!(bg.score as i128 - bo.score as i128);
            row["r2_winner_entry"] = json!(if ws == g { "gold" } else { "exchanged" });
            row["r2_winner_t_minus_qmark"] = json!(wb.t as i64 - c.qm as i64);
            row["r2_winner_j"] = json!(wb.j);
            row["r2_winner_is_name_end"] = json!(is_aligned);
            row["r3_margin"] = json!(s3[g] as i128 - s3[o] as i128);
            if heldout {
                for (rd, ok) in [
                    (&mut r1, s1[g] > s1[o]),
                    (&mut r2, bg.score > bo.score),
                    (&mut r3, s3[g] > s3[o]),
                ] {
                    rd.pairs
                        .entry((c.article, c.swap, c.side))
                        .or_default()
                        .push(ok);
                }
                r1.gate.add(s1[g], s1[o]);
                r2.gate.add(bg.score, bo.score);
                r3.gate.add(s3[g], s3[o]);
                aligned += usize::from(is_aligned);
                // C2 shuffled name: question side from article sigma(a), ring from article a.
                let sc = &cases[idx[&(sigma(c.article), c.side, c.reverse, c.swap)]];
                let c1q = phi(&centred(&sc.frames[sc.q_end][..d], &ma), &mut zb);
                let c1 = [dot(&c1q, &k1[0]), dot(&c1q, &k1[1])];
                r1.c2.add(c1[g], c1[o]);
                let c2g = entry_best(sc, c, g, &mw, d, 0, false, &mut zb);
                let c2o = entry_best(sc, c, o, &mw, d, 0, false, &mut zb);
                r2.c2.add(c2g.score, c2o.score);
                let c3q = phi(&sub(&span_mean(sc, window(sc), d), &mr), &mut zb);
                let c3 = [dot(&c3q, &k3[0]), dot(&c3q, &k3[1])];
                r3.c2.add(c3[g], c3[o]);
                row["c2_margins"] = json!([c1[g] as i128 - c1[o] as i128,
                    c2g.score as i128 - c2o.score as i128, c3[g] as i128 - c3[o] as i128]);
                // D-q: R2 restricted to question frames (diagnostic, supplies a position).
                let dg = entry_best(c, c, g, &mw, d, c.source_end, true, &mut zb);
                let dqo = entry_best(c, c, o, &mw, d, c.source_end, true, &mut zb);
                dq.add(dg.score, dqo.score);
                // D3: the model's own read at the assistant end.
                match c.native {
                    Some(n) => {
                        d3.add(i64::from(n[g]), i64::from(n[o]));
                        row["d3_native_margin"] = json!(i64::from(n[g]) - i64::from(n[o]));
                    }
                    None => d3_missing += 1,
                }
            } else {
                r1.train.add(s1[g], s1[o]);
                r2.train.add(bg.score, bo.score);
                r3.train.add(s3[g], s3[o]);
            }
        } else {
            row["warmup_unscored"] = json!(true);
        }
        rows.push(row);
        add_to(&mut asum, &c.frames[c.q_end][..d]);
        an += 1;
        for t in window(c) {
            add_to(&mut wsum, &c.frames[t][..d]);
            wn += 1;
        }
        for (s, v) in rsum.iter_mut().zip(&abar) {
            *s += v;
        }
        rn += 1;
    }
    for rd in [&r1, &r2, &r3] {
        assert_eq!(rd.gate.gold + rd.gate.exchanged + rd.gate.ties, 24);
        assert_eq!(rd.pairs.len(), 12);
    }
    let pass = |rd: &Read| rd.gate.gold >= 20 && rd.pairs_both() >= 10;
    let v1 = if r1.gate.gold <= 16 || (r1.gate.gold as i64 - r1.gate.exchanged as i64).abs() <= 2 {
        "KILL"
    } else if pass(&r1) {
        "PASS"
    } else {
        "UNRESOLVED"
    };
    let v2 = if r2.gate.gold <= 16 || aligned < 13 {
        "KILL"
    } else if pass(&r2) {
        "PASS"
    } else {
        "UNRESOLVED"
    };
    let v3 = if r3.gate.gold <= 16 || r3.c2.gold >= 17 {
        "KILL"
    } else if pass(&r3) && r3.c2.gold <= 16 {
        "PASS"
    } else {
        "UNRESOLVED"
    };
    let mut j1 = r1.js();
    j1["verdict"] = json!(v1);
    let mut j2 = r2.js();
    j2["verdict"] = json!(v2);
    j2["winner_is_name_end"] = json!(aligned);
    j2["dq_question_only_window"] = dq.js();
    let mut j3 = r3.js();
    j3["verdict"] = json!(v3);
    let summary = json!({"frame_width":d,"r1_name_ends_given":j1,"r2_window_max":j2,
        "r3_averaged":j3,"d3_native_kv_score":d3.js(),"d3_missing_entries":d3_missing,
        "zero_quaternion_blocks":zb});
    (summary, rows)
}
fn load_jsonl(path: &str) -> (String, Vec<Value>) {
    let b = fs::read(path).unwrap();
    let v = b
        .split(|&c| c == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_slice(l).unwrap())
        .collect();
    (sha(&b), v)
}
fn key(v: &Value) -> (usize, usize, bool, bool) {
    (
        v["article"].as_u64().unwrap() as usize,
        v["side"].as_u64().unwrap() as usize,
        v["reverse"].as_bool().unwrap(),
        v["swap"].as_bool().unwrap(),
    )
}
fn arr(v: &Value) -> Vec<i32> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_i64().unwrap() as i32)
        .collect()
}
fn build(prep: &ButterflyV4Prepared, tok: &ByteBpeTokenizer) -> Vec<Case> {
    let mut cases = Vec::new();
    for &arts in &[&TRAIN[..], &HELDOUT[..]] {
        for &art in arts {
            for rev in [false, true] {
                for swap in [false, true] {
                    for side in [0, 1] {
                        cases.push(run_case(prep, tok, art, side, rev, swap));
                    }
                }
            }
        }
    }
    cases
}
/// Positive control: the old checkpoint must reproduce S26 frames and every claude-490 margin.
fn instrument_gate(cases: &[Case], s26: &[Value], a1: &[Value], a1b: &[Value], rows: &[Value]) {
    let s26: HashMap<_, _> = s26
        .iter()
        .map(|v| {
            let k = (
                v["article"].as_u64().unwrap() as usize,
                v["side"].as_u64().unwrap() as usize,
                v["reversed"].as_bool().unwrap(),
                v["swapped_assignment"].as_bool().unwrap(),
            );
            (k, v)
        })
        .collect();
    assert_eq!(s26.len(), 56);
    for c in cases {
        let v = s26[&(c.article, c.side, c.reverse, c.swap)];
        assert_eq!(arr(&v["question_after_actor"]["n"]), c.frames[c.q_end][..D].to_vec());
        assert_eq!(arr(&v["question_assistant_end"]["n"]), c.frames[c.last][..D].to_vec());
        assert_eq!(v["question_mark_step"].as_u64().unwrap() as usize, c.qm);
        let nat = c.native.expect("old checkpoint native entries");
        for s in 0..2 {
            let ws = &v["writers"][s];
            assert_eq!(ws["side"].as_u64().unwrap() as usize, s);
            assert_eq!(arr(&ws["source_actor_end"]["n"]), c.frames[c.actor_end[s]][..D].to_vec());
            assert_eq!(arr(&ws["writer"]["n"]), c.frames[c.writer[s]][..D].to_vec());
            assert_eq!(ws["native_source_score"].as_i64().unwrap() as i32, nat[s]);
        }
    }
    let mine: HashMap<_, _> = rows.iter().map(|r| (key(r), r)).collect();
    let mut n1 = 0;
    for r in a1.iter().filter(|r| r.get("margin").is_some()) {
        assert_eq!(mine[&key(r)]["r1_margin"].as_i64(), r["margin"].as_i64(), "A1 margin");
        n1 += 1;
    }
    let mut n2 = 0;
    for r in a1b.iter().filter(|r| r.get("gate_margin").is_some()) {
        let m = &mine[&key(r)];
        assert_eq!(m["r2_margin"].as_i64(), r["gate_margin"].as_i64(), "A1b margin");
        assert_eq!(m["r2_winner_t_minus_qmark"], r["winner_t_minus_qmark"], "A1b t");
        assert_eq!(m["r2_winner_j"], r["winner_j"], "A1b j");
        n2 += 1;
    }
    assert_eq!((n1, n2), (47, 47));
    eprintln!(
        "[c491] instrument gate: {} cases match S26; 47/47 A1 margins and 47/47 A1b margins and winners reproduced",
        cases.len()
    );
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    assert_eq!(
        a.len(),
        9,
        "USAGE TOKENIZER S26_JSONL A1_JSONL A1B_JSONL OLD_CKPT STAGE1 STAGE2 STAGE3"
    );
    let tb = fs::read(&a[1]).unwrap();
    assert_eq!(sha(&tb), T_SHA);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let (s26_sha, s26) = load_jsonl(&a[2]);
    assert_eq!(s26_sha, S26_SHA);
    let (a1_sha, a1) = load_jsonl(&a[3]);
    let (a1b_sha, a1b) = load_jsonl(&a[4]);
    let models = [
        ("old_672d5f37", &a[5], OLD_SHA),
        ("stage1_s50", &a[6], STAGE_SHA[0]),
        ("stage2_s100", &a[7], STAGE_SHA[1]),
        ("stage3_s150", &a[8], STAGE_SHA[2]),
    ];
    let mut summaries = Vec::new();
    for (name, path, want) in models {
        let mb = fs::read(path).unwrap();
        assert_eq!(sha(&mb), want, "{name} sha");
        let model = ButterflyV4Model::from_bytes(&mb).unwrap();
        let prep = ButterflyV4Prepared::from_model(&model).unwrap();
        let cases = build(&prep, &tok);
        let dim = cases[0].frames[0].len();
        let (s64, rows) = score(&cases, D);
        if name.starts_with("old") {
            instrument_gate(&cases, &s26, &a1, &a1b, &rows);
        }
        let (sfull, _) = score(&cases, dim - dim % 4);
        for r in &rows {
            let mut r = r.clone();
            r["model"] = json!(name);
            println!("{}", r);
        }
        let s = json!({"model":name,"sha256":want,"dim":dim,"gate_frame_n64":s64,
            "d_full_frame":sfull,"gating": name == "stage3_s150"});
        eprintln!("[c491] {}", s);
        summaries.push(s);
    }
    println!(
        "{}",
        json!({"summary":"claude-491 fresh-trunk name-end probe","tokenizer_sha256":T_SHA,
            "s26_archive_sha256":S26_SHA,"a1_jsonl_sha256":a1_sha,"a1b_jsonl_sha256":a1b_sha,
            "J":J,"W":W,"models":summaries})
    );
}
