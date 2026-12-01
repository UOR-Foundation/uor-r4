use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, env, error::Error, fs, io, ops::Range, path::Path};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const EDITORIAL: &str = "fdf550806d80059cfcc203bf9b3570f113bab35fad07d95957825a826d1268e4";
const BLIND: &str = "e247cf8077ddfe4ecb3745a6bec984d8ad4a701118e810fd20a367faff7e21cd";
const JOINS: &str = "bafcd774ddf58c2b7052836129a1b19b80db5bb87c2cade55baf39bfd261205d";
const FAMILIES: [&str; 3] = ["canonical", "training1", "training2"];
const CONDITIONS: [&str; 3] = ["original", "edit_a", "edit_b"];
const SLOTS: [&str; 2] = ["a", "b"];

struct Passage {
    name: &'static str,
    questions: [&'static str; 2],
    original: [&'static str; 2],
    alternate: [&'static str; 2],
    answer_ids: [&'static [u32]; 2],
}
const PASSAGES: [Passage; 2] = [
    Passage {
        name: "rank",
        questions: ["city_rank", "education_rank"],
        original: ["first", "second"],
        alternate: ["last", "fifth"],
        answer_ids: [&[1180, 1], &[459, 1257, 264, 1]],
    },
    Passage {
        name: "date",
        questions: ["founding_year", "degree_year"],
        original: ["1891", "1873"],
        alternate: ["1881", "1863"],
        answer_ids: [&[223, 19, 26, 27, 19, 1], &[223, 19, 26, 25, 21, 1]],
    },
];

fn require(condition: bool, message: &str) -> Result<()> {
    if !condition {
        return Err(io::Error::new(io::ErrorKind::InvalidData, message).into());
    }
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn authenticated(path: &Path, hash: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(
        sha(&bytes) == hash,
        &format!("digest mismatch for {}", path.display()),
    )?;
    Ok(bytes)
}

fn text(value: &Value) -> Result<&str> {
    value.as_str().ok_or_else(|| "missing TRAIN text".into())
}

fn read_lines(path: &Path, hash: &str) -> Result<Vec<Value>> {
    let bytes = authenticated(path, hash)?;
    let text = std::str::from_utf8(&bytes)?;
    Ok(text
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?)
}

fn write_rows(rows: &[Value]) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    for row in rows {
        serde_json::to_writer(&mut bytes, row)?;
        bytes.push(b'\n');
    }
    Ok(bytes)
}

fn fact_range(passage: &str, fact: &str) -> Result<Range<usize>> {
    let start = passage.find(fact).ok_or("missing fact")?;
    let end = start + fact.len();
    require(
        passage.matches(fact).count() == 1
            && !passage[..start].ends_with(char::is_alphanumeric)
            && !passage[end..].starts_with(char::is_alphanumeric),
        "fact surface is ambiguous or not a standalone word",
    )?;
    Ok(start..end)
}

struct Context {
    passage: String,
    values: [&'static str; 2],
    facts: [Range<usize>; 2],
}

fn contexts(passage: &str, spec: &Passage) -> Result<[Context; 3]> {
    let facts = [
        fact_range(passage, spec.original[0])?,
        fact_range(passage, spec.original[1])?,
    ];
    require(facts[0].end < facts[1].start, "unordered original facts")?;
    let make = |values: [&'static str; 2]| -> Result<Context> {
        let updated = format!(
            "{}{}{}{}{}",
            &passage[..facts[0].start],
            values[0],
            &passage[facts[0].end..facts[1].start],
            values[1],
            &passage[facts[1].end..],
        );
        let ranges = [
            fact_range(&updated, values[0])?,
            fact_range(&updated, values[1])?,
        ];
        require(
            updated[..ranges[0].start] == passage[..facts[0].start]
                && updated[ranges[0].end..ranges[1].start] == passage[facts[0].end..facts[1].start]
                && updated[ranges[1].end..] == passage[facts[1].end..],
            "nonfact passage bytes changed",
        )?;
        Ok(Context {
            passage: updated,
            values,
            facts: ranges,
        })
    };
    let a = make([spec.alternate[0], spec.original[1]])?;
    let b = make([spec.original[0], spec.alternate[1]])?;
    let original = Context {
        passage: passage.to_owned(),
        values: spec.original,
        facts,
    };
    Ok([original, a, b])
}

struct Boundary {
    ids: Vec<u32>,
    user: Range<usize>,
    body: String,
    token_bytes: Vec<Range<usize>>,
}

fn boundary(
    tokenizer: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
    context: &Context,
    question: &str,
) -> Result<Boundary> {
    require(
        question.ends_with('?')
            && question.trim() == question
            && !question.contains(['\n', '\r'])
            && context.values.iter().all(|value| {
                !question
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|part| part.eq_ignore_ascii_case(value))
            }),
        "invalid question or literal label leakage",
    )?;
    let body = format!("{} {question}", context.passage);
    let messages = [Message {
        role: "user",
        content: &body,
    }];
    let (encoded, user) = encoder.encode_assistant_prefix_with_user_range(&messages);
    let ordinary = encoder.encode_assistant_prefix(&messages);
    let user = user.ok_or("missing ordinary user range")?;
    require(
        encoded.tokens == ordinary.tokens
            && encoded.emitted_turns == 1
            && encoded.special_token_occurrences == 0
            && encoded.response_mask.iter().all(|&flag| flag == 0)
            && encoded.tokens.first() == Some(&0)
            && encoded.tokens[1..]
                .iter()
                .all(|&id| (2..4096).contains(&id)),
        "invalid original-ID ordinary prefix or user annotation changed input",
    )?;
    let exact = format!(" {body}");
    let mut end = 0;
    let mut token_bytes = Vec::new();
    for &id in &encoded.tokens[user.clone()] {
        let piece = tokenizer.decode_bytes(&[id]);
        let start = end;
        end += piece.len();
        require(
            end > start && exact.as_bytes().get(start..end) == Some(piece.as_slice()),
            "original user token failed byte readback",
        )?;
        token_bytes.push(start..end);
    }
    require(end == exact.len(), "incomplete raw-byte user readback")?;
    Ok(Boundary {
        ids: encoded.tokens,
        user,
        body,
        token_bytes,
    })
}

fn annotate(boundary: &Boundary, source: &Range<usize>) -> Result<Vec<usize>> {
    // v2 inserts one leading user-content space. Overlap keeps every original
    // ID that covers value bytes, including a BPE token fused with that space.
    let start = source.start + 1;
    let end = source.end + 1;
    let mut inside = 0;
    let mut indices = Vec::new();
    for (relative, range) in boundary.token_bytes.iter().enumerate() {
        if range.start < end && start < range.end {
            inside += range.end.min(end) - range.start.max(start);
            indices.push(boundary.user.start + relative);
            require(
                range.end <= end
                    && (range.start >= start
                        || boundary
                            .body
                            .as_bytes()
                            .get(range.start.saturating_sub(1)..source.start)
                            == Some(b" ")),
                "fact token carries bytes outside the value other than one leading space",
            )?;
        }
    }
    require(
        !indices.is_empty() && inside == source.len(),
        "incomplete fact byte coverage",
    )?;
    Ok(indices)
}

struct Completion {
    ids: Vec<u32>,
    response_mask: Vec<u8>,
    answer: Vec<u32>,
}

fn completion(
    encoder: &DialogueEncoder<'_>,
    boundary: &Boundary,
    answer: &str,
) -> Result<Completion> {
    let document = encoder.encode_document(&[
        Message {
            role: "user",
            content: &boundary.body,
        },
        Message {
            role: "assistant",
            content: answer,
        },
    ]);
    let suffix = document
        .tokens
        .strip_prefix(boundary.ids.as_slice())
        .ok_or("answer changed ordinary prefix")?;
    require(
        document.emitted_turns == 2
            && document.special_token_occurrences == 0
            && suffix.last() == Some(&1)
            && suffix[..suffix.len() - 1]
                .iter()
                .all(|&id| (2..4096).contains(&id))
            && document.response_mask[..boundary.ids.len()]
                .iter()
                .all(|&flag| flag == 0)
            && document.response_mask[boundary.ids.len()..]
                .iter()
                .all(|&flag| flag == 1),
        "ordinary answer mask or EOS changed",
    )?;
    Ok(Completion {
        answer: suffix.to_vec(),
        ids: document.tokens,
        response_mask: document.response_mask,
    })
}

fn verify_prior(
    blind: &[Value],
    joins: &[Value],
    row: usize,
    boundary: &Boundary,
    completion: &Completion,
) -> Result<()> {
    let mut offset = 0;
    for (index, join) in joins
        .iter()
        .enumerate()
        .filter(|(_, join)| join["id"] == row)
    {
        let prior: Vec<u32> = serde_json::from_value(blind[index]["prefix"].clone())?;
        require(
            offset < completion.answer.len()
                && blind[index]["id"] == index
                && join["request"] == index
                && join["offset"] == offset
                && join["target"] == completion.answer[offset]
                && prior.as_slice() == &completion.ids[..boundary.ids.len() + offset],
            "re-encoded original boundary disagrees with the sealed 4408 teacher stream",
        )?;
        offset += 1;
    }
    require(
        offset == completion.answer.len(),
        "incomplete sealed 4408 teacher join",
    )
}

struct Row<'a> {
    pair_id: &'a str,
    condition: &'a str,
    requested: usize,
    boundary: &'a Boundary,
    source: &'a [Vec<usize>; 2],
    anchor: usize,
}

impl Row<'_> {
    fn encode(&self, answer: &[u32], rival: &[u32]) -> Result<Value> {
        require(
            answer.get(self.anchor).is_some()
                && rival.get(self.anchor).is_some()
                && answer[..self.anchor] == rival[..self.anchor]
                && answer[self.anchor] != rival[self.anchor]
                && [answer[self.anchor], rival[self.anchor]]
                    .iter()
                    .all(|&id| (2..4096).contains(&id)),
            "target is not the first discriminating non-EOS answer ID",
        )?;
        let input_ids = [&self.boundary.ids[..], &answer[..self.anchor]].concat();
        let loss_index = input_ids.len() - 1;
        require(
            input_ids.len() <= 512
                && self
                    .source
                    .iter()
                    .flatten()
                    .all(|&index| index < loss_index)
                && self.source[0].last() < self.source[1].first(),
            "out-of-bounds input or source/loss overlap",
        )?;
        Ok(json!({
            "pair_id": self.pair_id, "condition": self.condition,
            "requested_slot": SLOTS[self.requested], "input_ids": input_ids,
            "source_indices_a": self.source[0], "source_indices_b": self.source[1],
            "loss_index": loss_index, "target_id": answer[self.anchor], "rival_id": rival[self.anchor],
        }))
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    require(
        args.len() == 4,
        "usage: v4-fact-credit-panel TOKENIZER 4407_TRAIN 4408_TRAIN_DIR NEW_PANEL",
    )?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&authenticated(
        Path::new(&args[0]),
        TOKENIZER,
    )?)
    .ok_or("invalid TRAIN tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let editorial: Value = serde_json::from_slice(&authenticated(Path::new(&args[1]), EDITORIAL)?)?;
    let prior = Path::new(&args[2]);
    let blind = read_lines(&prior.join("blind.jsonl"), BLIND)?;
    let joins = read_lines(&prior.join("joins.jsonl"), JOINS)?;
    require(
        blind.len() == 108 && joins.len() == 108,
        "wrong 4408 TRAIN roster",
    )?;

    let mut main_rows = Vec::new();
    let mut fixed_rows = Vec::new();
    let mut annotations = Vec::new();
    let mut distance_census = Vec::new();
    let mut prior_events = 0;
    let mut prior_unmodified_boundaries = 0;
    for (passage_index, spec) in PASSAGES.iter().enumerate() {
        let variants = contexts(text(&editorial["passages"][spec.name])?, spec)?;
        for (wording, family) in FAMILIES.iter().enumerate() {
            let pair_id = format!("{}/{family}", spec.name);
            let fixed_id = format!("{pair_id}/fixed-a");
            for requested in 0..2 {
                let question = text(&editorial["questions"][spec.questions[requested]][wording])?;
                let original_boundary = boundary(&tokenizer, &encoder, &variants[0], question)?;
                let original_answers = [
                    completion(&encoder, &original_boundary, spec.original[0])?,
                    completion(&encoder, &original_boundary, spec.original[1])?,
                ];
                let anchor = original_answers[0]
                    .answer
                    .iter()
                    .zip(&original_answers[1].answer)
                    .position(|(a, b)| a != b)
                    .ok_or("original answer pair is indistinguishable")?;
                require(
                    anchor == [0, 3][passage_index]
                        && original_answers[requested].answer == spec.answer_ids[requested],
                    "original answer anchor or original answer ID tape changed",
                )?;
                verify_prior(
                    &blind,
                    &joins,
                    4 * wording + 2 * passage_index + requested,
                    &original_boundary,
                    &original_answers[requested],
                )?;
                prior_events += original_answers[requested].answer.len();
                prior_unmodified_boundaries += 1;
                let original_sources = [
                    annotate(&original_boundary, &variants[0].facts[0])?,
                    annotate(&original_boundary, &variants[0].facts[1])?,
                ];
                for (condition, variant) in variants.iter().enumerate() {
                    let boundary = boundary(&tokenizer, &encoder, variant, question)?;
                    let source = [
                        annotate(&boundary, &variant.facts[0])?,
                        annotate(&boundary, &variant.facts[1])?,
                    ];
                    require(
                        source == original_sources
                            && boundary.ids.len() == original_boundary.ids.len()
                            && boundary
                                .ids
                                .iter()
                                .zip(&original_boundary.ids)
                                .enumerate()
                                .all(|(i, (a, b))| {
                                    a == b || condition > 0 && source[condition - 1].contains(&i)
                                })
                            && (condition == 0
                                || source[condition - 1]
                                    .iter()
                                    .any(|&i| boundary.ids[i] != original_boundary.ids[i])),
                        "edit changed geometry, an outside token or no annotated token",
                    )?;
                    let true_answer = completion(&encoder, &boundary, variant.values[requested])?;
                    let rival_answer =
                        completion(&encoder, &boundary, variant.values[requested ^ 1])?;
                    let same_slot = if condition == requested + 1 {
                        &original_answers[requested].answer
                    } else {
                        &completion(&encoder, &boundary, spec.alternate[requested])?.answer
                    };
                    require(
                        true_answer.answer.len() == original_answers[requested].answer.len()
                            && true_answer.answer[..anchor]
                                == original_answers[requested].answer[..anchor]
                            && (true_answer.answer != original_answers[requested].answer)
                                == (condition == requested + 1)
                            && (rival_answer.answer != original_answers[requested ^ 1].answer)
                                == (condition == (requested ^ 1) + 1)
                            && same_slot[..anchor] == true_answer.answer[..anchor]
                            && same_slot[anchor] != true_answer.answer[anchor],
                        "slot independence, teacher-prefix stability or answer length changed",
                    )?;
                    let row = Row {
                        pair_id: &pair_id,
                        condition: CONDITIONS[condition],
                        requested,
                        boundary: &boundary,
                        source: &source,
                        anchor,
                    };
                    let device = row.encode(&true_answer.answer, &rival_answer.answer)?;
                    let loss_index = boundary.ids.len() + anchor - 1;
                    let single_target = boundary.ids.len() + anchor;
                    let single_mask: Vec<_> = (0..true_answer.ids.len())
                        .map(|position| u8::from(position == single_target))
                        .collect();
                    require(
                        device["loss_index"] == loss_index
                            && true_answer.ids[single_target] == true_answer.answer[anchor]
                            && true_answer.response_mask[single_target] == 1
                            && source
                                .iter()
                                .flatten()
                                .all(|&i| true_answer.response_mask[i] == 0 && single_mask[i] == 0)
                            && single_mask.iter().filter(|&&bit| bit == 1).count() == 1,
                        "source leaked into answer supervision or single-target alignment changed",
                    )?;
                    let fixed = if wording == 0 {
                        let fixed_row = Row {
                            pair_id: &fixed_id,
                            ..row
                        }
                        .encode(&original_answers[0].answer, &original_answers[1].answer)?;
                        require(
                            fixed_row["input_ids"] == device["input_ids"]
                                && fixed_row["loss_index"] == device["loss_index"],
                            "fixed-target diagnostic changed teacher input or destination",
                        )?;
                        fixed_rows.push(fixed_row.clone());
                        Some(fixed_row)
                    } else {
                        None
                    };
                    if condition == 0 {
                        distance_census.push(json!({
                            "pair_id": pair_id, "requested_slot": SLOTS[requested], "input_length": loss_index + 1,
                            "answer_prefix_length": anchor,
                            "source_a_distances": source[0].iter().map(|i| loss_index - i).collect::<Vec<_>>(),
                            "source_b_distances": source[1].iter().map(|i| loss_index - i).collect::<Vec<_>>(),
                        }));
                    }
                    annotations.push(json!({
                        "device_row": device, "fixed_target_device_row": fixed,
                        "messages": [{"role":"user","content":boundary.body}],
                        "ordinary_prefix_ids": boundary.ids,
                        "ordinary_document_ids": true_answer.ids, "ordinary_response_mask": true_answer.response_mask,
                        "single_target_mask": single_mask, "first_discriminating_answer_offset": anchor,
                        "source_byte_range_a": [variant.facts[0].start, variant.facts[0].end],
                        "source_byte_range_b": [variant.facts[1].start, variant.facts[1].end],
                        "fact_surface_a": variant.values[0], "fact_surface_b": variant.values[1],
                        "same_slot_counterfactual_id": same_slot[anchor], "other_fact_id": rival_answer.answer[anchor],
                    }));
                    main_rows.push(device);
                }
            }
        }
    }
    let unique: BTreeSet<Vec<u32>> = main_rows
        .iter()
        .map(|row| serde_json::from_value(row["input_ids"].clone()))
        .collect::<std::result::Result<_, _>>()?;
    require(
        main_rows.len() == 36
            && unique.len() == 36
            && fixed_rows.len() == 12
            && prior_unmodified_boundaries == 12
            && prior_events == 54,
        "unexpected fact probe cohort, original join census or duplicate rows",
    )?;
    let main_bytes = write_rows(&main_rows)?;
    let fixed_bytes = write_rows(&fixed_rows)?;
    let annotation_bytes = write_rows(&annotations)?;
    let mut census = serde_json::to_vec_pretty(&json!({
        "schema": "uor-r4.4410-train-fact-credit-panel/1",
        "inputs": {"tokenizer_sha256": TOKENIZER, "dialogue_protocol": protocol.identity()?,
            "4407_editorial_train_sha256": EDITORIAL, "4408_train_blind_sha256": BLIND, "4408_train_joins_sha256": JOINS},
        "rows": {"true_target": 36, "fixed_target_canonical": 12, "prior_unmodified_boundaries_verified": 12,
            "prior_unmodified_teacher_events_verified": 54, "rows_per_condition_per_requested_slot": 6,
            "natural_same_target_rival_only_edit_pairs": 12, "fixed_target_same_condition_question_pairs": 6,
            "single_target_masks_verified": 36, "exact_source_and_loss_distance_matched_edit_to_original": 24},
        "outputs": {"train_probes_sha256": sha(&main_bytes), "fixed_target_probes_sha256": sha(&fixed_bytes),
            "annotations_sha256": sha(&annotation_bytes)},
        "distances": distance_census,
    }))?;
    census.push(b'\n');
    let out = Path::new(&args[3]);
    fs::create_dir(out)?;
    let mut manifest = String::new();
    for (file, bytes) in [
        ("train-probes.jsonl", main_bytes),
        ("fixed-target-probes.jsonl", fixed_bytes),
        ("annotations.jsonl", annotation_bytes),
        ("census.json", census),
    ] {
        fs::write(out.join(file), &bytes)?;
        manifest.push_str(&format!("{}  {file}\n", sha(&bytes)));
    }
    fs::write(out.join("members.sha256"), &manifest)?;
    fs::write(
        out.join("SEALED"),
        format!("{}  members.sha256\n", sha(manifest.as_bytes())),
    )?;
    Ok(())
}
