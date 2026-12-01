use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;

struct Turn<'a> {
    id: &'a str,
    question: &'a str,
    answer: &'a str,
    start: usize,
}

#[derive(Default)]
struct Totals {
    paragraphs: usize,
    turns: usize,
    anchored: usize,
    proper_prefix: usize,
    period: usize,
    next_sentence: usize,
    token_prefix: usize,
    equal_question_len: usize,
    candidates: Vec<Value>,
}

fn hash(input: &[u8]) -> String {
    hex::encode(Sha256::digest(input))
}

fn pinned(path: &str, pin: &str) -> Vec<u8> {
    let bytes = fs::read(path).unwrap();
    assert_eq!(hash(&bytes), pin);
    bytes
}

fn pairs(
    source: &str,
    article: &str,
    passage: &str,
    turns: Vec<Turn<'_>>,
    tok: &ByteBpeTokenizer,
    t: &mut Totals,
) {
    t.paragraphs += 1;
    let mut sites: BTreeMap<usize, Vec<Turn>> = BTreeMap::new();
    for turn in turns {
        assert!(passage[turn.start..].starts_with(turn.answer));
        t.anchored += 1;
        sites.entry(turn.start).or_default().push(turn);
    }
    for site in sites.values() {
        for stop in site {
            for cont in site {
                if stop.id == cont.id
                    || stop
                        .question
                        .trim()
                        .eq_ignore_ascii_case(cont.question.trim())
                {
                    continue;
                }
                let Some(suffix) = cont.answer.strip_prefix(stop.answer) else {
                    continue;
                };
                if suffix.is_empty() || stop.answer.trim().is_empty() {
                    continue;
                }
                t.proper_prefix += 1;
                if !stop.answer.ends_with('.') {
                    continue;
                }
                t.period += 1;
                if !suffix.starts_with(char::is_whitespace)
                    || !suffix.trim_start().starts_with(char::is_uppercase)
                {
                    continue;
                }
                t.next_sentence += 1;
                let short = tok.encode(&format!(" {}", stop.answer));
                let long = tok.encode(&format!(" {}", cont.answer));
                if !long.starts_with(&short) || long.len() <= short.len() {
                    continue;
                }
                t.token_prefix += 1;
                let q1 = tok.encode(&format!(" {}", stop.question)).len();
                let q2 = tok.encode(&format!(" {}", cont.question)).len();
                t.equal_question_len += usize::from(q1 == q2);
                t.candidates.push(json!({"article_sha256":hash(article.as_bytes()),"passage_sha256":hash(passage.as_bytes()),"stop_id_sha256":hash(stop.id.as_bytes()),"continue_id_sha256":hash(cont.id.as_bytes()),"start":stop.start,"release_offset":short.len(),"continue_id":long[short.len()],"question_tokens":[q1,q2],"source":source}));
            }
        }
    }
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap()
}
fn array(v: &Value) -> &[Value] {
    v.as_array().unwrap()
}

fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(args.len(), 5, "TOKENIZER SQUAD_TRAIN COQA_TRAIN OUTPUT");
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(
        &args[1],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
    ))
    .unwrap();
    let mut all = BTreeMap::new();
    for (kind, path, pin) in [
        (
            "squad",
            &args[2],
            "68dcfbb971bd3e96d5b46c7177b16c1a4e7d4bdef19fb204502738552dede002",
        ),
        (
            "coqa",
            &args[3],
            "b0fdb2bc1bd38dd3ca2ce5fa2ac3e02c6288ac914f241ac409a655ffb6619fa6",
        ),
    ] {
        let src: Value = serde_json::from_slice(&pinned(path, pin)).unwrap();
        let mut t = Totals::default();
        for doc in array(&src["data"]) {
            if kind == "squad" {
                for para in array(&doc["paragraphs"]) {
                    let p = text(&para["context"]);
                    let offsets: Vec<_> =
                        p.char_indices().map(|(i, _)| i).chain([p.len()]).collect();
                    let mut rows = Vec::new();
                    for q in array(&para["qas"]) {
                        t.turns += 1;
                        for a in array(&q["answers"]) {
                            let answer = text(&a["text"]);
                            if let Some(&start) =
                                offsets.get(a["answer_start"].as_u64().unwrap() as usize)
                            {
                                if p[start..].starts_with(answer) {
                                    rows.push(Turn {
                                        id: text(&q["id"]),
                                        question: text(&q["question"]),
                                        answer,
                                        start,
                                    });
                                }
                            }
                        }
                    }
                    pairs(kind, text(&doc["title"]), p, rows, &tok, &mut t);
                }
            } else {
                let p = text(&doc["story"]);
                let offsets: Vec<_> = p.char_indices().map(|(i, _)| i).chain([p.len()]).collect();
                let questions = array(&doc["questions"]);
                let answers = array(&doc["answers"]);
                assert_eq!(questions.len(), answers.len());
                let ids: Vec<_> = questions
                    .iter()
                    .map(|q| format!("{}:{}", text(&doc["id"]), q["turn_id"]))
                    .collect();
                let mut rows = Vec::new();
                for ((q, a), id) in questions.iter().zip(answers).zip(&ids) {
                    assert_eq!(q["turn_id"], a["turn_id"]);
                    t.turns += 1;
                    let answer = text(&a["input_text"]);
                    let Some(left) = a["span_start"]
                        .as_u64()
                        .and_then(|n| offsets.get(n as usize))
                    else {
                        continue;
                    };
                    let Some(right) = a["span_end"].as_u64().and_then(|n| offsets.get(n as usize))
                    else {
                        continue;
                    };
                    let Some(support) = p.get(*left..*right) else {
                        continue;
                    };
                    if support != text(&a["span_text"]) || answer.trim().is_empty() {
                        continue;
                    }
                    let mut hits = support.match_indices(answer);
                    if let Some((at, _)) = hits.next() {
                        if hits.next().is_none() {
                            rows.push(Turn {
                                id,
                                question: text(&q["input_text"]),
                                answer,
                                start: left + at,
                            });
                        }
                    }
                }
                pairs(kind, text(&doc["id"]), p, rows, &tok, &mut t);
            }
        }
        all.insert(kind,json!({"source_sha256":pin,"paragraphs":t.paragraphs,"questions":t.turns,"anchored_annotations":t.anchored,"same_site_proper_prefix":t.proper_prefix,"short_ends_period":t.period,"following_space_uppercase":t.next_sentence,"token_prefix":t.token_prefix,"equal_question_tokens":t.equal_question_len,"candidates":t.candidates}));
    }
    fs::write(&args[4], serde_json::to_string_pretty(&all).unwrap() + "\n").unwrap();
}
