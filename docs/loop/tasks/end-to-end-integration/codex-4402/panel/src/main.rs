use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fs::{self, File},
    io::Write,
    ops::Range,
    path::Path,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const INPUTS: [(&str, &str); 4] = [
    (
        "intake-fit/fit-inputs.jsonl",
        "0760f9f71f15a2b8a641b46f286654c3fbd1438cc439bee62dc9b1e1165882a5",
    ),
    (
        "intake-grade/questions.jsonl",
        "c3bb6a0d086fcbbee8168a6ad754263b59b5facf22b46ecac485537bb563dec7",
    ),
    (
        "intake-grade/fit-rows.jsonl",
        "a31a31ad93db3ab0bfb74dd8cfabb21687b9e59da2c9d8800f1c6fe5be096e16",
    ),
    (
        "fit-schedule.jsonl",
        "f6ae3c674b0c5af5730c4e856609aee21740028ccf4ce4c58b64f80bc5a7527f",
    ),
];
const PAIRS: usize = 16;
const CAP: usize = 32;

#[derive(Deserialize, Serialize)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct Inventory {
    case_id: String,
    question: String,
    component: String,
    article: String,
    paragraph: usize,
    partition: String,
    passage_sha256: String,
    passage_bytes: Range<usize>,
    messages: Vec<Turn>,
    messages_sha256: String,
    prefix_u16le_sha256: String,
    prefix: Vec<u16>,
    in_4329_roster: bool,
    in_4330_fit: bool,
    passage_in_4330_fit: bool,
}

#[derive(Deserialize)]
struct QuestionGrade {
    case_id: String,
    prefix_u16le_sha256: String,
    messages_sha256: String,
    component: String,
    article: String,
    paragraph: usize,
    passage_sha256: String,
    published_impossible: bool,
    source: Option<Source>,
    reasons: Vec<String>,
}

#[derive(Deserialize)]
struct Source {
    bytes: Range<usize>,
    text: String,
}

#[derive(Deserialize)]
struct Pair {
    pair_id: String,
    case_ids: [String; 2],
    component: String,
    article: String,
    paragraph: usize,
    passage_sha256: String,
    accepted: bool,
    both_published_positive: bool,
}

#[derive(Deserialize)]
struct ScheduledRow {
    case_id: String,
}

#[derive(Deserialize)]
struct ScheduledPair {
    a: ScheduledRow,
    b: ScheduledRow,
}

struct Row<'a> {
    inventory: &'a Inventory,
    source: &'a Source,
    answer: Vec<u16>,
    answer_key: String,
    question_key: String,
}

struct Eligible<'a> {
    pair: &'a Pair,
    rows: [&'a Row<'a>; 2],
}

fn require(ok: bool, message: &str) -> Result<()> {
    if !ok {
        return Err(message.into());
    }
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ids_sha(ids: &[u16]) -> String {
    sha(&ids
        .iter()
        .flat_map(|id| id.to_le_bytes())
        .collect::<Vec<_>>())
}

fn pinned(path: &Path, pin: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(
        sha(&bytes) == pin,
        &format!("wrong digest for {}", path.display()),
    )?;
    Ok(bytes)
}

fn read_rows<T: serde::de::DeserializeOwned>(
    root: &Path,
    (name, pin): (&str, &str),
) -> Result<Vec<T>> {
    std::str::from_utf8(&pinned(&root.join(name), pin)?)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}

fn normalized(text: &str) -> String {
    text.split(|ch: char| !ch.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

fn write(path: &Path, value: &Value) -> Result<String> {
    let bytes = serde_json::to_vec_pretty(value)?;
    File::create_new(path)?.write_all(&bytes)?;
    Ok(sha(&bytes))
}

fn available(pair: &Eligible<'_>, seen: &BTreeSet<(u8, String)>) -> bool {
    !seen.contains(&(0, pair.pair.passage_sha256.clone()))
        && pair.rows.iter().all(|row| {
            !seen.contains(&(1, row.question_key.clone()))
                && !seen.contains(&(2, row.answer_key.clone()))
        })
}

fn select<'a>(
    candidates: impl Iterator<Item = &'a Eligible<'a>>,
    seen: &mut BTreeSet<(u8, String)>,
) -> Vec<&'a Eligible<'a>> {
    let mut chosen = Vec::new();
    for candidate in candidates {
        if !available(candidate, seen) {
            continue;
        }
        seen.insert((0, candidate.pair.passage_sha256.clone()));
        for row in candidate.rows {
            seen.insert((1, row.question_key.clone()));
            seen.insert((2, row.answer_key.clone()));
        }
        chosen.push(candidate);
        if chosen.len() == PAIRS {
            break;
        }
    }
    chosen
}

fn project(packet: &Path, tok_path: &Path, out: &Path) -> Result<()> {
    let inventories: Vec<Inventory> = read_rows(packet, INPUTS[0])?;
    let grades: Vec<QuestionGrade> = read_rows(packet, INPUTS[1])?;
    let pairs: Vec<Pair> = read_rows(packet, INPUTS[2])?;
    let schedule: Vec<ScheduledPair> = read_rows(packet, INPUTS[3])?;
    let prior: BTreeSet<_> = schedule
        .iter()
        .flat_map(|pair| [&pair.a.case_id, &pair.b.case_id])
        .collect();
    let wanted: BTreeSet<_> = pairs.iter().flat_map(|pair| &pair.case_ids).collect();
    let by_grade: BTreeMap<_, _> = grades.iter().map(|row| (&row.case_id, row)).collect();
    require(
        inventories.len() == 758
            && by_grade.len() == grades.len()
            && grades.len() == inventories.len()
            && pairs.len() == 371
            && prior.len() == 246,
        "wrong released 4383 denominator",
    )?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tok_path, TOKENIZER)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    require(
        (protocol.bos_id, protocol.eos_id, tokenizer.vocab_size()) == (0, 1, 4096),
        "wrong ordinary vocabulary",
    )?;
    let mut rows = BTreeMap::new();
    for row in &inventories {
        if !wanted.contains(&row.case_id) {
            continue;
        }
        let grade = by_grade.get(&row.case_id).ok_or("missing source grade")?;
        let [turn] = row.messages.as_slice() else {
            return Err("wrong role sequence".into());
        };
        let support = grade.source.as_ref().ok_or("missing source")?;
        let passage = turn
            .content
            .get(row.passage_bytes.clone())
            .ok_or("wrong passage offsets")?;
        require(
            row.partition == "fit"
                && turn.role == "user"
                && row.passage_bytes.start == 0
                && grade.reasons.is_empty()
                && !grade.published_impossible
                && row.messages_sha256 == grade.messages_sha256
                && row.messages_sha256 == sha(&serde_json::to_vec(&row.messages)?)
                && row.prefix_u16le_sha256 == grade.prefix_u16le_sha256
                && row.prefix_u16le_sha256 == ids_sha(&row.prefix)
                && row.component == grade.component
                && row.article == grade.article
                && row.paragraph == grade.paragraph
                && row.passage_sha256 == grade.passage_sha256
                && row.passage_sha256 == sha(passage.as_bytes())
                && turn.content == format!("{passage} {}", row.question)
                && passage.get(support.bytes.clone()) == Some(support.text.as_str()),
            "source, ordinary message, or published span mismatch",
        )?;
        let user = Message {
            role: "user",
            content: &turn.content,
        };
        let assistant = Message {
            role: "assistant",
            content: &support.text,
        };
        let prefix = encoder.encode_assistant_prefix(&[user]);
        let complete = encoder.encode_document(&[
            Message {
                role: "user",
                content: &turn.content,
            },
            assistant,
        ]);
        let answer = complete
            .tokens
            .strip_prefix(prefix.tokens.as_slice())
            .ok_or("answer altered prefix")?;
        require(
            prefix.emitted_turns == 1
                && complete.emitted_turns == 2
                && prefix.special_token_occurrences == 0
                && complete.special_token_occurrences == 0
                && prefix
                    .tokens
                    .iter()
                    .copied()
                    .eq(row.prefix.iter().copied().map(u32::from))
                && answer.last() == Some(&1)
                && answer[..answer.len() - 1]
                    .iter()
                    .all(|id| (2..4096).contains(id))
                && answer.len() >= 2
                && complete.response_mask[row.prefix.len()..] == vec![1; answer.len()],
            "ordinary encoder failed target replay",
        )?;
        let answer = answer
            .iter()
            .copied()
            .map(u16::try_from)
            .collect::<std::result::Result<_, _>>()?;
        require(
            rows.insert(
                &row.case_id,
                Row {
                    inventory: row,
                    source: support,
                    answer,
                    answer_key: normalized(&support.text),
                    question_key: normalized(&row.question),
                },
            )
            .is_none(),
            "duplicate source question",
        )?;
    }
    require(
        rows.len() == wanted.len() && rows.len() == 287,
        "source join lost released cases",
    )?;

    let mut eligible = Vec::new();
    let mut historical_pair_ids = BTreeSet::new();
    for pair in &pairs {
        let [a, b] = &pair.case_ids;
        let sides = [
            rows.get(a).ok_or("missing pair A")?,
            rows.get(b).ok_or("missing pair B")?,
        ];
        require(
            pair.accepted
                && pair.both_published_positive
                && historical_pair_ids.insert(&pair.pair_id)
                && sides.iter().all(|side| {
                    let row = side.inventory;
                    (
                        row.component.as_str(),
                        row.article.as_str(),
                        row.paragraph,
                        row.passage_sha256.as_str(),
                    ) == (
                        &pair.component,
                        &pair.article,
                        pair.paragraph,
                        &pair.passage_sha256,
                    )
                })
                && sides[0].source.bytes.start != sides[1].source.bytes.start,
            "original pair identity or positive source starts changed",
        )?;
        let [a, b] = sides;
        if sides.iter().all(|side| {
            (3..=CAP).contains(&side.answer.len())
                && side.inventory.prefix.len() <= 1078
                && !side.answer_key.is_empty()
                && !side.question_key.is_empty()
        }) && a.answer_key != b.answer_key
            && a.question_key != b.question_key
            && a.answer[0] != b.answer[0]
            && a.inventory.prefix != b.inventory.prefix
        {
            eligible.push(Eligible { pair, rows: sides });
        }
    }

    // Keep whole connected components on one side and at most one selected pair per passage.
    // Component grouping first prevents the small fit from consuming every available component.
    eligible.sort_by_key(|record| (&record.pair.component, &record.pair.pair_id));
    let mut seen = BTreeSet::new();
    let fit = select(eligible.iter(), &mut seen);
    let fit_components: BTreeSet<_> = fit.iter().map(|record| &record.pair.component).collect();
    let fit_articles: BTreeSet<_> = fit.iter().map(|record| &record.pair.article).collect();
    let held = select(
        eligible.iter().filter(|record| {
            !fit_components.contains(&record.pair.component)
                && !fit_articles.contains(&record.pair.article)
        }),
        &mut seen,
    );
    require(
        fit.len() == PAIRS && held.len() == PAIRS,
        "insufficient disjoint selected pairs",
    )?;

    let mut blind = Vec::new();
    let mut truth = Vec::new();
    let mut roster = Vec::new();
    let mut summary = BTreeMap::new();
    for (cohort, start, split) in [("fit", 0, fit), ("held", 32, held)] {
        let mut lengths = BTreeMap::new();
        let mut exposure = [0; 4];
        let mut covered = BTreeSet::new();
        for (index, selected) in split.into_iter().enumerate() {
            let pair = start + index;
            let key = selected.pair;
            covered.insert(&key.component);
            let [a, b] = selected.rows;
            for (id, row, partner) in [(2 * pair, a, b), (2 * pair + 1, b, a)] {
                let input = row.inventory;
                let previous = prior.contains(&input.case_id);
                *lengths.entry(row.answer.len()).or_insert(0) += 1;
                for (count, occurs) in exposure.iter_mut().zip([
                    input.in_4329_roster,
                    input.in_4330_fit,
                    input.passage_in_4330_fit,
                    previous,
                ]) {
                    *count += usize::from(occurs);
                }
                blind.push(json!({"id": id, "messages": input.messages, "prefix": input.prefix}));
                truth.push(json!({
                    "id": id, "pair": pair, "cohort": cohort, "domain": "squad", "partner_id": id ^ 1,
                    "prefix_u16le_sha256": input.prefix_u16le_sha256, "original": row.answer,
                    "exchanged": partner.answer, "source_pair_id": key.pair_id, "source_case_id": input.case_id,
                    "component": key.component, "article": key.article, "passage_sha256": key.passage_sha256,
                    "history_evidence": {
                        "kind": "published_human_squad_v2_visible_span", "prior_assistant_turns": 0,
                        "own_answer_exact_text_in_visible_message": true, "own_answer_byte_range": row.source.bytes,
                        "partner_answer_exact_text_in_visible_message": input.messages[0].content.contains(&partner.source.text),
                        "in_4329_roster": input.in_4329_roster, "in_4330_fit": input.in_4330_fit,
                        "passage_in_4330_fit": input.passage_in_4330_fit, "in_4383_read_fit": previous
                    }
                }));
            }
            if cohort == "fit" {
                roster.push(json!({"pair": pair,
                    "a": {"id": 2*pair, "prefix": a.inventory.prefix, "expected": a.answer},
                    "b": {"id": 2*pair+1, "prefix": b.inventory.prefix, "expected": b.answer}
                }));
            }
        }
        require(
            lengths.keys().any(|len| *len <= 6) && lengths.keys().any(|len| *len > 6),
            "cohort must retain short and longer replies",
        )?;
        summary.insert(
            cohort,
            json!({
                "components": covered.len(), "pairs": PAIRS, "questions": PAIRS*2,
                "lengths_including_eos": lengths, "in_4329_roster": exposure[0],
                "in_4330_fit": exposure[1], "passage_in_4330_fit": exposure[2],
                "in_4383_read_fit": exposure[3]
            }),
        );
    }
    fs::create_dir(out)?;
    let projection = write(
        &out.join("projection.json"),
        &json!({
            "schema": "uor-r4.4402-natural-prefixes/1", "tokenizer_sha256": TOKENIZER, "rows": blind
        }),
    )?;
    let truth = write(
        &out.join("truth.json"),
        &json!({
            "schema": "uor-r4.4402-natural-truth/1", "projection_sha256": projection, "rows": truth
        }),
    )?;
    let roster = write(
        &out.join("roster.json"),
        &json!({
            "schema": "uor-v4-full-reply-roster-v1", "pairs": roster
        }),
    )?;
    let receipt = json!({
        "schema": "uor-r4.4402-squad-panel/1", "released_pair_count": pairs.len(),
        "eligible_pair_count": eligible.len(), "summary": summary,
        "projection_sha256": projection, "truth_sha256": truth, "roster_sha256": roster,
        "source_inputs_sha256": INPUTS.into_iter().collect::<BTreeMap<_, _>>()
    });
    write(&out.join("receipt.json"), &receipt)?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [packet, tokenizer, out] = args.as_slice() else {
        return Err("usage: v4-natural-reply-panel 4383_PACKET TOKENIZER NEW_OUTPUT_DIR".into());
    };
    project(Path::new(packet), Path::new(tokenizer), Path::new(out))
}
