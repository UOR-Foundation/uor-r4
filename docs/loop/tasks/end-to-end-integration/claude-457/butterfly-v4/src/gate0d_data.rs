//! claude-461 held-out fact sets for the Gate 0c `kv-ptr` file, in the Gate 0b row format, so
//! `gate0b-replay --split M|W|P` scores them unchanged.
//!
//! - `M`: one dictionary word that the tokenizer splits into two or more tokens, in the 16
//!   trained Gate 0c frames.
//! - `W`: two such words joined by a space, in the same frames.
//! - `P`: new natural-prose passages and reply frames (`--prose`) with the Gate 0c Pool B words,
//!   which are single tokens never seen in training, so only the frame changes.
//!
//! M and W words are never Pool A or Pool B words, never closed-class words and never inside any
//! frame text; checked here, fail closed, and recorded as `held_out_word_intersection`.

use crate::gate0::load_tokenizer;
use crate::gate0b::{fill, push_pair, shuffle, value_tokens, Row, Tpl};
use crate::gate0c_data::STOPWORDS;
use crate::{flag_val, opt_flag, sha256_hex, Res};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use uor_r4_tokenizer::ByteBpeTokenizer;

#[derive(serde::Deserialize)]
struct Templates {
    names: Vec<String>,
    templates: Vec<Tpl>,
}

/// Pairs per set (32 passages × 2 versions = 64 conversations).
const PAIRS: usize = 32;

fn frame_texts(t: &Templates) -> Vec<String> {
    let mut out = Vec::new();
    for tpl in &t.templates {
        for name in &t.names {
            for f in [&tpl.passage, &tpl.q1, &tpl.a1, &tpl.q2, &tpl.a2] {
                out.push(fill(f, name, ""));
            }
        }
    }
    out
}

/// The value's tokens in every passage and reply slot of `t`, or `None` if they differ by slot.
fn slot_tokens(tok: &ByteBpeTokenizer, t: &Templates, v: &str) -> Res<Option<Vec<u32>>> {
    let mut seen: Option<Vec<u32>> = None;
    for tpl in &t.templates {
        for f in [&tpl.passage, &tpl.a1] {
            let ids = value_tokens(tok, &fill(f, &t.names[0], v), v)?;
            match &seen {
                None => seen = Some(ids),
                Some(s) if *s != ids => return Ok(None),
                _ => {}
            }
        }
    }
    Ok(seen)
}

fn pairs(
    rows: &mut Vec<Row>,
    t: &Templates,
    split: &str,
    vals: &[String],
    name_step: usize,
) -> Res<()> {
    let nt = t.templates.len();
    for j in 0..PAIRS {
        let tpl = &t.templates[j % nt];
        let name = &t.names[(j * name_step + 3) % t.names.len()];
        push_pair(
            rows,
            tpl,
            split,
            &format!("{split}-{}-{j:02}", tpl.id),
            name,
            &vals[2 * j],
            &vals[2 * j + 1],
        )?;
    }
    Ok(())
}

/// `gate0d-data --templates T --prose P --gate0c-data D --tokenizer K --dict W --out O [--seed S]`.
pub fn cmd_gate0d_data(args: &[String]) -> Res<()> {
    let read = |k: &str| -> Res<(PathBuf, Vec<u8>)> {
        let p = PathBuf::from(flag_val(args, k)?);
        let b = fs::read(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
        Ok((p, b))
    };
    let (_, tb) = read("--templates")?;
    let (_, pb) = read("--prose")?;
    let (_, db) = read("--gate0c-data")?;
    let (dict_path, wb) = read("--dict")?;
    let tok_path = PathBuf::from(flag_val(args, "--tokenizer")?);
    let out = PathBuf::from(flag_val(args, "--out")?);
    let seed: u64 = opt_flag(args, "--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(20_261_130_460);
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let t: Templates = serde_json::from_slice(&tb).map_err(|e| format!("templates: {e}"))?;
    let prose: Templates = serde_json::from_slice(&pb).map_err(|e| format!("prose: {e}"))?;
    let g0c: Value = serde_json::from_slice(&db).map_err(|e| format!("gate0c data: {e}"))?;
    let tok = load_tokenizer(&tok_path)?;
    let tok_sha = sha256_hex(&fs::read(&tok_path).map_err(|e| e.to_string())?);

    // The Gate 0c pools, by word.
    let (mut pool_a, mut pool_b) = (BTreeSet::new(), BTreeSet::new());
    for r in g0c["rows"].as_array().ok_or("gate0c data: rows")? {
        let v = r["value"].as_str().ok_or("gate0c data: value")?.to_owned();
        match r["split"].as_str() {
            Some("A") => pool_a.insert(v),
            Some("B") => pool_b.insert(v),
            _ => return Err("gate0c data: split".to_owned()),
        };
    }
    let b_words: Vec<String> = g0c["pool_b_words"]
        .as_array()
        .ok_or("gate0c data: pool_b_words")?
        .iter()
        .map(|w| w.as_str().map(str::to_owned).ok_or("pool_b_words"))
        .collect::<Result<_, _>>()?;
    if b_words.len() != 2 * PAIRS || b_words.iter().any(|w| !pool_b.contains(w)) {
        return Err("gate0c data: pool_b_words does not match the B rows".to_owned());
    }

    // M and W candidates: dictionary words of 5–10 lowercase letters that are two or more tokens,
    // the same tokens in every trained slot, outside both pools and every frame text.
    let frames: Vec<String> = frame_texts(&t)
        .into_iter()
        .chain(frame_texts(&prose))
        .collect();
    let dict: BTreeSet<String> = String::from_utf8_lossy(&wb)
        .lines()
        .map(str::trim)
        .filter(|w| (5..=10).contains(&w.len()) && w.bytes().all(|b| b.is_ascii_lowercase()))
        .map(str::to_owned)
        .collect();
    let mut dropped: BTreeMap<&str, usize> = BTreeMap::new();
    let mut multi: Vec<(String, usize)> = Vec::new();
    for w in &dict {
        let reason = if pool_a.contains(w) || pool_b.contains(w) {
            Some("a_gate0c_pool_word")
        } else if STOPWORDS.contains(&w.as_str()) {
            Some("closed_class_word")
        } else if frames.iter().any(|s| s.contains(w.as_str())) {
            Some("substring_of_a_frame_text")
        } else {
            match slot_tokens(&tok, &t, w)? {
                None => Some("tokens_differ_by_slot"),
                Some(ids) if ids.len() < 2 => Some("one_token"),
                Some(ids) => {
                    multi.push((w.clone(), ids.len()));
                    None
                }
            }
        };
        if let Some(r) = reason {
            *dropped.entry(r).or_default() += 1;
        }
    }
    let mut order: Vec<usize> = (0..multi.len()).collect();
    shuffle(&mut order, seed);
    let picked: Vec<&(String, usize)> = order.iter().map(|&i| &multi[i]).collect();
    if picked.len() < 6 * PAIRS {
        return Err(format!(
            "only {} multi-token words; need {}",
            picked.len(),
            6 * PAIRS
        ));
    }
    let m_vals: Vec<String> = picked[..2 * PAIRS].iter().map(|(w, _)| w.clone()).collect();
    let w_vals: Vec<String> = picked[2 * PAIRS..6 * PAIRS]
        .chunks(2)
        .map(|c| format!("{} {}", c[0].0, c[1].0))
        .collect();

    // P: the Pool B words in the prose frames; each must stay out of every prose frame text.
    let prose_frames = frame_texts(&prose);
    if let Some(w) = b_words
        .iter()
        .find(|w| prose_frames.iter().any(|s| s.contains(w.as_str())))
    {
        return Err(format!(
            "Pool B word `{w}` occurs inside a prose frame text"
        ));
    }

    let mut rows: Vec<Row> = Vec::new();
    pairs(&mut rows, &t, "M", &m_vals, 5)?;
    pairs(&mut rows, &t, "W", &w_vals, 7)?;
    pairs(&mut rows, &prose, "P", &b_words, 3)?;

    // Fail closed: no M/W/P value word is a Pool A word, and no M/W word is a Pool B word.
    let mut inter: Vec<String> = Vec::new();
    for r in &rows {
        for w in r.value.split(' ') {
            if pool_a.contains(w) || (r.split != "P" && pool_b.contains(w)) {
                inter.push(format!("{} {}", r.split, w));
            }
        }
    }
    // Recorded, not required to be zero: value tokens that are also Pool A fact tokens (common
    // sub-word pieces such as " un" are shared by many words).
    let a_fact_tok: BTreeSet<u32> = g0c["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["split"] == "A")
        .filter_map(|r| r["value"].as_str())
        .flat_map(|v| tok.encode(&format!(" {v}")))
        .collect();
    let mut shared: BTreeMap<String, usize> = BTreeMap::new();
    for r in &rows {
        let toks = value_tokens(&tok, &r.fact, &r.value)?;
        *shared.entry(r.split.clone()).or_default() +=
            toks.iter().filter(|t| a_fact_tok.contains(t)).count();
    }
    let overlap = json!({
        "held_out_word_intersection": inter.len(), "held_out_word_intersection_list": inter,
        "value_tokens_that_are_pool_a_fact_tokens": shared,
    });
    if !inter.is_empty() {
        return Err(format!(
            "held-out values overlap the Gate 0c pools: {overlap}"
        ));
    }
    let tokens_per_value = |s: &str| -> Value {
        let n: Vec<usize> = rows
            .iter()
            .filter(|r| r.split == s)
            .map(|r| value_tokens(&tok, &r.fact, &r.value).map_or(0, |v| v.len()))
            .collect();
        json!({"min": n.iter().min(), "max": n.iter().max(), "sum": n.iter().sum::<usize>(), "rows": n.len()})
    };
    let doc = json!({
        "unit": "claude-461", "what": "gate0d-data", "seed": seed,
        "templates_sha256": sha256_hex(&tb), "prose_sha256": sha256_hex(&pb), "gate0c_data_sha256": sha256_hex(&db),
        "tokenizer_sha256": tok_sha, "dict": dict_path.display().to_string(), "dict_sha256": sha256_hex(&wb),
        "multi_token_candidates": multi.len(), "dropped": dropped,
        "tokens_per_value": {"M": tokens_per_value("M"), "W": tokens_per_value("W"), "P": tokens_per_value("P")},
        "m_words": m_vals, "w_values": w_vals, "p_words": b_words,
        "overlap": overlap, "rows": rows,
    });
    fs::write(
        &out,
        serde_json::to_vec_pretty(&doc).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("write {}: {e}", out.display()))?;
    println!(
        "[gate0d-data] candidates={} M={} W={} P={} overlap={}",
        multi.len(),
        rows.iter().filter(|r| r.split == "M").count(),
        rows.iter().filter(|r| r.split == "W").count(),
        rows.iter().filter(|r| r.split == "P").count(),
        doc["overlap"]
    );
    Ok(())
}
