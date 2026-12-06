//! claude-493 A3-0: segment keys and a TRAIN-fitted score scale at the assistant end
//! (see A3-0-PROTOCOL.md). Built from the claude-492 A2-0 harness; production files are not
//! edited. Scores go through kv_score, kv_top_k, kv_sparsemax, kv_head_slots, kv_combine,
//! kv_residual_add and CopyVotes mixing; the head is recomputed from public fields and must
//! reproduce the model (instrument gate 3) and the A2-0 read row by row (instrument gate 4).
//! Integer only: no softmax, no matmul, no trained parameter, no gold index in any score.
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{
        kv_combine, kv_copy_coarse, kv_floor_div, kv_head_slots, kv_residual_add, kv_score,
        kv_sparsemax, kv_top_k, KvMemory, KvStepCache, KV_KEY_DIM,
    },
    butterfly_rotor::{clamp_act, isqrt_u64, HIER_COARSE, HIER_FINE},
    butterfly_rotor_v3::rmsnorm_forward_fast_q15,
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared, CopyVotes},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const D: usize = KV_KEY_DIM;
const M_SHA: &str = "c35f974e302c6fdd48e6b50aa72bb23814a589ae32fb1d11df55b835a18dba1a";
const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const SEAL_SHA: &str = "6bc60dcc60e185e258d0030d2ee4213b517e18d997fe3a43df7840d36704e22e";
const TRAIN: [usize; 3] = [0, 2, 3];
const STRICT: [usize; 3] = [1, 4, 5];
const LEXICAL: [usize; 4] = [1, 4, 5, 6];
const ONE_Q15: i64 = 1 << 15;
const J: usize = 6;
const SEG_CAP: usize = 8;
const PASSAGE_START: usize = 4;
const A20_SHA: &str = "adfa0b9966755a7f00d8f56261c2551e98e27535c77dc41b311b5cef23f23793";
const KGRID: std::ops::RangeInclusive<u32> = 0..=14;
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
#[derive(Clone, Copy, PartialEq)]
enum Panel {
    Train,
    Strict,
    Lexical,
}
impl Panel {
    fn name(self) -> &'static str {
        match self {
            Panel::Train => "train",
            Panel::Strict => "strict_heldout24",
            Panel::Lexical => "lexical_heldout32",
        }
    }
}
struct Case {
    panel: Panel,
    article: usize,
    side: usize,
    reverse: bool,
    swap: bool,
    ids: Vec<u16>,
    frames: Vec<[i32; D]>,
    last: usize,
    qm: usize,
    value_step: [usize; 2],
    value_tok: [u16; 2],
    mem: KvMemory,
    cache: KvStepCache,
    prep_greedy: u16,
    model_cell: usize,
    model_greedy: u16,
}
#[allow(clippy::too_many_arguments)]
fn run_case(
    model: &ButterflyV4Model,
    p: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    panel: Panel,
    a: usize,
    side: usize,
    rev: bool,
    swap: bool,
) -> Case {
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let enc = proto.bind(tok).unwrap();
    let source = passage(a, rev, swap);
    let content = match panel {
        Panel::Lexical => format!("{} Which item did {} carry?", source, ACTORS[2 * a + side]),
        _ => text(a, side, rev, swap),
    };
    let e = enc.encode_assistant_prefix(&[Message {
        role: "user",
        content: &content,
    }]);
    assert_eq!(e.special_token_occurrences, 0);
    let ids: Vec<u16> = e
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let src = tokenize(tok, &format!(" {}", source));
    let end = 4 + src.len();
    assert_eq!(&ids[4..end], src.as_slice());
    let mut value_step = [0usize; 2];
    let mut value_tok = [0u16; 2];
    for s in 0..2 {
        let name = tokenize(tok, &format!(" {}", ACTORS[2 * a + s]));
        let word = tokenize(
            tok,
            &format!(" {}", VALUES[2 * a + (s ^ usize::from(swap))]),
        );
        assert_eq!(word.len(), 1, "value must be single BPE");
        let actor_pos = 4 + one(&ids[4..end], &name);
        value_step[s] = 4 + one(&ids[4..end], &word);
        assert!(actor_pos + name.len() < value_step[s]);
        value_tok[s] = word[0];
    }
    let qm = end + one(&ids[end..], &[QMARK]);
    let last = ids.len() - 1;
    assert!(qm < last && qm + 1 >= W);
    let mut sess = p.new_session();
    let mut msess = model.new_session();
    let mut frames = Vec::with_capacity(ids.len());
    let (mut prep_greedy, mut model_cell, mut model_greedy) = (0u16, 0usize, 0u16);
    for (pos, &id) in ids.iter().enumerate() {
        let g = p.step_greedy(id, &mut sess).unwrap();
        let c = sess.kv_last.as_ref().expect("model must carry a KV read");
        assert_eq!(c.step, pos);
        frames.push(c.n[..D].try_into().unwrap());
        if pos == last {
            prep_greedy = g;
        }
        let o = model.step(id, &mut msess).unwrap();
        if pos == last {
            model_cell = o.selected_coarse;
            model_greedy = o.greedy_token;
        }
    }
    let cache = sess.kv_last.clone().unwrap();
    assert!(cache.extra.is_empty(), "one read head expected");
    Case {
        panel,
        article: a,
        side,
        reverse: rev,
        swap,
        ids,
        frames,
        last,
        qm,
        value_step,
        value_tok,
        mem: sess.kv_mem.clone(),
        cache,
        prep_greedy,
        model_cell,
        model_greedy,
    }
}
/// Φ: 16 blocks of 4, each scaled to a Q15 unit quaternion; zero blocks stay zero (A1 map).
fn phi(x: &[i64; D], zb: &mut usize) -> [i64; D] {
    let mut u = [0i64; D];
    for b in 0..D / 4 {
        let blk = &x[4 * b..4 * b + 4];
        let s: u64 = blk.iter().map(|&v| (v * v) as u64).sum();
        let r = isqrt_u64(s) as i64;
        if r == 0 {
            *zb += 1;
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
fn to_i32(v: &[i64; D]) -> [i32; D] {
    std::array::from_fn(|i| i32::try_from(v[i]).unwrap())
}
fn span_mean(c: &Case, lo: usize, hi: usize) -> [i64; D] {
    let mut s = [0i64; D];
    for t in lo..=hi {
        for i in 0..D {
            s[i] += i64::from(c.frames[t][i]);
        }
    }
    let n = (hi + 1 - lo) as i64;
    std::array::from_fn(|i| kv_floor_div(s[i], n))
}
fn dot(a: &[i64; D], b: &[i64; D]) -> i64 {
    (0..D).map(|i| a[i] * b[i]).sum()
}
/// Model's private `head_dot_q15`, recomputed from public pieces.
fn head_dot(h: &[i32], row: &[i16]) -> i32 {
    let mut acc = 0i64;
    for (&hi, &wi) in h.iter().zip(row) {
        acc += i64::from(hi) * i64::from(wi);
    }
    let ts = ButterflyV4Model::head_dot_shift(h.len());
    let half = 1i64 << (ts - 1);
    clamp_act(((acc + half) >> ts) as i32)
}
fn admissible(m: &ButterflyV4Model, t: usize) -> bool {
    t < m.cfg.vocab && (m.cfg.vocab == 1 || t != 0)
}
/// Production-path head at step L for a given selection: residual read, final norm,
/// residual head projections, coarse head mixed with copy votes, fine head in that cell.
fn head(
    m: &ButterflyV4Model,
    c: &Case,
    picks: &[usize],
    p: &[i32],
    cursor: &[(usize, i32)],
) -> (usize, u16) {
    let kv = m.kv.as_ref().unwrap();
    let dim = m.cfg.dim;
    let mut x = c.cache.x_trunk.clone();
    if !picks.is_empty() {
        let vals: Vec<&[i32]> = picks.iter().map(|&e| c.mem.values[e].as_slice()).collect();
        let mut r = vec![0i32; dim];
        kv_combine(p, &vals, &mut r);
        kv_residual_add(&mut x, &kv.o_gain_q12, &r);
    }
    let (h_norm, _) = rmsnorm_forward_fast_q15(&x, &m.final_norm_q12);
    let (hpc, _) = m.head_proj_coarse.forward(&h_norm).unwrap();
    let (hpf, _) = m.head_proj_fine.forward(&h_norm).unwrap();
    let hc: Vec<i32> = (0..dim).map(|d| clamp_act(h_norm[d] + hpc[d])).collect();
    let hf: Vec<i32> = (0..dim).map(|d| clamp_act(h_norm[d] + hpf[d])).collect();
    let slots = kv_head_slots(picks, p, cursor, &c.mem, &m.vocab_perm);
    let votes = CopyVotes {
        g: c.cache.g,
        g_fine: c.cache.g,
        once: false,
        coarse: kv_copy_coarse(&slots),
        slots,
        extra: Vec::new(),
    };
    let mut best_c: Option<usize> = None;
    let mut bcs = i32::MIN;
    for cell in 0..HIER_COARSE {
        let sc = votes.mix_coarse(
            head_dot(&hc, &m.coarse_centroids[cell * dim..(cell + 1) * dim]),
            cell,
        );
        let has =
            (0..HIER_FINE).any(|f| admissible(m, usize::from(m.vocab_inv[cell * HIER_FINE + f])));
        if has && (best_c.is_none() || sc > bcs) {
            bcs = sc;
            best_c = Some(cell);
        }
    }
    let bc = best_c.unwrap();
    let fc = votes.fine(bc);
    let mut best_f: Option<usize> = None;
    let mut bfs = i32::MIN;
    for f in 0..HIER_FINE {
        let slot = bc * HIER_FINE + f;
        let sc = votes.mix_fine(
            head_dot(&hf, &m.readout_emb[slot * dim..(slot + 1) * dim]),
            &fc,
            f,
        );
        if admissible(m, usize::from(m.vocab_inv[slot])) && (best_f.is_none() || sc > bfs) {
            bfs = sc;
            best_f = Some(f);
        }
    }
    (bc, m.vocab_inv[bc * HIER_FINE + best_f.unwrap()])
}
#[derive(Default)]
struct Abcd {
    n: usize,
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    a_fail_b: usize,
    b_fail_c: usize,
    c_fail_d: usize,
}
impl Abcd {
    fn add(&mut self, a: bool, b: bool, c: bool, d: bool) {
        self.n += 1;
        self.a += usize::from(a);
        self.b += usize::from(b);
        self.c += usize::from(c);
        self.d += usize::from(d);
        if a && !b {
            self.a_fail_b += 1;
        }
        if a && b && !c {
            self.c_fail();
        }
        if a && b && c && !d {
            self.c_fail_d += 1;
        }
    }
    fn c_fail(&mut self) {
        self.b_fail_c += 1;
    }
    fn js(&self) -> Value {
        json!({"n":self.n,"a_gold_rank1":self.a,"b_gold_in_support":self.b,
            "c_gold_coarse_cell":self.c,"d_gold_greedy":self.d,
            "cascade":{"a_pass_fail_b":self.a_fail_b,"ab_pass_fail_c":self.b_fail_c,
                "abc_pass_fail_d":self.c_fail_d,"abcd_pass":self.a - self.a_fail_b - self.b_fail_c - self.c_fail_d}})
    }
}
#[derive(Default)]
struct Stats {
    read: Abcd,
    native: Abcd,
    two: [usize; 3],
    all_rank1: usize,
    cursor_nonempty: usize,
    pairs: HashMap<(usize, bool, usize), Vec<bool>>,
}
impl Stats {
    fn pairs_both(&self) -> usize {
        self.pairs
            .values()
            .filter(|v| v.len() == 2 && v[0] && v[1])
            .count()
    }
}
fn seal_map(v: &Value) -> HashMap<(usize, usize, bool, bool), (String, u64)> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                (
                    r["article"].as_u64().unwrap() as usize,
                    r["side"].as_u64().unwrap() as usize,
                    r["reverse"].as_bool().unwrap(),
                    r["swap"].as_bool().unwrap(),
                ),
                (
                    r["prefix_sha256"].as_str().unwrap().to_string(),
                    r["target"].as_u64().unwrap(),
                ),
            )
        })
        .collect()
}
/// One read over a candidate list: picks, sparsemax under shift k, head, and (a)-(d).
struct Read {
    a: bool,
    b: bool,
    c: bool,
    d: bool,
    gold_rank: usize,
    rank1: usize,
    support: usize,
    p: Vec<i32>,
    picks: Vec<usize>,
    cell: usize,
    greedy: u16,
}
fn shift_scores(z: &[i32], k: u32) -> Vec<i32> {
    z.iter()
        .map(|&s| {
            let v = i64::from(s) << k;
            assert!(
                v >= i64::from(i32::MIN) && v <= i64::from(i32::MAX),
                "shifted score in i32"
            );
            v as i32
        })
        .collect()
}
fn read(m: &ButterflyV4Model, c: &Case, cand: &[usize], zs: &[i32], eg: usize, k: u32) -> Read {
    let top = kv_top_k(zs);
    let rank1 = cand[top[0].0];
    let z_top: Vec<i32> = top.iter().map(|&(_, s)| s).collect();
    let picks: Vec<usize> = top.iter().map(|&(i, _)| cand[i]).collect();
    let (p, support) = kv_sparsemax(&shift_scores(&z_top, k));
    let g = c.side;
    let gold_cell = usize::from(m.vocab_perm[usize::from(c.value_tok[g])]) / HIER_FINE;
    let (cell, greedy) = head(m, c, &picks, &p, &c.cache.cursor);
    let gi = cand.iter().position(|&e| e == eg).unwrap();
    let gold_rank = 1 + zs
        .iter()
        .enumerate()
        .filter(|&(i, &z)| z > zs[gi] || (z == zs[gi] && i < gi))
        .count();
    Read {
        a: rank1 == eg,
        b: picks.iter().zip(&p).any(|(&e, &w)| e == eg && w > 0),
        c: cell == gold_cell,
        d: greedy == c.value_tok[g],
        gold_rank,
        rank1,
        support,
        p,
        picks,
        cell,
        greedy,
    }
}
/// Per-case candidate scores under both key families (computed once).
struct Scored {
    ci: usize,
    eg: usize,
    eo: usize,
    cand: Vec<usize>,
    z_old: Vec<i32>,
    z_seg: Vec<i32>,
    two_seg: i64,
    seg_len_gold: usize,
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    assert_eq!(
        a.len(),
        5,
        "USAGE MODEL TOKENIZER S58_INPUT_SEAL_LINE A20_JSONL"
    );
    let mb = fs::read(&a[1]).unwrap();
    let tb = fs::read(&a[2]).unwrap();
    let sb = fs::read(&a[3]).unwrap();
    let ab = fs::read(&a[4]).unwrap();
    assert_eq!(sha(&mb), M_SHA, "model sha");
    assert_eq!(sha(&tb), T_SHA, "tokenizer sha");
    assert_eq!(sha(&ab), A20_SHA, "claude-492 a20.jsonl sha");
    let seal_line: Vec<u8> = sb.strip_suffix(b"\n").unwrap_or(&sb).to_vec();
    assert_eq!(
        sha(&[seal_line.as_slice(), b"\n"].concat()),
        SEAL_SHA,
        "S58 seal line sha"
    );
    let seal: Value = serde_json::from_slice(&seal_line).unwrap();
    assert_eq!(seal["stage"], "input_seal");
    let a20: Vec<Value> = ab
        .split(|&c| c == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_slice(l).unwrap())
        .collect();
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert!(
        model.kv.as_ref().and_then(|k| k.copy.as_ref()).is_some(),
        "KV read with copy gate"
    );
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();

    let mut cases = Vec::new();
    for (panel, arts) in [
        (Panel::Train, &TRAIN[..]),
        (Panel::Strict, &STRICT[..]),
        (Panel::Lexical, &LEXICAL[..]),
    ] {
        for &art in arts {
            for rev in [false, true] {
                for swap in [false, true] {
                    for side in [0, 1] {
                        cases.push(run_case(&model, &prep, &tok, panel, art, side, rev, swap));
                    }
                }
            }
        }
    }
    // Instrument gate 2: panels match the S58 seal.
    for (panel, key) in [
        (Panel::Strict, "strict_heldout_contexts"),
        (Panel::Lexical, "lexical_heldout_contexts"),
    ] {
        let sm = seal_map(&seal[key]);
        let mine: Vec<&Case> = cases.iter().filter(|c| c.panel == panel).collect();
        assert_eq!(sm.len(), mine.len(), "{key} size");
        for c in mine {
            let (ps, tg) = &sm[&(c.article, c.side, c.reverse, c.swap)];
            let bytes: Vec<u8> = c.ids.iter().flat_map(|x| x.to_le_bytes()).collect();
            assert_eq!(&sha(&bytes), ps, "{key} prefix");
            assert_eq!(*tg, u64::from(c.value_tok[c.side]), "{key} target");
        }
    }
    // Instrument gate 3: head parity with the model's own read.
    for c in &cases {
        let (cell, g) = head(&model, c, &c.cache.picked, &c.cache.p, &c.cache.cursor);
        assert_eq!(g, c.prep_greedy, "head parity: prepared greedy");
        assert_eq!(g, c.model_greedy, "head parity: model greedy");
        assert_eq!(cell, c.model_cell, "head parity: model coarse cell");
    }
    eprintln!(
        "[a30] gates 1-3: {} prompts; S58 seal 24 strict + 32 lexical; head parity {}/{}",
        cases.len(),
        cases.len(),
        cases.len()
    );

    // Queries (A2-0, stream order) and candidate scores under both key families.
    let mut zb = 0usize;
    let (mut msum, mut mn) = ([0i64; D], 0i64);
    let mut scored: Vec<Scored> = Vec::new();
    let mut seg_hist: HashMap<usize, usize> = HashMap::new();
    for (ci, c) in cases.iter().enumerate() {
        let l = c.last;
        let abar = span_mean(c, l + 1 - W, l);
        if mn > 0 {
            let m: [i64; D] = std::array::from_fn(|i| kv_floor_div(msum[i], mn));
            let qi = to_i32(&phi(&std::array::from_fn(|i| abar[i] - m[i]), &mut zb));
            let mem = &c.mem;
            let vis: Vec<usize> = (mem.start..mem.keys.len())
                .filter(|&e| mem.entry_step[e] > 0)
                .collect();
            // Segment bounds over visible entries in memory order.
            let mut seg_lo: HashMap<usize, usize> = HashMap::new();
            let mut wprev: i64 = -1;
            for &e in &vis {
                let w = mem.entry_step[e] - 1;
                assert!(w as i64 > wprev, "writer steps increase in memory order");
                // lo = max(w_prev + 1, w - 7); entries at or after the passage start never
                // reach before it (the first passage entry starts at the passage start).
                let mut lo = ((wprev + 1) as usize).max(w.saturating_sub(SEG_CAP - 1));
                if w >= PASSAGE_START {
                    lo = lo.max(PASSAGE_START);
                }
                assert!(lo <= w);
                seg_lo.insert(e, lo);
                wprev = w as i64;
            }
            let entry_of = |s: usize| {
                *vis.iter()
                    .find(|&&e| {
                        mem.entry_step[e] == c.value_step[s]
                            && mem.tokens[e] == c.ids[c.value_step[s]]
                    })
                    .expect("value entry")
            };
            let (eg, eo) = (entry_of(c.side), entry_of(1 - c.side));
            let old_key = |e: usize, zb: &mut usize| {
                let s = mem.entry_step[e];
                to_i32(&phi(&span_mean(c, s.saturating_sub(J), s - 1), zb))
            };
            let seg_key = |e: usize, zb: &mut usize| {
                let w = mem.entry_step[e] - 1;
                phi(&span_mean(c, seg_lo[&e], w), zb)
            };
            let (mut cand, mut z_old, mut z_seg) = (Vec::new(), Vec::new(), Vec::new());
            for &e in &vis {
                if mem.entry_step[e] - 1 < l + 1 - W {
                    cand.push(e);
                    z_old.push(kv_score(&qi, &old_key(e, &mut zb)));
                    z_seg.push(kv_score(&qi, &to_i32(&seg_key(e, &mut zb))));
                    let w = mem.entry_step[e] - 1;
                    *seg_hist.entry(w + 1 - seg_lo[&e]).or_default() += 1;
                }
            }
            assert!(cand.contains(&eg) && cand.contains(&eo));
            let q64: [i64; D] = std::array::from_fn(|i| i64::from(qi[i]));
            let two_seg = dot(&q64, &seg_key(eg, &mut zb)) - dot(&q64, &seg_key(eo, &mut zb));
            let seg_len_gold = mem.entry_step[eg] - seg_lo[&eg];
            scored.push(Scored {
                ci,
                eg,
                eo,
                cand,
                z_old,
                z_seg,
                two_seg,
                seg_len_gold,
            });
        }
        for i in 0..D {
            msum[i] += abar[i];
        }
        mn += 1;
    }
    assert_eq!(scored.len(), 79);

    // Instrument gate 4: the A2-0 read (old keys, k = 0) reproduces claude-492 row by row.
    let mut a20_rows = 0usize;
    let (mut old_a_strict, mut old_a_lex) = (0usize, 0usize);
    for s in &scored {
        let c = &cases[s.ci];
        let r = read(&model, c, &s.cand, &s.z_old, s.eg, 0);
        let row = a20
            .iter()
            .find(|v| {
                v["panel"] == c.panel.name()
                    && v["article"] == c.article
                    && v["side"] == c.side
                    && v["reverse"] == c.reverse
                    && v["swap"] == c.swap
                    && v.get("a").is_some()
            })
            .expect("a20 row");
        assert_eq!(row["a"].as_bool(), Some(r.a), "a20 a");
        assert_eq!(row["b"].as_bool(), Some(r.b), "a20 b");
        assert_eq!(row["c"].as_bool(), Some(r.c), "a20 c");
        assert_eq!(row["d"].as_bool(), Some(r.d), "a20 d");
        assert_eq!(
            row["gold_rank"].as_u64(),
            Some(r.gold_rank as u64),
            "a20 gold_rank"
        );
        assert_eq!(
            row["support"].as_u64(),
            Some(r.support as u64),
            "a20 support"
        );
        a20_rows += 1;
        match c.panel {
            Panel::Strict => old_a_strict += usize::from(r.a),
            Panel::Lexical => old_a_lex += usize::from(r.a),
            Panel::Train => {}
        }
    }
    assert_eq!(
        (a20_rows, old_a_strict, old_a_lex),
        (79, 15, 6),
        "A2-0 control"
    );
    eprintln!(
        "[a30] gate 4: A2-0 reproduced row by row 79/79; old keys (a) strict 15/24, lexical 6/32"
    );

    // Fit k on TRAIN only.
    let train: Vec<&Scored> = scored
        .iter()
        .filter(|s| cases[s.ci].panel == Panel::Train)
        .collect();
    assert_eq!(train.len(), 23);
    let mut grid = Vec::new();
    let mut best: Option<(usize, i64, u32)> = None; // (a, -support, k) maximised
    for k in KGRID {
        let mut ab = Abcd::default();
        let mut sup = 0usize;
        for s in &train {
            let r = read(&model, &cases[s.ci], &s.cand, &s.z_seg, s.eg, k);
            ab.add(r.a, r.b, r.c, r.d);
            sup += r.support;
        }
        grid.push(json!({"k":k,"train":ab.js(),"train_total_support":sup}));
        let key = (ab.a, -(sup as i64));
        let better = match best {
            None => true,
            Some((ba, bs, _)) => key > (ba, bs),
        };
        if better {
            best = Some((ab.a, -(sup as i64), k));
        }
    }
    let kstar = best.unwrap().2;
    eprintln!("[a30] k* = {kstar} (fitted on TRAIN only; printed before any heldout count)");

    // Apply k* once.
    let mut st: HashMap<&'static str, Stats> = HashMap::new();
    let mut oldk: HashMap<&'static str, Abcd> = HashMap::new();
    let mut extra: HashMap<&'static str, (Vec<usize>, Vec<i32>, usize, usize)> = HashMap::new();
    let mut rows = Vec::new();
    for s in &scored {
        let c = &cases[s.ci];
        let r = read(&model, c, &s.cand, &s.z_seg, s.eg, kstar);
        let ro = read(&model, c, &s.cand, &s.z_old, s.eg, kstar);
        let g = c.side;
        let gold_cell = usize::from(model.vocab_perm[usize::from(c.value_tok[g])]) / HIER_FINE;
        let np = &c.cache.picked;
        let (na, nb) = (
            np.first() == Some(&s.eg),
            np.iter().zip(&c.cache.p).any(|(&e, &w)| e == s.eg && w > 0),
        );
        let (nc, nd) = (c.model_cell == gold_cell, c.prep_greedy == c.value_tok[g]);
        let name = c.panel.name();
        let stt = st.entry(name).or_default();
        stt.read.add(r.a, r.b, r.c, r.d);
        stt.native.add(na, nb, nc, nd);
        if c.panel != Panel::Train {
            stt.pairs
                .entry((c.article, c.swap, c.side))
                .or_default()
                .push(r.a);
        }
        stt.two[if s.two_seg > 0 {
            0
        } else if s.two_seg < 0 {
            1
        } else {
            2
        }] += 1;
        stt.cursor_nonempty += usize::from(!c.cache.cursor.is_empty());
        oldk.entry(name).or_default().add(ro.a, ro.b, ro.c, ro.d);
        let ex = extra.entry(name).or_insert((Vec::new(), Vec::new(), 0, 0));
        ex.0.push(r.support);
        ex.1.push(r.p[0]);
        ex.2 += usize::from(r.rank1 == s.eo);
        ex.3 += usize::from(r.a && r.b);
        let mem = &c.mem;
        rows.push(json!({"panel":name,"article":c.article,"side":c.side,"reverse":c.reverse,
            "swap":c.swap,"prompt_len":c.ids.len(),"k":kstar,"a":r.a,"b":r.b,"c":r.c,"d":r.d,
            "gold_rank":r.gold_rank,"candidates":s.cand.len(),
            "rank1_entry_step_minus_L":mem.entry_step[r.rank1] as i64 - c.last as i64,
            "rank1_is_exchanged":r.rank1 == s.eo,"support":r.support,"p":r.p,
            "picks_entry_steps":r.picks.iter().map(|&e| mem.entry_step[e]).collect::<Vec<_>>(),
            "gold_seg_len":s.seg_len_gold,"gold_cell":gold_cell,"cell":r.cell,"greedy":r.greedy,
            "gold_token":c.value_tok[g],"gate_g":c.cache.g,"cursor_nonempty":!c.cache.cursor.is_empty(),
            "native":{"a":na,"b":nb,"c":nc,"d":nd,"greedy":c.prep_greedy},
            "d_two_seg_margin":s.two_seg,
            "d_oldkeys_kstar":{"a":ro.a,"b":ro.b,"c":ro.c,"d":ro.d,"support":ro.support,"p1":ro.p[0]}}));
    }
    let s = &st["strict_heldout24"];
    let x = &st["lexical_heldout32"];
    assert_eq!((s.read.n, x.read.n), (24, 32));
    let b90 = |name: &str| {
        let ex = &extra[name];
        let a = st[name].read.a;
        a > 0 && 10 * ex.3 >= 9 * a
    };
    let verdict = if s.read.a <= 16 || x.read.a <= 15 {
        "KILL"
    } else if s.read.a >= 20
        && x.read.a >= 22
        && s.pairs_both() >= 10
        && b90("strict_heldout24")
        && b90("lexical_heldout32")
    {
        "PASS"
    } else {
        "UNRESOLVED"
    };
    for r in &rows {
        println!("{}", r);
    }
    let mut hist: Vec<(usize, usize)> = seg_hist.into_iter().collect();
    hist.sort();
    let panel_js = |name: &str| {
        let p = &st[name];
        let ex = &extra[name];
        let mut sup = ex.0.clone();
        sup.sort();
        let mut p1 = ex.1.clone();
        p1.sort();
        json!({"read":p.read.js(),"native":p.native.js(),"order_pairs_a_both":p.pairs_both(),
            "order_pairs":p.pairs.len(),"rank1_exchanged":ex.2,"a_and_b":ex.3,
            "support_min_med_max":[sup[0],sup[sup.len()/2],sup[sup.len()-1]],
            "p1_min_med_max":[p1[0],p1[p1.len()/2],p1[p1.len()-1]],
            "d_two_seg_gold_exch_tie":p.two,"d_oldkeys_kstar":oldk[name].js(),
            "cursor_nonempty":p.cursor_nonempty})
    };
    println!(
        "{}",
        json!({"summary":"claude-493 A3-0","model_sha256":M_SHA,"tokenizer_sha256":T_SHA,
            "s58_seal_line_sha256":SEAL_SHA,"a20_jsonl_sha256":A20_SHA,"W":W,"seg_cap":SEG_CAP,
            "kstar":kstar,"train_grid":grid,"verdict":verdict,
            "strict_heldout24":panel_js("strict_heldout24"),
            "lexical_heldout32":panel_js("lexical_heldout32"),"train":panel_js("train"),
            "a20_control_rows":a20_rows,"candidate_segment_len_hist":hist,
            "zero_quaternion_blocks":zb})
    );
}
