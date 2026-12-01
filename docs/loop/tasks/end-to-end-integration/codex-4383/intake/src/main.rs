#![forbid(unsafe_code)]

mod grade;

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::ops::Range;
use std::path::Path;
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Counts = BTreeMap<String, usize>;

const TRAIN: (&str, &str) = (
    "20261127-codex-whole-turn-census/supply-inputs/squad-train-v2.0.json",
    "68dcfbb971bd3e96d5b46c7177b16c1a4e7d4bdef19fb204502738552dede002",
);
const ROSTER: (&str, &str) = (
    "20261127-codex-whole-turn-census/supply-v1/train-truth.jsonl",
    "5a37a98929535b0a829c7b4bb50146fc7dece1650a652d947dbc2f83456cbe88",
);
const PRIOR_FIT: (&str, &str) = (
    "20261127-codex-whole-turn-fit/panel-v1/train.jsonl",
    "6ecf447629ee5a4f103b38f3046afc1693f5ed6b37ef893a2d20509392ef9b01",
);
const TOKENIZER: (&str, &str) = (
    "20261127-codex-visible-answer/panel/inputs/tokenizer.json",
    "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
);
const WINDOW: usize = 192;
const SALT: &str = "codex-4383/squad2-train/article-passage-question/v1";
const FLAGGED_4329: [&str; 7] = [
    "5a7b67b621c2de001afe9fd6",
    "5ad4f0d05b96ef001a10a6f2",
    "5a5ad4db9c0277001abe71ce",
    "56de7016cffd8e1900b4b8c8",
    "5a5ab76c9c0277001abe714b",
    "56f75185aef2371900625b0c",
    "5ad4c5ed5b96ef001a10a009",
];

fn require(ok: bool, error: impl Into<String>) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(error.into().into())
    }
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn pinned(runs: &Path, (name, hash): (&str, &str)) -> Result<Vec<u8>> {
    let bytes = fs::read(runs.join(name))?;
    require(
        sha(&bytes) == hash,
        format!("input digest mismatch: {name}"),
    )?;
    Ok(bytes)
}

fn lines<T: DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(bytes)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}

fn jsonl(rows: &[impl Serialize]) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    for row in rows {
        serde_json::to_writer(&mut bytes, row)?;
        bytes.push(b'\n');
    }
    Ok(bytes)
}

fn json_file(value: &impl Serialize) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn count(counts: &mut Counts, name: &str, value: usize) {
    *counts.entry(name.into()).or_default() += value;
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    File::create_new(path)?.write_all(bytes)?;
    Ok(())
}

#[derive(Deserialize)]
struct Dataset {
    version: String,
    data: Vec<Box<RawValue>>,
}

#[derive(Deserialize)]
struct Article {
    title: String,
    paragraphs: Vec<Box<RawValue>>,
}

#[derive(Deserialize)]
struct Paragraph {
    context: String,
    qas: Vec<Box<RawValue>>,
}

#[derive(Debug, Deserialize)]
struct Question {
    id: String,
    question: String,
}

#[derive(Deserialize)]
struct RosterRow {
    case_id: String,
    paired_with: String,
    article: String,
    paragraph: usize,
    passage_sha256: String,
    question: String,
}

#[derive(Deserialize)]
struct FitIdentity {
    case_id: String,
}

type PassageKey = (String, usize);

struct Allowed {
    paragraphs: BTreeMap<PassageKey, Vec<RosterRow>>,
    in_prior_fit: BTreeSet<String>,
}

impl Allowed {
    fn load(runs: &Path) -> Result<Self> {
        let roster = lines::<RosterRow>(&pinned(runs, ROSTER)?)?;
        let mut paragraphs: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let mut ids = BTreeSet::new();
        for row in roster {
            require(ids.insert(row.case_id.clone()), "duplicate roster question")?;
            paragraphs
                .entry((row.article.clone(), row.paragraph))
                .or_default()
                .push(row);
        }
        let mut in_prior_fit = BTreeSet::new();
        for row in lines::<FitIdentity>(&pinned(runs, PRIOR_FIT)?)? {
            if let Some(id) = row.case_id.strip_prefix("squad-train-") {
                require(
                    ids.contains(id) && in_prior_fit.insert(id.to_string()),
                    "historical fit question is missing or repeated in 4329 roster",
                )?;
            }
        }
        require(
            paragraphs.len() == 130
                && ids.len() == 260
                && in_prior_fit.len() == 228
                && paragraphs
                    .keys()
                    .map(|key| &key.0)
                    .collect::<BTreeSet<_>>()
                    .len()
                    == 25,
            "unexpected TRAIN roster size",
        )?;
        require(
            paragraphs.values().all(|rows| {
                rows.len() == 2
                    && rows[0].case_id == rows[1].paired_with
                    && rows[1].case_id == rows[0].paired_with
                    && rows[0].passage_sha256 == rows[1].passage_sha256
                    && in_prior_fit.contains(&rows[0].case_id)
                        == in_prior_fit.contains(&rows[1].case_id)
            }),
            "invalid reciprocal roster or one-sided fit exposure",
        )?;
        Ok(Self {
            paragraphs,
            in_prior_fit,
        })
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Candidate {
    absolute: usize,
    id: u32,
    role: &'static str,
    turn: usize,
    serialized_bytes: Range<usize>,
    original_bytes: Range<usize>,
    touches_passage: bool,
}

#[derive(Serialize)]
struct RoleText {
    role: &'static str,
    content: String,
}

#[derive(Serialize)]
struct Inventory {
    case_id: String,
    question: String,
    component: String,
    partition: Partition,
    article: String,
    paragraph: usize,
    passage_sha256: String,
    passage_bytes: Range<usize>,
    messages: Vec<RoleText>,
    messages_sha256: String,
    prefix_u16le_sha256: String,
    prefix: Vec<u32>,
    search_first_id: usize,
    candidates: Vec<Candidate>,
    in_4329_roster: bool,
    in_4330_fit: bool,
    passage_in_4330_fit: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
enum Partition {
    Fit,
    InternalReserve,
}

impl Partition {
    fn name(self) -> &'static str {
        match self {
            Self::Fit => "fit",
            Self::InternalReserve => "internal-reserve",
        }
    }
}

struct Selected {
    key: PassageKey,
    passage: String,
    passage_sha256: String,
    // Annotation values stay opaque until one fit-projected question is graded.
    questions: Vec<(Question, Box<RawValue>)>,
    roster_ids: BTreeSet<String>,
}

#[derive(Serialize)]
struct Component {
    id: String,
    partition: Partition,
    articles: usize,
    passages: usize,
    questions: usize,
}

#[derive(Serialize)]
struct Pair {
    pair_id: String,
    case_ids: [String; 2],
    component: String,
    partition: Partition,
}

fn normalize(text: &str) -> String {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

fn select(input: &[u8], allowed: &Allowed) -> Result<Vec<Selected>> {
    let dataset: Dataset = serde_json::from_slice(input)?;
    require(dataset.version == "v2.0", "unexpected source version")?;
    let mut selected = BTreeMap::new();
    let mut ids = BTreeSet::new();
    for article in dataset.data {
        let article: Article = serde_json::from_str(article.get())?;
        for (index, paragraph) in article.paragraphs.into_iter().enumerate() {
            let key = (article.title.clone(), index);
            let Some(roster) = allowed.paragraphs.get(&key) else {
                continue;
            };
            let paragraph: Paragraph = serde_json::from_str(paragraph.get())?;
            let passage_sha256 = sha(paragraph.context.as_bytes());
            require(
                roster[0].passage_sha256 == passage_sha256,
                "original paragraph digest does not join to roster",
            )?;
            let mut questions = Vec::with_capacity(paragraph.qas.len());
            for raw in paragraph.qas {
                let question: Question = serde_json::from_str(raw.get())?;
                require(
                    !question.id.is_empty() && ids.insert(question.id.clone()),
                    "missing or duplicate source question ID",
                )?;
                questions.push((question, raw));
            }
            questions.sort_by(|(a, _), (b, _)| a.id.cmp(&b.id));
            for prior in roster {
                require(
                    questions.iter().any(|(question, _)| {
                        question.id == prior.case_id && question.question == prior.question
                    }),
                    "4329 roster question no longer joins to original ID and text",
                )?;
            }
            let roster_ids = roster.iter().map(|row| row.case_id.clone()).collect();
            let entry = Selected {
                key: key.clone(),
                passage: paragraph.context,
                passage_sha256,
                questions,
                roster_ids,
            };
            require(
                selected.insert(key, entry).is_none(),
                "repeated original paragraph identity",
            )?;
        }
    }
    require(
        selected.len() == allowed.paragraphs.len(),
        "allowlisted paragraphs missing from origin",
    )?;
    Ok(selected.into_values().collect())
}

fn root(parent: &mut [usize], mut at: usize) -> usize {
    while parent[at] != at {
        parent[at] = parent[parent[at]];
        at = parent[at];
    }
    at
}

fn connected_components(selected: &[Selected]) -> Result<(Vec<Component>, Vec<usize>)> {
    let mut parent: Vec<usize> = (0..selected.len()).collect();
    let mut identities = BTreeMap::new();
    for (index, row) in selected.iter().enumerate() {
        let keys = [
            ("article", normalize(&row.key.0)),
            ("passage_bytes_sha256", row.passage_sha256.clone()),
            ("normalized_passage", normalize(&row.passage)),
        ]
        .into_iter()
        .chain(
            row.questions
                .iter()
                .map(|(question, _)| ("question", normalize(&question.question))),
        );
        for key in keys.filter(|(_, value)| !value.is_empty()) {
            if let Some(previous) = identities.insert(key, index) {
                let left = root(&mut parent, index);
                let right = root(&mut parent, previous);
                parent[left.max(right)] = left.min(right);
            }
        }
    }
    let mut grouped: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for index in 0..selected.len() {
        grouped
            .entry(root(&mut parent, index))
            .or_default()
            .push(index);
    }
    let mut ranked = Vec::new();
    for indices in grouped.into_values() {
        let keys: Vec<_> = indices.iter().map(|&i| &selected[i].key).collect();
        let id = sha(&serde_json::to_vec(&(SALT, keys))?);
        ranked.push((id, indices));
    }
    ranked.sort_by(|(a, _), (b, _)| a.cmp(b));
    require(
        ranked.len() >= 4,
        "too few independent article components for split",
    )?;
    let mut membership = vec![0; selected.len()];
    let mut components = Vec::new();
    for (rank, (id, indices)) in ranked.into_iter().enumerate() {
        let partition = if rank % 4 == 0 {
            Partition::InternalReserve
        } else {
            Partition::Fit
        };
        let articles = indices
            .iter()
            .map(|&i| &selected[i].key.0)
            .collect::<BTreeSet<_>>()
            .len();
        let questions = indices.iter().map(|&i| selected[i].questions.len()).sum();
        for &i in &indices {
            membership[i] = rank;
        }
        components.push(Component {
            id,
            partition,
            articles,
            passages: indices.len(),
            questions,
        });
    }
    Ok((components, membership))
}

fn inventory(
    tokenizer: &ByteBpeTokenizer,
    row: &Selected,
    question: &Question,
    component: &Component,
    allowed: &Allowed,
) -> Result<Inventory> {
    let content = format!("{} {}", row.passage, question.question);
    let raw_prefix = content.len() - content.trim_start().len();
    let body = format!(" {}", content.trim());
    let role = Message {
        role: "user",
        content: &content,
    };
    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
    let encoder = protocol.bind(tokenizer)?;
    let open = encoder.encode_assistant_prefix(&[role]);
    let history = encoder.encode_open_history(&[role]);
    let content_ids = tokenizer.encode(&body);
    let content_base = history
        .tokens
        .len()
        .checked_sub(content_ids.len())
        .ok_or("content is wider than prefix")?;
    require(
        open.emitted_turns == 1
            && open.special_token_occurrences == 0
            && open.response_mask.iter().all(|&bit| bit == 0)
            && open.tokens.starts_with(&history.tokens)
            && history.tokens.get(content_base..) == Some(content_ids.as_slice())
            && tokenizer.decode_bytes(&content_ids) == body.as_bytes(),
        format!(
            "ordinary input role or byte parity failed for {}",
            question.id
        ),
    )?;
    let mut candidates = Vec::with_capacity(content_ids.len());
    let mut cursor = 0;
    for (index, id) in content_ids.into_iter().enumerate() {
        let next = cursor + tokenizer.decode_bytes(&[id]).len();
        require(next > cursor, "empty serialized content piece")?;
        let original_bytes = raw_prefix + cursor.saturating_sub(1)..raw_prefix + next - 1;
        require(
            original_bytes.end <= content.len(),
            "invalid serialized content byte range",
        )?;
        candidates.push(Candidate {
            absolute: content_base + index,
            id,
            role: "user",
            turn: 0,
            touches_passage: original_bytes.start < row.passage.len()
                && original_bytes.end > original_bytes.start,
            serialized_bytes: cursor..next,
            original_bytes,
        });
        cursor = next;
    }
    require(cursor == body.len(), "unaccounted ordinary bytes")?;
    let mut packed_ids = Vec::with_capacity(2 * open.tokens.len());
    for &id in &open.tokens {
        packed_ids.extend(u16::try_from(id)?.to_le_bytes());
    }
    let messages = vec![RoleText {
        role: "user",
        content,
    }];
    Ok(Inventory {
        case_id: question.id.clone(),
        question: question.question.clone(),
        component: component.id.clone(),
        partition: component.partition,
        article: row.key.0.clone(),
        paragraph: row.key.1,
        passage_sha256: row.passage_sha256.clone(),
        passage_bytes: 0..row.passage.len(),
        messages_sha256: sha(&serde_json::to_vec(&messages)?),
        messages,
        prefix_u16le_sha256: sha(&packed_ids),
        search_first_id: open.tokens.len().saturating_sub(WINDOW),
        prefix: open.tokens,
        candidates,
        in_4329_roster: row.roster_ids.contains(&question.id),
        in_4330_fit: allowed.in_prior_fit.contains(&question.id),
        passage_in_4330_fit: row
            .roster_ids
            .iter()
            .any(|id| allowed.in_prior_fit.contains(id)),
    })
}

struct Freeze {
    components: Vec<Component>,
    inventories: Vec<Inventory>,
    pairs: Vec<Pair>,
    counts: BTreeMap<Partition, Counts>,
}

fn freeze(
    selected: &[Selected],
    allowed: &Allowed,
    tokenizer: &ByteBpeTokenizer,
) -> Result<Freeze> {
    let (components, membership) = connected_components(selected)?;
    let mut inventories = Vec::new();
    let mut pairs = Vec::new();
    let mut counts = BTreeMap::new();
    for (i, row) in selected.iter().enumerate() {
        let component = &components[membership[i]];
        let totals = counts.entry(component.partition).or_default();
        count(totals, "passages", 1);
        count(totals, "questions", row.questions.len());
        for (first, _) in &row.questions {
            let row = inventory(tokenizer, row, first, component, allowed)?;
            count(
                totals,
                "prior_4329_roster_questions",
                usize::from(row.in_4329_roster),
            );
            count(
                totals,
                "prior_4330_fit_questions",
                usize::from(row.in_4330_fit),
            );
            count(
                totals,
                "questions_with_prefix_trim_at_192",
                usize::from(row.search_first_id != 0),
            );
            inventories.push(row);
        }
        for (i, (first, _)) in row.questions.iter().enumerate() {
            for (second, _) in &row.questions[i + 1..] {
                count(totals, "all_unordered_question_id_pairs", 1);
                if first.question == second.question {
                    count(totals, "identical_question_text_pairs_excluded", 1);
                    continue;
                }
                let case_ids = [first.id.clone(), second.id.clone()];
                let pair_id = sha(&serde_json::to_vec(&(&row.key, &case_ids))?);
                pairs.push(Pair {
                    pair_id,
                    case_ids,
                    component: component.id.clone(),
                    partition: component.partition,
                });
                count(totals, "frozen_different_question_text_pairs", 1);
            }
        }
    }
    for component in &components {
        let totals = counts.entry(component.partition).or_default();
        count(totals, "components", 1);
        count(totals, "articles", component.articles);
    }
    Ok(Freeze {
        components,
        inventories,
        pairs,
        counts,
    })
}

impl Freeze {
    fn files(&self) -> Result<BTreeMap<String, Vec<u8>>> {
        let mut files = BTreeMap::from([("components.json".into(), json_file(&self.components)?)]);
        for partition in [Partition::Fit, Partition::InternalReserve] {
            let inputs: Vec<_> = self
                .inventories
                .iter()
                .filter(|row| row.partition == partition)
                .collect();
            let pairs: Vec<_> = self
                .pairs
                .iter()
                .filter(|row| row.partition == partition)
                .collect();
            files.insert(
                format!("{}-inputs.jsonl", partition.name()),
                jsonl(&inputs)?,
            );
            files.insert(format!("{}-pairs.jsonl", partition.name()), jsonl(&pairs)?);
        }
        let members: BTreeMap<_, _> = files
            .iter()
            .map(|(path, bytes)| (path, sha(bytes)))
            .collect();
        let receipt = serde_json::json!({
            "format": "codex-4383-input-freeze-v1",
            "squad_train_sha256": TRAIN.1,
            "prior_4329_train_roster_sha256": ROSTER.1,
            "prior_4330_train_fit_sha256": PRIOR_FIT.1,
            "tokenizer_sha256": TOKENIZER.1,
            "window_ids": WINDOW,
            "component_salt": SALT,
            "partitions": self.counts,
            "members": members,
        });
        files.insert("FREEZE.json".into(), json_file(&receipt)?);
        Ok(files)
    }
}

fn verify_freeze(path: &Path, expected: &BTreeMap<String, Vec<u8>>) -> Result<String> {
    for (name, bytes) in expected.iter().filter(|(name, _)| *name != "FREEZE.json") {
        require(
            fs::read(path.join(name))? == *bytes,
            format!("sealed freeze does not reproduce: {name}"),
        )?;
    }
    let receipt = &expected["FREEZE.json"];
    require(
        fs::read(path.join("FREEZE.json"))? == *receipt,
        "sealed freeze receipt does not reproduce",
    )?;
    Ok(sha(receipt))
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (command, runs, frozen, output) =
        match args.as_slice() {
            [command, runs, frozen] if command == "freeze" => {
                (command, Path::new(runs), Path::new(frozen), None)
            }
            [command, runs, frozen, output] if command == "grade-fit" => (
                command,
                Path::new(runs),
                Path::new(frozen),
                Some(Path::new(output)),
            ),
            _ => return Err(
                "usage: question-source-intake freeze RUNS FREEZE | grade-fit RUNS FREEZE GRADE"
                    .into(),
            ),
        };
    let allowed = Allowed::load(runs)?;
    let selected = select(&pinned(runs, TRAIN)?, &allowed)?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(runs, TOKENIZER)?)
        .ok_or("pinned tokenizer could not be decoded")?;
    let inventory = freeze(&selected, &allowed, &tokenizer)?;
    let files = inventory.files()?;
    if command == "freeze" {
        fs::create_dir(frozen)?;
        for (name, bytes) in files.iter().filter(|(name, _)| *name != "FREEZE.json") {
            write_new(&frozen.join(name), bytes)?;
        }
        write_new(&frozen.join("FREEZE.json"), &files["FREEZE.json"])?;
    } else if let Some(output) = output {
        let freeze_sha256 = verify_freeze(frozen, &files)?;
        grade::write_fit(output, &tokenizer, &selected, &inventory, &freeze_sha256)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn freeze_ignores_annotation_values_and_outside_paragraph_questions() -> Result<()> {
        let roster = ["a", "b"].map(|id| RosterRow {
            case_id: id.into(),
            paired_with: if id == "a" { "b" } else { "a" }.into(),
            article: "Allowed".into(),
            paragraph: 0,
            passage_sha256: sha(b"Exact passage"),
            question: format!("{id}?"),
        });
        let allowed = Allowed {
            paragraphs: BTreeMap::from([(("Allowed".into(), 0), Vec::from(roster))]),
            in_prior_fit: BTreeSet::new(),
        };
        let raw = json!({
            "version": "v2.0",
            "data": [{
                "title": "Allowed",
                "paragraphs": [{
                    "context": "Exact passage",
                    "qas": [
                        {"id": "a", "question": "a?", "answers": "invalid as annotations"},
                        {"id": "b", "question": "b?", "is_impossible": {"invalid": true}},
                        {"id": "c", "question": "c?", "plausible_answers": 42}
                    ]
                }, {"context": "Outside the allowlist", "qas": 42}]
            }]
        });
        let rows = select(&serde_json::to_vec(&raw)?, &allowed)?;
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0]
                .questions
                .iter()
                .map(|(question, _)| question.id.as_str())
                .collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        let mut false_identity = raw;
        false_identity["data"][0]["paragraphs"][0]["context"] = json!("Changed passage");
        assert!(select(&serde_json::to_vec(&false_identity)?, &allowed).is_err());
        Ok(())
    }

    #[test]
    fn connected_split_keeps_transitive_overlaps_together() -> Result<()> {
        let specimens = [
            ("Article a", 0, "one", "Who was he?"),
            ("Article a", 1, "two", "An answer?"),
            ("Article b", 0, "three", "WHO was he!"),
            ("Article c", 0, "Three.", "A question?"),
            ("Article d", 0, "four", "Other d?"),
            ("Article e", 0, "five", "Other e?"),
            ("Article f", 0, "six", "Other f?"),
        ];
        let selected: Vec<_> = specimens
            .into_iter()
            .enumerate()
            .map(|(index, (title, paragraph, passage, question))| {
                Ok(Selected {
                    key: (title.into(), paragraph),
                    passage: passage.into(),
                    passage_sha256: sha(passage.as_bytes()),
                    questions: vec![(
                        Question {
                            id: format!("q-{index}"),
                            question: question.into(),
                        },
                        RawValue::from_string("null".into())?,
                    )],
                    roster_ids: BTreeSet::new(),
                })
            })
            .collect::<Result<_>>()?;
        let (components, members) = connected_components(&selected)?;
        assert_eq!(components.len(), 4);
        assert!(members[..4].iter().all(|&member| member == members[0]));
        assert_eq!(
            components
                .iter()
                .filter(|part| part.partition == Partition::InternalReserve)
                .count(),
            1
        );
        Ok(())
    }
}
