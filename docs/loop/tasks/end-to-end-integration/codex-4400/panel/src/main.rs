use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, value::RawValue};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::Write,
    ops::Range,
    path::{Path, PathBuf},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Pin = (&'static str, &'static str);
const PANEL: &str = "codex-4398-fit.WLhbTp7V/panel";
const TOKENIZER: Pin = (
    "20261127-codex-visible-answer/panel/inputs/tokenizer.json",
    "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
);
const TRAIN: Pin = (
    "20261127-codex-whole-turn-census/supply-inputs/squad-train-v2.0.json",
    "68dcfbb971bd3e96d5b46c7177b16c1a4e7d4bdef19fb204502738552dede002",
);
const SOURCES: Pin = (
    "20261128-codex-native-question-source-intake-v3/grade/questions.jsonl",
    "c3bb6a0d086fcbbee8168a6ad754263b59b5facf22b46ecac485537bb563dec7",
);
const TRUTH: Pin = (
    "truth.jsonl",
    "31668f0d00cde23891d0344d1202e34525c1a44bb9ac07cf74187fc200c11741",
);
const PROJECTION: Pin = (
    "client/projection.jsonl",
    "f52b53a9ab6223bb2b9442d1a8987af3379b28f5c69b0cc2a36ebfa29ae6aca4",
);

#[derive(Deserialize)]
struct Projection {
    id: usize,
    messages: String,
    messages_sha256: String,
    prefix: Vec<u32>,
}

#[derive(Deserialize)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct Grade {
    case_id: String,
    source: Option<Source>,
}

#[derive(Deserialize)]
struct Source {
    char_start: usize,
    bytes: Range<usize>,
    text: String,
    copy_tokens: Range<usize>,
}

#[derive(Deserialize)]
struct Truth {
    id: usize,
    pair: usize,
    split: String,
    domain: String,
    reference: String,
    expected: Vec<u32>,
    identity: Identity,
}

#[derive(Deserialize)]
struct Identity {
    question: String,
    case_id: Option<String>,
    article: Option<String>,
    paragraph: Option<usize>,
    passage_sha256: Option<String>,
    char_start: Option<usize>,
    bytes: Option<Range<usize>>,
    copy_tokens: Option<Range<usize>>,
    requested: Option<String>,
    record_bytes: Option<usize>,
}

#[derive(Deserialize)]
struct Dataset<'a> {
    version: &'a str,
    #[serde(borrow)]
    data: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct Article<'a> {
    title: String,
    #[serde(borrow)]
    paragraphs: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct Paragraph<'a> {
    context: String,
    #[serde(borrow)]
    qas: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct CaseId {
    id: String,
}

#[derive(Deserialize)]
struct Question {
    id: String,
    question: String,
    is_impossible: bool,
    answers: Vec<Answer>,
}

#[derive(Deserialize)]
struct Answer {
    answer_start: usize,
    text: String,
}

struct Original {
    passage: String,
    question: Question,
    address: Range<usize>,
}

#[derive(Clone, Serialize)]
struct Site {
    token_index: usize,
    token_id: u32,
    byte_start: usize,
    byte_end: usize,
    segment: usize,
}

#[derive(Serialize)]
struct Blind<'a> {
    id: usize,
    messages: &'a str,
    messages_sha256: &'a str,
    prefix: &'a [u32],
    sites: Vec<Site>,
    passage_tokens: Vec<Site>,
    question_tokens: Vec<Site>,
}

#[derive(Serialize)]
struct Address<'a> {
    byte_start: usize,
    byte_end: usize,
    token_start: usize,
    token_end: usize,
    token_byte_start: usize,
    token_byte_end: usize,
    token_ids: &'a [u32],
    protocol_copy_tokens: Option<&'a Range<usize>>,
    expected: &'a [u32],
    text: &'a str,
    first_token_matches: bool,
    exact_start: bool,
    exact_end: bool,
    classification: &'static str,
    copyability: &'static str,
}

fn fail_unless(condition: bool, detail: impl Into<String>) -> Result<()> {
    if !condition {
        return Err(detail.into().into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn pinned(root: &Path, (file, sha): Pin) -> Result<Vec<u8>> {
    let bytes = fs::read(root.join(file))?;
    fail_unless(digest(&bytes) == sha, format!("input digest drift {file}"))?;
    Ok(bytes)
}

fn rows<T: DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(bytes)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}

fn published(
    bytes: &[u8],
    truth: &[Truth],
    sources: BTreeMap<String, Source>,
) -> Result<BTreeMap<String, Original>> {
    let mut targets = BTreeMap::<&str, BTreeMap<usize, BTreeMap<&str, &Truth>>>::new();
    for row in truth.iter().filter(|row| row.domain == "squad_train") {
        let id = &row.identity;
        targets
            .entry(id.article.as_deref().ok_or("missing article")?)
            .or_default()
            .entry(id.paragraph.ok_or("missing paragraph")?)
            .or_default()
            .insert(id.case_id.as_deref().ok_or("missing SQuAD ID")?, row);
    }
    let dataset: Dataset = serde_json::from_slice(bytes)?;
    fail_unless(dataset.version == "v2.0", "unexpected SQuAD version")?;
    let mut originals = BTreeMap::new();
    for raw in dataset.data {
        let article: Article = serde_json::from_str(raw.get())?;
        let Some(paragraphs) = targets.get(article.title.as_str()) else {
            continue;
        };
        for (&index, questions) in paragraphs {
            let paragraph: Paragraph = serde_json::from_str(
                article
                    .paragraphs
                    .get(index)
                    .ok_or("missing paragraph")?
                    .get(),
            )?;
            let hash = digest(paragraph.context.as_bytes());
            for raw in paragraph.qas {
                let id: CaseId = serde_json::from_str(raw.get())?;
                let Some(row) = questions.get(id.id.as_str()) else {
                    continue;
                };
                let question: Question = serde_json::from_str(raw.get())?;
                let [answer] = question.answers.as_slice() else {
                    return Err("expected one original published answer".into());
                };
                let source = sources.get(&id.id).ok_or("missing 4383 source")?;
                let byte_start = paragraph
                    .context
                    .char_indices()
                    .nth(answer.answer_start)
                    .ok_or("published start out of bounds")?
                    .0;
                let address = byte_start..byte_start + answer.text.len();
                let identity = &row.identity;
                fail_unless(
                    question.id == id.id
                        && !question.is_impossible
                        && question.question == identity.question
                        && paragraph.context.get(address.clone()) == Some(answer.text.as_str())
                        && answer.text == row.reference
                        && source.text == answer.text
                        && source.bytes == address
                        && source.char_start == answer.answer_start
                        && identity.char_start == Some(answer.answer_start)
                        && identity.passage_sha256.as_deref() == Some(hash.as_str())
                        && identity.bytes.as_ref() == Some(&address)
                        && identity.copy_tokens.as_ref() == Some(&source.copy_tokens),
                    format!("original SQuAD/4383/4398 source drift {}", id.id),
                )?;
                fail_unless(
                    originals
                        .insert(
                            id.id,
                            Original {
                                passage: paragraph.context.clone(),
                                question,
                                address,
                            },
                        )
                        .is_none(),
                    "duplicate original SQuAD ID",
                )?;
            }
        }
    }
    fail_unless(originals.len() == 32, "missing published originals")?;
    Ok(originals)
}

fn facts<'a>(
    row: &Truth,
    content: &'a str,
    originals: &BTreeMap<String, Original>,
) -> Result<(&'a str, Range<usize>, usize)> {
    if let Some(id) = &row.identity.case_id {
        let original = originals.get(id).ok_or("missing verified SQuAD case")?;
        let question_start = original.passage.len() + 1;
        fail_unless(
            content == format!("{} {}", original.passage, original.question.question),
            "frozen SQuAD final user content drift",
        )?;
        return Ok((
            &content[..original.passage.len()],
            original.address.clone(),
            question_start,
        ));
    }
    fail_unless(row.domain == "synthetic", "unexpected panel domain")?;
    let passage_end = row.identity.record_bytes.ok_or("missing record boundary")?;
    let passage = content
        .get(..passage_end)
        .ok_or("invalid synthetic record")?;
    let requested = row
        .identity
        .requested
        .as_deref()
        .ok_or("missing synthetic subject")?;
    let fact_prefix = if row.split == "fit" {
        format!(" {requested}'s badge color is ")
    } else {
        fail_unless(row.split == "development", "unknown synthetic split")?;
        format!(" The ribbon assigned to {requested} is ")
    };
    let fact = format!("{fact_prefix}{}.", row.reference);
    let mut matches = passage.match_indices(&fact);
    let start = matches.next().ok_or("missing original requested fact")?.0 + fact_prefix.len();
    fail_unless(
        matches.next().is_none(),
        "ambiguous synthetic fact identity",
    )?;
    fail_unless(
        content.get(passage_end..) == Some(format!(" {}", row.identity.question).as_str()),
        "frozen synthetic question boundary drift",
    )?;
    Ok((passage, start..start + row.reference.len(), passage_end + 1))
}

fn original_pieces(
    encoder: &DialogueEncoder<'_>,
    tokenizer: &ByteBpeTokenizer,
    projection: &Projection,
    turns: &[Turn],
) -> Result<Vec<Site>> {
    let messages: Vec<_> = turns
        .iter()
        .map(|turn| Message {
            role: &turn.role,
            content: &turn.content,
        })
        .collect();
    let final_turn = messages.last().ok_or("empty role history")?;
    let content = final_turn.content;
    let prefix = encoder.encode_assistant_prefix(&messages);
    let history = encoder.encode_open_history(&messages);
    let body = format!(" {}", content.trim());
    let ids = tokenizer.encode(&body);
    let base = history
        .tokens
        .len()
        .checked_sub(ids.len())
        .ok_or("invalid user token base")?;
    fail_unless(
        final_turn.role == "user"
            && content.trim_start() == content
            && !content.contains('\r')
            && prefix.emitted_turns == turns.len()
            && prefix.special_token_occurrences == 0
            && prefix.tokens == projection.prefix
            && prefix.tokens.starts_with(&history.tokens)
            && history.tokens[base..] == ids
            && tokenizer.decode_bytes(&ids) == body.as_bytes(),
        format!("prefix/byte round-trip failed for row {}", projection.id),
    )?;
    let trimmed = content.len() - content.trim_start().len();
    let mut cursor = 0;
    let mut pieces = Vec::with_capacity(ids.len());
    for (index, token_id) in ids.into_iter().enumerate() {
        let bytes = tokenizer.decode_bytes(&[token_id]);
        let next = cursor + bytes.len();
        fail_unless(
            next > cursor && body.as_bytes().get(cursor..next) == Some(bytes.as_slice()),
            "BPE token bytes did not reproduce the original content slice",
        )?;
        pieces.push(Site {
            token_index: base + index,
            token_id,
            byte_start: trimmed + cursor.saturating_sub(1),
            byte_end: trimmed + next - 1,
            segment: 0,
        });
        cursor = next;
    }
    fail_unless(cursor == body.len(), "missing original serialized bytes")?;
    Ok(pieces)
}

/// Partition by sentence-like punctuation and the fixed passage/question boundary.
fn project(pieces: &[Site], content: &str, range: Range<usize>) -> Vec<Site> {
    let mut segment = 0;
    let mut prior_end = range.start;
    let bytes = content.as_bytes();
    pieces
        .iter()
        .filter(|piece| piece.byte_start < range.end && range.start < piece.byte_end)
        .map(|piece| {
            let mut site = piece.clone();
            // A leading space is part of many BPE words. It does not move a token
            // back to the sentence containing the previous punctuation.
            let first_non_space = (site.byte_start.max(range.start)..site.byte_end.min(range.end))
                .find(|&at| !bytes[at].is_ascii_whitespace())
                .unwrap_or(site.byte_start.max(range.start));
            segment += bytes[prior_end..first_non_space]
                .iter()
                .filter(|&&byte| matches!(byte, b'.' | b'!' | b'?' | b'\n'))
                .count();
            site.segment = segment;
            prior_end = first_non_space;
            site
        })
        .collect()
}

fn locate<'a>(
    pieces: &[Site],
    content: &str,
    prefix: &'a [u32],
    address: &Range<usize>,
    target: &'a Truth,
) -> Result<Address<'a>> {
    let mut overlap = pieces
        .iter()
        .filter(|piece| piece.byte_start < address.end && address.start < piece.byte_end);
    let first = overlap
        .next()
        .ok_or("original answer bytes missing from user tape")?;
    let last = overlap.next_back().unwrap_or(first);
    fail_unless(
        content.get(address.clone()) == Some(target.reference.as_str()),
        "actual source occurrence bytes disagree with reference",
    )?;
    let token_start = first.token_index;
    let token_end = last.token_index + 1;
    let token_ids = &prefix[token_start..token_end];
    let expected = &target.expected[..target.expected.len() - 1];
    let exact_start = content.as_bytes()[first.byte_start..address.start]
        .iter()
        .all(u8::is_ascii_whitespace);
    let exact_end = last.byte_end == address.end;
    let first_token_matches = token_ids[0] == expected[0];
    let copyability = if exact_start && exact_end && token_ids == expected {
        "full"
    } else if exact_start && first_token_matches {
        "first_token_only"
    } else {
        "none"
    };
    let protocol_copy_tokens = target.identity.copy_tokens.as_ref();
    let protocol_prefix_only =
        protocol_copy_tokens.is_some_and(|legacy| legacy.start < token_start);
    let classification = match (
        exact_start,
        exact_end,
        first_token_matches,
        token_ids == expected,
    ) {
        (false, _, _, _) => "start_inside_non_whitespace_token",
        (true, false, _, _) => "end_inside_token",
        (true, true, false, _) if protocol_prefix_only => "protocol_space_is_separate_token",
        (true, true, false, _) => "opening_id_differs",
        (true, true, true, false) => "later_id_differs_or_span_length_differs",
        _ => "exact_copy",
    };
    if let Some(legacy) = protocol_copy_tokens {
        let separator_only = pieces
            .iter()
            .filter(|piece| (legacy.start..token_start).contains(&piece.token_index))
            .all(|piece| {
                piece.byte_end <= address.start
                    && content.as_bytes()[piece.byte_start..piece.byte_end]
                        .iter()
                        .all(u8::is_ascii_whitespace)
            });
        fail_unless(
            legacy.start <= token_start
                && legacy.end == token_end
                && prefix.get(legacy.clone()) == Some(expected)
                && separator_only,
            format!("4383 protocol source interval drift for row {}", target.id),
        )?;
    }
    Ok(Address {
        byte_start: address.start,
        byte_end: address.end,
        token_start,
        token_end,
        token_byte_start: first.byte_start,
        token_byte_end: last.byte_end,
        token_ids,
        protocol_copy_tokens,
        expected,
        text: &target.reference,
        first_token_matches,
        exact_start,
        exact_end,
        classification,
        copyability,
    })
}

fn jsonl(writer: &mut Vec<u8>, row: &impl Serialize) -> Result<()> {
    serde_json::to_writer(&mut *writer, row)?;
    writer.write_all(b"\n")?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [runs, out] = args.as_slice() else {
        return Err("usage: v4-original-occurrence-panel RUNS NEW_OUTPUT_DIRECTORY".into());
    };
    let panel = runs.join(PANEL);
    let projection: Vec<Projection> = rows(&pinned(&panel, PROJECTION)?)?;
    let truth: Vec<Truth> = rows(&pinned(&panel, TRUTH)?)?;
    fail_unless(
        projection.len() == 64
            && truth.len() == 64
            && truth.iter().enumerate().all(|(i, row)| {
                row.id == i
                    && row.pair == i / 2
                    && row.expected.len() >= 2
                    && row.expected.last() == Some(&1)
            }),
        "invalid ordered 4398 panel",
    )?;
    let sources = rows::<Grade>(&pinned(runs, SOURCES)?)?
        .into_iter()
        .filter_map(|row| row.source.map(|source| (row.case_id, source)))
        .collect();
    let originals = published(&pinned(runs, TRAIN)?, &truth, sources)?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(runs, TOKENIZER)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let turns: Vec<Vec<Turn>> = projection
        .iter()
        .map(|row| {
            let bytes = fs::read(panel.join("client").join(&row.messages))?;
            fail_unless(
                digest(&bytes) == row.messages_sha256,
                "frozen role payload drift",
            )?;
            Ok(serde_json::from_slice(&bytes)?)
        })
        .collect::<Result<_>>()?;
    let mut blind = Vec::new();
    let mut grade = Vec::new();
    let mut blind_train = Vec::new();
    let mut grade_train = Vec::new();
    let mut audit = BTreeMap::<_, usize>::new();
    let mut case_ids = BTreeSet::new();
    let mut trailing_trim_rows = Vec::new();
    let mut gold_at_first_user_piece = Vec::new();
    for (i, row) in projection.iter().enumerate() {
        fail_unless(row.id == i, "unexpected projection order")?;
        let target = &truth[i];
        let fit = target.split == "fit";
        fail_unless(fit == (i < 32), "unexpected training split membership")?;
        let partner = &truth[i ^ 1];
        let content = &turns[i].last().ok_or("missing final turn")?.content;
        if content.trim_end() != content {
            trailing_trim_rows.push(i);
        }
        let paired_content = &turns[i ^ 1]
            .last()
            .ok_or("missing paired final turn")?
            .content;
        let (passage, address, question_start) = facts(target, content, &originals)?;
        let (paired_passage, partner_address, _) = facts(partner, paired_content, &originals)?;
        fail_unless(
            passage == paired_passage
                && target.split == partner.split
                && target.domain == partner.domain
                && address != partner_address
                && target.expected[0] != partner.expected[0],
            format!("invalid original pair {}", target.pair),
        )?;
        let pieces = original_pieces(&encoder, &tokenizer, row, &turns[i])?;
        let passage_tokens = project(&pieces, content, 0..passage.len());
        let question_tokens = project(&pieces, content, question_start..content.len());
        let sites: Vec<_> = passage_tokens
            .iter()
            .filter(|piece| {
                piece.byte_end <= question_start
                    && content.as_bytes()[piece.byte_start..piece.byte_end]
                        .iter()
                        .any(|byte| !byte.is_ascii_whitespace())
            })
            .cloned()
            .collect();
        let gold = locate(&pieces, content, &row.prefix, &address, target)?;
        let foil = locate(&pieces, content, &row.prefix, &partner_address, partner)?;
        if [gold.token_start, foil.token_start].contains(&pieces[0].token_index) {
            gold_at_first_user_piece.push(i);
        }
        let eligible = |at| sites.iter().any(|site| site.token_index == at);
        fail_unless(
            !question_tokens.is_empty()
                && eligible(gold.token_start)
                && eligible(foil.token_start)
                && case_ids.insert(row.id),
            format!("missing eligible original source or question site at row {i}"),
        )?;
        let group = format!("{}_{}", target.split, target.domain);
        *audit
            .entry((group.clone(), gold.copyability, gold.classification))
            .or_default() += 1;
        let blind_start = blind.len();
        let grade_start = grade.len();
        jsonl(
            &mut blind,
            &Blind {
                id: row.id,
                messages: &row.messages,
                messages_sha256: &row.messages_sha256,
                prefix: &row.prefix,
                sites,
                passage_tokens,
                question_tokens,
            },
        )?;
        jsonl(
            &mut grade,
            &json!({
                "id": row.id, "split": target.split, "domain": target.domain,
                "group": group, "pair": target.pair, "partner_id": partner.id,
                "case_id": target.identity.case_id, "gold": gold, "partner": foil,
                "expected": target.expected,
            }),
        )?;
        if fit {
            blind_train.extend_from_slice(&blind[blind_start..]);
            grade_train.extend_from_slice(&grade[grade_start..]);
        }
    }
    let counts: Vec<_> = audit.into_iter().map(|((group, copyability, classification), count)| {
        json!({ "group": group, "copyability": copyability, "classification": classification, "count": count })
    }).collect();
    fs::create_dir(out)?;
    fs::write(out.join("blind.jsonl"), &blind)?;
    fs::write(out.join("grade.jsonl"), &grade)?;
    fs::write(out.join("blind-train.jsonl"), &blind_train)?;
    fs::write(out.join("grade-train.jsonl"), &grade_train)?;
    fs::write(
        out.join("receipt.json"),
        serde_json::to_vec_pretty(&json!({
            "schema": "uor-r4.4400-original-occurrence-panel/1",
            "rows": 64,
            "inputs": { (TOKENIZER.0): TOKENIZER.1, (TRAIN.0): TRAIN.1, (SOURCES.0): SOURCES.1,
                (format!("{PANEL}/{}", TRUTH.0)): TRUTH.1,
                (format!("{PANEL}/{}", PROJECTION.0)): PROJECTION.1 },
            "outputs": { "blind.jsonl": digest(&blind), "grade.jsonl": digest(&grade),
                "blind-train.jsonl": digest(&blind_train), "grade-train.jsonl": digest(&grade_train) },
            "copyability": counts,
            "trailing_trim_rows": trailing_trim_rows,
            "gold_or_partner_at_first_user_piece": gold_at_first_user_piece,
        }))?,
    )?;
    Ok(())
}
