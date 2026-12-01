#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CAP: usize = 32;
const CONTEXT: usize = 2048;
const TOKENIZER_SHA256: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RoleMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct FinalRow {
    case_id: String,
    variant: String,
    pair: usize,
    split: String,
    supported: bool,
    question: Option<String>,
    messages: Vec<RoleMessage>,
    reference: String,
}

#[derive(Deserialize)]
struct PriorIds {
    case_id: String,
    prefix_ids: Vec<u32>,
    user_bounds: [usize; 2],
    target_ids: Vec<u32>,
    supported: bool,
    pair: Option<usize>,
    split: Option<String>,
}

#[derive(Serialize)]
struct Blind<'a> {
    id: &'a str,
    messages: &'a [RoleMessage],
    prefix_ids: &'a [u32],
    prefix_sha256: &'a str,
    user_bounds: [usize; 2],
}

#[derive(Default, Serialize)]
struct Stats {
    rows: usize,
    complete_ordinary_round_trips: usize,
    within_cap: usize,
    novel_id_rows: usize,
    novel_alphanumeric_id_rows: usize,
    max_prefix_ids: usize,
    max_target_ids: usize,
    target_positions_including_eos: usize,
    target_length_histogram: BTreeMap<usize, usize>,
}

struct Pair<'a> {
    split: &'a str,
    questions: BTreeMap<bool, &'a str>,
    rows: BTreeMap<(bool, bool), Vec<u32>>,
}

fn require(condition: bool, error: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(error.into())
    }
}

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn read_ids(path: &Path) -> Result<BTreeMap<String, PriorIds>> {
    let mut rows = BTreeMap::new();
    for line in BufReader::new(fs::File::open(path)?).lines() {
        let row: PriorIds = serde_json::from_str(&line?)?;
        require(
            rows.insert(row.case_id.clone(), row).is_none(),
            "duplicate sealed case identity",
        )?;
    }
    Ok(rows)
}

fn write_rows(path: &Path, rows: &[Value]) -> Result<()> {
    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    for row in rows {
        serde_json::to_writer(&mut output, row)?;
        writeln!(output)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let paths: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [tokenizer, originals, edits, final_rows, output] = paths.as_slice() else {
        return Err("expected TOKENIZER ORIGINAL_IDS EDITED_IDS WRITER_JSON EMPTY_OUTPUT".into());
    };
    let bytes = fs::read(tokenizer)?;
    require(
        digest(&bytes) == TOKENIZER_SHA256,
        "unexpected tokenizer identity",
    )?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tok)?;
    let encoder = protocol.bind(&tok)?;
    require(
        [protocol.bos_id, protocol.eos_id, protocol.unk_id] == [0, 1, 2]
            && tok.vocab_size() == 4096,
        "unexpected ordinary original-ID vocabulary",
    )?;
    let originals = read_ids(originals)?;
    let edits = read_ids(edits)?;
    let writer: Vec<FinalRow> = serde_json::from_reader(fs::File::open(final_rows)?)?;
    require(
        (originals.len(), edits.len(), writer.len()) == (38, 22, 44),
        "unexpected writer roster",
    )?;

    let mut pairs = BTreeMap::<usize, Pair<'_>>::new();
    let mut counts = BTreeMap::<(&str, bool), Stats>::new();
    let mut packet = BTreeMap::<&str, (Vec<Value>, Vec<Value>)>::new();
    let mut final_case_variants = BTreeSet::new();
    let questions: BTreeMap<_, _> = writer
        .iter()
        .filter(|row| row.variant == "constructed_edit")
        .filter_map(|row| {
            row.question
                .as_deref()
                .map(|question| (row.case_id.as_str(), question))
        })
        .collect();
    require(
        questions.len() == 22,
        "expected a fixed question for every edited case",
    )?;
    for row in &writer {
        let edited = match row.variant.as_str() {
            "original" => false,
            "constructed_edit" => true,
            _ => return Err("unexpected final passage variant".into()),
        };
        require(
            final_case_variants.insert((row.case_id.as_str(), edited))
                && matches!(row.split.as_str(), "fit" | "internal"),
            "duplicate or unexpected final writer row",
        )?;
        let old_edit = edits
            .get(&row.case_id)
            .ok_or("final case absent from sealed edit roster")?;
        let old = if edited {
            old_edit
        } else {
            originals
                .get(&row.case_id)
                .ok_or("final case absent from sealed original roster")?
        };
        require(
            old.supported == row.supported
                && old_edit.supported == row.supported
                && old_edit.pair == Some(row.pair)
                && old_edit.split.as_deref() == Some(row.split.as_str()),
            "source label, pair or split differs from the pinned roster",
        )?;
        let question = *questions
            .get(row.case_id.as_str())
            .ok_or("missing fixed question")?;
        let [user] = row.messages.as_slice() else {
            return Err("expected one ordinary user turn".into());
        };
        require(
            user.role == "user"
                && user.content.ends_with(question)
                && row
                    .question
                    .as_deref()
                    .is_none_or(|supplied| supplied == question),
            "question missing from literal user input",
        )?;
        let user = Message {
            role: "user",
            content: &user.content,
        };
        let prefix = encoder.encode_assistant_prefix(&[user]);
        let opening = encoder
            .encode_single_user_opening(user.content)
            .ok_or("invalid user text")?;
        let bounds = opening.user_range();
        require(
            prefix.tokens == old.prefix_ids
                && prefix.tokens == opening.tokens()
                && [bounds.start, bounds.end] == old.user_bounds
                && prefix.response_mask.iter().all(|&bit| bit == 0)
                && prefix.emitted_turns == 1
                && prefix.special_token_occurrences == 0
                && prefix.tokens.len() + CAP <= CONTEXT,
            "final ordinary prefix differs from its pinned variant",
        )?;
        let complete = encoder.encode_document(&[
            user,
            Message {
                role: "assistant",
                content: &row.reference,
            },
        ]);
        let target = complete
            .tokens
            .strip_prefix(prefix.tokens.as_slice())
            .ok_or("reference changes the user prefix")?;
        let body = target
            .strip_suffix(&[protocol.eos_id])
            .ok_or("reply lacks terminal EOS")?;
        let decoded = tok.decode_bytes(body);
        let normalized = row.reference.replace("\r\n", "\n").replace('\r', "\n");
        let normalized = normalized.trim();
        require(
            normalized.chars().any(char::is_alphanumeric)
                && !body.is_empty()
                && body.iter().all(|&id| (3..4096).contains(&id))
                && complete.response_mask.len() == complete.tokens.len()
                && complete.emitted_turns == 2
                && complete.special_token_occurrences == 0
                && complete
                    .response_mask
                    .iter()
                    .enumerate()
                    .all(|(i, &bit)| bit == u8::from(i >= prefix.tokens.len()))
                && target.len() <= CAP
                && decoded == format!(" {normalized}").as_bytes()
                && tok.encode(std::str::from_utf8(&decoded)?) == body
                && (!row.supported || target == old.target_ids),
            "final complete reply failed the mask, original IDs, EOS or cap check",
        )?;
        let pair = pairs.entry(row.pair).or_insert_with(|| Pair {
            split: &row.split,
            questions: BTreeMap::new(),
            rows: BTreeMap::new(),
        });
        require(
            pair.split == row.split
                && *pair.questions.entry(row.supported).or_insert(question) == question
                && pair
                    .rows
                    .insert((row.supported, edited), target.to_vec())
                    .is_none(),
            "pair does not preserve its split and request wording",
        )?;
        let stats = counts.entry((&row.split, row.supported)).or_default();
        let novel = body
            .iter()
            .copied()
            .filter(|id| !prefix.tokens.contains(id));
        stats.rows += 1;
        stats.complete_ordinary_round_trips += 1;
        stats.within_cap += 1;
        stats.novel_id_rows += usize::from(novel.clone().next().is_some());
        stats.novel_alphanumeric_id_rows += usize::from(novel.into_iter().any(|id| {
            std::str::from_utf8(&tok.decode_bytes(&[id]))
                .is_ok_and(|piece| piece.chars().any(char::is_alphanumeric))
        }));
        stats.max_prefix_ids = stats.max_prefix_ids.max(prefix.tokens.len());
        stats.max_target_ids = stats.max_target_ids.max(target.len());
        stats.target_positions_including_eos += target.len();
        *stats
            .target_length_histogram
            .entry(target.len())
            .or_default() += 1;
        let id = digest(
            format!(
                "uor-r4.p4-writer-packet/1\0{}\0{}",
                row.case_id, row.variant
            )
            .as_bytes(),
        );
        let prefix_bytes: Vec<_> = prefix
            .tokens
            .iter()
            .flat_map(|id| id.to_le_bytes())
            .collect();
        let prefix_sha = digest(&prefix_bytes);
        let (blind, truth) = packet.entry(&row.split).or_default();
        blind.push(serde_json::to_value(Blind {
            id: &id,
            messages: &row.messages,
            prefix_ids: &prefix.tokens,
            prefix_sha256: &prefix_sha,
            user_bounds: old.user_bounds,
        })?);
        truth.push(json!({
            "id":id,
            "case_id":row.case_id,
            "variant":row.variant,
            "pair":row.pair,
            "supported":row.supported,
            "target_ids":target,
        }));
    }
    require(
        pairs.len() == 11
            && pairs.values().filter(|pair| pair.split == "fit").count() == 9
            && pairs.values().all(|pair| {
                pair.rows.len() == 4
                    && pair.rows.get(&(true, false)) != pair.rows.get(&(true, true))
                    && pair.rows.get(&(false, false)) == pair.rows.get(&(false, true))
            }),
        "paired supported targets must change and unsupported targets must stay identical",
    )?;
    fs::create_dir(output)?;
    let mut split_rows = BTreeMap::new();
    for (split, (blind, truth)) in packet {
        write_rows(&output.join(format!("{split}.input.jsonl")), &blind)?;
        write_rows(&output.join(format!("{split}.truth.jsonl")), &truth)?;
        split_rows.insert(split, blind.len());
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "schema": "uor-r4.p4-full-reply-writer-admission/1",
            "protocol": protocol.schema,
            "cap_including_eos": CAP,
            "rows_per_split": split_rows,
            "whole_article_pairs": {"fit":9,"internal":2},
            "exact_pinned_prefixes": writer.len(),
            "sole_terminal_eos": writer.len(),
            "positive_reply_changes": 11,
            "negative_exact_reply_invariances": 11,
            "by_split_and_support": counts.into_iter().map(|((split, supported), counts)|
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
