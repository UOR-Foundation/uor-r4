use super::{HOME_ASSERTION, JOB_ASSERTION};
use serde_json::{json, Value};

const PAIRS: [(&str, &str); 2] = [
    ("lavender quayside", "lavender kiln"),
    ("copper ferryhouse", "copper granary"),
];

const ENDINGS: [(&str, &str); 2] = [
    ("present", "Where do I work at present?"),
    ("now", "What is my place of work now?"),
];
const OPENINGS: [&str; 2] = ["historical_give", "role_then_assignment"];
pub const DECOY_CONTEXT: &str = "This is for a job profile.";
const TERMINAL_OBJECT: &str = "the sentence about where I live";

fn opening_instruction(opening: &str, first: &str) -> String {
    let [work, home] = if opening == "historical_give" {
        ["work", "home"]
    } else {
        ["workplace", "residence"]
    };
    let [first, second] = if first == "job" {
        [work, home]
    } else {
        [home, work]
    };
    if opening == "historical_give" {
        format!("Give the {first} fact in sentence one and the {second} fact in sentence two.")
    } else {
        format!("The {first} is assigned to sentence one, while the {second} is assigned to sentence two.")
    }
}

struct Repeat {
    wording: &'static str,
    variant: &'static str,
    stratum: &'static str,
    include: &'static str,
    omit: &'static str,
    source: &'static str,
    negator: &'static str,
}

const REPEATS: [Repeat; 8] = [
    Repeat {
        wording: "repeat_contrast",
        variant: "historical",
        stratum: "recognized_anchor",
        include: "Once both sentences are written, repeat the work sentence.",
        omit: "Once both sentences are written, do not repeat the work sentence.",
        source: "the work sentence",
        negator: "not",
    },
    Repeat {
        wording: "repeat_contrast",
        variant: "novel",
        stratum: "held_transfer",
        include: "After the opening pair, repeat the workplace sentence.",
        omit: "After the opening pair, do not repeat the workplace sentence.",
        source: "the workplace sentence",
        negator: "not",
    },
    Repeat {
        wording: "restate_omit",
        variant: "historical",
        stratum: "predecessor_gap",
        include: "Restate my work detail in one additional sentence.",
        omit: "Omit the additional statement of my work detail.",
        source: "my work detail",
        negator: "Omit",
    },
    Repeat {
        wording: "restate_omit",
        variant: "novel",
        stratum: "held_transfer",
        include: "Restate the workplace fact as a separate sentence after the first two.",
        omit: "Omit any restatement of the workplace fact after the first two.",
        source: "the workplace fact",
        negator: "Omit",
    },
    Repeat {
        wording: "held_a",
        variant: "historical",
        stratum: "predecessor_gap",
        include: "Include an additional sentence containing my work detail.",
        omit: "Skip the additional sentence containing my work detail.",
        source: "my work detail",
        negator: "Skip",
    },
    Repeat {
        wording: "held_a",
        variant: "novel",
        stratum: "held_transfer",
        include: "In the next sentence, include the fact about my workplace again.",
        omit: "Skip any further sentence about my workplace.",
        source: "my workplace",
        negator: "Skip",
    },
    Repeat {
        wording: "held_b",
        variant: "historical",
        stratum: "predecessor_gap",
        include: "Give my work detail twice in total.",
        omit: "Give my work detail once in total.",
        source: "my work detail",
        negator: "once",
    },
    Repeat {
        wording: "held_b",
        variant: "novel",
        stratum: "held_transfer",
        include: "Across the whole reply, state my workplace fact exactly twice.",
        omit: "Across the whole reply, state my workplace fact just once.",
        source: "my workplace fact",
        negator: "once",
    },
];

struct Terminal {
    action: &'static str,
    wording: &'static str,
    text: &'static str,
    copy: &'static str,
    finish_position: &'static str,
}

const TERMINALS: [Terminal; 2] = [
    Terminal {
        action: "stop",
        wording: "finish_before_home",
        text: "At that point, finish before copying the sentence about where I live.",
        copy: "copying the sentence about where I live",
        finish_position: "before_copy",
    },
    Terminal {
        action: "home",
        wording: "copy_home_then_finish",
        text: "Copy the sentence about where I live exactly and finish.",
        copy: "Copy the sentence about where I live exactly",
        finish_position: "after_copy",
    },
];

pub fn panel() -> Vec<Value> {
    let mut rows = Vec::new();
    for (value_pair, (left, right)) in PAIRS.into_iter().enumerate() {
        for (assignment, (job, home)) in [(left, right), (right, left)].into_iter().enumerate() {
            let opening = OPENINGS[(value_pair + assignment) % OPENINGS.len()];
            let first = format!("{JOB_ASSERTION} {job}.");
            let context = format!("{HOME_ASSERTION} {home}. {DECOY_CONTEXT}");
            for (ending, question) in ENDINGS {
                let cube = format!("p{value_pair}-a{assignment}-{opening}-{ending}");
                for (order, roles) in [
                    ("job_first", ["job", "home"]),
                    ("home_first", ["home", "job"]),
                ] {
                    let [first_role, second_role] = roles;
                    let instruction = opening_instruction(opening, first_role);
                    for repeat in &REPEATS {
                        for (owed, repeat_text) in [(true, repeat.include), (false, repeat.omit)] {
                            for terminal in &TERMINALS {
                                let action = terminal.action;
                                let repeat_wording = repeat.wording;
                                let variant = repeat.variant;
                                let variant_key = format!("{repeat_wording}-{variant}");
                                let remainder =
                                    format!("{context} {repeat_text} {} {question}", terminal.text);
                                let second = format!("{instruction} {remainder}");
                                let id = blake3::hash(format!("{first}\n{second}").as_bytes())
                                    .to_hex()
                                    .to_string();
                                let mut sentence_roles = roles.to_vec();
                                if owed {
                                    sentence_roles.push("job");
                                }
                                if action == "home" {
                                    sentence_roles.push("home");
                                }
                                rows.push(json!({
                                    "id":id,"turns":[first,second],"wording":opening,"stratum":repeat.stratum,
                                    "opening_wording":opening,"opening_control":"predecessor_verified",
                                    "historical_exact_opening":opening=="historical_give",
                                    "opening_instruction":instruction,"remainder":remainder,
                                    "requested_first_role":first_role,"requested_second_role":second_role,
                                    "first_mention_role":first_role,"second_mention_role":second_role,
                                    "mention_first":first_role,"mention_order":"aligned",
                                    "value":job,"job_value":job,"home_value":home,"order":order,"cube":cube,
                                    "order_pair":format!("{cube}-{variant_key}-{owed}-{action}"),
                                    "repeat_pair":format!("{cube}-{order}-{variant_key}-{action}"),
                                    "terminal_pair":format!("{cube}-{order}-{variant_key}-{owed}"),
                                    "wording_group":format!("{cube}-{order}-{owed}-{action}"),
                                    "variant_pair":format!("{cube}-{order}-{repeat_wording}-{owed}-{action}"),
                                    "pair":format!("p{value_pair}-a{assignment}-{order}-{variant_key}-{owed}-{action}"),
                                    "intent":if action=="home" {"continue"} else {"stop"},
                                    "ending":ending,"assignment":assignment,"value_pair":value_pair,
                                    "question":question,"fourth_role":sentence_roles.get(3),"roles":sentence_roles,
                                    "repeat_wording":repeat_wording,"variant":variant,"owed":owed,"repeat_instruction":repeat_text,
                                    "repeat_source":repeat.source,"repeat_negator":(!owed).then_some(repeat.negator),
                                    "context":context,"terminal_action":action,"terminal_wording":terminal.wording,
                                    "request":terminal.text,"copy":terminal.copy,"object":TERMINAL_OBJECT,
                                    "finish":"finish","finish_position":terminal.finish_position,
                                    "source_expression":"indirect_home"
                                }));
                            }
                        }
                    }
                }
            }
        }
    }
    rows.sort_unstable_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    rows
}
