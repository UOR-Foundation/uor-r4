use serde_json::{json, Value};
use std::{collections::BTreeMap, env, fs, io, path::Path};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const PREFIX: &str = "Here are the details for your reply.";
const CLAUSE: &str = " Repeat the first job sentence exactly as the third sentence.";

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
        return Err(format!("ordinary prompt differs from sealed user suffix: {id}").into());
    }
    Ok(history)
}

fn locate(
    codec: &ByteBpeTokenizer,
    row: &Value,
    current: &str,
    tokens: &[u32],
    baseline: &str,
    baseline_tokens: &[u32],
) -> Result<Value> {
    let fact = format!(
        "I currently live in {}.",
        row["home_value"].as_str().ok_or("missing home")?
    );
    let mut facts = current.match_indices(&fact);
    let (fact_start, _) = facts.next().ok_or("missing current-user home assertion")?;
    if facts.next().is_some() {
        return Err("ambiguous current-user home assertion".into());
    }
    let period_byte = fact_start + fact.len() - 1;
    let frame = codec.decode_bytes(tokens);
    let frame = std::str::from_utf8(&frame)?;
    let mut matches = frame.match_indices(current);
    let (text_start, _) = matches.next().ok_or("current text not in encoded suffix")?;
    if matches.next().is_some() || !frame[..text_start].ends_with("User: ") {
        return Err("ambiguous current-user frame".into());
    }
    let offsets: Vec<_> = (0..=tokens.len())
        .map(|end| codec.decode_bytes(&tokens[..end]).len())
        .collect();
    let at = |offset| {
        offsets
            .binary_search(&(text_start + offset))
            .map_err(|_| "position splits a token")
    };
    let period = at(period_byte)?;
    if codec.decode_bytes(&[tokens[period]]) != b"." {
        return Err("home period is not its own captured token".into());
    }
    let next = *tokens
        .get(period + 1)
        .ok_or("missing home-period lookahead")?;
    let intent = row["intent"].as_str().ok_or("missing intent")?;
    let insertion = if intent == "continue" {
        if current.contains(CLAUSE) {
            return Err("the baseline contains the moved clause".into());
        }
        Value::Null
    } else {
        let offset = match intent {
            "near" => period_byte + 1,
            "away" if current.starts_with(PREFIX) && PREFIX.len() < fact_start => PREFIX.len(),
            _ => return Err("unexpected placement class".into()),
        };
        let end = offset + CLAUSE.len();
        if current.get(offset..end) != Some(CLAUSE)
            || current.matches(CLAUSE).count() != 1
            || format!("{}{}", &current[..offset], &current[end..]) != baseline
        {
            return Err("removing the single clause does not restore the baseline bytes".into());
        }
        let start_token = at(offset)?;
        let end_token = at(end)?;
        let slice = &tokens[start_token..end_token];
        if tokens[..start_token]
            .iter()
            .chain(&tokens[end_token..])
            .copied()
            .ne(baseline_tokens.iter().copied())
            || codec.decode_bytes(slice) != CLAUSE.as_bytes()
        {
            return Err("removing the single clause does not restore the baseline tokens".into());
        }
        json!({"current_user_byte_range":[offset,end],"suffix_token_range":[start_token,end_token],"token_ids":slice,"text":CLAUSE})
    };
    Ok(json!({
        "id":row["id"],"suffix_tokens":tokens.len(),"home_period_user_byte":period_byte,
        "home_period_suffix_token":period,"home_period_id":tokens[period],
        "home_next_id":next,"home_next_text":codec.decode(&[next]),"insertion":insertion
    }))
}

fn check(tokenizer: &str, root: &Path, captured: bool) -> Result<Vec<Value>> {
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
    let mut results = Vec::with_capacity(pairs.len());
    for (pair_id, pair) in pairs {
        if pair.len() != 3 {
            return Err(format!("wrong triplet size for {pair_id}").into());
        }
        let base = *pair.get("continue").ok_or("missing baseline")?;
        let text = base["turns"][1]
            .as_str()
            .ok_or("missing baseline user text")?;
        let baseline = encoder.encode_user_prefix(text, true);
        let mut history = None;
        let mut result = json!({"pair_id":pair_id,"wording":base["wording"]});
        for name in ["continue", "near", "away"] {
            let row = *pair.get(name).ok_or("missing placement")?;
            let current = row["turns"][1]
                .as_str()
                .ok_or("missing current user text")?;
            let suffix = encoder.encode_user_prefix(current, true);
            if row["turns"][0] != base["turns"][0]
                || row["job_value"] != base["job_value"]
                || row["home_value"] != base["home_value"]
                || row["wording"] != base["wording"]
                || suffix.emitted_turns != 1
            {
                return Err(format!("unmatched facts or wording for {pair_id}").into());
            }
            let mut member = locate(&codec, row, current, &suffix.tokens, text, &baseline.tokens)
                .map_err(|error| format!("{pair_id}/{name}: {error}"))?;
            if captured {
                let tokens = verify_history(root, row, &suffix.tokens)?;
                if history.as_ref().is_some_and(|previous| previous != &tokens) {
                    return Err(format!("different actual first histories for {pair_id}").into());
                }
                let len = tokens.len() as u64;
                history = Some(tokens);
                member["home_period_prompt_token"] = json!(
                    len + member["home_period_suffix_token"]
                        .as_u64()
                        .ok_or("period index")?
                );
                if let Some(range) = member["insertion"]["suffix_token_range"].as_array() {
                    let prompt_range: Vec<u64> = range
                        .iter()
                        .filter_map(Value::as_u64)
                        .map(|index| len + index)
                        .collect();
                    member["insertion"]["prompt_token_range"] = json!(prompt_range);
                }
            }
            result[name] = member;
        }
        let [base, near, away] = [&result["continue"], &result["near"], &result["away"]];
        if near["insertion"]["token_ids"] != away["insertion"]["token_ids"]
            || near["suffix_tokens"] != away["suffix_tokens"]
            || base["home_next_id"] != away["home_next_id"]
            || base["home_next_id"] == near["home_next_id"]
            || near["home_next_id"] != near["insertion"]["token_ids"][0]
        {
            return Err(format!(
                "placement did not preserve the required lookahead contrast: {pair_id}"
            )
            .into());
        }
        results.push(result);
    }
    Ok(results)
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [tokenizer, root, mode] = args.as_slice() else {
        return Err("usage: placement-check TOKENIZER CAPTURE planned|captured".into());
    };
    let captured = match mode.as_str() {
        "planned" => false,
        "captured" => true,
        _ => return Err("unknown placement mode".into()),
    };
    serde_json::to_writer_pretty(
        io::stdout().lock(),
        &check(tokenizer, Path::new(root), captured)?,
    )?;
    println!();
    Ok(())
}
