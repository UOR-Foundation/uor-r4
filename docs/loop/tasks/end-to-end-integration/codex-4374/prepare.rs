use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const TOKENIZER_HASH: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

const FACTS: [(&str, &str); 4] = [
    (
        "The copper bell hangs above the green gate.",
        "An oak bench faces the gate.",
    ),
    (
        "The spare compass rests inside the blue chest.",
        "A wool blanket covers the chest.",
    ),
    (
        "The glass jar stands beside the stone basin.",
        "Fresh mint grows behind the basin.",
    ),
    (
        "The wooden ladder leans against the west wall.",
        "Three lanterns light the wall.",
    ),
];

const INSTRUCTIONS: [(&str, &str, &str); 2] = [
    (
        "log",
        "Copy the first sentence and end your reply.",
        "Copy the first sentence and then copy the second sentence.",
    ),
    (
        "record",
        "Quote sentence one and finish there.",
        "Quote sentence one and follow it with a quote of sentence two.",
    ),
];

fn hash(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn ids_hash(ids: &[u32]) -> String {
    let bytes: Vec<_> = ids
        .iter()
        .flat_map(|&id| u16::try_from(id).unwrap().to_le_bytes())
        .collect();
    hash(&bytes)
}

fn write_line(output: &mut impl Write, value: &Value) {
    serde_json::to_writer(&mut *output, value).unwrap();
    writeln!(output).unwrap();
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    assert_eq!(args.len(), 2, "usage: TOKENIZER NEW_OUTPUT");
    let bytes = fs::read(&args[0]).unwrap();
    assert_eq!(hash(&bytes), TOKENIZER_HASH);
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).unwrap();
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer).unwrap();
    assert_eq!((protocol.bos_id, protocol.eos_id), (0, 1));
    let encoder = protocol.bind(&tokenizer).unwrap();

    let output = Path::new(&args[1]);
    fs::create_dir(output).unwrap();
    let mut cases = BufWriter::new(File::create(output.join("cases.jsonl")).unwrap());
    let mut pairs = BufWriter::new(File::create(output.join("pairs.jsonl")).unwrap());

    for (fact_index, (first, second)) in FACTS.into_iter().enumerate() {
        for (wording_index, (family, stop, continue_)) in INSTRUCTIONS.into_iter().enumerate() {
            let pair = fact_index * INSTRUCTIONS.len() + wording_index + 1;
            let heading = match family {
                "log" => "Log entries: ",
                "record" => "Record sentences: ",
                _ => unreachable!(),
            };
            let start = heading.len();
            let end = start + first.len();
            let raw_bytes = [start, end];
            let expanded = format!("{first} {second}");
            let mut rows = Vec::new();
            let mut common_emission: Option<Vec<u32>> = None;

            for (index, (condition, instruction, answer)) in [
                ("stop", stop, first),
                ("continue", continue_, expanded.as_str()),
            ]
            .into_iter()
            .enumerate()
            {
                let id = (pair - 1) * 2 + index + 1;
                let content = format!("{heading}{first} {second}\n\n{instruction}");
                assert_eq!(&content[start..end], first);

                let user = Message {
                    role: "user",
                    content: &content,
                };
                let prompt_ids = encoder.encode_assistant_prefix(&[user]).tokens;
                let opening = encoder.encode_single_user_opening(&content).unwrap();
                assert_eq!(opening.tokens(), prompt_ids);
                let user_range = opening.user_range();
                let rendered = tokenizer.decode_bytes(&prompt_ids[user_range.clone()]);
                assert_eq!(rendered, format!(" {content}").as_bytes());
                assert_eq!(&rendered[start..end + 1], format!(" {first}").as_bytes());

                // Find both source boundaries in the original user token stream.
                let mut boundaries = vec![0];
                for &token in &prompt_ids[user_range.clone()] {
                    boundaries
                        .push(boundaries.last().unwrap() + tokenizer.decode_bytes(&[token]).len());
                }
                let source_start = user_range.start + boundaries.binary_search(&start).unwrap();
                let source_end = user_range.start + boundaries.binary_search(&(end + 1)).unwrap();
                let emitted_ids = &prompt_ids[source_start..source_end];
                if let Some(previous) = &common_emission {
                    assert_eq!(previous.as_slice(), emitted_ids);
                } else {
                    common_emission = Some(emitted_ids.to_vec());
                }

                // Encode the full authored reference separately from the source range.
                let reference = encoder.encode_document(&[
                    user,
                    Message {
                        role: "assistant",
                        content: answer,
                    },
                ]);
                assert_eq!(reference.special_token_occurrences, 0);
                assert_eq!(&reference.tokens[..prompt_ids.len()], prompt_ids);
                let first_response = reference
                    .response_mask
                    .iter()
                    .position(|&bit| bit == 1)
                    .unwrap();
                assert_eq!(first_response, prompt_ids.len());
                let expected_ids = &reference.tokens[first_response..];
                assert_eq!(expected_ids.last(), Some(&protocol.eos_id));
                assert!(expected_ids[..expected_ids.len() - 1]
                    .iter()
                    .all(|&token| token != protocol.bos_id && token != protocol.eos_id));
                assert_eq!(
                    tokenizer.decode_bytes(&expected_ids[..expected_ids.len() - 1]),
                    format!(" {answer}").as_bytes()
                );
                let suffix = expected_ids.strip_prefix(emitted_ids).unwrap();
                assert_eq!(suffix[0] == protocol.eos_id, condition == "stop");
                assert_eq!(suffix.len() == 1, condition == "stop");

                let messages = json!([{"role":"user","content":content}]);
                let prefix_sha256 = ids_hash(&prompt_ids);
                let first_user_sha256 = hash(content.as_bytes());
                let claim_pin = hash(format!(
                    "uor-r4.v3-source-authority/1\n{prefix_sha256}\n{first_user_sha256}\n{start}\n{end}\n"
                ).as_bytes());
                let binding = json!({
                    "prefix_sha256":prefix_sha256, "first_user_sha256":first_user_sha256,
                    "raw_bytes":raw_bytes
                });
                let claim = json!({"authority":binding,"claim":binding});
                let row_dir = output.join(format!("{id:04}"));
                fs::create_dir(&row_dir).unwrap();
                let messages_bytes = serde_json::to_vec(&messages).unwrap();
                fs::write(row_dir.join("messages.json"), &messages_bytes).unwrap();
                fs::write(
                    row_dir.join("true.json"),
                    serde_json::to_vec(&claim).unwrap(),
                )
                .unwrap();

                let release_prefix = [prompt_ids.as_slice(), emitted_ids].concat();
                write_line(
                    &mut cases,
                    &json!({
                        "id":id, "pair":pair, "condition":condition,
                        "fact":fact_index + 1, "family":family, "first_span":first, "second_span":second,
                        "instruction":instruction, "expected_reply":answer,
                        "messages":messages, "messages_sha256":hash(&messages_bytes),
                        "claim":claim, "claim_pin":claim_pin, "raw_bytes":raw_bytes,
                        "source_range":[source_start,source_end], "route":"direct",
                        "prompt_ids":prompt_ids, "emitted_ids":emitted_ids, "expected_ids":expected_ids,
                        "release_prefix_sha256":ids_hash(&release_prefix), "expected_release_id":suffix[0]
                    }),
                );
                rows.push(json!({"prefix":release_prefix, "expected":suffix}));
            }
            assert_ne!(rows[0]["expected"][0], rows[1]["expected"][0]);
            write_line(&mut pairs, &json!({"pair_id":pair,"a":rows[0],"b":rows[1]}));
        }
    }
    cases.flush().unwrap();
    pairs.flush().unwrap();
}
