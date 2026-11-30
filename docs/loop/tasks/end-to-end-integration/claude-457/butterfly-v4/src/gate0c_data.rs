//! claude-459 Gate 0c data: high-entropy novel facts. Every fact value is one distinct
//! single-token dictionary word in an "any-word" slot (a password, a name, a label), so the frame
//! does not predict it. Pool A (train) uses each word once; Pool B (held out) is 32 passages × 2
//! versions whose words are never Pool A words, never tokens of any frame text, and never Pool A
//! fact tokens (checked here, fail closed, before any training).

use crate::gate0::load_tokenizer;
use crate::gate0b::{fill, overlap_check, push_pair, shuffle, value_tokens, Row, Tpl};
use crate::{flag_val, opt_flag, sha256_hex, Res};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

#[derive(serde::Deserialize)]
struct Templates {
    names: Vec<String>,
    templates: Vec<Tpl>,
}

/// Closed-class words kept out of both pools: they read as grammar, not as a fact.
pub(crate) const STOPWORDS: &[&str] = &[
    "the", "and", "for", "are", "but", "not", "you", "all", "any", "can", "had", "her", "was", "one", "our", "out",
    "has", "him", "his", "how", "its", "who", "she", "they", "them", "this", "that", "with", "from", "have", "were",
    "been", "will", "would", "could", "should", "there", "their", "what", "when", "which", "where", "your", "than",
    "then", "also", "into", "just", "some", "very", "more", "most", "such", "only", "over", "these", "those", "about",
    "after", "before", "because", "while", "may", "might", "must", "shall", "does", "did", "being", "each", "other",
    "own", "same", "both", "few", "many", "much", "nor", "yet", "too", "here", "why", "upon", "onto", "unto", "via",
];

/// Pool B pairs (32 passages × 2 versions = 64 conversations).
const B_PAIRS: usize = 32;
/// The owner's floor on distinct Pool A words.
const MIN_A_WORDS: usize = 1_500;

/// `gate0c-data`: mine the single-token dictionary words, split them into Pool A and Pool B,
/// generate the conversations, and fail closed on any overlap.
pub fn cmd_gate0c_data(args: &[String]) -> Res<()> {
    let tpath = PathBuf::from(flag_val(args, "--templates")?);
    let tok_path = PathBuf::from(flag_val(args, "--tokenizer")?);
    let dict_path = PathBuf::from(flag_val(args, "--dict")?);
    let out = PathBuf::from(flag_val(args, "--out")?);
    let seed: u64 = opt_flag(args, "--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(20_261_130);
    let max_train: usize = opt_flag(args, "--max-train")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2_000);
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let tbytes = fs::read(&tpath).map_err(|e| format!("read {}: {e}", tpath.display()))?;
    let t: Templates = serde_json::from_slice(&tbytes).map_err(|e| format!("templates: {e}"))?;
    let tok = load_tokenizer(&tok_path)?;
    let tok_sha = sha256_hex(&fs::read(&tok_path).map_err(|e| e.to_string())?);
    let dbytes = fs::read(&dict_path).map_err(|e| format!("read {}: {e}", dict_path.display()))?;
    let dict: BTreeSet<String> = String::from_utf8_lossy(&dbytes)
        .lines()
        .map(str::trim)
        .filter(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase()))
        .map(str::to_owned)
        .collect();

    // Every frame text (each field, each name, the slot left empty) and its tokens.
    let mut frame_texts: Vec<String> = Vec::new();
    for tpl in &t.templates {
        for name in &t.names {
            for f in [&tpl.passage, &tpl.q1, &tpl.a1, &tpl.q2, &tpl.a2] {
                frame_texts.push(fill(f, name, ""));
            }
        }
    }
    let mut frame_tok: BTreeSet<u32> = BTreeSet::new();
    for s in &frame_texts {
        frame_tok.extend(tok.encode(&format!(" {s}")));
    }

    let mut dropped: BTreeMap<&str, usize> = BTreeMap::new();
    let mut words: Vec<(u32, String)> = Vec::new();
    for id in 0..tok.vocab_size() as u32 {
        let bytes = tok.decode_bytes(&[id]);
        let Some(rest) = bytes.strip_prefix(b" ") else { continue };
        if !(3..=12).contains(&rest.len()) || !rest.iter().all(u8::is_ascii_lowercase) {
            continue;
        }
        let w = String::from_utf8_lossy(rest).into_owned();
        let reason = if !dict.contains(&w) {
            Some("not_a_dictionary_word")
        } else if STOPWORDS.contains(&w.as_str()) {
            Some("closed_class_word")
        } else if frame_tok.contains(&id) {
            Some("token_of_a_frame_text")
        } else if frame_texts.iter().any(|s| s.contains(&w)) {
            Some("substring_of_a_frame_text")
        } else {
            None
        };
        if let Some(r) = reason {
            *dropped.entry(r).or_default() += 1;
            continue;
        }
        // The word must stay exactly this one token in every slot, in the passage and the reply.
        let mut single = true;
        for tpl in &t.templates {
            let name = &t.names[0];
            for f in [&tpl.passage, &tpl.a1] {
                if value_tokens(&tok, &fill(f, name, &w), &w)? != [id] {
                    single = false;
                }
            }
        }
        if !single {
            *dropped.entry("not_one_token_in_every_slot").or_default() += 1;
            continue;
        }
        words.push((id, w));
    }
    let candidates = words.len();
    let mut order: Vec<usize> = (0..candidates).collect();
    shuffle(&mut order, seed);
    let words: Vec<String> = order.iter().map(|&i| words[i].1.clone()).collect();
    if words.len() < 2 * B_PAIRS + MIN_A_WORDS {
        return Err(format!(
            "only {} single-token words; need {}",
            words.len(),
            2 * B_PAIRS + MIN_A_WORDS
        ));
    }
    let (b, a) = words.split_at(2 * B_PAIRS);
    let n_train = (a.len().min(max_train)) & !1;
    let nt = t.templates.len();
    let mut rows: Vec<Row> = Vec::new();
    for k in 0..n_train / 2 {
        let tpl = &t.templates[k % nt];
        let name = &t.names[(k * 7 + k / nt) % t.names.len()];
        push_pair(
            &mut rows,
            tpl,
            "A",
            &format!("A-{}-{k:04}", tpl.id),
            name,
            &a[2 * k],
            &a[2 * k + 1],
        )?;
    }
    for j in 0..B_PAIRS {
        let tpl = &t.templates[j % nt];
        let name = &t.names[(j * 3 + 5) % t.names.len()];
        push_pair(
            &mut rows,
            tpl,
            "B",
            &format!("B-{}-{j:02}", tpl.id),
            name,
            &b[2 * j],
            &b[2 * j + 1],
        )?;
    }
    let check = overlap_check(&tok, &rows)?;
    if check["fact_token_intersection"].as_u64() != Some(0) || check["b_fact_tokens_in_any_a_reply"].as_u64() != Some(0)
    {
        return Err(format!("Pool A and Pool B overlap: {check}"));
    }
    // Uses per Pool A word (the owner's bound is 1–2).
    let mut uses: BTreeMap<&str, usize> = BTreeMap::new();
    for r in rows.iter().filter(|r| r.split == "A") {
        *uses.entry(r.value.as_str()).or_default() += 1;
    }
    let max_uses = uses.values().copied().max().unwrap_or(0);
    let n_a = rows.iter().filter(|r| r.split == "A").count();
    let n_b = rows.iter().filter(|r| r.split == "B").count();
    let doc = json!({
        "unit": "claude-459", "what": "gate0c-data", "seed": seed,
        "templates_sha256": sha256_hex(&tbytes), "tokenizer_sha256": tok_sha,
        "dict": dict_path.display().to_string(), "dict_sha256": sha256_hex(&dbytes),
        "single_token_words": candidates, "dropped": dropped,
        "pool_a_words_used": uses.len(), "pool_a_max_uses_per_word": max_uses,
        "pool_a_words_unused": a.len() - uses.len(), "pool_b_words": b,
        "train_conversations": n_a, "train_passages": n_a / 2, "eval_passages": n_b / 2,
        "overlap": check, "rows": rows,
    });
    fs::write(&out, serde_json::to_vec_pretty(&doc).map_err(|e| e.to_string())?)
        .map_err(|e| format!("write {}: {e}", out.display()))?;
    println!(
        "[gate0c-data] words={candidates} pool_a_used={} max_uses={max_uses} train_convs={n_a} eval_convs={n_b} dropped={dropped:?} overlap={check}",
        uses.len()
    );
    Ok(())
}
