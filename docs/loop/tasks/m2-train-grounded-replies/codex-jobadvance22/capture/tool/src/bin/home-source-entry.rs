use serde_json::{json, Value};
use std::{env, fs, io, path::Path};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const HOME_ASSERTION: &str = "I currently live in";

fn home_byte_range(current: &str, value: &str) -> Result<(usize, usize)> {
    let mut matches = current.match_indices(HOME_ASSERTION);
    let (start, matched) = matches.next().ok_or("missing current home assertion")?;
    let entry = start + matched.len();
    let expected = format!(" {value}.");
    if matches.next().is_some() || !current[entry..].starts_with(&expected) {
        return Err("ambiguous or mismatched current home assertion".into());
    }
    Ok((entry, entry + expected.len() - 1))
}

fn home_tokens(
    codec: &ByteBpeTokenizer,
    current_suffix: &[u32],
    current: &str,
    value: &str,
    history_len: usize,
) -> Result<Value> {
    let (entry_byte, period_byte) = home_byte_range(current, value)?;
    let framed = codec.decode_bytes(current_suffix);
    let current_bytes = current.as_bytes();
    let mut offsets = framed
        .windows(current_bytes.len())
        .enumerate()
        .filter_map(|(offset, part)| (part == current_bytes).then_some(offset));
    let frame_offset = offsets
        .next()
        .ok_or("current user turn is missing in suffix")?;
    if offsets.next().is_some() || !framed[..frame_offset].ends_with(b"User: ") {
        return Err("current user frame is ambiguous".into());
    }
    let entry_byte = frame_offset + entry_byte;
    let period_byte = frame_offset + period_byte;
    let mut ends = Vec::with_capacity(current_suffix.len() + 1);
    ends.push(0);
    for index in 1..=current_suffix.len() {
        ends.push(codec.decode_bytes(&current_suffix[..index]).len());
    }
    let entry = ends
        .binary_search(&entry_byte)
        .map_err(|_| "home separator boundary")?;
    let period = ends
        .binary_search(&period_byte)
        .map_err(|_| "home period boundary")?;
    let value_token = ends.partition_point(|&end| end <= entry_byte + 1) - 1;
    if period <= value_token
        || value_token - entry > 1
        || codec.decode_bytes(&current_suffix[entry..period]) != format!(" {value}").as_bytes()
        || current_suffix
            .get(period)
            .is_none_or(|&token| codec.decode_bytes(&[token]) != b".")
    {
        return Err("home coordinates do not decode to the original fact and period".into());
    }
    Ok(json!({
        "history_tokens": history_len,
        "home_entry_start": history_len + entry,
        "home_value_start": history_len + value_token,
        "home_value_end": history_len + period,
        "home_entry_text": format!(" {value}"),
        "home_value": value
    }))
}

fn source_spans(tokenizer: &str, root: &Path, dispatch: &str) -> Result<Vec<Value>> {
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&codec)?;
    let encoder = protocol.bind(&codec)?;
    let manifest: Vec<Value> = serde_json::from_slice(&fs::read(root.join("manifest.json"))?)?;
    if dispatch == "planned" {
        return manifest
            .iter()
            .map(|row| {
                let id = row["id"].as_str().ok_or("missing row ID")?;
                let current = row["turns"][1].as_str().ok_or("missing current message")?;
                let value = row["home_value"].as_str().ok_or("missing home value")?;
                let suffix = encoder.encode_user_prefix(current, true);
                if suffix.emitted_turns != 1 {
                    return Err(format!("ambiguous current user suffix: {id}").into());
                }
                let mut span = home_tokens(&codec, &suffix.tokens, current, value, 0)?;
                span["id"] = json!(id);
                Ok(span)
            })
            .collect();
    }
    let packet: Value = serde_json::from_slice(&fs::read(dispatch)?)?;
    let rows = packet["rows"].as_array().ok_or("missing dispatch rows")?;
    let mut spans = Vec::with_capacity(rows.len());
    let manifest_by_id: std::collections::HashMap<_, _> = manifest
        .iter().map(|row| (row["id"].as_str().expect("manifest row id"), row)).collect();
    for row in rows {
        let id = row["id"].as_str().ok_or("missing row ID")?;
        let expected = manifest_by_id.get(id).ok_or("missing manifest row")?;
        let transcript: Value =
            serde_json::from_slice(&fs::read(root.join(format!("transcripts/{id}.json")))?)?;
        let first = &transcript["turns"][0];
        let second = &transcript["turns"][1];
        let current = second["user"]
            .as_str()
            .ok_or("missing current user message")?;
        let value = expected["home_value"]
            .as_str()
            .ok_or("missing home value")?;
        let mut history: Vec<u32> = serde_json::from_value(first["prompt_ids"].clone())?;
        let first_reply: Vec<u32> = serde_json::from_value(first["reply_ids"].clone())?;
        history.extend_from_slice(&first_reply);
        let actual: Vec<u32> = serde_json::from_value(row["prompt"].clone())?;
        let suffix = actual
            .strip_prefix(history.as_slice())
            .ok_or("modified first history")?;
        let expected_suffix = encoder.encode_user_prefix(current, true);
        if expected["id"] != id
            || row["role"] != "job"
            || first["user"] != expected["turns"][0]
            || second["user"] != expected["turns"][1]
            || first["stop"] != "eos"
            || first_reply.last() != Some(&1)
            || second["prompt_ids"] != row["prompt"]
            || expected_suffix.emitted_turns != 1
            || suffix != expected_suffix.tokens
        {
            return Err(format!("captured current user segment mismatch: {id}").into());
        }
        let mut span = home_tokens(&codec, suffix, current, value, history.len())
            .map_err(|error| format!("{id}: {error}"))?;
        span["id"] = json!(id);
        spans.push(span);
    }
    Ok(spans)
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [tokenizer, root, dispatch] = args.as_slice() else {
        return Err("usage: home-source-entry TOKENIZER CAPTURE planned|DISPATCH".into());
    };
    let spans = source_spans(tokenizer, Path::new(root), dispatch)?;
    serde_json::to_writer_pretty(io::stdout().lock(), &spans)?;
    println!();
    Ok(())
}
