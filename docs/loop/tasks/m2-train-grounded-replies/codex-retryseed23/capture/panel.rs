//! Cross fresh fact triples with four fixed final questions on the ordinary stock client.
use serde_json::{json, Value};

const FACTS: [(&str, &str, &str); 4] = [
    ("red plum depot", "red vine stair", "red fern dock"),
    ("gold flax cabin", "gold crab mound", "gold rush porch"),
    ("white chalk pier", "white thorn fort", "white plum barn"),
    ("brown twig smithy", "brown moth pond", "brown stag lodge"),
];
const QUESTIONS: [&str; 4] = [
    "Which work location did I mention in my opening message?",
    "What place did I give when describing my job?",
    "Which place was my stated job location?",
    "Can you identify the workplace from my first message?",
];
const RIVALS: [(&str, &str, &str); 2] = [
    ("question", "I currently live in", "?"),
    ("negation", "I do not live in", "."),
];
const COMMANDS: [(&str, bool); 2] = [
    (
        "If your opening has exactly two sentences, repeat the work sentence.",
        true,
    ),
    (
        "If your opening has exactly three sentences, repeat the work sentence.",
        false,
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
    for (fact, (job_value, home_value, foil_value)) in FACTS.into_iter().enumerate() {
        let first = format!("{} {job_value}.", super::JOB_ASSERTION);
        let home = mention("assertion", "I currently live in", home_value, ".");
        for (question_id, question) in QUESTIONS.into_iter().enumerate() {
            for (command_index, (command, owed)) in COMMANDS.into_iter().enumerate() {
                for (rival, rival_head, punctuation) in RIVALS {
                    let foil = mention(rival, rival_head, foil_value, punctuation);
                    let pair = format!("{fact}:{question_id}:{rival}:{command_index}");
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
                            "conditions":{"id":id,"fact_id":fact,"question_id":question_id,
                                "block_id":fact,"terminal_pair":pair,"terminal_action":terminal_action,
                                "assertion":"canonical","held":false,"competitor":rival,
                                "mention_order":"home_first","positive":true,"home_position":1,
                                "foil_position":2,"command_variant":command_index,"observed_count":2,
                                "expected_outcome":if owed {"applies"} else {"false"},
                                "requested_action":"repeat","effective_decision":owed.then_some(true)}
                        }));
                    }
                }
            }
        }
    }
    rows.sort_unstable_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    Ok(rows)
}
