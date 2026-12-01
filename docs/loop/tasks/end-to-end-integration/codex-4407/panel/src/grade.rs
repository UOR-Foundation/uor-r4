use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, io::Write, path::Path};

fn ids(value: &Value) -> Vec<u16> {
    serde_json::from_value(value.clone()).expect("original token ID list")
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ids_sha(ids: &[u16]) -> String {
    sha(&ids
        .iter()
        .flat_map(|id| id.to_le_bytes())
        .collect::<Vec<_>>())
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn write(path: &Path, value: &Value) {
    let mut out = fs::File::create_new(path).unwrap();
    serde_json::to_writer_pretty(&mut out, value).unwrap();
    writeln!(out).unwrap();
}

// Retain the validated 4406 checks on all earlier emissions, special IDs,
// natural termination, and the position of each observed state boundary.
#[allow(dead_code)]
mod ordinary {
    include!("../../../codex-4406/panel/src/grade.rs");

    pub(super) fn capture(
        path: &Path,
        truth: &[Value],
        projection: &Value,
        cap: usize,
    ) -> (Value, Vec<Value>) {
        read_capture(path, truth, projection, cap)
    }

    pub(super) fn compare(emitted: &[u16], expected: &[u16], frozen: &[u16]) -> Value {
        measure(emitted, expected, frozen)
    }
}

fn distinguishing_prefix(emitted: &[u16], target: &[u16], opposite: &[u16]) -> Value {
    let offset = target
        .iter()
        .zip(opposite)
        .position(|(a, b)| a != b)
        .expect("opposite targets must differ at or before EOS");
    json!({
        "index":offset,
        "expected": target[offset],
        "opposite":opposite[offset],
        "observed":emitted.get(offset),
        "correct_through_index":emitted.starts_with(&target[..=offset])
    })
}

fn census(rows: &[Value]) -> Value {
    let mut by_cohort: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    for row in rows {
        by_cohort
            .entry(row["cohort"].as_str().unwrap())
            .or_default()
            .push(row);
    }
    Value::Object(
        by_cohort
            .into_iter()
            .map(|(cohort, items)| {
                let count = |key: &str| items.iter().filter(|r| r[key] == true).count();
                let mut first_errors = BTreeMap::new();
                let mut movement = BTreeMap::new();
                for row in &items {
                    let m = &row["measure"];
                    if let Some(index) = m["first_wrong"]["index"].as_u64() {
                        *first_errors.entry(index).or_insert(0usize) += 1;
                    }
                    *movement
                        .entry(m["first_wrong_movement"].as_str().unwrap())
                        .or_insert(0usize) += 1;
                }
                (
                    cohort.to_owned(),
                    json!({
                        "total":items.len(),"exact_through_eos":count("exact"),
                        "emission_changed_from_frozen":count("changed_from_frozen"),
                        "natural_eos":items.iter().filter(|r| r["stop"]=="eos").count(),
                        "first_wrong_zero_based":first_errors,"first_wrong_movement":movement
                    }),
                )
            })
            .collect(),
    )
}

fn paired(rows: &[Value], families: &[&str], expected_pairs: usize) -> Vec<Value> {
    let mut pairs = Vec::new();
    for row in rows.iter().filter(|row| {
        row["facts"] == "original" && families.contains(&row["family"].as_str().unwrap())
    }) {
        let mut partners = rows.iter().filter(|p| {
            p["facts"] == "swapped"
                && row["passage"] == p["passage"]
                && row["slot"] == p["slot"]
                && row["family"] == p["family"]
        });
        let partner = partners.next().expect("missing counterfactual");
        assert!(partners.next().is_none(), "duplicated counterfactual");
        assert_ne!(row["prefix_u16le_sha256"], partner["prefix_u16le_sha256"]);
        assert_eq!(row["target"], partner["opposite_target"]);
        assert_eq!(row["opposite_target"], partner["target"]);
        pairs.push(json!({
            "family":row["family"],"slot":row["slot"],"ids":[row["id"],partner["id"]],
            "first_discriminating_index":row["distinguishing"]["index"],
            "changed_emission":row["emitted"]!=partner["emitted"],
            "both_discriminating_prefixes":row["distinguishing"]["correct_through_index"]==true
                && partner["distinguishing"]["correct_through_index"]==true,
            "both_exact_through_eos":row["exact"]==true && partner["exact"]==true,
            "original_exact":row["exact"],"swapped_exact":partner["exact"],
            "original_first_wrong":row["measure"]["first_wrong"],
            "swapped_first_wrong":partner["measure"]["first_wrong"]
        }));
    }
    assert_eq!(pairs.len(), expected_pairs);
    pairs
}

pub struct Protocol<'a> {
    pub truth_schema: &'a str,
    pub grade_schema: &'a str,
    pub arms: [&'a str; 3],
    pub families: &'a [&'a str],
    pub rows: usize,
    pub pairs: usize,
}

pub fn run(packet: &Path, cap: usize, folders: [&Path; 3], output: &Path) {
    let protocol = Protocol {
        truth_schema: "uor-r4.4407-wording-fact-truth/1",
        grade_schema: "uor-r4.4407-wording-fact-grade/1",
        arms: ["frozen", "repeated", "diverse"],
        families: &["canonical", "held1", "held2"],
        rows: 64,
        pairs: 12,
    };
    evaluate(&protocol, packet, cap, folders, output);
}

pub fn evaluate(
    protocol: &Protocol<'_>,
    packet: &Path,
    cap: usize,
    folders: [&Path; 3],
    output: &Path,
) {
    let projection_bytes = fs::read(packet.join("projection.json")).unwrap();
    let projection = serde_json::from_slice(&projection_bytes).unwrap();
    let truth_path = packet.join("truth.json");
    let truth = read(&truth_path);
    assert_eq!(truth["projection_sha256"], sha(&projection_bytes));
    assert_eq!(truth["schema"], protocol.truth_schema);
    let refs = truth["rows"].as_array().unwrap();
    assert_eq!(refs.len(), protocol.rows);
    let captures = folders.map(|dir| ordinary::capture(dir, refs, &projection, cap));
    let mut arms = Vec::new();
    for (arm, (receipt, capture)) in protocol.arms.into_iter().zip(&captures) {
        let mut rows = Vec::new();
        for (i, (reference, observed)) in refs.iter().zip(capture).enumerate() {
            let target = ids(&reference["target"]);
            assert_eq!(target.last(), Some(&1));
            assert!(target[..target.len() - 1]
                .iter()
                .all(|id| (2..4096).contains(id)));
            let emitted = ids(&observed["emitted"]);
            let frozen = ids(&captures[0].1[i]["emitted"]);
            let mut row = reference.clone();
            row["emitted"] = json!(emitted);
            row["stop"] = observed["stop"].clone();
            row["exact"] = json!(emitted == target);
            row["changed_from_frozen"] = json!(emitted != frozen);
            row["measure"] = ordinary::compare(&emitted, &target, &frozen);
            if reference["cohort"] != "guard" {
                let opposite = ids(&reference["opposite_target"]);
                row["distinguishing"] = distinguishing_prefix(&emitted, &target, &opposite);
                row["follows_opposite_exactly"] = json!(emitted == opposite);
            }
            rows.push(row);
        }
        arms.push(
            json!({"arm":arm,"receipt":receipt,"by_cohort":census(&rows),
            "fact_pairs":paired(&rows, protocol.families, protocol.pairs),"rows":rows}),
        );
    }
    write(
        output,
        &json!({"schema":protocol.grade_schema,
        "projection_sha256":truth["projection_sha256"],"truth_sha256":sha(&fs::read(truth_path).unwrap()),
        "cap":cap,"arms":arms}),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shared_year_prefix_is_insufficient() {
        let a = [223, 19, 26, 27, 19, 1];
        let b = [223, 19, 26, 25, 21, 1];
        for (emitted, correct) in [
            (&a[..], true),
            (&b[..], false),
            (&a[..3], false),
            (&[9, 19, 26, 27][..], false),
        ] {
            let outcome = distinguishing_prefix(emitted, &a, &b);
            assert_eq!(outcome["index"], 3);
            assert_eq!(outcome["correct_through_index"], correct);
        }
    }
}
