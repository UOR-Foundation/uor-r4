use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    ops::Range,
    path::Path,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn pinned(path: &Path, pin: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if sha(&bytes) != pin {
        return Err(format!("wrong digest for {}", path.display()).into());
    }
    Ok(bytes)
}
#[derive(Deserialize)]
struct Record {
    case_id: String,
    component: String,
    passage_sha256: String,
    article: String,
    passage_bytes: Range<usize>,
    question: String,
    partition: String,
    messages: Vec<Turn>,
}
#[derive(Deserialize)]
struct Turn {
    role: String,
    content: String,
}
#[derive(Deserialize)]
struct Gold {
    case_id: String,
    component: String,
    passage_sha256: String,
    published_impossible: bool,
    source: Option<Span>,
}
#[derive(Deserialize)]
struct Span {
    text: String,
    bytes: Range<usize>,
}
fn rows<T: serde::de::DeserializeOwned>(path: &Path, pin: &str) -> Result<Vec<T>> {
    std::str::from_utf8(&pinned(path, pin)?)?
        .lines()
        .map(|s| Ok(serde_json::from_str(s)?))
        .collect()
}
fn save(dir: &Path, name: &str, doc: &Value) -> Result<String> {
    let raw = serde_json::to_vec(doc)?;
    fs::write(dir.join(name), &raw)?;
    Ok(sha(&raw))
}
fn year(s: &str) -> Option<i32> {
    if s.len() != 4 || !s.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse::<i32>().ok().filter(|n| (1500..=2099).contains(n))
}
fn has_digit_neighbor(text: &str, span: &Range<usize>) -> bool {
    text.as_bytes()
        .get(..span.start)
        .and_then(|b| b.last())
        .is_some_and(u8::is_ascii_digit)
        || text
            .as_bytes()
            .get(span.end)
            .is_some_and(u8::is_ascii_digit)
}
fn build(args: &[String]) -> Result<()> {
    let [input, seen, tok, out] = args else {
        return Err("usage: v4-year-crossover 4383_PACKET 4402_TRUTH TOKENIZER NEW_OUTPUT".into());
    };
    let root = Path::new(input);
    let output = Path::new(out);
    let records: Vec<Record> = rows(
        &root.join("intake-fit/fit-inputs.jsonl"),
        "0760f9f71f15a2b8a641b46f286654c3fbd1438cc439bee62dc9b1e1165882a5",
    )?;
    let refs: Vec<Gold> = rows(
        &root.join("intake-grade/questions.jsonl"),
        "c3bb6a0d086fcbbee8168a6ad754263b59b5facf22b46ecac485537bb563dec7",
    )?;
    let prior: Value = serde_json::from_slice(&pinned(
        Path::new(seen),
        "9509732b77384926c1598c58e76464100b7a373dfa668531ff7a33efe6734c32",
    )?)?;
    let excluded: BTreeSet<_> = prior["rows"]
        .as_array()
        .ok_or("no rows")?
        .iter()
        .filter_map(|v| v["component"].as_str())
        .collect();
    let answers: BTreeMap<_, _> = refs.iter().map(|g| (g.case_id.as_str(), g)).collect();
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(Path::new(tok), TOKENIZER)?)
            .ok_or("tokenizer")?;
    let roles = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let enc = roles.bind(&tokenizer)?;
    let mut roster = Vec::new();
    let mut prompts = Vec::new();
    let mut truth = Vec::new();
    let mut used = BTreeSet::new();
    let mut records = records;
    records.sort_by(|a, b| a.case_id.cmp(&b.case_id));
    for r in records {
        if r.partition != "fit"
            || excluded.contains(r.component.as_str())
            || used.contains(&r.passage_sha256)
        {
            continue;
        }
        let g = answers
            .get(r.case_id.as_str())
            .ok_or("missing source case")?;
        let Some(span) = g.source.as_ref() else {
            continue;
        };
        let Some(value) = year(&span.text) else {
            continue;
        };
        let lower = r.question.to_ascii_lowercase();
        if g.published_impossible
            || !(lower.contains("when")
                || lower.contains("what year")
                || lower.contains("which year"))
        {
            continue;
        }
        let [msg] = &r.messages[..] else {
            return Err("expected human source".into());
        };
        let passage = msg
            .content
            .get(r.passage_bytes.clone())
            .ok_or("passage boundaries")?;
        if msg.role != "user"
            || g.component != r.component
            || g.passage_sha256 != r.passage_sha256
            || sha(passage.as_bytes()) != r.passage_sha256
            || msg.content != format!("{passage} {}", r.question)
            || passage.get(span.bytes.clone()) != Some(span.text.as_str())
        {
            return Err("source identity".into());
        }
        if passage.matches(&span.text).count() != 1
            || r.question.contains(&span.text)
            || has_digit_neighbor(passage, &span.bytes)
        {
            continue;
        }
        let sign = if r.case_id.as_bytes().last().unwrap() % 2 == 0 {
            1
        } else {
            -1
        };
        let Some(replacement) = [value + sign, value - sign]
            .into_iter()
            .filter(|v| (1500..=2099).contains(v))
            .map(|v| v.to_string())
            .find(|v| !msg.content.contains(v))
        else {
            continue;
        };
        let mut changed = passage.to_owned();
        changed.replace_range(span.bytes.clone(), &replacement);
        let pair = roster.len();
        let source = [
            (msg.content.clone(), span.text.as_str()),
            (format!("{changed} {}", r.question), replacement.as_str()),
        ];
        let mut local_truth = Vec::new();
        let mut local_prompts = Vec::new();
        for (side, (content, answer)) in source.iter().enumerate() {
            let role = || Message {
                role: "user",
                content,
            };
            let pre = enc.encode_assistant_prefix(&[role()]);
            let full = enc.encode_document(&[
                role(),
                Message {
                    role: "assistant",
                    content: answer,
                },
            ]);
            let target = full
                .tokens
                .strip_prefix(&pre.tokens[..])
                .ok_or("answer changed causal prefix")?;
            if target.len() < 2
                || target.len() > 32
                || target.last() != Some(&1)
                || target[..target.len() - 1].iter().any(|t| *t <= 1)
                || pre.emitted_turns != 1
                || full.emitted_turns != 2
                || full.special_token_occurrences != 0
                || pre.tokens.len() > 1078
            {
                return Err("invalid released case".into());
            }
            let prefix: Vec<u16> = pre
                .tokens
                .iter()
                .map(|&x| u16::try_from(x))
                .collect::<std::result::Result<_, _>>()?;
            let id = 2 * pair + side;
            local_prompts.push(
                json!({"id":id,"messages":[{"role":"user","content":content}],"prefix":prefix}),
            );
            local_truth.push(json!({"id":id,"partner_id":2*pair+1-side,"pair":pair,"cohort":"crossover","domain":"edited_year","prefix_u16le_sha256":sha(&prefix.iter().flat_map(|id|id.to_le_bytes()).collect::<Vec<_>>()),"original":target}));
        }
        if local_truth[0]["original"] == local_truth[1]["original"] {
            return Err("edit collapsed target".into());
        }
        local_truth[0]["exchanged"] = local_truth[1]["original"].clone();
        local_truth[1]["exchanged"] = local_truth[0]["original"].clone();
        truth.extend(local_truth);
        prompts.extend(local_prompts);
        used.insert(r.passage_sha256.clone());
        roster.push(json!({"pair":pair,"case":r.case_id,"component":r.component,"article":r.article,"passage":r.passage_sha256,"edit":span.bytes,"actual":span.text,"counterfactual":replacement,"question":r.question}));
    }
    if roster.is_empty() {
        return Err("no eligible year cases".into());
    }
    fs::create_dir(output)?;
    let projection = save(
        output,
        "projection.json",
        &json!({"schema":"uor-r4.4402-natural-prefixes/1","tokenizer_sha256":TOKENIZER,"rows":prompts}),
    )?;
    let truth = save(
        output,
        "truth.json",
        &json!({"schema":"uor-r4.4402-natural-truth/1","projection_sha256":projection,"rows":truth}),
    )?;
    let audit = save(
        output,
        "provenance.json",
        &json!({"cases":roster,"excluded_components":excluded}),
    )?;
    println!(
        "{}",
        json!({"pairs":roster.len(),"articles":roster.iter().map(|r|r["article"].as_str().unwrap()).collect::<BTreeSet<_>>().len(),"projection":projection,"truth":truth,"provenance":audit})
    );
    Ok(())
}
fn main() -> Result<()> {
    build(&std::env::args().skip(1).collect::<Vec<_>>())
}
