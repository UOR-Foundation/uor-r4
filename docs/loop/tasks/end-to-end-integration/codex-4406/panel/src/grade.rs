use super::{ids, ids_sha, read, sha, write};
use serde_json::{json, Value};
use std::{fs, path::Path};

const ARMS: [&str; 3] = ["frozen", "aligned", "swapped"];
const ASSIGNMENTS: [&str; 2] = ["original", "exchanged"];
const COHORTS: [&str; 4] = ["fit", "paraphrase", "separate_passage", "guard"];

fn read_capture(
    folder: &Path,
    truth: &[Value],
    projection: &Value,
    cap: usize,
) -> (Value, Vec<Value>) {
    let manifest_bytes = fs::read(folder.join("manifest.json")).unwrap();
    let manifest: Value = serde_json::from_slice(&manifest_bytes).unwrap();
    assert_eq!(manifest["schema"], "uor-r4.butterfly-v4-chat/1");
    assert_eq!(manifest["tokenizer_sha256"], projection["tokenizer_sha256"]);
    assert_eq!(manifest["dialogue_protocol"], 2);
    assert_eq!(manifest["bos_id"], 0);
    assert_eq!(manifest["eos_id"], 1);
    assert_eq!(manifest["vocab_size"], 4096);
    let capture_bytes = fs::read(folder.join("capture.jsonl")).unwrap();
    let captured: Vec<Value> = std::str::from_utf8(&capture_bytes)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(captured.len(), truth.len());
    for (id, (row, reference)) in captured.iter().zip(truth).enumerate() {
        assert_eq!(row["id"], id);
        assert_eq!(reference["id"], id);
        assert_eq!(row["prefix_u16le_sha256"], reference["prefix_u16le_sha256"]);
        let emitted = ids(&row["emitted"]);
        assert!((1..=cap).contains(&emitted.len()));
        let content_count = emitted
            .iter()
            .take_while(|&&id| (2..4096).contains(&id))
            .count();
        let stop = match emitted.get(content_count) {
            None if emitted.len() == cap => "cap",
            Some(1) if emitted.len() == content_count + 1 => "eos",
            Some(0) if emitted.len() == content_count + 1 => "invalid_bos",
            _ => panic!("invalid emitted sequence for row {id}"),
        };
        assert_eq!(row["stop"], stop);
        let boundaries = row["state_boundaries"].as_array().unwrap();
        assert_eq!(boundaries.len(), content_count + 1);
        let prefix = ids(&projection["rows"][id]["prefix"]);
        assert_eq!(ids_sha(&prefix), reference["prefix_u16le_sha256"]);
        for (offset, boundary) in boundaries.iter().enumerate() {
            assert_eq!(boundary["tokens_seen"], prefix.len() + offset);
        }
    }
    let pins = json!({
        "checkpoint_sha256":manifest["checkpoint_sha256"],
        "manifest_sha256":sha(&manifest_bytes),
        "capture_sha256":sha(&capture_bytes)
    });
    (pins, captured)
}

fn first_wrong(emitted: &[u16], expected: &[u16]) -> Option<usize> {
    let shared = emitted
        .iter()
        .zip(expected)
        .take_while(|(a, b)| a == b)
        .count();
    (shared != emitted.len() || shared != expected.len()).then_some(shared)
}

fn measure(emitted: &[u16], expected: &[u16], baseline: &[u16]) -> Value {
    let wrong = first_wrong(emitted, expected);
    let baseline_wrong = first_wrong(baseline, expected);
    let movement = match (baseline_wrong, wrong) {
        (None, None) => "both_exact",
        (Some(_), None) => "repaired_to_exact",
        (None, Some(_)) => "regressed_from_exact",
        (Some(before), Some(after)) if after > before => "later",
        (Some(before), Some(after)) if after < before => "earlier",
        (Some(before), Some(after)) if baseline.get(before) != emitted.get(after) => {
            "same_index_changed_id"
        }
        _ => "unchanged_first_wrong",
    };
    let mismatch = |sequence: &[u16], offset: Option<usize>| {
        offset.map(|p| json!({"index":p,"expected":expected.get(p),"observed":sequence.get(p)}))
    };
    json!({
        "exact_through_eos":wrong.is_none(),
        "first_wrong":mismatch(emitted, wrong),
        "frozen_first_wrong":mismatch(baseline, baseline_wrong),
        "first_wrong_movement":movement
    })
}

pub fn run(packet: &Path, cap: usize, folders: [&Path; 3], output: &Path) {
    let projection_bytes = fs::read(packet.join("projection.json")).unwrap();
    let projection: Value = serde_json::from_slice(&projection_bytes).unwrap();
    let truth_path = packet.join("truth.json");
    let truth = read(&truth_path);
    assert_eq!(truth["projection_sha256"], sha(&projection_bytes));
    assert_eq!(truth["schema"], "uor-r4.4406-answer-fit-truth/1");
    let references = truth["rows"].as_array().unwrap();
    assert_eq!(references.len(), 72);
    assert_eq!(
        projection["rows"].as_array().unwrap().len(),
        references.len()
    );
    let captures = folders.map(|p| read_capture(p, references, &projection, cap));
    let mut rows = Vec::new();
    for arm in 0..ARMS.len() {
        for (reference, captured) in references.iter().zip(&captures[arm].1) {
            let id = captured["id"].as_u64().unwrap() as usize;
            let partner = &references[reference["partner_id"].as_u64().unwrap() as usize];
            assert_eq!(partner["partner_id"], id);
            assert_eq!(partner["cohort"], reference["cohort"]);
            assert_eq!(partner["pair"], reference["pair"]);
            assert_eq!(reference["original"], partner["exchanged"]);
            assert_ne!(reference["original"], reference["exchanged"]);
            let emitted = ids(&captured["emitted"]);
            let baseline = ids(&captures[0].1[id]["emitted"]);
            let mut assignment = json!({});
            for key in ASSIGNMENTS {
                let expected = ids(&reference[key]);
                assert!(expected.len() >= 2 && expected.last() == Some(&1));
                assert!(expected[..expected.len() - 1]
                    .iter()
                    .all(|id| (2..4096).contains(id)));
                assignment[key] = measure(&emitted, &expected, &baseline);
            }
            rows.push(json!({
                "arm":ARMS[arm],"cohort":reference["cohort"],"id":id,"pair":reference["pair"],
                "partner_id":reference["partner_id"],"stop":captured["stop"],
                "emitted":emitted,"response_bytes":captured["response_bytes"],"target_original":reference["original"],
                "target_exchanged":reference["exchanged"],"emission_changed_from_frozen":emitted != baseline,
                "assignments":assignment
            }));
        }
    }

    let mut pairs = Vec::new();
    let mut summaries = Vec::new();
    for (arm, arm_rows) in rows.chunks_exact(references.len()).enumerate() {
        for (cohort, census) in COHORTS.into_iter().zip([4, 4, 32, 32]) {
            let included: Vec<_> = arm_rows
                .iter()
                .filter(|row| row["cohort"] == cohort)
                .collect();
            assert_eq!(included.len(), census);
            let is_exact =
                |row: &Value, key: &str| row["assignments"][key]["exact_through_eos"] == true;
            let new_pairs: Vec<_> = included.iter().filter_map(|&row| {
                let id = row["id"].as_u64().unwrap();
                let partner_id = row["partner_id"].as_u64().unwrap();
                if id > partner_id { return None; }
                let partner = &arm_rows[partner_id as usize];
                Some(json!({
                    "arm":ARMS[arm],"cohort":cohort,"pair":row["pair"],"ids":[id,partner_id],
                    "original_exact_through_eos":is_exact(row,"original") && is_exact(partner,"original"),
                    "exchanged_exact_through_eos":is_exact(row,"exchanged") && is_exact(partner,"exchanged")
                }))
            }).collect();
            assert_eq!(new_pairs.len(), census / 2);
            for key in ASSIGNMENTS {
                let mut movement = std::collections::BTreeMap::<&str, usize>::new();
                for row in &included {
                    let bucket = row["assignments"][key]["first_wrong_movement"]
                        .as_str()
                        .unwrap();
                    *movement.entry(bucket).or_default() += 1;
                }
                let pairs_key = format!("{key}_exact_through_eos");
                summaries.push(json!({
                    "arm":ARMS[arm],"cohort":cohort,"assignment":key,
                    "replies":included.len(),"pairs":new_pairs.len(),
                    "natural_eos":included.iter().filter(|row| row["stop"] == "eos").count(),
                    "exact_replies_through_eos":included.iter().filter(|row| is_exact(row,key)).count(),
                    "exact_pairs_through_eos":new_pairs.iter().filter(|pair| pair[&pairs_key] == true).count(),
                    "emission_changed_from_frozen":included.iter().filter(|row| row["emission_changed_from_frozen"] == true).count(),
                    "first_wrong_movement":movement
                }));
            }
            pairs.extend(new_pairs);
        }
    }
    write(
        output,
        &json!({
            "schema":"uor-r4.4406-answer-fit-grade/1","cap":cap,
            "projection_sha256":sha(&projection_bytes),"truth_sha256":sha(&fs::read(truth_path).unwrap()),
            "frozen":captures[0].0,"aligned":captures[1].0,"swapped":captures[2].0,
            "summaries":summaries,"pairs":pairs,"rows":rows
        }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_stop_and_first_wrong_movement() {
        let target = [42, 43, 1];
        assert_eq!(
            measure(&target, &target, &[42, 0])["first_wrong_movement"],
            "repaired_to_exact"
        );
        assert_eq!(
            measure(&[42, 43], &target, &[42, 1])["first_wrong_movement"],
            "later"
        );
        assert_eq!(
            measure(&[42, 43], &target, &[42, 1])["first_wrong"],
            json!({"index":2,"expected":1,"observed":null})
        );
        assert_eq!(
            measure(&[45, 1], &target, &[46, 1])["first_wrong_movement"],
            "same_index_changed_id"
        );
        assert_eq!(
            measure(&[1], &target, &target)["first_wrong_movement"],
            "regressed_from_exact"
        );
    }
}
