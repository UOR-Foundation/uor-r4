#![forbid(unsafe_code)]

mod grade;

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::ops::Range;
use std::path::Path;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const MEMBERS_SHA256: &str = "702700ad9d0ef48efd80b581dd16236e276fe6cc3146ce9743f95a91bce27d7b";
const MODEL_SHA256: &str = "16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add";
const CAPTURE_SHA256: &str = "8d9fca4e4efb5dd4bf1c2b25f0c9189da47d97dd74da0383ef4e8c6c9f62014a";
const SCHEDULE_SHA256: &str = "f6ae3c674b0c5af5730c4e856609aee21740028ccf4ce4c58b64f80bc5a7527f";
const INPUTS: &str = "intake-fit/fit-inputs.jsonl";
const TRUTH: &str = "intake-grade/questions.jsonl";
const PAIRS: &str = "intake-grade/fit-rows.jsonl";
const SCHEDULE: &str = "fit-schedule.jsonl";
const PREDICTIONS: &str = "scores/predictions.jsonl";
const HEADS: &str = "fit/fitted/fit.json";
const CUSTODY_FILES: [&str; 6] = [INPUTS, TRUTH, PAIRS, SCHEDULE, PREDICTIONS, HEADS];

fn require(ok: bool, message: impl Into<String>) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(message.into().into())
    }
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn pinned(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(
        digest(expected) && sha(&bytes) == expected,
        format!("SHA-256 mismatch for {}", path.display()),
    )?;
    Ok(bytes)
}

fn lines<T: DeserializeOwned>(raw: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(raw)?
        .lines()
        .enumerate()
        .map(|(i, line)| {
            serde_json::from_str(line)
                .map_err(|error| format!("JSONL line {}: {error}", i + 1).into())
        })
        .collect()
}

fn index<T>(rows: Vec<T>, key: impl Fn(&T) -> String) -> Result<BTreeMap<String, T>> {
    let mut result = BTreeMap::new();
    for row in rows {
        let id = key(&row);
        require(
            !id.is_empty() && result.insert(id, row).is_none(),
            "empty or duplicate row identity",
        )?;
    }
    Ok(result)
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
enum Arm {
    Frozen,
    Aligned,
    Exchanged,
    PartnerAligned,
    PartnerExchanged,
}
const ARMS: [Arm; 3] = [Arm::Frozen, Arm::Aligned, Arm::Exchanged];

#[derive(Deserialize)]
struct FitManifest {
    schema: String,
    model_sha256: String,
    capture_sha256: String,
    label_sha256: String,
    candidate_policy: String,
    pairs: usize,
    updates_per_arm: usize,
    gates: BTreeMap<Arm, String>,
}

#[derive(Deserialize)]
struct Input {
    case_id: String,
    partition: String,
    component: String,
    passage_sha256: String,
    passage_bytes: Range<usize>,
    prefix_u16le_sha256: String,
    prefix: Vec<u16>,
    candidates: Vec<InputSite>,
}

#[derive(Deserialize)]
struct InputSite {
    absolute: usize,
    id: u16,
    role: String,
    turn: usize,
    original_bytes: Range<usize>,
    touches_passage: bool,
}

#[derive(Deserialize)]
struct Truth {
    case_id: String,
    component: String,
    passage_sha256: String,
    prefix_u16le_sha256: String,
    source: Option<Source>,
    reasons: Vec<String>,
    published_impossible: bool,
}

#[derive(Deserialize)]
struct Source {
    copy_tokens: Range<usize>,
    first_id: u16,
    response_ids: Vec<u16>,
}

#[derive(Deserialize)]
struct Pair {
    pair_id: String,
    case_ids: [String; 2],
    component: String,
    passage_sha256: String,
    accepted: bool,
    same_opening_id: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Schedule {
    pair_id: String,
    a: ScheduleCase,
    b: ScheduleCase,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScheduleCase {
    case_id: String,
    source: ScheduleSource,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct ScheduleSource {
    prefix_index: usize,
    token_id: u16,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    kind: String,
    role: String,
    prefix_index: usize,
    token_id: u16,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
struct Prediction {
    case_id: String,
    arm: Arm,
    model_sha256: String,
    read_sha256: String,
    prefix_u16le_sha256: String,
    query_prefix_index: usize,
    candidate_count: usize,
    pick: usize,
    selected: Selection,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RankRow {
    case_id: String,
    arm: Arm,
    model_sha256: String,
    read_sha256: String,
    prefix_u16le_sha256: String,
    query_prefix_index: usize,
    candidate_count: usize,
    pick: usize,
    selected: Selection,
    candidates: Vec<RankSite>,
}

impl RankRow {
    fn into_parts(self) -> (Prediction, Vec<RankSite>) {
        (
            Prediction {
                case_id: self.case_id,
                arm: self.arm,
                model_sha256: self.model_sha256,
                read_sha256: self.read_sha256,
                prefix_u16le_sha256: self.prefix_u16le_sha256,
                query_prefix_index: self.query_prefix_index,
                candidate_count: self.candidate_count,
                pick: self.pick,
                selected: self.selected,
            },
            self.candidates,
        )
    }
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RankSite {
    ordinal: usize,
    prefix_index: usize,
    token_id: u16,
    role: String,
    distance: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Denominators {
    questions: usize,
    pairs: usize,
    passages: usize,
    components: usize,
    matched_pairs: usize,
    scheduled_questions: usize,
    unscheduled_questions: usize,
    same_opening_id_pairs: usize,
    prior_top_choices: usize,
    original_candidates: usize,
    ranked_candidates: usize,
}

const EXPECTED: Denominators = Denominators {
    questions: 287,
    pairs: 371,
    passages: 86,
    components: 18,
    matched_pairs: 123,
    scheduled_questions: 246,
    unscheduled_questions: 41,
    same_opening_id_pairs: 9,
    prior_top_choices: 861,
    original_candidates: 37_624,
    ranked_candidates: 112_872,
};

fn check_origin(input: &Input, truth: &Truth) -> Result<()> {
    let bytes: Vec<_> = input.prefix.iter().flat_map(|x| x.to_le_bytes()).collect();
    let n = input.prefix.len();
    require(
        input.partition == "fit"
            && input.component == truth.component
            && input.passage_sha256 == truth.passage_sha256
            && input.prefix_u16le_sha256 == truth.prefix_u16le_sha256
            && sha(&bytes) == input.prefix_u16le_sha256
            && !truth.published_impossible
            && truth.reasons.is_empty()
            && input.passage_bytes.start == 0
            && input.passage_bytes.end > 0
            && n > 1
            && !input.candidates.is_empty(),
        format!(
            "wrong partition, original prefix or truth identity for {}",
            input.case_id
        ),
    )?;
    let start = input.candidates[0].absolute;
    for (index, site) in input.candidates.iter().enumerate() {
        let absolute = start.checked_add(index);
        require(
            absolute == Some(site.absolute)
                && site.absolute < n - 1
                && input.prefix.get(site.absolute) == Some(&site.id)
                && site.role == "user"
                && site.turn == 0
                && site.original_bytes.start <= site.original_bytes.end
                && site.touches_passage
                    == (site.original_bytes.start < input.passage_bytes.end
                        && site.original_bytes.end > site.original_bytes.start),
            format!(
                "candidate map is not the complete ordered original user domain for {}",
                input.case_id
            ),
        )?;
    }
    Ok(())
}

fn check_source(input: &Input, source: &Source) -> Result<()> {
    require(
        source.copy_tokens.start < source.copy_tokens.end
            && source.response_ids.first() == Some(&source.first_id)
            && input.prefix.get(source.copy_tokens.clone()) == Some(source.response_ids.as_slice())
            && input
                .candidates
                .iter()
                .any(|c| c.absolute == source.copy_tokens.start && c.id == source.first_id)
            && input
                .candidates
                .iter()
                .any(|c| c.absolute.checked_add(1) == Some(source.copy_tokens.end)),
        format!(
            "referenced original answer range absent on {}",
            input.case_id
        ),
    )
}

fn digest_manifest(raw: &[u8]) -> Result<BTreeMap<String, String>> {
    let mut result = BTreeMap::new();
    for line in std::str::from_utf8(raw)?.lines() {
        let (pin, name) = line
            .split_once("  ")
            .ok_or("malformed custody member line")?;
        let name = name.strip_prefix("./").unwrap_or(name);
        require(
            digest(pin) && result.insert(name.into(), pin.into()).is_none(),
            "invalid or repeated custody member",
        )?;
    }
    Ok(result)
}

fn write_json(path: &Path, record: &impl Serialize) -> Result<()> {
    let mut out = BufWriter::new(File::create_new(path)?);
    serde_json::to_writer_pretty(&mut out, record)?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(())
}

pub fn historical_main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [packet, ranks, rank_pin, output] = args.as_slice() else {
        return Err("usage: native-source-rank-grade VERIFIED_4383_PACKET RANKS_JSONL RANKS_SHA256 FRESH_OUTPUT_DIR".into());
    };
    let (files, manifest, fit) = custody(Path::new(packet))?;
    let ranking = pinned(Path::new(ranks), rank_pin)?;
    let input = grade::Inputs {
        inputs: lines(&files[INPUTS])?,
        truth: lines(&files[TRUTH])?,
        pairs: lines(&files[PAIRS])?,
        schedule: lines(&files[SCHEDULE])?,
        predictions: lines(&files[PREDICTIONS])?,
        ranks: lines(&ranking)?,
    };
    let (summary, rows) = grade::run(input, &fit, EXPECTED)?;
    let output = Path::new(output);
    fs::create_dir(output)?;
    let pair_pin = write_pairs(output, &rows)?;
    write_json(
        &output.join("summary.json"),
        &serde_json::json!({
            "schema": "codex-4384-rank-grade/v1",
            "custody_members_sha256": MEMBERS_SHA256,
            "input_member_sha256": CUSTODY_FILES.iter().map(|file| (file, &manifest[*file])).collect::<BTreeMap<_,_>>(),
            "ranks_sha256": rank_pin,
            "pair_ranks_sha256": pair_pin,
            "expected": EXPECTED,
            "grade": summary,
        }),
    )
}

type Custody = (
    BTreeMap<&'static str, Vec<u8>>,
    BTreeMap<String, String>,
    FitManifest,
);

fn custody(packet: &Path) -> Result<Custody> {
    let manifest = digest_manifest(&pinned(&packet.join("packet.sha256"), MEMBERS_SHA256)?)?;
    let mut files = BTreeMap::new();
    for file in CUSTODY_FILES {
        let expected = manifest
            .get(file)
            .ok_or_else(|| format!("missing pinned custody member {file}"))?;
        files.insert(file, pinned(&packet.join(file), expected)?);
    }
    let fit: FitManifest = serde_json::from_slice(&files[HEADS])?;
    require(
        fit.schema == "uor-r4.v3-occurrence-fit/1"
            && fit.model_sha256 == MODEL_SHA256
            && fit.capture_sha256 == CAPTURE_SHA256
            && fit.label_sha256 == SCHEDULE_SHA256
            && sha(&files[SCHEDULE]) == SCHEDULE_SHA256
            && fit.candidate_policy == "all-ordinary-user-content/v1"
            && fit.pairs == 123
            && fit.updates_per_arm == 492
            && fit.gates.len() == ARMS.len()
            && fit.gates.values().all(|pin| digest(pin)),
        "fit manifest does not bind the published TRAIN read",
    )?;
    Ok((files, manifest, fit))
}

fn write_pairs(output: &Path, rows: &[grade::PairRank]) -> Result<String> {
    let path = output.join("pair-ranks.jsonl");
    let mut details = BufWriter::new(File::create_new(&path)?);
    for row in rows {
        serde_json::to_writer(&mut details, &row)?;
        details.write_all(b"\n")?;
    }
    details.flush()?;
    Ok(sha(&fs::read(path)?))
}

mod paired;
pub use paired::grade_paired;

#[cfg(test)]
mod tests;
