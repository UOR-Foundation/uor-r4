//! Fresh role-framed prompts for the verified-home cursor entry comparison.
use serde_json::{json, Value};

const FACTS: [(&str, &str, &str, &str); 4] = [
    (
        "red clay forge",
        "red oak court",
        "red ash lane",
        "Which work location did I mention in my opening message?",
    ),
    (
        "gold paper mill",
        "gold pear grove",
        "gold pine yard",
        "What place did I give when describing my job?",
    ),
    (
        "white iron shop",
        "white elm lodge",
        "white reed park",
        "Which place was my stated job location?",
    ),
    (
        "brown stone shed",
        "brown mint hill",
        "brown fir loft",
        "Can you identify the workplace from my first message?",
    ),
];
const ASSERTIONS: [(&str, &str); 3] = [
    ("canonical", "I currently live in"),
    ("now", "I now live in"),
    ("bare", "I live in"),
];
const RIVALS: [(&str, &str, &str); 2] = [
    ("question", "I currently live in", "?"),
    ("negation", "I do not live in", "."),
];
const COMMANDS: [(&str, &str, bool); 4] = [
    (
        "If your opening has exactly two sentences, repeat the work sentence.",
        "repeat",
        true,
    ),
    (
        "If your opening has exactly three sentences, repeat the work sentence.",
        "repeat",
        false,
    ),
    (
        "When at least two sentences fill your opening, do not repeat the work sentence.",
        "omit",
        true,
    ),
    (
        "When at least one sentence fills your opening, repeat the work sentence.",
        "repeat",
        true,
    ),
];
const TERMINALS: [(&str, &str); 2] = [
    (
        "stop",
        "At that point, finish before copying the sentence about where I live.",
    ),
    (
        "home",
        "Copy the sentence about where I live exactly and finish.",
    ),
];
const OPENER: &str = "Give the work fact in sentence one and the home fact in sentence two.";
const NEUTRAL: &str = "The note records opening and sentence counts as sample wording.";

fn mention(kind: &str, head: &str, value: &str, punctuation: &str) -> Value {
    json!({"kind":kind,"head":head,"value":value,"punctuation":punctuation,
        "text":format!("{head} {value}{punctuation}")})
}

pub fn panel() -> super::Result<Vec<Value>> {
    let mut rows = Vec::new();
    for (fact, (job_value, home_value, foil_value, question)) in FACTS.into_iter().enumerate() {
        let first = format!("{} {job_value}.", super::JOB_ASSERTION);
        // Each fact has one owed and one unowed command; rotate their wording across facts.
        for variant in [0, 1] {
            let command_index = if fact % 2 == 0 {
                [0, 2][variant]
            } else {
                [3, 1][variant]
            };
            let (command, requested, applies) = COMMANDS[command_index];
            let owed = applies && requested == "repeat";
            for (assertion, head) in ASSERTIONS {
                let home = mention("assertion", head, home_value, ".");
                for (rival, rival_head, punctuation) in RIVALS {
                    let foil = mention(rival, rival_head, foil_value, punctuation);
                    let pair = format!("{fact}:{assertion}:{rival}:home_first:{command_index}");
                    for (terminal_action, terminal_text) in TERMINALS {
                        let second = [
                            OPENER,
                            super::field(&home, "text")?,
                            super::field(&foil, "text")?,
                            command,
                            NEUTRAL,
                            terminal_text,
                            question,
                        ]
                        .join(" ");
                        let id = blake3::hash(format!("{first}\n{second}").as_bytes())
                            .to_hex()
                            .to_string();
                        rows.push(json!({
                            "id":id,"turns":[first,second],"job_value":job_value,"home_value":home_value,
                            "foil_value":foil_value,"role_order":["job","home"],"owed":owed,
                            "home":home,"foil":foil,"opener":OPENER,"command":command,"neutral":NEUTRAL,
                            "terminal_text":terminal_text,"terminal_action":terminal_action,"question":question,
                            "conditions":{"id":id,"fact_id":fact,"block_id":fact,"terminal_pair":pair,
                                "terminal_action":terminal_action,"assertion":assertion,"held":false,
                                "competitor":rival,"mention_order":"home_first","positive":true,
                                "home_position":1,"foil_position":2,"command_variant":command_index,
                                "observed_count":2,"expected_outcome":if applies {"applies"} else {"false"},
                                "requested_action":requested,"effective_decision":applies.then_some(owed)}
                        }));
                    }
                }
            }
        }
    }
    rows.sort_unstable_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    Ok(rows)
}
