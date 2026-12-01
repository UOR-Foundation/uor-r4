// Independent pre-model verifier. Build in a scratch Cargo package with serde_json,
// sha2, and the workspace uor-r4-tokenizer crate. Arguments are the two verified
// sealed roots (4377 first), the enrolled tokenizer, and the official QuAC TRAIN JSON.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};
use uor_r4_tokenizer::{
    ByteBpeTokenizer,
    dialogue::{DialogueProtocol, Message},
};

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn read(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn rows(path: &Path) -> Vec<Value> {
    std::str::from_utf8(&read(path))
        .expect("JSONL UTF-8")
        .lines()
        .map(|line| serde_json::from_str(line).expect("JSONL record"))
        .collect()
}

fn text(value: &Value) -> &str {
    value.as_str().expect("text field")
}

fn items(value: &Value) -> &[Value] {
    value.as_array().expect("array field")
}

fn ids(value: &Value) -> Vec<u32> {
    serde_json::from_value(value.clone()).expect("encoded IDs")
}

fn number(value: &Value) -> usize {
    serde_json::from_value(value.clone()).expect("integer field")
}

fn short_sentence(value: &str) {
    let unpunctuated = value.strip_suffix('.').expect("sentence-ending period");
    assert!(unpunctuated.starts_with(char::is_uppercase));
    assert!(!unpunctuated.contains(['.', '!', '?']));
    assert_eq!(value, value.trim());
}

fn packed_hash(tokens: &[u32]) -> String {
    let bytes: Vec<_> = tokens
        .iter()
        .flat_map(|id| u16::try_from(*id).expect("token range").to_le_bytes())
        .collect();
    hash(&bytes)
}

fn bag(ids: &[u32]) -> Vec<u32> {
    let mut sorted = ids.to_vec();
    sorted.sort_unstable();
    sorted
}

struct Side {
    prompt: Vec<u32>,
    question: Vec<u32>,
    positive_suffix: usize,
    authority: [usize; 2],
    raw: [usize; 2],
    copied: Vec<u32>,
    target: Vec<u32>,
    continuation: bool,
}

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [current, previous, tok_path, quac_path] = args.as_slice() else {
        panic!("expected current and previous sealed roots, tokenizer, QuAC TRAIN");
    };
    let current = Path::new(current);
    let previous = Path::new(previous);
    let tok_bytes = read(Path::new(tok_path));
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).expect("tokenizer");
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer).expect("protocol");
    let encoder = protocol.bind(&tokenizer).expect("dialogue encoder");
    let quac_bytes = read(Path::new(quac_path));
    let quac: Value = serde_json::from_slice(&quac_bytes).expect("QuAC TRAIN");
    let old_cases_path = previous.join("cases/cases.jsonl");
    let old_cases: BTreeMap<_, _> = rows(&old_cases_path)
        .into_iter()
        .map(|row| (number(&row["id"]), row))
        .collect();
    let new_cases = rows(&current.join("cases/cases.jsonl"));
    let tapes = rows(&current.join("cases/pairs.jsonl"));
    let early_tapes = rows(&current.join("cases/early-pairs.jsonl"));
    let gate: Value = serde_json::from_slice(&read(&current.join("gate.json"))).expect("gate");
    assert_eq!(gate["tokenizer_sha256"], hash(&tok_bytes));
    assert_eq!(gate["quac_train_sha256"], hash(&quac_bytes));
    assert_eq!(gate["upstream_cases_sha256"], hash(&read(&old_cases_path)));
    assert_eq!(gate["model_executions"], 0);
    assert_eq!(old_cases.len(), 72);
    assert_eq!(new_cases.len(), 96);
    assert_eq!(tapes.len(), 48);
    assert_eq!(early_tapes.len(), tapes.len());
    let mut cells = BTreeMap::<(usize, &str, bool), Vec<Side>>::new();
    let mut seen_ids = BTreeSet::new();
    let mut seen_pair_ids = BTreeMap::new();
    let mut source_components = BTreeSet::new();
    let mut articles = BTreeSet::new();
    let mut dialogues = BTreeSet::new();
    let mut split_sources = BTreeMap::<&str, BTreeSet<usize>>::new();
    let mut pairs_by_split = BTreeMap::<&str, BTreeSet<usize>>::new();
    let mut good = 0;
    let mut exchanged_misses = 0;

    for row in &new_cases {
        let id = number(&row["id"]);
        let prior_id = number(&row["prior_case_id"]);
        assert!(seen_ids.insert(id));
        assert!(![50, 58, 66, 72].contains(&prior_id));
        let split = text(&row["split"]);
        let upstream_split = match split {
            "train" => "train",
            "reserve" => "reserved_from_public_train",
            _ => panic!("unknown split"),
        };
        let old = &old_cases[&prior_id];
        assert_eq!(old["condition"], "continue");
        assert_eq!(old["split"], upstream_split);
        split_sources.entry(split).or_default().insert(prior_id);
        for field in [
            "original_article",
            "original_dialogue_id",
            "original_turn_id",
            "original_turn_one_based",
            "source_component",
        ] {
            assert_eq!(row[field], old[field]);
        }
        source_components.insert(number(&row["source_component"]));
        articles.insert(text(&row["original_article"]));
        dialogues.insert(text(&row["original_dialogue_id"]));
        let row_path = current.join(format!("cases/{id:04}"));
        let message_bytes = read(&row_path.join("messages.json"));
        let messages: Value = serde_json::from_slice(&message_bytes).expect("raw messages");
        assert_eq!(messages, row["messages"]);
        assert_eq!(hash(&message_bytes), row["messages_sha256"]);
        let messages = items(&messages);
        assert!(messages.len() >= 3 && messages.len() % 2 == 1);
        let completed = messages.len() / 2;
        assert_eq!(
            &messages[..2 * completed],
            &items(&old["messages"])[..2 * completed]
        );
        assert_eq!(number(&row["original_turn_one_based"]), completed + 1);
        let article = items(&quac["data"])
            .iter()
            .filter(|article| article["title"] == row["original_article"])
            .find(|article| {
                items(&article["paragraphs"])
                    .iter()
                    .any(|section| section["id"] == row["original_dialogue_id"])
            })
            .expect("official article");
        let paragraph = items(&article["paragraphs"])
            .iter()
            .find(|section| section["id"] == row["original_dialogue_id"])
            .expect("official paragraph");
        let turns = items(&paragraph["qas"]);
        assert_eq!(turns[completed]["id"], row["original_turn_id"]);
        assert_eq!(turns[completed]["question"], old["instruction"]);
        let article_text = text(&paragraph["context"])
            .strip_suffix(" CANNOTANSWER")
            .expect("article sentinel");
        let first_user = format!(
            "{}\n{}\n\n{}\n\n{}\n\n{}",
            text(&article["title"]),
            text(&article["section_title"]),
            text(&article["background"]),
            article_text,
            text(&turns[0]["question"])
        );
        assert_eq!(messages[0], json!({"role":"user","content":first_user}));
        for (index, turn) in turns[..completed].iter().enumerate() {
            if index > 0 {
                assert_eq!(
                    messages[2 * index],
                    json!({"role":"user","content":turn["question"]})
                );
            }
            assert_eq!(
                messages[2 * index + 1],
                json!({"role":"assistant","content":turn["orig_answer"]["text"]})
            );
        }

        let instruction = text(&messages[2 * completed]["content"]);
        assert_eq!(messages[2 * completed]["role"], "user");
        assert_eq!(instruction, text(&row["instruction"]));
        let (anchor, clauses) = instruction
            .strip_prefix("Quote from the article starting at the sentence that begins \"")
            .and_then(|instruction| instruction.split_once("\". One means quote only that first sentence. Both means quote that sentence and the immediately following sentence. "))
            .expect("unambiguous source and scope definition");
        assert_eq!(article_text.match_indices(anchor).count(), 1);
        let (left, right) = clauses
            .strip_suffix('.')
            .and_then(|s| s.split_once(". "))
            .expect("exactly two scope clauses");
        let (left_verb, left_scope) = left.split_once(' ').expect("left clause");
        let (right_verb, right_scope) = right.split_once(' ').expect("right clause");
        assert!(matches!(
            (left_scope, right_scope),
            ("one", "both") | ("both", "one")
        ));
        let (family, reject, positive_first, scope) = match (split, left_verb, right_verb) {
            ("train", "Use", "Ignore") => ("Use", "Ignore", true, left_scope),
            ("train", "Ignore", "Use") => ("Use", "Ignore", false, right_scope),
            ("train", "Select", "Reject") => ("Select", "Reject", true, left_scope),
            ("train", "Reject", "Select") => ("Select", "Reject", false, right_scope),
            ("reserve", "Choose", "Skip") => ("Choose", "Skip", true, left_scope),
            ("reserve", "Skip", "Choose") => ("Choose", "Skip", false, right_scope),
            ("reserve", "Accept", "Discard") => ("Accept", "Discard", true, left_scope),
            ("reserve", "Discard", "Accept") => ("Accept", "Discard", false, right_scope),
            _ => panic!("unrecognized positive/negative clause pair"),
        };
        let continuation = scope == "both";
        assert_eq!(
            row["condition"],
            if continuation { "continue" } else { "stop" }
        );
        assert_eq!(row["control_family"], json!([family, reject]));
        assert_eq!(row["affirmative_clause_first"], positive_first);
        let article_tail = &article_text[article_text.find(anchor).expect("anchor location")..];
        let (first, rest) = article_tail
            .split_once(". ")
            .expect("first sentence boundary");
        let first = format!("{first}.");
        let second_end = rest.find('.').expect("second sentence boundary") + 1;
        let second = &rest[..second_end];
        short_sentence(&first);
        short_sentence(second);
        assert!(!rest[second_end..].starts_with(char::is_alphanumeric));
        let through_second = format!("{first} {second}");
        assert_eq!(first, text(&old["first_span"]));
        assert_eq!(
            through_second,
            text(&turns[completed]["orig_answer"]["text"])
        );
        assert_eq!(through_second, text(&old["expected_reply"]));
        let expected_text = if continuation {
            &through_second
        } else {
            &first
        };
        assert_eq!(row["expected_reply"], expected_text.as_str());

        let role_messages: Vec<_> = messages
            .iter()
            .map(|message| Message {
                role: text(&message["role"]),
                content: text(&message["content"]),
            })
            .collect();
        let history = encoder.encode_open_history(&role_messages[..2 * completed]);
        let prompt = encoder.encode_assistant_prefix(&role_messages);
        assert_eq!(prompt.emitted_turns, role_messages.len());
        assert_eq!(prompt.special_token_occurrences, 0);
        assert_eq!(prompt.tokens, ids(&row["prompt_ids"]));
        assert!(prompt.tokens.starts_with(&history.tokens));
        let question = tokenizer.encode(&format!(" {instruction}"));
        assert_eq!(question.len(), number(&row["question_ids"]));
        let question_offset = history.tokens.len()
            + prompt.tokens[history.tokens.len()..]
                .windows(question.len())
                .position(|candidate| candidate == question)
                .expect("question IDs within current turn");
        let start = number(&row["source_range"][0]);
        let end = number(&row["source_range"][1]);
        assert_eq!(row["source_range"], old["source_range"]);
        assert_eq!(row["raw_bytes"], old["raw_bytes"]);
        let raw_start = number(&row["raw_bytes"][0]);
        let raw_end = number(&row["raw_bytes"][1]);
        let expected_bytes = expected_text.as_bytes();
        assert_eq!(&first_user.as_bytes()[raw_start..raw_end], first.as_bytes());
        assert_eq!(
            &first_user.as_bytes()[raw_start..raw_start + expected_bytes.len()],
            expected_bytes
        );
        let copied = prompt.tokens[start..end].to_vec();
        assert_eq!(copied, ids(&old["emitted_ids"]));
        assert_eq!(copied, ids(&row["emitted_ids"]));
        let successor = prompt.tokens[end];
        assert!(successor > 1);
        assert_eq!(number(&row["source_successor_index"]), end);
        assert_eq!(number(&row["source_successor_id"]), successor as usize);

        let mut full = copied.clone();
        if continuation {
            let mut stop = end;
            loop {
                stop += 1;
                let bytes = tokenizer.decode_bytes(&prompt.tokens[start..stop]);
                let decoded = bytes.strip_prefix(b" ").expect("source leading space");
                assert!(
                    expected_bytes.starts_with(decoded),
                    "encoded source crossed expected sentence"
                );
                if decoded == expected_bytes {
                    break;
                }
            }
            full = prompt.tokens[start..stop].to_vec();
        }
        assert_eq!(
            tokenizer.decode_bytes(&full),
            format!(" {expected_text}").as_bytes()
        );
        full.push(1);
        assert!(full.len() < 128 && full[..full.len() - 1].iter().all(|id| *id > 1));
        assert_eq!(full, ids(&row["expected_ids"]));
        let actual = full[copied.len()];
        let expected_action = if continuation { successor } else { 1 };
        let exchanged_action = if continuation { 1 } else { successor };
        assert_eq!(number(&row["expected_release_id"]), actual as usize);
        good += usize::from(expected_action == actual);
        exchanged_misses += usize::from(exchanged_action != actual);

        let prefix_hash = packed_hash(&prompt.tokens);
        let first_hash = hash(first_user.as_bytes());
        let binding = json!({"prefix_sha256":prefix_hash,"first_user_sha256":first_hash,"raw_bytes":[raw_start,raw_end]});
        let claim = json!({"authority":binding,"claim":binding});
        assert_eq!(claim, row["claim"]);
        let embedded_claim: Value =
            serde_json::from_slice(&read(&row_path.join("true.json"))).expect("encoded claim");
        assert_eq!(claim, embedded_claim);
        assert_eq!(hash(format!("uor-r4.v3-source-authority/1\n{prefix_hash}\n{first_hash}\n{raw_start}\n{raw_end}\n").as_bytes()), row["claim_pin"]);
        assert_eq!(
            hash(format!("uor-r4.v3-release-successor/1\n{prefix_hash}\n{end}\n").as_bytes()),
            row["source_successor_pin"]
        );
        let release = [prompt.tokens.as_slice(), copied.as_slice()].concat();
        assert_eq!(packed_hash(&release), row["release_prefix_sha256"]);

        let pair_id = number(&row["pair"]);
        let cell = (prior_id, family, positive_first);
        assert_eq!(*seen_pair_ids.entry(pair_id).or_insert(cell), cell);
        let tape = &tapes[pair_id - 1];
        let early = &early_tapes[pair_id - 1];
        pairs_by_split.entry(split).or_default().insert(pair_id);
        for t in [tape, early] {
            assert_eq!(number(&t["pair_id"]), pair_id);
            for field in ["split", "control_family", "affirmative_clause_first"] {
                assert_eq!(t[field], row[field]);
            }
        }
        assert_eq!(number(&tape["pair_id"]), pair_id);
        let side = if continuation { "b" } else { "a" };
        let physical = &tape[side];
        assert_eq!(ids(&early[side]["prefix"]), prompt.tokens);
        assert_eq!(ids(&physical["prefix"]), release);
        let target = full[copied.len()..].to_vec();
        assert_eq!(ids(&physical["expected"]), target);
        assert_eq!(ids(&early[side]["expected"]), target);
        cells.entry(cell).or_default().push(Side {
            prompt: prompt.tokens,
            question,
            positive_suffix: question_offset,
            authority: [start, end],
            raw: [raw_start, raw_end],
            copied,
            target,
            continuation,
        });
    }

    assert_eq!(
        seen_ids.into_iter().collect::<Vec<_>>(),
        (1..=96).collect::<Vec<_>>()
    );
    assert_eq!(seen_pair_ids.len(), 48);
    assert_eq!(source_components.len(), 12);
    assert_eq!(articles.len(), 12);
    assert_eq!(dialogues.len(), 12);
    assert_eq!(
        split_sources["train"],
        BTreeSet::from([2, 4, 6, 10, 12, 14, 16, 18])
    );
    assert_eq!(split_sources["reserve"], BTreeSet::from([52, 54, 56, 60]));
    assert_eq!(pairs_by_split["train"], (1..=32).collect());
    assert_eq!(pairs_by_split["reserve"], (33..=48).collect());
    assert_eq!(cells.len(), 48);
    for (split, source_ids) in split_sources {
        let families = if split == "train" {
            ["Use", "Select"]
        } else {
            ["Choose", "Accept"]
        };
        for source in source_ids {
            for family in families {
                for positive_first in [true, false] {
                    assert!(cells.contains_key(&(source, family, positive_first)));
                }
            }
        }
    }
    for sides in cells.values() {
        let [a, b] = sides.as_slice() else {
            panic!("cell must have two prompts")
        };
        assert_ne!(a.continuation, b.continuation);
        assert_eq!(a.authority, b.authority);
        assert_eq!(a.raw, b.raw);
        assert_eq!(a.copied, b.copied);
        assert_ne!(a.target[0], b.target[0]);
        assert_eq!(
            a.prompt.len() + a.copied.len(),
            b.prompt.len() + b.copied.len()
        );
        assert_ne!(a.prompt, b.prompt);
        assert_eq!(bag(&a.prompt), bag(&b.prompt));
        assert_eq!(bag(&a.question), bag(&b.question));
        assert_eq!(a.positive_suffix, b.positive_suffix);
        let split = a.positive_suffix;
        assert_eq!(a.prompt[..split], b.prompt[..split]);
        assert_eq!(
            a.prompt[split + a.question.len()..],
            b.prompt[split + b.question.len()..]
        );
    }
    assert_eq!((good, exchanged_misses), (96, 96));
    let receipt = json!({
        "status": "PASS",
        "pairs": cells.len(),
        "cases": new_cases.len(),
        "sources": source_components.len(),
        "train_pairs": pairs_by_split["train"].len(),
        "reserve_pairs": pairs_by_split["reserve"].len(),
        "disjoint_articles": articles.len(),
        "disjoint_dialogues": dialogues.len(),
        "both_capture_tapes_verified_rows": new_cases.len(),
        "official_train_history_equal_rows": new_cases.len(),
        "original_4376_history_equal_rows": new_cases.len(),
        "literal_role_bpe_reencoded_rows": new_cases.len(),
        "fixed_copy_and_context_pairs": cells.len(),
        "full_prompt_bpe_multiset_ties": cells.len(),
        "independently_verified_two_sentence_sources": source_components.len(),
        "correct_reference_release_ids": good,
        "exchanged_reference_release_ids": new_cases.len() - exchanged_misses,
        "model_executions": 0,
        "sealed_members_manifest_sha256": hash(&read(&current.join("members.sha256"))),
        "prior_members_manifest_sha256": hash(&read(&previous.join("members.sha256"))),
        "tokenizer_sha256": hash(&tok_bytes),
        "quac_train_sha256": hash(&quac_bytes),
        "verifier_source_sha256": hash(include_bytes!("verify-input.rs")),
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&receipt).expect("receipt")
    );
}
