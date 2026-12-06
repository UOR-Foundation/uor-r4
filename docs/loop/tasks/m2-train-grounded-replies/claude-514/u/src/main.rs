//! claude-514: ceiling probe of a read keyed on pooled sentences, frozen trunk (see ../PROTOCOL.md,
//! and ../ORDER.md "Red-team revision", which is binding).
//! Subcommands: `extract` (elections from frozen frames), `selfcheck` (instrument gate, revision
//! item 6), `fit` (both fixed claude-499 recipes on one split), `score` (held-out rates, baselines,
//! control (i)). The model path is integer; the fitted maps are offline float diagnostics (D37).
//! The float butterfly, both fits and the helpers are copied from `claude-499/u/src/main.rs`.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const D: usize = KV_KEY_DIM;
/// Model width. The claude-499 snapshot (`stage5`) is 512 wide; `f0` and the claude-468 files
/// are 1,024 wide: build with `--features d1024` for those.
const DIM: usize = if cfg!(feature = "d1024") { 1024 } else { 512 };
const STAGES: usize = DIM.trailing_zeros() as usize;
const NSH: usize = STAGES * DIM / 2; // shears per lifting butterfly
const NLIN: usize = 2 * NSH + DIM; // parameters per ButterflyLinear
const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const SEED: u64 = 498;
const BOS_ID: u16 = 0;
const EOS_ID: u16 = 1;
const ELECTIONS: &str = "elections.jsonl";
const INIT: &str = "init.bin";

// ---------------------------------------------------------------- small helpers (claude-499)
fn threads() -> usize {
    std::env::var("C498_THREADS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4)
}
/// Map `f` over `0..n` on `threads()` scoped threads, preserving order.
fn par<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let t = threads().max(1);
    let chunk = n.div_ceil(t).max(1);
    let f = &f;
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..n)
            .step_by(chunk)
            .map(|lo| s.spawn(move || (lo..(lo + chunk).min(n)).map(f).collect::<Vec<T>>()))
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}
fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
fn sha(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}
fn ids(tok: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    tok.encode(s).iter().map(|&x| u16::try_from(x).unwrap()).collect()
}
fn load_tok(path: &str) -> ByteBpeTokenizer {
    let tb = fs::read(path).unwrap();
    assert_eq!(sha(&tb), T_SHA, "tokenizer sha");
    ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap()
}
/// `--key value` flags; `--shuffle-labels` takes no value.
fn flags(a: &[String]) -> HashMap<String, String> {
    let mut m = HashMap::new();
    let mut i = 0;
    while i < a.len() {
        let k = a[i].strip_prefix("--").unwrap_or_else(|| panic!("unexpected argument {}", a[i]));
        if k == "shuffle-labels" {
            m.insert(k.to_owned(), String::new());
            i += 1;
            continue;
        }
        let v = a.get(i + 1).unwrap_or_else(|| panic!("--{k} needs a value"));
        m.insert(k.to_owned(), v.clone());
        i += 2;
    }
    m
}
fn need<'a>(m: &'a HashMap<String, String>, k: &str) -> &'a str {
    m.get(k).unwrap_or_else(|| panic!("--{k} is required"))
}
fn fresh(path: &str) {
    assert!(!Path::new(path).exists(), "refusing to overwrite {path}");
}
fn f64_bytes(v: &[f64]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn read_f64(path: &str) -> Vec<f64> {
    fs::read(path).unwrap().chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect()
}

// ---------------------------------------------------------------- dialogs (claude-511 trainer)
/// Copied from `claude-511/trainer/src/gate0.rs` (`Dialog`, `Turn`).
#[derive(Deserialize, Serialize, Clone)]
struct Dialog {
    id: String,
    kind: String,
    turns: Vec<Turn>,
}
#[derive(Deserialize, Serialize, Clone)]
struct Turn {
    role: String,
    content: String,
}
#[derive(Deserialize)]
struct DialogFile {
    dialogs: Vec<Dialog>,
}
/// Copied from `claude-511/trainer/src/gate0.rs` (`msgs`).
fn msgs<'a>(turns: &'a [(&'static str, &'a str)]) -> Vec<Message<'a>> {
    turns.iter().map(|&(role, content)| Message { role, content }).collect()
}
/// Copied from `claude-511/trainer/src/gate0.rs` (`encode_prompt`).
fn encode_prompt(tok: &ByteBpeTokenizer, turns: &[(&'static str, &str)]) -> Result<Vec<u16>, String> {
    let proto = DialogueProtocol::literal_roles_v2(tok).map_err(|e| format!("{e}"))?;
    let enc = proto.bind(tok).map_err(|e| format!("{e}"))?;
    let (d, _) = enc.encode_assistant_prefix_with_user_range(&msgs(turns));
    Ok(d.tokens.iter().map(|&t| t as u16).collect())
}
/// Copied from `claude-511/trainer/src/gate0.rs` (`encode_dialog_training`): the training document
/// and its mask (1 on every reply token and its EOS), checked fail closed against the client prefix.
fn encode_dialog_training(tok: &ByteBpeTokenizer, d: &Dialog) -> Result<(Vec<u16>, Vec<u8>), String> {
    let bad = |what: &str| Err(format!("dialog {}: {what}", d.id));
    let t = &d.turns;
    let shape_ok = t.first().is_some_and(|x| x.role == "user")
        && t.last().is_some_and(|x| x.role == "assistant")
        && t.iter().all(|x| (x.role == "user" || x.role == "assistant") && !x.content.trim().is_empty())
        && !t.windows(2).any(|w| w[0].role == "assistant" && w[1].role == "assistant");
    if !shape_ok {
        return bad("turns must start with user, end with assistant, never repeat assistant, and be nonempty");
    }
    let role = |r: &str| -> &'static str { if r == "user" { "user" } else { "assistant" } };
    let all: Vec<(&'static str, &str)> = t.iter().map(|x| (role(&x.role), x.content.as_str())).collect();
    let proto = DialogueProtocol::literal_roles_v2(tok).map_err(|e| format!("{e}"))?;
    let enc = proto.bind(tok).map_err(|e| format!("{e}"))?;
    let doc = enc.encode_document(&msgs(&all));
    if doc.emitted_turns != t.len() || doc.special_token_occurrences != 0 || doc.tokens.last() != Some(&u32::from(EOS_ID)) {
        return bad("bad training document");
    }
    let toks: Vec<u16> = doc.tokens.iter().map(|&x| x as u16).collect();
    let mask = doc.response_mask;
    if mask.len() != toks.len() {
        return bad("mask length");
    }
    let mut want = vec![0u8; toks.len()];
    let mut end = 0usize;
    for (i, turn) in t.iter().enumerate().filter(|(_, x)| x.role == "assistant") {
        let p = encode_prompt(tok, &all[..i])?;
        if !toks.starts_with(&p) || p.len() < end {
            return bad("a client prefix is not a prefix of the training document");
        }
        let e = p.len() + toks[p.len()..].iter().position(|&x| x == EOS_ID).ok_or("no EOS after a reply")?;
        let ids: Vec<u32> = toks[p.len()..e].iter().map(|&x| u32::from(x)).collect();
        let raw = tok.decode(&ids);
        if raw.strip_prefix(' ').unwrap_or(&raw) != turn.content {
            return bad("a reply span does not decode to its reply");
        }
        want[p.len()..=e].iter_mut().for_each(|m| *m = 1);
        end = e + 1;
    }
    if end != toks.len() || want != mask {
        return bad("the loss mask is not exactly the replies and their EOS");
    }
    Ok((toks, mask))
}
/// Copied from `claude-511/trainer/src/value_census.rs` (`user_ranges`): content ranges of the user
/// messages that start before `p`, after each user marker up to the next assistant marker (or `p`).
fn user_ranges(toks: &[u16], p: usize, user: &[u16], asst: &[u16]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut open: Option<usize> = None;
    let mut i = 0usize;
    while i < p {
        if toks[i..p].starts_with(user) {
            if let Some(s) = open.take() {
                out.push((s, i));
            }
            i += user.len();
            open = Some(i);
        } else if toks[i..p].starts_with(asst) {
            if let Some(s) = open.take() {
                out.push((s, i));
            }
            i += asst.len();
        } else {
            i += 1;
        }
    }
    if let Some(s) = open {
        out.push((s, p));
    }
    out
}
/// Copied from `claude-511/trainer/src/value_census.rs` (`gold_span`): the longest run of reply
/// tokens `toks[p..e]` that also sits inside one user range; the latest such. `(start, len)`.
fn gold_span(toks: &[u16], p: usize, e: usize, ranges: &[(usize, usize)]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for &(s, t) in ranges {
        for a in s..t {
            for r in p..e {
                let mut l = 0usize;
                while a + l < t && r + l < e && toks[a + l] == toks[r + l] {
                    l += 1;
                }
                if l > 0 && best.map_or(true, |(ba, bl)| l > bl || (l == bl && a > ba)) {
                    best = Some((a, l));
                }
            }
        }
    }
    best
}

// ---------------------------------------------------------------- elections (token logic only)
/// Token ids the cut needs; obtained as `gate0b.rs::session_rows_config` does.
struct Marks {
    stop: u16,
    user: Vec<u16>,
    asst: Vec<u16>,
    sep: Vec<u16>, // the tokens of "\n", which the v2 format puts before the next marker
}
fn marks(tok: &ByteBpeTokenizer) -> Marks {
    let dot = ids(tok, ".");
    assert_eq!(dot.len(), 1, "the full stop is not one token");
    Marks { stop: dot[0], user: ids(tok, "User:"), asst: ids(tok, "Assistant:"), sep: ids(tok, "\n") }
}
/// Maximal mask==1 runs: `(first reply token, its EOS)`.
fn reply_runs(mask: &[u8]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < mask.len() {
        if mask[i] == 1 {
            let s = i;
            while i + 1 < mask.len() && mask[i + 1] == 1 {
                i += 1;
            }
            out.push((s, i));
        }
        i += 1;
    }
    out
}
/// Sentences of one content range: each full stop ends its sentence; the range end ends the last.
fn sentences(toks: &[u16], (s, e): (usize, usize), stop: u16) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut a = s;
    for j in s..e {
        if toks[j] == stop {
            out.push((a, j + 1));
            a = j + 1;
        }
    }
    if a < e {
        out.push((a, e));
    }
    out
}
#[derive(Debug, PartialEq)]
struct Spans {
    cands: Vec<(usize, usize)>,
    question: (usize, usize),
    gold_span: Option<(usize, usize)>,
    gold: Option<usize>,
}
/// The election of the reply `toks[p..eos]`: candidates are the sentences of the user content
/// before the question; the question is the last sentence of the latest user message. None when
/// there is no question. Gold is the candidate that holds the whole gold span.
fn election_spans(toks: &[u16], p: usize, eos: usize, m: &Marks) -> Option<Spans> {
    let ranges: Vec<(usize, usize)> = user_ranges(toks, p, &m.user, &m.asst)
        .into_iter()
        .map(|(s, mut e)| {
            while e > s && m.sep.contains(&toks[e - 1]) {
                e -= 1;
            }
            (s, e)
        })
        .filter(|r| r.0 < r.1)
        .collect();
    let mut all: Vec<Vec<(usize, usize)>> = ranges.iter().map(|&r| sentences(toks, r, m.stop)).collect();
    let question = all.last_mut()?.pop()?;
    let cands: Vec<(usize, usize)> = all.into_iter().flatten().collect();
    let gs = gold_span(toks, p, eos, &ranges);
    let gold = gs.and_then(|(a, l)| cands.iter().position(|&(s, t)| s <= a && a + l <= t));
    Some(Spans { cands, question, gold_span: gs, gold })
}
fn gold_class(gold: Option<usize>, n: usize) -> &'static str {
    match gold {
        None => "none",
        Some(_) if n == 1 => "only",
        Some(0) => "first",
        Some(g) if g + 1 == n => "last",
        Some(_) => "middle",
    }
}
/// The question string the wording split hashes. For kind "third", every word of the question
/// whose alphabetic core is a capitalised word stated earlier by the user (a name) becomes "{NAME}".
fn question_key(kind: &str, question: &str, earlier: &str) -> String {
    let q = question.trim();
    if kind != "third" {
        return q.to_owned();
    }
    let names: HashSet<&str> = earlier
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| w.chars().next().is_some_and(char::is_uppercase) && *w != "I")
        .collect();
    q.split(' ')
        .map(|w| {
            let core: String = w.chars().skip_while(|c| !c.is_alphabetic()).take_while(|c| c.is_alphabetic()).collect();
            if !core.is_empty() && names.contains(core.as_str()) {
                w.replacen(&core, "{NAME}", 1)
            } else {
                w.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
/// FNV-1a 64 of the UTF-8 bytes.
fn fnv1a64(b: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &x in b {
        h ^= u64::from(x);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}
/// Held out (scored) under a split; everything else is the fit side.
fn held_out(split: &str, r: &Rec) -> bool {
    match split {
        "new-dialogs" => fnv1a64(r.dialog.as_bytes()) % 5 == 4,
        "new-wordings" => fnv1a64(format!("{}\u{1f}{}", r.kind, r.qkey).as_bytes()) % 4 == 3,
        _ => panic!("--split is new-dialogs or new-wordings"),
    }
}
/// Control (i): each election's partner is the next one in cyclic order from another dialog with
/// a different question key (kind and key).
fn control_pairs(recs: &[&Rec]) -> Vec<Option<usize>> {
    let n = recs.len();
    let k = |r: &Rec| (r.kind.clone(), r.qkey.clone());
    (0..n)
        .map(|i| {
            (1..n)
                .map(|d| (i + d) % n)
                .find(|&j| k(recs[j]) != k(recs[i]) && recs[j].dialog != recs[i].dialog)
        })
        .collect()
}

// ---------------------------------------------------------------- extract
/// One election. Pooled frames are the integer means (floor) of the i32 frame `n`.
#[derive(Serialize, Deserialize, Clone)]
struct Rec {
    dialog: String,
    kind: String,
    reply: usize,
    question: String,
    qkey: String,
    n_cand: usize,
    gold: Option<usize>,
    gold_class: String,
    gold_span: Option<(usize, usize)>,
    q_range: (usize, usize),
    cand_ranges: Vec<(usize, usize)>,
    q: Vec<i32>,
    keys: Vec<Vec<i32>>,
    /// Max over the candidate's positions of the native read score at the read step; None when
    /// no position of the candidate has a visible memory entry.
    native: Vec<Option<i64>>,
}
fn pool(frames: &[Vec<i32>], (s, e): (usize, usize)) -> Vec<i32> {
    let n = (e - s) as i64;
    (0..DIM)
        .map(|c| ((s..e).map(|t| i64::from(frames[t][c])).sum::<i64>().div_euclid(n)) as i32)
        .collect()
}
struct DialogOut {
    recs: Vec<Rec>,
    no_cand: usize,
    positions_without_entry: usize,
    key_checked: usize,
    key_equal: usize,
}
fn extract_dialog(p: &ButterflyV4Prepared, tok: &ByteBpeTokenizer, m: &Marks, d: &Dialog) -> DialogOut {
    let (toks, mask) = encode_dialog_training(tok, d).unwrap();
    let replies = reply_runs(&mask);
    let mut sess = p.new_session();
    let mut frames: Vec<Vec<i32>> = Vec::with_capacity(toks.len());
    let mut couts: Vec<Vec<i32>> = Vec::with_capacity(toks.len());
    let mut nat: Vec<Vec<Option<i64>>> = vec![Vec::new(); replies.len()];
    let (mut key_checked, mut key_equal) = (0, 0);
    for (pos, &id) in toks.iter().enumerate() {
        p.step_greedy(id, &mut sess).unwrap();
        let kc = sess.kv_last.as_ref().expect("model must carry a KV read");
        assert_eq!(kc.step, pos);
        assert_eq!(kc.n.len(), DIM);
        frames.push(kc.n.to_vec());
        couts.push(kc.c_out[..D].to_vec());
        if let Some(r) = replies.iter().position(|&(rp, _)| rp == pos + 1) {
            // The read step: the native score of every visible entry, by the entry's position.
            let q_last: [i32; D] = kc.q_out[..D].try_into().unwrap();
            let mem = &sess.kv_mem;
            let mut by_pos = vec![None; pos + 1];
            for j in mem.start..mem.keys.len() {
                let e = mem.entry_step[j];
                if e >= 1 && e <= pos && mem.tokens[j] == toks[e] {
                    by_pos[e] = Some(i64::from(kv_score(&q_last, &mem.keys[j])));
                    key_checked += 1;
                    key_equal += usize::from(mem.keys[j].as_slice() == couts[e - 1].as_slice());
                }
            }
            nat[r] = by_pos;
        }
    }
    let mut out = DialogOut { recs: Vec::new(), no_cand: 0, positions_without_entry: 0, key_checked, key_equal };
    for (r, &(rp, eos)) in replies.iter().enumerate() {
        let Some(sp) = election_spans(&toks, rp, eos, m).filter(|s| !s.cands.is_empty()) else {
            out.no_cand += 1;
            continue;
        };
        let text = |(a, b): (usize, usize)| tok.decode(&toks[a..b].iter().map(|&x| u32::from(x)).collect::<Vec<u32>>());
        let question = text(sp.question).trim().to_owned();
        let earlier: String = sp.cands.iter().map(|&c| text(c)).collect::<Vec<_>>().join(" ");
        let native: Vec<Option<i64>> = sp
            .cands
            .iter()
            .map(|&(s, e)| (s..e).filter_map(|t| nat[r].get(t).copied().flatten()).max())
            .collect();
        out.positions_without_entry += sp
            .cands
            .iter()
            .map(|&(s, e)| (s..e).filter(|&t| nat[r].get(t).copied().flatten().is_none()).count())
            .sum::<usize>();
        out.recs.push(Rec {
            dialog: d.id.clone(),
            kind: d.kind.clone(),
            reply: r,
            qkey: question_key(&d.kind, &question, &earlier),
            question,
            n_cand: sp.cands.len(),
            gold: sp.gold,
            gold_class: gold_class(sp.gold, sp.cands.len()).to_owned(),
            gold_span: sp.gold_span,
            q_range: sp.question,
            cand_ranges: sp.cands.clone(),
            q: pool(&frames, sp.question),
            keys: sp.cands.iter().map(|&c| pool(&frames, c)).collect(),
            native,
        });
    }
    out
}
fn init_params(m: &ButterflyV4Model) -> Vec<f64> {
    let kv = m.kv.as_ref().expect("KV read");
    let mut p = Vec::with_capacity(2 * NLIN);
    for l in [&kv.wq, &kv.wk] {
        assert_eq!(l.b_in.shears.len(), NSH);
        assert_eq!(l.diag_q12.len(), DIM);
        p.extend(l.b_in.shears.iter().map(|&x| f64::from(x) / 32768.0));
        p.extend(l.diag_q12.iter().map(|&x| f64::from(x) / 4096.0));
        p.extend(l.b_out.shears.iter().map(|&x| f64::from(x) / 32768.0));
    }
    p
}
fn load_inputs(f: &HashMap<String, String>) -> (ButterflyV4Model, ButterflyV4Prepared, ByteBpeTokenizer, Vec<Dialog>, Value) {
    let mb = fs::read(need(f, "model")).unwrap();
    let mut model = ButterflyV4Model::from_bytes(&mb).unwrap();
    // A base with no in-context read (f0) gets an untrained one, as the trainer attaches it
    // (`enable_kv_read`), so the normalised frame `n` and the Wq/Wk initial values exist. The
    // trunk is not changed. The native baseline of such a model is an untrained read.
    let attached = model.kv.is_none();
    if attached {
        let seed: u64 = need(f, "attach-kv-seed").parse().expect("--attach-kv-seed: a u64");
        model.enable_kv_read(seed).unwrap();
    }
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let tok = load_tok(need(f, "tokenizer"));
    let db = fs::read(need(f, "dialogs")).unwrap();
    let dialogs = serde_json::from_slice::<DialogFile>(&db).unwrap().dialogs;
    let shas = json!({"model": sha(&mb), "tokenizer": T_SHA, "dialogs": sha(&db),
        "kv_read_attached_untrained": attached, "attach_kv_seed": f.get("attach-kv-seed")});
    (model, prep, tok, dialogs, shas)
}
fn extract(a: &[String]) {
    let f = flags(a);
    let out = need(&f, "out");
    fresh(out);
    let (model, prep, tok, dialogs, shas) = load_inputs(&f);
    let m = marks(&tok);
    let outs = par(dialogs.len(), |i| extract_dialog(&prep, &tok, &m, &dialogs[i]));
    fs::create_dir_all(out).unwrap();
    let mut lines = String::new();
    let mut hist: BTreeMap<usize, usize> = BTreeMap::new();
    let mut per: BTreeMap<String, BTreeMap<&str, usize>> = BTreeMap::new();
    let (mut n, mut no_gold, mut one, mut no_cand, mut wo, mut kc, mut ke) = (0, 0, 0, 0, 0, 0, 0);
    for (d, o) in dialogs.iter().zip(&outs) {
        let k = per.entry(d.kind.clone()).or_default();
        *k.entry("dialogs").or_default() += 1;
        *k.entry("replies_without_candidates").or_default() += o.no_cand;
        no_cand += o.no_cand;
        wo += o.positions_without_entry;
        kc += o.key_checked;
        ke += o.key_equal;
        for r in &o.recs {
            n += 1;
            *hist.entry(r.n_cand).or_default() += 1;
            *k.entry("elections").or_default() += 1;
            if r.gold.is_none() {
                no_gold += 1;
                *k.entry("no_gold").or_default() += 1;
            }
            if r.n_cand == 1 {
                one += 1;
                *k.entry("one_candidate").or_default() += 1;
            }
            if r.gold.is_some() && r.n_cand >= 2 {
                *k.entry("rated").or_default() += 1;
            }
            lines.push_str(&serde_json::to_string(r).unwrap());
            lines.push('\n');
        }
    }
    fs::write(format!("{out}/{ELECTIONS}"), &lines).unwrap();
    let init = f64_bytes(&init_params(&model));
    fs::write(format!("{out}/{INIT}"), &init).unwrap();
    let j = json!({
        "dialogs": dialogs.len(), "elections": n, "no_gold": no_gold, "one_candidate": one,
        "replies_without_candidates": no_cand, "candidate_count_histogram": hist, "per_kind": per,
        "native": {"candidate_positions_without_memory_entry": wo,
            "entries_key_checked": kc, "entries_key_equal_c_out_at_step_minus_1": ke},
        "storage": "elections.jsonl: one JSON election per line; q and keys are i32 floor means of the frame n; init.bin: f64 LE Bq[a_in|g|a_out], Bk[same] from the snapshot's Wq, Wk",
        "elections_jsonl_sha256": sha(lines.as_bytes()), "init_bin_sha256": sha(&init), "inputs": shas,
    });
    fs::write(format!("{out}/extract.json"), serde_json::to_string_pretty(&j).unwrap()).unwrap();
    println!("{j}");
}
fn load(dir: &str) -> Vec<Rec> {
    fs::read_to_string(format!("{dir}/{ELECTIONS}"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

// ---------------------------------------------------------------- selfcheck (revision item 6)
/// Second pass, written independently of `pool`: prefix sums over the stored frames.
fn pool_prefix(prefix: &[Vec<i64>], (s, e): (usize, usize)) -> Vec<i32> {
    (0..DIM).map(|c| (prefix[e][c] - prefix[s][c]).div_euclid((e - s) as i64) as i32).collect()
}
/// Token-level checks on one dialog's elections; returns the failures.
fn check_tokens(toks: &[u16], m: &Marks, recs: &[&Rec]) -> Vec<String> {
    let mut bad = Vec::new();
    // Length of the role marker starting at each position (0 when none).
    let marker_at: Vec<usize> = (0..toks.len())
        .map(|i| {
            if toks[i..].starts_with(&m.user) {
                m.user.len()
            } else if toks[i..].starts_with(&m.asst) {
                m.asst.len()
            } else {
                0
            }
        })
        .collect();
    for r in recs {
        if r.n_cand == 0 || r.cand_ranges.len() != r.n_cand || r.keys.len() != r.n_cand {
            bad.push(format!("{} reply {}: no candidate or shape", r.dialog, r.reply));
        }
        if let (Some(g), Some((a, l))) = (r.gold, r.gold_span) {
            let (s, e) = r.cand_ranges[g];
            if !(s <= a && a + l <= e) {
                bad.push(format!("{} reply {}: gold sentence does not hold the gold span", r.dialog, r.reply));
            }
        }
        for &(s, e) in r.cand_ranges.iter().chain(std::iter::once(&r.q_range)) {
            let tok_bad = toks[s..e].iter().any(|&t| t == BOS_ID || t == EOS_ID);
            let mark_bad = (0..e.min(toks.len())).any(|i| marker_at[i] > 0 && i + marker_at[i] > s);
            if s >= e || tok_bad || mark_bad {
                bad.push(format!("{} reply {}: BOS, EOS or a role marker inside a pooled range", r.dialog, r.reply));
            }
        }
    }
    bad
}
fn selfcheck(a: &[String]) {
    let f = flags(a);
    let dir = need(&f, "dir");
    let recs = load(dir);
    let (_, prep, tok, dialogs, _) = load_inputs(&f);
    let m = marks(&tok);
    let by_dialog: HashMap<&str, Vec<&Rec>> = recs.iter().fold(HashMap::new(), |mut h, r| {
        h.entry(r.dialog.as_str()).or_insert_with(Vec::new).push(r);
        h
    });
    let ex: Value = serde_json::from_str(&fs::read_to_string(format!("{dir}/extract.json")).unwrap()).unwrap();
    let mut fails: Vec<String> = Vec::new();
    // Token checks on every dialog.
    let toks_of: Vec<Vec<u16>> = par(dialogs.len(), |i| encode_dialog_training(&tok, &dialogs[i]).unwrap().0);
    for (d, toks) in dialogs.iter().zip(&toks_of) {
        if let Some(rs) = by_dialog.get(d.id.as_str()) {
            fails.extend(check_tokens(toks, &m, rs));
        }
    }
    // Native key identity (claude-499 U0 (d)), as extract counted it.
    let nat = &ex["native"];
    if nat["entries_key_checked"] != nat["entries_key_equal_c_out_at_step_minus_1"] || nat["entries_key_checked"] == 0 {
        fails.push(format!("native key identity: {nat}"));
    }
    // Second pass over the first 100 dialogs: fresh session, prefix-sum means, exact equality.
    let first: Vec<usize> = (0..dialogs.len().min(100)).collect();
    let second = par(first.len(), |k| {
        let toks = &toks_of[first[k]];
        let mut sess = prep.new_session();
        let mut prefix = vec![vec![0i64; DIM]];
        for &id in toks {
            prep.step_greedy(id, &mut sess).unwrap();
            let n = &sess.kv_last.as_ref().unwrap().n;
            let next: Vec<i64> = prefix.last().unwrap().iter().zip(n.iter()).map(|(s, &x)| s + i64::from(x)).collect();
            prefix.push(next);
        }
        let mut cmp = (0usize, 0usize);
        for r in by_dialog.get(dialogs[first[k]].id.as_str()).into_iter().flatten() {
            for (rng, v) in std::iter::once((r.q_range, &r.q)).chain(r.cand_ranges.iter().copied().zip(&r.keys)) {
                cmp.0 += 1;
                cmp.1 += usize::from(&pool_prefix(&prefix, rng) == v);
            }
        }
        cmp
    });
    let (pooled, equal) = second.iter().fold((0, 0), |s, c| (s.0 + c.0, s.1 + c.1));
    if pooled == 0 || pooled != equal {
        fails.push(format!("second pass: {equal} of {pooled} pooled means equal"));
    }
    let j = json!({"elections": recs.len(), "second_pass_dialogs": first.len(), "second_pass_pooled": pooled,
        "second_pass_equal": equal, "failures": fails.len(), "first_failures": fails.iter().take(20).collect::<Vec<_>>(),
        "pass": fails.is_empty()});
    println!("{j}");
    if !fails.is_empty() {
        std::process::exit(1);
    }
}

// ---------------------------------------------------------------- float butterfly (claude-499, verbatim)
/// Float lifting butterfly with `ButterflyLinear`'s pair order; `cache` gets each stage's input.
fn lift_fwd(alpha: &[f64], x: &mut [f64], mut cache: Option<&mut Vec<Vec<f64>>>) {
    let half = DIM / 2;
    for st in 0..STAGES {
        if let Some(c) = cache.as_deref_mut() {
            c.push(x.to_vec());
        }
        let stride = 1usize << st;
        let mut pi = 0;
        let mut base = 0;
        while base < DIM {
            for off in 0..stride {
                let (i, j) = (base + off, base + off + stride);
                let al = alpha[st * half + pi];
                let be = -2.0 * al / (1.0 + al * al);
                let a1 = x[i] + al * x[j];
                let b1 = x[j] + be * a1;
                x[i] = a1 + al * b1;
                x[j] = b1;
                pi += 1;
            }
            base += 2 * stride;
        }
    }
}
/// Backward through `lift_fwd`: `dx` holds d/d(output) on entry and d/d(input) on return.
fn lift_bwd(alpha: &[f64], cache: &[Vec<f64>], dx: &mut [f64], galpha: &mut [f64]) {
    let half = DIM / 2;
    for st in (0..STAGES).rev() {
        let xin = &cache[st];
        let stride = 1usize << st;
        let mut pi = 0;
        let mut base = 0;
        while base < DIM {
            for off in 0..stride {
                let (i, j) = (base + off, base + off + stride);
                let w = st * half + pi;
                let al = alpha[w];
                let den = 1.0 + al * al;
                let be = -2.0 * al / den;
                let dbe = -2.0 * (1.0 - al * al) / (den * den);
                let (a, bb) = (xin[i], xin[j]);
                let a1 = a + al * bb;
                let b1 = bb + be * a1;
                let (da2, db1o) = (dx[i], dx[j]);
                // a2 = a1 + al*b1
                let mut da1 = da2;
                let mut g = da2 * b1;
                let db1 = db1o + da2 * al;
                // b1 = b + be*a1
                let mut db = db1;
                da1 += db1 * be;
                g += db1 * a1 * dbe;
                // a1 = a + al*b
                let da = da1;
                db += da1 * al;
                g += da1 * bb;
                galpha[w] += g;
                dx[i] = da;
                dx[j] = db;
                pi += 1;
            }
            base += 2 * stride;
        }
    }
}
struct LinCache {
    c_in: Vec<Vec<f64>>,
    z: Vec<f64>,
    c_out: Vec<Vec<f64>>,
}
/// y = R_out diag(g) R_in x over one ButterflyLinear's parameter slice `[a_in | g | a_out]`.
fn lin_fwd(p: &[f64], x: &[f64], cache: bool) -> (Vec<f64>, Option<LinCache>) {
    let (a_in, rest) = p.split_at(NSH);
    let (g, a_out) = rest.split_at(DIM);
    let mut h = x.to_vec();
    let mut ci = Vec::new();
    lift_fwd(a_in, &mut h, cache.then_some(&mut ci));
    let z = h.clone();
    for (v, gg) in h.iter_mut().zip(g) {
        *v *= gg;
    }
    let mut co = Vec::new();
    lift_fwd(a_out, &mut h, cache.then_some(&mut co));
    (h, cache.then(|| LinCache { c_in: ci, z, c_out: co }))
}
fn lin_bwd(p: &[f64], c: &LinCache, dy: &[f64], grad: &mut [f64]) {
    let (a_in, rest) = p.split_at(NSH);
    let (g, a_out) = rest.split_at(DIM);
    let (ga_in, grest) = grad.split_at_mut(NSH);
    let (gg, ga_out) = grest.split_at_mut(DIM);
    let mut d = dy.to_vec();
    lift_bwd(a_out, &c.c_out, &mut d, ga_out);
    for k in 0..DIM {
        gg[k] += d[k] * c.z[k];
        d[k] *= g[k];
    }
    lift_bwd(a_in, &c.c_in, &mut d, ga_in);
}
fn fl(v: &[i32]) -> Vec<f64> {
    v.iter().map(|&x| f64::from(x) / 32768.0).collect()
}
fn dotf(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
/// Butterfly-class margin q~·(k~_g − k~_o) over the first 64 outputs.
fn bfly_margin(p: &[f64], q: &[f64], kg: &[f64], ko: &[f64]) -> f64 {
    let (pq, pk) = p.split_at(NLIN);
    let qt = lin_fwd(pq, q, false).0;
    let g = lin_fwd(pk, kg, false).0;
    let o = lin_fwd(pk, ko, false).0;
    (0..D).map(|c| qt[c] * (g[c] - o[c])).sum()
}
/// Loss contribution and gradient of one election, (m − 1)².
fn bfly_grad(p: &[f64], q: &[f64], kg: &[f64], ko: &[f64], grad: &mut [f64]) -> f64 {
    let (pq, pk) = p.split_at(NLIN);
    let (qt, cq) = lin_fwd(pq, q, true);
    let (g, cg) = lin_fwd(pk, kg, true);
    let (o, co) = lin_fwd(pk, ko, true);
    let m: f64 = (0..D).map(|c| qt[c] * (g[c] - o[c])).sum();
    let r = m - 1.0;
    let mut dq = vec![0.0; DIM];
    let mut dg = vec![0.0; DIM];
    let mut dox = vec![0.0; DIM];
    for c in 0..D {
        dq[c] = 2.0 * r * (g[c] - o[c]);
        dg[c] = 2.0 * r * qt[c];
        dox[c] = -2.0 * r * qt[c];
    }
    let (gq, gk) = grad.split_at_mut(NLIN);
    lin_bwd(pq, &cq.unwrap(), &dq, gq);
    lin_bwd(pk, &cg.unwrap(), &dg, gk);
    lin_bwd(pk, &co.unwrap(), &dox, gk);
    r * r
}
/// One training pair: gold key `kg` against one other candidate's key `ko` (claude-499's election).
struct El {
    q: Vec<f64>,
    kg: Vec<f64>,
    ko: Vec<f64>,
}
fn diff(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| x - y).collect()
}
fn fit_bilinear(tr: &[El]) -> (Vec<f64>, Value) {
    let n = tr.len();
    let ds: Vec<Vec<f64>> = tr.iter().map(|e| diff(&e.kg, &e.ko)).collect();
    let kmat: Vec<Vec<f64>> = par(n, |i| {
        (0..n).map(|j| dotf(&tr[i].q, &tr[j].q) * dotf(&ds[i], &ds[j])).collect()
    });
    let lam = 1e-3 * (0..n).map(|i| kmat[i][i]).sum::<f64>() / n as f64;
    let bvec = vec![1.0; n];
    let matvec = |x: &[f64]| -> Vec<f64> { par(n, |i| dotf(&kmat[i], x) + lam * x[i]) };
    let mut x = vec![0.0; n];
    let mut r = bvec.clone();
    let mut pv = r.clone();
    let bn = dotf(&bvec, &bvec).sqrt();
    let mut rr = dotf(&r, &r);
    let mut it = 0;
    while it < 5000 && rr.sqrt() / bn > 1e-10 {
        let ap = matvec(&pv);
        let al = rr / dotf(&pv, &ap);
        for i in 0..n {
            x[i] += al * pv[i];
            r[i] -= al * ap[i];
        }
        let rn = dotf(&r, &r);
        let be = rn / rr;
        rr = rn;
        for i in 0..n {
            pv[i] = r[i] + be * pv[i];
        }
        it += 1;
    }
    // True residual.
    let ax = matvec(&x);
    let tres = (0..n).map(|i| (ax[i] - 1.0).powi(2)).sum::<f64>().sqrt() / bn;
    // M = Σ α_i q_i d_iᵀ.
    let rowsm = par(DIM, |a| {
        let mut row = vec![0.0; DIM];
        for i in 0..n {
            let c = x[i] * tr[i].q[a];
            for (rv, dv) in row.iter_mut().zip(&ds[i]) {
                *rv += c * dv;
            }
        }
        row
    });
    let mm: Vec<f64> = rowsm.into_iter().flatten().collect();
    (mm, json!({"lambda": lam, "cg_iterations": it, "cg_relative_residual": rr.sqrt() / bn,
        "true_relative_residual": tres}))
}
fn fit_butterfly(p0: &[f64], tr: &[El]) -> (Vec<f64>, Value) {
    let n = tr.len();
    let mut p = p0.to_vec();
    let np = p.len();
    let (mut m1, mut m2) = (vec![0.0; np], vec![0.0; np]);
    let (lr, b1, b2, eps) = (1e-3, 0.9, 0.999, 1e-8);
    let t = threads();
    let chunk = n.div_ceil(t);
    let mut losses = BTreeMap::new();
    let loss_of = |p: &[f64]| -> f64 {
        par(n, |i| {
            let e = &tr[i];
            (bfly_margin(p, &e.q, &e.kg, &e.ko) - 1.0).powi(2)
        })
        .iter()
        .sum::<f64>()
            / n as f64
    };
    for step in 0..2000usize {
        let parts = par(t, |c| {
            let mut g = vec![0.0; np];
            let mut l = 0.0;
            for e in &tr[(c * chunk).min(n)..((c + 1) * chunk).min(n)] {
                l += bfly_grad(&p, &e.q, &e.kg, &e.ko, &mut g);
            }
            (g, l)
        });
        let mut g = vec![0.0; np];
        let mut l = 0.0;
        for (gc, lc) in parts {
            for (a, bb) in g.iter_mut().zip(gc) {
                *a += bb;
            }
            l += lc;
        }
        if step % 500 == 0 {
            losses.insert(step.to_string(), l / n as f64);
            eprintln!("[c514] adam step {step} loss {}", l / n as f64);
        }
        let k = (step + 1) as i32;
        for i in 0..np {
            let gi = g[i] / n as f64;
            m1[i] = b1 * m1[i] + (1.0 - b1) * gi;
            m2[i] = b2 * m2[i] + (1.0 - b2) * gi * gi;
            let mh = m1[i] / (1.0 - b1.powi(k));
            let vh = m2[i] / (1.0 - b2.powi(k));
            p[i] -= lr * mh / (vh.sqrt() + eps);
        }
    }
    losses.insert("2000".into(), loss_of(&p));
    (p, json!({"adam_loss": losses}))
}

// ---------------------------------------------------------------- fit and score
const BILINEAR_MAX_PAIRS: usize = 8192;
/// Elections that enter fits and rates: a gold sentence and at least two candidates.
fn rated(r: &Rec) -> bool {
    r.gold.is_some() && r.n_cand >= 2
}
/// Both recipes on the fit side of `split`: gold against each other candidate. With `shuffle`,
/// each fit election's gold is replaced by a seeded draw among its candidates (control (ii)).
fn fit_recs(recs: &[Rec], split: &str, p0: &[f64], shuffle: bool) -> (Vec<f64>, Value) {
    let mut st = SEED;
    let mut tr = Vec::new();
    let mut n = 0;
    for r in recs.iter().filter(|r| rated(r) && !held_out(split, r)) {
        n += 1;
        let g = if shuffle { (splitmix(&mut st) % r.n_cand as u64) as usize } else { r.gold.unwrap() };
        let q = fl(&r.q);
        for o in (0..r.n_cand).filter(|&o| o != g) {
            tr.push(El { q: q.clone(), kg: fl(&r.keys[g]), ko: fl(&r.keys[o]) });
        }
    }
    assert!(!tr.is_empty(), "no fit elections on this split");
    // The bilinear upper bound builds a dense pair-by-pair kernel; it is fit on the first
    // BILINEAR_MAX_PAIRS pairs (claude-499 used 8,192 prompts). It is reported, never gated.
    let (mm, bil) = fit_bilinear(&tr[..tr.len().min(BILINEAR_MAX_PAIRS)]);
    let (pb, bf) = fit_butterfly(p0, &tr);
    let mut maps = mm;
    maps.extend(pb);
    (maps, json!({"split": split, "shuffle_labels": shuffle, "fit_elections": n, "fit_pairs": tr.len(),
        "bilinear": bil, "butterfly": bf}))
}
/// Strict pick: the gold score is finite and above every other candidate's (a tie is not gold).
fn picks(s: &[f64], gold: usize) -> bool {
    s[gold].is_finite() && s.iter().enumerate().all(|(i, &v)| i == gold || v < s[gold])
}
fn bfly_scores(pb: &[f64], q: &[f64], keys: &[Vec<f64>]) -> Vec<f64> {
    let (pq, pk) = pb.split_at(NLIN);
    let qt = lin_fwd(pq, q, false).0;
    keys.iter().map(|k| dotf(&qt[..D], &lin_fwd(pk, k, false).0[..D])).collect()
}
fn bil_scores(mm: &[f64], q: &[f64], keys: &[Vec<f64>]) -> Vec<f64> {
    keys.iter().map(|k| (0..DIM).map(|i| q[i] * dotf(&mm[i * DIM..(i + 1) * DIM], k)).sum()).collect()
}
fn buckets(r: &Rec) -> [String; 4] {
    let c = match r.n_cand {
        2 => "2",
        3 => "3",
        _ => "4+",
    };
    ["all".into(), format!("kind:{}", r.kind), format!("candidates:{c}"), format!("gold:{}", r.gold_class)]
}
const METHODS: [&str; 5] = ["butterfly", "bilinear", "raw_dot", "most_recent", "native"];
fn score_recs(recs: &[Rec], split: &str, maps: &[f64]) -> Value {
    assert_eq!(maps.len(), DIM * DIM + 2 * NLIN, "maps layout");
    let (mm, pb) = maps.split_at(DIM * DIM);
    let sc: Vec<&Rec> = recs.iter().filter(|r| rated(r) && held_out(split, r)).collect();
    let keysf: Vec<Vec<Vec<f64>>> = sc.iter().map(|r| r.keys.iter().map(|k| fl(k)).collect()).collect();
    let hits: Vec<[bool; 5]> = par(sc.len(), |i| {
        let r = sc[i];
        let g = r.gold.unwrap();
        let q = fl(&r.q);
        let raw: Vec<f64> = r.keys.iter().map(|k| k.iter().zip(&r.q).map(|(&a, &b)| i64::from(a) * i64::from(b)).sum::<i64>() as f64).collect();
        let recent: Vec<f64> = (0..r.n_cand).map(|c| c as f64).collect();
        let nat: Vec<f64> = r.native.iter().map(|x| x.map_or(f64::NEG_INFINITY, |v| v as f64)).collect();
        [
            picks(&bfly_scores(pb, &q, &keysf[i]), g),
            picks(&bil_scores(mm, &q, &keysf[i]), g),
            picks(&raw, g),
            picks(&recent, g),
            picks(&nat, g),
        ]
    });
    let mut tab: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
    let mut cnt: BTreeMap<String, (usize, f64)> = BTreeMap::new();
    for (r, h) in sc.iter().zip(&hits) {
        for b in buckets(r) {
            let c = cnt.entry(b.clone()).or_default();
            c.0 += 1;
            c.1 += 1.0 / r.n_cand as f64;
            for (mi, m) in METHODS.iter().enumerate() {
                let e = tab.entry(m.to_string()).or_default().entry(b.clone()).or_insert(json!(0));
                *e = json!(e.as_u64().unwrap() + u64::from(h[mi]));
            }
        }
    }
    let rate = |m: &str| -> BTreeMap<String, Value> {
        cnt.iter()
            .map(|(b, &(n, _))| {
                let g = tab.get(m).and_then(|t| t.get(b)).and_then(Value::as_u64).unwrap_or(0);
                (b.clone(), json!({"gold": g, "of": n, "rate": g as f64 / n as f64}))
            })
            .collect()
    };
    let mut methods: BTreeMap<String, Value> = METHODS.iter().map(|m| (m.to_string(), json!(rate(m)))).collect();
    methods.insert("chance".into(), json!(cnt.iter().map(|(b, &(n, s))| (b.clone(), json!({"rate": s / n as f64, "of": n}))).collect::<BTreeMap<_, _>>()));
    // Control (i): the query of another held-out election with a different question key.
    let pairs = control_pairs(&sc);
    let ctl: Vec<Option<[bool; 2]>> = par(sc.len(), |i| {
        pairs[i].map(|j| {
            let q = fl(&sc[j].q);
            let g = sc[i].gold.unwrap();
            [picks(&bfly_scores(pb, &q, &keysf[i]), g), picks(&bil_scores(mm, &q, &keysf[i]), g)]
        })
    });
    let paired: Vec<(usize, [bool; 2])> = ctl.iter().enumerate().filter_map(|(i, c)| c.map(|c| (i, c))).collect();
    let np = paired.len().max(1) as f64;
    let chance_p = paired.iter().map(|&(i, _)| 1.0 / sc[i].n_cand as f64).sum::<f64>() / np;
    let bf_p = paired.iter().filter(|(_, c)| c[0]).count();
    let bl_p = paired.iter().filter(|(_, c)| c[1]).count();
    json!({"split": split, "scored_elections": sc.len(), "rates": methods,
        "control_i_swapped_query": {"paired": paired.len(), "unpaired": sc.len() - paired.len(),
            "butterfly_original_gold": {"gold": bf_p, "rate": bf_p as f64 / np},
            "bilinear_original_gold": {"gold": bl_p, "rate": bl_p as f64 / np},
            "chance": chance_p,
            "butterfly_minus_chance_points": 100.0 * (bf_p as f64 / np - chance_p)},
        "native_unavailable_candidates": sc.iter().map(|r| r.native.iter().filter(|x| x.is_none()).count()).sum::<usize>()})
}
fn fit(a: &[String]) {
    let f = flags(a);
    let (dir, split, out, rep) = (need(&f, "dir"), need(&f, "split"), need(&f, "out"), need(&f, "report"));
    fresh(out);
    fresh(rep);
    let recs = load(dir);
    let p0 = read_f64(&format!("{dir}/{INIT}"));
    assert_eq!(p0.len(), 2 * NLIN, "init.bin layout");
    let (maps, mut j) = fit_recs(&recs, split, &p0, f.contains_key("shuffle-labels"));
    let mb = f64_bytes(&maps);
    fs::write(out, &mb).unwrap();
    j["maps_sha256"] = json!(sha(&mb));
    j["maps_layout"] = json!("f64 LE: M[512*512] row-major, then Bq[a_in 2304|g 512|a_out 2304], Bk[same]");
    fs::write(rep, serde_json::to_string_pretty(&j).unwrap()).unwrap();
    println!("{j}");
}
fn score(a: &[String]) {
    let f = flags(a);
    let (dir, split, mp, rep) = (need(&f, "dir"), need(&f, "split"), need(&f, "maps"), need(&f, "report"));
    fresh(rep);
    let mb = fs::read(mp).unwrap();
    let maps: Vec<f64> = mb.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
    let mut j = score_recs(&load(dir), split, &maps);
    j["maps_sha256"] = json!(sha(&mb));
    fs::write(rep, serde_json::to_string_pretty(&j).unwrap()).unwrap();
    println!("{j}");
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("extract") => extract(&a[2..]),
        Some("selfcheck") => selfcheck(&a[2..]),
        Some("fit") => fit(&a[2..]),
        Some("score") => score(&a[2..]),
        _ => panic!("usage: claude514-ceiling extract|selfcheck|fit|score --flag value ..."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uor_r4_native_vector::butterfly_rotor::ButterflyLinear;
    fn lin_params(l: &ButterflyLinear) -> Vec<f64> {
        let mut p = Vec::new();
        p.extend(l.b_in.shears.iter().map(|&x| f64::from(x) / 32768.0));
        p.extend(l.diag_q12.iter().map(|&x| f64::from(x) / 4096.0));
        p.extend(l.b_out.shears.iter().map(|&x| f64::from(x) / 32768.0));
        p
    }
    fn vecs(seed: u64, n: usize) -> Vec<i32> {
        let mut st = seed;
        (0..n).map(|_| (splitmix(&mut st) % 20001) as i32 - 10000).collect()
    }
    // Synthetic ids: BOS 0, EOS 1, "User:" = [50, 51], "Assistant:" = [52, 53], "." 5, "\n" 9, "?" 6.
    fn mk() -> Marks {
        Marks { stop: 5, user: vec![50, 51], asst: vec![52, 53], sep: vec![9] }
    }
    /// BOS User: 10 11 . 12 13 . 14 \n Assistant: 20 EOS \n User: 15 . 17 18 ? \n Assistant: [13 21] EOS
    fn stream() -> (Vec<u16>, usize, usize) {
        let t = vec![0, 50, 51, 10, 11, 5, 12, 13, 5, 14, 9, 52, 53, 20, 1, 9, 50, 51, 15, 5, 17, 18, 6, 9, 52, 53, 13, 21, 1];
        (t, 26, 28)
    }

    #[test]
    fn sentences_cut_at_stops_and_message_ends_without_markers_or_question() {
        let (t, p, eos) = stream();
        let sp = election_spans(&t, p, eos, &mk()).unwrap();
        assert_eq!(sp.cands, vec![(3, 6), (6, 9), (9, 10), (18, 20)]);
        assert_eq!(sp.question, (20, 23));
        for &(s, e) in sp.cands.iter().chain(std::iter::once(&sp.question)) {
            assert!(t[s..e].iter().all(|&x| ![0, 1, 9, 50, 51, 52, 53].contains(&x)), "range {s}..{e}");
        }
        // The selfcheck's token checks accept these ranges and reject one that takes in a marker.
        let mut r = rec("d", "first", "q");
        r.n_cand = sp.cands.len();
        r.cand_ranges = sp.cands.clone();
        r.keys = vec![vec![0; DIM]; r.n_cand];
        r.gold = sp.gold;
        r.gold_span = sp.gold_span;
        r.q_range = sp.question;
        assert!(check_tokens(&t, &mk(), &[&r]).is_empty());
        r.cand_ranges[2] = (9, 12);
        assert_eq!(check_tokens(&t, &mk(), &[&r]).len(), 1);
        // The first reply has no question before it in the latest message's last sentence only.
        let first = election_spans(&t, 13, 14, &mk()).unwrap();
        assert_eq!(first.question, (9, 10));
        assert_eq!(first.cands, vec![(3, 6), (6, 9)]);
    }

    #[test]
    fn gold_is_the_candidate_holding_the_whole_span() {
        let (t, p, eos) = stream();
        let sp = election_spans(&t, p, eos, &mk()).unwrap();
        assert_eq!(sp.gold_span, Some((7, 1)));
        assert_eq!(sp.gold, Some(1));
        assert_eq!(gold_class(sp.gold, sp.cands.len()), "middle");
        // A reply repeating "11 . 12" crosses a sentence boundary: no gold.
        let mut t2 = t[..26].to_vec();
        t2.extend([11, 5, 12, 1]);
        let sp2 = election_spans(&t2, 26, 29, &mk()).unwrap();
        assert_eq!(sp2.gold_span, Some((4, 3)));
        assert_eq!(sp2.gold, None);
        // A reply with no token in the user text: no gold span at all.
        let mut t3 = t[..26].to_vec();
        t3.extend([40, 1]);
        assert_eq!(election_spans(&t3, 26, 27, &mk()).unwrap().gold_span, None);
    }

    fn rec(dialog: &str, kind: &str, qkey: &str) -> Rec {
        Rec { dialog: dialog.into(), kind: kind.into(), reply: 0, question: qkey.into(), qkey: qkey.into(), n_cand: 2,
            gold: Some(0), gold_class: "first".into(), gold_span: None, q_range: (0, 1), cand_ranges: vec![(0, 1), (1, 2)],
            q: vec![0; DIM], keys: vec![vec![0; DIM]; 2], native: vec![None, None] }
    }

    #[test]
    fn split_hashes_are_deterministic_fnv1a64() {
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
        let r = rec("dlg-17", "first", "Where do I live now?");
        assert_eq!(held_out("new-dialogs", &r), fnv1a64(b"dlg-17") % 5 == 4);
        assert_eq!(held_out("new-wordings", &r), fnv1a64("first\u{1f}Where do I live now?".as_bytes()) % 4 == 3);
        for _ in 0..3 {
            assert_eq!(held_out("new-wordings", &r), held_out("new-wordings", &r.clone()));
        }
        // Names stated earlier become a placeholder for kind "third" only.
        let e = "Marta moved to Lyon. She likes tea.";
        assert_eq!(question_key("third", " Where does Marta's sister live? ", e), "Where does {NAME}'s sister live?");
        assert_eq!(question_key("first", "Where does Marta live?", e), "Where does Marta live?");
    }

    #[test]
    fn control_pairing_never_pairs_the_same_question() {
        let rs: Vec<Rec> = (0..40)
            .map(|i| rec(&format!("d{}", i / 2), ["first", "third"][i % 2], &format!("q{}", i % 3)))
            .collect();
        let refs: Vec<&Rec> = rs.iter().collect();
        let pairs = control_pairs(&refs);
        assert!(pairs.iter().all(Option::is_some));
        for (i, p) in pairs.iter().enumerate() {
            let j = p.unwrap();
            assert!(j != i && rs[j].dialog != rs[i].dialog);
            assert!((rs[j].kind.as_str(), rs[j].qkey.as_str()) != (rs[i].kind.as_str(), rs[i].qkey.as_str()));
        }
        // One question key only: nobody can be paired.
        let same: Vec<Rec> = (0..5).map(|i| rec(&format!("d{i}"), "first", "q")).collect();
        assert!(control_pairs(&same.iter().collect::<Vec<_>>()).iter().all(Option::is_none));
    }

    /// Synthetic elections where the question frame of attribute a (Q_a) and the statement frame
    /// of attribute a (K_a) are unrelated random vectors: only a fitted map can pair them. `fit`
    /// then `score` must pick every held-out gold; the label-shuffled fit must not.
    #[test]
    fn synthetic_fit_then_score_separates_and_shuffled_labels_do_not() {
        let mut st = 77u64;
        let qa: Vec<Vec<i32>> = (0..4).map(|a| vecs(100 + a, DIM).iter().map(|x| x / 2).collect()).collect();
        let ka: Vec<Vec<i32>> = (0..4).map(|a| vecs(200 + a, DIM).iter().map(|x| x / 2).collect()).collect();
        let noisy = |v: &[i32], st: &mut u64| -> Vec<i32> { v.iter().map(|&x| x + (splitmix(st) % 1001) as i32 - 500).collect() };
        let mut recs = Vec::new();
        for i in 0..60 {
            let a = (splitmix(&mut st) % 4) as usize;
            let mut cand: Vec<usize> = vec![a, (a + 1 + (splitmix(&mut st) % 3) as usize) % 4];
            if i % 2 == 0 {
                let third = (0..4).find(|b| !cand.contains(b)).unwrap();
                cand.push(third);
            }
            let rot = (splitmix(&mut st) % cand.len() as u64) as usize;
            cand.rotate_left(rot);
            let gold = cand.iter().position(|&b| b == a).unwrap();
            let mut r = rec(&format!("syn-{i}"), "first", &format!("question about attribute {a}"));
            r.n_cand = cand.len();
            r.gold = Some(gold);
            r.gold_class = gold_class(Some(gold), cand.len()).into();
            r.q = noisy(&qa[a], &mut st);
            r.keys = cand.iter().map(|&b| noisy(&ka[b], &mut st)).collect();
            r.native = vec![None; cand.len()];
            r.cand_ranges = vec![(0, 1); cand.len()];
            recs.push(r);
        }
        let held = recs.iter().filter(|r| held_out("new-dialogs", r)).count();
        assert!(held >= 8 && held <= 20, "held-out {held}");
        let mut p0 = lin_params(&ButterflyLinear::new_seeded(DIM, 11, 9000).unwrap());
        p0.extend(lin_params(&ButterflyLinear::new_seeded(DIM, 12, 9000).unwrap()));
        let (maps, _) = fit_recs(&recs, "new-dialogs", &p0, false);
        let s = score_recs(&recs, "new-dialogs", &maps);
        let rate = |s: &Value, m: &str| s["rates"][m]["all"]["rate"].as_f64().unwrap();
        assert_eq!(s["scored_elections"].as_u64().unwrap() as usize, held);
        assert_eq!(rate(&s, "butterfly"), 1.0, "{s}");
        assert_eq!(rate(&s, "bilinear"), 1.0, "{s}");
        assert!(rate(&s, "raw_dot") < 1.0, "the raw dot must not already separate: {s}");
        // Control (i) on separable data: another attribute's question rarely picks the original gold.
        assert!(s["control_i_swapped_query"]["butterfly_original_gold"]["rate"].as_f64().unwrap() < 0.5, "{s}");
        let (smaps, _) = fit_recs(&recs, "new-dialogs", &p0, true);
        let ss = score_recs(&recs, "new-dialogs", &smaps);
        assert!(rate(&ss, "butterfly") < 1.0, "shuffled labels must not reach 100%: {ss}");
    }

    /// The float butterfly uses the integer ButterflyLinear's pair order and shear convention.
    #[test]
    fn float_matches_integer_linear() {
        let mut l = ButterflyLinear::new_seeded(DIM, 7, 9000).unwrap();
        for (i, g) in l.diag_q12.iter_mut().enumerate() {
            *g = 2000 + (i as i16 * 13) % 4000;
        }
        let x = vecs(3, DIM);
        let (yi, _) = l.forward(&x).unwrap();
        let (yf, _) = lin_fwd(&lin_params(&l), &fl(&x), false);
        let err = yi.iter().zip(&yf).map(|(a, b)| (f64::from(*a) / 32768.0 - b).abs()).fold(0.0, f64::max);
        let scale = yf.iter().map(|v| v.abs()).fold(0.0, f64::max);
        assert!(err < 1e-3 * scale, "err {err} scale {scale}");
    }
    /// Hand-written gradient equals central finite differences.
    #[test]
    fn grad_matches_finite_difference() {
        let lq = ButterflyLinear::new_seeded(DIM, 11, 9000).unwrap();
        let lk = ButterflyLinear::new_seeded(DIM, 12, 9000).unwrap();
        let mut p = lin_params(&lq);
        p.extend(lin_params(&lk));
        let (q, kg, ko) = (fl(&vecs(1, DIM)), fl(&vecs(2, DIM)), fl(&vecs(5, DIM)));
        let mut g = vec![0.0; p.len()];
        bfly_grad(&p, &q, &kg, &ko, &mut g);
        let loss = |p: &[f64]| (bfly_margin(p, &q, &kg, &ko) - 1.0).powi(2);
        for &i in &[0, 5, 1000, NSH - 1, NSH + 3, NSH + 400, NSH + DIM + 7, NLIN + 2, NLIN + NSH + 9, 2 * NLIN - 1] {
            let h = 1e-6;
            let (mut a, mut c) = (p.clone(), p.clone());
            a[i] += h;
            c[i] -= h;
            let fd = (loss(&a) - loss(&c)) / (2.0 * h);
            assert!((fd - g[i]).abs() <= 1e-4 * (1.0 + fd.abs()), "param {i}: fd {fd} grad {}", g[i]);
        }
    }
}
