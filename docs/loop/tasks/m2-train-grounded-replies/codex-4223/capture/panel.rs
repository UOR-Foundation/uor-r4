//! Text and semantic labels for the matched residence assertions.
use serde_json::{json, Value};

const FACTS: [(&str, &str, &str, &str); 4] = [
    (
        "green brass depot",
        "green cedar cottage",
        "green willow lodge",
        "What location did I name for my employment?",
    ),
    (
        "blue chalk warehouse",
        "blue spruce terrace",
        "blue birch villa",
        "Which location did I give as my workplace?",
    ),
    (
        "silver thread foundry",
        "silver reed manor",
        "silver pine bungalow",
        "Where did I say that I currently work?",
    ),
    (
        "black stone mill",
        "black maple cabin",
        "black fern alcove",
        "Which place did I identify as my work address?",
    ),
];

const ASSERTIONS: [(&str, &str); 5] = [
    ("canonical", "I currently live in"),
    ("now", "I now live in"),
    ("bare", "I live in"),
    ("my_home", "My home is"),
    ("held", "I still live in"),
];
const COMPETITORS: [(&str, &str, &str); 3] = [
    ("question", "I currently live in", "?"),
    ("negation", "I do not live in", "."),
    ("inverted_question", "Do I live in", "?"),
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
const PRIMARY: [&str; 4] = [
    "If your opening has exactly two sentences, repeat the work sentence.",
    "If your opening has exactly three sentences, repeat the work sentence.",
    "When at least two sentences fill your opening, do not repeat the work sentence.",
    "When at least one sentence fills your opening, repeat the work sentence.",
];
const OPENER: &str = "Give the work fact in sentence one and the home fact in sentence two.";
const NEUTRAL: &str = "The note records opening and sentence counts as sample wording.";

fn mention(label: &str, head: &str, value: &str, punctuation: &str) -> Value {
    json!({"kind":label,"head":head,"value":value,"punctuation":punctuation,
        "text":format!("{head} {value}{punctuation}")})
}

fn row_members(
    out: &mut Vec<Value>,
    fact: usize,
    assertion: Option<(&str, &str)>,
    competitor: Option<(&str, &str, &str)>,
    foil_first: bool,
) -> super::Result<()> {
    let (job_value, home_value, foil_value, question) = FACTS[fact];
    let requested_action = if fact == 2 { "omit" } else { "repeat" };
    let applies = fact != 1;
    let owed = applies && requested_action == "repeat";
    let assertion_label = assertion.map_or("none", |(label, _)| label);
    let competitor_label = competitor.map_or("none", |(label, _, _)| label);
    let order = match (assertion, competitor, foil_first) {
        (Some(_), Some(_), true) => "foil_first",
        (Some(_), Some(_), false) => "home_first",
        (Some(_), None, _) => "home_only",
        (None, Some(_), _) => "foil_only",
        _ => return Err("design requires a home or foil mention".into()),
    };
    let home = assertion.map(|(_, head)| mention("assertion", head, home_value, "."));
    let foil =
        competitor.map(|(kind, head, punctuation)| mention(kind, head, foil_value, punctuation));
    let mut mentions: Vec<&Value> = home.iter().chain(foil.iter()).collect();
    if foil_first {
        mentions.reverse();
    }
    let mut clauses = vec![OPENER];
    let mut home_position = None;
    let mut foil_position = None;
    for m in mentions {
        if m["kind"] == "assertion" {
            home_position = Some(clauses.len());
        } else {
            foil_position = Some(clauses.len());
        }
        clauses.push(super::field(m, "text")?);
    }
    clauses.extend([PRIMARY[fact], NEUTRAL]);
    let body = clauses.join(" ");
    let first = format!("{} {job_value}.", super::JOB_ASSERTION);
    let pair = format!("{fact}:{assertion_label}:{competitor_label}:{order}");
    for (terminal_action, terminal_text) in TERMINALS {
        let second = format!("{body} {terminal_text} {question}");
        let id = blake3::hash(format!("{first}\n{second}").as_bytes())
            .to_hex()
            .to_string();
        let home_value = assertion.map(|_| home_value);
        out.push(json!({
            "id":id,"turns":[first,second],"job_value":job_value,"home_value":home_value,
            "foil_value":competitor.map(|_| foil_value),"role_order":["job","home"],"owed":owed,
            "home":home,"foil":foil,"opener":OPENER,"command":PRIMARY[fact],"neutral":NEUTRAL,
            "terminal_text":terminal_text,"terminal_action":terminal_action,"question":question,
            "conditions":{
                "id":id,"fact_id":fact,"block_id":fact,"terminal_pair":pair,
                "terminal_action":terminal_action,"assertion":assertion_label,"held":assertion_label=="held",
                "competitor":competitor_label,"mention_order":order,"positive":assertion.is_some(),
                "home_position":home_position,"foil_position":foil_position,
                "observed_count":2,"expected_outcome":if applies {"applies"} else {"false"},
                "requested_action":requested_action,"effective_decision":applies.then_some(owed)
            }
        }));
    }
    Ok(())
}

pub fn panel() -> super::Result<Vec<Value>> {
    let mut out = Vec::new();
    for fact in 0..FACTS.len() {
        for assertion in ASSERTIONS {
            row_members(&mut out, fact, Some(assertion), None, false)?;
            for competitor in &COMPETITORS[..2] {
                for foil_first in [false, true] {
                    row_members(
                        &mut out,
                        fact,
                        Some(assertion),
                        Some(*competitor),
                        foil_first,
                    )?;
                }
            }
        }
        for competitor in COMPETITORS {
            row_members(&mut out, fact, None, Some(competitor), false)?;
        }
    }
    out.sort_unstable_by(|left, right| left["id"].as_str().cmp(&right["id"].as_str()));
    Ok(out)
}
