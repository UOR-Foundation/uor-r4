mod prior {
    #![allow(dead_code)]
    include!("../quac-release-census.rs");
    pub(super) fn text<'a>(row: &'a Value, key: &str) -> Result<&'a str, Box<dyn Error>> {
        field(row, key)
    }
    pub(super) fn array<'a>(row: &'a Value, key: &str) -> Result<&'a [Value], Box<dyn Error>> {
        items(row, key)
    }
    pub(super) fn normalize(s: &str) -> String {
        family(s)
    }
    pub(super) fn sentence(s: &str) -> bool {
        single_sentence(s)
    }
    pub(super) fn components(rows: &[Value]) -> Result<Vec<usize>, Box<dyn Error>> {
        source_components(rows)
    }
    pub(super) fn ids(tok: &ByteBpeTokenizer, s: &str) -> Vec<u32> {
        opening_ids(tok, s)
    }
    pub(super) fn sha(bytes: &[u8]) -> String {
        digest(bytes)
    }
}
use prior::{array, components, ids, normalize, sentence, sha, text};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
};
use uor_r4_tokenizer::{
    ByteBpeTokenizer,
    dialogue::{DialogueProtocol, Message},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Occurrence = (usize, usize, usize);
const INPUTS: [&str; 6] = [
    "ff5cca5a2e4b4d1cb5b5ced68b9fce88394ef6d93117426d6d4baafbcc05c56a",
    "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
    "48be3bb2a3cd5a1b2832e4299d3d34c8435319208a3ce5c5d3d13f7dd50338b6",
    "a268cd3fed9f327b3f7c1a105a3341b0a08513d1328ab72d5e3ec44d0896bbd7",
    "d1f77c0486a5921032e654745738248396c733d6a203749008b037662efc7b73",
    "3f3e71a536c329c1f95505bff9a188c58d17fb57c6942e34620d13b8103ec9ed",
];
#[derive(Default)]
struct Stats {
    rows: usize,
    records: BTreeSet<usize>,
    articles: BTreeSet<String>,
    components: BTreeSet<usize>,
    questions: BTreeSet<String>,
    releases: BTreeSet<String>,
    occurrences: BTreeMap<Occurrence, usize>,
}
impl Stats {
    fn value(&self) -> Value {
        json!({"rows":self.rows,"records":self.records.len(),"articles":self.articles.len(),
            "source_components":self.components.len(),"question_families":self.questions.len(),
            "release_text_families":self.releases.len(),"source_occurrences":self.occurrences.len()})
    }
}
struct Turn<'a> {
    question: &'a str,
    answer: &'a str,
    start: Option<usize>,
}

fn rows(bytes: &[u8]) -> Result<Vec<Value>> {
    Ok(std::str::from_utf8(bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?)
}

fn first_release(answer: &str) -> Option<(&'static str, &str)> {
    let (stop, suffix) = answer.split_once('.')?;
    let release = answer.get(..stop.len() + 1)?;
    if !sentence(release) {
        return None;
    }
    if suffix.is_empty() {
        return Some(("terminal", release));
    }
    let next = suffix.strip_prefix(' ')?;
    (next.starts_with(|ch: char| ch.is_ascii_uppercase())
        && next.ends_with(['.', '!', '?'])
        && !next.contains(['\n', '\r']))
    .then_some(("continuing", release))
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != INPUTS.len() {
        return Err("usage: census TRAIN TOKENIZER PRIOR_ACCEPTANCE PRIOR_TRAIN_RESERVATION CURRENT_FIT CURRENT_RESERVATION".into());
    }
    let mut inputs = Vec::new();
    for (f, pin) in args.iter().zip(INPUTS) {
        let bytes = fs::read(f)?;
        if sha(&bytes) != pin {
            return Err(format!("SHA mismatch: {f}").into());
        }
        inputs.push(bytes);
    }
    let data: Value = serde_json::from_slice(&inputs[0])?;
    let articles = array(&data, "data")?;
    let component = components(articles)?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&inputs[1]).ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tok)?;
    let enc = protocol.bind(&tok)?;
    let mut blocked_ids = BTreeSet::new();
    let mut blocked_titles = BTreeSet::new();
    let mut blocked_wording = BTreeSet::new();
    for row in rows(&inputs[2])? {
        blocked_ids.insert(text(&row, "source_dialogue_id")?.to_owned());
    }
    for row in rows(&inputs[3])? {
        for side in [&row["a"], &row["b"]] {
            blocked_titles.insert(normalize(text(side, "original_article_title")?));
            blocked_ids.insert(text(side, "original_dialogue_id")?.to_owned());
        }
    }
    let mut selected = BTreeSet::new();
    for input in &inputs[4..] {
        for row in rows(input)? {
            selected.insert(text(&row, "record_id")?.to_owned());
        }
    }
    if selected.len() != 6 {
        return Err("expected six distinct current fit/reserved record IDs".into());
    }
    blocked_ids.extend(selected);
    let mut blocked_components = BTreeSet::new();
    for (i, a) in articles.iter().enumerate() {
        if blocked_titles.contains(&normalize(text(a, "title")?)) {
            blocked_components.insert(component[i]);
        }
        for p in array(a, "paragraphs")? {
            if blocked_ids.contains(text(p, "id")?) {
                blocked_components.insert(component[i]);
            }
        }
    }
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut stats: BTreeMap<(&str, &str, &str), Stats> = BTreeMap::new();
    for (i, article) in articles.iter().enumerate() {
        if blocked_components.contains(&component[i]) {
            for p in array(article, "paragraphs")? {
                for qa in array(p, "qas")? {
                    blocked_wording.insert(normalize(text(qa, "question")?));
                }
            }
        }
    }
    let mut record_index = 0;
    for (i, article) in articles.iter().enumerate() {
        let title = text(article, "title")?;
        let title_key = normalize(title);
        let heading = format!(
            "{title}\n{}\n\n{}\n\n",
            text(article, "section_title")?,
            text(article, "background")?
        );
        let excluded = blocked_components.contains(&component[i]);
        for p in array(article, "paragraphs")? {
            record_index += 1;
            let context = text(p, "context")?;
            let body = context
                .strip_suffix(" CANNOTANSWER")
                .ok_or("missing section sentinel")?;
            let offsets = context
                .char_indices()
                .map(|(byte, _)| byte)
                .collect::<Vec<_>>();
            let mut turns = Vec::new();
            for qa in array(p, "qas")? {
                let answer = text(&qa["orig_answer"], "text")?;
                let start = qa["orig_answer"]["answer_start"]
                    .as_u64()
                    .and_then(|offset| offsets.get(offset as usize).copied())
                    .filter(|&start| {
                        answer != "CANNOTANSWER"
                            && body
                                .get(start..)
                                .is_some_and(|tail| tail.starts_with(answer))
                    });
                turns.push(Turn {
                    question: text(qa, "question")?,
                    answer,
                    start,
                });
            }
            *counts.entry("official_turns").or_default() += turns.len();
            if excluded {
                *counts.entry("excluded_records").or_default() += 1;
                *counts.entry("excluded_turns").or_default() += turns.len();
                continue;
            }
            let first = format!(
                "{heading}{body}\n\n{}",
                turns.first().ok_or("record has no turns")?.question
            );
            let first_encoded = format!(" {}", first.trim());
            // The literal-role encoder strips CR and outer whitespace. Direct offsets require unchanged bytes.
            let exact_first = !first.contains('\r') && first.trim_start().len() == first.len();
            let mut source_ids = None;
            for (ordinal, turn) in turns.iter().enumerate() {
                let Some(start) = turn.start else { continue };
                *counts.entry("exact_source_answer_rows").or_default() += 1;
                let Some((action, release)) = first_release(turn.answer) else {
                    continue;
                };
                let left = body[..start]
                    .trim_end()
                    .trim_end_matches(['"', '\'', '”', '’', ')', ']']);
                if !(left.is_empty() || left.ends_with(['.', '!', '?'])) {
                    continue;
                }
                *counts
                    .entry(if action == "terminal" {
                        "terminal_text"
                    } else {
                        "continuing_text"
                    })
                    .or_default() += 1;
                let wanted = heading.len() + start;
                if !exact_first || first_encoded.as_bytes().get(wanted) != Some(&b' ') {
                    continue;
                }
                let (source_ids, offsets, exact_bytes) = source_ids.get_or_insert_with(|| {
                    let source_ids = tok.encode(&first_encoded);
                    let mut offset = 0;
                    let mut offsets = BTreeMap::new();
                    for (index, &id) in source_ids.iter().enumerate() {
                        offsets.insert(offset, index);
                        offset += tok.decode_bytes(&[id]).len();
                    }
                    let exact_bytes = tok.decode_bytes(&source_ids) == first_encoded.as_bytes();
                    (source_ids, offsets, exact_bytes)
                });
                if !*exact_bytes {
                    continue;
                }
                let Some(&start_token) = offsets.get(&wanted) else {
                    continue;
                };
                let released_ids = ids(&tok, release);
                let answer_ids = ids(&tok, turn.answer);
                if released_ids.is_empty()
                    || !answer_ids.starts_with(&released_ids)
                    || (action == "continuing") != (answer_ids.len() > released_ids.len())
                    || !source_ids[start_token..].starts_with(&answer_ids)
                    || answer_ids.iter().any(|&id| id <= protocol.eos_id)
                {
                    continue;
                }
                let mut history = Vec::new();
                for (j, t) in turns[..=ordinal].iter().enumerate() {
                    history.push(Message {
                        role: "user",
                        content: if j == 0 { &first } else { t.question },
                    });
                    if j < ordinal {
                        history.push(Message {
                            role: "assistant",
                            content: t.answer,
                        });
                    }
                }
                let prefix = enc.encode_assistant_prefix(&history);
                let Some(opening) = enc.encode_single_user_opening(&first) else {
                    continue;
                };
                let absolute = opening.user_range().start + start_token;
                if prefix.emitted_turns != history.len()
                    || prefix.special_token_occurrences != 0
                    || turns[..ordinal]
                        .iter()
                        .any(|t| t.answer != "CANNOTANSWER" && t.start.is_none())
                    || prefix.tokens.get(absolute..absolute + answer_ids.len())
                        != Some(answer_ids.as_slice())
                {
                    continue;
                }
                let wording_clean = turns[..=ordinal]
                    .iter()
                    .all(|t| !blocked_wording.contains(&normalize(t.question)));
                let docs = prefix.tokens.len() + answer_ids.len() + 1;
                let hist = if ordinal > 0 {
                    "previous_dialogue"
                } else {
                    "first_turn"
                };
                for (limit, keep) in [
                    ("all_intact", true),
                    ("complete_document_le4096", docs <= 4096),
                    ("complete_document_le1088", docs <= 1088),
                    (
                        "le4096_and_no_known_history_wording",
                        docs <= 4096 && wording_clean,
                    ),
                ] {
                    if !keep {
                        continue;
                    }
                    let has_anchored_history = turns[..ordinal].iter().any(|t| t.start.is_some());
                    for key in [
                        Some("all"),
                        Some(hist),
                        has_anchored_history.then_some("previous_anchored_answer"),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        let bin = stats.entry((limit, key, action)).or_default();
                        bin.rows += 1;
                        bin.records.insert(record_index);
                        bin.articles.insert(title_key.clone());
                        bin.components.insert(component[i]);
                        bin.questions.insert(normalize(turn.question));
                        bin.releases.insert(normalize(release));
                        *bin.occurrences
                            .entry((record_index, start, start + release.len()))
                            .or_default() += 1;
                    }
                }
            }
        }
    }
    let mut bins = BTreeMap::new();
    for ((limit, history, action), stat) in &stats {
        bins.insert(format!("{limit}/{history}/{action}"), stat.value());
    }
    let mut overlaps = BTreeMap::new();
    for limit in [
        "all_intact",
        "complete_document_le4096",
        "complete_document_le1088",
        "le4096_and_no_known_history_wording",
    ] {
        for history in [
            "all",
            "first_turn",
            "previous_dialogue",
            "previous_anchored_answer",
        ] {
            if let (Some(a), Some(b)) = (
                stats.get(&(limit, history, "terminal")),
                stats.get(&(limit, history, "continuing")),
            ) {
                let shared = a
                    .occurrences
                    .keys()
                    .filter(|key| b.occurrences.contains_key(key))
                    .count();
                overlaps.insert(format!("{limit}/{history}"),json!({
                    "shared_occurrences":shared,
                    "terminal_only_occurrences":a.occurrences.len()-shared,
                    "continuing_only_occurrences":b.occurrences.len()-shared,
                    "terminal_only_rows":a.occurrences.iter().filter(|(key,_)| !b.occurrences.contains_key(*key)).map(|(_,n)| n).sum::<usize>(),
                    "continuing_only_rows":b.occurrences.iter().filter(|(key,_)| !a.occurrences.contains_key(*key)).map(|(_,n)| n).sum::<usize>(),
                    "shared_records":a.records.intersection(&b.records).count(),
                    "shared_source_components":a.components.intersection(&b.components).count(),
                    "shared_question_families":a.questions.intersection(&b.questions).count(),
                }));
            }
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "input_sha256":INPUTS,"official_records":record_index,"official_article_sections":articles.len(),
            "excluded_components":blocked_components.len(),"excluded_record_ids_named":blocked_ids.len(),
            "excluded_question_families":blocked_wording.len(),"counts":counts,"bins":bins,"overlap":overlaps,
        }))?
    );
    Ok(())
}
