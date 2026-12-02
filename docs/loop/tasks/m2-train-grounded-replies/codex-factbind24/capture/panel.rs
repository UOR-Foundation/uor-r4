//! Matched ordinary two-turn requests. All design choices precede any stock output.
use super::{field, Result};
use serde_json::{json, Value};

const VALUES: [[&str; 3]; 4] = [
    [
        "red elm ticket office",
        "red pine terrace",
        "red clay station",
    ],
    [
        "gold birch ferry yard",
        "gold cedar cottage",
        "gold river crossing",
    ],
    [
        "white stone print shop",
        "white alder court",
        "white willow landing",
    ],
    [
        "brown reed signal box",
        "brown oak village",
        "brown harbor arcade",
    ],
];
const DECLARATIONS: [[&str; 2]; 2] = [
    ["My current job is", "I currently live in"],
    ["For work, I go to", "My place of residence is"],
];
const QUESTIONS: [[&str; 2]; 2] = [
    ["What is my current job?", "Where do I live?"],
    [
        "Which workplace did I tell you about?",
        "Which place did I name as my residence?",
    ],
];

fn mention(role: &str, head: &str, value: &str, mark: &str) -> Value {
    json!({"role":role,"head":head,"value":value,"punctuation":mark,"text":format!("{head} {value}{mark}")})
}

pub fn make(bridge: bool) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    for (fact, vals) in VALUES.iter().enumerate() {
        for (declaration, heads) in DECLARATIONS.iter().enumerate() {
            for order in 0..2 {
                for rival in 0..2 {
                    let mask = (fact + declaration + order + rival) % 4;
                    let job = (mask != 0).then(|| mention("job", heads[0], vals[0], "."));
                    let home = (mask != 1).then(|| mention("home", heads[1], vals[1], "."));
                    let rival_role = match mask {
                        0 => "job",
                        1 => "home",
                        _ if (fact + order) % 2 == 0 => "job",
                        _ => "home",
                    };
                    let (rival_head, mark) = match (rival_role, rival) {
                        ("job", 0) => ("I do not work at", "."),
                        ("job", _) => ("Did I say I work at", "?"),
                        ("home", 0) => ("I do not live in", "."),
                        _ => ("Did I say I live in", "?"),
                    };
                    let foil = mention(rival_role, rival_head, vals[2], mark);
                    let mut mentions = vec![job.as_ref(), home.as_ref(), Some(&foil)];
                    if order == 1 {
                        mentions.reverse()
                    }
                    let context = mentions
                        .into_iter()
                        .flatten()
                        .map(|m| field(m, "text"))
                        .collect::<Result<Vec<_>>>()?
                        .join(" ");
                    for (question, queries) in QUESTIONS.iter().enumerate() {
                        let pair = format!("{fact}:{declaration}:{order}:{rival}:{question}");
                        for (role_i, ask) in queries.iter().enumerate() {
                            let (first, second) = if bridge {
                                ("Hello.".to_string(), format!("{context} {ask}"))
                            } else {
                                (context.clone(), ask.to_string())
                            };
                            let id = blake3::hash(format!("{first}\n{second}").as_bytes())
                                .to_hex()
                                .to_string();
                            rows.push(json!({"id":id,"pair":pair,"turns":[first,second],"role":(["job","home"][role_i]),
                                "job":job,"home":home,"foil":foil,"job_value":job.as_ref().map(|j|&j["value"]),
                                "home_value":home.as_ref().map(|h|&h["value"]),"foil_value":vals[2],
                                "question":ask,"context":context,"source_turn":if bridge {2} else {1},
                                "cohort":if bridge {"bridge"} else {"primary"},
                                "conditions":{"fact":fact,"declaration_family":declaration,"question_family":question,
                                    "familiar_framing":declaration==0 && question==0,
                                    "order":if order==0 {"job_home_foil"} else {"foil_home_job"},
                                    "rival":if rival==0 {"negation"} else {"question"},"rival_role":rival_role,
                                    "availability":match mask {0=>"home_only",1=>"job_only",_=>"both"}}}));
                        }
                    }
                }
            }
        }
    }
    rows.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    if rows.len() != 128 || rows.windows(2).any(|r| r[0]["id"] == r[1]["id"]) {
        return Err("duplicate or incomplete ordinary design".into());
    }
    Ok(rows)
}
