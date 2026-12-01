#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CAP: usize = 32;
const CONTEXT: usize = 2048;
const VOCABULARY: usize = 4096;
const TOKENIZER_SHA256: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

#[derive(Deserialize)]
struct RosterRow {
    case_id: String,
    article: String,
    question: String,
    supported: bool,
    prompt: String,
}

#[derive(Deserialize)]
struct OriginalIds {
    case_id: String,
    prefix_ids: Vec<u32>,
    target_ids: Vec<u32>,
}

#[derive(Deserialize)]
struct RoleMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct EditedRow {
    case_id: String,
    variant: String,
    pair: usize,
    split: String,
    supported: bool,
    question: String,
    messages: Vec<RoleMessage>,
    reference: String,
}

#[derive(Default, Serialize)]
struct Stats {
    rows: usize,
    complete_ordinary_round_trips: usize,
    within_inherited_cap: usize,
    rows_with_novel_ids: usize,
    rows_with_novel_alphanumeric_ids: usize,
    same_reply_ids_as_original: usize,
    maximum_prefix_ids: usize,
    minimum_reply_ids: Option<usize>,
    maximum_reply_ids: usize,
    length_histogram: BTreeMap<usize, usize>,
}

fn require(condition: bool, reason: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(reason.into())
    }
}

fn passage<'a>(prompt: &'a str, question: &str) -> Option<&'a str> {
    prompt.strip_suffix(question)?.strip_suffix(' ')
}

fn observe(
    stats: &mut Stats,
    prefix: &[u32],
    target: &[u32],
    original: &[u32],
    tok: &ByteBpeTokenizer,
) {
    let novel = target[..target.len() - 1]
        .iter()
        .copied()
        .filter(|id| !prefix.contains(id));
    stats.rows += 1;
    stats.complete_ordinary_round_trips += 1;
    stats.within_inherited_cap += usize::from(target.len() <= CAP);
    stats.rows_with_novel_ids += usize::from(novel.clone().next().is_some());
    stats.rows_with_novel_alphanumeric_ids += usize::from(novel.into_iter().any(|id| {
        std::str::from_utf8(&tok.decode_bytes(&[id]))
            .is_ok_and(|piece| piece.chars().any(char::is_alphanumeric))
    }));
    stats.same_reply_ids_as_original += usize::from(target == original);
    stats.maximum_prefix_ids = stats.maximum_prefix_ids.max(prefix.len());
    stats.minimum_reply_ids = Some(
        stats
            .minimum_reply_ids
            .map_or(target.len(), |n| n.min(target.len())),
    );
    stats.maximum_reply_ids = stats.maximum_reply_ids.max(target.len());
    *stats.length_histogram.entry(target.len()).or_default() += 1;
}

fn main() -> Result<()> {
    let paths: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [tokenizer, roster, baseline, edits, private_targets] = paths.as_slice() else {
        return Err("expected TOKENIZER ROSTER ORIGINAL_IDS EDITS PRIVATE_OUTPUT".into());
    };
    let tok_bytes = fs::read(tokenizer)?;
    require(
        hex::encode(Sha256::digest(&tok_bytes)) == TOKENIZER_SHA256,
        "unexpected tokenizer identity",
    )?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tok)?;
    let encoder = protocol.bind(&tok)?;
    require(
        [protocol.bos_id, protocol.eos_id, protocol.unk_id] == [0, 1, 2]
            && tok.vocab_size() == VOCABULARY,
        "unexpected ordinary P4 original IDs",
    )?;

    let roster: Vec<RosterRow> = serde_json::from_reader(fs::File::open(roster)?)?;
    let baselines: Vec<OriginalIds> = BufReader::new(fs::File::open(baseline)?)
        .lines()
        .map(|line| Ok(serde_json::from_str(&line?)?))
        .collect::<Result<_>>()?;
    let edits: Vec<EditedRow> = serde_json::from_reader(fs::File::open(edits)?)?;
    let roster: BTreeMap<_, _> = roster
        .iter()
        .map(|row| (row.case_id.as_str(), row))
        .collect();
    let baselines: BTreeMap<_, _> = baselines
        .iter()
        .map(|row| (row.case_id.as_str(), row))
        .collect();
    require(
        (roster.len(), baselines.len(), edits.len()) == (38, 38, 22),
        "unexpected edit or baseline roster",
    )?;

    let mut by_split: BTreeMap<(String, bool), Stats> = BTreeMap::new();
    let mut groups = BTreeMap::<usize, (&str, &str, &str, &str, BTreeSet<bool>)>::new();
    let mut cases = BTreeSet::new();
    let mut derivatives = Vec::new();
    for row in &edits {
        require(
            cases.insert(row.case_id.as_str())
                && row.variant == "constructed_edit"
                && matches!(row.split.as_str(), "fit" | "internal"),
            "duplicate or invalid edited row",
        )?;
        let original = roster
            .get(row.case_id.as_str())
            .ok_or("edit has no released baseline")?;
        let original_ids = baselines
            .get(row.case_id.as_str())
            .ok_or("edit has no sealed original IDs")?;
        let [user] = row.messages.as_slice() else {
            return Err("expected one edited user turn".into());
        };
        require(
            user.role == "user"
                && row.question == original.question
                && row.supported == original.supported
                && user.content != original.prompt,
            "edit changed question, label or failed to change user text",
        )?;
        let original_passage =
            passage(&original.prompt, &row.question).ok_or("baseline question suffix differs")?;
        let edited_passage =
            passage(&user.content, &row.question).ok_or("edited question suffix differs")?;
        let group = groups.entry(row.pair).or_insert_with(|| {
            (
                original.article.as_str(),
                row.split.as_str(),
                original_passage,
                edited_passage,
                BTreeSet::new(),
            )
        });
        require(
            group.0 == original.article
                && group.1 == row.split
                && group.2 == original_passage
                && group.3 == edited_passage
                && group.4.insert(row.supported),
            "edit pair does not share article, split and both passages",
        )?;

        let message = Message {
            role: "user",
            content: &user.content,
        };
        let prefix = encoder.encode_assistant_prefix(&[message]);
        let user_opening = encoder
            .encode_single_user_opening(&user.content)
            .ok_or("edited user is not encodable")?;
        let original_opening = encoder
            .encode_single_user_opening(&original.prompt)
            .ok_or("original user is not encodable")?;
        require(
            original_opening.tokens() == original_ids.prefix_ids
                && prefix.tokens == user_opening.tokens()
                && prefix.tokens != original_ids.prefix_ids
                && prefix.emitted_turns == 1
                && prefix.special_token_occurrences == 0
                && prefix.response_mask.iter().all(|&mask| mask == 0)
                && prefix.tokens.first() == Some(&protocol.bos_id),
            "edited prefix failed the ordinary serialization check",
        )?;
        let text = row.reference.replace("\r\n", "\n").replace('\r', "\n");
        let text = text.trim();
        let document = encoder.encode_document(&[
            message,
            Message {
                role: "assistant",
                content: &row.reference,
            },
        ]);
        let target = document
            .tokens
            .strip_prefix(prefix.tokens.as_slice())
            .ok_or("edited reference changed its prefix")?;
        let body = target
            .strip_suffix(&[protocol.eos_id])
            .ok_or("edited reply has no terminal EOS")?;
        let decoded = tok.decode_bytes(body);
        require(
            text.chars().any(char::is_alphanumeric)
                && !body.is_empty()
                && document.tokens.len() <= CONTEXT
                && document.emitted_turns == 2
                && document.special_token_occurrences == 0
                && document.response_mask.len() == document.tokens.len()
                && document
                    .response_mask
                    .iter()
                    .enumerate()
                    .all(|(i, &mask)| mask == u8::from(i >= prefix.tokens.len()))
                && body.iter().all(|&id| (3..VOCABULARY as u32).contains(&id))
                && decoded == format!(" {text}").as_bytes()
                && tok.encode(std::str::from_utf8(&decoded)?) == body,
            "edited reply is not a complete original-ID sequence through one terminal EOS",
        )?;
        let counts = by_split
            .entry((row.split.clone(), row.supported))
            .or_default();
        observe(
            counts,
            &prefix.tokens,
            target,
            &original_ids.target_ids,
            &tok,
        );
        observe(
            by_split.entry(("all".into(), row.supported)).or_default(),
            &prefix.tokens,
            target,
            &original_ids.target_ids,
            &tok,
        );
        let bounds = user_opening.user_range();
        derivatives.push(json!({
            "case_id": row.case_id,
            "split": row.split,
            "pair": row.pair,
            "supported": row.supported,
            "prefix_ids": prefix.tokens,
            "user_bounds": [bounds.start, bounds.end],
            "target_ids": target,
            "within_inherited_cap": target.len() <= CAP,
        }));
    }
    require(
        groups.len() == 11
            && groups.values().all(|group| group.4.len() == 2)
            && groups
                .values()
                .map(|group| group.0)
                .collect::<BTreeSet<_>>()
                .len()
                == 11
            && groups.values().filter(|group| group.1 == "fit").count() == 9,
        "unexpected whole-article fixed-question edit split",
    )?;
    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(private_targets)?;
    for row in derivatives {
        serde_json::to_writer(&mut output, &row)?;
        writeln!(output)?;
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "schema": "uor-r4.p4-full-edited-reply-admission/1",
            "protocol": protocol.schema,
            "inherited_cap_including_eos": CAP,
            "context_limit_ids": CONTEXT,
            "rows": cases.len(),
            "whole_article_pairs": {"fit":9,"internal":2},
            "unchanged_question_with_changed_prefix": cases.len(),
            "by_split_and_support": by_split.into_iter().map(|((split, supported), counts)|
                json!({"split":split,"supported":supported,"counts":counts})
            ).collect::<Vec<_>>(),
            "semantic_review_in_this_verifier": false,
            "model_calls": 0,
            "gpu_calls": 0,
            "fresh_rows": 0,
        }))?
    );
    Ok(())
}
