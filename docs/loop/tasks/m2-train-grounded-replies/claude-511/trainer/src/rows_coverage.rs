//! `rows-coverage` (claude-512, gate G0d): on a dialog file, how often the session-row candidate
//! set at the start of a reply holds the reply's value. No model is read. The candidate set is
//! the ceiling of what the filtered copy read can point at.

use crate::gate0::{encode_dialog_training, load_tokenizer, Dialog};
use crate::gate0b::session_rows_config;
use crate::{flag_val, read_and_pin, sha256_hex, Res};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use uor_r4_native_vector::butterfly_rotor_v4::session_row_steps;

#[derive(Default, Clone)]
pub(crate) struct Cover {
    pub replies: u64,
    pub nonempty: u64,
    pub first: u64,
    pub body: u64,
}

/// One reply: `toks[p..e]` are its tokens (EOS excluded), `cand` the entry steps the read admits
/// when it predicts `toks[p]`. `first`: the first reply token sits at a candidate step.
/// `body`: the reply without its last token (the one that carries the full stop) sits at
/// consecutive candidate steps; a one-token reply counts by its first token.
pub(crate) fn cover_reply(toks: &[u16], p: usize, e: usize, cand: &[u32]) -> (bool, bool, bool) {
    let has = |s: usize| cand.binary_search(&(s as u32)).is_ok();
    let val = &toks[p..e];
    let body = if val.len() > 1 { &val[..val.len() - 1] } else { val };
    let first = cand.iter().any(|&c| toks[c as usize] == val[0]);
    let whole = cand.iter().any(|&c| {
        let c = c as usize;
        body.iter().enumerate().all(|(i, &v)| c + i < p && has(c + i) && toks[c + i] == v)
    });
    (!cand.is_empty(), first, whole)
}

pub fn cmd_rows_coverage(args: &[String]) -> Res<()> {
    let path = PathBuf::from(flag_val(args, "--dialogs")?);
    let unigram = PathBuf::from(flag_val(args, "--unigram")?);
    let unigram_pin = flag_val(args, "--unigram-sha256")?;
    let tok = load_tokenizer(&PathBuf::from(flag_val(args, "--tokenizer")?))?;
    let out = PathBuf::from(flag_val(args, "--out")?);
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let ubytes = read_and_pin(&unigram, Some(unigram_pin.as_str()), "unigram counts")?;
    let cfg = session_rows_config(&tok, &ubytes)?;
    let bytes = std::fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
    #[derive(serde::Deserialize)]
    struct DialogFile {
        dialogs: Vec<Dialog>,
    }
    let file: DialogFile = serde_json::from_slice(&bytes).map_err(|e| format!("dialogs: {e}"))?;
    let mut by_kind: BTreeMap<String, Cover> = BTreeMap::new();
    let mut misses: Vec<Value> = Vec::new();
    for d in &file.dialogs {
        let (toks, mask) = encode_dialog_training(&tok, d)?;
        let steps = session_row_steps(&cfg, &toks).map_err(|e| format!("dialog {}: {e}", d.id))?;
        let c = by_kind.entry(d.kind.clone()).or_default();
        let mut i = 1usize;
        while i < toks.len() {
            if mask[i] == 1 && mask[i - 1] == 0 {
                let mut e = i;
                while e + 1 < toks.len() && mask[e + 1] == 1 {
                    e += 1;
                }
                // toks[i..e] is the reply, toks[e] its EOS; the read that predicts toks[i] runs at i-1.
                let (ne, first, body) = cover_reply(&toks, i, e, &steps[i - 1]);
                c.replies += 1;
                c.nonempty += u64::from(ne);
                c.first += u64::from(first);
                c.body += u64::from(body);
                if !body && misses.len() < 40 {
                    let turns: Vec<&str> = d.turns.iter().map(|t| t.content.as_str()).collect();
                    misses.push(json!({"id": d.id, "kind": d.kind, "turns": turns, "candidates": steps[i - 1].len()}));
                }
                i = e + 1;
            } else {
                i += 1;
            }
        }
    }
    let mut all = Cover::default();
    let mut kinds = serde_json::Map::new();
    for (k, c) in &by_kind {
        all.replies += c.replies;
        all.nonempty += c.nonempty;
        all.first += c.first;
        all.body += c.body;
        kinds.insert(k.clone(), json!({"replies": c.replies, "nonempty": c.nonempty, "first_token": c.first, "body": c.body}));
        println!("[rows-coverage] {k}: replies {} nonempty {} first {} body {}", c.replies, c.nonempty, c.first, c.body);
    }
    println!("[rows-coverage] ALL: replies {} nonempty {} first {} body {}", all.replies, all.nonempty, all.first, all.body);
    let report = json!({
        "unit": "claude-512", "what": "rows-coverage", "dialogs": path.display().to_string(),
        "dialogs_sha256": sha256_hex(&bytes), "unigram_sha256": sha256_hex(&ubytes),
        "config": {"theta": cfg.theta, "k": cfg.k, "w": cfg.w, "max_run": cfg.max_run},
        "all": {"replies": all.replies, "nonempty": all.nonempty, "first_token": all.first, "body": all.body},
        "kinds": kinds, "first_misses": misses,
    });
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    std::fs::write(&out, text + "\n").map_err(|e| format!("write {}: {e}", out.display()))
}

#[cfg(test)]
mod tests {
    use super::cover_reply;

    #[test]
    fn a_reply_is_covered_only_when_its_tokens_sit_at_consecutive_candidate_steps() {
        //                   0  1  2  3  4  5  6  7  8  9
        let toks: Vec<u16> = vec![0, 7, 30, 31, 5, 9, 9, 30, 31, 5];
        // Reply 30 31 5 at 7..10; its body is 30 31.
        assert_eq!(cover_reply(&toks, 7, 10, &[2, 3, 4]), (true, true, true));
        assert_eq!(cover_reply(&toks, 7, 10, &[2, 4]), (true, true, false));
        assert_eq!(cover_reply(&toks, 7, 10, &[3, 4]), (true, false, false));
        assert_eq!(cover_reply(&toks, 7, 10, &[]), (false, false, false));
        // A one-token reply counts by its first token.
        assert_eq!(cover_reply(&toks, 9, 10, &[4]), (true, true, true));
    }
}
