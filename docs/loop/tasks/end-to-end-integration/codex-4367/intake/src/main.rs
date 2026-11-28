use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{error::Error, fs, io::Write, path::Path};
use uor_r4_tokenizer::{
    ByteBpeTokenizer,
    dialogue::{DialogueProtocol, Message},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ROLES: &str = "f8fe9561f79dc41ffb6d9c52423ce215f533e7482aa48a833f391611b3656630";
const TAPE: &str = "700c0bd3e78bd2dd8c0644d0abaea3e265538205eec20f69b9da0ccddca1ba92";
const TOK: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct Turn {
    role: String,
    content: String,
}
#[derive(Deserialize)]
struct Source {
    id: usize,
    source_graph_pair: usize,
    source_component_sha256: String,
    original_questions: [String; 3],
    original_article_title: String,
    original_section_title: String,
    role_messages: [Turn; 5],
}
#[derive(Deserialize)]
struct Tape {
    id: usize,
    prefix: Vec<u16>,
    expected: Vec<u16>,
}
#[derive(Serialize)]
struct Crossed<'a> {
    pair: usize,
    passage: &'a str,
    history: &'a str,
    prefix: Vec<u16>,
    messages: [Turn; 5],
    a_id: u16,
    b_id: u16,
}

fn require(ok: bool, detail: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(detail.to_owned().into())
    }
}
fn hash(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
fn pinned(path: &str, pin: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(hash(&bytes) == pin, "source digest mismatch")?;
    Ok(bytes)
}
fn jsonl<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(bytes)?
        .lines()
        .map(|l| Ok(serde_json::from_str(l)?))
        .collect()
}
fn article(doc: &Source) -> Result<&str> {
    let suffix = format!("\n\n{}", doc.original_questions[0]);
    let body = doc.role_messages[0]
        .content
        .strip_suffix(&suffix)
        .ok_or("first-question boundary mismatch")?;
    require(
        body.starts_with(&format!(
            "{}\n{}\n\n",
            doc.original_article_title, doc.original_section_title
        )),
        "article header mismatch",
    )?;
    Ok(body)
}
fn check_cross(messages: &[Turn; 5], passage: &Source, history: &Source) -> Result<()> {
    let field = &messages[0].content;
    let original = &passage.role_messages[0].content;
    let split = original
        .len()
        .checked_sub(passage.original_questions[0].len() + 2)
        .ok_or("no article boundary")?;
    require(
        field.get(..split) == original.get(..split)
            && field.get(split..)
                == Some(format!("\n\n{}", history.original_questions[0]).as_str()),
        "crossed article/first-question mismatch",
    )?;
    require(
        messages[0].role == "user" && messages[1..] == history.role_messages[1..],
        "remaining history differs",
    )?;
    require(
        messages[2].content == history.original_questions[1]
            && messages[4].content == history.original_questions[2],
        "question mismatch",
    )
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [source_path, tape_path, tokenizer_path, out]: &[String; 4] = args
        .as_slice()
        .try_into()
        .map_err(|_| "usage: intake ROLES TRAIN TOKENIZER NEW_DIR")?;
    let sources: Vec<Source> = jsonl(&pinned(source_path, ROLES)?)?;
    let tape: Vec<Tape> = jsonl(&pinned(tape_path, TAPE)?)?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tokenizer_path, TOK)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tok)?;
    let encoder = protocol.bind(&tok)?;
    require(
        sources.len() == 4 && tape.len() == 4,
        "expected four original cases",
    )?;
    let mut roster = Vec::new();
    let mut audit = Vec::new();
    let mut negative_controls = 0;
    for (pair_index, pair) in sources.chunks_exact(2).enumerate() {
        let pair_id = [33, 120][pair_index];
        let t = &tape[pair_index * 2..pair_index * 2 + 2];
        require(
            pair[0].original_questions[2] == pair[1].original_questions[2]
                && pair[0].source_component_sha256 != pair[1].source_component_sha256,
            "unmatched final question or identical source",
        )?;
        for (i, p) in pair.iter().enumerate() {
            require(
                p.id == pair_index * 2 + i + 1
                    && p.source_graph_pair == pair_id
                    && t[i].id == p.id
                    && p.role_messages
                        .iter()
                        .enumerate()
                        .all(|(i, m)| m.role == if i % 2 == 0 { "user" } else { "assistant" }),
                "unexpected original case",
            )?;
            for (j, h) in pair.iter().enumerate() {
                let mut messages = h.role_messages.clone();
                messages[0].content = format!("{}\n\n{}", article(p)?, h.original_questions[0]);
                check_cross(&messages, p, h)?;
                if i != j {
                    let mut wrong = messages.clone();
                    wrong[0] = p.role_messages[0].clone();
                    require(
                        check_cross(&wrong, p, h).is_err(),
                        "uncrossed first-question control passed",
                    )?;
                    negative_controls += 1;
                }
                let turns: Vec<_> = messages
                    .iter()
                    .map(|m| Message {
                        role: &m.role,
                        content: &m.content,
                    })
                    .collect();
                let ids = encoder.encode_assistant_prefix(&turns);
                require(
                    ids.special_token_occurrences == 0 && ids.emitted_turns == 5,
                    "invalid role rendering",
                )?;
                let prefix: Vec<u16> = ids
                    .tokens
                    .into_iter()
                    .map(u16::try_from)
                    .collect::<std::result::Result<_, _>>()?;
                require(
                    prefix.first() == Some(&0)
                        && prefix.iter().filter(|&&id| id == 1).count() == 2
                        && prefix.iter().all(|&id| id < 4096),
                    "bad special IDs or token domain",
                )?;
                if i == j {
                    require(
                        messages == p.role_messages && prefix == t[i].prefix,
                        "diagonal does not reproduce source",
                    )?;
                }
                let side = ["A", "B"];
                let bytes: Vec<_> = prefix.iter().flat_map(|x| x.to_le_bytes()).collect();
                audit.push(json!({"pair":pair_id,"passage":side[i],"history":side[j],"length":prefix.len(),"prefix_u16le_sha256":hash(&bytes),"final_question_sha256":hash(messages[4].content.as_bytes()),"article_sha256":hash(article(p)?.as_bytes()),"first_question_sha256":hash(h.original_questions[0].as_bytes())}));
                roster.push(Crossed {
                    pair: pair_id,
                    passage: side[i],
                    history: side[j],
                    prefix,
                    messages,
                    a_id: t[0].expected[0],
                    b_id: t[1].expected[0],
                });
            }
        }
    }
    fs::create_dir(out)?;
    let dir = Path::new(out);
    let mut file = fs::File::create_new(dir.join("prompts.jsonl"))?;
    for row in &roster {
        serde_json::to_writer(&mut file, row)?;
        writeln!(file)?;
    }
    let report = json!({"source_sha256":ROLES,"tape_sha256":TAPE,"tokenizer_sha256":TOK,"prompts_sha256":hash(&fs::read(dir.join("prompts.jsonl"))?),"originals":4,"crosses":4,"first_question_controls_refused":negative_controls,"rows":audit});
    fs::write(dir.join("intake.json"), serde_json::to_vec_pretty(&report)?)?;
    println!("{}", report["prompts_sha256"]);
    Ok(())
}
