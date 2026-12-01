#![forbid(unsafe_code)]

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    io::{self, Write},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TAPE: &str = "6ffd2228957ca42705c17fa995071a8360c5f265b719674f8d0c1990e984e4ee";
const MESSAGES: &str = "4f073db55a86ecf713a5156d3f8cb76b45f90fb10f92e31a243a07f6000333d7";
const COQA: &str = "b0fdb2bc1bd38dd3ca2ce5fa2ac3e02c6288ac914f241ac409a655ffb6619fa6";
const TRAIN: &str = "f96cc65ed0fd76c6cb9f75b5434ef6a0d7edc65d42ec01a4145781e2d2a94f4a";
const V4: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";
const V3: &str = "20262de550c2a96a9cc87a7fecfd178567a11cf58dbd6ad2cb1ffc3e5bddb589";
const V3_CUBIN: &str = "8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713";
const CAP: usize = 32;
const BOS: u32 = 0;
const EOS: u32 = 1;

#[derive(Deserialize)]
struct Article {
    id: u64,
    prefix: Vec<u32>,
    expected: Vec<u32>,
    stratum: String,
    question_sha256: String,
    source_group: [String; 3],
}

#[derive(Deserialize)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct History {
    id: u64,
    messages: Vec<Turn>,
}

#[derive(Deserialize)]
struct Coqa {
    data: Vec<Conversation>,
}

#[derive(Deserialize)]
struct Conversation {
    id: String,
    source: String,
    filename: String,
    story: String,
    questions: Vec<SourceTurn>,
    answers: Vec<SourceTurn>,
}

#[derive(Deserialize)]
struct SourceTurn {
    input_text: String,
    turn_id: usize,
}

#[derive(Deserialize)]
struct Output {
    emitted: Vec<u32>,
    stop: Stop,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    InvalidBos,
    Cap,
}

#[derive(Deserialize)]
struct V4Capture {
    id: u64,
    #[serde(alias = "model_sha256")]
    checkpoint_sha256: String,
    tokenizer_sha256: String,
    tape_sha256: String,
    #[serde(alias = "prefix_sha256")]
    prefix_u16le_sha256: String,
    prefix: Option<Vec<u32>>,
    max_tokens: Option<usize>,
    response_bytes: Vec<u8>,
    #[serde(flatten)]
    output: Output,
}

#[derive(Deserialize)]
struct V3Capture {
    id: u64,
    model_sha256: String,
    tape_sha256: String,
    cubin_sha256: String,
    reference: Vec<u32>,
    stratum: String,
    native: Output,
}

#[derive(Deserialize)]
struct Counts {
    id: u64,
    train_sha256: String,
    held_sha256: String,
    unigram: Vec<u32>,
    successor: Vec<u32>,
}

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.to_owned().into())
    }
}

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn prefix_digest(ids: &[u32]) -> Result<String> {
    let mut hash = Sha256::new();
    for &id in ids {
        hash.update(u16::try_from(id)?.to_le_bytes());
    }
    Ok(hex::encode(hash.finalize()))
}

fn pinned_bytes(path: &str, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(digest(&bytes) == expected, "input SHA-256 mismatch")?;
    Ok(bytes)
}

fn rows<T: DeserializeOwned>(bytes: &[u8], id: impl Fn(&T) -> u64) -> Result<BTreeMap<u64, T>> {
    let mut result = BTreeMap::new();
    for line in std::str::from_utf8(bytes)?.lines() {
        let row = serde_json::from_str(line)?;
        require(result.insert(id(&row), row).is_none(), "duplicate row ID")?;
    }
    Ok(result)
}

fn confirm_history(
    article: &Article,
    history: &History,
    encoder: &DialogueEncoder<'_>,
    vocab: usize,
    unk: u32,
) -> Result<()> {
    let turns = &history.messages;
    require(turns.len() == 5, "wrong historical turn count")?;
    for (i, turn) in turns.iter().enumerate() {
        let role = if i % 2 == 0 { "user" } else { "assistant" };
        require(
            turn.role == role && !turn.content.trim().is_empty(),
            "invalid historical turn",
        )?;
    }
    require(
        digest(turns[4].content.as_bytes()) == article.question_sha256,
        "question digest mismatch",
    )?;
    let history = turns
        .iter()
        .map(|t| Message {
            role: &t.role,
            content: &t.content,
        })
        .collect::<Vec<_>>();
    let encoded = encoder.encode_assistant_prefix(&history);
    require(
        encoded.tokens == article.prefix
            && encoded.emitted_turns == turns.len()
            && encoded.special_token_occurrences == 0
            && encoded.tokens.first() == Some(&BOS)
            && encoded.tokens.iter().filter(|&&token| token == EOS).count() == 2,
        "historical role prefix mismatch",
    )?;
    let lexical = label_content(&article.expected)?;
    require(
        !lexical.is_empty()
            && lexical
                .iter()
                .all(|&id| id > EOS && id != unk && (id as usize) < vocab),
        "invalid reference label tokens",
    )
}

fn confirm_source(
    article: &Article,
    history: &History,
    doc: &Conversation,
    tokenizer: &ByteBpeTokenizer,
) -> Result<()> {
    let normalized = doc
        .story
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect::<String>();
    let normalized = normalized.split_whitespace().collect::<Vec<_>>().join(" ");
    require(
        article.source_group
            == [
                doc.id.clone(),
                format!("{}/{}", doc.source, doc.filename),
                digest(normalized.as_bytes()),
            ],
        "original passage identity mismatch",
    )?;
    let [q1, q2, q3, ..] = &doc.questions[..] else {
        return Err("three original questions required".into());
    };
    let [a1, a2, a3, ..] = &doc.answers[..] else {
        return Err("three original answers required".into());
    };
    require(
        [
            q1.turn_id, a1.turn_id, q2.turn_id, a2.turn_id, q3.turn_id, a3.turn_id,
        ] == [1, 1, 2, 2, 3, 3],
        "original source turn IDs mismatch",
    )?;
    let opening = format!("{}\n\n{}", doc.story, q1.input_text);
    let expected_turns = [
        opening.as_str(),
        &a1.input_text,
        &q2.input_text,
        &a2.input_text,
        &q3.input_text,
    ];
    require(
        history
            .messages
            .iter()
            .map(|turn| turn.content.as_str())
            .eq(expected_turns),
        "original source text does not match historical message bytes",
    )?;
    let answer = a3.input_text.replace("\r\n", "\n").replace('\r', "\n");
    require(
        tokenizer.encode(&format!(" {}", answer.trim())) == label_content(&article.expected)?,
        "reference token IDs differ from original third answer",
    )
}

fn label_content(ids: &[u32]) -> Result<&[u32]> {
    ids.strip_suffix(&[EOS])
        .ok_or_else(|| "reference EOS missing".into())
}

fn output_content(ids: &[u32], stop: Stop, vocab: usize) -> Result<&[u32]> {
    require(
        !ids.is_empty() && ids.len() <= CAP,
        "empty or overlong capture",
    )?;
    let content = match stop {
        Stop::Eos => ids.strip_suffix(&[EOS]),
        Stop::InvalidBos => ids.strip_suffix(&[BOS]),
        Stop::Cap => (ids.len() == CAP).then_some(ids),
    }
    .ok_or("capture stop does not match token stream")?;
    require(
        content.iter().all(|&id| id > EOS && (id as usize) < vocab),
        "stop or out-of-range ID inside capture",
    )?;
    Ok(content)
}

fn mismatch(actual: &[u32], expected: &[u32]) -> Option<usize> {
    actual
        .iter()
        .zip(expected)
        .position(|(a, b)| a != b)
        .or_else(|| (actual.len() != expected.len()).then_some(actual.len().min(expected.len())))
}

fn first_word(bytes: &[u8]) -> Option<&[u8]> {
    bytes
        .split(|c| c.is_ascii_whitespace())
        .find(|word| !word.is_empty())
}

fn first_content(tokenizer: &ByteBpeTokenizer, ids: &[u32]) -> Option<u32> {
    ids.iter().copied().find(|&id| {
        tokenizer
            .decode_bytes(&[id])
            .iter()
            .any(|byte| !byte.is_ascii_whitespace())
    })
}

fn tail_period(content: &[u32]) -> Option<usize> {
    (1..=content.len() / 3).find(|&period| {
        let tail = &content[content.len() - 3 * period..];
        tail[..period] == tail[period..2 * period] && tail[..period] == tail[2 * period..]
    })
}

#[derive(Serialize)]
struct Grade {
    first_emitted_id: bool,
    first_content_id: bool,
    first_word: bool,
    first_wrong: Option<usize>,
    expected_at_first_wrong: Option<u32>,
    emitted_at_first_wrong: Option<u32>,
    stop: Stop,
    premature_eos: bool,
    terminal_repeat_period: Option<usize>,
    exact_ids_eos: bool,
    exact_bytes_eos: bool,
    trimmed_bytes_eos: bool,
}

fn byte_matches(stop: Stop, actual: &[u8], expected: &[u8]) -> (bool, bool) {
    let eos = stop == Stop::Eos;
    (
        eos && actual == expected,
        eos && actual.trim_ascii() == expected.trim_ascii(),
    )
}

fn grade(
    tokenizer: &ByteBpeTokenizer,
    article: &Article,
    ids: &[u32],
    stop: Stop,
    capture: Option<&[u8]>,
) -> Result<Grade> {
    let content = output_content(ids, stop, tokenizer.vocab_size())?;
    let gold = label_content(&article.expected)?;
    let bytes = tokenizer.decode_bytes(content);
    require(
        capture.is_none_or(|stdout| stdout == bytes),
        "client bytes differ from emitted tokens",
    )?;
    let gold_bytes = tokenizer.decode_bytes(gold);
    let gold_id = first_content(tokenizer, gold);
    let wrong = mismatch(ids, &article.expected);
    let (exact_bytes_eos, trimmed_bytes_eos) = byte_matches(stop, &bytes, &gold_bytes);
    Ok(Grade {
        first_emitted_id: ids.first() == article.expected.first(),
        first_content_id: gold_id.is_some() && gold_id == first_content(tokenizer, content),
        first_word: first_word(&gold_bytes).is_some()
            && first_word(&gold_bytes) == first_word(&bytes),
        first_wrong: wrong,
        expected_at_first_wrong: wrong.and_then(|index| article.expected.get(index).copied()),
        emitted_at_first_wrong: wrong.and_then(|index| ids.get(index).copied()),
        stop,
        premature_eos: stop == Stop::Eos && content.len() < gold.len(),
        terminal_repeat_period: tail_period(content),
        exact_ids_eos: stop == Stop::Eos && ids == article.expected,
        exact_bytes_eos,
        trimmed_bytes_eos,
    })
}

#[derive(Default, Serialize)]
struct Totals {
    first_emitted_id: usize,
    first_content_id: usize,
    first_word: usize,
    first_wrong_at: BTreeMap<usize, usize>,
    eos: usize,
    premature_eos: usize,
    cap: usize,
    invalid_bos: usize,
    terminal_repeat: usize,
    exact_ids_eos: usize,
    exact_bytes_eos: usize,
    trimmed_bytes_eos: usize,
    both_switch: usize,
}

impl Totals {
    fn add(&mut self, grade: &Grade) {
        self.first_emitted_id += usize::from(grade.first_emitted_id);
        self.first_content_id += usize::from(grade.first_content_id);
        self.first_word += usize::from(grade.first_word);
        if let Some(index) = grade.first_wrong {
            *self.first_wrong_at.entry(index).or_default() += 1;
        }
        self.eos += usize::from(grade.stop == Stop::Eos);
        self.premature_eos += usize::from(grade.premature_eos);
        self.cap += usize::from(grade.stop == Stop::Cap);
        self.invalid_bos += usize::from(grade.stop == Stop::InvalidBos);
        self.terminal_repeat += usize::from(grade.terminal_repeat_period.is_some());
        self.exact_ids_eos += usize::from(grade.exact_ids_eos);
        self.exact_bytes_eos += usize::from(grade.exact_bytes_eos);
        self.trimmed_bytes_eos += usize::from(grade.trimmed_bytes_eos);
    }
}

fn count_stop(ids: &[u32]) -> Stop {
    match ids.last() {
        Some(&EOS) => Stop::Eos,
        Some(&BOS) => Stop::InvalidBos,
        _ => Stop::Cap,
    }
}

fn run(args: &[String]) -> Result<Value> {
    let [tokenizer_path, tape_path, messages_path, coqa_path, v4_path, v3_path, count_path] = args
    else {
        return Err("butterfly-historical-grade TOKENIZER HELD_TAPE HELD_MESSAGES COQA_SOURCE V4_ROWS FROZEN_V3_ROWS CORRECTED_COUNT_ROWS".into());
    };
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned_bytes(tokenizer_path, TOKENIZER)?)
            .ok_or("tokenizer parse failed")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    require(
        protocol.bos_id == BOS && protocol.eos_id == EOS && tokenizer.vocab_size() == 4096,
        "historical tokenizer shape mismatch",
    )?;
    let encoder = protocol.bind(&tokenizer)?;

    let articles = rows(&pinned_bytes(tape_path, TAPE)?, |r: &Article| r.id)?;
    let histories = rows(&pinned_bytes(messages_path, MESSAGES)?, |r: &History| r.id)?;
    let coqa: Coqa = serde_json::from_slice(&pinned_bytes(coqa_path, COQA)?)?;
    let mut originals = BTreeMap::new();
    for doc in &coqa.data {
        require(
            originals.insert(doc.id.as_str(), doc).is_none(),
            "duplicate original CoQA ID",
        )?;
    }
    let v4_bytes = fs::read(v4_path)?;
    let v3_bytes = fs::read(v3_path)?;
    let count_bytes = fs::read(count_path)?;
    let v4 = rows(&v4_bytes, |r: &V4Capture| r.id)?;
    let v3 = rows(&v3_bytes, |r: &V3Capture| r.id)?;
    let counts = rows(&count_bytes, |r: &Counts| r.id)?;
    require(
        articles.keys().copied().eq(1..=222)
            && histories.keys().eq(articles.keys())
            && v4.keys().eq(articles.keys())
            && v3.keys().eq(articles.keys())
            && counts.keys().eq(articles.keys()),
        "historical cohort ID sets differ",
    )?;

    let arms = ["frozen_v4", "frozen_v3", "unigram", "successor"];
    let mut totals = std::array::from_fn::<_, 4, _>(|_| Totals::default());
    let mut per_id = BTreeMap::new();
    let mut question_groups = BTreeMap::<&str, Vec<u64>>::new();
    let mut sources = BTreeSet::new();
    for (&id, article) in &articles {
        let history = &histories[&id];
        confirm_history(
            article,
            history,
            &encoder,
            tokenizer.vocab_size(),
            protocol.unk_id,
        )?;
        let original = originals
            .get(article.source_group[0].as_str())
            .ok_or("missing original CoQA ID")?;
        confirm_source(article, history, original, &tokenizer)
            .map_err(|error| format!("article {id}: {error}"))?;
        require(
            sources.insert(&article.source_group),
            "source group duplicated",
        )?;
        question_groups
            .entry(&article.question_sha256)
            .or_default()
            .push(id);

        let (candidate, previous, count) = (&v4[&id], &v3[&id], &counts[&id]);
        require(
            candidate.checkpoint_sha256 == V4
                && candidate.tokenizer_sha256 == TOKENIZER
                && candidate.tape_sha256 == TAPE
                && candidate.prefix_u16le_sha256 == prefix_digest(&article.prefix)?
                && candidate
                    .prefix
                    .as_ref()
                    .is_none_or(|prefix| prefix == &article.prefix)
                && candidate.max_tokens.is_none_or(|cap| cap == CAP),
            "V4 identity or prefix mismatch",
        )?;
        require(
            previous.model_sha256 == V3
                && previous.tape_sha256 == TAPE
                && previous.cubin_sha256 == V3_CUBIN
                && previous.reference == article.expected
                && previous.stratum == article.stratum,
            "V3 reference identity mismatch",
        )?;
        require(
            count.train_sha256 == TRAIN && count.held_sha256 == TAPE,
            "count provenance mismatch",
        )?;
        let outputs = [
            (
                &candidate.output.emitted,
                candidate.output.stop,
                Some(candidate.response_bytes.as_slice()),
            ),
            (&previous.native.emitted, previous.native.stop, None),
            (&count.unigram, count_stop(&count.unigram), None),
            (&count.successor, count_stop(&count.successor), None),
        ];
        let mut grades = Vec::new();
        for ((ids, stop, bytes), total) in outputs.into_iter().zip(&mut totals) {
            let grade = grade(&tokenizer, article, ids, stop, bytes)
                .map_err(|error| format!("article {id}, {}: {error}", arms[grades.len()]))?;
            total.add(&grade);
            grades.push(grade);
        }
        per_id.insert(id, grades);
    }
    let mut eligible = 0;
    for group in question_groups.values() {
        for (offset, &left) in group.iter().enumerate() {
            for &right in &group[offset + 1..] {
                let a = label_content(&articles[&left].expected)?;
                let b = label_content(&articles[&right].expected)?;
                let left_id = first_content(&tokenizer, a);
                let right_id = first_content(&tokenizer, b);
                let distinct_passages =
                    articles[&left].source_group[2] != articles[&right].source_group[2];
                if !distinct_passages
                    || left_id.is_none()
                    || right_id.is_none()
                    || left_id == right_id
                {
                    continue;
                }
                eligible += 1;
                for (index, total) in totals.iter_mut().enumerate() {
                    total.both_switch += usize::from(
                        per_id[&left][index].first_content_id
                            && per_id[&right][index].first_content_id,
                    );
                }
            }
        }
    }

    Ok(json!({
        "schema": "codex-4386-historical-grade/1",
        "rows": articles.len(),
        "role_protocol_sha256": protocol.identity()?,
        "tokenizer_sha256": TOKENIZER, "tape_sha256": TAPE, "messages_sha256": MESSAGES, "coqa_source_sha256": COQA,
        "v4_checkpoint_sha256": V4, "v3_checkpoint_sha256": V3, "count_train_sha256": TRAIN,
        "captures_sha256": {"frozen_v4": digest(&v4_bytes), "frozen_v3": digest(&v3_bytes), "counts": digest(&count_bytes)},
        "eligible_question_switch_pairs": eligible,
        "arm_order": arms,
        "totals": arms.into_iter().zip(totals).collect::<BTreeMap<_, _>>(),
        "grades_by_id": per_id,
        "human_grading": "unmeasured",
    }))
}

fn main() -> Result<()> {
    let result = run(&std::env::args().skip(1).collect::<Vec<_>>())?;
    let mut out = io::stdout().lock();
    serde_json::to_writer_pretty(&mut out, &result)?;
    writeln!(out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_join_ids() -> Result<()> {
        let ok = b"{\"id\":2,\"messages\":[]}\n{\"id\":1,\"messages\":[]}\n";
        let duplicate = b"{\"id\":1,\"messages\":[]}\n{\"id\":1,\"messages\":[]}\n";
        assert!(rows(ok, |r: &History| r.id)?.keys().copied().eq([1, 2]));
        assert!(rows(duplicate, |r: &History| r.id).is_err());
        assert!(rows(b"{bad", |r: &History| r.id).is_err());
        Ok(())
    }

    #[test]
    fn parse_client_trace_and_check_le_prefix_hash() -> Result<()> {
        let capture: V4Capture = serde_json::from_value(json!({
            "id": 1,
            "checkpoint_sha256": V4,
            "tokenizer_sha256": TOKENIZER,
            "tape_sha256": TAPE,
            "prefix": [0, 258],
            "prefix_u16le_sha256": digest(&[0, 0, 2, 1]),
            "max_tokens": CAP,
            "emitted": [8, EOS],
            "stop": "eos",
            "response_bytes": [65],
            "state_boundaries": []
        }))?;
        assert_eq!(capture.prefix_u16le_sha256, prefix_digest(&[0, 258])?);
        assert_ne!(capture.prefix_u16le_sha256, prefix_digest(&[258, 0])?);
        assert!(prefix_digest(&[65536]).is_err());
        assert_eq!(capture.output.stop, Stop::Eos);
        assert_eq!(capture.output.emitted, [8, EOS]);
        Ok(())
    }

    #[test]
    fn compare_stops_and_truncation() -> Result<()> {
        assert_eq!(output_content(&[8, EOS], Stop::Eos, 16)?, &[8]);
        assert!(output_content(&[BOS], Stop::InvalidBos, 16)?.is_empty());
        assert!(output_content(&[EOS, 8], Stop::Cap, 16).is_err());
        assert!(output_content(&[EOS, 8, EOS], Stop::Eos, 16).is_err());
        assert!(output_content(&[8, EOS], Stop::InvalidBos, 16).is_err());
        assert_eq!(output_content(&[8; CAP], Stop::Cap, 16)?.len(), CAP);
        assert_eq!(mismatch(&[8, EOS], &[8, 9, EOS]), Some(1));
        assert_eq!(mismatch(&[8, 9], &[8, 9, EOS]), Some(2));
        assert_eq!(mismatch(&[8, 9, EOS], &[8, 9, EOS]), None);
        Ok(())
    }

    #[test]
    fn exact_bytes_preserve_whitespace_and_require_eos() {
        assert_eq!(byte_matches(Stop::Eos, b"green", b" green"), (false, true));
        assert_eq!(byte_matches(Stop::Eos, b" green", b" green"), (true, true));
        assert_eq!(
            byte_matches(Stop::Cap, b" green", b" green"),
            (false, false)
        );
    }

    #[test]
    fn detect_terminal_repeats() {
        assert_eq!(tail_period(&[7, 4, 4, 4]), Some(1));
        assert_eq!(tail_period(&[7, 4, 5, 4, 5, 4, 5]), Some(2));
        assert_eq!(tail_period(&[4, 4, 4, 7]), None);
    }
}
