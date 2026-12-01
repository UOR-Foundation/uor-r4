use super::*;
use serde::{Deserialize, Serialize};
use serde_json::json as val;
use std::{collections::BTreeSet, ops::Range};
use uor_r4_tokenizer::dialogue::{DialogueEncoder, DialogueProtocol, Message};

#[derive(Deserialize)]
pub struct SourceGroup {
    #[serde(deserialize_with = "group_id")]
    id: String,
    article: String,
    paragraph_index: usize,
    passage: String,
    edited_passage: String,
    edited_slot: usize,
    questions: [SourceQuestion; 2],
}

fn group_id<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<String, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Id {
        Text(String),
        Integer(u64),
    }
    Ok(match Id::deserialize(deserializer)? {
        Id::Text(s) => s,
        Id::Integer(n) => n.to_string(),
    })
}

#[derive(Deserialize)]
struct SourceQuestion {
    id: String,
    question: String,
    answer: String,
    edited_answer: String,
    start: usize,
    end: usize,
    edited_start: usize,
    edited_end: usize,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prompt {
    pub id: usize,
    pub prefix: Vec<u16>,
    pub messages: [Turn; 1],
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Projection {
    schema: String,
    tokenizer_sha256: String,
    pub rows: Vec<Prompt>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TruthRow {
    pub id: usize,
    pub group_id: String,
    pub version: usize,
    pub slot: usize,
    pub edited_slot: usize,
    pub prefix_u16le_sha256: String,
    pub target: Vec<u16>,
    pub human_answer: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Truth {
    pub schema: String,
    pub cohort: String,
    pub source_sha256: String,
    pub projection_sha256: String,
    pub rows: Vec<TruthRow>,
    pub article_hashes: Vec<String>,
    pub passage_hashes: Vec<String>,
    pub question_hashes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub train_release: Option<grade::TransferGate>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lane {
    id: usize,
    input_ids: Vec<u16>,
    response_mask: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TrainGroup {
    group_id: String,
    lanes: Vec<Lane>,
}

fn field(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && !s.contains('\r')
}

fn normalize(s: &str) -> String {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn text_sha(s: &str) -> String {
    sha(normalize(s).as_bytes())
}

fn distinct(a: &str, b: &str) -> bool {
    !normalize(a).is_empty() && !normalize(b).is_empty() && normalize(a) != normalize(b)
}

impl SourceGroup {
    fn validate(&self) -> Result<()> {
        let [a, b] = &self.questions;
        need(
            field(&self.id)
                && field(&self.article)
                && field(&self.passage)
                && field(&self.edited_passage)
                && self.edited_slot < 2
                && a.end <= b.start
                && a.edited_end <= b.edited_start
                && distinct(&a.question, &b.question)
                && a.id != b.id
                && distinct(&a.answer, &b.answer)
                && distinct(&a.edited_answer, &b.edited_answer),
            "unordered, ambiguous or malformed article group",
        )?;
        for (slot, q) in self.questions.iter().enumerate() {
            need(
                field(&q.id)
                    && field(&q.question)
                    && field(&q.answer)
                    && field(&q.edited_answer)
                    && self.passage.get(q.start..q.end) == Some(q.answer.as_str())
                    && self.edited_passage.get(q.edited_start..q.edited_end)
                        == Some(q.edited_answer.as_str())
                    && if slot == self.edited_slot {
                        distinct(&q.answer, &q.edited_answer)
                    } else {
                        q.answer == q.edited_answer
                    },
                "answer does not match its authenticated source bytes or requested edit",
            )?;
        }
        let edit = &self.questions[self.edited_slot];
        need(
            edit.start == edit.edited_start
                && self.passage[..edit.start] == self.edited_passage[..edit.edited_start]
                && self.passage[edit.end..] == self.edited_passage[edit.edited_end..],
            "counterfactual changes bytes outside the nominated fact span",
        )
    }
}

fn original_ids(ids: Vec<u32>) -> Result<Vec<u16>> {
    need(
        ids.iter().all(|&i| i < 4096),
        "token outside original vocabulary",
    )?;
    Ok(ids.into_iter().map(|i| i as u16).collect())
}

fn fact_distances(
    tok: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
    text: &str,
    prefix: &[u16],
    spans: [Range<usize>; 2],
) -> Result<[Vec<usize>; 2]> {
    let (encoded, user) = encoder.encode_assistant_prefix_with_user_range(&[Message {
        role: "user",
        content: text,
    }]);
    let user = user.ok_or("missing original user range")?;
    need(
        encoded
            .tokens
            .iter()
            .copied()
            .eq(prefix.iter().copied().map(u32::from)),
        "source annotation changed ordinary encoding",
    )?;
    let body = format!(" {text}");
    let mut byte = 0;
    let mut distances = [Vec::new(), Vec::new()];
    for i in user {
        let piece = tok.decode_bytes(&[encoded.tokens[i]]);
        let end = byte + piece.len();
        need(
            body.as_bytes().get(byte..end) == Some(piece.as_slice()) && byte < end,
            "source token does not round-trip to ordinary user bytes",
        )?;
        for (fact, span) in spans.iter().enumerate() {
            let range = span.start + 1..span.end + 1;
            if byte < range.end && range.start < end {
                distances[fact].push(prefix.len() - 1 - i);
            }
        }
        byte = end;
    }
    need(
        byte == body.len() && distances.iter().all(|s| !s.is_empty()),
        "incomplete ordinary user or source byte coverage",
    )?;
    Ok(distances)
}

fn message(passage: &str, question: &str) -> String {
    format!("{passage} {question}")
}

pub fn boundary(encoder: &DialogueEncoder<'_>, text: &str) -> Result<Vec<u16>> {
    let encoded = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: text,
    }]);
    need(
        encoded.emitted_turns == 1
            && encoded.special_token_occurrences == 0
            && encoded.response_mask.iter().all(|&m| m == 0)
            && encoded.tokens.len() + CAP <= 2048
            && encoded.tokens.first() == Some(&0)
            && encoded.tokens[1..].iter().all(|&i| (2..4096).contains(&i)),
        "ordinary prefix has invalid BOS, role text or response mask",
    )?;
    original_ids(encoded.tokens)
}

fn full(
    tok: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
    id: usize,
    text: &str,
    prefix: &[u16],
    answer: &str,
) -> Result<(Lane, Vec<u16>)> {
    let encoded = encoder.encode_document(&[
        Message {
            role: "user",
            content: text,
        },
        Message {
            role: "assistant",
            content: answer,
        },
    ]);
    let ids = original_ids(encoded.tokens)?;
    let target = ids
        .strip_prefix(prefix)
        .ok_or("supervised document changes ordinary prefix")?;
    need(
        encoded.emitted_turns == 2
            && encoded.special_token_occurrences == 0
            && (2..=CAP).contains(&target.len())
            && target.last() == Some(&1)
            && target[..target.len() - 1].iter().all(|id| *id > 1)
            && encoded.response_mask.len() == ids.len()
            && encoded.response_mask[..prefix.len()]
                .iter()
                .all(|&m| m == 0)
            && encoded.response_mask[prefix.len()..]
                .iter()
                .all(|&m| m == 1)
            && ids.len() <= 2048
            && tok.decode_bytes(
                &target[..target.len() - 1]
                    .iter()
                    .copied()
                    .map(u32::from)
                    .collect::<Vec<_>>(),
            ) == format!(" {answer}").as_bytes(),
        "ordinary response does not round-trip or exceed the cap",
    )?;
    let target = target.to_vec();
    Ok((
        Lane {
            id,
            input_ids: ids,
            response_mask: encoded.response_mask,
        },
        target,
    ))
}

fn check_tapes(left: &[Lane], right: &[Lane], truths: &[TruthRow]) -> Result<()> {
    need(
        left.len() == 4 && right.len() == 4 && truths.len() == 4,
        "wrong lane count",
    )?;
    for (i, (a, b)) in left.iter().zip(right).enumerate() {
        let a_prefix = a
            .input_ids
            .strip_suffix(truths[i].target.as_slice())
            .ok_or("wrong aligned target sequence")?;
        let b_prefix = b
            .input_ids
            .strip_suffix(truths[i ^ 1].target.as_slice())
            .ok_or("wrong exchanged target sequence")?;
        let exact_mask = |lane: &Lane, prefix: &[u16]| {
            lane.response_mask.len() == lane.input_ids.len()
                && lane
                    .response_mask
                    .iter()
                    .enumerate()
                    .all(|(j, &m)| m == u8::from(j >= prefix.len()))
        };
        need(
            a.id == truths[i].id
                && b.id == a.id
                && a_prefix == b_prefix
                && ids_sha(a_prefix) == truths[i].prefix_u16le_sha256
                && exact_mask(a, a_prefix)
                && exact_mask(b, b_prefix),
            "matched tapes disagree on prompt identities, answer exchange or supervision",
        )?;
    }
    let tape = |lanes: &[Lane]| {
        let mut matched: Vec<_> = lanes
            .iter()
            .flat_map(|l| {
                l.input_ids
                    .iter()
                    .zip(&l.response_mask)
                    .filter_map(|(&id, &mask)| (mask == 1).then_some(id))
            })
            .collect();
        matched.sort_unstable();
        matched
    };
    let a = tape(left);
    need(
        a == tape(right) && a.iter().filter(|&&id| id == 1).count() == 4,
        "article exposure or natural EOS count differs",
    )
}

pub fn build(
    tok: &ByteBpeTokenizer,
    source: &[u8],
    cohort: &str,
    group_count: usize,
    prior: Option<&Truth>,
    train_release: Option<&grade::TransferGate>,
    out: &Path,
) -> Result<()> {
    let mut groups: Vec<SourceGroup> = lines(source)?;
    need(
        groups.len() == group_count && group_count.is_multiple_of(2),
        "article roster size or parity differs",
    )?;
    groups.sort_by(|a, b| a.id.cmp(&b.id));
    let protocol = DialogueProtocol::literal_roles_v2(tok)?;
    let encoder = protocol.bind(tok)?;
    let mut projection = Projection {
        schema: PROJECTION.into(),
        tokenizer_sha256: TOKENIZER.into(),
        rows: Vec::new(),
    };
    let mut rows = Vec::new();
    let mut aligned = Vec::new();
    let mut exchanged = Vec::new();
    let mut ids_seen = BTreeSet::new();
    let mut articles = BTreeSet::new();
    let mut passages = BTreeSet::new();
    let mut questions = BTreeSet::new();
    let mut question_ids = BTreeSet::new();
    let mut prefixes = BTreeSet::new();
    let mut edited_slots = [0, 0];
    let mut max_document_ids = 0;
    let mut max_response_ids = 0;
    let mut max_prefix_ids = 0;
    let mut targets = 0;
    let mut group_census = Vec::new();
    for group in &groups {
        group
            .validate()
            .map_err(|e| format!("group {}: {e}", group.id))?;
        need(
            ids_seen.insert(&group.id)
                && articles.insert(text_sha(&group.article))
                && passages.insert(text_sha(&group.passage))
                && passages.insert(text_sha(&group.edited_passage)),
            "duplicate normalized article, passage or group ID",
        )?;
        for q in &group.questions {
            need(
                question_ids.insert(&q.id) && questions.insert(text_sha(&q.question)),
                "duplicate normalized question or native question ID",
            )?;
        }
        edited_slots[group.edited_slot] += 1;
        let index = rows.len();
        let mut left = Vec::new();
        let mut right = Vec::new();
        let mut group_lengths = Vec::new();
        let mut group_prefix_lengths = Vec::new();
        let mut group_distances = Vec::new();
        for (version, passage) in [&group.passage, &group.edited_passage]
            .into_iter()
            .enumerate()
        {
            let answers = group.questions.each_ref().map(|q| {
                if version == 0 {
                    &q.answer
                } else {
                    &q.edited_answer
                }
            });
            for (slot, q) in group.questions.iter().enumerate() {
                let id = rows.len();
                let text = message(passage, &q.question);
                let prefix = boundary(&encoder, &text)?;
                let spans = group.questions.each_ref().map(|q| {
                    if version == 0 {
                        q.start..q.end
                    } else {
                        q.edited_start..q.edited_end
                    }
                });
                group_distances.push(fact_distances(tok, &encoder, &text, &prefix, spans)?);
                let prefix_sha = ids_sha(&prefix);
                need(
                    prefixes.insert(prefix_sha.clone()),
                    "duplicate ordinary original-ID prompt",
                )?;
                let (lane, target) = full(tok, &encoder, id, &text, &prefix, answers[slot])?;
                let (control, _) = full(tok, &encoder, id, &text, &prefix, answers[slot ^ 1])?;
                max_document_ids = max_document_ids
                    .max(lane.input_ids.len())
                    .max(control.input_ids.len());
                max_response_ids = max_response_ids.max(target.len());
                max_prefix_ids = max_prefix_ids.max(prefix.len());
                targets += target.len();
                group_lengths.push(target.len());
                group_prefix_lengths.push(prefix.len());
                projection.rows.push(Prompt {
                    id,
                    prefix,
                    messages: [Turn {
                        role: "user".into(),
                        content: text,
                    }],
                });
                rows.push(TruthRow {
                    id,
                    group_id: group.id.clone(),
                    version,
                    slot,
                    edited_slot: group.edited_slot,
                    prefix_u16le_sha256: prefix_sha,
                    target,
                    human_answer: answers[slot].clone(),
                });
                left.push(lane);
                right.push(control);
            }
        }
        check_tapes(&left, &right, &rows[index..])?;
        let a = group.edited_slot;
        need(
            rows[index + a].target != rows[index + a + 2].target
                && rows[index + (a ^ 1)].target == rows[index + (a ^ 1) + 2].target
                && rows[index].target != rows[index + 1].target
                && rows[index + 2].target != rows[index + 3].target,
            "source edits collapse or alter a second answer in token space",
        )?;
        if cohort != "transfer" {
            aligned.push(TrainGroup {
                group_id: group.id.clone(),
                lanes: left,
            });
            exchanged.push(TrainGroup {
                group_id: group.id.clone(),
                lanes: right,
            });
        }
        let token_overlap = |a: &[u16], b: &[u16]| {
            let sa: BTreeSet<_> = a.iter().copied().filter(|&id| id != 1).collect();
            let sb: BTreeSet<_> = b.iter().copied().filter(|&id| id != 1).collect();
            [sa.intersection(&sb).count(), sa.union(&sb).count()]
        };
        group_census.push(
            val!({"group_id":group.id,"article_sha256":text_sha(&group.article),
            "paragraph_index":group.paragraph_index,"edited_slot":group.edited_slot,
            "target_lengths":group_lengths,"prefix_lengths":group_prefix_lengths,
            "original_token_distances_to_prediction_for_both_facts":group_distances,
            "changed_answer_id_intersection_union":token_overlap(&rows[index+a].target,&rows[index+a+2].target),
            "distinct_non_eos_answer_id_intersection_union":[
                token_overlap(&rows[index].target,&rows[index+1].target),
                token_overlap(&rows[index+2].target,&rows[index+3].target)
            ]}),
        );
    }
    need(
        edited_slots == [group_count / 2; 2],
        "early/late edit balance differs",
    )?;
    if let Some(prior) = prior {
        let covered =
            |current: &BTreeSet<String>, old: &[String]| old.iter().any(|v| current.contains(v));
        need(
            !covered(&articles, &prior.article_hashes)
                && !covered(&passages, &prior.passage_hashes)
                && !covered(&questions, &prior.question_hashes)
                && prior
                    .rows
                    .iter()
                    .all(|row| !prefixes.contains(&row.prefix_u16le_sha256)),
            "transfer overlaps the sealed TRAIN packet",
        )?;
    }
    need(
        (cohort == "transfer") == train_release.is_some(),
        "missing or unexpected TRAIN release record",
    )?;
    let prior_novel_target_sequences = prior.map(|train| {
        let seen: BTreeSet<_> = train.rows.iter().map(|r| r.target.as_slice()).collect();
        rows.iter()
            .filter(|r| !seen.contains(r.target.as_slice()))
            .count()
    });
    let projection_bytes = json(&projection)?;
    let truth = Truth {
        schema: TRUTH.into(),
        cohort: cohort.into(),
        source_sha256: sha(source),
        projection_sha256: sha(&projection_bytes),
        rows,
        article_hashes: articles.into_iter().collect(),
        passage_hashes: passages.into_iter().collect(),
        question_hashes: questions.into_iter().collect(),
        train_release: train_release.cloned(),
    };
    let census = val!({"schema":"uor-r4.4411-recurrent-transfer-census/1","cohort":cohort,
        "source_sha256":truth.source_sha256,"normal_role_protocol":protocol.identity()?,
        "groups":group_count,"reply_examples":truth.rows.len(),"early_late_edits":edited_slots,
        "supervised_tokens_per_pass":targets,"eos_per_pass":truth.rows.len(),
        "maximum_document_tokens":max_document_ids,"maximum_prefix_tokens":max_prefix_ids,
        "maximum_response_tokens":max_response_ids,"target_sequences_unseen_in_packet_train":prior_novel_target_sequences,
        "groups_audit":group_census});
    let mut files = vec![
        ("projection.json", projection_bytes),
        ("truth.json", json(&truth)?),
        ("census.json", json(&census)?),
    ];
    if cohort != "transfer" {
        files.extend([
            ("aligned.jsonl", jsonl(&aligned)?),
            ("exchanged.jsonl", jsonl(&exchanged)?),
        ]);
    }
    fs::create_dir(out)?;
    let mut manifest = String::new();
    for (name, data) in files {
        create(&out.join(name), &data)?;
        manifest.push_str(&format!("{}  {name}\n", sha(&data)));
    }
    create(&out.join("members.sha256"), manifest.as_bytes())?;
    create(
        &out.join("SEALED"),
        format!("{}  members.sha256\n", sha(manifest.as_bytes())).as_bytes(),
    )
}

pub fn load(
    dir: &Path,
    cohort: &str,
    count: usize,
    tok: &ByteBpeTokenizer,
) -> Result<(Projection, Truth, String)> {
    let members = fs::read(dir.join("members.sha256"))?;
    need(
        fs::read_to_string(dir.join("SEALED"))? == format!("{}  members.sha256\n", sha(&members)),
        "packet seal mismatch",
    )?;
    let names = [
        "projection.json",
        "truth.json",
        "census.json",
        "aligned.jsonl",
        "exchanged.jsonl",
    ];
    let manifest: Vec<_> = std::str::from_utf8(&members)?.lines().collect();
    need(
        manifest.len() == if cohort == "transfer" { 3 } else { 5 },
        "incomplete packet member list",
    )?;
    for (line, name) in manifest.into_iter().zip(names) {
        let (digest, path) = line.split_once("  ").ok_or("bad packet manifest line")?;
        need(path == name && is_sha(digest), "bad packet member")?;
        pinned(&dir.join(path), digest)?;
    }
    let projection_data = fs::read(dir.join("projection.json"))?;
    let truth_data = fs::read(dir.join("truth.json"))?;
    let projection: Projection = read(&projection_data)?;
    let truth: Truth = read(&truth_data)?;
    need(
        projection.schema == PROJECTION
            && projection.tokenizer_sha256 == TOKENIZER
            && truth.schema == TRUTH
            && truth.cohort == cohort
            && truth.projection_sha256 == sha(&projection_data)
            && truth.rows.len() == count * 4
            && projection.rows.len() == truth.rows.len()
            && truth.article_hashes.len() == count
            && truth.question_hashes.len() == count * 2
            && truth.passage_hashes.len() == count * 2
            && (cohort == "transfer") == truth.train_release.is_some(),
        "packet schema, cohort or digest mismatch",
    )?;
    let protocol = DialogueProtocol::literal_roles_v2(tok)?;
    let encoder = protocol.bind(tok)?;
    let mut prefixes = BTreeSet::new();
    let mut groups = BTreeSet::new();
    for (i, (p, t)) in projection.rows.iter().zip(&truth.rows).enumerate() {
        let (group, j) = (i / 4, i % 4);
        let base = &truth.rows[group * 4];
        need(
            p.id == i
                && t.id == i
                && t.slot == j % 2
                && t.version == j / 2
                && t.edited_slot < 2
                && t.edited_slot == base.edited_slot
                && t.group_id == base.group_id
                && (j != 0 || groups.insert(&t.group_id))
                && p.messages[0].role == "user"
                && p.prefix == boundary(&encoder, &p.messages[0].content)?
                && t.prefix_u16le_sha256 == ids_sha(&p.prefix)
                && prefixes.insert(&t.prefix_u16le_sha256)
                && full(
                    tok,
                    &encoder,
                    i,
                    &p.messages[0].content,
                    &p.prefix,
                    &t.human_answer,
                )?
                .1 == t.target,
            "ordinary prompt or truthful target readback mismatch",
        )?;
    }
    if cohort != "transfer" {
        let aligned: Vec<TrainGroup> = lines(&fs::read(dir.join("aligned.jsonl"))?)?;
        let exchanged: Vec<TrainGroup> = lines(&fs::read(dir.join("exchanged.jsonl"))?)?;
        need(
            aligned.len() == count && exchanged.len() == count,
            "wrong TRAIN tape roster",
        )?;
        for ((a, b), rows) in aligned
            .iter()
            .zip(&exchanged)
            .zip(truth.rows.chunks_exact(4))
        {
            need(
                a.group_id == rows[0].group_id && b.group_id == a.group_id,
                "TRAIN tape group order differs",
            )?;
            check_tapes(&a.lanes, &b.lanes, rows)?;
        }
    }
    Ok((projection, truth, sha(&truth_data)))
}
