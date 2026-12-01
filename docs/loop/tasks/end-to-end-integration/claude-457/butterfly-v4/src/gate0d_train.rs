//! claude-462 Gate 0d training data: the Gate 0c recipe's budget (about 825 passage pairs) with
//! values of three kinds and frames of two kinds, so the copy pointer is taught to continue a
//! multi-token span and to find a value in prose.
//!
//! - Values, each word used once: a third single-token words (from the Gate 0c Pool A words), a
//!   third multi-token dictionary words, a third two-word values.
//! - Frames: the 16 Gate 0c templates and 16 new training prose templates (`--train-prose`).
//! - Held-out set `Q`: multi-token words in the 8 claude-461 held-out prose frames.
//!
//! The held-out sets scored later are Gate 0c Pool B (`S`), claude-461 `M`, `W` and `P`, and `Q`.
//! Fail closed: no training value word is a held-out word, no held-out value occurs in any
//! training text, and no training prose question or reply frame equals a held-out one.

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

/// Held-out `Q` pairs (32 passages × 2 versions = 64 conversations).
const Q_PAIRS: usize = 32;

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

/// The value's tokens, if they are the same in the passage and reply slot of every template.
fn same_tokens(tok: &ByteBpeTokenizer, sets: &[&Templates], v: &str) -> Res<Option<Vec<u32>>> {
    let mut seen: Option<Vec<u32>> = None;
    for t in sets {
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
    }
    Ok(seen)
}

/// Whole-word containment, the claude-461 diagnostic's rule.
fn has_word(hay: &str, w: &str) -> bool {
    hay.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|x| x == w)
}

/// `gate0d-train-data --templates T --train-prose TP --heldout-prose HP --gate0c-data D0C
/// --heldout D461 --tokenizer K --dict W --out O [--seed S] [--pairs N]`.
pub fn cmd_gate0d_train_data(args: &[String]) -> Res<()> {
    let read = |k: &str| -> Res<(PathBuf, Vec<u8>)> {
        let p = PathBuf::from(flag_val(args, k)?);
        let b = fs::read(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
        Ok((p, b))
    };
    let (_, tb) = read("--templates")?;
    let (_, tpb) = read("--train-prose")?;
    let (_, hpb) = read("--heldout-prose")?;
    let (_, g0cb) = read("--gate0c-data")?;
    let (_, h461) = read("--heldout")?;
    let (dict_path, wb) = read("--dict")?;
    let tok_path = PathBuf::from(flag_val(args, "--tokenizer")?);
    let out = PathBuf::from(flag_val(args, "--out")?);
    let seed: u64 = opt_flag(args, "--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(20_261_130_462);
    let pairs: usize = opt_flag(args, "--pairs")
        .and_then(|s| s.parse().ok())
        .unwrap_or(825);
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let t: Templates = serde_json::from_slice(&tb).map_err(|e| format!("templates: {e}"))?;
    let tp: Templates = serde_json::from_slice(&tpb).map_err(|e| format!("train prose: {e}"))?;
    let hp: Templates = serde_json::from_slice(&hpb).map_err(|e| format!("held-out prose: {e}"))?;
    let g0c: Value = serde_json::from_slice(&g0cb).map_err(|e| format!("gate0c data: {e}"))?;
    let h461v: Value =
        serde_json::from_slice(&h461).map_err(|e| format!("claude-461 data: {e}"))?;
    let tok = load_tokenizer(&tok_path)?;
    let tok_sha = sha256_hex(&fs::read(&tok_path).map_err(|e| e.to_string())?);
    if t.names != tp.names {
        return Err("the training prose must use the Gate 0c names".to_owned());
    }

    // Frame overlap between training prose and held-out prose: no shared question or reply frame.
    let hp_frames: BTreeSet<&str> = hp
        .templates
        .iter()
        .flat_map(|x| [x.q1.as_str(), x.a1.as_str()])
        .collect();
    let shared_frames: Vec<String> = tp
        .templates
        .iter()
        .flat_map(|x| [&x.q1, &x.a1])
        .filter(|f| hp_frames.contains(f.as_str()))
        .cloned()
        .collect();
    if !shared_frames.is_empty() {
        return Err(format!(
            "training prose repeats held-out frames: {shared_frames:?}"
        ));
    }

    // Held-out words of every later-scored set.
    let mut held: BTreeSet<String> = BTreeSet::new();
    let mut pool_a: Vec<String> = Vec::new();
    for r in g0c["rows"].as_array().ok_or("gate0c data: rows")? {
        let v = r["value"].as_str().ok_or("gate0c data: value")?.to_owned();
        match r["split"].as_str() {
            Some("A") => {
                if !pool_a.contains(&v) {
                    pool_a.push(v)
                }
            }
            Some("B") => {
                held.insert(v);
            }
            _ => return Err("gate0c data: split".to_owned()),
        }
    }
    for r in h461v["rows"].as_array().ok_or("claude-461 data: rows")? {
        for w in r["value"]
            .as_str()
            .ok_or("claude-461 data: value")?
            .split(' ')
        {
            held.insert(w.to_owned());
        }
    }

    let train_sets: [&Templates; 2] = [&t, &tp];
    let all_frames: Vec<String> = frame_texts(&t)
        .into_iter()
        .chain(frame_texts(&tp))
        .chain(frame_texts(&hp))
        .collect();
    let mut dropped: BTreeMap<&str, usize> = BTreeMap::new();

    // Single-token training words: Gate 0c Pool A words that stay one token in the new prose too.
    let mut singles: Vec<String> = Vec::new();
    for w in &pool_a {
        if held.contains(w) {
            *dropped.entry("single_held_out_word").or_default() += 1;
        } else if all_frames.iter().any(|s| s.contains(w.as_str())) {
            *dropped
                .entry("single_substring_of_a_frame_text")
                .or_default() += 1;
        } else if same_tokens(&tok, &train_sets, w)?.map(|ids| ids.len()) != Some(1) {
            *dropped
                .entry("single_not_one_token_in_every_slot")
                .or_default() += 1;
        } else {
            singles.push(w.clone());
        }
    }

    // Multi-token candidates, the claude-461 rule extended to every frame set.
    let dict: BTreeSet<String> = String::from_utf8_lossy(&wb)
        .lines()
        .map(str::trim)
        .filter(|w| (5..=10).contains(&w.len()) && w.bytes().all(|b| b.is_ascii_lowercase()))
        .map(str::to_owned)
        .collect();
    let pool_a_set: BTreeSet<&String> = pool_a.iter().collect();
    let mut multi: Vec<String> = Vec::new();
    for w in &dict {
        let reason = if held.contains(w) || pool_a_set.contains(w) {
            Some("multi_held_out_or_pool_word")
        } else if STOPWORDS.contains(&w.as_str()) {
            Some("multi_closed_class_word")
        } else if all_frames.iter().any(|s| s.contains(w.as_str())) {
            Some("multi_substring_of_a_frame_text")
        } else {
            match same_tokens(&tok, &[&t, &tp, &hp], w)? {
                None => Some("multi_tokens_differ_by_slot"),
                Some(ids) if ids.len() < 2 => Some("multi_one_token"),
                Some(_) => {
                    multi.push(w.clone());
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
    let multi: Vec<String> = order.iter().map(|&i| multi[i].clone()).collect();
    let mut order: Vec<usize> = (0..singles.len()).collect();
    shuffle(&mut order, seed ^ 0x5151);
    let singles: Vec<String> = order.iter().map(|&i| singles[i].clone()).collect();

    // Pair k: frame k % 32 (Gate 0c templates, then training prose), kind k % 3.
    let frames: Vec<&Tpl> = t.templates.iter().chain(tp.templates.iter()).collect();
    let n_kind = |kind: usize| (0..pairs).filter(|k| k % 3 == kind).count();
    let (need_s, need_m, need_w) = (2 * n_kind(0), 2 * n_kind(1), 4 * n_kind(2));
    if singles.len() < need_s || multi.len() < 2 * Q_PAIRS + need_m + need_w {
        return Err(format!(
            "not enough words: singles {}/{need_s}, multi {}/{}",
            singles.len(),
            multi.len(),
            2 * Q_PAIRS + need_m + need_w
        ));
    }
    let q_words = &multi[..2 * Q_PAIRS];
    let mut m_iter = multi[2 * Q_PAIRS..].iter();
    let mut s_iter = singles.iter();
    let mut rows: Vec<Row> = Vec::new();
    let mut kinds: BTreeMap<String, &str> = BTreeMap::new();
    for k in 0..pairs {
        let tpl = frames[k % frames.len()];
        let name = &t.names[(k * 7 + k / frames.len()) % t.names.len()];
        let mut next = |kind: usize| -> String {
            match kind {
                0 => s_iter.next().cloned().unwrap_or_default(),
                1 => m_iter.next().cloned().unwrap_or_default(),
                _ => {
                    let a = m_iter.next().cloned().unwrap_or_default();
                    let b = m_iter.next().cloned().unwrap_or_default();
                    format!("{a} {b}")
                }
            }
        };
        let kind = k % 3;
        let (o, e) = (next(kind), next(kind));
        let id = format!("A-{}-{k:04}", tpl.id);
        kinds.insert(id.clone(), ["single", "multi", "two_word"][kind]);
        push_pair(&mut rows, tpl, "A", &id, name, &o, &e)?;
    }
    for j in 0..Q_PAIRS {
        let tpl = &hp.templates[j % hp.templates.len()];
        let name = &hp.names[(j * 3 + 5) % hp.names.len()];
        push_pair(
            &mut rows,
            tpl,
            "Q",
            &format!("Q-{}-{j:02}", tpl.id),
            name,
            &q_words[2 * j],
            &q_words[2 * j + 1],
        )?;
    }

    // Fail closed: training value words against every held-out word (Gate 0c B, claude-461
    // M/W/P and Q), and held-out values inside any training text.
    let q_set: BTreeSet<&str> = q_words.iter().map(String::as_str).collect();
    let mut inter: Vec<String> = Vec::new();
    let mut used: BTreeMap<&str, usize> = BTreeMap::new();
    for r in rows.iter().filter(|r| r.split == "A") {
        for w in r.value.split(' ') {
            if held.contains(w) || q_set.contains(w) {
                inter.push(w.to_owned());
            }
            *used.entry(w).or_default() += 1;
        }
    }
    let reused = used.values().filter(|&&n| n > 1).count();
    let held_all: Vec<&str> = held
        .iter()
        .map(String::as_str)
        .chain(q_set.iter().copied())
        .collect();
    let mut in_text: BTreeSet<String> = BTreeSet::new();
    for r in rows.iter().filter(|r| r.split == "A") {
        for s in [&r.user1, &r.fact, &r.q2, &r.partner] {
            for w in &held_all {
                if has_word(s, w) {
                    in_text.insert((*w).to_owned());
                }
            }
        }
    }
    let overlap = json!({
        "held_out_word_intersection": inter.len() + in_text.len(),
        "train_value_words_that_are_held_out": inter,
        "held_out_words_in_training_text": in_text,
        "training_prose_frames_equal_to_held_out": shared_frames.len(),
        "train_words_used_more_than_once": reused,
    });
    if overlap["held_out_word_intersection"] != 0 || reused != 0 {
        return Err(format!("Gate 0d data overlap: {overlap}"));
    }
    // Recorded, not gated: Q value tokens that are also training value tokens (sub-word pieces).
    let mut a_val_tok: BTreeSet<u32> = BTreeSet::new();
    for r in rows.iter().filter(|r| r.split == "A") {
        a_val_tok.extend(value_tokens(&tok, &r.fact, &r.value)?);
    }
    let mut q_shared = 0usize;
    let stats = |split: &str, kind: Option<&str>| -> Res<Value> {
        let mut n: Vec<usize> = Vec::new();
        for r in rows
            .iter()
            .filter(|r| r.split == split && kind.is_none_or(|k| kinds.get(&r.id) == Some(&k)))
        {
            n.push(value_tokens(&tok, &r.fact, &r.value)?.len());
        }
        Ok(
            json!({"rows": n.len(), "min": n.iter().min(), "max": n.iter().max(), "sum": n.iter().sum::<usize>()}),
        )
    };
    for r in rows.iter().filter(|r| r.split == "Q") {
        q_shared += value_tokens(&tok, &r.fact, &r.value)?
            .iter()
            .filter(|x| a_val_tok.contains(x))
            .count();
    }
    let frame_rows: BTreeMap<String, usize> =
        rows.iter()
            .filter(|r| r.split == "A")
            .fold(BTreeMap::new(), |mut m, r| {
                let prose = tp.templates.iter().any(|x| x.id == r.template);
                *m.entry(
                    if prose {
                        "train_prose"
                    } else {
                        "gate0c_templates"
                    }
                    .to_owned(),
                )
                .or_default() += 1;
                m
            });
    let doc = json!({
        "unit": "claude-462", "what": "gate0d-train-data", "seed": seed, "pairs": pairs,
        "templates_sha256": sha256_hex(&tb), "train_prose_sha256": sha256_hex(&tpb),
        "heldout_prose_sha256": sha256_hex(&hpb), "gate0c_data_sha256": sha256_hex(&g0cb),
        "heldout_461_sha256": sha256_hex(&h461), "tokenizer_sha256": tok_sha,
        "dict": dict_path.display().to_string(), "dict_sha256": sha256_hex(&wb),
        "single_candidates": singles.len(), "multi_candidates": multi.len(), "dropped": dropped,
        "train_rows_by_frame": frame_rows,
        "tokens_per_value": {
            "A_single": stats("A", Some("single"))?, "A_multi": stats("A", Some("multi"))?,
            "A_two_word": stats("A", Some("two_word"))?, "Q": stats("Q", None)?,
        },
        "q_value_tokens_that_are_training_value_tokens": q_shared,
        "q_words": q_words,
        "overlap": overlap, "rows": rows,
    });
    fs::write(
        &out,
        serde_json::to_vec_pretty(&doc).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("write {}: {e}", out.display()))?;
    println!(
        "[gate0d-train-data] A={} Q={} singles={} multi={} by_frame={} tokens={} overlap={}",
        rows.iter().filter(|r| r.split == "A").count(),
        rows.iter().filter(|r| r.split == "Q").count(),
        singles.len(),
        multi.len(),
        doc["train_rows_by_frame"],
        doc["tokens_per_value"],
        doc["overlap"]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::has_word;

    #[test]
    fn has_word_matches_whole_words_only() {
        assert!(has_word("The code powder opens it.", "powder"));
        assert!(!has_word("The gunpowder store.", "powder"));
        assert!(!has_word("powders", "powder"));
    }
}
