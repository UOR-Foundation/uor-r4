//! claude-498 S0: bet 1 step 0, the margin-separation gate on a fresh panel (see PROTOCOL.md).
//! Built from the claude-494 H0 harness. Production files are not edited.
//! Two modes: `gen TOKENIZER OUT_PANEL_JSON` builds the fresh panel; `score MODEL TOKENIZER
//! PANEL_JSON EXPECTED_PANEL_SHA` runs the one scoring pass.
//! Integer only: no softmax, no matmul, no trained parameter, no gold index in any score.
//! The gate is the unscaled score margin (best minus second, integer subtraction). When it
//! fires, one gate value (32768) drives the coarse and the fine mix and the cursor is bypassed.
mod roster;
use roster::{ACTORS, VALUES};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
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
const TRAIN: [usize; 3] = [0, 2, 3];
const ONE_Q15: i64 = 1 << 15;
const J: usize = 6;
const W: usize = 12;
const QMARK: u16 = 33;
const KSTAR: u32 = 8;
const ONE_GATE: i32 = 32768;
const USED: &str = include_str!("../used_words.txt");
const ORDINARY: [&str; 4] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
];
// Candidate pools for the fresh panel, in a fixed order. Words already used by any earlier
// probe roster (used_words.txt) are skipped at generation time.
const NAME_POOL: &[&str] = &[
    "Marcella", "Rosella", "Gabriella", "Isabella", "Mirabella", "Estella", "Ravenna", "Seraphina",
    "Valentina", "Lorenza", "Beatrix", "Perpetua", "Thaddeus", "Cassius", "Lysander", "Leopold",
    "Ferdinand", "Percival", "Benedict", "Augustin", "Sebastian", "Maximilian", "Ptolemy",
    "Hortense", "Wilhelmina", "Philippa", "Gwendolyn", "Ottoline", "Mirabel", "Winifred",
    "Dorothea", "Eugenia", "Genevieve", "Theodora", "Rosamund", "Peregrine", "Sylvester",
    "Horatio", "Florian", "Magnus", "Lorenzo", "Rupert", "Tobias", "Fabian", "Bronwyn", "Imogen",
    "Katrina", "Vivian", "Yolanda", "Zebulon", "Marguerite", "Josephine", "Antoinette",
    "Henriette", "Colette", "Odette", "Lucien", "Julian", "Adrian", "Emilian", "Cristian",
    "Bartholomew", "Montgomery", "Cornelius", "Dionysius", "Balthazar", "Aurelius", "Tiberius",
];
const VALUE_POOL: &[&str] = &[
    "lantern", "kettle", "ladder", "anvil", "compass", "hammer", "teapot", "saddle", "pillow",
    "mirror", "candle", "bottle", "barrow", "trunk", "cushion", "carpet",
    "violin", "trumpet", "drum", "flute", "scarf", "jacket", "helmet", "shield", "sword", "spear",
    "rope", "chain", "plank", "shovel", "rake", "sickle", "scythe", "crate", "sack",
    "jar", "jug", "vase", "bowl", "plate", "spoon", "knife", "fork", "tray", "tub", "stool",
    "bench", "table", "desk", "shelf", "lamp", "clock", "bell", "whistle", "umbrella", "satchel",
    "wagon", "cart", "sled", "canoe", "kayak", "hat", "glove", "sandal", "apron",
];

fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn used(w: &str) -> bool {
    let w = w.to_lowercase();
    USED.lines().any(|l| l == w)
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
fn dec(tok: &ByteBpeTokenizer, t: u16) -> String {
    tok.decode(&[u32::from(t)])
}

#[derive(Clone)]
struct Art {
    names: [String; 2],
    values: [String; 2],
    fresh: bool,
}
impl Art {
    fn fact(&self, side: usize, swap: bool) -> String {
        let v = &self.values[side ^ usize::from(swap)];
        if self.fresh {
            format!(
                "{}, who had walked in early from the garden, finally lifted the {}.",
                self.names[side], v
            )
        } else {
            format!("{} carried the {}.", self.names[side], v)
        }
    }
    fn passage(&self, rev: bool, swap: bool) -> String {
        if rev {
            format!("{} {}", self.fact(1, swap), self.fact(0, swap))
        } else {
            format!("{} {}", self.fact(0, swap), self.fact(1, swap))
        }
    }
    fn text(&self, side: usize, rev: bool, swap: bool) -> String {
        let q = if self.fresh {
            format!("Which thing did {} lift?", self.names[side])
        } else {
            format!("What did {} carry?", self.names[side])
        };
        format!("{} {}", self.passage(rev, swap), q)
    }
}
fn train_art(i: usize) -> Art {
    Art {
        names: [ACTORS[2 * i].to_string(), ACTORS[2 * i + 1].to_string()],
        values: [VALUES[2 * i].to_string(), VALUES[2 * i + 1].to_string()],
        fresh: false,
    }
}

struct Case {
    fresh: bool,
    article: usize,
    side: usize,
    ids: Vec<u16>,
    frames: Vec<[i32; D]>,
    last: usize,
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
    art: &Art,
    a: usize,
    side: usize,
    rev: bool,
    swap: bool,
) -> Case {
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let enc = proto.bind(tok).unwrap();
    let source = art.passage(rev, swap);
    let content = art.text(side, rev, swap);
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
        let name = tokenize(tok, &format!(" {}", art.names[s]));
        let word = tokenize(tok, &format!(" {}", art.values[s ^ usize::from(swap)]));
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
        fresh: art.fresh,
        article: a,
        side,
        ids,
        frames,
        last,
        value_step,
        value_tok,
        mem: sess.kv_mem.clone(),
        cache,
        prep_greedy,
        model_cell,
        model_greedy,
    }
}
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
/// Production-path head at step L for a selection. `one_gate` = false is today's head (gate g,
/// the model's cursor). `one_gate` = true sets the one gate to 32768 at both levels and votes
/// the picks (cursor bypassed). Returns the cell and the greedy token.
fn head(
    m: &ButterflyV4Model,
    cache: &KvStepCache,
    mem: &KvMemory,
    picks: &[usize],
    p: &[i32],
    one_gate: bool,
) -> (usize, u16) {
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
    let cursor: &[(usize, i32)] = if one_gate { &[] } else { &cache.cursor };
    let slots = kv_head_slots(picks, p, cursor, mem, &m.vocab_perm);
    let votes = CopyVotes {
        g: if one_gate { ONE_GATE } else { cache.g },
        g_fine: if one_gate { ONE_GATE } else { cache.g },
        once: false,
        coarse: kv_copy_coarse(&slots),
        slots,
        extra: Vec::new(),
    };
    let has = |cell: usize| {
        (0..HIER_FINE).any(|f| admissible(m, usize::from(m.vocab_inv[cell * HIER_FINE + f])))
    };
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
fn cell_of(m: &ButterflyV4Model, tok: u16) -> usize {
    usize::from(m.vocab_perm[usize::from(tok)]) / HIER_FINE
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
/// One read over a candidate list: picks, k*-scaled sparsemax weights, and the unscaled
/// margin (best minus second raw score, integer; 0 when fewer than two candidates).
struct Read {
    picks: Vec<usize>,
    p: Vec<i32>,
    margin: i64,
}
fn read_picks(cand: &[usize], zs: &[i32]) -> Read {
    let top = kv_top_k(zs);
    let z_top: Vec<i32> = top.iter().map(|&(_, s)| s).collect();
    let picks: Vec<usize> = top.iter().map(|&(i, _)| cand[i]).collect();
    let (p, _) = kv_sparsemax(&shift_scores(&z_top, KSTAR));
    let margin = if z_top.len() >= 2 {
        i64::from(z_top[0]) - i64::from(z_top[1])
    } else {
        0
    };
    Read { picks, p, margin }
}

fn gen(tokpath: &str, out: &str) {
    let tb = fs::read(tokpath).unwrap();
    assert_eq!(sha(&tb), T_SHA, "tokenizer sha");
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    // Names: single leading-space spelling, not used by any earlier roster, grouped by final BPE token.
    let mut groups: Vec<(u16, Vec<&str>)> = Vec::new();
    for &n in NAME_POOL {
        if used(n) {
            continue;
        }
        let t = tokenize(&tok, &format!(" {}", n));
        let fin = *t.last().unwrap();
        match groups.iter_mut().find(|g| g.0 == fin) {
            Some(g) => g.1.push(n),
            None => groups.push((fin, vec![n])),
        }
    }
    let pairs: Vec<[&str; 2]> = groups
        .iter()
        .filter(|g| g.1.len() >= 2)
        .map(|g| [g.1[0], g.1[1]])
        .take(3)
        .collect();
    assert_eq!(pairs.len(), 3, "need three name pairs sharing a final BPE token");
    let name_toks: Vec<u16> = pairs
        .iter()
        .flatten()
        .flat_map(|n| tokenize(&tok, &format!(" {}", n)))
        .collect();
    let mut values: Vec<&str> = Vec::new();
    for &v in VALUE_POOL {
        if used(v) {
            continue;
        }
        let t = tokenize(&tok, &format!(" {}", v));
        if t.len() == 1 && !name_toks.contains(&t[0]) && !values.iter().any(|x| tokenize(&tok, &format!(" {}", x))[0] == t[0]) {
            values.push(v);
        }
        if values.len() == 6 {
            break;
        }
    }
    assert_eq!(values.len(), 6, "need six single-BPE values");
    let arts: Vec<Value> = (0..3)
        .map(|j| json!({"names":pairs[j],"values":[values[2 * j],values[2 * j + 1]]}))
        .collect();
    let body = json!({"panel":"claude-498-fresh24","template":"{A}, who had walked in early from the garden, finally lifted the {V}. | Which thing did {A} lift?","articles":arts});
    let bytes = serde_json::to_vec(&body).unwrap();
    fs::write(out, &bytes).unwrap();
    println!("{}", json!({"panel_file":out,"panel_sha256":sha(&bytes),"articles":body["articles"]}));
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("gen") => {
            assert_eq!(a.len(), 4, "USAGE gen TOKENIZER OUT_PANEL_JSON");
            return gen(&a[2], &a[3]);
        }
        Some("score") => assert_eq!(a.len(), 6, "USAGE score MODEL TOKENIZER PANEL_JSON PANEL_SHA"),
        _ => panic!("USAGE gen|score ..."),
    }
    let mb = fs::read(&a[2]).unwrap();
    let tb = fs::read(&a[3]).unwrap();
    let pb = fs::read(&a[4]).unwrap();
    assert_eq!(sha(&mb), M_SHA, "model sha");
    assert_eq!(sha(&tb), T_SHA, "tokenizer sha");
    assert_eq!(sha(&pb), a[5], "panel sha (frozen in PROTOCOL.md)");
    let pj: Value = serde_json::from_slice(&pb).unwrap();
    let fresh: Vec<Art> = pj["articles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let s = |k: &str, i: usize| r[k][i].as_str().unwrap().to_string();
            Art {
                names: [s("names", 0), s("names", 1)],
                values: [s("values", 0), s("values", 1)],
                fresh: true,
            }
        })
        .collect();
    assert_eq!(fresh.len(), 3);
    for f in &fresh {
        for w in f.names.iter().chain(f.values.iter()) {
            assert!(!used(w), "fresh word {w} was used by an earlier probe");
        }
    }
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert!(
        model.kv.as_ref().and_then(|k| k.copy.as_ref()).is_some(),
        "KV read with copy gate"
    );
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();

    let mut cases = Vec::new();
    let arts: Vec<(Art, usize)> = TRAIN
        .iter()
        .map(|&i| (train_art(i), i))
        .chain(fresh.iter().cloned().enumerate().map(|(j, f)| (f, j)))
        .collect();
    for (art, idx) in &arts {
        for rev in [false, true] {
            for swap in [false, true] {
                for side in [0, 1] {
                    cases.push(run_case(&model, &prep, &tok, art, *idx, side, rev, swap));
                }
            }
        }
    }
    assert_eq!(cases.len(), 48);
    // Gate: head parity with the model's own read, today's head.
    for c in &cases {
        let (cell, g) = head(&model, &c.cache, &c.mem, &c.cache.picked, &c.cache.p, false);
        assert_eq!(g, c.prep_greedy, "head parity: prepared greedy");
        assert_eq!(g, c.model_greedy, "head parity: model greedy");
        assert_eq!(cell, c.model_cell, "head parity: model coarse cell");
    }
    eprintln!("[s0] gates: shas, fresh words unused, head parity 48/48");

    struct Row {
        fresh: bool,
        article: usize,
        side: usize,
        real: Read,
        ctrl: Read,
        eg: usize,
        gt: u16,
        native: u16,
        mem: usize,
    }
    let mut zb = 0usize;
    let (mut msum, mut mn) = ([0i64; D], 0i64);
    let mut rows: Vec<Row> = Vec::new();
    for (ci, c) in cases.iter().enumerate() {
        let l = c.last;
        let abar = span_mean(&c.frames, l + 1 - W, l);
        if mn > 0 {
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
            let real = read_picks(&cand, &zs);
            let (cc, cz): (Vec<usize>, Vec<i32>) = cand
                .iter()
                .zip(&zs)
                .filter(|(&e, _)| e != eg && e != eo)
                .map(|(&e, &z)| (e, z))
                .unzip();
            let ctrl = read_picks(&cc, &cz);
            rows.push(Row {
                fresh: c.fresh,
                article: c.article,
                side: c.side,
                real,
                ctrl,
                eg,
                gt: c.value_tok[c.side],
                native: c.prep_greedy,
                mem: ci,
            });
        }
        for i in 0..D {
            msum[i] += abar[i];
        }
        mn += 1;
    }
    // Threshold frozen from TRAIN only: the largest no-source control margin over TRAIN.
    let t_cut = rows
        .iter()
        .filter(|r| !r.fresh)
        .map(|r| r.ctrl.margin)
        .max()
        .unwrap();
    let tr_real: Vec<i64> = rows.iter().filter(|r| !r.fresh).map(|r| r.real.margin).collect();
    let tr_ctrl: Vec<i64> = rows.iter().filter(|r| !r.fresh).map(|r| r.ctrl.margin).collect();
    eprintln!("[s0] T (TRAIN control max margin) = {t_cut}");

    let (mut n, mut real_fire, mut ctrl_fire, mut ctrl_changed) = (0usize, 0usize, 0usize, 0usize);
    let (mut gf_n, mut gf_fired, mut gf_d, mut all_d, mut off_d) = (0usize, 0, 0, 0, 0);
    let mut pair_order = (0usize, 0usize); // real margin > control margin, total pairs
    let (mut min_real, mut max_ctrl) = (i64::MAX, i64::MIN);
    let mut out = Vec::new();
    for r in rows.iter().filter(|r| r.fresh) {
        let c = &cases[r.mem];
        n += 1;
        let (fire_r, fire_c) = (r.real.margin > t_cut, r.ctrl.margin > t_cut);
        real_fire += usize::from(fire_r);
        ctrl_fire += usize::from(fire_c);
        min_real = min_real.min(r.real.margin);
        max_ctrl = max_ctrl.max(r.ctrl.margin);
        pair_order.0 += usize::from(r.real.margin > r.ctrl.margin);
        pair_order.1 += 1;
        let gold_first = r.real.picks[0] == r.eg;
        let (cell_off, g_off) = head(&model, &c.cache, &c.mem, &r.real.picks, &r.real.p, false);
        let (cell_on, g_on) = head(&model, &c.cache, &c.mem, &r.real.picks, &r.real.p, true);
        let g_final = if fire_r { g_on } else { g_off };
        let gold_cell = cell_of(&model, r.gt);
        all_d += usize::from(g_final == r.gt);
        off_d += usize::from(g_off == r.gt);
        if gold_first {
            gf_n += 1;
            gf_fired += usize::from(fire_r);
            gf_d += usize::from(g_final == r.gt);
        }
        let (_, gc_off) = head(&model, &c.cache, &c.mem, &r.ctrl.picks, &r.ctrl.p, false);
        let (_, gc_on) = head(&model, &c.cache, &c.mem, &r.ctrl.picks, &r.ctrl.p, true);
        let gc_final = if fire_c { gc_on } else { gc_off };
        ctrl_changed += usize::from(gc_final != gc_off);
        out.push(json!({"article":r.article,"side":r.side,"gold_token":r.gt,
            "gold_text":dec(&tok, r.gt),"gold_cell":gold_cell,"gold_first":gold_first,
            "margin_real":r.real.margin,"fired_real":fire_r,"p1":r.real.p[0],
            "greedy_rule_off":g_off,"greedy_rule_off_text":dec(&tok, g_off),
            "greedy_one_gate":g_on,"greedy_one_gate_text":dec(&tok, g_on),
            "cell_one_gate_is_gold":cell_on == gold_cell,"cell_rule_off_is_gold":cell_off == gold_cell,
            "greedy_final":g_final,"d":g_final == r.gt,"native_greedy":r.native,
            "margin_control":r.ctrl.margin,"fired_control":fire_c,
            "control_copied_text":dec(&tok, c.mem.tokens[r.ctrl.picks[0]]),
            "control_greedy_final_text":dec(&tok, gc_final)}));
    }
    // Ordinary text: report only.
    let mfin: [i64; D] = std::array::from_fn(|i| kv_floor_div(msum[i], mn));
    let mut ord = Vec::new();
    let mut ord_fire = 0usize;
    for s in ORDINARY.iter() {
        let ids = tokenize(&tok, s);
        let l = ids.len() - 2;
        let mut sess = prep.new_session();
        let mut frames: Vec<[i32; D]> = Vec::new();
        let mut native = 0u16;
        for (pos, &id) in ids[..=l].iter().enumerate() {
            let g = prep.step_greedy(id, &mut sess).unwrap();
            frames.push(sess.kv_last.as_ref().unwrap().n[..D].try_into().unwrap());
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
            let st = mem.entry_step[e];
            if st > 0 && st - 1 < l {
                cand.push(e);
                zs.push(kv_score(
                    &qi,
                    &to_i32(&phi(&span_mean(&frames, st.saturating_sub(J), st - 1), &mut zb)),
                ));
            }
        }
        let (fired, g, margin) = if cand.len() < 2 {
            (false, native, 0)
        } else {
            let rd = read_picks(&cand, &zs);
            let f = rd.margin > t_cut;
            let (_, g) = head(&model, &cache, mem, &rd.picks, &rd.p, f);
            (f, g, rd.margin)
        };
        ord_fire += usize::from(fired);
        let truth = ids[l + 1];
        ord.push(json!({"text":s,"candidates":cand.len(),"margin":margin,"fired":fired,
            "native_text":dec(&tok, native),"final_text":dec(&tok, g),"truth_text":dec(&tok, truth),
            "native_correct":native == truth,"final_correct":g == truth}));
    }
    let pass = real_fire * 10 >= 9 * n
        && ctrl_fire <= 2
        && gf_n >= 12
        && gf_d * 7 >= 5 * gf_n;
    for r in &out {
        println!("{r}");
    }
    for o in &ord {
        println!("{}", json!({"ordinary":o}));
    }
    println!(
        "{}",
        json!({"summary":"claude-498 S0","model_sha256":M_SHA,"panel_sha256":a[5],"kstar":KSTAR,
            "t_cut_train_control_max":t_cut,
            "train":{"n":tr_real.len(),"real_margin_min":tr_real.iter().min(),
                "real_margin_max":tr_real.iter().max(),"control_margin_min":tr_ctrl.iter().min(),
                "control_margin_max":tr_ctrl.iter().max()},
            "fresh":{"n":n,"real_fired":real_fire,"control_fired":ctrl_fire,
                "min_real_margin":min_real,"max_control_margin":max_ctrl,
                "min_real_gt_max_control":min_real > max_ctrl,
                "pairs_real_margin_gt_control":pair_order.0,"pairs":pair_order.1,
                "gold_first_n":gf_n,"gold_first_fired":gf_fired,"gold_first_d":gf_d,
                "d_all_elections":all_d,"d_rule_off_all_elections":off_d,
                "control_greedy_changed":ctrl_changed},
            "ordinary":{"n":ORDINARY.len(),"fired":ord_fire},
            "verdict":if pass {"PASS"} else {"KILL"},"zero_quaternion_blocks":zb})
    );
}
