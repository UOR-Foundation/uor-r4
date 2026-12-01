use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env, fs,
    io::{BufRead, BufReader, BufWriter, Write},
    ops::Range,
    path::Path,
};
use uor_r4_integer::ordinary_p4::split_user_source_question;
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

mod grade;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const TOKENIZER_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const PROJECTION_SHA: &str = "e9e31fb4c76bb49d75cbf4eed1702053b147ca08ecd3afeb9dfedcb3e9a10d7e";
const TRUTH_SHA: &str = "9509732b77384926c1598c58e76464100b7a373dfa668531ff7a33efe6734c32";
const EOS: u32 = 1;
const MAX_SOURCE: usize = 512;
const MAX_QUESTION: usize = 64;
const MAX_SPAN: usize = 31;

#[derive(Deserialize)]
struct Panel<T> {
    rows: Vec<T>,
}

#[derive(Serialize, Deserialize, Clone)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct Ordinary {
    id: u32,
    messages: Vec<Turn>,
    prefix: Vec<u32>,
}

#[derive(Deserialize)]
struct ReleasedTruth {
    id: u32,
    partner_id: u32,
    pair: u32,
    cohort: String,
    domain: String,
    passage_sha256: Option<String>,
    original: Vec<u32>,
    exchanged: Vec<u32>,
    history_evidence: Value,
}

#[derive(Serialize)]
struct Prompt<'a> {
    id: u32,
    messages: &'a [Turn],
}

#[derive(Serialize)]
struct TrainingRow<'a> {
    id: u32,
    source: &'a [u32],
    question: &'a [u32],
    answer: Option<Range<usize>>,
    skip_fit: bool,
}

#[derive(Serialize, Default)]
struct Support {
    published_bytes: Option<Range<usize>>,
    user_tokens: Option<Range<usize>>,
    absolute_tokens: Option<Range<usize>>,
    source_tokens: Option<Range<usize>>,
    span_ids: Vec<u32>,
    opening_id_matches: bool,
    lexical_ids_match: bool,
    reason: Option<&'static str>,
}

#[derive(Serialize)]
struct RowGrade<'a> {
    id: u32,
    partner_id: u32,
    pair: u32,
    cohort: &'a str,
    domain: &'a str,
    original: &'a [u32],
    exchanged: &'a [u32],
    layout: bool,
    layout_reason: Option<&'static str>,
    prefix_u16le_sha256: String,
    exact_layout: bool,
    source_absolute: Option<Range<usize>>,
    question_absolute: Option<Range<usize>>,
    aligned: Support,
    swapped: Support,
    candidate_lengths_valid: bool,
    paired_supervision: bool,
    history_evidence: &'a Value,
}

struct Case<'a> {
    prompt: &'a Ordinary,
    grade: RowGrade<'a>,
    source: Vec<u32>,
    question: Vec<u32>,
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ids_sha(ids: &[u32]) -> String {
    let bytes: Vec<_> = ids
        .iter()
        .flat_map(|&id| (id as u16).to_le_bytes())
        .collect();
    sha(&bytes)
}

fn require(ok: bool, message: impl Into<String>) -> Result<()> {
    if !ok {
        return Err(message.into().into());
    }
    Ok(())
}

fn pinned(path: &Path, digest: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(
        sha(&bytes) == digest,
        format!("SHA-256 mismatch for {}", path.display()),
    )?;
    Ok(bytes)
}

fn read_lines<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    let lines = BufReader::new(fs::File::open(path)?).lines();
    lines
        .map(|line| Ok(serde_json::from_str(&line?)?))
        .collect()
}

fn write_lines(path: &Path, rows: impl IntoIterator<Item = impl Serialize>) -> Result<()> {
    let mut writer = BufWriter::new(
        fs::File::options()
            .write(true)
            .create_new(true)
            .open(path)?,
    );
    for row in rows {
        serde_json::to_writer(&mut writer, &row)?;
        writer.write_all(b"\n")?;
    }
    writer.flush()?;
    Ok(())
}

fn lexical(ids: &[u32]) -> Result<&[u32]> {
    let (last, preceding) = ids.split_last().ok_or("empty reference")?;
    require(
        *last == EOS && !preceding.is_empty() && !preceding.contains(&EOS),
        "invalid reference EOS",
    )?;
    Ok(preceding)
}

fn passage_len(user: &str, passage_sha: &str) -> Result<usize> {
    let mut matches = user.match_indices(' ').filter_map(|(offset, _)| {
        (sha(&user.as_bytes()[..offset]) == passage_sha).then_some(offset)
    });
    let length = matches
        .next()
        .ok_or("published passage not found in ordinary prompt")?;
    require(
        matches.next().is_none(),
        "ambiguous published passage boundary",
    )?;
    Ok(length)
}

fn token_boundaries(tokenizer: &ByteBpeTokenizer, ids: &[u32]) -> Vec<usize> {
    let mut end = 0;
    std::iter::once(0)
        .chain(ids.iter().map(|id| {
            end += tokenizer.decode_bytes(&[*id]).len();
            end
        }))
        .collect()
}

fn absolute(relative: &Range<usize>, origin: usize) -> Range<usize> {
    (origin + relative.start)..(origin + relative.end)
}

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn normalized_boundary(text: &str, offset: usize) -> usize {
    normalize(&text[..offset]).len()
}

fn span(
    row: &ReleasedTruth,
    ids: &[u32],
    bytes: &[u8],
    text: &str,
    boundaries: &[usize],
    origin: usize,
    source: Option<&Range<usize>>,
    expected: &[u32],
) -> Result<Support> {
    let gold: Range<usize> =
        serde_json::from_value(row.history_evidence["own_answer_byte_range"].clone())?;
    require(
        text.get(gold.clone())
            .is_some_and(|answer| !answer.is_empty()),
        "invalid published answer byte span",
    )?;
    let mut support = Support {
        published_bytes: Some(gold.clone()),
        ..Support::default()
    };
    let normalized = normalize(text);
    let trimmed = normalized.trim();
    if bytes != format!(" {trimmed}").as_bytes() {
        support.reason = Some("ordinary_tokenizer_byte_replay_mismatch");
        return Ok(support);
    }
    let trimmed_offset = normalized.len() - normalized.trim_start().len();
    let start = normalized_boundary(text, gold.start).checked_sub(trimmed_offset);
    let end = normalized_boundary(text, gold.end).checked_sub(trimmed_offset);
    let (Some(start), Some(end)) = (start, end) else {
        support.reason = Some("answer_cut_by_role_trim");
        return Ok(support);
    };
    if start >= end || end > trimmed.len() {
        support.reason = Some("answer_cut_by_role_trim");
        return Ok(support);
    }
    // Literal roles v2 inserts a space in front of normalized, trimmed content.
    let written = (start + 1)..(end + 1);
    let expected = lexical(expected)?;
    let mut starts = vec![written.start];
    if bytes.get(written.start - 1) == Some(&b' ') {
        starts.insert(0, written.start - 1);
    }
    let mut candidates = starts
        .into_iter()
        .filter_map(|start| {
            let left = boundaries.binary_search(&start).ok()?;
            let right = boundaries.binary_search(&written.end).ok()?;
            (left < right).then_some(left..right)
        })
        .collect::<Vec<_>>();
    // Choose an exact ordinary-ID replay when both occurrence boundaries are
    // available. Otherwise retain the source occurrence and explicitly grade ID drift.
    candidates.sort_by_key(|range| ids[range.clone()] != *expected);
    let Some(range) = candidates.into_iter().next() else {
        support.reason = Some("answer_cuts_token");
        return Ok(support);
    };
    support.span_ids = ids[range.clone()].to_vec();
    support.opening_id_matches = support.span_ids.first() == expected.first();
    support.lexical_ids_match = support.span_ids == expected;
    support.absolute_tokens = Some(absolute(&range, origin));
    support.user_tokens = Some(range.clone());
    match source {
        Some(src) if src.start <= range.start && range.end <= src.end => {
            let relative = (range.start - src.start)..(range.end - src.start);
            if relative.len() > MAX_SPAN {
                support.reason = Some("span_exceeds_training_bound");
            }
            support.source_tokens = Some(relative);
        }
        Some(_) => support.reason = Some("answer_outside_split_source"),
        None => support.reason = Some("source_layout_abstention"),
    }
    Ok(support)
}

fn build(panel: &Path, tokenizer_path: &Path, out: &Path) -> Result<()> {
    let ordinary: Panel<Ordinary> =
        serde_json::from_slice(&pinned(&panel.join("projection.json"), PROJECTION_SHA)?)?;
    let released: Panel<ReleasedTruth> =
        serde_json::from_slice(&pinned(&panel.join("truth.json"), TRUTH_SHA)?)?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tokenizer_path, TOKENIZER_SHA)?)
            .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    require(
        protocol.eos_id == EOS && protocol.bos_id == 0 && tokenizer.vocab_size() == 4096,
        "wrong product vocabulary",
    )?;
    let keys: BTreeMap<_, _> = released.rows.iter().map(|row| (row.id, row)).collect();
    require(
        keys.len() == 128 && keys.len() == released.rows.len() && ordinary.rows.len() == 128,
        "wrong released denominator",
    )?;
    let mut cases = BTreeMap::new();
    for row in &ordinary.rows {
        let gold = keys.get(&row.id).ok_or("missing row truth")?;
        let partner = keys.get(&gold.partner_id).ok_or("missing partner truth")?;
        let messages: Vec<_> = row
            .messages
            .iter()
            .map(|m| Message {
                role: &m.role,
                content: &m.content,
            })
            .collect();
        let (prefix, user_span) = encoder.encode_assistant_prefix_with_user_range(&messages);
        require(
            prefix.tokens == row.prefix
                && prefix.emitted_turns == messages.len()
                && prefix.special_token_occurrences == 0,
            format!("ordinary prefix drift for {}", row.id),
        )?;
        require(
            partner.partner_id == row.id
                && partner.pair == gold.pair
                && partner.domain == gold.domain
                && partner.cohort == gold.cohort
                && gold.exchanged == partner.original,
            format!("invalid partner relation for {}", row.id),
        )?;
        lexical(&gold.original)?;
        let user_span = user_span.ok_or("missing ordinary current-user range")?;
        let ids = &prefix.tokens[user_span.clone()];
        let split = split_user_source_question(ids, &tokenizer);
        let layout_reason = split.as_ref().err().map(|error| error.name());
        let layout = split.ok();
        let source = layout.as_ref().map(|layout| &layout.source);
        let question = layout.as_ref().map(|layout| &layout.question);
        let mut exact_layout = false;
        let mut aligned = Support::default();
        let mut swapped = Support::default();
        if gold.domain == "squad" {
            let [message] = messages.as_slice() else {
                return Err("SQuAD must have one original user message".into());
            };
            let digest = gold
                .passage_sha256
                .as_deref()
                .ok_or("missing SQuAD passage")?;
            require(
                partner.passage_sha256.as_deref() == Some(digest),
                "partner passage mismatch",
            )?;
            let length = passage_len(message.content, digest)?;
            let bytes = tokenizer.decode_bytes(ids);
            let normalized = normalize(message.content);
            let normalized_passage_end = normalized_boundary(message.content, length)
                .checked_sub(normalized.len() - normalized.trim_start().len())
                .map(|end| end + 1);
            let boundaries = token_boundaries(&tokenizer, ids);
            if let (Some(src), Some(q), Some(passage_end)) =
                (source, question, normalized_passage_end)
            {
                exact_layout = bytes == format!(" {}", normalized.trim()).as_bytes()
                    && boundaries[src.start] == 0
                    && boundaries[src.end] == passage_end
                    && matches!(boundaries[q.start], p if p == passage_end || p == passage_end + 1)
                    && boundaries[q.end] == bytes.len();
            }
            aligned = span(
                gold,
                ids,
                &bytes,
                message.content,
                &boundaries,
                user_span.start,
                source,
                &gold.original,
            )?;
            swapped = span(
                partner,
                ids,
                &bytes,
                message.content,
                &boundaries,
                user_span.start,
                source,
                &gold.exchanged,
            )?;
            for support in [&aligned, &swapped] {
                require(
                    support
                        .published_bytes
                        .as_ref()
                        .is_some_and(|range| range.end <= length),
                    "published answer lies outside passage",
                )?;
            }
        } else {
            require(gold.domain == "d87", "unexpected domain")?;
        }
        let source_ids = source.map(|r| ids[r.clone()].to_vec()).unwrap_or_default();
        let question_ids = question
            .map(|r| ids[r.clone()].to_vec())
            .unwrap_or_else(|| ids.to_vec());
        let candidate_lengths_valid = (1..=MAX_SOURCE).contains(&source_ids.len())
            && (1..=MAX_QUESTION).contains(&question_ids.len());
        let grade = RowGrade {
            id: row.id,
            partner_id: partner.id,
            pair: gold.pair,
            cohort: &gold.cohort,
            domain: &gold.domain,
            original: &gold.original,
            exchanged: &gold.exchanged,
            layout: layout.is_some(),
            layout_reason,
            exact_layout,
            prefix_u16le_sha256: ids_sha(&prefix.tokens),
            source_absolute: source.map(|r| absolute(r, user_span.start)),
            question_absolute: question.map(|r| absolute(r, user_span.start)),
            aligned,
            swapped,
            candidate_lengths_valid,
            paired_supervision: false,
            history_evidence: &gold.history_evidence,
        };
        require(
            cases
                .insert(
                    row.id,
                    Case {
                        prompt: row,
                        grade,
                        source: source_ids,
                        question: question_ids,
                    },
                )
                .is_none(),
            "duplicate ordinary id",
        )?;
    }
    let viable: BTreeMap<_, _> = cases
        .iter()
        .map(|(id, case)| {
            let grade = &case.grade;
            (
                *id,
                grade.candidate_lengths_valid
                    && grade.aligned.reason.is_none()
                    && grade.swapped.reason.is_none()
                    && grade.aligned.source_tokens.is_some()
                    && grade.swapped.source_tokens.is_some(),
            )
        })
        .collect();
    for (id, case) in &mut cases {
        case.grade.paired_supervision = viable[id] && viable[&case.grade.partner_id];
    }
    fs::create_dir(out)?;
    write_lines(
        &out.join("truth.jsonl"),
        cases.values().map(|case| &case.grade),
    )?;
    let mut summary = BTreeMap::new();
    for (cohort, stem) in [("fit", "fit"), ("held", "development")] {
        let rows: Vec<_> = cases
            .values()
            .filter(|case| case.grade.cohort == cohort)
            .collect();
        require(
            rows.iter()
                .filter(|case| case.grade.domain == "squad")
                .count()
                == 32
                && rows.len() == 64,
            "unexpected split size",
        )?;
        write_lines(
            &out.join(format!("{stem}-prompts.jsonl")),
            rows.iter().map(|case| Prompt {
                id: case.prompt.id,
                messages: &case.prompt.messages,
            }),
        )?;
        for (arm, exchanged) in [("aligned", false), ("exchanged", true)] {
            write_lines(
                &out.join(format!("{stem}-{arm}.jsonl")),
                rows.iter().map(|case| {
                    let grade = &case.grade;
                    let answer = if grade.paired_supervision {
                        let support = if exchanged {
                            &grade.swapped
                        } else {
                            &grade.aligned
                        };
                        support.source_tokens.clone()
                    } else {
                        None
                    };
                    // An unrepresentable positive is not a negative label. Supply
                    // a skip flag and retain the exact source for physical replay.
                    let skip = grade.domain == "squad" && !grade.paired_supervision;
                    TrainingRow {
                        id: grade.id,
                        source: &case.source,
                        question: &case.question,
                        answer,
                        skip_fit: skip,
                    }
                }),
            )?;
        }
        let count = |test: &dyn Fn(&RowGrade<'_>) -> bool| {
            rows.iter().filter(|case| test(&case.grade)).count()
        };
        summary.insert(stem, json!({
            "squad": {
                "rows": 32,
                "layout": count(&|g| g.domain == "squad" && g.layout),
                "exact_layout": count(&|g| g.exact_layout),
                "span_has_original_token_boundaries": count(&|g| g.aligned.user_tokens.is_some()),
                "opening_id_compatible": count(&|g| g.aligned.opening_id_matches),
                "all_lexical_ids_compatible": count(&|g| g.aligned.lexical_ids_match),
                "paired_supervision": count(&|g| g.paired_supervision),
            },
            "d87": {
                "rows": 32,
                "layout_false_positive": count(&|g| g.domain == "d87" && g.layout),
                "candidate_lengths_valid": count(&|g| g.domain == "d87" && g.candidate_lengths_valid),
            }
        }));
    }
    let mut members = BTreeMap::new();
    for entry in fs::read_dir(out)? {
        let entry = entry?;
        members.insert(
            entry
                .file_name()
                .into_string()
                .map_err(|_| "non UTF-8 output name")?,
            sha(&fs::read(entry.path())?),
        );
    }
    let manifest = json!({
        "schema": "uor-r4.4403-source-reader-data/1",
        "inputs": {"projection_sha256": PROJECTION_SHA, "truth_sha256": TRUTH_SHA, "tokenizer_sha256": TOKENIZER_SHA},
        "split": summary, "members": members,
    });
    fs::write(
        out.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    println!("{}", serde_json::to_string_pretty(&manifest["split"])?);
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [mode, panel, tokenizer, out] if mode == "build" => build(Path::new(panel), Path::new(tokenizer), Path::new(out)),
        [mode, data, tokenizer, cohort, capture] if mode == "grade" => grade::grade(Path::new(data), Path::new(tokenizer), cohort, Path::new(capture)),
        _ => Err("usage: v4-source-reader-data build PAIRED_PANEL TOKENIZER NEW_DATA | grade DATA TOKENIZER fit|development CAPTURE_JSONL".into()),
    }
}
