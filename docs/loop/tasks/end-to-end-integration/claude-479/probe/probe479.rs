//! [claude] claude-479: the trunk-geometry diagnostic the owner released on 2026-12-03T14:37:09Z.
//! Dropped into claude-469's kit tree (80864529) by `apply.sh`; a module of that `butterfly-v4`.
//!
//! For one `UORBFY04` file and the four spent sealed panels (claude-469, 473, 476, 478), every
//! active row (all context turns, then the question) is stepped through the client's prepared CPU
//! operator. Per row it records:
//! - `h_last`: the trunk output (the read's input: the last layer's residual) at the last prompt
//!   position, the step that chooses the first reply token after the assistant prefix;
//! - `h_mean`: the integer mean of the trunk output over the question turn's tokens;
//! - with a trained read: its query `q` at the last prompt position, the keys of the job and home
//!   fact entries (the entry whose value is the fact's first token) and `kv_score(q, key)`;
//! - the reply (greedy, cap 48, the client's stop rules) and its class against the row's own
//!   accepted value and its pair mate's (claude-468's wording.jq rule).
//!
//! A file with no read gets a seeded read with zero output gain, an exact no-op, so the trunk
//! output can be read from the read's cache; every prompt step's greedy token is checked equal
//! to the plain file's (`noop_read_greedy_diffs` must be 0).
//!
//! Then job against home, leave one wording out (48 folds), integer only: nearest centroid by
//! exact squared distance, and an averaged perceptron (sign updates, averaged by the
//! `c * w - u` identity, no division). The control permutes the slot of whole wordings (24 job,
//! 24 home) with fixed seeds. No softmax, no sigmoid, no matrix solve.

use crate::fresh256::load_cases;
use crate::gate0::{encode_prompt, fact_positions, load_tokenizer, reply};
use crate::gate0b::contains_words;
use crate::{flag_val, sha256_hex, Res};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};

const NOOP_READ_SEED: u64 = 0x5052_4F42_4534_3739;
const PERCEPTRON_EPOCHS: usize = 10;
const CENTROID_PERMS: u64 = 32;
const PERCEPTRON_PERMS: u64 = 8;
const ACKS: [&str; 7] = [
    "Noted.",
    "Got it.",
    "Okay, I will remember that.",
    "Okay.",
    "Understood.",
    "Sure.",
    "Thanks for telling me.",
];

struct Row {
    panel: String,
    k: usize,
    job: bool,
    wording: String,
    h_last: Vec<i32>,
    h_mean: Vec<i32>,
    q_last: Option<Vec<i32>>,
    keys: Value,
    reply: String,
    stop: String,
    class: &'static str,
}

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

fn norm(v: &[i32]) -> u64 {
    isqrt(v.iter().map(|&x| (i128::from(x) * i128::from(x)) as u128).sum()) as u64
}

/// The fact entry of `value`: the read's memory entry whose value is the first token of `value`
/// inside the one context turn that holds it. `None` when no turn or several hold it.
fn fact_entry(
    tok: &uor_r4_tokenizer::ByteBpeTokenizer,
    t: &[(&'static str, &str)],
    context: &[String],
    prompt: &[u16],
    entry_step: &[usize],
    value: &str,
) -> Res<Option<(usize, Vec<usize>)>> {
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
    Ok(Some((entries[0], entries)))
}

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// Leave one group out, nearest centroid by exact squared distance: `job` iff
/// `n_h^2 * sum (n_j x - S_j)^2 < n_j^2 * sum (n_h x - S_h)^2` (a tie counts as wrong).
fn centroid_lowo(x: &[Vec<i64>], y: &[bool], g: &[usize], groups: usize) -> Vec<(usize, usize)> {
    let d = x[0].len();
    let mut tot = [vec![0i128; d], vec![0i128; d]];
    let mut tot_n = [0i128; 2];
    let mut gs = vec![[vec![0i128; d], vec![0i128; d]]; groups];
    let mut gn = vec![[0i128; 2]; groups];
    for (r, xr) in x.iter().enumerate() {
        let c = usize::from(y[r]);
        tot_n[c] += 1;
        gn[g[r]][c] += 1;
        for j in 0..d {
            tot[c][j] += i128::from(xr[j]);
            gs[g[r]][c][j] += i128::from(xr[j]);
        }
    }
    let mut out = vec![(0usize, 0usize); groups];
    for (r, xr) in x.iter().enumerate() {
        let w = g[r];
        let n = [tot_n[0] - gn[w][0], tot_n[1] - gn[w][1]];
        let (mut dh, mut dj) = (0i128, 0i128);
        for j in 0..d {
            let s = [tot[0][j] - gs[w][0][j], tot[1][j] - gs[w][1][j]];
            let eh = n[0] * i128::from(xr[j]) - s[0];
            let ej = n[1] * i128::from(xr[j]) - s[1];
            dh += eh * eh;
            dj += ej * ej;
        }
        // Compare dj / n_j^2 with dh / n_h^2.
        let (lj, lh) = (dj * n[0] * n[0], dh * n[1] * n[1]);
        let pred = if lj < lh {
            Some(true)
        } else if lh < lj {
            Some(false)
        } else {
            None
        };
        out[w].1 += 1;
        if pred == Some(y[r]) {
            out[w].0 += 1;
        }
    }
    out
}

/// Leave one group out, averaged perceptron on features shifted right by `shift` plus a bias
/// input; the average is `sign((c * w - u) . x)`, exact. A zero score counts as wrong.
fn perceptron_lowo(
    x: &[Vec<i64>],
    y: &[bool],
    g: &[usize],
    groups: usize,
    shift: u32,
) -> Vec<(usize, usize)> {
    let bias = 1i64 << 14;
    let xs: Vec<Vec<i64>> = x
        .iter()
        .map(|r| r.iter().map(|&v| v >> shift).chain([bias]).collect())
        .collect();
    let d = xs[0].len();
    let mut out = vec![(0usize, 0usize); groups];
    for w in 0..groups {
        let mut order: Vec<usize> = (0..xs.len()).filter(|&r| g[r] != w).collect();
        let mut seed = 0x9E37_79B9_7F4A_7C15u64 ^ (w as u64 + 1);
        for i in (1..order.len()).rev() {
            let j = (xorshift(&mut seed) % (i as u64 + 1)) as usize;
            order.swap(i, j);
        }
        let mut wt = vec![0i64; d];
        let mut u = vec![0i128; d];
        let mut c: i128 = 1;
        for _ in 0..PERCEPTRON_EPOCHS {
            for &r in &order {
                // |w| <= epochs * rows * 2^16 < 2^30 and |x| <= 2^16 over <= 1025 inputs: fits i64.
                let s: i64 = wt.iter().zip(&xs[r]).map(|(&a, &b)| a * b).sum();
                let sign: i64 = if y[r] { 1 } else { -1 };
                if (s > 0) != y[r] || s == 0 {
                    for j in 0..d {
                        wt[j] += sign * xs[r][j];
                        u[j] += c * i128::from(sign * xs[r][j]);
                    }
                }
                c += 1;
            }
        }
        for r in (0..xs.len()).filter(|&r| g[r] == w) {
            let s: i128 = (0..d)
                .map(|j| (c * i128::from(wt[j]) - u[j]) * i128::from(xs[r][j]))
                .sum();
            out[w].1 += 1;
            if s != 0 && (s > 0) == y[r] {
                out[w].0 += 1;
            }
        }
    }
    out
}

fn summarize(per: &[(usize, usize)]) -> Value {
    let correct: usize = per.iter().map(|p| p.0).sum();
    let rows: usize = per.iter().map(|p| p.1).sum();
    let majority = per.iter().filter(|p| 2 * p.0 > p.1).count();
    json!({"rows_correct": correct, "rows": rows, "permille": correct * 1000 / rows.max(1),
           "wordings_majority_correct": majority, "wordings": per.len()})
}

fn permille(per: &[(usize, usize)]) -> usize {
    let correct: usize = per.iter().map(|p| p.0).sum();
    let rows: usize = per.iter().map(|p| p.1).sum();
    correct * 1000 / rows.max(1)
}

/// The slot labels of whole wordings shuffled (Fisher-Yates, fixed seed), so the 24/24 split holds.
fn permuted(y_group: &[bool], seed: u64) -> Vec<bool> {
    let mut v = y_group.to_vec();
    let mut s = 0xD1B5_4A32_D192_ED03u64 ^ seed;
    for i in (1..v.len()).rev() {
        let j = (xorshift(&mut s) % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
    v
}

fn probe(x: &[Vec<i64>], y: &[bool], g: &[usize], y_group: &[bool]) -> (Value, Vec<(usize, usize)>, Vec<(usize, usize)>) {
    let groups = y_group.len();
    let max_abs = x.iter().flatten().map(|v| v.unsigned_abs()).max().unwrap_or(0);
    let bits = 64 - max_abs.leading_zeros();
    let shift = bits.saturating_sub(16);
    let cen = centroid_lowo(x, y, g, groups);
    let per = perceptron_lowo(x, y, g, groups, shift);
    let mut perm_c = Vec::new();
    let mut perm_p = Vec::new();
    for seed in 1..=CENTROID_PERMS {
        let yg = permuted(y_group, seed);
        let yp: Vec<bool> = g.iter().map(|&w| yg[w]).collect();
        perm_c.push(permille(&centroid_lowo(x, &yp, g, groups)));
        if seed <= PERCEPTRON_PERMS {
            perm_p.push(permille(&perceptron_lowo(x, &yp, g, groups, shift)));
        }
    }
    let stat = |v: &[usize]| json!({"seeds": v.len(), "mean_permille": v.iter().sum::<usize>() / v.len().max(1), "max_permille": v.iter().max()});
    (
        json!({"dim": x[0].len(), "perceptron_shift": shift, "centroid": summarize(&cen), "perceptron": summarize(&per),
               "permuted_labels": {"centroid": stat(&perm_c), "perceptron": stat(&perm_p)}}),
        cen,
        per,
    )
}

/// `probe479 --ckpt F --tokenizer T --panels P.json --out O.json --vectors V.json`.
/// `P.json`: `[{"name", "inputs", "labels", "pin_inputs", "pin_labels"}]`, read under those pins.
pub fn cmd_probe479(args: &[String]) -> Res<()> {
    let ckpt = PathBuf::from(flag_val(args, "--ckpt")?);
    let tok = load_tokenizer(&PathBuf::from(flag_val(args, "--tokenizer")?))?;
    let out = PathBuf::from(flag_val(args, "--out")?);
    let vec_out = PathBuf::from(flag_val(args, "--vectors")?);
    if out.exists() || vec_out.exists() {
        return Err("refusing to overwrite an existing output".to_owned());
    }
    let panels: Value = serde_json::from_slice(
        &fs::read(flag_val(args, "--panels")?).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let bytes = fs::read(&ckpt).map_err(|e| format!("read {}: {e}", ckpt.display()))?;
    let model = ButterflyV4Model::from_bytes(&bytes).map_err(|e| e.to_string())?;
    let trained_read = model.kv.is_some();
    let mut probe_model = model.clone();
    if !trained_read {
        probe_model.enable_kv_read(NOOP_READ_SEED).map_err(|e| e.to_string())?;
    }
    let plain = ButterflyV4Prepared::from_model(&model).map_err(|e| e.to_string())?;
    let probe_p = ButterflyV4Prepared::from_model(&probe_model).map_err(|e| e.to_string())?;

    let mut rows: Vec<Row> = Vec::new();
    let mut noop_diffs = 0usize;
    let mut steps = 0usize;
    let mut tail = String::new();
    let mut panel_meta = Vec::new();
    for p in panels.as_array().ok_or("--panels: expected a list")? {
        let s = |f: &str| -> Res<String> { Ok(p[f].as_str().ok_or(format!("--panels: {f}"))?.to_owned()) };
        let (name, pin_i, pin_l) = (s("name")?, s("pin_inputs")?, s("pin_labels")?);
        let (cases, _) = load_cases(
            &PathBuf::from(s("inputs")?),
            &PathBuf::from(s("labels")?),
            &tok,
            (&pin_i, &pin_l),
        )?;
        panel_meta.push(json!({"name": name, "pin_inputs": pin_i, "pin_labels": pin_l, "rows": cases.len()}));
        for (k, c) in cases.iter().enumerate() {
            let job = if c.id.ends_with("-job") {
                true
            } else if c.id.ends_with("-home") {
                false
            } else {
                return Err(format!("{name} row {k}: id has no -job or -home slot"));
            };
            let t = turns(&c.context, &c.query);
            let (prompt, qrange) = encode_prompt(&tok, &t)?;
            if qrange.is_empty() {
                return Err(format!("{name} row {k}: empty question range"));
            }
            let mut sp = probe_p.new_session();
            let mut sq = plain.new_session();
            let d = model.cfg.dim;
            let mut sum = vec![0i64; d];
            let mut h_last = Vec::new();
            let mut q_last = None;
            for (pos, &tk) in prompt.iter().enumerate() {
                let a = probe_p.step_greedy(tk, &mut sp).map_err(|e| e.to_string())?;
                if !trained_read {
                    let b = plain.step_greedy(tk, &mut sq).map_err(|e| e.to_string())?;
                    noop_diffs += usize::from(a != b);
                }
                steps += 1;
                let kl = sp.kv_last.as_ref().ok_or("the read did not step")?;
                if qrange.contains(&pos) {
                    for (acc, &v) in sum.iter_mut().zip(&kl.x_trunk) {
                        *acc += i64::from(v);
                    }
                }
                if pos + 1 == prompt.len() {
                    h_last = kl.x_trunk.clone();
                    q_last = Some(kl.q_out[..KV_KEY_DIM].to_vec());
                }
            }
            if tail.is_empty() {
                let ids: Vec<u32> = prompt[prompt.len() - 3..].iter().map(|&t| u32::from(t)).collect();
                tail = tok.decode(&ids);
            }
            let n = qrange.len() as i64;
            let h_mean: Vec<i32> = sum.iter().map(|&v| v.div_euclid(n) as i32).collect();
            let own = strip(&c.answers.accepted[0]);
            let mate = strip(&cases[k ^ 1].answers.accepted[0]);
            let keys = if trained_read {
                let q: [i32; KV_KEY_DIM] = q_last.clone().unwrap().try_into().map_err(|_| "q dim")?;
                let (jv, hv) = if job { (&own, &mate) } else { (&mate, &own) };
                let mut kj = Value::Null;
                for (slot, v) in [("job", jv), ("home", hv)] {
                    let e = fact_entry(&tok, &t, &c.context, &prompt, &sp.kv_mem.entry_step, v)?;
                    let val = match e {
                        None => Value::Null,
                        Some((first, span)) => {
                            let key = &sp.kv_mem.keys[first];
                            let span_max = span.iter().map(|&e| kv_score(&q, &sp.kv_mem.keys[e])).max();
                            json!({"score": kv_score(&q, key), "span_max": span_max, "key_norm": norm(key), "span": span.len()})
                        }
                    };
                    if kj.is_null() {
                        kj = json!({});
                    }
                    kj[slot] = val;
                }
                kj["q_norm"] = json!(norm(&q));
                kj
            } else {
                Value::Null
            };
            let r = reply(&plain, &tok, prompt.clone(), 48)?;
            let class = if r.text.contains(own.as_str()) {
                "asked"
            } else if r.text.contains(mate.as_str()) {
                "other"
            } else if ACKS.contains(&r.text.as_str()) {
                "ack"
            } else {
                "neither"
            };
            rows.push(Row {
                panel: name.clone(),
                k,
                job,
                wording: c.query.clone(),
                h_last,
                h_mean,
                q_last: if trained_read { q_last } else { None },
                keys,
                reply: r.text,
                stop: r.stop.to_owned(),
                class,
            });
        }
        println!("[probe479] {name}: {} rows so far", rows.len());
    }

    // Wordings: each must belong to one slot; 48 expected (24 job, 24 home).
    let mut widx: BTreeMap<String, (usize, bool, String)> = BTreeMap::new();
    for r in &rows {
        let n = widx.len();
        let e = widx.entry(r.wording.clone()).or_insert((n, r.job, r.panel.clone()));
        if e.1 != r.job {
            return Err(format!("wording `{}` is asked for both slots", r.wording));
        }
    }
    let groups = widx.len();
    let g: Vec<usize> = rows.iter().map(|r| widx[&r.wording].0).collect();
    let y: Vec<bool> = rows.iter().map(|r| r.job).collect();
    let mut y_group = vec![false; groups];
    for (_, (i, j, _)) in &widx {
        y_group[*i] = *j;
    }

    let mut probes = serde_json::Map::new();
    let mut per_feature: BTreeMap<&str, (Vec<(usize, usize)>, Vec<(usize, usize)>)> = BTreeMap::new();
    let mut feats: Vec<(&str, Vec<Vec<i64>>)> = vec![
        ("h_last", rows.iter().map(|r| r.h_last.iter().map(|&v| i64::from(v)).collect()).collect()),
        ("h_mean", rows.iter().map(|r| r.h_mean.iter().map(|&v| i64::from(v)).collect()).collect()),
    ];
    if trained_read {
        feats.push(("q_last", rows.iter().map(|r| r.q_last.as_ref().unwrap().iter().map(|&v| i64::from(v)).collect()).collect()));
    }
    for (name, x) in &feats {
        let (v, cen, per) = probe(x, &y, &g, &y_group);
        println!("[probe479] {name}: {}", v);
        probes.insert((*name).to_owned(), v);
        per_feature.insert(name, (cen, per));
    }

    // Per wording: reply classes, probe hits, and (with a read) mean scores, split by class.
    let mut by_wording = Vec::new();
    for (wording, (i, job, panel)) in &widx {
        let rs: Vec<&Row> = rows.iter().filter(|r| &r.wording == wording).collect();
        let count = |c: &str| rs.iter().filter(|r| r.class == c).count();
        let mut hits = serde_json::Map::new();
        for (f, (cen, per)) in &per_feature {
            hits.insert((*f).to_owned(), json!({"centroid": cen[*i].0, "perceptron": per[*i].0}));
        }
        let mut entry = json!({"wording": wording, "slot": if *job {"job"} else {"home"}, "panel": panel, "n": rs.len(),
            "asked": count("asked"), "other": count("other"), "ack": count("ack"), "neither": count("neither"),
            "probe_correct": hits});
        if trained_read {
            let agg = |sel: &dyn Fn(&Row) -> bool| -> Value {
                let v: Vec<&&Row> = rs.iter().filter(|r| sel(r) && !r.keys["job"].is_null() && !r.keys["home"].is_null()).collect();
                let n = v.len() as i64;
                if n == 0 {
                    return json!({"n": 0});
                }
                let f = |s: &str, k: &str| v.iter().map(|r| r.keys[s][k].as_i64().unwrap_or(0)).sum::<i64>();
                let margin_pos = v.iter().filter(|r| r.keys["job"]["score"].as_i64() > r.keys["home"]["score"].as_i64()).count();
                json!({"n": n, "mean_score_job": f("job", "score").div_euclid(n), "mean_score_home": f("home", "score").div_euclid(n),
                       "mean_margin_job_minus_home": (f("job", "score") - f("home", "score")).div_euclid(n),
                       "rows_job_score_higher": margin_pos,
                       "mean_span_max_job": f("job", "span_max").div_euclid(n), "mean_span_max_home": f("home", "span_max").div_euclid(n),
                       "mean_key_norm_job": f("job", "key_norm").div_euclid(n), "mean_key_norm_home": f("home", "key_norm").div_euclid(n),
                       "mean_q_norm": v.iter().map(|r| r.keys["q_norm"].as_i64().unwrap_or(0)).sum::<i64>().div_euclid(n)})
            };
            entry["keys_all"] = agg(&|_| true);
            entry["keys_asked"] = agg(&|r| r.class == "asked");
            entry["keys_not_asked"] = agg(&|r| r.class != "asked");
        }
        by_wording.push(entry);
    }

    let vectors: Vec<Value> = rows
        .iter()
        .map(|r| json!({"panel": r.panel, "k": r.k, "slot": if r.job {"job"} else {"home"}, "wording": r.wording,
                        "reply": r.reply, "stop": r.stop, "class": r.class, "keys": r.keys,
                        "h_last": r.h_last, "h_mean": r.h_mean, "q_last": r.q_last}))
        .collect();
    let vbytes = serde_json::to_vec(&vectors).map_err(|e| e.to_string())?;
    fs::write(&vec_out, &vbytes).map_err(|e| e.to_string())?;
    let summary = json!({
        "unit": "claude-479", "ckpt_sha256": sha256_hex(&bytes), "trained_read": trained_read,
        "noop_read": !trained_read, "noop_read_greedy_diffs": noop_diffs, "prompt_steps": steps,
        "last_prompt_tokens": tail, "panels": panel_meta, "rows": rows.len(), "wordings": groups,
        "job_wordings": y_group.iter().filter(|&&j| j).count(), "vectors_sha256": sha256_hex(&vbytes),
        "probes": probes, "by_wording": by_wording,
    });
    fs::write(&out, serde_json::to_vec_pretty(&summary).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    if !trained_read && noop_diffs != 0 {
        return Err(format!("the no-op read changed {noop_diffs} greedy tokens"));
    }
    Ok(())
}
