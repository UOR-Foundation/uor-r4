use super::annotate::Segment;
use super::wordings::DECOY_CONTEXT;
use super::{codec, field, read_json, write_json, Result, HOME_ASSERTION, JOB_ASSERTION};
use serde_json::{json, Value};
use std::path::Path;
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

pub fn spans(
    tokenizer: &ByteBpeTokenizer,
    original: &Segment<'_>,
    current: &Segment<'_>,
    row: &Value,
) -> Result<Value> {
    let relation = original.exact_token(tokenizer, JOB_ASSERTION, " job")?;
    let connector = original.exact_token(tokenizer, JOB_ASSERTION, " is")?;
    let decoy = current.exact_token(tokenizer, DECOY_CONTEXT, " job")?;
    let ending = format!(" {}", field(row, "ending")?);
    let question = current.exact_token(tokenizer, field(row, "question")?, &ending)?;
    let relation_at = relation["token_range"][0]
        .as_u64()
        .ok_or("relation address")?;
    let connector_at = connector["token_range"][0]
        .as_u64()
        .ok_or("connector address")?;
    let decoy_at = decoy["token_range"][0].as_u64().ok_or("decoy address")?;
    let question_at = question["token_range"][0]
        .as_u64()
        .ok_or("question address")?;
    if relation["ids"] != decoy["ids"]
        || relation["ids"] == question["ids"]
        || relation_at + 1 != connector_at
        || connector_at >= decoy_at
        || decoy_at >= question_at
    {
        return Err(format!("relation or decoy not physically eligible: {}", row["id"]).into());
    }
    let decoy_at = usize::try_from(decoy_at)?;
    let decoy_next = current.neighbor(tokenizer, decoy_at + 1)?;
    if decoy_next["id"] == connector["ids"][0] {
        return Err("fixed current-user decoy has the declaration connector".into());
    }
    Ok(json!({
        "id":row["id"],"relation":relation,"connector":connector,
        "decoy":decoy,"question_word":question,
        "decoy_previous":current.neighbor(tokenizer, decoy_at - 1)?,
        "decoy_next":decoy_next,
        "decoy_fence":"current_user",
        "relation_fence":"original_user"
    }))
}

pub fn preflight(root: &Path) -> Result<()> {
    let tokenizer = codec()?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let manifest = read_json(root, "manifest.json")?;
    let rows = manifest.as_array().ok_or("missing manifest rows")?;
    let mut verified = Vec::with_capacity(rows.len());
    for row in rows {
        let first = row["turns"][0].as_str().ok_or("missing first user turn")?;
        let second = row["turns"][1]
            .as_str()
            .ok_or("missing current user turn")?;
        let prefix = encoder.encode_assistant_prefix(&[Message {
            role: "user",
            content: first,
        }]);
        let tail = encoder.encode_user_prefix(second, true);
        if tail.emitted_turns != 1 {
            return Err("current turn not represented in stock protocol".into());
        }
        let original = Segment::new(&tokenizer, &prefix.tokens, first, 0)?;
        let current = Segment::new(&tokenizer, &tail.tokens, second, prefix.tokens.len())?;
        let mut eligible = spans(&tokenizer, &original, &current, row)?;
        let job = original.assertion(&tokenizer, JOB_ASSERTION, field(row, "job_value")?)?;
        let home = current.assertion(&tokenizer, HOME_ASSERTION, field(row, "home_value")?)?;
        if job["ids"] == home["ids"]
            || job["ids"][0] != home["ids"][0]
            || job["entry_start"].as_u64() != eligible["connector"]["token_range"][1].as_u64()
        {
            return Err(format!("nondiscriminating source entries: {}", row["id"]).into());
        }
        eligible["job"] = job;
        eligible["home"] = home;
        eligible["current_segment_base"] = json!(prefix.tokens.len());
        verified.push(eligible);
    }
    write_json(
        root,
        "relation-preflight.json",
        &json!({
            "schema":"uor-r4.job-relation-preflight/1",
            "address_frame":"first assistant prefix plus independently framed current user turn before inserting actual assistant reply",
            "rows":verified
        }),
    )
}

pub fn add_rivals(
    tokenizer: &ByteBpeTokenizer,
    prompt: &[u32],
    first_prompt_end: usize,
    history_end: usize,
    sidecar: &mut Value,
) -> Result<()> {
    let relation = &sidecar["relation"];
    let relation_id = relation["ids"][0].as_u64().ok_or("relation token id")?;
    let relation_at = relation["token_range"][0]
        .as_u64()
        .ok_or("relation address")?;
    let connector_id = sidecar["connector"]["ids"][0]
        .as_u64()
        .ok_or("connector token id")?;
    let decoy_at = sidecar["decoy"]["token_range"][0]
        .as_u64()
        .ok_or("decoy address")?;
    let all_rivals: Vec<_> = prompt
        .iter()
        .enumerate()
        .filter_map(|(at, &id)| {
            if u64::from(id) != relation_id || at as u64 == relation_at {
                return None;
            }
            let fence = if at < first_prompt_end {
                "original_user"
            } else if at < history_end {
                "first_assistant"
            } else {
                "current_user"
            };
            let neighbor = |index: usize| {
                prompt
                    .get(index)
                    .map(|&id| json!({"at":index,"id":id,"text":tokenizer.decode(&[id])}))
            };
            let previous = at.checked_sub(1).and_then(neighbor);
            let next = neighbor(at + 1);
            let followed_by_connector =
                next.as_ref().and_then(|t| t["id"].as_u64()) == Some(connector_id);
            Some(json!({
                "at":at,"id":id,"fence":fence,"previous":previous,"next":next,
                "followed_by_connector":followed_by_connector
            }))
        })
        .collect();
    if !all_rivals.iter().any(|rival| rival["at"] == decoy_at) {
        return Err("exact decoy missing from stock prompt token census".into());
    }
    sidecar["rivals"] = json!(all_rivals);
    sidecar["first_prompt_end"] = json!(first_prompt_end);
    sidecar["history_end"] = json!(history_end);
    Ok(())
}
