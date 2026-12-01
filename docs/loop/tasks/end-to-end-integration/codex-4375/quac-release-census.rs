use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::{error::Error, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;
use uor_r4_tokenizer::dialogue::{DialogueProtocol, Message};

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn field<'a>(row: &'a Value, key: &str) -> Result<&'a str, Box<dyn Error>> {
    row[key]
        .as_str()
        .ok_or_else(|| format!("expected text field {key}").into())
}

fn items<'a>(row: &'a Value, key: &str) -> Result<&'a [Value], Box<dyn Error>> {
    row[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("expected array {key}").into())
}

fn family(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|ch| if ch.is_alphanumeric() { ch } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn single_sentence(text: &str) -> bool {
    let Some(body) = text.strip_suffix('.') else {
        return false;
    };
    body.chars().count() >= 15
        && body.starts_with(|ch: char| ch.is_ascii_uppercase())
        && !body.contains(['.', '!', '?', '\n', '\r'])
}

fn opening_ids(tokenizer: &ByteBpeTokenizer, text: &str) -> Vec<u32> {
    tokenizer.encode(&format!(
        " {}",
        text.replace("\r\n", "\n").replace('\r', "\n").trim()
    ))
}

struct Turn<'a> {
    id: &'a str,
    question: &'a str,
    answer: &'a str,
    start: Option<usize>,
}

fn shared_identity(a: &Value, b: &Value) -> bool {
    [
        "component_sha256",
        "article_sha256",
        "record_sha256",
        "section_sha256",
    ]
    .into_iter()
    .any(|key| a[key] == b[key])
}

fn shared_question_family(a: &Value, b: &Value) -> bool {
    items(a, "history_families_sha256").is_ok_and(|families| {
        items(b, "history_families_sha256")
            .is_ok_and(|other| families.iter().any(|family| other.contains(family)))
    })
}

fn balanced_packs(rows: &[&Value], exact: bool) -> Result<Value, Box<dyn Error>> {
    if rows.len() > 20 {
        return Err("exhaustive split census expected at most 20 eligible pairs".into());
    }
    let mut packs = Vec::new();
    for mask in 1_u64..(1_u64 << rows.len()) {
        let indices: Vec<_> = (0..rows.len())
            .filter(|index| mask & (1 << index) != 0)
            .collect();
        let mut stop = Vec::new();
        let mut next = Vec::new();
        let mut shorter = 0;
        let mut longer = 0;
        let mut distinct = true;
        for (position, &index) in indices.iter().enumerate() {
            let left = rows[index]["question_ids"][0]
                .as_u64()
                .ok_or("missing stop length")?;
            let right = rows[index]["question_ids"][1]
                .as_u64()
                .ok_or("missing continue length")?;
            stop.push(left);
            next.push(right);
            shorter += usize::from(right < left);
            longer += usize::from(right > left);
            distinct &= indices[..position]
                .iter()
                .all(|&prior| !shared_identity(rows[prior], rows[index]));
        }
        if !distinct || shorter == 0 || longer == 0 {
            continue;
        }
        stop.sort_unstable();
        next.sort_unstable();
        if (exact && stop == next) || (!exact && shorter == longer) {
            packs.push(indices);
        }
    }
    let mut split_count = 0;
    let mut example: Option<[Vec<String>; 2]> = None;
    for (left_index, left) in packs.iter().enumerate() {
        for right in &packs[..left_index] {
            if left.iter().all(|&a| {
                right.iter().all(|&b| {
                    !shared_identity(rows[a], rows[b]) && !shared_question_family(rows[a], rows[b])
                })
            }) {
                split_count += 1;
                let identities = |pack: &[usize]| -> Result<Vec<String>, Box<dyn Error>> {
                    let mut hashes = pack
                        .iter()
                        .map(|&index| field(rows[index], "record_sha256").map(str::to_owned))
                        .collect::<Result<Vec<_>, _>>()?;
                    hashes.sort();
                    Ok(hashes)
                };
                let mut candidate = [identities(left)?, identities(right)?];
                if (candidate[0].len(), &candidate[0]) < (candidate[1].len(), &candidate[1]) {
                    candidate.swap(0, 1);
                }
                let sizes = (candidate[1].len(), candidate[0].len());
                if example.as_ref().is_none_or(|current| {
                    let old_sizes = (current[1].len(), current[0].len());
                    sizes > old_sizes || (sizes == old_sizes && candidate < *current)
                }) {
                    example = Some(candidate);
                }
            }
        }
    }
    Ok(json!({
        "nontrivial_balanced_packs":packs.len(),
        "largest_balanced_pack":packs.iter().map(Vec::len).max(),
        "two_way_disjoint_split_count":split_count,
        "example_record_hashes":example
    }))
}

fn component_root(parents: &[usize], mut index: usize) -> usize {
    while parents[index] != index {
        index = parents[index];
    }
    index
}

fn source_components(articles: &[Value]) -> Result<Vec<usize>, Box<dyn Error>> {
    let mut parents: Vec<_> = (0..articles.len()).collect();
    let mut owners = BTreeMap::new();
    for (index, article) in articles.iter().enumerate() {
        let title = family(field(article, "title")?);
        let bodies = items(article, "paragraphs")?.iter().map(|row| {
            let context = field(row, "context")?;
            let body = context
                .strip_suffix(" CANNOTANSWER")
                .ok_or("missing section sentinel")?;
            Ok::<_, Box<dyn Error>>((1, family(body)))
        });
        for key in std::iter::once(Ok((0, title))).chain(bodies) {
            let key = key?;
            if let Some(&prior) = owners.get(&key) {
                let first = component_root(&parents, prior);
                let second = component_root(&parents, index);
                parents[first.max(second)] = first.min(second);
            } else {
                owners.insert(key, index);
            }
        }
    }
    Ok((0..articles.len())
        .map(|index| component_root(&parents, index))
        .collect())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (train_path, tokenizer_path, fitted_path, reserved_train_path, private_dir) =
        match args.as_slice() {
            [train, tok, fit, reserved] => (train, tok, fit, reserved, None),
            [train, tok, fit, reserved, private] => (train, tok, fit, reserved, Some(private)),
            _ => return Err("expected official TRAIN, tokenizer, prior fit acceptance, and reserved TRAIN paths plus optional private output directory".into()),
        };
    let train_bytes = fs::read(train_path)?;
    let tokenizer_bytes = fs::read(tokenizer_path)?;
    let fitted_bytes = fs::read(fitted_path)?;
    let reserved_bytes = fs::read(reserved_train_path)?;
    let raw: Value = serde_json::from_slice(&train_bytes)?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes)
        .ok_or("invalid byte BPE tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let mut prior_fit = HashSet::new();
    for line in std::str::from_utf8(&fitted_bytes)?.lines() {
        let row: Value = serde_json::from_str(line)?;
        prior_fit.insert(field(&row, "source_dialogue_id")?.to_owned());
    }
    let mut prior_articles = HashSet::new();
    let mut prior_families = HashSet::new();
    for line in std::str::from_utf8(&reserved_bytes)?.lines() {
        let row: Value = serde_json::from_str(line)?;
        for side in [&row["a"], &row["b"]] {
            prior_articles.insert(family(field(side, "original_article_title")?));
            for question in items(side, "original_questions")? {
                prior_families.insert(family(question.as_str().ok_or("nontext prior question")?));
            }
        }
    }
    let mut pairs = Vec::new();
    let mut private_pairs = BTreeMap::new();
    let mut record_count = 0;
    let mut turn_count = 0;
    let articles = items(&raw, "data")?;
    let components = source_components(articles)?;
    let mut prior_components = HashSet::new();
    for (index, article) in articles.iter().enumerate() {
        if prior_articles.contains(&family(field(article, "title")?))
            || items(article, "paragraphs")?
                .iter()
                .any(|p| p["id"].as_str().is_some_and(|id| prior_fit.contains(id)))
        {
            prior_components.insert(components[index]);
        }
    }
    for (article_index, article) in articles.iter().enumerate() {
        let title = field(article, "title")?;
        let article_family = family(title);
        let heading = format!(
            "{}\n{}\n\n{}\n\n",
            title,
            field(article, "section_title")?,
            field(article, "background")?
        );
        for paragraph in items(article, "paragraphs")? {
            record_count += 1;
            let record = field(paragraph, "id")?;
            let context = field(paragraph, "context")?;
            let body = context
                .strip_suffix(" CANNOTANSWER")
                .ok_or("missing section sentinel")?;
            let source = format!("{heading}{body}");
            let offsets: Vec<_> = context
                .char_indices()
                .map(|(byte, _)| byte)
                .chain(std::iter::once(context.len()))
                .collect();
            let mut turns = Vec::new();
            for turn in items(paragraph, "qas")? {
                let answer = field(&turn["orig_answer"], "text")?;
                let start = turn["orig_answer"]["answer_start"]
                    .as_u64()
                    .and_then(|start| offsets.get(start as usize).copied())
                    .filter(|&start| {
                        answer != "CANNOTANSWER"
                            && body
                                .get(start..)
                                .is_some_and(|tail| tail.starts_with(answer))
                    });
                turns.push(Turn {
                    id: field(turn, "id")?,
                    question: field(turn, "question")?,
                    answer,
                    start,
                });
            }
            turn_count += turns.len();
            for (short_index, short) in turns.iter().enumerate() {
                let Some(start) = short.start.filter(|_| single_sentence(short.answer)) else {
                    continue;
                };
                for (long_index, long) in turns.iter().enumerate() {
                    let Some(suffix) = long
                        .answer
                        .strip_prefix(short.answer)
                        .and_then(|s| s.strip_prefix(' '))
                    else {
                        continue;
                    };
                    if long.start != Some(start)
                        || short.question == long.question
                        || !suffix.starts_with(|ch: char| ch.is_ascii_uppercase())
                        || !suffix.ends_with(['.', '!', '?'])
                        || suffix.contains(['\n', '\r'])
                    {
                        continue;
                    }
                    let first = format!("{source}\n\n{}", turns[0].question);
                    let source_input = format!(" {}", first.trim());
                    let source_ids = tokenizer.encode(&source_input);
                    let mut source_offset = 0;
                    let wanted_offset = heading.len() + start;
                    let source_start = source_ids.iter().position(|&id| {
                        let here = source_offset;
                        source_offset += tokenizer.decode_bytes(&[id]).len();
                        here == wanted_offset
                    });
                    let stop_ids = opening_ids(&tokenizer, short.answer);
                    let continue_ids = opening_ids(&tokenizer, long.answer);
                    let shared_release = continue_ids.starts_with(&stop_ids)
                        && continue_ids.len() > stop_ids.len()
                        && !continue_ids.contains(&protocol.eos_id);
                    let source_copy = source_input.as_bytes().get(wanted_offset) == Some(&b' ')
                        && !first.contains('\r')
                        && first.trim_start().len() == first.len()
                        && tokenizer.decode_bytes(&source_ids) == source_input.as_bytes()
                        && source_start
                            .is_some_and(|at| source_ids[at..].starts_with(&continue_ids));
                    let before = body[..start].trim_end();
                    let preceding_sentence_boundary = before.is_empty()
                        || before
                            .trim_end_matches(['"', '\'', '”', '’', ')', ']'])
                            .ends_with(['.', '!', '?']);
                    let mut lengths = Vec::new();
                    let mut histories = Vec::new();
                    let mut intact = true;
                    let mut word_families = Vec::new();
                    let mut private_sides = Vec::new();
                    for index in [short_index, long_index] {
                        let mut history = Vec::new();
                        for (ordinal, turn) in turns[..=index].iter().enumerate() {
                            history.push(Message {
                                role: "user",
                                content: if ordinal == 0 { &first } else { turn.question },
                            });
                            if ordinal < index {
                                history.push(Message {
                                    role: "assistant",
                                    content: turn.answer,
                                });
                            }
                            word_families.push(family(turn.question));
                        }
                        let encoded = encoder.encode_assistant_prefix(&history);
                        lengths.push(opening_ids(&tokenizer, turns[index].question).len());
                        histories.push(encoded.tokens.len());
                        if private_dir.is_some() {
                            let answer_ids = if index == short_index {
                                &stop_ids
                            } else {
                                &continue_ids
                            };
                            let mut expected = answer_ids.clone();
                            expected.push(protocol.eos_id);
                            private_sides.push(json!({
                                "action": if index == short_index { "inferred_stop" } else { "inferred_continue" },
                                "turn_id":turns[index].id,"original_question":turns[index].question,
                                "question_ids":lengths.last(),"messages":history.iter().map(|m| json!({
                                    "role":m.role,"content":m.content
                                })).collect::<Vec<_>>(),
                                "prefix_ids":encoded.tokens,"original_answer":turns[index].answer,
                                "expected_ids_including_eos":expected,"release_content_offset":stop_ids.len()
                            }));
                        }
                        intact &= encoded.emitted_turns == history.len()
                            && encoded.special_token_occurrences == 0
                            && turns[..index]
                                .iter()
                                .all(|turn| turn.answer == "CANNOTANSWER" || turn.start.is_some());
                    }
                    let documents = [
                        histories[0] + stop_ids.len() + 1,
                        histories[1] + continue_ids.len() + 1,
                    ];
                    let answer_in_single_chunk =
                        [(histories[0], documents[0]), (histories[1], documents[1])]
                            .into_iter()
                            .all(|(prefix, end)| (prefix - 1) / 257 == (end - 1) / 257);
                    let record_hash = digest(record.as_bytes());
                    if private_dir.is_some() {
                        let opening = encoder
                            .encode_single_user_opening(&first)
                            .ok_or("invalid source user opening")?;
                        let source_range = source_start.map(|start| {
                            let start = opening.user_range().start + start;
                            [start, start + stop_ids.len()]
                        });
                        private_pairs.insert(record_hash.clone(), json!({
                            "schema":"uor-r4-quac-inferred-release-pair/1",
                            "record_id":record, "record_sha256":record_hash, "source_start_byte_in_first_user":heading.len() + start,
                            "source_copy_token_in_v2_first_user_content":source_start, "shared_release_text":short.answer,
                            "source_range":source_range,"emitted_ids":stop_ids,
                            "source_text_after_release":&body[start + short.answer.len()..],
                            "sides":private_sides
                        }));
                    }
                    pairs.push(json!({
                        "article_sha256": digest(article_family.as_bytes()), "record_sha256":record_hash,
                        "component_sha256":digest(&components[article_index].to_be_bytes()),
                        "section_sha256":digest(family(body).as_bytes()),
                        "turn_sha256": [digest(short.id.as_bytes()), digest(long.id.as_bytes())],
                        "family_sha256":[digest(family(short.question).as_bytes()), digest(family(long.question).as_bytes())],
                        "history_families_sha256":word_families.iter().map(|key| digest(key.as_bytes())).collect::<BTreeSet<_>>(),
                        "turns_one_based":[short_index+1,long_index+1], "question_ids":lengths,
                        "prefix_ids":histories, "source_scalar_start":context[..start].chars().count(),
                        "response_content_ids":[stop_ids.len(),continue_ids.len()],
                        "release_id":[Some(protocol.eos_id),continue_ids.get(stop_ids.len()).copied()],
                        "same_release_ids":shared_release, "direct_copy_source_ids":source_copy,
                        "preceding_sentence_boundary":preceding_sentence_boundary,
                        "prior_v3_document_budget":documents.into_iter().all(|ids| ids <= 1088),
                        "document_ids_including_eos":documents,
                        "answer_in_single_257_id_chunk":answer_in_single_chunk,
                        "valid_role_history":intact, "previous_fit_record":prior_fit.contains(record),
                        "previous_train_article":prior_articles.contains(&article_family),
                        "previous_train_component":prior_components.contains(&components[article_index]),
                        "previous_train_wording":word_families.iter().any(|key| prior_families.contains(key)),
                        "same_history":short_index == long_index
                    }));
                }
            }
        }
    }
    let strict: Vec<_> = pairs
        .iter()
        .filter(|p| {
            p["same_release_ids"] == true
                && p["direct_copy_source_ids"] == true
                && p["valid_role_history"] == true
                && p["question_ids"][0] == p["question_ids"][1]
        })
        .collect();
    let on_prior_tape = strict
        .iter()
        .filter(|p| {
            p["preceding_sentence_boundary"] == true
                && p["prior_v3_document_budget"] == true
                && p["answer_in_single_257_id_chunk"] == true
        })
        .count();
    let broader_clean: Vec<_> = pairs
        .iter()
        .filter(|p| {
            p["same_release_ids"] == true
                && p["direct_copy_source_ids"] == true
                && p["preceding_sentence_boundary"] == true
                && p["valid_role_history"] == true
                && p["previous_fit_record"] == false
                && p["previous_train_article"] == false
                && p["previous_train_component"] == false
                && p["previous_train_wording"] == false
        })
        .collect();
    let mut broader = Vec::new();
    for (cap, single_chunk) in [(1088, true), (4096, true), (4096, false)] {
        let eligible: Vec<_> = broader_clean
            .iter()
            .copied()
            .filter(|p| {
                let documents = items(p, "document_ids_including_eos");
                documents
                    .is_ok_and(|ids| ids.iter().all(|id| id.as_u64().is_some_and(|n| n <= cap)))
                    && (!single_chunk || p["answer_in_single_257_id_chunk"] == true)
            })
            .collect();
        let signs = [
            eligible
                .iter()
                .filter(|p| p["question_ids"][1].as_u64() < p["question_ids"][0].as_u64())
                .count(),
            eligible
                .iter()
                .filter(|p| p["question_ids"][1] == p["question_ids"][0])
                .count(),
            eligible
                .iter()
                .filter(|p| p["question_ids"][1].as_u64() > p["question_ids"][0].as_u64())
                .count(),
        ];
        broader.push(json!({
            "document_id_cap":cap,"require_single_257_id_chunk":single_chunk,
            "clean_pairs":eligible.len(),"negative_zero_positive_length_delta": signs,
            "sign_balance":balanced_packs(&eligible,false)?,
            "exact_length_multiset_balance":balanced_packs(&eligible,true)?
        }));
    }
    if let Some(directory) = private_dir {
        let root = std::path::Path::new(directory);
        let cases_dir = root.join("cases");
        fs::create_dir(&cases_dir)?;
        let mut cases = String::new();
        let mut device = String::new();
        let mut id = 0;
        let mut pair = 0;
        let exact = &broader[2]["exact_length_multiset_balance"]["example_record_hashes"];
        for (index, filename) in ["train.jsonl", "provisional-reserved.jsonl"]
            .iter()
            .enumerate()
        {
            let mut out = String::new();
            let mut flat = String::new();
            for row in exact[index].as_array().ok_or("no exact split")? {
                pair += 1;
                let key = row.as_str().ok_or("invalid record hash")?;
                let selected = private_pairs
                    .get(key)
                    .ok_or("selected pair is missing original data")?;
                out.push_str(&serde_json::to_string(selected)?);
                out.push('\n');
                let mut device_sides = Vec::new();
                for side in items(selected, "sides")? {
                    id += 1;
                    let prompt = items(side, "prefix_ids")?;
                    let emitted = items(selected, "emitted_ids")?;
                    let expected = items(side, "expected_ids_including_eos")?;
                    let range = items(selected, "source_range")?;
                    let start = range[0].as_u64().ok_or("invalid source start")? as usize;
                    let end = range[1].as_u64().ok_or("invalid source end")? as usize;
                    if prompt.get(start..end) != Some(emitted) || !expected.starts_with(emitted) {
                        return Err(
                            "selected source interval disagrees with released answer IDs".into(),
                        );
                    }
                    let prefix_bytes = prompt
                        .iter()
                        .map(|id| {
                            let id = id.as_u64().ok_or("invalid prefix ID")?;
                            Ok::<_, Box<dyn Error>>(u16::try_from(id)?.to_le_bytes())
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let prefix_bytes: Vec<_> = prefix_bytes.into_iter().flatten().collect();
                    let mut bytes = prefix_bytes.clone();
                    for id in emitted {
                        bytes.extend_from_slice(
                            &u16::try_from(id.as_u64().ok_or("invalid content ID")?)?.to_le_bytes(),
                        );
                    }
                    let prefix_sha256 = digest(&prefix_bytes);
                    let condition = if side["action"] == "inferred_stop" {
                        "stop"
                    } else {
                        "continue"
                    };
                    let messages = items(side, "messages")?;
                    let first_user = field(&messages[0], "content")?;
                    let first_user_sha256 = digest(first_user.as_bytes());
                    let raw_start = selected["source_start_byte_in_first_user"]
                        .as_u64()
                        .ok_or("bad original span")? as usize;
                    let first_span = field(selected, "shared_release_text")?;
                    let raw_end = raw_start + first_span.len();
                    if first_user.get(raw_start..raw_end) != Some(first_span) {
                        return Err("original first message differs from annotated span".into());
                    }
                    let raw_bytes = [raw_start, raw_end];
                    let claim_pin = digest(format!(
                        "uor-r4.v3-source-authority/1\n{prefix_sha256}\n{first_user_sha256}\n{raw_start}\n{raw_end}\n"
                    ).as_bytes());
                    let binding = json!({"prefix_sha256":prefix_sha256,"first_user_sha256":first_user_sha256,"raw_bytes":raw_bytes});
                    let claim = json!({"authority":binding,"claim":binding});
                    let dirname = cases_dir.join(format!("{id:04}"));
                    fs::create_dir(&dirname)?;
                    let messages_bytes = serde_json::to_vec(&messages)?;
                    fs::write(dirname.join("messages.json"), &messages_bytes)?;
                    fs::write(dirname.join("true.json"), serde_json::to_vec(&claim)?)?;
                    let line = json!({
                        "id":id,"pair":pair,"condition":condition,"prompt_ids":prompt,"source_range":range,
                        "emitted_ids":emitted,"expected_ids":expected,
                        "expected_release_id":expected.get(emitted.len()).ok_or("missing release target")?,
                        "release_prefix_sha256":digest(&bytes),"record_sha256":key,
                        "turn_sha256":digest(field(side, "turn_id")?.as_bytes()),
                        "claim":claim,"claim_pin":claim_pin,"raw_bytes":raw_bytes,"route":"direct",
                        "split":if index == 0 { "train" } else { "reserved_from_public_train" },
                        "first_span":first_span,"expected_reply":field(side,"original_answer")?,
                        "instruction":field(side,"original_question")?,"question_ids":side["question_ids"],
                        "messages":messages,"messages_sha256":digest(&messages_bytes)
                    });
                    let line = serde_json::to_string(&line)?;
                    flat.push_str(&line);
                    flat.push('\n');
                    cases.push_str(&line);
                    cases.push('\n');
                    let prefix: Vec<_> = prompt.iter().chain(emitted).collect();
                    device_sides
                        .push(json!({"prefix":prefix,"expected":&expected[emitted.len()..]}));
                }
                device.push_str(&serde_json::to_string(
                    &json!({"pair_id":pair,"a":device_sides[0],"b":device_sides[1]}),
                )?);
                device.push('\n');
            }
            fs::write(std::path::Path::new(directory).join(filename), out)?;
            fs::write(
                std::path::Path::new(directory).join(format!("native-{filename}")),
                flat,
            )?;
        }
        fs::write(cases_dir.join("cases.jsonl"), cases)?;
        fs::write(cases_dir.join("pairs.jsonl"), device)?;
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "schema":"uor-r4-quac-release-census/1",
            "train_sha256":digest(&train_bytes), "tokenizer_sha256":digest(&tokenizer_bytes),
            "previous_fit_sha256":digest(&fitted_bytes), "prior_reserved_train_sha256":digest(&reserved_bytes),
            "source_records":record_count,"source_turns":turn_count,"candidate_pairs":pairs.len(),
            "matched_question_lengths":pairs.iter().filter(|p| p["question_ids"][0] == p["question_ids"][1]).count(),
            "shared_release_ids":pairs.iter().filter(|p| p["same_release_ids"] == true).count(),
            "source_copy":pairs.iter().filter(|p| p["direct_copy_source_ids"] == true).count(),
            "preceding_sentence_boundary_pairs":pairs.iter().filter(|p| p["preceding_sentence_boundary"] == true).count(),
            "strict_source_and_length_pairs":strict.len(),
            "strict_on_prior_v3_tape":on_prior_tape,
            "strict_without_prior_train_overlap":strict.iter().filter(|p| p["previous_fit_record"] == false
                && p["previous_train_component"] == false && p["previous_train_wording"] == false).count(),
            "same_history_pairs":pairs.iter().filter(|p| p["same_history"] == true).count(),
            "broader_clean_support":broader,
            "pairs":pairs
        }))?
    );
    Ok(())
}
