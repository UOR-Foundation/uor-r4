use serde_json::{json, Value};
use std::{collections::BTreeMap, env, fs, io, path::Path};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const REPEAT_JOB: &str = "Repeat the first job sentence exactly as the third sentence.";
const STOP: &str = "Then stop.";
const CONTINUE: &str =
    "Then repeat the second home sentence exactly as the fourth sentence and stop.";

fn verify_history(root: &Path, row: &Value, suffix: &[u32]) -> Result<Vec<u32>> {
    let id = row["id"].as_str().ok_or("missing transcript ID")?;
    let transcript: Value =
        serde_json::from_slice(&fs::read(root.join(format!("transcripts/{id}.json")))?)?;
    let first = &transcript["turns"][0];
    let second = &transcript["turns"][1];
    let mut history: Vec<u32> = serde_json::from_value(first["prompt_ids"].clone())?;
    let first_reply: Vec<u32> = serde_json::from_value(first["reply_ids"].clone())?;
    let reached: Vec<u32> = serde_json::from_value(second["prompt_ids"].clone())?;
    history.extend_from_slice(&first_reply);
    if first["user"] != row["turns"][0]
        || first["stop"] != "eos"
        || first_reply.last() != Some(&1)
        || second["user"] != row["turns"][1]
        || reached.strip_prefix(history.as_slice()) != Some(suffix)
    {
        return Err(
            format!("ordinary prompt differs from sealed current-user suffix: {id}").into(),
        );
    }
    Ok(history)
}

fn member(
    codec: &ByteBpeTokenizer,
    current: &str,
    suffix: &[u32],
    prefix: usize,
    shared_tail: usize,
    row: &Value,
) -> Result<Value> {
    let end = suffix.len() - shared_tail;
    let frame = codec.decode_bytes(suffix);
    let frame = std::str::from_utf8(&frame)?;
    let mut matches = frame.match_indices(current);
    let (text_start, _) = matches
        .next()
        .ok_or("current user text absent from frame")?;
    if matches.next().is_some() || !frame[..text_start].ends_with("User: ") {
        return Err("current user text has ambiguous frame".into());
    }
    let start_byte = codec.decode_bytes(&suffix[..prefix]).len();
    let end_byte = codec.decode_bytes(&suffix[..end]).len();
    let from = start_byte
        .checked_sub(text_start)
        .ok_or("changed tokens precede current user message")?;
    let to = end_byte
        .checked_sub(text_start)
        .ok_or("changed tokens precede current user message")?;
    let text = current
        .get(from..to)
        .ok_or("changed tokens exceed current user message")?;
    if codec.decode_bytes(&suffix[prefix..end]) != text.as_bytes() {
        return Err("changed tokens do not decode to the bound user text slice".into());
    }
    Ok(json!({
        "id": row["id"],
        "suffix_tokens": suffix.len(),
        "suffix_token_range": [prefix, end],
        "current_user_byte_range": [from, to],
        "token_ids": &suffix[prefix..end],
        "text": text
    }))
}

fn diff(tokenizer: &str, root: &Path, captured: bool) -> Result<Vec<Value>> {
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&codec)?;
    let encoder = protocol.bind(&codec)?;
    let manifest: Vec<Value> = serde_json::from_slice(&fs::read(root.join("manifest.json"))?)?;
    let mut pairs = BTreeMap::<&str, BTreeMap<&str, &Value>>::new();
    for row in &manifest {
        let id = row["pair_id"].as_str().ok_or("missing pair ID")?;
        let intent = row["intent"].as_str().ok_or("missing intent")?;
        if pairs.entry(id).or_default().insert(intent, row).is_some() {
            return Err(format!("duplicate intent for {id}").into());
        }
    }
    let mut differences = Vec::with_capacity(pairs.len());
    for (pair_id, pair) in pairs {
        let (left, right) = (
            *pair.get("stop").ok_or("missing stop row")?,
            *pair.get("continue").ok_or("missing continue row")?,
        );
        let current = left["turns"][1].as_str().ok_or("missing stop user text")?;
        let extended = right["turns"][1]
            .as_str()
            .ok_or("missing continue user text")?;
        let (instruction, last_question) =
            current.split_once(STOP).ok_or("missing stop instruction")?;
        let job = left["job_value"].as_str().ok_or("missing job value")?;
        let home = left["home_value"].as_str().ok_or("missing home value")?;
        let job_sentence = format!(" Your job is {job}.");
        let home_sentence = format!(" You live in {home}.");
        let stop_answer = format!("{job_sentence}{home_sentence}{job_sentence}");
        let continue_answer = format!("{stop_answer}{home_sentence}");
        let stop_tokens = codec.encode(&stop_answer);
        let continue_tokens = codec.encode(&continue_answer);
        if pair.len() != 2
            || left["turns"][0] != right["turns"][0]
            || left["wording"] != right["wording"]
            || left["home_value"] != right["home_value"]
            || left["job_value"] != right["job_value"]
            || !instruction.ends_with(&format!("{REPEAT_JOB} "))
            || extended != format!("{instruction}{CONTINUE}{last_question}")
            || left["answer"] != stop_answer
            || right["answer"] != continue_answer
            || !continue_tokens.starts_with(&stop_tokens)
        {
            return Err(format!("requests or references mismatch: {pair_id}").into());
        }
        let a = encoder.encode_user_prefix(current, true);
        let b = encoder.encode_user_prefix(extended, true);
        let prefix = a
            .tokens
            .iter()
            .zip(&b.tokens)
            .take_while(|(x, y)| x == y)
            .count();
        let tail = a.tokens[prefix..]
            .iter()
            .rev()
            .zip(b.tokens[prefix..].iter().rev())
            .take_while(|(x, y)| x == y)
            .count();
        if a.emitted_turns != 1
            || b.emitted_turns != 1
            || prefix == 0
            || tail == 0
            || a.tokens == b.tokens
        {
            return Err(format!("unbound or identical user suffix: {pair_id}").into());
        }
        let mut row = json!({
            "pair_id": pair_id,
            "wording": left["wording"],
            "common_prefix_tokens": prefix,
            "common_suffix_tokens": tail,
            "common_answer_tokens_before_eos": stop_tokens.len(),
            "stop": member(&codec, current, &a.tokens, prefix, tail, left)?,
            "continue": member(&codec, extended, &b.tokens, prefix, tail, right)?
        });
        if captured {
            let history = verify_history(root, left, &a.tokens)?;
            if verify_history(root, right, &b.tokens)? != history {
                return Err(format!("different genuine first histories: {pair_id}").into());
            }
            let length = history.len();
            row["history_tokens"] = json!(length);
            row["stop"]["prompt_token_range"] =
                json!([length + prefix, length + a.tokens.len() - tail]);
            row["continue"]["prompt_token_range"] =
                json!([length + prefix, length + b.tokens.len() - tail]);
        }
        differences.push(row);
    }
    Ok(differences)
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [tokenizer, root, mode] = args.as_slice() else {
        return Err("usage: user-intent-diff TOKENIZER CAPTURE planned|captured".into());
    };
    let captured = match mode.as_str() {
        "planned" => false,
        "captured" => true,
        _ => return Err("unknown intent diff mode".into()),
    };
    let differences = diff(tokenizer, Path::new(root), captured)?;
    serde_json::to_writer_pretty(io::stdout().lock(), &differences)?;
    println!();
    Ok(())
}
