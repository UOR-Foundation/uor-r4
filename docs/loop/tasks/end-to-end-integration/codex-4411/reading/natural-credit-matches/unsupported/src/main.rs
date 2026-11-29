use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, env, error::Error, fs, ops::Range};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

fn need(ok: bool, msg: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(msg.into())
    }
}
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
#[derive(Deserialize)]
struct Paragraph {
    pair_id: String,
    passage: String,
    matched: [Match; 2],
    certified_original_token_positions: [Vec<usize>; 2],
    original_question_count: usize,
    human_impossible: Vec<Impossible>,
}
#[derive(Deserialize)]
struct Match {
    id: String,
    question: String,
    start: usize,
    end: usize,
    answer: String,
}
#[derive(Deserialize)]
struct Impossible {
    id: String,
    question: String,
    answers: Vec<Span>,
    is_impossible: bool,
    plausible_answers: Vec<Span>,
}
#[derive(Deserialize)]
struct Span {
    text: String,
    answer_start: usize,
}

struct User {
    first: usize,
    boundaries: Vec<usize>,
    ids: Vec<u32>,
}
fn user(
    tok: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
    passage: &str,
    question: &str,
) -> Result<User> {
    let content = format!("{passage} {question}");
    let body = format!(" {content}");
    let (encoded, range) = encoder.encode_assistant_prefix_with_user_range(&[Message {
        role: "user",
        content: &content,
    }]);
    let range = range.ok_or("missing ordinary user range")?;
    let first = range.start;
    let ids = encoded.tokens[range].to_vec();
    let mut offsets = vec![0];
    need(
        encoded.special_token_occurrences == 0 && encoded.emitted_turns == 1,
        "unexpected ordinary history",
    )?;
    for &id in &ids {
        let piece = tok.decode_bytes(&[id]);
        let start = *offsets.last().ok_or("missing byte origin")?;
        let end = start + piece.len();
        need(
            start < end && body.as_bytes().get(start..end) == Some(piece.as_slice()),
            "ordinary source byte readback mismatch",
        )?;
        offsets.push(end);
    }
    need(
        offsets.last() == Some(&body.len()),
        "incomplete ordinary user byte readback",
    )?;
    Ok(User {
        first,
        boundaries: offsets,
        ids,
    })
}
fn token_interval(u: &User, r: &Range<usize>) -> Range<usize> {
    // Literal-roles v2 adds one content byte before the passage.
    let first = u.boundaries.partition_point(|&b| b <= r.start + 1) - 1;
    let last = u.boundaries.partition_point(|&b| b < r.end + 1);
    first..last
}
fn byte_at(text: &str, char_offset: usize) -> Option<usize> {
    if char_offset == text.chars().count() {
        Some(text.len())
    } else {
        text.char_indices().nth(char_offset).map(|(i, _)| i)
    }
}
fn overlap(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

fn main() -> Result<()> {
    let argv = env::args().skip(1).collect::<Vec<_>>();
    let [packet, tok] = argv.as_slice() else {
        return Err("usage SELECTED_ACCEPTED_PARAGRAPHS TOKENIZER".into());
    };
    let tok_bytes = fs::read(tok)?;
    need(sha(&tok_bytes) == TOKENIZER, "wrong pinned tokenizer")?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tok)?;
    let encoder = protocol.bind(&tok)?;
    let bytes = fs::read(packet)?;
    let rows: Vec<Paragraph> = serde_json::from_slice(&bytes)?;
    need(
        rows.len() == 2 && rows[0].pair_id != rows[1].pair_id,
        "expected two accepted paragraphs",
    )?;
    let mut outputs = Vec::new();
    let mut ids = BTreeSet::new();
    for p in rows {
        let site = p.matched.each_ref().map(|m| m.start..m.end);
        need(
            !overlap(&site[0], &site[1])
                && p.matched.iter().all(|m| {
                    m.answer.len() == 4
                        && m.answer.bytes().all(|b| b.is_ascii_digit())
                        && p.passage.get(m.start..m.end) == Some(m.answer.as_str())
                }),
            "invalid certified year byte spans",
        )?;
        let reference = user(&tok, &encoder, &p.passage, &p.matched[0].question)?;
        let original_ranges = site.each_ref().map(|r| token_interval(&reference, r));
        for (index, r) in original_ranges.iter().enumerate() {
            let positions = r.clone().map(|i| i + reference.first).collect::<Vec<_>>();
            need(
                positions == p.certified_original_token_positions[index] && positions.len() == 4,
                "certified original token positions differ",
            )?;
        }
        let mut unsupported = Vec::new();
        for q in p.human_impossible {
            need(
                ids.insert(q.id.clone())
                    && q.is_impossible
                    && q.answers.is_empty()
                    && !q.plausible_answers.is_empty(),
                "invalid or duplicate impossible QA",
            )?;
            let current = user(&tok, &encoder, &p.passage, &q.question)?;
            let matched_tokens = site.each_ref().map(|r| token_interval(&current, r));
            for i in 0..2 {
                need(
                    current.ids[matched_tokens[i].clone()]
                        == reference.ids[original_ranges[i].clone()]
                        && matched_tokens[i]
                            .clone()
                            .map(|j| j + current.first)
                            .eq(p.certified_original_token_positions[i].iter().copied()),
                    "human impossible wording changed the certified original fact IDs or positions",
                )?;
            }
            let mut annotations = Vec::new();
            for answer in q.plausible_answers {
                let l = byte_at(&p.passage, answer.answer_start)
                    .ok_or("plausible answer start outside passage")?;
                let r = l + answer.text.len();
                need(
                    !answer.text.is_empty() && p.passage.get(l..r) == Some(answer.text.as_str()),
                    "plausible answer text does not match SQuAD offset",
                )?;
                let span = l..r;
                let token = token_interval(&current, &span);
                let by_byte = site.each_ref().map(|s| overlap(&span, s));
                let by_token = matched_tokens.each_ref().map(|s| overlap(&token, s));
                let id_match = matched_tokens.each_ref().map(|s| {
                    current.ids[token.clone()]
                        .windows(s.len())
                        .any(|w| w == &current.ids[s.clone()])
                });
                annotations.push(json!({"byte_range":[l,r],"absolute_original_token_range":[token.start+current.first,token.end+current.first],
                    "matched_numeric_text":p.matched.iter().any(|m|m.answer==answer.text),
                    "overlap_by_byte":by_byte,"overlap_by_original_token":by_token,"contains_full_numeric_source_ids":id_match}));
            }
            unsupported
                .push(json!({"original_squad_id":q.id,"plausible_answer_sites":annotations}));
        }
        outputs.push(
            json!({"pair_id":p.pair_id,"original_question_count":p.original_question_count,
            "certified_source_question_ids":p.matched.each_ref().map(|m|m.id.as_str()),
            "certified_numeric_byte_ranges":site.map(|r|[r.start,r.end]),
            "certified_original_token_positions":p.certified_original_token_positions,
            "impossible_questions":unsupported}),
        );
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"schema":"uor-r4.4411-unsupported-source-inventory/1",
        "selected_packet_sha256":sha(&bytes),"tokenizer_sha256":TOKENIZER,"paragraphs":outputs})
        )?
    );
    Ok(())
}
