//! `rows-parity` (claude-511, gate G0): on every item of an extractor directory, the candidate
//! positions the model's streaming session rows admit at the read position equal the candidate
//! positions of the claude-510 census rule (question-only anchors). No model is read.

use crate::gate0::load_tokenizer;
use crate::gate0b::session_rows_config;
use crate::{flag_val, read_and_pin, sha256_hex, Res};
use claude509_census as census;
use serde_json::{json, Value};
use std::path::PathBuf;
use uor_r4_native_vector::butterfly_rotor_v4::session_row_steps;

/// The census candidates of one item at its read position (claude-510: anchors only from
/// repeats that end at or after the question start).
pub(crate) fn census_candidates(it: &census::Item, table: &[u64], theta: u64) -> Vec<u32> {
    let tr = it.t_read();
    let an = census::anchors_from(&it.events(table), tr, theta, it.qstart);
    census::candidates(&an, tr).into_iter().map(|p| p as u32).collect()
}

pub fn cmd_rows_parity(args: &[String]) -> Res<()> {
    let dir = flag_val(args, "--dir")?;
    let unigram = PathBuf::from(flag_val(args, "--unigram")?);
    let unigram_pin = flag_val(args, "--unigram-sha256")?;
    let frozen = flag_val(args, "--frozen")?;
    let tok = load_tokenizer(&PathBuf::from(flag_val(args, "--tokenizer")?))?;
    let out = PathBuf::from(flag_val(args, "--out")?);
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let fz = census::load_frozen(&frozen)?;
    if !fz.question_only {
        return Err(format!("{frozen}: not the question-only frozen file of claude-510"));
    }
    let ubytes = read_and_pin(&unigram, Some(unigram_pin.as_str()), "unigram counts")?;
    let cfg = session_rows_config(&tok, &ubytes)?;
    if cfg.theta != fz.theta || cfg.k != census::K || cfg.w != census::W || cfg.max_run != census::MAX_RUN {
        return Err("the model's session-row constants differ from the frozen census file".to_owned());
    }
    let loaded = census::load_dir(&dir)?;
    let (mut equal, mut nonempty_census, mut nonempty_stream) = (0u64, 0u64, 0u64);
    let mut examples: Vec<Value> = Vec::new();
    for it in &loaded.items {
        let want = census_candidates(it, &cfg.table, cfg.theta);
        let steps = session_row_steps(&cfg, &it.ids).map_err(|e| format!("row {}: {e}", it.id))?;
        let got = steps.last().cloned().unwrap_or_default();
        nonempty_census += u64::from(!want.is_empty());
        nonempty_stream += u64::from(!got.is_empty());
        if want == got {
            equal += 1;
        } else if examples.len() < 20 {
            examples.push(json!({"id": it.id, "real": it.real, "census": want, "stream": got,
                                 "qstart": it.qstart, "qm": it.qm, "t_read": it.t_read()}));
        }
    }
    let n = loaded.items.len() as u64;
    let report = json!({
        "unit": "claude-511", "what": "rows-parity", "dir": dir, "dir_hashes": loaded.hashes,
        "rows_without_ids": loaded.rows_without_ids.len(),
        "frozen_sha256": fz.hash, "unigram_sha256": sha256_hex(&ubytes),
        "config": {"theta": cfg.theta, "k": cfg.k, "w": cfg.w, "max_run": cfg.max_run, "sentence_end": cfg.sentence_end,
                   "user_marker": cfg.user_marker, "assistant_marker": cfg.assistant_marker, "bos": cfg.bos},
        "items": n, "equal": equal, "different": n - equal,
        "nonempty_census": nonempty_census, "nonempty_stream": nonempty_stream,
        "first_differences": examples,
    });
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    std::fs::write(&out, text + "\n").map_err(|e| format!("write {}: {e}", out.display()))?;
    println!("[rows-parity] {dir}: {equal}/{n} items equal, census non-empty {nonempty_census}, stream non-empty {nonempty_stream}");
    if n == 0 || equal != n {
        return Err(format!("G0 FAILS: {} of {n} items differ (see {})", n - equal, out.display()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uor_r4_native_vector::butterfly_session_rows::SessionRowsConfig;

    /// A hand-built item in the extractor's shape: bos, a three-token user marker, a passage
    /// "name value ." and a question that repeats the name, then a newline and the assistant
    /// marker. The streaming rule and the census rule name the same positions.
    #[test]
    fn stream_and_census_agree_on_a_hand_built_item_and_differ_when_the_rule_is_broken() {
        let table = vec![20u64 << 20; 256];
        let user = vec![200u16, 201, 202];
        let asst = vec![210u16, 211];
        let cfg = SessionRowsConfig::new(table.clone(), 16, user, asst);
        //                 0  1    2    3    4   5   6   7   8   9   10  11  12  13   14   15
        let ids: Vec<u16> = vec![0, 200, 201, 202, 30, 31, 40, 16, 50, 51, 30, 31, 60, 99, 210, 211];
        let it = census::Item {
            id: "hand".to_owned(),
            real: false,
            ids: ids.clone(),
            qstart: 8,
            qm: 12,
            facts: Vec::new(),
            asked: None,
            order: None,
        };
        let want = census_candidates(&it, &table, cfg.theta);
        // Anchors "30 31" ending at 11 (earlier end 5) and "30" at 10 (earlier end 4).
        assert_eq!(want, (5..=13).collect::<Vec<u32>>());
        let got = session_row_steps(&cfg, &ids).unwrap().pop().unwrap();
        assert_eq!(got, want);
        // A question with no repeat: both are empty.
        let mut quiet = it.clone();
        quiet.ids[10] = 70;
        quiet.ids[11] = 71;
        assert!(census_candidates(&quiet, &table, cfg.theta).is_empty());
        assert!(session_row_steps(&cfg, &quiet.ids).unwrap().pop().unwrap().is_empty());
        // The comparison can fail: a wider window names other positions.
        let mut wide = cfg.clone();
        wide.w = 9;
        assert_ne!(session_row_steps(&wide, &ids).unwrap().pop().unwrap(), want);
    }
}
