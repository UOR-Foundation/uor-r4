use super::*;
use serde_json::json;

#[derive(Debug, Deserialize, Serialize)]
struct Annotation {
    answer_start: usize,
    text: String,
}

#[derive(Deserialize)]
struct AnnotatedQuestion {
    is_impossible: bool,
    answers: Vec<Annotation>,
    #[serde(default)]
    plausible_answers: Vec<Annotation>,
}

#[derive(Serialize)]
struct Source {
    char_start: usize,
    bytes: Range<usize>,
    text: String,
    copy_tokens: Range<usize>,
    lexical_tokens: Range<usize>,
    first_id: u32,
    first_lexical_id: u32,
    response_ids: Vec<u32>,
    prior_to_first_lexical_ids: usize,
    opening_id_rivals: Vec<usize>,
    whole_response_id_rivals: Vec<usize>,
    other_exact_mentions: Vec<Range<usize>>,
    other_normalized_mentions: Vec<Range<usize>>,
}

#[derive(Serialize)]
struct QuestionGrade<'a> {
    case_id: &'a str,
    component: &'a str,
    article: &'a str,
    paragraph: usize,
    passage_sha256: &'a str,
    messages_sha256: &'a str,
    prefix_u16le_sha256: &'a str,
    in_4329_roster: bool,
    in_4330_fit: bool,
    passage_in_4330_fit: bool,
    prior_4329_label_review_flag: bool,
    prior_4329_pair_review_flag: bool,
    published_impossible: bool,
    answers: Vec<Annotation>,
    plausible_answers: Vec<Annotation>,
    verified_plausible_bytes: Vec<Range<usize>>,
    source: Option<Source>,
    reasons: BTreeSet<&'static str>,
}

fn annotation_bytes(passage: &str, annotation: &Annotation) -> Option<Range<usize>> {
    let (start, _) = passage.char_indices().nth(annotation.answer_start)?;
    let end = start.checked_add(annotation.text.len())?;
    (!annotation.text.is_empty() && passage.get(start..end) == Some(&annotation.text))
        .then_some(start..end)
}

fn exact_mentions(body: &str, answer: &str) -> Vec<Range<usize>> {
    body.char_indices()
        .filter_map(|(start, _)| {
            body[start..]
                .starts_with(answer)
                .then_some(start..start + answer.len())
        })
        .collect()
}

fn words(text: &str) -> Vec<(String, Range<usize>)> {
    let mut start = None;
    let mut words = Vec::new();
    for (position, character) in text.char_indices() {
        if character.is_alphanumeric() {
            start.get_or_insert(position);
        } else if let Some(start) = start.take() {
            words.push((text[start..position].to_lowercase(), start..position));
        }
    }
    if let Some(start) = start {
        words.push((text[start..].to_lowercase(), start..text.len()));
    }
    words
}

fn normalized_mentions(body: &str, answer: &str, source: &Range<usize>) -> Vec<Range<usize>> {
    let words_in_body = words(body);
    let answer_words = words(answer);
    if answer_words.is_empty() {
        return Vec::new();
    }
    words_in_body
        .windows(answer_words.len())
        .filter(|window| {
            window
                .iter()
                .map(|(word, _)| word)
                .eq(answer_words.iter().map(|(word, _)| word))
        })
        .filter_map(|window| {
            let bytes = window.first()?.1.start..window.last()?.1.end;
            (bytes.start < source.start || bytes.end > source.end).then_some(bytes)
        })
        .collect()
}

fn exact_token_starts(candidates: &[Candidate], needle: &[u32]) -> Vec<usize> {
    candidates
        .windows(needle.len())
        .filter(|window| {
            window
                .iter()
                .map(|candidate| candidate.id)
                .eq(needle.iter().copied())
        })
        .map(|window| window[0].absolute)
        .collect()
}

fn direct_source(
    tokenizer: &ByteBpeTokenizer,
    row: &Inventory,
    annotation: &Annotation,
    bytes: Range<usize>,
) -> Result<std::result::Result<Source, &'static str>> {
    let body = &row.messages[0].content;
    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
    let complete = protocol.bind(tokenizer)?.encode_document(&[
        Message {
            role: "user",
            content: body,
        },
        Message {
            role: "assistant",
            content: &annotation.text,
        },
    ]);
    let Some(tail) = complete.tokens.strip_prefix(row.prefix.as_slice()) else {
        return Ok(Err("reference_changed_ordinary_prefix"));
    };
    let Some(response) = tail.strip_suffix(&[protocol.eos_id]) else {
        return Ok(Err("reference_missing_canonical_eos"));
    };
    let canonical = format!(" {}", annotation.text);
    let decoded = tokenizer.decode_bytes(response);
    if response.is_empty()
        || complete.emitted_turns != 2
        || complete.special_token_occurrences != 0
        || complete.response_mask[row.prefix.len()..]
            .iter()
            .any(|&bit| bit != 1)
        || decoded != canonical.as_bytes()
    {
        return Ok(Err("reference_failed_canonical_response_roundtrip"));
    }
    let Some(lexical_offset) = response
        .iter()
        .position(|&id| tokenizer.decode_bytes(&[id]) != b" ")
    else {
        return Ok(Err("empty_lexical_response"));
    };
    let serialized_source = format!(" {}", body.trim());
    let trim = body.len() - body.trim_start().len();
    let Some(start) = bytes.start.checked_sub(trim) else {
        return Ok(Err("annotation_outside_serialized_user_content"));
    };
    let Some(end) = bytes
        .end
        .checked_sub(trim)
        .and_then(|value| value.checked_add(1))
    else {
        return Ok(Err("annotation_outside_serialized_user_content"));
    };
    if serialized_source.as_bytes().get(start..end) != Some(canonical.as_bytes()) {
        return Ok(Err("annotation_requires_contextual_leading_space"));
    }
    let Some(first) = row
        .candidates
        .iter()
        .position(|candidate| candidate.serialized_bytes.start == start)
    else {
        return Ok(Err("copy_start_inside_original_token"));
    };
    let Some(last) = row
        .candidates
        .iter()
        .position(|candidate| candidate.serialized_bytes.end == end)
    else {
        return Ok(Err("copy_end_inside_original_token"));
    };
    let Some(interval) = row.candidates.get(first..=last) else {
        return Ok(Err("copy_token_interval_invalid"));
    };
    if !interval
        .iter()
        .map(|token| token.id)
        .eq(response.iter().copied())
    {
        return Ok(Err("copy_requires_contextual_reencoding"));
    }
    let [copy_start, copy_end] = [interval[0].absolute, row.candidates[last].absolute + 1];
    let copy_tokens = copy_start..copy_end;
    let lexical_tokens = interval[lexical_offset].absolute..copy_end;
    let first_id = response[0];
    let first_lexical_id = response[lexical_offset];
    let opening_id_rivals = row
        .candidates
        .iter()
        .filter(|candidate| candidate.id == first_id && candidate.absolute != copy_start)
        .map(|candidate| candidate.absolute)
        .collect();
    let whole_response_id_rivals = exact_token_starts(&row.candidates, response)
        .into_iter()
        .filter(|&position| position != copy_start)
        .collect();
    let other_exact_mentions = exact_mentions(body, &annotation.text)
        .into_iter()
        .filter(|other| *other != bytes)
        .collect();
    let other_normalized_mentions = normalized_mentions(body, &annotation.text, &bytes);
    Ok(Ok(Source {
        char_start: annotation.answer_start,
        bytes,
        text: annotation.text.clone(),
        copy_tokens,
        lexical_tokens,
        first_id,
        first_lexical_id,
        response_ids: response.to_vec(),
        prior_to_first_lexical_ids: lexical_offset,
        opening_id_rivals,
        whole_response_id_rivals,
        other_exact_mentions,
        other_normalized_mentions,
    }))
}

fn grade_question<'a>(
    tokenizer: &ByteBpeTokenizer,
    row: &'a Inventory,
    passage: &str,
    annotated: AnnotatedQuestion,
    prior_4329_pair_review_flag: bool,
) -> Result<QuestionGrade<'a>> {
    let mut reasons = BTreeSet::new();
    let verified_plausible_bytes: Vec<_> = annotated
        .plausible_answers
        .iter()
        .filter_map(|annotation| annotation_bytes(passage, annotation))
        .collect();
    if annotated.is_impossible {
        reasons.insert("published_impossible_unadjudicated");
        if !annotated.answers.is_empty() {
            reasons.insert("published_impossible_has_gold");
        }
        if verified_plausible_bytes.is_empty() {
            reasons.insert("no_verified_published_plausible_distractor");
        }
    } else if annotated.answers.is_empty() {
        reasons.insert("missing_positive_annotation");
    }
    let mut spans = BTreeMap::new();
    for annotation in &annotated.answers {
        if annotation.text.trim() != annotation.text || annotation.text.trim().is_empty() {
            reasons.insert("noncanonical_annotation_whitespace");
        }
        match annotation_bytes(passage, annotation) {
            Some(span) => {
                spans.insert((span.start, span.end), annotation);
            }
            None => {
                reasons.insert("annotation_does_not_match_original_scalar_and_bytes");
            }
        }
    }
    if spans.len() > 1 {
        reasons.insert("competing_annotated_intervals");
    }
    let mut source = None;
    if !annotated.is_impossible && spans.len() == 1 {
        let ((start, end), annotation) = spans.into_iter().next().ok_or("expected unique span")?;
        match direct_source(tokenizer, row, annotation, start..end)? {
            Ok(direct) => {
                if !direct.other_exact_mentions.is_empty() {
                    reasons.insert("other_exact_text_mention_in_user_turn");
                }
                if !direct.other_normalized_mentions.is_empty() {
                    reasons.insert("other_normalized_mention_in_user_turn");
                }
                if !direct.whole_response_id_rivals.is_empty() {
                    reasons.insert("other_whole_reply_id_sequence_in_user_turn");
                }
                if direct.copy_tokens.start < row.search_first_id {
                    reasons.insert("copy_start_outside_last_192_prefix_ids");
                }
                source = Some(direct);
            }
            Err(reason) => {
                reasons.insert(reason);
                if exact_mentions(&row.messages[0].content, &annotation.text).len() > 1 {
                    reasons.insert("other_exact_text_mention_in_user_turn");
                }
                if !normalized_mentions(&row.messages[0].content, &annotation.text, &(start..end))
                    .is_empty()
                {
                    reasons.insert("other_normalized_mention_in_user_turn");
                }
            }
        }
    }
    Ok(QuestionGrade {
        case_id: &row.case_id,
        component: &row.component,
        article: &row.article,
        paragraph: row.paragraph,
        passage_sha256: &row.passage_sha256,
        messages_sha256: &row.messages_sha256,
        prefix_u16le_sha256: &row.prefix_u16le_sha256,
        in_4329_roster: row.in_4329_roster,
        in_4330_fit: row.in_4330_fit,
        passage_in_4330_fit: row.passage_in_4330_fit,
        prior_4329_label_review_flag: FLAGGED_4329.contains(&row.case_id.as_str()),
        prior_4329_pair_review_flag,
        published_impossible: annotated.is_impossible,
        answers: annotated.answers,
        plausible_answers: annotated.plausible_answers,
        verified_plausible_bytes,
        source,
        reasons,
    })
}

#[derive(Serialize)]
struct PairGrade<'a> {
    pair_id: &'a str,
    case_ids: &'a [String; 2],
    component: &'a str,
    article: &'a str,
    paragraph: usize,
    passage_sha256: &'a str,
    accepted: bool,
    reasons: BTreeSet<&'static str>,
    side_reasons: [&'a BTreeSet<&'static str>; 2],
    both_published_positive: bool,
    same_annotated_start: Option<bool>,
    same_copy_token_start: Option<bool>,
    overlapping_annotation_bytes: Option<bool>,
    same_opening_id: Option<bool>,
    same_lexical_opening_id: Option<bool>,
}

fn grade_pair<'a>(
    pair: &'a Pair,
    first: &'a QuestionGrade<'a>,
    second: &'a QuestionGrade<'a>,
) -> Result<PairGrade<'a>> {
    require(
        first.component == pair.component
            && first.component == second.component
            && first.article == second.article
            && first.paragraph == second.paragraph
            && first.passage_sha256 == second.passage_sha256,
        "graded questions do not share original paragraph identity",
    )?;
    let sources = first.source.as_ref().zip(second.source.as_ref());
    let annotated = (first.answers.len() == 1 && second.answers.len() == 1)
        .then(|| (&first.answers[0], &second.answers[0]));
    let same_annotated_start = annotated.map(|(a, b)| a.answer_start == b.answer_start);
    let same_copy_token_start = sources.map(|(a, b)| a.copy_tokens.start == b.copy_tokens.start);
    let overlapping_annotation_bytes =
        sources.map(|(a, b)| a.bytes.start < b.bytes.end && b.bytes.start < a.bytes.end);
    let same_opening_id = sources.map(|(a, b)| a.first_id == b.first_id);
    let same_lexical_opening_id = sources.map(|(a, b)| a.first_lexical_id == b.first_lexical_id);
    let mut reasons: BTreeSet<_> = first.reasons.union(&second.reasons).copied().collect();
    if same_annotated_start == Some(true) {
        reasons.insert("same_annotated_original_start");
    }
    if same_copy_token_start == Some(true) {
        reasons.insert("same_direct_copy_original_start");
    }
    if sources.is_none() {
        reasons.insert("missing_direct_source_on_one_or_both_sides");
    }
    Ok(PairGrade {
        pair_id: &pair.pair_id,
        case_ids: &pair.case_ids,
        component: &pair.component,
        article: first.article,
        paragraph: first.paragraph,
        passage_sha256: first.passage_sha256,
        accepted: reasons.is_empty(),
        reasons,
        side_reasons: [&first.reasons, &second.reasons],
        both_published_positive: !first.published_impossible && !second.published_impossible,
        same_annotated_start,
        same_copy_token_start,
        overlapping_annotation_bytes,
        same_opening_id,
        same_lexical_opening_id,
    })
}

pub(super) fn write_fit(
    output: &Path,
    tokenizer: &ByteBpeTokenizer,
    selected: &[Selected],
    frozen: &Freeze,
    freeze_sha256: &str,
) -> Result<()> {
    let inputs: BTreeMap<_, _> = frozen
        .inventories
        .iter()
        .filter(|row| row.partition == Partition::Fit)
        .map(|row| (row.case_id.as_str(), row))
        .collect();
    let mut question_grades = Vec::with_capacity(inputs.len());
    let mut question_counts = Counts::new();
    let mut question_rejections = Counts::new();
    for row in selected {
        let prior_4329_pair_review_flag = row
            .roster_ids
            .iter()
            .any(|id| FLAGGED_4329.contains(&id.as_str()));
        for (question, annotations) in &row.questions {
            let Some(&input) = inputs.get(question.id.as_str()) else {
                continue;
            };
            let annotated = serde_json::from_str(annotations.get())?;
            let grade = grade_question(
                tokenizer,
                input,
                &row.passage,
                annotated,
                prior_4329_pair_review_flag,
            )?;
            count(
                &mut question_counts,
                if grade.published_impossible {
                    "published_impossible"
                } else {
                    "published_positive"
                },
                1,
            );
            if grade.source.is_some() {
                count(&mut question_counts, "direct_source_before_ambiguity", 1);
            }
            if grade.reasons.is_empty() {
                count(&mut question_counts, "eligible_supported_questions", 1);
            }
            for reason in &grade.reasons {
                count(&mut question_rejections, reason, 1);
            }
            question_grades.push(grade);
        }
    }
    require(
        question_grades.len() == inputs.len(),
        "question grading did not conserve frozen fit inputs",
    )?;
    let by_id: BTreeMap<_, _> = question_grades
        .iter()
        .map(|row| (row.case_id, row))
        .collect();
    let mut pair_grades = Vec::new();
    let mut pair_totals = Counts::new();
    let mut pair_rejections = Counts::new();
    let mut accepted_inputs = BTreeSet::new();
    let mut accepted_passages = BTreeSet::new();
    let mut accepted_components = BTreeSet::new();
    let mut same_opening_passages = BTreeSet::new();
    let mut same_opening_components = BTreeSet::new();
    for pair in frozen
        .pairs
        .iter()
        .filter(|pair| pair.partition == Partition::Fit)
    {
        let [first, second] = pair.case_ids.each_ref().map(|id| by_id.get(id.as_str()));
        let grade = grade_pair(
            pair,
            first.ok_or("missing first frozen question grade")?,
            second.ok_or("missing second frozen question grade")?,
        )?;
        count(&mut pair_totals, "graded_fit_pairs", 1);
        if grade.both_published_positive {
            count(&mut pair_totals, "both_published_positive", 1);
        }
        if grade.same_annotated_start == Some(true) {
            count(&mut pair_totals, "same_annotated_original_start", 1);
        }
        if grade.same_copy_token_start == Some(true) {
            count(&mut pair_totals, "same_direct_copy_original_start", 1);
        }
        if grade.accepted {
            count(&mut pair_totals, "eligible_supported_pairs", 1);
            accepted_inputs.extend(grade.case_ids.each_ref().map(String::as_str));
            accepted_passages.insert(grade.passage_sha256);
            accepted_components.insert(grade.component);
            if grade.same_opening_id == Some(true) {
                count(&mut pair_totals, "eligible_same_opening_id", 1);
                same_opening_passages.insert(grade.passage_sha256);
                same_opening_components.insert(grade.component);
            } else {
                count(&mut pair_totals, "eligible_different_opening_id", 1);
            }
            if grade.same_lexical_opening_id == Some(true) {
                count(&mut pair_totals, "eligible_same_lexical_opening_id", 1);
            }
            if grade.overlapping_annotation_bytes == Some(true) {
                count(&mut pair_totals, "eligible_overlapping_annotation_bytes", 1);
            }
            let exposure = grade
                .case_ids
                .iter()
                .filter(|id| inputs[id.as_str()].in_4330_fit)
                .count();
            count(
                &mut pair_totals,
                &format!("eligible_pairs_with_{exposure}_questions_in_prior_4330_fit"),
                1,
            );
        } else {
            count(&mut pair_totals, "rejected_fit_pairs", 1);
        }
        for reason in &grade.reasons {
            count(&mut pair_rejections, reason, 1);
        }
        pair_grades.push(grade);
    }
    require(
        pair_grades.len() == frozen.counts[&Partition::Fit]["frozen_different_question_text_pairs"],
        "pair grading did not conserve frozen fit denominator",
    )?;
    let fit_rows: Vec<_> = pair_grades.iter().filter(|grade| grade.accepted).collect();
    let ordinary_messages: Vec<_> = accepted_inputs
        .iter()
        .map(|id| {
            let row = inputs[id];
            json!({"case_id": row.case_id, "messages": row.messages})
        })
        .collect();
    let files = BTreeMap::from([
        ("questions.jsonl", jsonl(&question_grades)?),
        ("pairs.jsonl", jsonl(&pair_grades)?),
        ("fit-rows.jsonl", jsonl(&fit_rows)?),
        ("ordinary-messages.jsonl", jsonl(&ordinary_messages)?),
    ]);
    let members: BTreeMap<_, _> = files
        .iter()
        .map(|(name, bytes)| (name, sha(bytes)))
        .collect();
    let receipt = json!({
        "format": "codex-4383-fit-grade-v1",
        "input_freeze_sha256": freeze_sha256,
        "fit_questions": question_counts,
        "fit_question_reasons_nonexclusive": question_rejections,
        "fit_pairs": pair_totals,
        "fit_pair_reasons_nonexclusive": pair_rejections,
        "fit_questions_in_eligible_pairs": accepted_inputs.len(),
        "fit_passages_in_eligible_pairs": accepted_passages.len(),
        "fit_components_in_eligible_pairs": accepted_components.len(),
        "fit_passages_in_same_opening_id_pairs": same_opening_passages.len(),
        "fit_components_in_same_opening_id_pairs": same_opening_components.len(),
        "fit_question_denominator": question_grades.len(),
        "internal_reserve_grade": "NOT_RUN",
        "internal_reserve_annotation_access": false,
        "official_dev_access": false,
        "prior_article_reserve_access": false,
        "prior_26_pair_reserve_access": false,
        "members": members,
    });
    fs::create_dir(output)?;
    for (name, bytes) in files {
        write_new(&output.join(name), &bytes)?;
    }
    write_new(&output.join("GRADE.json"), &json_file(&receipt)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_scalar_offset_is_not_a_byte_offset() {
        let disputed = Annotation {
            answer_start: 2,
            text: "x".into(),
        };
        let correct = Annotation {
            answer_start: 1,
            text: "x".into(),
        };
        assert_eq!(annotation_bytes("éx", &disputed), None);
        assert_eq!(annotation_bytes("éx", &correct), Some(2..3));
    }

    #[test]
    fn a_second_case_and_punctuation_variant_is_a_rival() {
        let source = "Saint-Louis";
        let user = "Saint-Louis was described as SAINT LOUIS elsewhere. Was Saint Louis there?";
        assert_eq!(exact_mentions(user, source), vec![0..11]);
        assert_eq!(
            normalized_mentions(user, source, &(0..11)),
            vec![29..40, 56..67]
        );
    }

    #[test]
    fn match_preserves_overlapping_raw_mentions() {
        assert_eq!(exact_mentions("banana", "ana"), vec![1..4, 3..6]);
    }
}
