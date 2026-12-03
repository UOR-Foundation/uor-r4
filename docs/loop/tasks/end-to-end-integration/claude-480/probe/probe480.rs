//! [claude] claude-480: the key-norm counterfactual the owner released on 2026-12-03T17:07:06Z.
//! Dropped into claude-469's kit tree (80864529) by `run.sh`; a module of that `butterfly-v4`.
//!
//! One `UORBFY04` file with a trained read, the four spent sealed panels (claude-469, 473, 476,
//! 478), three arms that differ only in the keys the read stores:
//! - `raw`: the file as trained (the identity arm: it must reproduce the scored replays);
//! - `rms`: every stored key is passed through `rmsnorm_forward_fast_q15` with unit gain
//!   (Q12 4096) before it enters the memory, so each key has RMS 2^15;
//! - `rms_scaled`: the same with gain `--scaled-gain` (Q12), which puts each key's RMS at the
//!   file's mean fact-key RMS from claude-479, so the read's score scale (and therefore the
//!   sparsemax's sharpness) stays near the trained one.
//!
//! The hook replaces `mem.prev_key` after every step; the next step stores it. The query, the
//! trunk, the values, the top-k, the sparsemax and the copy path are the file's own. Keys
//! enter nothing but the scores, so the prompt's trunk and queries are the same in every arm.
//!
//! Part 1 (raw arm, active prompt, the last prompt position): the job and home fact entries
//! (claude-479's `fact_entry`), compared under the raw score, the exact cosine (integer cross
//! multiplication with integer norms) and the score against the unit-RMS key; plus which slot's
//! fact holds the top-1 entry among all visible entries, raw and unit-RMS.
//!
//! Part 2 (every arm): replies on the active and role-swapped prompts (claude-461's
//! `fresh256-replay` rule: natural EOS and `FrozenAnswers::accepts`; pairs both complete with
//! distinct emitted tokens; `role_swapped` = complete replies to the pair mate's question).
//! Integer only. No softmax, no matrix product.

use crate::fresh256::{load_cases, Case};
use crate::gate0::{encode_prompt, fact_positions, load_tokenizer, BOS_ID};
use crate::gate0b::contains_words;
use crate::{flag_val, sha256_hex, Res, EOS_ID};
use serde_json::{json, Value};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};
use uor_r4_native_vector::butterfly_rotor_v3::rmsnorm_forward_fast_q15;
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4FastSession, ButterflyV4Model, ButterflyV4Prepared,
};
use uor_r4_tokenizer::ByteBpeTokenizer;

const UNIT_GAIN_Q12: i16 = 4096;
const ACKS: [&str; 7] = [
    "Noted.",
    "Got it.",
    "Okay, I will remember that.",
    "Okay.",
    "Understood.",
    "Sure.",
    "Thanks for telling me.",
];

type Key = [i32; KV_KEY_DIM];

fn strip(a: &str) -> String {
    a.trim_end_matches('\n').trim_end_matches('.').to_owned()
}

fn turns<'a>(context: &'a [String], query: &'a str) -> Vec<(&'static str, &'a str)> {
    context
        .iter()
        .map(|c| ("user", c.as_str()))
        .chain([("user", query)])
        .collect()
}

fn isqrt(n: u128) -> u128 {
    let (mut lo, mut hi) = (0u128, 1u128 << 64);
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        if mid * mid <= n {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

fn norm(v: &[i32]) -> i128 {
    isqrt(v.iter().map(|&x| (i128::from(x) * i128::from(x)) as u128).sum()) as i128
}

fn dot(q: &Key, c: &Key) -> i128 {
    q.iter().zip(c).map(|(&a, &b)| i128::from(a) * i128::from(b)).sum()
}

fn rms_key(c: &Key, gain: i16) -> Key {
    let (y, _) = rmsnorm_forward_fast_q15(c, &[gain; KV_KEY_DIM]);
    let mut k = [0i32; KV_KEY_DIM];
    k.copy_from_slice(&y);
    k
}

/// `cos(q, a)` against `cos(q, b)`, exact up to the integer norms: `dot_a * |b|` vs `dot_b * |a|`.
fn cos_cmp(q: &Key, a: &Key, b: &Key) -> Ordering {
    (dot(q, a) * norm(b)).cmp(&(dot(q, b) * norm(a)))
}

/// claude-479's `fact_entry`: the entries whose values are the tokens of `value` inside the one
/// context turn that holds it (the first is the fact's first token). `None` when no turn or
/// several hold it.
fn fact_entry(
    tok: &ByteBpeTokenizer,
    t: &[(&'static str, &str)],
    context: &[String],
    prompt: &[u16],
    entry_step: &[usize],
    value: &str,
) -> Res<Option<Vec<usize>>> {
    let hits: Vec<usize> = (0..context.len())
        .filter(|&i| contains_words(&context[i], value))
        .collect();
    if hits.len() != 1 {
        return Ok(None);
    }
    let i = hits[0];
    let (p, range) = encode_prompt(tok, &t[..=i])?;
    if !prompt.starts_with(&p[..range.end]) {
        return Err(format!("context turn {i} is not a prefix of the prompt"));
    }
    let pos = fact_positions(tok, prompt, &range, &context[i], value)?;
    let entries: Vec<usize> = pos
        .iter()
        .filter_map(|&p| entry_step.iter().position(|&s| s == p))
        .collect();
    if entries.len() != pos.len() || entries.is_empty() {
        return Err(format!("fact `{value}` positions have no read entries"));
    }
    Ok(Some(entries))
}

/// The best entry of `span` under `cmp` (a "greater" ordering), first wins a tie.
fn best<'a>(span: &[usize], keys: &'a [Key], better: &dyn Fn(&Key, &Key) -> Ordering) -> &'a Key {
    let mut b = &keys[span[0]];
    for &e in &span[1..] {
        if better(&keys[e], b) == Ordering::Greater {
            b = &keys[e];
        }
    }
    b
}

/// The visible entry with the highest score under `score`, the lower index winning a tie (as
/// `kv_top_k` orders it).
fn top1(keys: &[Key], start: usize, score: &dyn Fn(&Key) -> i32) -> usize {
    let mut b = start;
    for e in start + 1..keys.len() {
        if score(&keys[e]) > score(&keys[b]) {
            b = e;
        }
    }
    b
}

struct Out {
    text: String,
    stop: &'static str,
    emitted: Vec<u16>,
}

/// gate0's `reply` loop (greedy, cap, EOS ends, BOS invalid), with the key hook after every step.
/// `at_last_prompt` sees the session right after the last prompt token.
fn reply_hooked(
    p: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    prompt: &[u16],
    cap: usize,
    gain: Option<i16>,
    at_last_prompt: &mut dyn FnMut(&ButterflyV4FastSession) -> Res<()>,
) -> Res<Out> {
    let mut s = p.new_session();
    let step = |t: u16, s: &mut ButterflyV4FastSession| -> Res<u16> {
        let n = p.step_greedy(t, s).map_err(|e| e.to_string())?;
        if let (Some(g), Some(pk)) = (gain, s.kv_mem.prev_key) {
            s.kv_mem.prev_key = Some(rms_key(&pk, g));
        }
        Ok(n)
    };
    let mut next = 0u16;
    for &t in prompt {
        next = step(t, &mut s)?;
    }
    at_last_prompt(&s)?;
    let mut emitted = Vec::new();
    let mut stop = "cap";
    for _ in 0..cap {
        if next == EOS_ID {
            stop = "eos";
            break;
        }
        if next == BOS_ID {
            stop = "invalid_bos";
            break;
        }
        emitted.push(next);
        next = step(next, &mut s)?;
    }
    let ids: Vec<u32> = emitted.iter().map(|&t| u32::from(t)).collect();
    let raw = tok.decode(&ids);
    let text = raw.strip_prefix(' ').unwrap_or(&raw).to_owned();
    Ok(Out { text, stop, emitted })
}

/// One row's Part 1 record (the raw arm's active prompt, at the last prompt position).
fn part1_row(
    s: &ButterflyV4FastSession,
    tok: &ByteBpeTokenizer,
    c: &Case,
    t: &[(&'static str, &str)],
    prompt: &[u16],
    job_value: &str,
    home_value: &str,
) -> Res<Value> {
    let kl = s.kv_last.as_ref().ok_or("the read did not step")?;
    let mut q = [0i32; KV_KEY_DIM];
    q.copy_from_slice(&kl.q_out[..KV_KEY_DIM]);
    let mem = &s.kv_mem;
    let spans = [
        fact_entry(tok, t, &c.context, prompt, &mem.entry_step, job_value)?,
        fact_entry(tok, t, &c.context, prompt, &mem.entry_step, home_value)?,
    ];
    let (Some(sj), Some(sh)) = (&spans[0], &spans[1]) else {
        return Ok(Value::Null);
    };
    let keys = &mem.keys;
    let unit: Vec<Key> = keys.iter().map(|k| rms_key(k, UNIT_GAIN_Q12)).collect();
    let raw_s = |k: &Key| kv_score(&q, k);
    let sign = |o: Ordering| match o {
        Ordering::Greater => 1,
        Ordering::Less => -1,
        Ordering::Equal => 0,
    };
    // Job against home: +1 job higher, -1 home higher, 0 tie.
    let (kj, kh) = (&keys[sj[0]], &keys[sh[0]]);
    let (uj, uh) = (&unit[sj[0]], &unit[sh[0]]);
    let by_raw = |a: &Key, b: &Key| raw_s(a).cmp(&raw_s(b));
    let by_cos = |a: &Key, b: &Key| cos_cmp(&q, a, b);
    let bj_raw = best(sj, keys, &by_raw);
    let bh_raw = best(sh, keys, &by_raw);
    let bj_cos = best(sj, keys, &by_cos);
    let bh_cos = best(sh, keys, &by_cos);
    let bj_rms = best(sj, &unit, &by_raw);
    let bh_rms = best(sh, &unit, &by_raw);
    let slot_of = |e: usize| {
        if sj.contains(&e) {
            "job"
        } else if sh.contains(&e) {
            "home"
        } else {
            "none"
        }
    };
    let t_raw = top1(keys, mem.start, &raw_s);
    let t_rms = top1(&unit, mem.start, &raw_s);
    Ok(json!({
        "first": {"raw": sign(raw_s(kj).cmp(&raw_s(kh))), "cos": sign(cos_cmp(&q, kj, kh)), "rms": sign(raw_s(uj).cmp(&raw_s(uh)))},
        "span": {"raw": sign(raw_s(bj_raw).cmp(&raw_s(bh_raw))), "cos": sign(cos_cmp(&q, bj_cos, bh_cos)), "rms": sign(raw_s(bj_rms).cmp(&raw_s(bh_rms)))},
        "margin_first": {"raw": raw_s(kj) - raw_s(kh), "rms": raw_s(uj) - raw_s(uh)},
        "key_norm": {"job": norm(kj) as i64, "home": norm(kh) as i64},
        "top1": {"raw": slot_of(t_raw), "rms": slot_of(t_rms)},
        "visible": mem.keys.len() - mem.start,
    }))
}

/// `probe480 --ckpt F --tokenizer T --panels P.json --scaled-gain G --out O.json --rows R.json`.
pub fn cmd_probe480(args: &[String]) -> Res<()> {
    let ckpt = PathBuf::from(flag_val(args, "--ckpt")?);
    let tok = load_tokenizer(&PathBuf::from(flag_val(args, "--tokenizer")?))?;
    let out = PathBuf::from(flag_val(args, "--out")?);
    let rows_out = PathBuf::from(flag_val(args, "--rows")?);
    let scaled: i16 = flag_val(args, "--scaled-gain")?
        .parse()
        .map_err(|e| format!("--scaled-gain: {e}"))?;
    if out.exists() || rows_out.exists() {
        return Err("refusing to overwrite an existing output".to_owned());
    }
    let panels: Value = serde_json::from_slice(
        &fs::read(flag_val(args, "--panels")?).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let bytes = fs::read(&ckpt).map_err(|e| format!("read {}: {e}", ckpt.display()))?;
    let model = ButterflyV4Model::from_bytes(&bytes).map_err(|e| e.to_string())?;
    if model.kv.is_none() {
        return Err("the file has no read".to_owned());
    }
    let prepared = ButterflyV4Prepared::from_model(&model).map_err(|e| e.to_string())?;
    let arms: [(&str, Option<i16>); 3] = [
        ("raw", None),
        ("rms", Some(UNIT_GAIN_Q12)),
        ("rms_scaled", Some(scaled)),
    ];

    let mut loaded = Vec::new();
    for p in panels.as_array().ok_or("--panels: expected a list")? {
        let s = |f: &str| -> Res<String> { Ok(p[f].as_str().ok_or(format!("--panels: {f}"))?.to_owned()) };
        let (cases, _) = load_cases(
            &PathBuf::from(s("inputs")?),
            &PathBuf::from(s("labels")?),
            &tok,
            (&s("pin_inputs")?, &s("pin_labels")?),
        )?;
        loaded.push((s("name")?, cases));
    }

    let mut part2 = serde_json::Map::new();
    let mut row_dump = Vec::new();
    let mut p1_rows: Vec<(bool, &'static str, String, Value)> = Vec::new();
    for (arm, gain) in arms {
        let mut per_panel = serde_json::Map::new();
        let (mut tp, mut tc, mut trs) = (0usize, 0usize, 0usize);
        for (name, cases) in &loaded {
            let (mut complete, mut role_swapped) = (0usize, 0usize);
            let mut by_pair: BTreeMap<&str, Vec<(bool, Vec<u16>)>> = BTreeMap::new();
            for (k, c) in cases.iter().enumerate() {
                let job = if c.id.ends_with("-job") {
                    true
                } else if c.id.ends_with("-home") {
                    false
                } else {
                    return Err(format!("{name} row {k}: id has no -job or -home slot"));
                };
                let own = strip(&c.answers.accepted[0]);
                let mate = strip(&cases[k ^ 1].answers.accepted[0]);
                let (jv, hv) = if job { (own.clone(), mate.clone()) } else { (mate.clone(), own.clone()) };
                let t = turns(&c.context, &c.query);
                let (prompt, _) = encode_prompt(&tok, &t)?;
                let mut rec = Value::Null;
                let r = reply_hooked(&prepared, &tok, &prompt, 48, gain, &mut |s| {
                    if arm == "raw" {
                        rec = part1_row(s, &tok, c, &t, &prompt, &jv, &hv)?;
                    }
                    Ok(())
                })?;
                let ok = r.stop == "eos" && c.answers.accepts(&r.text);
                complete += usize::from(ok);
                by_pair.entry(c.pair_id.as_str()).or_default().push((ok, r.emitted.clone()));
                let class = if r.text.contains(own.as_str()) {
                    "asked"
                } else if r.text.contains(mate.as_str()) {
                    "other"
                } else if ACKS.contains(&r.text.as_str()) {
                    "ack"
                } else {
                    "neither"
                };
                let ts = turns(&c.context, &cases[k ^ 1].query);
                let (ps, _) = encode_prompt(&tok, &ts)?;
                let rs = reply_hooked(&prepared, &tok, &ps, 48, gain, &mut |_| Ok(()))?;
                let rs_ok = rs.stop == "eos" && c.answers.accepts(&rs.text);
                role_swapped += usize::from(rs_ok);
                if arm == "raw" {
                    p1_rows.push((job, class, c.query.clone(), rec.clone()));
                }
                row_dump.push(json!({"arm": arm, "panel": name, "k": k, "slot": if job {"job"} else {"home"},
                    "reply": r.text, "stop": r.stop, "complete": ok, "class": class,
                    "rs_reply": rs.text, "rs_stop": rs.stop, "rs_complete": rs_ok, "part1": rec}));
            }
            let pairs = by_pair
                .values()
                .filter(|v| v.len() == 2 && v[0].0 && v[1].0 && v[0].1 != v[1].1)
                .count();
            println!("[probe480] arm={arm} {name}: pairs={pairs}/128 complete={complete}/256 role_swapped={role_swapped}");
            per_panel.insert(name.clone(), json!({"pairs": pairs, "complete": complete, "role_swapped": role_swapped}));
            tp += pairs;
            tc += complete;
            trs += role_swapped;
        }
        part2.insert(arm.to_owned(), json!({"panels": per_panel, "total": {"pairs": tp, "complete": tc, "role_swapped": trs}}));
    }

    // Part 1 counts: job rows by reply class (failing = not `asked`), and home rows.
    let null_rows = p1_rows.iter().filter(|r| r.3.is_null()).count();
    let groups: [(&str, &dyn Fn(&(bool, &'static str, String, Value)) -> bool, i64); 4] = [
        ("job_failing", &|r| r.0 && r.1 != "asked", 1),
        ("job_asked", &|r| r.0 && r.1 == "asked", 1),
        ("home_all", &|r| !r.0, -1),
        ("home_failing", &|r| !r.0 && r.1 != "asked", -1),
    ];
    let mut part1 = serde_json::Map::new();
    for (g, sel, want) in groups {
        let v: Vec<&Value> = p1_rows.iter().filter(|r| sel(r) && !r.3.is_null()).map(|r| &r.3).collect();
        let mut m = json!({"rows": v.len(), "counts_toward": if want == 1 {"job higher"} else {"home higher"}});
        for at in ["first", "span"] {
            for how in ["raw", "cos", "rms"] {
                let right = v.iter().filter(|x| x[at][how].as_i64() == Some(want)).count();
                let ties = v.iter().filter(|x| x[at][how].as_i64() == Some(0)).count();
                m[format!("{at}_{how}")] = json!({"right": right, "ties": ties});
            }
        }
        for how in ["raw", "rms"] {
            let c = |slot: &str| v.iter().filter(|x| x["top1"][how] == slot).count();
            m[format!("top1_{how}")] = json!({"job": c("job"), "home": c("home"), "none": c("none")});
        }
        let n = v.len().max(1) as i64;
        m["mean_margin_first_raw"] = json!(v.iter().map(|x| x["margin_first"]["raw"].as_i64().unwrap_or(0)).sum::<i64>().div_euclid(n));
        m["mean_margin_first_rms"] = json!(v.iter().map(|x| x["margin_first"]["rms"].as_i64().unwrap_or(0)).sum::<i64>().div_euclid(n));
        part1.insert(g.to_owned(), m);
    }
    // Per job wording: failing rows and how many of them the unit-RMS key turns to job.
    let mut by_wording: BTreeMap<String, (usize, usize, usize, usize)> = BTreeMap::new();
    for (job, class, w, rec) in &p1_rows {
        if !*job || rec.is_null() {
            continue;
        }
        let e = by_wording.entry(w.clone()).or_default();
        e.0 += 1;
        if *class != "asked" {
            e.1 += 1;
            e.2 += usize::from(rec["first"]["rms"].as_i64() == Some(1));
            e.3 += usize::from(rec["first"]["cos"].as_i64() == Some(1));
        }
    }
    let wordings: Vec<Value> = by_wording
        .iter()
        .map(|(w, (n, f, r, c))| json!({"wording": w, "rows": n, "failing": f, "failing_rms_job_higher": r, "failing_cos_job_higher": c}))
        .collect();

    let rbytes = serde_json::to_vec(&row_dump).map_err(|e| e.to_string())?;
    fs::write(&rows_out, &rbytes).map_err(|e| e.to_string())?;
    let summary = json!({
        "unit": "claude-480", "ckpt_sha256": sha256_hex(&bytes), "scaled_gain_q12": scaled,
        "rows": p1_rows.len(), "part1_rows_without_both_facts": null_rows, "rows_sha256": sha256_hex(&rbytes),
        "part1": part1, "part1_job_wordings": wordings, "part2": part2,
    });
    fs::write(&out, serde_json::to_vec_pretty(&summary).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    Ok(())
}
