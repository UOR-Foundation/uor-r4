use serde_json::{json, Value};
use std::{env, fs, io, ops::Range, path::Path};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

#[path = "../../wordings.rs"]
#[allow(dead_code)]
mod wordings;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn string<'a>(row: &'a Value, key: &str) -> Result<&'a str> {
    row[key]
        .as_str()
        .ok_or_else(|| format!("missing {key}").into())
}

fn unique_span(text: &str, literal: &str) -> Result<Range<usize>> {
    let mut matches = text.match_indices(literal);
    let (start, _) = matches.next().ok_or("authored annotation missing")?;
    if matches.next().is_some() {
        return Err("authored annotation repeated within its binding context".into());
    }
    Ok(start..start + literal.len())
}

fn overlapping_tokens(
    codec: &ByteBpeTokenizer,
    tokens: &[u32],
    bytes: Range<usize>,
) -> Result<Range<usize>> {
    let mut offset = 0;
    let mut overlapping = Vec::new();
    for (index, id) in tokens.iter().enumerate() {
        let end = offset + codec.decode_bytes(&[*id]).len();
        if offset < bytes.end && bytes.start < end {
            overlapping.push(index);
        }
        offset = end;
    }
    let first = *overlapping.first().ok_or("no tokens cover annotation")?;
    let last = *overlapping.last().ok_or("no tokens cover annotation")?;
    Ok(first..last + 1)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [tokenizer, root, mode] = args.as_slice() else {
        return Err("usage: clause-annotations TOKENIZER ROOT planned|captured".into());
    };
    let captured = match mode.as_str() {
        "planned" => false,
        "captured" => true,
        _ => return Err("unexpected annotation mode".into()),
    };
    let root = Path::new(root);
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&codec)?;
    let encoder = protocol.bind(&codec)?;
    let manifest: Vec<Value> = serde_json::from_slice(&fs::read(root.join("manifest.json"))?)?;
    let mut rows = Vec::with_capacity(manifest.len());
    for row in &manifest {
        let id = string(row, "id")?;
        let intent = string(row, "intent")?;
        let wording = string(row, "wording")?;
        let request = wordings::WORDINGS
            .get(
                wording
                    .strip_prefix('w')
                    .ok_or("invalid wording")?
                    .parse::<usize>()?,
            )
            .ok_or("unknown wording")?;
        let (instruction, clause, negation) = match intent {
            "stop" => (request.stop, request.stop_clause, request.stop_negation),
            "continue" => (
                request.continue_reply,
                request.continue_clause,
                request.continue_negation,
            ),
            _ => return Err("unexpected intent".into()),
        };
        let user = row["turns"][1].as_str().ok_or("missing current user")?;
        let suffix = encoder.encode_user_prefix(user, true);
        if suffix.emitted_turns != 1 {
            return Err("current-user framing emitted unexpected turns".into());
        }
        let framed = codec.decode(&suffix.tokens);
        let user_span = unique_span(&framed, user)?;
        let instruction_span = unique_span(user, instruction)?;
        let clause_relative = unique_span(instruction, clause)?;
        let clause_bytes = instruction_span.start + clause_relative.start
            ..instruction_span.start + clause_relative.end;
        let history = if captured {
            let transcript: Value =
                serde_json::from_slice(&fs::read(root.join(format!("transcripts/{id}.json")))?)?;
            let first = &transcript["turns"][0];
            let second = &transcript["turns"][1];
            let mut history: Vec<u32> = serde_json::from_value(first["prompt_ids"].clone())?;
            let reply: Vec<u32> = serde_json::from_value(first["reply_ids"].clone())?;
            let prompt: Vec<u32> = serde_json::from_value(second["prompt_ids"].clone())?;
            if first["user"] != row["turns"][0]
                || second["user"] != row["turns"][1]
                || first["stop"] != "eos"
                || reply.last() != Some(&1)
            {
                return Err(format!("invalid captured turn for {id}").into());
            }
            history.extend(reply);
            if prompt.strip_prefix(history.as_slice()) != Some(&suffix.tokens) {
                return Err(format!("invalid captured user suffix for {id}").into());
            }
            history.len()
        } else {
            0
        };
        let physical = |bytes: Range<usize>| -> Result<Range<usize>> {
            let original = overlapping_tokens(
                &codec,
                &suffix.tokens,
                user_span.start + bytes.start..user_span.start + bytes.end,
            )?;
            Ok(history + original.start..history + original.end)
        };
        let clause_tokens = physical(clause_bytes.clone())?;
        let (negation_bytes, negation_tokens) = match negation {
            Some(text) => {
                let relative = unique_span(instruction, text)?;
                let bytes =
                    instruction_span.start + relative.start..instruction_span.start + relative.end;
                let tokens = physical(bytes.clone())?;
                (Some(bytes), Some(tokens))
            }
            None => (None, None),
        };
        let negated_home_pair = request.subgroup == "negated_home_stop";
        let pair = string(row, "pair_id")?;
        rows.push(json!({
            "id":id, "pair":pair, "pair_id":pair, "wording":wording, "intent":intent,
            "ending":row["ending"], "subgroup":request.subgroup,
            "negated_home_pair":negated_home_pair, "negated_home_stop":negated_home_pair && intent == "stop",
            "clause_text":clause, "clause_byte_range":[clause_bytes.start,clause_bytes.end],
            "history_tokens":history, "token_start":clause_tokens.start, "token_end":clause_tokens.end,
            "negation_text":negation,
            "negation_byte_range":negation_bytes.as_ref().map(|r| [r.start,r.end]),
            "negation_in_clause":negation_bytes.as_ref().map(|r| clause_bytes.start <= r.start && r.end <= clause_bytes.end),
            "negation_token_start":negation_tokens.as_ref().map(|r| r.start),
            "negation_token_end":negation_tokens.as_ref().map(|r| r.end),
        }));
    }
    serde_json::to_writer_pretty(io::stdout().lock(), &rows)?;
    println!();
    Ok(())
}
