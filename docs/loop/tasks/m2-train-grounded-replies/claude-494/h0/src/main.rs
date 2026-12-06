//! claude-494 H0: a confident copy vote picks the coarse cell (see H0-PROTOCOL.md).
//! Built from the claude-493 A3-0 / claude-492 A2-0 harness; production files are not edited.
//! The read is A2-0's (averaged keys) under claude-493's TRAIN-fitted scale k* = 8; the rule is
//! applied in the harness's head recompute, which instrument gate 3 ties to production.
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
const W: usize = 12;
const QMARK: u16 = 33;
const KSTAR: u32 = 8;
const TAU: i32 = 29491; // floor(0.9 * 32768)
const ORDINARY_HELDOUT: [&str; 4] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
];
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
fn span_mean(frames: &[[i32; D]], lo: usize, hi: usize) -> [i64; D] {
    let mut s = [0i64; D];
    for t in lo..=hi {
        for i in 0..D {
            s[i] += i64::from(frames[t][i]);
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
/// Production-path head at step L for a selection, with the H0 rule: if `force` is Some(cell)
/// the coarse cell is that cell, otherwise today's mixed coarse argmax. Returns the cell, the
/// greedy token and the head-0 fine copy votes in the chosen cell.
fn head_rule(
    m: &ButterflyV4Model,
    cache: &KvStepCache,
    mem: &KvMemory,
    picks: &[usize],
    p: &[i32],
    force: Option<usize>,
) -> (usize, u16, [i32; HIER_FINE]) {
    let kv = m.kv.as_ref().unwrap();
    let dim = m.cfg.dim;
    let mut x = cache.x_trunk.clone();
    if !picks.is_empty() {
        let vals: Vec<&[i32]> = picks.iter().map(|&e| mem.values[e].as_slice()).collect();
        let mut r = vec![0i32; dim];
        kv_combine(p, &vals, &mut r);
        kv_residual_add(&mut x, &kv.o_gain_q12, &r);
    }
    let (h_norm, _) = rmsnorm_forward_fast_q15(&x, &m.final_norm_q12);
    let (hpc, _) = m.head_proj_coarse.forward(&h_norm).unwrap();
    let (hpf, _) = m.head_proj_fine.forward(&h_norm).unwrap();
    let hc: Vec<i32> = (0..dim).map(|d| clamp_act(h_norm[d] + hpc[d])).collect();
    let hf: Vec<i32> = (0..dim).map(|d| clamp_act(h_norm[d] + hpf[d])).collect();
    let slots = kv_head_slots(picks, p, &cache.cursor, mem, &m.vocab_perm);
    let votes = CopyVotes {
        g: cache.g,
        g_fine: cache.g,
        once: false,
        coarse: kv_copy_coarse(&slots),
        slots,
        extra: Vec::new(),
    };
    let has = |cell: usize| {
        (0..HIER_FINE).any(|f| admissible(m, usize::from(m.vocab_inv[cell * HIER_FINE + f])))
    };
    let bc = match force {
        Some(cell) => {
            assert!(has(cell), "forced cell has an admissible token");
            cell
        }
        None => {
            let mut best_c: Option<usize> = None;
            let mut bcs = i32::MIN;
            for cell in 0..HIER_COARSE {
                let sc = votes.mix_coarse(
                    head_dot(&hc, &m.coarse_centroids[cell * dim..(cell + 1) * dim]),
                    cell,
                );
                if has(cell) && (best_c.is_none() || sc > bcs) {
                    bcs = sc;
                    best_c = Some(cell);
                }
            }
            best_c.unwrap()
        }
    };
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
    (bc, m.vocab_inv[bc * HIER_FINE + best_f.unwrap()], fc[0])
}
fn cell_of(m: &ButterflyV4Model, tok: u16) -> usize {
    usize::from(m.vocab_perm[usize::from(tok)]) / HIER_FINE
}
fn fine_of(m: &ButterflyV4Model, tok: u16) -> usize {
    usize::from(m.vocab_perm[usize::from(tok)]) % HIER_FINE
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
/// The k*-scaled read over a candidate list: picks and sparsemax weights.
fn read_picks(cand: &[usize], zs: &[i32]) -> (Vec<usize>, Vec<i32>, usize) {
    let top = kv_top_k(zs);
    let z_top: Vec<i32> = top.iter().map(|&(_, s)| s).collect();
    let picks: Vec<usize> = top.iter().map(|&(i, _)| cand[i]).collect();
    let (p, support) = kv_sparsemax(&shift_scores(&z_top, KSTAR));
    (picks, p, support)
}
/// Rule outcome for one read: fired?, forced cell, cell, greedy, fine votes.
fn apply_rule(
    m: &ButterflyV4Model,
    cache: &KvStepCache,
    mem: &KvMemory,
    picks: &[usize],
    p: &[i32],
) -> (bool, usize, u16, [i32; HIER_FINE]) {
    let fired = !p.is_empty() && p[0] >= TAU;
    let force = fired.then(|| cell_of(m, mem.tokens[picks[0]]));
    let (cell, g, fc) = head_rule(m, cache, mem, picks, p, force);
    (fired, cell, g, fc)
}
fn dec(tok: &ByteBpeTokenizer, t: u16) -> String {
    tok.decode(&[u32::from(t)])
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    assert_eq!(a.len(), 4, "USAGE MODEL TOKENIZER S58_INPUT_SEAL_LINE");
    let mb = fs::read(&a[1]).unwrap();
    let tb = fs::read(&a[2]).unwrap();
    let sb = fs::read(&a[3]).unwrap();
    assert_eq!(sha(&mb), M_SHA, "model sha");
    assert_eq!(sha(&tb), T_SHA, "tokenizer sha");
    let seal_line: Vec<u8> = sb.strip_suffix(b"\n").unwrap_or(&sb).to_vec();
    assert_eq!(
        sha(&[seal_line.as_slice(), b"\n"].concat()),
        SEAL_SHA,
        "S58 seal line sha"
    );
    let seal: Value = serde_json::from_slice(&seal_line).unwrap();
    assert_eq!(seal["stage"], "input_seal");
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
    // Gate 2: S58 seal.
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
    // Gate 3: head parity with the model's own read, rule off.
    for c in &cases {
        let (cell, g, _) = head_rule(&model, &c.cache, &c.mem, &c.cache.picked, &c.cache.p, None);
        assert_eq!(g, c.prep_greedy, "head parity: prepared greedy");
        assert_eq!(g, c.model_greedy, "head parity: model greedy");
        assert_eq!(cell, c.model_cell, "head parity: model coarse cell");
    }
    eprintln!("[h0] gates 1-3: 80 prompts; S58 seal 24 strict + 32 lexical; head parity 80/80");

    let mut zb = 0usize;
    let (mut msum, mut mn) = ([0i64; D], 0i64);
    let mut rows = Vec::new();
    let mut set_n = [0usize; 2];
    let mut set_full = 0usize;
    let mut off_cd = [0usize; 2];
    let (mut on_c, mut on_d) = ([0usize; 2], [0usize; 2]);
    let mut fired_set = 0usize;
    let mut loss: HashMap<&'static str, usize> = HashMap::new();
    let mut pairs: HashMap<(usize, usize, bool, usize), Vec<bool>> = HashMap::new();
    let (mut ctrl_n, mut ctrl_fire, mut ctrl_changed) = (0usize, 0usize, 0usize);
    for c in &cases {
        let l = c.last;
        let abar = span_mean(&c.frames, l + 1 - W, l);
        if mn > 0 && c.panel != Panel::Train {
            let m: [i64; D] = std::array::from_fn(|i| kv_floor_div(msum[i], mn));
            let qi = to_i32(&phi(&std::array::from_fn(|i| abar[i] - m[i]), &mut zb));
            let mem = &c.mem;
            let vis: Vec<usize> = (mem.start..mem.keys.len())
                .filter(|&e| mem.entry_step[e] > 0)
                .collect();
            let entry_of = |s: usize| {
                *vis.iter()
                    .find(|&&e| {
                        mem.entry_step[e] == c.value_step[s]
                            && mem.tokens[e] == c.ids[c.value_step[s]]
                    })
                    .expect("value entry")
            };
            let (eg, eo) = (entry_of(c.side), entry_of(1 - c.side));
            let key = |e: usize, zb: &mut usize| {
                let s = mem.entry_step[e];
                to_i32(&phi(&span_mean(&c.frames, s.saturating_sub(J), s - 1), zb))
            };
            let (mut cand, mut zs) = (Vec::new(), Vec::new());
            for &e in &vis {
                if mem.entry_step[e] - 1 < l + 1 - W {
                    cand.push(e);
                    zs.push(kv_score(&qi, &key(e, &mut zb)));
                }
            }
            assert!(cand.contains(&eg) && cand.contains(&eo));
            let (picks, p, support) = read_picks(&cand, &zs);
            let gt = c.value_tok[c.side];
            let gold_cell = cell_of(&model, gt);
            let pi = usize::from(c.panel == Panel::Lexical);
            let mut row = json!({"panel":c.panel.name(),"article":c.article,"side":c.side,
                "reverse":c.reverse,"swap":c.swap,"gold_token":gt,"gold_text":dec(&tok, gt),
                "gold_cell":gold_cell,"gold_first":picks[0] == eg,"support":support,"p1":p[0],
                "gate_g":c.cache.g,"cursor_nonempty":!c.cache.cursor.is_empty(),
                "native_greedy":c.prep_greedy});
            if picks[0] == eg {
                set_n[pi] += 1;
                set_full += usize::from(support == 1 && p[0] == 32768);
                // Rule off (claude-493 reproduction).
                let (cell0, g0, _) = head_rule(&model, &c.cache, mem, &picks, &p, None);
                off_cd[0] += usize::from(cell0 == gold_cell);
                off_cd[1] += usize::from(g0 == gt);
                // Rule on.
                let (fired, cell, g, fc) = apply_rule(&model, &c.cache, mem, &picks, &p);
                let (rc, rd) = (cell == gold_cell, g == gt);
                fired_set += usize::from(fired);
                on_c[pi] += usize::from(rc);
                on_d[pi] += usize::from(rd);
                let gold_fine_vote = fc[fine_of(&model, gt)];
                let where_lost = if rd {
                    "none"
                } else if !rc && !fired {
                    "gate"
                } else if !rc {
                    "cell_table"
                } else if gold_fine_vote <= 0 {
                    "value_path"
                } else {
                    "fine_head"
                };
                *loss.entry(where_lost).or_default() += 1;
                row["rule"] = json!({"fired":fired,"cell":cell,"c":rc,"d":rd,"greedy":g,
                    "greedy_text":dec(&tok, g),"gold_fine_copy_vote":gold_fine_vote,
                    "max_fine_copy_vote":fc.iter().max(),"loss":where_lost});
                row["rule_off"] = json!({"cell":cell0,"greedy":g0});
            }
            pairs
                .entry((pi, c.article, c.swap, c.side))
                .or_default()
                .push(picks[0] == eg);
            // No-source control: strict only, both value entries removed.
            if c.panel == Panel::Strict {
                let (cc, cz): (Vec<usize>, Vec<i32>) = cand
                    .iter()
                    .zip(&zs)
                    .filter(|(&e, _)| e != eg && e != eo)
                    .map(|(&e, &z)| (e, z))
                    .unzip();
                let (cp, cpw, csup) = read_picks(&cc, &cz);
                let (fired, cell, g, _) = apply_rule(&model, &c.cache, mem, &cp, &cpw);
                let (_, g_off, _) = head_rule(&model, &c.cache, mem, &cp, &cpw, None);
                ctrl_n += 1;
                ctrl_fire += usize::from(fired);
                ctrl_changed += usize::from(g != g_off);
                let t0 = mem.tokens[cp[0]];
                row["no_source_control"] = json!({"fired":fired,"support":csup,"p1":cpw[0],
                    "copied_token":t0,"copied_text":dec(&tok, t0),
                    "copied_step_minus_L":mem.entry_step[cp[0]] as i64 - l as i64,
                    "cell":cell,"greedy":g,"greedy_text":dec(&tok, g),"greedy_rule_off":g_off,
                    "greedy_rule_off_text":dec(&tok, g_off),"greedy_is_gold":g == gt});
            }
            rows.push(row);
        }
        for i in 0..D {
            msum[i] += abar[i];
        }
        mn += 1;
    }
    // Gate 4: claude-493 D-old-k* reproduction.
    assert_eq!(
        (set_n[0], set_n[1], set_full),
        (15, 6, 20),
        "claude-493 D-old-k* set"
    );
    assert_eq!(
        off_cd,
        [0, 0],
        "claude-493 D-old-k* (c),(d) = 0/21 with the rule off"
    );
    assert_eq!(ctrl_n, 24);
    eprintln!("[h0] gate 4: D-old-k* set 15 + 6 = 21, full weight on gold 20, rule-off (c)=(d)=0");

    // Ordinary-text diagnostic.
    let mfin: [i64; D] = std::array::from_fn(|i| kv_floor_div(msum[i], mn));
    let mut ord = Vec::new();
    let mut ord_fire = 0usize;
    for (si, s) in ORDINARY_HELDOUT.iter().enumerate() {
        let ids = tokenize(&tok, s);
        assert!(ids.len() > 2 && ids.len() < 128);
        let l = ids.len() - 2;
        let mut sess = prep.new_session();
        let mut frames: Vec<[i32; D]> = Vec::new();
        let mut native = 0u16;
        for (pos, &id) in ids[..=l].iter().enumerate() {
            let g = prep.step_greedy(id, &mut sess).unwrap();
            let kc = sess.kv_last.as_ref().unwrap();
            assert_eq!(kc.step, pos);
            frames.push(kc.n[..D].try_into().unwrap());
            if pos == l {
                native = g;
            }
        }
        let cache = sess.kv_last.clone().unwrap();
        let mem = &sess.kv_mem;
        let abar = span_mean(&frames, l.saturating_sub(W - 1), l);
        let qi = to_i32(&phi(&std::array::from_fn(|i| abar[i] - mfin[i]), &mut zb));
        let (mut cand, mut zs) = (Vec::new(), Vec::new());
        for e in mem.start..mem.keys.len() {
            let s = mem.entry_step[e];
            if s > 0 && s - 1 < l {
                cand.push(e);
                zs.push(kv_score(
                    &qi,
                    &to_i32(&phi(
                        &span_mean(&frames, s.saturating_sub(J), s - 1),
                        &mut zb,
                    )),
                ));
            }
        }
        let (fired, g, t0, p1) = if cand.is_empty() {
            (false, native, 0u16, 0)
        } else {
            let (picks, p, _) = read_picks(&cand, &zs);
            let (fired, _, g, _) = apply_rule(&model, &cache, mem, &picks, &p);
            (fired, g, mem.tokens[picks[0]], p[0])
        };
        ord_fire += usize::from(fired);
        let truth = ids[l + 1];
        ord.push(
            json!({"sentence":si,"text":s,"tokens":ids.len(),"candidates":cand.len(),
            "fired":fired,"p1":p1,"copied_token":t0,"copied_text":dec(&tok, t0),
            "native_greedy":native,"native_text":dec(&tok, native),"rule_greedy":g,
            "rule_text":dec(&tok, g),"truth":truth,"truth_text":dec(&tok, truth),
            "native_correct":native == truth,"rule_correct":g == truth}),
        );
    }

    let d_total = on_d[0] + on_d[1];
    let verdict = if d_total <= 6 {
        "KILL"
    } else if d_total >= 15 && ctrl_fire <= 2 {
        "PASS"
    } else {
        "UNRESOLVED"
    };
    let both = |pi: usize| {
        pairs
            .iter()
            .filter(|(k, v)| k.0 == pi && v.len() == 2 && v[0] && v[1])
            .count()
    };
    for r in &rows {
        println!("{}", r);
    }
    for o in &ord {
        println!("{}", json!({"ordinary":o}));
    }
    let mut loss_v: Vec<_> = loss.into_iter().collect();
    loss_v.sort();
    println!(
        "{}",
        json!({"summary":"claude-494 H0","model_sha256":M_SHA,"tokenizer_sha256":T_SHA,
            "s58_seal_line_sha256":SEAL_SHA,"kstar":KSTAR,"tau":TAU,"verdict":verdict,
            "set":{"strict":set_n[0],"lexical":set_n[1],"full_weight_on_gold":set_full,
                "fired":fired_set,
                "c":{"strict":on_c[0],"lexical":on_c[1],"total":on_c[0]+on_c[1]},
                "d":{"strict":on_d[0],"lexical":on_d[1],"total":d_total},
                "loss":loss_v,"rule_off_c_d":off_cd,
                "gold_first_pairs_both":{"strict":both(0),"lexical":both(1)}},
            "no_source_control":{"n":ctrl_n,"fired":ctrl_fire,"greedy_changed_by_rule":ctrl_changed},
            "ordinary":{"n":ORDINARY_HELDOUT.len(),"fired":ord_fire},
            "zero_quaternion_blocks":zb})
    );
}
