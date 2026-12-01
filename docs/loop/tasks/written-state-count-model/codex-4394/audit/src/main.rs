//! Compare retained count keys on independently paired TRAIN fixtures.
mod input;
#[path = "../../../codex-4389/audit/src/keys.rs"]
mod keys;

use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::{env, error::Error, fs, path::PathBuf};

const TABLE: &str = "fbe3670529636748146dde95f1bd5323ba73ed71dd496038b505bb924b88c06f";
const MANIFEST: &str = "eac3aaab57b8a815fa0accd3d6e7d957d45a93f51cc4998b68914e19a144835d";

#[derive(Default, Serialize)]
struct Counts {
    pairs: usize,
    same_entry: usize,
    all_continuations: usize,
    inconclusive: usize,
    different_licensed_answers: usize,
    same_licensed_answer: usize,
    one_licensed_answer: usize,
    neither_licensed: usize,
    certified_different_answers: usize,
    first_reference_offsets: BTreeMap<usize, usize>,
}

fn prefix_hash(ids: &[u16]) -> String {
    let mut hash = Sha256::new();
    for id in ids {
        hash.update(id.to_le_bytes());
    }
    hex::encode(hash.finalize())
}

fn run() -> Result<Value, Box<dyn Error>> {
    let args: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [fixture, package] = args.as_slice() else {
        return Err("usage: role-count-key-support FIXTURE PACKAGE".into());
    };
    let read = |name: &str, size: usize, expected: &str| -> Result<Vec<u8>, Box<dyn Error>> {
        let bytes = fs::read(package.join(name))?;
        if bytes.len() != size || hex::encode(Sha256::digest(&bytes)) != expected {
            return Err(format!("4388 package identity mismatch for {name}").into());
        }
        Ok(bytes)
    };
    read("manifest.json", 358, MANIFEST)?;
    let tokenizer = read("tokenizer.json", 265_393, input::TOKENIZER_SHA256)?;
    let table = keys::open(&read("table.bin", 20_395_534, TABLE)?)?;
    let mut counts = BTreeMap::<_, Counts>::new();
    let mut rows = Vec::new();
    let mut unique = BTreeSet::new();
    let mut memberships = BTreeSet::new();
    for pair in input::load(fixture, &tokenizer)? {
        let (a, b) = (&pair.left, &pair.right);
        let key = (a.row.min(b.row), a.row.max(b.row));
        if a.row == b.row || !memberships.insert((pair.stratum, key)) {
            return Err("identical endpoints or duplicate membership within stratum".into());
        }
        unique.insert(key);
        let out = table.classify(&a.prefix, &b.prefix);
        if out.all_continuations && !out.same_entry {
            return Err("certificate disagrees with first key".into());
        }
        let diff = pair.first_reference_difference();
        let stats = counts.entry(pair.stratum).or_default();
        stats.pairs += 1;
        stats.same_entry += usize::from(out.same_entry);
        stats.all_continuations += usize::from(out.all_continuations);
        stats.inconclusive += usize::from(!out.all_continuations);
        match (&a.answer, &b.answer, diff) {
            (Some(_), Some(_), Some(d)) => {
                stats.different_licensed_answers += 1;
                stats.certified_different_answers += usize::from(out.all_continuations);
                *stats.first_reference_offsets.entry(d.offset).or_default() += 1;
            }
            (Some(_), Some(_), None) => stats.same_licensed_answer += 1,
            (None, None, _) => stats.neither_licensed += 1,
            _ => stats.one_licensed_answer += 1,
        }
        rows.push(json!({
            "stratum": pair.stratum, "row_ids": [a.row,b.row],
            "prefix_sha256": [prefix_hash(&a.prefix),prefix_hash(&b.prefix)],
            "shared_suffix_ids": out.shared, "entry_depths": [out.depth_a,out.depth_b],
            "same_entry_key": out.same_entry, "all_continuations_certified": out.all_continuations,
            "source_onsets": [a.onset,b.onset], "answer_ids": [a.answer,b.answer],
            "first_reference_difference": diff
        }));
    }
    Ok(json!({"rows":rows, "summary":{
        "schema":"uor-r4.4394-role-count-key-certificate/1",
        "pair_memberships": rows.len(), "unique_unordered_pairs":unique.len(),
        "extra_memberships":rows.len()-unique.len(), "strata":counts,
        "deployed_bytes":20_661_285, "table_sha256": TABLE, "manifest_sha256":MANIFEST,
        "tokenizer_sha256":input::TOKENIZER_SHA256,
        "blind_sha256":input::BLIND_SHA256, "grade_sha256":input::GRADE_SHA256,
        "fixture_receipt_sha256":input::RECEIPT_SHA256
    }}))
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("{}", serde_json::to_string(&run()?)?);
    Ok(())
}
