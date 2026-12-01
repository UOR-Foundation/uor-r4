use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    env,
    error::Error,
    fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const SOURCE: &str = "68dcfbb971bd3e96d5b46c7177b16c1a4e7d4bdef19fb204502738552dede002";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const MIN_PER_POSITION: [usize; 2] = [12, 25];

#[derive(Deserialize)]
struct Corpus {
    data: Vec<Article>,
}
#[derive(Deserialize)]
struct Article {
    title: String,
    paragraphs: Vec<Paragraph>,
}
#[derive(Deserialize)]
struct Paragraph {
    context: String,
    qas: Vec<Question>,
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

#[derive(Default)]
struct Denied {
    articles: HashSet<String>,
    question_ids: HashSet<String>,
    question_words: HashSet<String>,
    passage_hashes: HashSet<String>,
    text_windows: HashSet<u64>,
}

#[derive(Deserialize)]
struct Input {
    family: String,
    kind: String,
    path: PathBuf,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Editorial {
    vetoes: HashSet<String>,
    train_confirmed: Vec<String>,
    transfer_confirmed: Vec<String>,
}

#[derive(Clone, Serialize)]
struct Fact {
    id: String,
    question: String,
    answer: String,
    edited_answer: String,
    start: usize,
    end: usize,
    edited_start: usize,
    edited_end: usize,
}

#[derive(Clone, Serialize)]
struct Group {
    id: String,
    article: String,
    paragraph_index: usize,
    passage: String,
    edited_passage: String,
    edited_slot: usize,
    questions: [Fact; 2],
}

fn require(ok: bool, reason: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(reason.into())
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn normalize(value: &str) -> String {
    value
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

fn windows(raw: &str) -> Vec<u64> {
    let normalized = normalize(raw);
    let words: Vec<_> = normalized.split_whitespace().collect();
    words
        .windows(16)
        .map(|window| {
            let mut hash = 0xcbf29ce484222325_u64;
            for byte in window.iter().flat_map(|word| word.bytes().chain([0])) {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
            hash
        })
        .collect()
}

impl Denied {
    fn consume(&mut self, node: &Value, key: &str, kind: &str) {
        if let Some(object) = node.as_object() {
            for (k, value) in object {
                self.consume(value, k, kind);
            }
        } else if let Some(array) = node.as_array() {
            for value in array {
                self.consume(value, key, kind);
            }
        } else if let Some(raw) = node.as_str() {
            match key {
                "article" | "articles" | "title" | "titles" | "article_title" => {
                    self.articles.insert(normalize(raw));
                }
                "passage_sha256" | "context_sha256" | "paragraph_sha256" => {
                    self.passage_hashes.insert(raw.to_owned());
                }
                "question_id" | "query_id" => {
                    self.question_ids.insert(raw.to_owned());
                }
                "id" | "case_id"
                    if raw.len() == 24 && raw.bytes().all(|b| b.is_ascii_hexdigit()) =>
                {
                    self.question_ids.insert(raw.to_owned());
                }
                "question" | "question_text"
                    if raw.len() == 24 && raw.bytes().all(|b| b.is_ascii_hexdigit()) =>
                {
                    self.question_ids.insert(raw.to_owned());
                }
                "question" | "question_text" if !normalize(raw).is_empty() => {
                    self.question_words.insert(normalize(raw));
                }
                _ => {}
            }
            if kind == "text" {
                self.text_windows.extend(windows(raw));
            }
        }
    }

    fn sizes(&self) -> [usize; 5] {
        [
            self.articles.len(),
            self.question_ids.len(),
            self.question_words.len(),
            self.passage_hashes.len(),
            self.text_windows.len(),
        ]
    }

    fn passage(&self, raw: &str) -> bool {
        self.passage_hashes.contains(&sha(raw.as_bytes()))
            || windows(raw).iter().any(|w| self.text_windows.contains(w))
    }

    fn question(&self, q: &Question) -> bool {
        self.question_ids.contains(&q.id) || self.question_words.contains(&normalize(&q.question))
    }
}

fn load_history(registry: &[Input]) -> Result<(Denied, Vec<Value>)> {
    let mut index = Denied::default();
    let mut receipt = Vec::new();
    for input in registry {
        require(
            matches!(input.kind.as_str(), "text" | "identity"),
            "unknown history parser",
        )?;
        let bytes = fs::read(&input.path)?;
        let before = index.sizes();
        if input.path.extension().is_some_and(|e| e == "jsonl") {
            for line in std::str::from_utf8(&bytes)?.lines() {
                index.consume(&serde_json::from_str(line)?, "", &input.kind);
            }
        } else {
            index.consume(&serde_json::from_slice(&bytes)?, "", &input.kind);
        }
        let added: Vec<_> = index
            .sizes()
            .iter()
            .zip(before)
            .map(|(after, old)| after - old)
            .collect();
        receipt.push(json!({"family":input.family,"kind":input.kind,"sha256":sha(&bytes),"bytes":bytes.len(),"added":added}));
    }
    Ok((index, receipt))
}

fn standalone(text: &str, start: usize, end: usize) -> bool {
    !text[..start].ends_with(char::is_alphanumeric)
        && !text[end..].starts_with(char::is_alphanumeric)
}

fn literal_sites(haystack: &str, needle: &str) -> usize {
    haystack
        .match_indices(needle)
        .filter(|(i, value)| standalone(haystack, *i, *i + value.len()))
        .count()
}

fn one_fact(passage: &str, qa: &Question, denied: &Denied) -> Option<Fact> {
    if qa.is_impossible
        || !qa.question.ends_with('?')
        || denied.question(qa)
        || qa.question.contains(['\n', '\r'])
        || qa.question.trim() != qa.question
        || qa.answers.is_empty()
    {
        return None;
    }
    let answer = &qa.answers[0];
    if answer.text.is_empty()
        || answer.text.trim() != answer.text
        || answer.text.len() > 42
        || answer.text.split_whitespace().count() > 6
        || !qa
            .answers
            .iter()
            .all(|a| a.text == answer.text && a.answer_start == answer.answer_start)
        || literal_sites(passage, &answer.text) != 1
        || literal_sites(&qa.question.to_lowercase(), &answer.text.to_lowercase()) != 0
    {
        return None;
    }
    let start = passage.char_indices().nth(answer.answer_start)?.0;
    let end = start + answer.text.len();
    if passage.get(start..end) != Some(answer.text.as_str()) || !standalone(passage, start, end) {
        return None;
    }
    Some(Fact {
        id: qa.id.clone(),
        question: qa.question.clone(),
        answer: answer.text.clone(),
        edited_answer: answer.text.clone(),
        start,
        end,
        edited_start: start,
        edited_end: end,
    })
}

fn year_edit(passage: &str, query: &Fact) -> Option<String> {
    let question = normalize(&query.question);
    let year = query.answer.parse::<u32>().ok()?;
    if query.answer.len() != 4
        || !(1500..=2016).contains(&year)
        || !(question.starts_with("when ") || question.split_whitespace().any(|w| w == "year"))
    {
        return None;
    }
    // Stay in the same decade and text width. Reject nearby identical years and
    // common date-range spellings. A separate reading still checks chronology.
    let before = passage[..query.start].trim_end();
    let after = passage[query.end..].trim_start();
    if before.ends_with(['-', '–', '—', '/']) || after.starts_with(['-', '–', '—', '/']) {
        return None;
    }
    [year + 1, year - 1]
        .into_iter()
        .filter(|choice| choice / 10 == year / 10)
        .map(|choice| choice.to_string())
        .find(|choice| {
            literal_sites(passage, choice) == 0 && literal_sites(&query.question, choice) == 0
        })
}

struct Tape {
    prefix: Vec<u32>,
    target: Vec<u32>,
    fact_sites: [Vec<usize>; 2],
}

fn checked_ids(
    tokenizer: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
    passage: &str,
    facts: &[Fact; 2],
    fact: &Fact,
    edited: bool,
) -> Option<Tape> {
    let prompt = format!("{passage} {}", fact.question);
    let answer = if edited {
        &fact.edited_answer
    } else {
        &fact.answer
    };
    let user = Message {
        role: "user",
        content: &prompt,
    };
    let (prefix, user_range) = encoder.encode_assistant_prefix_with_user_range(&[user]);
    let full = encoder.encode_document(&[
        Message {
            role: "user",
            content: &prompt,
        },
        Message {
            role: "assistant",
            content: answer,
        },
    ]);
    let suffix = full.tokens.strip_prefix(prefix.tokens.as_slice())?;
    if prefix.tokens.is_empty()
        || prefix.tokens.len() + suffix.len() > 512
        || !(2..=16).contains(&suffix.len())
        || suffix.last() != Some(&1)
        || full.special_token_occurrences != 0
        || prefix.response_mask.iter().any(|&m| m != 0)
        || full.response_mask[prefix.tokens.len()..]
            .iter()
            .any(|&m| m != 1)
    {
        return None;
    }
    let user_range = user_range?;
    let raw = format!(" {prompt}");
    let mut cursor = 0;
    let mut covered = [0, 0];
    let mut fact_sites = [Vec::new(), Vec::new()];
    for index in user_range {
        let piece = tokenizer.decode_bytes(&[prefix.tokens[index]]);
        let start = cursor;
        cursor += piece.len();
        if piece.is_empty() || raw.as_bytes().get(start..cursor)? != piece {
            return None;
        }
        for (slot, source) in facts.iter().enumerate() {
            // The literal-role encoder inserts one leading user-content space.
            let left = source.start + 1;
            let right = source.end + 1;
            if start < right && left < cursor {
                if cursor > right || (start < left && raw.as_bytes().get(start..left)? != b" ") {
                    return None;
                }
                covered[slot] += cursor.min(right) - start.max(left);
                fact_sites[slot].push(index);
            }
        }
    }
    if cursor != raw.len() || covered != facts.each_ref().map(|source| source.end - source.start) {
        return None;
    }
    Some(Tape {
        prefix: prefix.tokens,
        target: suffix.to_vec(),
        fact_sites,
    })
}

fn qualify(
    tokenizer: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
    article: &str,
    index: usize,
    passage: &str,
    a: &Fact,
    b: &Fact,
    edited_slot: usize,
    replacement: String,
) -> Option<Group> {
    if a.end > b.start
        || a.id == b.id
        || normalize(&a.question) == normalize(&b.question)
        || normalize(&a.answer) == normalize(&b.answer)
        || literal_sites(&a.question.to_lowercase(), &b.answer.to_lowercase()) != 0
        || literal_sites(&b.question.to_lowercase(), &a.answer.to_lowercase()) != 0
    {
        return None;
    }
    let mut questions = [a.clone(), b.clone()];
    let edited = &mut questions[edited_slot];
    if literal_sites(&a.question, &replacement) != 0
        || literal_sites(&b.question, &replacement) != 0
    {
        return None;
    }
    let edited_passage = format!(
        "{}{replacement}{}",
        &passage[..edited.start],
        &passage[edited.end..]
    );
    edited.edited_answer = replacement;
    let mut endings = Vec::new();
    for (slot, q) in questions.iter().enumerate() {
        let original = checked_ids(tokenizer, encoder, passage, &questions, q, false)?;
        let after = checked_ids(tokenizer, encoder, &edited_passage, &questions, q, true)?;
        let changed: Vec<_> = original
            .prefix
            .iter()
            .zip(&after.prefix)
            .enumerate()
            .filter_map(|(i, (a, b))| (a != b).then_some(i))
            .collect();
        if original.prefix.len() != after.prefix.len()
            || original.target.len() != after.target.len()
            || (original.target != after.target) != (slot == edited_slot)
            || original.fact_sites != after.fact_sites
            || changed.is_empty()
            || changed
                .iter()
                .any(|i| !original.fact_sites[edited_slot].contains(i))
            || literal_sites(&edited_passage, &q.edited_answer) != 1
        {
            return None;
        }
        endings.push((original.target, after.target));
    }
    if endings[0].0 == endings[1].0 || endings[0].1 == endings[1].1 {
        return None;
    }
    let id = sha(format!(
        "4411/v1\0{article}\0{index}\0{}\0{}\0{edited_slot}",
        a.id, b.id
    )
    .as_bytes());
    Some(Group {
        id,
        article: article.to_owned(),
        paragraph_index: index,
        passage: passage.to_owned(),
        edited_passage,
        edited_slot,
        questions,
    })
}

fn collect(
    corpus: Corpus,
    tokenizer: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
    history: &Denied,
) -> (Vec<Group>, BTreeMap<&'static str, usize>) {
    let mut counts = BTreeMap::new();
    let mut increment = |key| *counts.entry(key).or_default() += 1;
    let mut candidates = Vec::new();
    for article in corpus.data {
        increment("source_articles");
        if history.articles.contains(&normalize(&article.title))
            || article
                .paragraphs
                .iter()
                .any(|p| history.passage(&p.context) || p.qas.iter().any(|q| history.question(q)))
        {
            increment("historical_articles_excluded");
            continue;
        }
        for (index, paragraph) in article.paragraphs.iter().enumerate() {
            if paragraph.context.contains(['\n', '\r'])
                || paragraph.context.trim() != paragraph.context
                || !(80..=1500).contains(&paragraph.context.len())
            {
                continue;
            }
            let mut facts: Vec<_> = paragraph
                .qas
                .iter()
                .filter_map(|q| one_fact(&paragraph.context, q, history))
                .collect();
            facts.sort_by_key(|fact| (fact.start, fact.end));
            for (i, a) in facts.iter().enumerate() {
                for b in &facts[i + 1..] {
                    if a.end > b.start {
                        continue;
                    }
                    for (edited_slot, fact) in [a, b].into_iter().enumerate() {
                        let Some(replacement) = year_edit(&paragraph.context, fact) else {
                            continue;
                        };
                        increment("year_edit_pairs_examined");
                        if let Some(candidate) = qualify(
                            tokenizer,
                            encoder,
                            &article.title,
                            index,
                            &paragraph.context,
                            a,
                            b,
                            edited_slot,
                            replacement,
                        ) {
                            increment("eligible_pairs");
                            candidates.push(candidate);
                        }
                    }
                }
            }
        }
    }
    (candidates, counts)
}

fn available(occupied: &Denied, group: &Group) -> bool {
    !occupied.articles.contains(&normalize(&group.article))
        && !occupied.passage(&group.passage)
        && !occupied.passage(&group.edited_passage)
        && group
            .questions
            .iter()
            .all(|q| !occupied.question_words.contains(&normalize(&q.question)))
}

fn reserve(occupied: &mut Denied, group: &Group) {
    occupied.articles.insert(normalize(&group.article));
    occupied.text_windows.extend(windows(&group.passage));
    occupied.text_windows.extend(windows(&group.edited_passage));
    occupied
        .question_words
        .extend(group.questions.iter().map(|q| normalize(&q.question)));
}

fn select(
    candidates: &[Group],
    occupied: &mut Denied,
    salt: &str,
    each: usize,
    mut both: [Vec<Group>; 2],
) -> [Vec<Group>; 2] {
    let mut sorted: Vec<_> = candidates.iter().collect();
    sorted.sort_by_cached_key(|group| sha(format!("{salt}/{}", group.id).as_bytes()));
    for group in sorted {
        if both[group.edited_slot].len() >= each || !available(occupied, group) {
            continue;
        }
        reserve(occupied, group);
        both[group.edited_slot].push(group.clone());
    }
    both
}

fn confirmed(
    candidates: &[Group],
    occupied: &mut Denied,
    ids: &[String],
    each: usize,
) -> Result<[Vec<Group>; 2]> {
    let mut result = [Vec::new(), Vec::new()];
    for id in ids {
        let group = candidates
            .iter()
            .find(|group| &group.id == id)
            .ok_or("confirmed row was vetoed or is ineligible")?;
        require(
            available(occupied, group) && result[group.edited_slot].len() < each,
            "confirmed row collides or exceeds a position quota",
        )?;
        reserve(occupied, group);
        result[group.edited_slot].push(group.clone());
    }
    Ok(result)
}

fn write_groups(path: &Path, selections: &[Vec<Group>; 2]) -> Result<String> {
    let mut output = BufWriter::new(fs::File::create_new(path)?);
    for group in selections[0]
        .iter()
        .zip(&selections[1])
        .flat_map(|(a, b)| [a, b])
        .chain(selections[0].iter().skip(selections[1].len()))
        .chain(selections[1].iter().skip(selections[0].len()))
    {
        serde_json::to_writer(&mut output, group)?;
        writeln!(output)?;
    }
    output.flush()?;
    Ok(sha(&fs::read(path)?))
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [source, tokenizer, history, output, rest @ ..] = &args[..] else {
        return Err(
            "usage: v4-real-fact-supply SQUAD_TRAIN TOKENIZER HISTORY_REGISTRY NEW_OUTPUT [EDITORIAL_JSON]".into(),
        );
    };
    require(
        rest.len() <= 1,
        "expected at most one editorial decision file",
    )?;
    let source = fs::read(source)?;
    let tokenizer = fs::read(tokenizer)?;
    require(
        sha(&source) == SOURCE && sha(&tokenizer) == TOKENIZER,
        "unexpected source or tokenizer SHA-256",
    )?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer).ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let history_bytes = fs::read(history)?;
    let history: Vec<Input> = serde_json::from_slice(&history_bytes)?;
    require(history.len() >= 10, "exposure registry unexpectedly small")?;
    let (mut deny, history_receipts) = load_history(&history)?;
    let exposure_counts = deny.sizes();
    let editorial_bytes = rest.first().map(fs::read).transpose()?;
    let editorial: Editorial = editorial_bytes
        .as_deref()
        .map(serde_json::from_slice)
        .transpose()?
        .unwrap_or_default();
    let (mut eligible, counts) = collect(
        serde_json::from_slice(&source)?,
        &tokenizer,
        &encoder,
        &deny,
    );
    require(
        editorial
            .vetoes
            .iter()
            .all(|veto| eligible.iter().any(|row| &row.id == veto)),
        "unrecognized veto identity",
    )?;
    eligible.retain(|row| !editorial.vetoes.contains(&row.id));
    let eligible_articles: [usize; 2] = std::array::from_fn(|slot| {
        eligible
            .iter()
            .filter(|g| g.edited_slot == slot)
            .map(|g| &g.article)
            .collect::<HashSet<_>>()
            .len()
    });
    let train_confirmed = confirmed(
        &eligible,
        &mut deny,
        &editorial.train_confirmed,
        MIN_PER_POSITION[0],
    )?;
    let transfer_confirmed = confirmed(
        &eligible,
        &mut deny,
        &editorial.transfer_confirmed,
        MIN_PER_POSITION[1],
    )?;
    let train = select(
        &eligible,
        &mut deny,
        "4411/train/v1",
        MIN_PER_POSITION[0],
        train_confirmed,
    );
    let held = select(
        &eligible,
        &mut deny,
        "4411/transfer/v1",
        MIN_PER_POSITION[1],
        transfer_confirmed,
    );
    let train_counts = train.each_ref().map(Vec::len);
    let held_counts = held.each_ref().map(Vec::len);
    let out = Path::new(output);
    fs::create_dir(out)?;
    let train_sha = write_groups(&out.join("train.jsonl"), &train)?;
    let held_sha = write_groups(&out.join("transfer.jsonl"), &held)?;
    let aggregate = json!({
        "schema":"uor-r4.4411-squad-supply-staging/1","source_sha256":SOURCE,
        "tokenizer_sha256":TOKENIZER,"history_registry_sha256":sha(&history_bytes),
        "historical_axes":["article","question_id","question_text","passage_sha256","window_16_words"],
        "history":history_receipts,"historical_counts":exposure_counts,"counts":counts,
        "editorial_veto_count":editorial.vetoes.len(),"editorial_sha256":editorial_bytes.as_deref().map(sha),
        "train_confirmed":editorial.train_confirmed.len(),"transfer_confirmed":editorial.transfer_confirmed.len(),
        "eligible_articles_by_edited_position":eligible_articles,
        "train_articles_by_edited_position":train_counts,"transfer_articles_by_edited_position":held_counts,
        "train_sha256":train_sha,"transfer_sha256":held_sha,
        "semantic_review_required":true,
        "complete_mechanical_roster":train_counts == [MIN_PER_POSITION[0]; 2] && held_counts == [MIN_PER_POSITION[1]; 2]
    });
    serde_json::to_writer_pretty(
        fs::File::create_new(out.join("aggregate.json"))?,
        &aggregate,
    )?;
    println!("{}", serde_json::to_string(&aggregate)?);
    Ok(())
}
