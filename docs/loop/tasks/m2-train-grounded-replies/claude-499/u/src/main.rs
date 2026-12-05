//! claude-499: U0 instrument gate and U1 ceiling probe (see ../PROTOCOL.md).
//! Subcommands: `gen` (TRAIN generator), `u0` (instrument gate), `u1fit` (fit both maps on TRAIN,
//! score TRAIN and TRAIN-val, write the frozen maps), `u1score` (score the sealed panels with the
//! frozen maps). The model path is integer; the U1 maps are offline float diagnostics (D37).
//! Nothing here prints prompt text, names or values: every output is a count, a margin or a hash.
mod c491;
use c491::{build, load_jsonl, roster, score, sha};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const D: usize = KV_KEY_DIM;
const DIM: usize = 512;
const STAGES: usize = 9;
const NSH: usize = STAGES * DIM / 2; // shears per lifting butterfly
const NLIN: usize = 2 * NSH + DIM; // parameters per ButterflyLinear
const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const STAGE3_SHA: &str = "c35f974e302c6fdd48e6b50aa72bb23814a589ae32fb1d11df55b835a18dba1a";
const STAGE5_SHA: &str = "3b69df8221950168ad1823219f19d15d6d6cb0388a3044c47d593627534e397b";
const SEED: u64 = 498;
const PAIRS: usize = 320;
const CAND: usize = 400;

/// TRAIN templates (fact; question). T0 is the S25 form.
const TPL: [(&str, &str); 4] = [
    ("{A} carried the {V}.", "What did {A} carry?"),
    ("{A}, after a long quiet morning, stowed the {V}.", "Which item did {A} stow?"),
    ("{A} later that same week hauled the {V}.", "What object was hauled by {A}?"),
    ("{A}, without telling anyone at all, fetched the {V}.", "So what was it that {A} fetched?"),
];
const GATED_VERBS: [&str; 4] = ["stowed", "stow", "hauled", "fetched"];

// ---------------------------------------------------------------- small helpers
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
fn shuffle<T>(v: &mut [T], st: &mut u64) {
    for i in (1..v.len()).rev() {
        let j = (splitmix(st) % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
}
fn tokenize(tok: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    tok.encode(s).iter().map(|&x| u16::try_from(x).unwrap()).collect()
}
/// Lower-cased alphabetic words of a byte string.
fn words(b: &[u8]) -> HashSet<String> {
    String::from_utf8_lossy(b)
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_ascii_lowercase())
        .collect()
}
fn walk(dir: &std::path::Path, out: &mut HashSet<String>, files: &mut usize) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if name == ".git" || name == "target" {
            continue;
        }
        if p.is_dir() {
            walk(&p, out, files);
        } else {
            out.extend(words(&fs::read(&p).unwrap()));
            *files += 1;
        }
    }
}
fn render(t: usize, actors: [&str; 2], vals: [&str; 2], side: usize, rev: bool, swap: bool) -> String {
    let fact = |s: usize| {
        TPL[t].0
            .replace("{A}", actors[s])
            .replace("{V}", vals[s ^ usize::from(swap)])
    };
    let passage = if rev {
        format!("{} {}", fact(1), fact(0))
    } else {
        format!("{} {}", fact(0), fact(1))
    };
    format!("{} {}", passage, TPL[t].1.replace("{A}", actors[side]))
}
fn template_words() -> HashSet<String> {
    let mut s = HashSet::new();
    for (f, q) in &TPL[1..] {
        s.extend(words(f.replace("{A}", "").replace("{V}", "").as_bytes()));
        s.extend(words(q.replace("{A}", "").as_bytes()));
    }
    s
}
fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_else(|| panic!("field {k} missing")).to_string()
}
fn u(v: &Value, k: &str) -> usize {
    v[k].as_u64().unwrap_or_else(|| panic!("field {k} missing")) as usize
}
fn b(v: &Value, k: &str) -> bool {
    v[k].as_bool().unwrap_or_else(|| panic!("field {k} missing"))
}
fn load_model(path: &str, want: &str) -> (ButterflyV4Model, ButterflyV4Prepared) {
    let mb = fs::read(path).unwrap();
    assert_eq!(sha(&mb), want, "snapshot sha");
    let m = ButterflyV4Model::from_bytes(&mb).unwrap();
    let p = ButterflyV4Prepared::from_model(&m).unwrap();
    (m, p)
}
fn load_tok(path: &str) -> ByteBpeTokenizer {
    let tb = fs::read(path).unwrap();
    assert_eq!(sha(&tb), T_SHA, "tokenizer sha");
    ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap()
}

// ---------------------------------------------------------------- prompts and the native read
fn encode_prompt(tok: &ByteBpeTokenizer, text: &str) -> Vec<u16> {
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let enc = proto.bind(tok).unwrap();
    let e = enc.encode_assistant_prefix(&[Message { role: "user", content: text }]);
    assert_eq!(e.special_token_occurrences, 0, "special token in a prompt");
    let ids: Vec<u16> = e.tokens.iter().map(|&x| u16::try_from(x).unwrap()).collect();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28], "user prefix");
    ids
}
/// The unique position of the single token of `" " + v`, or None.
fn value_step(tok: &ByteBpeTokenizer, ids: &[u16], v: &str) -> Option<usize> {
    let w = tokenize(tok, &format!(" {v}"));
    if w.len() != 1 {
        return None;
    }
    let pos: Vec<usize> = (0..ids.len()).filter(|&i| ids[i] == w[0]).collect();
    (pos.len() == 1).then(|| pos[0])
}
/// One election as the model sees it (gold first, exchanged second).
#[derive(Clone)]
struct Run {
    q: Vec<i32>,      // n at the assistant end (512)
    k: [Vec<i32>; 2], // n at value_step - 1 (512)
    native: [i32; 2],
    gold_first: bool,
    key_ok: bool, // gate (d): stored key == c_out[..64] at value_step - 1
}
fn run(p: &ButterflyV4Prepared, tok: &ByteBpeTokenizer, text: &str, vals: [&str; 2]) -> Run {
    let ids = encode_prompt(tok, text);
    let vs = vals.map(|v| value_step(tok, &ids, v).expect("value not a unique single token"));
    let last = ids.len() - 1;
    assert!(vs[0] >= 5 && vs[1] >= 5 && vs[0] < last && vs[1] < last, "value position");
    let mut sess = p.new_session();
    let mut k: [Vec<i32>; 2] = [Vec::new(), Vec::new()];
    let mut c: [Vec<i32>; 2] = [Vec::new(), Vec::new()];
    let mut q = Vec::new();
    let mut q_last = [0i32; D];
    for (pos, &id) in ids.iter().enumerate() {
        p.step_greedy(id, &mut sess).unwrap();
        let kc = sess.kv_last.as_ref().expect("model must carry a KV read");
        assert_eq!(kc.step, pos);
        assert_eq!(kc.n.len(), DIM);
        for s in 0..2 {
            if pos + 1 == vs[s] {
                k[s] = kc.n.to_vec();
                c[s] = kc.c_out[..D].to_vec();
            }
        }
        if pos == last {
            q = kc.n.to_vec();
            q_last = kc.q_out[..D].try_into().unwrap();
        }
    }
    let mem = &sess.kv_mem;
    let e = vs.map(|v| {
        (mem.start..mem.keys.len())
            .find(|&j| mem.entry_step[j] == v && mem.tokens[j] == ids[v])
            .expect("value entry visible")
    });
    let native = e.map(|j| kv_score(&q_last, &mem.keys[j]));
    let gold_first = (mem.start..mem.keys.len())
        .filter(|&j| j != e[0])
        .all(|j| kv_score(&q_last, &mem.keys[j]) < native[0]);
    let key_ok = (0..2).all(|s| mem.keys[e[s]].as_slice() == c[s].as_slice());
    Run { q, k, native, gold_first, key_ok }
}

// ---------------------------------------------------------------- gen
fn gen(a: &[String]) {
    assert!(a.len() >= 8, "gen TOK DICT REPO STRICT REPH OUT_TRAIN OUT_JSON DIALOG...");
    let tok = load_tok(&a[0]);
    let dict = fs::read(&a[1]).unwrap();
    let repo = std::path::Path::new(&a[2]);
    let (strict_sha, strict) = load_jsonl(&a[3]);
    let (reph_sha, reph) = load_jsonl(&a[4]);
    let dialogs = &a[7..];
    assert_eq!(dialogs.len(), 6, "six training dialog files");
    // Exclusion sources.
    let mut src: BTreeMap<String, HashSet<String>> = BTreeMap::new();
    let mut nfiles = 0;
    for rel in ["docs/loop/tasks/m2-train-grounded-replies", "docs/labs/m2-fresh-heldout-panel"] {
        let mut w = HashSet::new();
        walk(&repo.join(rel), &mut w, &mut nfiles);
        src.insert(format!("repo:{rel}"), w);
    }
    let mut dsha = Vec::new();
    for d in dialogs {
        let bts = fs::read(d).unwrap();
        dsha.push(json!({"file": d.rsplit('/').next().unwrap(), "sha256": sha(&bts)}));
        src.insert(format!("dialog:{}", d.rsplit('/').next().unwrap()), words(&bts));
    }
    let panel_rows: Vec<&Value> = strict.iter().chain(reph.iter()).collect();
    let mut pw = HashSet::new();
    for r in &panel_rows {
        for f in ["prompt", "gold", "exchanged"] {
            pw.extend(words(s(r, f).as_bytes()));
        }
    }
    src.insert("panels".into(), pw.clone());
    let excl: HashSet<String> = src.values().flatten().cloned().collect();
    let tw = template_words();
    // Candidate names and values.
    let text = String::from_utf8_lossy(&dict).to_string();
    let lines: Vec<&str> = text.lines().collect();
    let is_name = |w: &str| {
        let c: Vec<char> = w.chars().collect();
        (4..=10).contains(&c.len())
            && c[0].is_ascii_uppercase()
            && c[1..].iter().all(|x| x.is_ascii_lowercase())
    };
    let is_val = |w: &str| (2..=12).contains(&w.len()) && w.chars().all(|x| x.is_ascii_lowercase());
    let mut name_pool: Vec<String> = lines.iter().filter(|w| is_name(w)).map(|w| w.to_string()).collect();
    name_pool.sort();
    name_pool.dedup();
    let names: Vec<String> = name_pool
        .into_iter()
        .filter(|w| {
            let l = w.to_ascii_lowercase();
            !excl.contains(&l) && !tw.contains(&l) && tokenize(&tok, &format!(" {w}")).len() >= 2
        })
        .collect();
    let mut st = SEED;
    // Pair names that share their final token.
    let mut groups: BTreeMap<u16, Vec<String>> = BTreeMap::new();
    for n in names {
        let t = *tokenize(&tok, &format!(" {n}")).last().unwrap();
        groups.entry(t).or_default().push(n);
    }
    let mut pairs: Vec<[String; 2]> = Vec::new();
    for g in groups.values_mut() {
        g.sort();
        shuffle(g, &mut st);
        for c in g.chunks_exact(2) {
            pairs.push([c[0].clone(), c[1].clone()]);
        }
    }
    shuffle(&mut pairs, &mut st);
    // The candidate pairs are the first CAND in seeded order; values may equal none of their names.
    pairs.truncate(CAND);
    let name_lc: HashSet<String> = pairs.iter().flatten().map(|w| w.to_ascii_lowercase()).collect();
    let mut vals: Vec<String> = lines
        .iter()
        .filter(|w| is_val(w))
        .map(|w| w.to_string())
        .filter(|w| !excl.contains(w) && !tw.contains(w) && !name_lc.contains(w))
        .filter(|w| tokenize(&tok, &format!(" {w}")).len() == 1)
        .collect();
    vals.sort();
    vals.dedup();
    shuffle(&mut vals, &mut st);
    // Keep the first PAIRS pairs whose 32 prompts pass every span check.
    let mut kept: Vec<([String; 2], [String; 2])> = Vec::new();
    let mut vi = 0usize;
    let mut rejected = 0usize;
    for pr in &pairs {
        if kept.len() == PAIRS {
            break;
        }
        if vi + 2 > vals.len() {
            break;
        }
        let v = [vals[vi].clone(), vals[vi + 1].clone()];
        let ok = (0..4).all(|t| {
            conds().all(|(side, rev, swap)| {
                let p = render(t, [&pr[0], &pr[1]], [&v[0], &v[1]], side, rev, swap);
                let ids = encode_prompt(&tok, &p);
                let gold = &v[side ^ usize::from(swap)];
                let exch = &v[(1 - side) ^ usize::from(swap)];
                let spans = (0..2).all(|s| {
                    let nm = tokenize(&tok, &format!(" {}", pr[s]));
                    let occ = ids.windows(nm.len()).filter(|w| *w == nm.as_slice()).count();
                    occ == 1 + usize::from(s == side)
                });
                spans && value_step(&tok, &ids, gold).is_some() && value_step(&tok, &ids, exch).is_some()
            })
        });
        if ok {
            kept.push((pr.clone(), v));
            vi += 2;
        } else {
            rejected += 1;
        }
    }
    assert_eq!(
        kept.len(),
        PAIRS,
        "not enough pairs pass the span checks: pairs {} rejected {} values {} used {}",
        pairs.len(),
        rejected,
        vals.len(),
        vi
    );
    // Write TRAIN prompts (outside git).
    let mut out = String::new();
    let (mut ntr, mut nva) = (0, 0);
    let (mut tr_words, mut va_words) = (HashSet::new(), HashSet::new());
    for (k, (pr, v)) in kept.iter().enumerate() {
        let set = if k % 5 == 4 { "val" } else { "train" };
        let ws = if set == "val" { &mut va_words } else { &mut tr_words };
        for w in pr.iter().chain(v.iter()) {
            ws.insert(w.to_ascii_lowercase());
        }
        for t in 0..4 {
            for (side, rev, swap) in conds() {
                let p = render(t, [&pr[0], &pr[1]], [&v[0], &v[1]], side, rev, swap);
                let row = json!({"set":set,"pair":k,"template":t,"side":side,"reverse":rev,"swap":swap,
                    "prompt":p,"gold":v[side ^ usize::from(swap)],"exchanged":v[(1 - side) ^ usize::from(swap)]});
                out.push_str(&row.to_string());
                out.push('\n');
                if set == "val" { nva += 1 } else { ntr += 1 }
            }
        }
    }
    fs::write(&a[5], &out).unwrap();
    // Checks (counts only).
    let used: HashSet<String> = tr_words.union(&va_words).cloned().collect();
    let overlap: BTreeMap<String, usize> =
        src.iter().map(|(k, w)| (k.clone(), used.intersection(w).count())).collect();
    let verbs_in_panels = GATED_VERBS.iter().filter(|v| pw.contains(**v)).count();
    let clause_in_panels: BTreeMap<String, bool> =
        tw.iter().filter(|w| !GATED_VERBS.contains(&w.as_str())).map(|w| (w.clone(), pw.contains(w))).collect();
    let caps = |p: &str| -> Vec<String> {
        p.split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| w.chars().next().map_or(false, |c| c.is_ascii_uppercase()))
            .map(|w| w.to_string())
            .collect()
    };
    let func = ["What", "Which", "So", "Who", "Where", "How"];
    let mut panel_pieces = HashSet::new();
    for r in &panel_rows {
        for w in caps(&s(r, "prompt")) {
            if !func.contains(&w.as_str()) {
                panel_pieces.extend(tokenize(&tok, &format!(" {w}")));
            }
        }
    }
    let mut train_pieces = HashSet::new();
    for (pr, _) in &kept {
        for n in pr {
            train_pieces.extend(tokenize(&tok, &format!(" {n}")));
        }
    }
    // Template identity yes/no.
    let ident = |rows: &[Value]| -> Vec<usize> {
        (0..4)
            .map(|t| {
                rows.iter()
                    .filter(|r| {
                        let p = s(r, "prompt");
                        let (g, x) = (s(r, "gold"), s(r, "exchanged"));
                        let cs = caps(&p);
                        cs.iter().any(|a0| {
                            cs.iter().any(|a1| {
                                a0 != a1
                                    && conds().any(|(side, rev, swap)| {
                                        let v = if side ^ usize::from(swap) == 0 { [&g, &x] } else { [&x, &g] };
                                        render(t, [a0, a1], [v[0], v[1]], side, rev, swap) == p
                                    })
                            })
                        })
                    })
                    .count()
            })
            .collect()
    };
    let strict_id = ident(&strict);
    let reph_id = ident(&reph);
    let j = json!({
        "train_sha256": sha(out.as_bytes()), "train_prompts": ntr, "val_prompts": nva,
        "pairs": PAIRS, "pairs_rejected_by_span_checks": rejected,
        "candidate_pairs": pairs.len(), "value_candidates_after_exclusion": vals.len(),
        "exclusion_repo_files": nfiles, "exclusion_dialogs": dsha,
        "panel_sha256": {"strict": strict_sha, "rephrased": reph_sha},
        "overlap_names_values_with_source": overlap,
        "overlap_train_val_words": tr_words.intersection(&va_words).count(),
        "gated_template_verbs_in_panels": verbs_in_panels,
        "clause_words_in_panels_reported": clause_in_panels,
        "bpe_piece_overlap_train_names_panel_capitalised": train_pieces.intersection(&panel_pieces).count(),
        "template_identity": {"strict_rows_equal_Tt": strict_id, "rephrased_rows_equal_Tt": reph_id,
            "strict_rows": strict.len(), "rephrased_rows": reph.len()},
        "template_identity_rephrased_any": reph_id.iter().sum::<usize>() > 0,
        "gates_pass": overlap.values().all(|&c| c == 0) && verbs_in_panels == 0
            && tr_words.intersection(&va_words).count() == 0 && reph_id.iter().sum::<usize>() == 0,
    });
    fs::write(&a[6], serde_json::to_string_pretty(&j).unwrap()).unwrap();
    println!("{j}");
}
fn conds() -> impl Iterator<Item = (usize, bool, bool)> {
    (0..8).map(|i| (i & 1, i & 2 != 0, i & 4 != 0))
}

// ---------------------------------------------------------------- u0
fn u0(a: &[String]) {
    assert_eq!(a.len(), 6, "u0 TOK STAGE3 STAGE5 C491_JSONL TRAIN_JSONL OUT");
    let tok = load_tok(&a[0]);
    // (a), (b): claude-491's 48 S25 cases on stage3.
    let (_, p3) = load_model(&a[1], STAGE3_SHA);
    let cases = build(&p3, &tok);
    let (summary, rows) = score(&cases, D);
    let (c491_sha, c491) = load_jsonl(&a[3]);
    let key = |r: &Value| (u(r, "article"), u(r, "side"), b(r, "reverse"), b(r, "swap"));
    let theirs: HashMap<_, i64> = c491
        .iter()
        .filter(|r| r["model"] == "stage3_s150" && r.get("d3_native_margin").is_some())
        .map(|r| (key(r), r["d3_native_margin"].as_i64().unwrap()))
        .collect();
    let mine: HashMap<_, i64> = rows
        .iter()
        .filter(|r| r.get("d3_native_margin").is_some())
        .map(|r| (key(r), r["d3_native_margin"].as_i64().unwrap()))
        .collect();
    let equal = mine.iter().filter(|(k, v)| theirs.get(*k) == Some(*v)).count();
    let d3_gold = summary["d3_native_kv_score"]["gold"].as_u64().unwrap();
    let pass_a = theirs.len() == 24 && mine.len() == 24 && equal == 24 && d3_gold == 11;
    let r3 = &summary["r3_averaged"];
    let r3_gold = r3["gate_strict_heldout"]["gold"].as_u64().unwrap();
    let r3_pairs = r3["order_pairs_gold_both"].as_u64().unwrap();
    let pass_b = r3_gold == 24 && r3_pairs == 12;
    drop(p3);
    // (c): head parity on stage5, first 20 cases in claude-491's build order.
    let (m5, p5) = load_model(&a[2], STAGE5_SHA);
    let mut order = Vec::new();
    for &art in &[0usize, 2, 3] {
        for rev in [false, true] {
            for swap in [false, true] {
                for side in [0, 1] {
                    order.push(roster::text(art, side, rev, swap));
                }
            }
        }
    }
    let (mut positions, mut mismatches) = (0usize, 0usize);
    for t in order.iter().take(20) {
        let ids = encode_prompt(&tok, t);
        let mut sf = p5.new_session();
        let mut sm = m5.new_session();
        for &id in &ids {
            let g = p5.step_greedy(id, &mut sf).unwrap();
            let o = m5.step(id, &mut sm).unwrap().greedy_token;
            positions += 1;
            mismatches += usize::from(g != o);
        }
    }
    let pass_c = positions > 0 && mismatches == 0;
    // (d): key identity on stage5, every TRAIN-val prompt.
    let (train_sha, train) = load_jsonl(&a[4]);
    let val: Vec<&Value> = train.iter().filter(|r| r["set"] == "val").collect();
    let runs = par(val.len(), |i| {
        let r = val[i];
        run(&p5, &tok, &s(r, "prompt"), [&s(r, "gold"), &s(r, "exchanged")])
    });
    let key_ok = runs.iter().filter(|r| r.key_ok).count();
    let pass_d = runs.len() == 2048 && key_ok == runs.len();
    let j = json!({
        "a_native_margins_equal_c491_stage3": {"equal": equal, "of": theirs.len(), "mine": mine.len(),
            "d3_gold": d3_gold, "want_d3_gold": 11, "pass": pass_a},
        "b_r3_averaged_stage3": {"gold": r3_gold, "order_pairs_both": r3_pairs, "pass": pass_b},
        "c_head_parity_stage5": {"prompts": 20, "positions": positions, "mismatches": mismatches, "pass": pass_c},
        "d_key_identity_stage5_train_val": {"prompts": runs.len(), "key_equal": key_ok, "pass": pass_d},
        "all_pass": pass_a && pass_b && pass_c && pass_d,
        "inputs": {"tokenizer": T_SHA, "stage3": STAGE3_SHA, "stage5": STAGE5_SHA,
            "c491_jsonl": c491_sha, "train_jsonl": train_sha},
    });
    fs::write(&a[5], serde_json::to_string_pretty(&j).unwrap()).unwrap();
    println!("{j}");
    assert!(j["all_pass"].as_bool().unwrap(), "U0 instrument gate failed");
}

// ---------------------------------------------------------------- float butterfly (U1)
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

// ---------------------------------------------------------------- u1
struct El {
    set: String,
    group: usize, // template for TRAIN/TRAIN-val, article for panels
    side: usize,
    reverse: bool,
    swap: bool,
    q: Vec<f64>,
    kg: Vec<f64>,
    ko: Vec<f64>,
    native: i64,
    gold_first: bool,
}
fn elections(p: &ButterflyV4Prepared, tok: &ByteBpeTokenizer, rows: &[Value], set: &str, gk: &str) -> Vec<El> {
    let runs = par(rows.len(), |i| {
        let r = &rows[i];
        run(p, tok, &s(r, "prompt"), [&s(r, "gold"), &s(r, "exchanged")])
    });
    rows.iter()
        .zip(runs)
        .map(|(r, x)| El {
            set: set.into(),
            group: u(r, gk),
            side: u(r, "side"),
            reverse: b(r, "reverse"),
            swap: b(r, "swap"),
            q: fl(&x.q),
            kg: fl(&x.k[0]),
            ko: fl(&x.k[1]),
            native: i64::from(x.native[0]) - i64::from(x.native[1]),
            gold_first: x.gold_first,
        })
        .collect()
}
/// Bilinear margin qᵀ M d with M row-major 512×512.
fn bil_margin(mm: &[f64], q: &[f64], d: &[f64]) -> f64 {
    (0..DIM).map(|i| q[i] * dotf(&mm[i * DIM..(i + 1) * DIM], d)).sum()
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
            eprintln!("[c498] adam step {step} loss {}", l / n as f64);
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
#[derive(Default)]
struct Cnt {
    gold: usize,
    n: usize,
}
fn tally(els: &[El], m: &[f64]) -> Value {
    let mut by: BTreeMap<usize, Cnt> = BTreeMap::new();
    let mut pairs: HashMap<(usize, usize, bool), Vec<bool>> = HashMap::new();
    let mut tot = Cnt::default();
    for (e, &mg) in els.iter().zip(m) {
        let ok = mg > 0.0;
        tot.gold += usize::from(ok);
        tot.n += 1;
        let c = by.entry(e.group).or_default();
        c.gold += usize::from(ok);
        c.n += 1;
        pairs.entry((e.group, e.side, e.swap)).or_default().push(ok);
    }
    let both = pairs.values().filter(|v| v.len() == 2 && v[0] && v[1]).count();
    json!({"gold": tot.gold, "of": tot.n,
        "by_group": by.iter().map(|(k, c)| (k.to_string(), json!([c.gold, c.n]))).collect::<BTreeMap<_, _>>(),
        "order_pairs_gold_both": both, "order_pairs": pairs.len()})
}
fn margins(els: &[El], mm: &[f64], pb: &[f64]) -> [Vec<f64>; 3] {
    let nat = els.iter().map(|e| e.native as f64).collect();
    let bil = par(els.len(), |i| bil_margin(mm, &els[i].q, &diff(&els[i].kg, &els[i].ko)));
    let bf = par(els.len(), |i| bfly_margin(pb, &els[i].q, &els[i].kg, &els[i].ko));
    [nat, bil, bf]
}
fn report(els: &[El], m: &[Vec<f64>; 3]) -> Value {
    let gf = els.iter().filter(|e| e.gold_first).count();
    json!({"native": tally(els, &m[0]), "bilinear": tally(els, &m[1]), "butterfly": tally(els, &m[2]),
        "native_gold_first_among_all_entries": gf})
}
fn write_els(path: &str, els: &[El], m: &[Vec<f64>; 3]) {
    let mut out = String::new();
    for (i, e) in els.iter().enumerate() {
        out.push_str(&json!({"set": e.set, "group": e.group, "side": e.side, "reverse": e.reverse,
            "swap": e.swap, "native": m[0][i], "bilinear": m[1][i], "butterfly": m[2][i]}).to_string());
        out.push('\n');
    }
    fs::write(path, out).unwrap();
}
fn f64_bytes(v: &[f64]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn u1fit(a: &[String]) {
    assert_eq!(a.len(), 4, "u1fit TOK STAGE5 TRAIN_JSONL OUTDIR");
    let tok = load_tok(&a[0]);
    let (m5, p5) = load_model(&a[1], STAGE5_SHA);
    let (train_sha, rows) = load_jsonl(&a[2]);
    let tr_rows: Vec<Value> = rows.iter().filter(|r| r["set"] == "train").cloned().collect();
    let va_rows: Vec<Value> = rows.iter().filter(|r| r["set"] == "val").cloned().collect();
    let tr = elections(&p5, &tok, &tr_rows, "train", "template");
    let va = elections(&p5, &tok, &va_rows, "val", "template");
    eprintln!("[c498] frames: train {} val {}", tr.len(), va.len());
    let p0 = init_params(&m5);
    let init_bf: Vec<f64> = par(va.len(), |i| bfly_margin(&p0, &va[i].q, &va[i].kg, &va[i].ko));
    let agree = va
        .iter()
        .zip(&init_bf)
        .filter(|(e, &m)| (e.native > 0) == (m > 0.0) && (e.native < 0) == (m < 0.0))
        .count();
    let (mm, bil_info) = fit_bilinear(&tr);
    eprintln!("[c498] bilinear {bil_info}");
    let (pb, bf_info) = fit_butterfly(&p0, &tr);
    let mut maps = f64_bytes(&mm);
    maps.extend(f64_bytes(&pb));
    let out = &a[3];
    fs::write(format!("{out}/maps.bin"), &maps).unwrap();
    let mtr = margins(&tr, &mm, &pb);
    let mva = margins(&va, &mm, &pb);
    write_els(&format!("{out}/u1-fit-elections.jsonl"), &va, &mva);
    let j = json!({
        "maps_bin_sha256": sha(&maps), "maps_layout": "f64 LE: M[512*512] row-major, then Bq[a_in 2304|g 512|a_out 2304], Bk[same]",
        "train_fit": report(&tr, &mtr), "train_val": report(&va, &mva),
        "bilinear": bil_info, "butterfly": bf_info,
        "butterfly_init_sign_agreement_train_val": {"agree": agree, "of": va.len()},
        "inputs": {"tokenizer": T_SHA, "stage5": STAGE5_SHA, "train_jsonl": train_sha},
    });
    fs::write(format!("{out}/u1-fit.json"), serde_json::to_string_pretty(&j).unwrap()).unwrap();
    println!("{j}");
}
fn u1score(a: &[String]) {
    assert_eq!(a.len(), 7, "u1score TOK STAGE5 MAPS_BIN MAPS_SHA STRICT REPH OUTDIR");
    let tok = load_tok(&a[0]);
    let (_, p5) = load_model(&a[1], STAGE5_SHA);
    let mb = fs::read(&a[2]).unwrap();
    assert_eq!(sha(&mb), a[3], "maps sha (frozen and committed before panels open)");
    let v: Vec<f64> = mb.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
    assert_eq!(v.len(), DIM * DIM + 2 * NLIN);
    let (mm, pb) = v.split_at(DIM * DIM);
    let (ssha, strict) = load_jsonl(&a[4]);
    let (rsha, reph) = load_jsonl(&a[5]);
    assert_eq!((strict.len(), reph.len()), (24, 32), "panel shapes");
    let se = elections(&p5, &tok, &strict, "strict", "article");
    let re = elections(&p5, &tok, &reph, "rephrased", "article");
    let ms = margins(&se, mm, pb);
    let mr = margins(&re, mm, pb);
    let out = &a[6];
    let mut els = String::new();
    write_els(&format!("{out}/u1-panel-strict.jsonl"), &se, &ms);
    write_els(&format!("{out}/u1-panel-rephrased.jsonl"), &re, &mr);
    els.push_str(&fs::read_to_string(format!("{out}/u1-fit-elections.jsonl")).unwrap());
    els.push_str(&fs::read_to_string(format!("{out}/u1-panel-strict.jsonl")).unwrap());
    els.push_str(&fs::read_to_string(format!("{out}/u1-panel-rephrased.jsonl")).unwrap());
    fs::write(format!("{out}/u1-elections.jsonl"), els).unwrap();
    let floors = |r: &Value, fl: u64| -> usize {
        r["by_group"].as_object().unwrap().values().filter(|x| x[0].as_u64().unwrap() >= fl).count()
    };
    let sr = report(&se, &ms);
    let rr = report(&re, &mr);
    let mut fit: Value = serde_json::from_str(&fs::read_to_string(format!("{out}/u1-fit.json")).unwrap()).unwrap();
    let bf_strict = sr["butterfly"]["gold"].as_u64().unwrap();
    fit["strict_fresh_24"] = sr.clone();
    fit["rephrased_fresh_32"] = rr.clone();
    fit["strict_articles_at_floor_6"] = json!({"native": floors(&sr["native"], 6),
        "bilinear": floors(&sr["bilinear"], 6), "butterfly": floors(&sr["butterfly"], 6)});
    fit["rephrased_articles_at_floor_5"] = json!({"native": floors(&rr["native"], 5),
        "bilinear": floors(&rr["bilinear"], 5), "butterfly": floors(&rr["butterfly"], 5)});
    fit["gate_butterfly_strict_ge_17"] = json!(bf_strict >= 17);
    fit["inputs"]["strict_sha256"] = json!(ssha);
    fit["inputs"]["rephrased_sha256"] = json!(rsha);
    fit["inputs"]["maps_bin_sha256"] = json!(a[3]);
    fs::write(format!("{out}/u1.json"), serde_json::to_string_pretty(&fit).unwrap()).unwrap();
    println!("{fit}");
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("gen") => gen(&a[2..]),
        Some("u0") => u0(&a[2..]),
        Some("u1fit") => u1fit(&a[2..]),
        Some("u1score") => u1score(&a[2..]),
        _ => panic!("usage: claude498-u0-u1 gen|u0|u1fit|u1score ..."),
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
