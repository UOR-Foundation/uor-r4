use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, ops::Range, path::Path};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

fn hash(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn ids_hash(ids: &[u32]) -> String {
    hash(
        &ids.iter()
            .flat_map(|&id| u16::try_from(id).unwrap().to_le_bytes())
            .collect::<Vec<_>>(),
    )
}

fn records(path: &Path) -> Vec<Value> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn range(range: &Range<usize>) -> [usize; 2] {
    [range.start, range.end]
}

fn binding(prefix: &str, message: &str, raw: &Range<usize>) -> Value {
    json!({"prefix_sha256":prefix, "first_user_sha256": message, "raw_bytes":range(raw)})
}

fn authority_pin(prefix: &str, message: &str, raw: &Range<usize>) -> String {
    hash(
        format!(
            "uor-r4.v3-source-authority/1\n{prefix}\n{message}\n{}\n{}\n",
            raw.start, raw.end
        )
        .as_bytes(),
    )
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    assert_eq!(args.len(), 3, "usage: RELEASE_ROOT TRAIN_ROOT NEW_OUTPUT");
    let release_root = Path::new(&args[0]);
    let train_root = Path::new(&args[1]);
    let output = Path::new(&args[2]);
    fs::create_dir(output).unwrap();
    let inputs = release_root.join("inputs");
    let tape = records(&inputs.join("train.jsonl"));
    let roles = records(&inputs.join("role-and-source.jsonl"));
    let receipts = records(&inputs.join("source-row-receipts.jsonl"));
    let provenance = records(&release_root.join("output/provenance.jsonl"));
    let bytes = fs::read(inputs.join("tokenizer.json")).unwrap();
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).unwrap();
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer).unwrap();
    let encoder = protocol.bind(&tokenizer).unwrap();
    let mut index = fs::File::create(output.join("cases.jsonl")).unwrap();
    assert_eq!(
        (tape.len(), roles.len(), receipts.len(), provenance.len()),
        (178, 178, 178, 178)
    );
    for (((entry, role), receipt), source) in
        tape.iter().zip(&roles).zip(&receipts).zip(&provenance)
    {
        let id = entry["id"].as_u64().unwrap();
        for key in ["id", "pair", "side"] {
            assert_eq!(entry[key], role[key]);
            assert_eq!(entry[key], receipt[key]);
            assert_eq!(entry[key], source[key]);
        }
        let rowdir = output.join(format!("{id:04}"));
        fs::create_dir(&rowdir).unwrap();
        let messages_file = format!("{id:04}.messages.json");
        let archived_messages =
            fs::read(train_root.join("zero/cold").join(&messages_file)).unwrap();
        assert_eq!(
            archived_messages,
            fs::read(train_root.join("paired/cold").join(messages_file)).unwrap()
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&archived_messages).unwrap(),
            role["role_messages"]
        );
        fs::write(rowdir.join("messages.json"), &archived_messages).unwrap();
        let messages: Vec<_> = role["role_messages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| Message {
                role: value["role"].as_str().unwrap(),
                content: value["content"].as_str().unwrap(),
            })
            .collect();
        assert_eq!(messages[0].role, "user");
        let first = messages[0].content;
        let first_hash = hash(first.as_bytes());
        let opening = encoder.encode_single_user_opening(first).unwrap();
        let user = opening.user_range();
        let prompt = encoder.encode_assistant_prefix(&messages).tokens;
        assert_eq!(entry["prefix"], json!(prompt));
        let prefix_hash = ids_hash(&prompt);
        assert_eq!(source["causal_prefix_sha256"], prefix_hash.as_str());
        assert_eq!(&opening.tokens()[..user.end], &prompt[..user.end]);
        let user_ids = &prompt[user.clone()];
        let lengths: Vec<_> = user_ids
            .iter()
            .scan(0, |offset, &id| {
                let start = *offset;
                *offset += tokenizer.decode_bytes(&[id]).len();
                Some(start..*offset)
            })
            .collect();
        let trim_start = first.len() - first.trim_start().len();
        let raw_offset = |offset: usize| (offset + trim_start).checked_sub(1);
        let original_bounds = |start: usize, end: usize| -> Option<Range<usize>> {
            let range = raw_offset(lengths[start].start)?..raw_offset(lengths[end - 1].end)?;
            first.get(range.clone())?;
            Some(range)
        };
        let passage_hash = receipt["passage_sha256"].as_str().unwrap();
        let delimiters: Vec<_> = first
            .match_indices("\n\n")
            .map(|(offset, _)| offset)
            .collect();
        let passages: Vec<_> = delimiters
            .iter()
            .flat_map(|&left| delimiters.iter().map(move |&right| (left + 2, right)))
            .filter(|&(left, right)| {
                first
                    .get(left..right)
                    .is_some_and(|s| hash(s.as_bytes()) == passage_hash)
            })
            .collect();
        assert_eq!(passages.len(), 1);
        let base = passages[0].0;
        let start = base + receipt["support_byte_start"].as_u64().unwrap() as usize;
        let raw = start..start + receipt["support_byte_length"].as_u64().unwrap() as usize;
        assert_eq!(
            hash(first[raw.clone()].as_bytes()),
            receipt["source_target_sha256"].as_str().unwrap()
        );
        let true_binding = binding(&prefix_hash, &first_hash, &raw);
        let true_pin = authority_pin(&prefix_hash, &first_hash, &raw);
        let first_source_index = lengths
            .iter()
            .position(|len| raw_offset(len.end).is_some_and(|end| end > raw.start))
            .unwrap();
        let first_source_id = user_ids[first_source_index];
        let source_ids = source["source_range"].as_array().map(|bounds| {
            let start = bounds[0].as_u64().unwrap() as usize;
            let end = bounds[1].as_u64().unwrap() as usize;
            &prompt[start..end]
        });
        let alternate = source_ids.and_then(|ids| {
            user_ids
                .windows(ids.len())
                .enumerate()
                .filter(|(_, window)| *window == ids)
                .find_map(|(i, _)| {
                    original_bounds(i, i + ids.len())
                        .filter(|span| span.end <= raw.start || span.start >= raw.end)
                        .map(|span| (i, span))
                })
        });
        let identical_ids = alternate.is_some();
        let mismatch_choice = alternate
            .or_else(|| {
                user_ids
                    .iter()
                    .enumerate()
                    .filter(|&(i, &token)| i != first_source_index && token == first_source_id)
                    .find_map(|(i, _)| original_bounds(i, i + 1).map(|span| (i, span)))
            })
            .or_else(|| {
                (first_source_index + 1..=user_ids.len()).find_map(|end| {
                    original_bounds(first_source_index, end)
                        .filter(|span| *span != raw)
                        .map(|span| (first_source_index, span))
                })
            })
            .unwrap();
        let (mismatch_index, mismatch) = mismatch_choice;
        let true_emitted_first = source["emitted_ids"]
            .as_array()
            .and_then(|ids| ids.first())
            .and_then(Value::as_u64);
        let mut wrong = None;
        for (i, &id) in user_ids.iter().enumerate() {
            let Some(span) = original_bounds(i, i + 1) else {
                continue;
            };
            let text = &first[span.clone()];
            if span.start < passages[0].0
                || span.end > passages[0].1
                || span.end > raw.start && span.start < raw.end
                || id <= 1
                || id == first_source_id
                || Some(u64::from(id)) == true_emitted_first
                || text.trim().is_empty()
                || tokenizer.decode_bytes(&[id]) != format!(" {}", text.trim()).as_bytes()
            {
                continue;
            }
            wrong = Some((i, id, span));
            break;
        }
        let (wrong_index, wrong_id, wrong) = wrong.unwrap();
        let wrong_binding = binding(&prefix_hash, &first_hash, &wrong);
        let wrong_pin = authority_pin(&prefix_hash, &first_hash, &wrong);
        for (name, spec) in [
            (
                "true",
                json!({"authority":true_binding,"claim":true_binding}),
            ),
            ("missing", json!({"authority":null,"claim":null})),
            (
                "mismatch",
                json!({"authority":true_binding,"claim":binding(&prefix_hash,&first_hash,&mismatch)}),
            ),
            (
                "coherent_wrong",
                json!({"authority":wrong_binding,"claim":wrong_binding}),
            ),
        ] {
            fs::write(
                rowdir.join(format!("{name}.json")),
                serde_json::to_vec(&spec).unwrap(),
            )
            .unwrap();
        }
        writeln!(index,"{}", json!({
            "id":id,"pair":entry["pair"],"side":entry["side"],
            "prefix_sha256":prefix_hash,"first_user_sha256":first_hash,
            "messages_sha256":hash(&archived_messages), "user_tokens":range(&user),
            "first_user_bytes":first.len(),"passage_bytes":[base, passages[0].1],
            "expected":entry["expected"],
            "true":{"pin":true_pin,"raw_bytes":range(&raw),"route":source["route"],
                "source_range":source["source_range"],"emitted_ids":source["emitted_ids"],
                "release_prefix_length":source["release_prefix_length"]},
            "mismatch":{"pin":true_pin,"raw_bytes":range(&mismatch),"matches_source_id":first_source_id,
                "token_index":user.start+mismatch_index, "identical_full_source_ids":identical_ids, "distinct_token_occurrence":mismatch_index!=first_source_index},
            "coherent_wrong":{"pin":wrong_pin,"raw_bytes":range(&wrong),"source_range":[user.start+wrong_index,user.start+wrong_index+1],
                "emitted_ids":[wrong_id], "source_sha256":hash(first[wrong].as_bytes())},
            "missing":{"pin":true_pin}
        })).unwrap();
    }
}
