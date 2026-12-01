use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs, io::Write, path::Path};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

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

fn ids(value: &Value) -> Vec<u16> {
    serde_json::from_value(value.clone()).unwrap()
}

fn write(path: &Path, value: &Value) {
    let mut f = fs::File::create_new(path).unwrap();
    serde_json::to_writer_pretty(&mut f, value).unwrap();
    writeln!(f).unwrap();
}

fn jsonl(path: &Path, rows: &[Value]) {
    let mut f = fs::File::create_new(path).unwrap();
    for row in rows {
        serde_json::to_writer(&mut f, row).unwrap();
        writeln!(f).unwrap();
    }
}

fn prepare(previous: &Path, destination: &Path, wording: &Path) {
    let go = read(&previous.join("go-v1/GO.json"));
    let pinned = |key: &str| {
        let pin = &go["pins"][key];
        let bytes = fs::read(pin["path"].as_str().unwrap()).unwrap();
        assert_eq!(sha(&bytes), pin["sha256"]);
        bytes
    };
    let tokenizer_bytes = pinned("tokenizer");
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes).unwrap();
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer).unwrap();
    let encoder = protocol.bind(&tokenizer).unwrap();
    let source_projection_bytes = pinned("primary_projection");
    let source_projection: Value = serde_json::from_slice(&source_projection_bytes).unwrap();
    let source_truth: Value = serde_json::from_slice(&pinned("primary_truth")).unwrap();
    assert_eq!(
        source_projection["schema"],
        "uor-r4.4402-natural-prefixes/1"
    );
    assert_eq!(source_truth["schema"], "uor-r4.4402-natural-truth/1");
    assert_eq!(source_projection["tokenizer_sha256"], sha(&tokenizer_bytes));
    assert_eq!(
        source_truth["projection_sha256"],
        sha(&source_projection_bytes)
    );
    let originals = source_projection["rows"].as_array().unwrap();
    let references = source_truth["rows"].as_array().unwrap();
    assert_eq!((originals.len(), references.len()), (128, 128));
    let mut eligible = Vec::new();
    for (id, (prompt, truth)) in originals.iter().zip(references).enumerate() {
        assert_eq!(prompt["id"], id);
        assert_eq!(truth["id"], id);
        let partner = &references[truth["partner_id"].as_u64().unwrap() as usize];
        assert_eq!(partner["partner_id"], id);
        assert_eq!(partner["pair"], truth["pair"]);
        assert_eq!(partner["original"], truth["exchanged"]);
        assert_ne!(truth["original"], truth["exchanged"]);
        for key in ["original", "exchanged"] {
            let target = ids(&truth[key]);
            assert_eq!(target.last(), Some(&1));
            assert!(target[..target.len() - 1]
                .iter()
                .all(|id| (2..4096).contains(id)));
        }
        assert_eq!(
            truth["prefix_u16le_sha256"],
            ids_sha(&ids(&prompt["prefix"]))
        );
        if truth["cohort"] == "fit"
            && truth["domain"] == "squad"
            && ["original", "exchanged"]
                .iter()
                .all(|key| (2..=8).contains(&truth[key].as_array().unwrap().len()))
        {
            eligible.push(id);
        }
    }
    assert_eq!(eligible[..4], [4, 5, 8, 9]);
    let chosen = &eligible[..4];
    let mut blind = Vec::new();
    let mut seen = BTreeMap::new();
    let mut labels = [Vec::new(), Vec::new()];
    for &source_id in chosen {
        let prompt = ids(&originals[source_id]["prefix"]);
        for (arm, key) in ["original", "exchanged"].into_iter().enumerate() {
            let target = ids(&references[source_id][key]);
            for (offset, &next) in target.iter().enumerate() {
                let mut prefix = prompt.clone();
                prefix.extend_from_slice(&target[..offset]);
                let id = *seen.entry(prefix.clone()).or_insert_with(|| {
                    let id = blind.len();
                    blind.push(json!({"id": id, "prefix": prefix}));
                    id
                });
                labels[arm].push(json!({"id": id, "target": next}));
            }
        }
    }
    assert_eq!(
        [blind.len(), labels[0].len(), labels[1].len()],
        [40, 22, 22]
    );
    let histograms = labels.each_ref().map(|arm| {
        let mut counts = BTreeMap::new();
        for event in arm {
            *counts.entry(event["target"].as_u64().unwrap()).or_insert(0) += 1;
        }
        assert_eq!(counts.get(&1), Some(&4));
        counts
    });
    assert_eq!(histograms[0], histograms[1]);
    if wording == Path::new("-") {
        fs::create_dir(destination).unwrap();
        jsonl(&destination.join("blind.jsonl"), &blind);
        jsonl(&destination.join("aligned.jsonl"), &labels[0]);
        jsonl(&destination.join("swapped.jsonl"), &labels[1]);
        return;
    }
    let paraphrases = read(wording);
    let mut evaluation = Vec::new();
    let mut truth_rows = Vec::new();
    let mut review = Vec::new();
    for (cohort, roster) in [
        ("fit", chosen.to_vec()),
        ("paraphrase", chosen.to_vec()),
        ("separate_passage", (64..96).collect()),
        ("guard", (96..128).collect()),
    ] {
        let start = evaluation.len();
        for (index, source_id) in roster.into_iter().enumerate() {
            let mut prompt = originals[source_id].clone();
            let id = start + index;
            prompt["id"] = json!(id);
            let turns = prompt["messages"].as_array_mut().unwrap();
            if cohort == "paraphrase" {
                assert_eq!(turns.len(), 1);
                let source = &paraphrases[source_id.to_string()];
                let old_question = source["old"].as_str().unwrap();
                let new_question = source["new"].as_str().unwrap();
                assert_ne!(old_question, new_question);
                let content = turns[0]["content"].as_str().unwrap();
                let passage = content.strip_suffix(old_question).unwrap();
                assert!(passage.ends_with(". "));
                let without_space = passage.trim_end();
                assert_eq!(
                    sha(without_space.as_bytes()),
                    references[source_id]["passage_sha256"]
                );
                let mut answers = Vec::new();
                for key in ["original", "exchanged"] {
                    let answer = ids(&references[source_id][key]);
                    let answer = tokenizer.decode(
                        &answer[..answer.len() - 1]
                            .iter()
                            .copied()
                            .map(u32::from)
                            .collect::<Vec<_>>(),
                    );
                    let answer = answer.trim();
                    assert!(passage.contains(answer));
                    assert!(!new_question.to_lowercase().contains(&answer.to_lowercase()));
                    answers.push(answer.to_owned());
                }
                review.push(json!({"source_id":source_id,"passage":without_space,"original_question":old_question,"paraphrase":new_question,"answer":answers[0],"swapped_answer":answers[1]}));
                turns[0]["content"] = json!(format!("{passage}{new_question}"));
            }
            let messages: Vec<_> = turns
                .iter()
                .map(|turn| Message {
                    role: turn["role"].as_str().unwrap(),
                    content: turn["content"].as_str().unwrap(),
                })
                .collect();
            let encoded = encoder.encode_assistant_prefix(&messages);
            assert_eq!(encoded.emitted_turns, turns.len());
            assert_eq!(encoded.special_token_occurrences, 0);
            let prefix: Vec<u16> = encoded
                .tokens
                .into_iter()
                .map(|id| u16::try_from(id).unwrap())
                .collect();
            if cohort == "paraphrase" {
                assert_ne!(prefix, ids(&prompt["prefix"]));
                assert!(!originals
                    .iter()
                    .any(|other| ids(&other["prefix"]) == prefix));
            } else {
                assert_eq!(prefix, ids(&prompt["prefix"]));
            }
            prompt["prefix"] = json!(prefix);
            let truth = &references[source_id];
            assert_eq!(
                truth["partner_id"],
                if index % 2 == 0 {
                    source_id + 1
                } else {
                    source_id - 1
                }
            );
            if cohort == "separate_passage" {
                assert!(chosen
                    .iter()
                    .all(|fit| references[*fit]["passage_sha256"] != truth["passage_sha256"]));
            }
            truth_rows.push(json!({
                "id":id,"cohort":cohort,"source_id":source_id,"pair":truth["pair"],
                "partner_id":start+(index^1),"prefix_u16le_sha256":ids_sha(&prefix),
                "original":truth["original"],"exchanged":truth["exchanged"]
            }));
            evaluation.push(prompt);
        }
    }
    assert_eq!(evaluation.len(), 72);
    fs::create_dir(destination).unwrap();
    let projection = destination.join("projection.json");
    write(
        &projection,
        &json!({"schema":"uor-r4.4402-natural-prefixes/1","tokenizer_sha256":sha(&tokenizer_bytes),"rows":evaluation}),
    );
    write(
        &destination.join("truth.json"),
        &json!({"schema":"uor-r4.4406-answer-fit-truth/1","projection_sha256":sha(&fs::read(projection).unwrap()),"rows":truth_rows}),
    );
    write(&destination.join("wording-review.json"), &json!(review));
}

mod grade;
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [mode, previous, destination, wording] if mode == "prepare" => prepare(
            Path::new(previous),
            Path::new(destination),
            Path::new(wording),
        ),
        [mode, packet, cap, frozen, aligned, swapped, output] if mode == "grade" => grade::run(
            Path::new(packet),
            cap.parse().unwrap(),
            [Path::new(frozen), Path::new(aligned), Path::new(swapped)],
            Path::new(output),
        ),
        _ => panic!("prepare PREVIOUS DESTINATION WORDING_OR_DASH"),
    }
}
