use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fs,
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_tokenizer::{
    ByteBpeTokenizer,
    dialogue::{DialogueProtocol, Message},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const SOURCES: [(usize, &str); 12] = [
    (2, "Early that evening she wrote"),
    (4, "In 1910, Foster wrested"),
    (6, "It uses the standard principles"),
    (10, "Its sequel, Crusade"),
    (12, "Most of the members were attending"),
    (14, "Nation didn't write any episodes"),
    (16, "In 1986, the Jim Thorpe Association"),
    (18, "When Cave was 9"),
    (52, "Her dramatic death became"),
    (54, "Chrissie Hynde of the Pretenders"),
    (56, "She released a disco album"),
    (60, "The album was released worldwide"),
];
const FIT_COMMANDS: [(&str, &str); 2] = [("Use", "Ignore"), ("Select", "Reject")];
const RESERVED_COMMANDS: [(&str, &str); 2] = [("Choose", "Skip"), ("Accept", "Discard")];

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn token_hash(ids: &[u32]) -> Result<String> {
    let mut bytes = Vec::with_capacity(2 * ids.len());
    for &id in ids {
        bytes.extend(u16::try_from(id)?.to_le_bytes());
    }
    Ok(hash(&bytes))
}

fn sorted(ids: &[u32]) -> Vec<u32> {
    let mut all = ids.to_vec();
    all.sort_unstable();
    all
}

fn ids(value: &Value) -> Result<Vec<u32>> {
    Ok(serde_json::from_value(value.clone())?)
}

fn string(value: &Value) -> Result<&str> {
    value.as_str().ok_or_else(|| "expected text".into())
}

fn array(value: &Value) -> Result<&[Value]> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| "expected array".into())
}

fn history(messages: &[Value]) -> Result<Vec<Message<'_>>> {
    messages
        .iter()
        .map(|m| {
            Ok(Message {
                role: string(&m["role"])?,
                content: string(&m["content"])?,
            })
        })
        .collect()
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [previous, tokenizer, original, output] = args.as_slice() else {
        return Err("expected prior cases, tokenizer, official QuAC TRAIN and new output".into());
    };
    let previous_bytes = fs::read(previous)?;
    let tokenizer_bytes = fs::read(tokenizer)?;
    let original_bytes = fs::read(original)?;
    let rows = std::str::from_utf8(&previous_bytes)?
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let quac: Value = serde_json::from_slice(&original_bytes)?;
    let tok =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes).ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tok)?;
    let encoder = protocol.bind(&tok)?;
    let output = Path::new(output);
    fs::create_dir(output)?;
    let cases = output.join("cases");
    fs::create_dir(&cases)?;
    let mut flat = BufWriter::new(fs::File::create(cases.join("cases.jsonl"))?);
    let mut device = BufWriter::new(fs::File::create(cases.join("pairs.jsonl"))?);
    let mut early = BufWriter::new(fs::File::create(cases.join("early-pairs.jsonl"))?);
    let mut proofs = Vec::new();
    let mut pair = 0;

    for (prior_id, anchor) in SOURCES {
        let original_row = rows
            .iter()
            .find(|row| row["id"] == prior_id)
            .ok_or("prior id")?;
        assert_eq!(original_row["condition"], "continue");
        let (split, commands) = match string(&original_row["split"])? {
            "train" => ("train", FIT_COMMANDS),
            "reserved_from_public_train" => ("reserve", RESERVED_COMMANDS),
            _ => return Err("unexpected upstream split".into()),
        };
        let article = array(&quac["data"])?
            .iter()
            .find(|a| {
                a["title"] == original_row["original_article"]
                    && a["paragraphs"].as_array().is_some_and(|paragraphs| {
                        paragraphs
                            .iter()
                            .any(|p| p["id"] == original_row["original_dialogue_id"])
                    })
            })
            .ok_or("original source article")?;
        let paragraph = array(&article["paragraphs"])?
            .iter()
            .find(|p| p["id"] == original_row["original_dialogue_id"])
            .ok_or("original dialogue")?;
        let turns = array(&paragraph["qas"])?;
        let source_body = string(&paragraph["context"])?
            .strip_suffix(" CANNOTANSWER")
            .ok_or("section sentinel")?;
        let mut messages = array(&original_row["messages"])?.to_vec();
        let genuine = messages.len() / 2;
        assert!(genuine >= 1);
        assert_eq!(messages.len(), genuine * 2 + 1);
        assert_eq!(original_row["original_turn_one_based"], genuine + 1);
        assert_eq!(turns[genuine]["id"], original_row["original_turn_id"]);
        assert_eq!(turns[genuine]["question"], original_row["instruction"]);
        assert_eq!(
            turns[genuine]["orig_answer"]["text"],
            original_row["expected_reply"]
        );
        let first = format!(
            "{}\n{}\n\n{}\n\n{}\n\n{}",
            string(&article["title"])?,
            string(&article["section_title"])?,
            string(&article["background"])?,
            source_body,
            string(&turns[0]["question"])?
        );
        assert_eq!(messages[0], json!({"role":"user", "content":first}));
        for (i, turn) in turns.iter().take(genuine).enumerate() {
            if i != 0 {
                assert_eq!(
                    messages[2 * i],
                    json!({"role":"user", "content":turn["question"]})
                );
            }
            assert_eq!(
                messages[2 * i + 1],
                json!({"role":"assistant", "content":turn["orig_answer"]["text"]})
            );
        }
        assert_eq!(
            messages.last().ok_or("last message")?,
            &json!({"role":"user","content":original_row["instruction"]})
        );
        let user = encoder
            .encode_single_user_opening(&first)
            .ok_or("first-user opening")?;
        let first_hash = hash(first.as_bytes());
        let first_span = string(&original_row["first_span"])?;
        let reply = string(&original_row["expected_reply"])?;
        let second_sentence = reply
            .strip_prefix(first_span)
            .and_then(|s| s.strip_prefix(' '))
            .ok_or("consecutive sentences")?;
        assert!(first_span.starts_with(anchor) && first_span.ends_with('.'));
        assert_eq!(first.match_indices(anchor).count(), 1);
        assert!(
            second_sentence.starts_with(|c: char| c.is_ascii_uppercase())
                && second_sentence.ends_with('.')
        );
        assert_eq!(first_span.matches('.').count(), 1);
        assert_eq!(second_sentence.matches('.').count(), 1);
        let [start, end]: [usize; 2] =
            serde_json::from_value(original_row["source_range"].clone())?;
        let [raw_start, raw_end]: [usize; 2] =
            serde_json::from_value(original_row["raw_bytes"].clone())?;
        assert_eq!(first.get(raw_start..raw_end), Some(first_span));
        assert_eq!(first.get(raw_start..raw_start + reply.len()), Some(reply));
        let copied = ids(&original_row["emitted_ids"])?;
        let expected = ids(&original_row["expected_ids"])?;
        assert_eq!(expected.last(), Some(&1));
        assert!((copied.len() + 2..128).contains(&expected.len()));
        assert!(expected.starts_with(&copied));
        assert!(
            expected[..expected.len() - 1]
                .iter()
                .all(|id| (2..4096).contains(id))
        );
        assert!(user.user_range().start <= start && start < end && end < user.user_range().end);
        assert_eq!(
            tok.decode_bytes(&user.tokens()[user.user_range().start..start])
                .len(),
            raw_start
        );
        assert_eq!(
            tok.decode_bytes(&user.tokens()[start..end]),
            format!(" {first_span}").as_bytes()
        );
        assert_eq!(
            tok.decode_bytes(&user.tokens()[start..start + expected.len() - 1]),
            format!(" {reply}").as_bytes()
        );
        assert_eq!(
            &user.tokens()[start..start + expected.len() - 1],
            &expected[..expected.len() - 1]
        );
        assert_eq!(&user.tokens()[start..end], &copied);
        let successor = expected[copied.len()];
        assert_eq!(user.tokens()[end], successor);
        assert_eq!(original_row["source_successor_id"], successor);
        let original_probe = encoder.encode_assistant_prefix(&history(&messages)?);
        let original_prompt = ids(&original_row["prompt_ids"])?;
        assert_eq!(original_probe.tokens, original_prompt);
        messages.pop();
        let unchanged_history = encoder.encode_open_history(&history(&messages)?);
        let common = format!(
            "Quote from the article starting at the sentence that begins \"{anchor}\". One means quote only that first sentence. Both means quote that sentence and the immediately following sentence."
        );
        for (affirm, reject) in commands {
            for positive_first in [true, false] {
                pair += 1;
                let mut early_sides = Vec::new();
                let mut sides = Vec::new();
                let mut comparisons = Vec::new();
                for (offset, (chosen, rejected)) in
                    [("one", "both"), ("both", "one")].into_iter().enumerate()
                {
                    let yes = format!("{affirm} {chosen}.");
                    let no = format!("{reject} {rejected}.");
                    let instruction = if positive_first {
                        format!("{common} {yes} {no}")
                    } else {
                        format!("{common} {no} {yes}")
                    };
                    let question_ids = tok.encode(&format!(" {instruction}"));
                    let mut current = messages.clone();
                    current.push(json!({"role":"user", "content":instruction}));
                    let prompt = encoder.encode_assistant_prefix(&history(&current)?);
                    assert_eq!(prompt.emitted_turns, current.len());
                    assert_eq!(prompt.special_token_occurrences, 0);
                    assert!(prompt.tokens.starts_with(&unchanged_history.tokens));
                    assert_eq!(
                        &prompt.tokens[user.user_range()],
                        &user.tokens()[user.user_range()]
                    );
                    assert_eq!(&prompt.tokens[start..end], &copied);
                    assert_eq!(prompt.tokens[end], successor);
                    let id = 2 * (pair - 1) + offset + 1;
                    let terminal = offset == 0;
                    let expected = if terminal {
                        [copied.as_slice(), &[1]].concat()
                    } else {
                        expected.clone()
                    };
                    let prefix_hash = token_hash(&prompt.tokens)?;
                    let prefix = [prompt.tokens.as_slice(), copied.as_slice()].concat();
                    let claim_pin = hash(format!(
                        "uor-r4.v3-source-authority/1\n{prefix_hash}\n{first_hash}\n{raw_start}\n{raw_end}\n"
                    ).as_bytes());
                    let successor_pin = hash(
                        format!("uor-r4.v3-release-successor/1\n{prefix_hash}\n{end}\n").as_bytes(),
                    );
                    let binding = json!({"prefix_sha256":prefix_hash,"first_user_sha256":first_hash,"raw_bytes":[raw_start,raw_end]});
                    let claim = json!({"authority":binding,"claim":binding});
                    let message_bytes = serde_json::to_vec(&current)?;
                    let mut row = original_row.clone();
                    for (key, value) in json!({
                        "id":id,"pair":pair,"split":split,
                        "condition":if terminal {"stop"} else {"continue"},
                        "control_family":[affirm,reject],"affirmative_clause_first":positive_first,
                        "prior_case_id":prior_id,"prompt_ids":prompt.tokens,"instruction":instruction,
                        "question_ids":question_ids.len(),"messages":current,"messages_sha256":hash(&message_bytes),
                        "expected_ids":expected,"expected_release_id":expected[copied.len()],
                        "expected_reply":if terminal {first_span} else {reply},
                        "release_prefix_sha256":token_hash(&prefix)?,"claim":claim,"claim_pin":claim_pin,
                        "source_successor_pin":successor_pin,"wrong_occurrence":null,
                    }).as_object().ok_or("row fields")? {
                        row[key] = value.clone();
                    }
                    let dir = cases.join(format!("{id:04}"));
                    fs::create_dir(&dir)?;
                    fs::write(dir.join("messages.json"), message_bytes)?;
                    fs::write(dir.join("true.json"), serde_json::to_vec(&claim)?)?;
                    writeln!(flat, "{row}")?;
                    early_sides
                        .push(json!({"prefix":prompt.tokens,"expected":&expected[copied.len()..]}));
                    sides.push(json!({"prefix":prefix,"expected":&expected[copied.len()..]}));
                    comparisons.push((prompt.tokens, question_ids));
                }
                let (a, qa) = &comparisons[0];
                let (b, qb) = &comparisons[1];
                assert_ne!(a, b);
                assert_ne!(qa, qb);
                assert_eq!(sorted(a), sorted(b));
                assert_eq!(sorted(qa), sorted(qb));
                let changed: Vec<_> = a
                    .iter()
                    .zip(b)
                    .enumerate()
                    .filter_map(|(i, (a, b))| (a != b).then_some(i))
                    .collect();
                assert!(
                    changed
                        .iter()
                        .all(|&index| index >= unchanged_history.tokens.len())
                );
                let [left, right] = changed.as_slice() else {
                    return Err("expected exactly two permuted scope IDs".into());
                };
                assert_eq!((a[*left], a[*right]), (b[*right], b[*left]));
                proofs.push(json!({
                    "pair":pair,"split":split,"early_position":a.len(),"prior_case_id":prior_id,"article":original_row["original_article"],
                    "original_dialogue_id":original_row["original_dialogue_id"],"original_turn_id":original_row["original_turn_id"],
                    "family":[affirm,reject],"affirmative_clause_first":positive_first,"genuine_completed_turns":genuine,
                    "prefix_ids":a.len(),"instruction_ids":qa.len(),"release_position":a.len()+copied.len(),
                    "changed_prompt_positions":changed,"source_range":[start,end],"source_successor_id":successor,
                    "expected_reply_ids_including_eos":[copied.len()+1,expected.len()],
                }));
                writeln!(
                    device,
                    "{}",
                    json!({"pair_id":pair,"split":split,"control_family":[affirm,reject],"affirmative_clause_first":positive_first,"a":sides[0],"b":sides[1]})
                )?;
                writeln!(
                    early,
                    "{}",
                    json!({"pair_id":pair,"split":split,"control_family":[affirm,reject],"affirmative_clause_first":positive_first,"a":early_sides[0],"b":early_sides[1]})
                )?;
            }
        }
    }
    assert_eq!(pair, 48);
    early.flush()?;
    flat.flush()?;
    device.flush()?;
    let gate = json!({
        "pairs":pair,"cases":pair*2,"source_passages":SOURCES.len(),
        "upstream_cases_sha256":hash(&previous_bytes),"quac_train_sha256":hash(&original_bytes),
        "tokenizer_sha256":hash(&tokenizer_bytes),"model_executions":0,
        "selection":"first eight and four eligible 4376 train and reserve continuations by case ID; 4377 sources excluded; exact public TRAIN histories and quotes",
        "proofs":proofs,
    });
    fs::write(output.join("gate.json"), serde_json::to_vec_pretty(&gate)?)?;
    Ok(())
}
