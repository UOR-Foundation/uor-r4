use super::{digest, encode, pinned, require, History, Result, Turn};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, value::RawValue, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
    path::Path,
};
use uor_r4_tokenizer::{dialogue::DialogueEncoder, ByteBpeTokenizer};

const TRAIN: (&str, &str) = (
    "20261127-codex-whole-turn-census/supply-inputs/squad-train-v2.0.json",
    "68dcfbb971bd3e96d5b46c7177b16c1a4e7d4bdef19fb204502738552dede002",
);
const PAIRS: (&str, &str) = (
    "20261128-codex-native-question-source-intake-v3/grade/fit-rows.jsonl",
    "a31a31ad93db3ab0bfb74dd8cfabb21687b9e59da2c9d8800f1c6fe5be096e16",
);
const QUESTIONS: (&str, &str) = (
    "20261128-codex-native-question-source-intake-v3/grade/questions.jsonl",
    "c3bb6a0d086fcbbee8168a6ad754263b59b5facf22b46ecac485537bb563dec7",
);
const INPUTS: (&str, &str) = (
    "20261128-codex-native-question-source-intake-v3/freeze/fit-inputs.jsonl",
    "0760f9f71f15a2b8a641b46f286654c3fbd1438cc439bee62dc9b1e1165882a5",
);

#[derive(Deserialize)]
struct Pair {
    pair_id: String,
    case_ids: [String; 2],
    component: String,
    article: String,
    paragraph: usize,
    passage_sha256: String,
    accepted: bool,
}

#[derive(Deserialize)]
struct Inventory {
    case_id: String,
    partition: String,
    question: String,
    prefix: Vec<u16>,
    messages: Vec<Turn>,
}

#[derive(Deserialize)]
struct Grade {
    case_id: String,
    source: Option<Source>,
    published_impossible: bool,
    reasons: Vec<String>,
}

#[derive(Deserialize)]
struct Source {
    char_start: usize,
    bytes: Range<usize>,
    text: String,
    copy_tokens: Range<usize>,
    response_ids: Vec<u16>,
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
struct Identity {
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
    text: String,
    answer_start: usize,
}

struct Original {
    question: Question,
    article: String,
    paragraph: usize,
    passage: String,
}

fn rows<T: DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(bytes)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}

fn normalize(source: &str) -> String {
    source
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .flat_map(|word| [word.to_lowercase(), " ".into()])
        .collect::<String>()
        .trim_end()
        .to_owned()
}

fn originals(bytes: &[u8], pairs: &[Pair]) -> Result<BTreeMap<String, Original>> {
    let wanted: BTreeSet<_> = pairs.iter().flat_map(|pair| pair.case_ids.iter()).collect();
    let mut locations: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();
    for pair in pairs {
        locations
            .entry(&pair.article)
            .or_default()
            .insert(pair.paragraph);
    }
    let dataset: Dataset<'_> = serde_json::from_slice(bytes)?;
    require(
        dataset.version == "v2.0",
        "unsupported published SQuAD version",
    )?;
    let mut originals = BTreeMap::new();
    for entry in dataset.data {
        let article: Article<'_> = serde_json::from_str(entry.get())?;
        let Some(paragraphs) = locations.get(article.title.as_str()) else {
            continue;
        };
        for &index in paragraphs {
            let raw = article
                .paragraphs
                .get(index)
                .ok_or("published paragraph absent")?;
            let paragraph: Paragraph<'_> = serde_json::from_str(raw.get())?;
            for raw_question in paragraph.qas {
                let identity: Identity = serde_json::from_str(raw_question.get())?;
                if wanted.contains(&identity.id) {
                    let question = serde_json::from_str(raw_question.get())?;
                    require(
                        originals
                            .insert(
                                identity.id,
                                Original {
                                    question,
                                    article: article.title.clone(),
                                    paragraph: index,
                                    passage: paragraph.context.clone(),
                                },
                            )
                            .is_none(),
                        "published question ID repeated",
                    )?;
                }
            }
        }
    }
    require(
        originals.len() == wanted.len(),
        "missing supported original question",
    )?;
    Ok(originals)
}

fn verify(
    pair: &Pair,
    original: &Original,
    grade: &Grade,
    inventory: &Inventory,
    tokenizer: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
) -> Result<History> {
    let question = &original.question;
    let [answer] = question.answers.as_slice() else {
        return Err("expected single published span".into());
    };
    let source = grade
        .source
        .as_ref()
        .ok_or("missing original source in supported grade")?;
    let byte_start = original
        .passage
        .char_indices()
        .nth(answer.answer_start)
        .map(|(offset, _)| offset)
        .ok_or("published character offset absent")?;
    let byte_end = byte_start + answer.text.len();
    require(
        !question.is_impossible
            && !grade.published_impossible
            && grade.reasons.is_empty()
            && original.article == pair.article
            && original.paragraph == pair.paragraph
            && digest(original.passage.as_bytes()) == pair.passage_sha256
            && question.id == grade.case_id
            && question.id == inventory.case_id
            && inventory.partition == "fit"
            && question.question == inventory.question
            && original.passage.get(byte_start..byte_end) == Some(answer.text.as_str())
            && source.bytes == (byte_start..byte_end)
            && source.char_start == answer.answer_start
            && source.text == answer.text,
        "published article/question/answer/offset did not reproduce supported source identity",
    )?;
    let turns = vec![Turn::new(
        "user",
        format!("{} {}", original.passage, question.question),
    )];
    let (prefix, expected) = encode(encoder, &turns, &answer.text)?;
    let content = &expected[..expected.len() - 1];
    let source_ids = content.iter().map(|&id| u32::from(id)).collect::<Vec<_>>();
    require(
        inventory.messages == turns
            && inventory.prefix == prefix
            && source.response_ids == content
            && prefix.get(source.copy_tokens.clone()) == Some(content)
            && tokenizer.decode_bytes(&source_ids) == format!(" {}", answer.text).as_bytes(),
        "complete published source does not match its original token slice and role tape",
    )?;
    Ok(History {
        turns,
        prefix,
        expected,
        reference: answer.text.clone(),
        evidence: json!({"pair_id": pair.pair_id, "case_id": question.id, "article": original.article,
            "paragraph": original.paragraph, "component": pair.component, "passage_sha256": pair.passage_sha256,
            "char_start": answer.answer_start, "bytes": source.bytes, "copy_tokens": source.copy_tokens,
            "question": question.question}),
    })
}

struct Split {
    pairs: Vec<[History; 2]>,
    passages: BTreeSet<String>,
    questions: BTreeSet<String>,
    counts: BTreeMap<&'static str, usize>,
}

impl Split {
    fn new() -> Self {
        Self {
            pairs: Vec::new(),
            passages: BTreeSet::new(),
            questions: BTreeSet::new(),
            counts: BTreeMap::new(),
        }
    }
}

pub(super) fn select(
    runs: &Path,
    tokenizer: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
) -> Result<([Vec<[History; 2]>; 2], Value)> {
    let mut pairs: Vec<Pair> = rows(&pinned(runs, PAIRS)?)?;
    pairs.sort_unstable_by(|a, b| a.pair_id.cmp(&b.pair_id));
    require(
        pairs.len() == 371
            && pairs.windows(2).all(|w| w[0].pair_id != w[1].pair_id)
            && pairs
                .iter()
                .all(|pair| pair.accepted && pair.case_ids[0] != pair.case_ids[1]),
        "eligible 4383 pair universe drift",
    )?;
    let components: Vec<_> = pairs
        .iter()
        .map(|pair| &pair.component)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    require(components.len() == 18, "open 4383 component count drift")?;
    let membership: BTreeMap<_, _> = components
        .into_iter()
        .enumerate()
        .map(|(rank, id)| (id, rank % 2))
        .collect();

    let original = originals(&pinned(runs, TRAIN)?, &pairs)?;
    let grades: BTreeMap<_, _> = rows::<Grade>(&pinned(runs, QUESTIONS)?)?
        .into_iter()
        .map(|row| (row.case_id.clone(), row))
        .collect();
    let inputs: BTreeMap<_, _> = rows::<Inventory>(&pinned(runs, INPUTS)?)?
        .into_iter()
        .map(|row| (row.case_id.clone(), row))
        .collect();
    let mut splits = [Split::new(), Split::new()];

    for pair in &pairs {
        let split = &mut splits[*membership.get(&pair.component).ok_or("component absent")?];
        let source = |case: &String| -> Result<&Original> {
            original
                .get(case)
                .ok_or_else(|| "case absent from pinned original TRAIN".into())
        };
        let history = |case: &String| -> Result<History> {
            verify(
                pair,
                source(case)?,
                grades.get(case).ok_or("case absent from grade")?,
                inputs.get(case).ok_or("case absent from role inventory")?,
                tokenizer,
                encoder,
            )
        };
        let [case_a, case_b] = &pair.case_ids;
        let a = history(case_a)?;
        let b = history(case_b)?;
        let original_a = source(case_a)?;
        let original_b = source(case_b)?;
        let passage = normalize(&original_a.passage);
        let qa = normalize(&original_a.question.question);
        let qb = normalize(&original_b.question.question);
        require(
            original_a.passage == original_b.passage,
            "pair source paragraphs differ",
        )?;
        let outcome = if a.expected.len().max(b.expected.len()) > 8 {
            "answer_exceeds_eight_ids"
        } else if a.expected[0] == b.expected[0] {
            "same_first_id"
        } else if a.prefix.len().max(b.prefix.len()) > 1078 {
            "prefix_exceeds_trainer_limit"
        } else if split.passages.contains(&passage) {
            "passage_already_selected"
        } else if qa == qb || split.questions.contains(&qa) || split.questions.contains(&qb) {
            "question_already_selected_or_same"
        } else if split.pairs.len() == 8 {
            "eligible_after_split_limit"
        } else {
            split.passages.insert(passage);
            split.questions.extend([qa, qb]);
            split.pairs.push([a, b]);
            "selected"
        };
        *split.counts.entry(outcome).or_default() += 1;
    }
    let [fit, dev] = splits;
    require(
        fit.pairs.len() == 8
            && dev.pairs.len() == 8
            && fit.passages.is_disjoint(&dev.passages)
            && fit.questions.is_disjoint(&dev.questions),
        "selection could not construct two disjoint eight-pair splits",
    )?;
    let summary = json!({"universe_pairs": pairs.len(), "component_split": membership,
        "fit_counts": fit.counts, "development_counts": dev.counts,
        "input_sha256": { (TRAIN.0): TRAIN.1, (PAIRS.0): PAIRS.1, (QUESTIONS.0): QUESTIONS.1, (INPUTS.0): INPUTS.1 }});
    Ok(([fit.pairs, dev.pairs], summary))
}
