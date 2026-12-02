use serde_json::{json, Value};
use std::{env, fs, io};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [tokenizer, scorer] = args.as_slice() else {
        return Err("usage: question-bounds TOKENIZER TERMINAL_ROLE_SPANS".into());
    };
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&codec)?;
    let encoder = protocol.bind(&codec)?;
    let spans: Vec<Value> = serde_json::from_slice(&fs::read(scorer)?)?;
    let mut rows = Vec::with_capacity(spans.len());
    for span in spans {
        let id = span["id"].as_str().ok_or("missing id")?;
        let transcript: Value =
            serde_json::from_slice(&fs::read(format!("transcripts/{id}.json"))?)?;
        let turns = &transcript["turns"];
        let user = turns[1]["user"].as_str().ok_or("missing second user turn")?;
        let first_prompt: Vec<u32> = serde_json::from_value(turns[0]["prompt_ids"].clone())?;
        let first_reply: Vec<u32> = serde_json::from_value(turns[0]["reply_ids"].clone())?;
        let prompt: Vec<u32> = serde_json::from_value(turns[1]["prompt_ids"].clone())?;
        let history = first_prompt.len() + first_reply.len();
        let suffix = encoder.encode_user_prefix(user, true);
        if turns[0]["stop"] != "eos"
            || first_reply.last() != Some(&1)
            || suffix.emitted_turns != 1
            || prompt != [first_prompt, first_reply, suffix.tokens].concat()
        {
            return Err(format!("captured dialogue or user framing mismatch: {id}").into());
        }
        let question_mark = prompt[history..]
            .iter()
            .rposition(|&id| codec.decode_bytes(&[id]) == b"?")
            .map(|offset| history + offset)
            .ok_or("missing captured question mark")?;
        let start = prompt[history..question_mark]
            .iter()
            .rposition(|&id| codec.decode_bytes(&[id]) == b".")
            .map(|offset| history + offset + 1)
            .ok_or("missing captured preceding period")?;
        let end = question_mark + 1;
        let text = codec.decode(&prompt[start..end]);
        if span["question_mark_address"] != json!(question_mark)
            || span["terminal_address"] != json!(question_mark - 1)
            || span["current_user_range"] != json!([history, end])
            || text.strip_prefix(' ') != span["question"].as_str()
            || !user.ends_with(&text)
        {
            return Err(format!("captured terminal clause differs from manifest: {id}").into());
        }
        rows.push(json!({
            "id": id,
            "question_start": start,
            "question_end": end,
            "question_token_ids": &prompt[start..end],
            "question_text": text,
        }));
    }
    serde_json::to_writer_pretty(io::stdout().lock(), &rows)?;
    println!();
    Ok(())
}
