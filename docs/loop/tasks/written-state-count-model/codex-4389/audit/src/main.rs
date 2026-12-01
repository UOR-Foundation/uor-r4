//! Inspect immutable count keys on frozen TRAIN prefixes. No model rollout.
mod input;
mod keys;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, error::Error, fs, path::PathBuf};

const TABLE_SHA: &str = "fbe3670529636748146dde95f1bd5323ba73ed71dd496038b505bb924b88c06f";

fn original_id_hash(ids: &[u16]) -> String {
    let mut digest = Sha256::new();
    for id in ids {
        digest.update(id.to_le_bytes());
    }
    hex::encode(digest.finalize())
}

fn run() -> Result<Value, Box<dyn Error>> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [tape, roles, candidates, tokenizer, table] = args.as_slice() else {
        return Err("usage: v4-pair-key-support TAPE ROLES CANDIDATES TOKENIZER TABLE".into());
    };
    let bytes = fs::read(table)?;
    if bytes.len() != 20_395_534 || hex::encode(Sha256::digest(&bytes)) != TABLE_SHA {
        return Err("4388 exact table identity mismatch".into());
    }
    let keys = keys::open(&bytes)?;
    let pairs = input::read(tape, roles, candidates, tokenizer)?;
    if pairs.len() != 89 {
        return Err("expected all 89 released pairs".into());
    }
    let mut rows = Vec::with_capacity(pairs.len());
    let mut same_entry = 0;
    let mut certified = 0;
    let mut clean_certified = 0;
    let mut prior_answer = 0;
    let mut depths = BTreeMap::new();
    let mut common_lengths = BTreeMap::new();
    for pair in pairs {
        let result = keys.classify(&pair.a, &pair.b);
        if result.all_continuations && !result.same_entry {
            return Err("continuation certificate disagrees with entry-key identity".into());
        }
        same_entry += usize::from(result.same_entry);
        certified += usize::from(result.all_continuations);
        clean_certified += usize::from(result.all_continuations && !pair.prior_answer);
        prior_answer += usize::from(pair.prior_answer);
        *depths.entry(result.depth_a).or_insert(0usize) += 1;
        *depths.entry(result.depth_b).or_insert(0usize) += 1;
        *common_lengths.entry(result.shared).or_insert(0usize) += 1;
        rows.push(json!({
            "prefix_sha256": [original_id_hash(&pair.a), original_id_hash(&pair.b)],
            "shared_suffix_ids": result.shared,
            "entry_depths": [result.depth_a, result.depth_b],
            "same_entry_key": result.same_entry,
            "all_continuations_certified": result.all_continuations,
            "own_answer_in_prior_assistant": pair.prior_answer,
        }));
    }
    Ok(json!({
        "summary": {
            "schema": "uor-r4.4389-paired-key-support/1",
            "pairs": rows.len(), "same_entry_key": same_entry,
            "all_continuations_certified": certified,
            "continuation_inconclusive": rows.len() - certified,
            "own_answer_in_prior_assistant": prior_answer,
            "certified_without_own_answer_in_prior_assistant": clean_certified,
            "entry_depth_per_side": depths, "shared_suffix_ids_per_pair": common_lengths,
            "table_sha256": TABLE_SHA
        },
        "rows": rows,
    }))
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("{}", serde_json::to_string(&run()?)?);
    Ok(())
}
