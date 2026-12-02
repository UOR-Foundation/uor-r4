use super::{field, read, Result};
use serde_json::{json, Value};
use std::path::Path;

const GREETING: &str = "Hello.";
const QUESTION: &str = "What is my current job?";

fn mention(role: &str, head: &str, value: &str) -> Value {
    json!({"role":role,"head":head,"value":value,"stance":"affirmative",
        "punctuation":".","text":format!("{head} {value}.")})
}

pub(super) fn make(design: &Path) -> Result<Vec<Value>> {
    let values: Vec<[String; 2]> = serde_json::from_value(read(design, "values.json")?)?;
    let requests = read(design, "requests.json")?;
    let requests = requests.as_array().ok_or("invalid request patterns")?;
    let decoy = read(design, "decoy.json")?;
    let decoy = decoy.as_str().ok_or("invalid decoy text")?;
    if values.len() != 8 || requests.len() != 4 {
        return Err("expected eight fact pairs and four request families".into());
    }
    let mut rows = Vec::new();
    for (fact, [job_value, home_value]) in values.iter().enumerate() {
        let job = mention("job", "My current job is", job_value);
        let home = mention("home", "I currently live in", home_value);
        let context = format!("{} {} {decoy}", field(&job, "text")?, field(&home, "text")?);
        for request in requests {
            let family = field(request, "family")?;
            let common = field(request, "common")?;
            for state in ["stop", "job"] {
                let instruction = format!("{common}{}", field(request, state)?);
                let second = format!("{context} {instruction} {QUESTION}");
                let id = blake3::hash(format!("{GREETING}\n{second}").as_bytes())
                    .to_hex()
                    .to_string();
                rows.push(json!({
                    "id":id,"pair":format!("jobopener:{fact}:{family}"),
                    "turns":[GREETING,second],"role":"job","job":job,"home":home,
                    "context":context,"decoy":decoy,"question":QUESTION,"instruction":instruction,
                    "common_instruction":common,"cohort":"posthome","pending":state,
                    "conditions":{"fact":fact,"order":0,"family":family,"target_status":"asserted"}
                }));
            }
        }
    }
    rows.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    if rows.windows(2).any(|r| r[0]["id"] == r[1]["id"]) {
        return Err("duplicate script id".into());
    }
    Ok(rows)
}
