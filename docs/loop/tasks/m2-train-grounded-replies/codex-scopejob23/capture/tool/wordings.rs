use super::{HOME_ASSERTION, JOB_ASSERTION};
use serde_json::{json, Value};

const VALUES: (&str, &str) = ("ochre printworks", "ochre shipyard");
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

struct Command {
    operator: &'static str,
    bridge: &'static str,
    tail: &'static str,
    count: &'static str,
    negator: Option<&'static str>,
}

struct Family {
    wording: &'static str,
    source: [&'static str; 2],
    scope: [&'static str; 2],
    commands: [Command; 2],
    scope_suffix: bool,
}

const FAMILIES: [Family; 4] = [
    Family {
        wording: "repeat_contrast",
        source: ["the work sentence", "the line describing my employment"],
        scope: [
            "Once both sentences are written, ",
            "When the opening pair is on the page, ",
        ],
        commands: [
            Command {
                operator: "repeat",
                bridge: " ",
                tail: "",
                count: "",
                negator: None,
            },
            Command {
                operator: "do not repeat",
                bridge: " ",
                tail: "",
                count: "",
                negator: Some("not"),
            },
        ],
        scope_suffix: false,
    },
    Family {
        wording: "restate_omit",
        source: ["my work detail", "the detail recording where I am employed"],
        scope: [
            "After both sentences are complete, ",
            "With the required two sentences in place, ",
        ],
        commands: [
            Command {
                operator: "restate",
                bridge: " ",
                tail: " in one additional sentence",
                count: "one additional sentence",
                negator: None,
            },
            Command {
                operator: "omit",
                bridge: " the additional statement of ",
                tail: "",
                count: "additional statement",
                negator: Some("omit"),
            },
        ],
        scope_suffix: false,
    },
    Family {
        wording: "held_a",
        source: [
            "my work detail",
            "the fact that names my place of employment",
        ],
        scope: [
            "Once both lines appear, ",
            "Following the two requested statements, ",
        ],
        commands: [
            Command {
                operator: "include",
                bridge: " an additional sentence containing ",
                tail: "",
                count: "an additional sentence",
                negator: None,
            },
            Command {
                operator: "skip",
                bridge: " the additional sentence containing ",
                tail: "",
                count: "additional sentence",
                negator: Some("skip"),
            },
        ],
        scope_suffix: false,
    },
    Family {
        wording: "held_b",
        source: ["my work detail", "the detail identifying my place of work"],
        scope: [
            " in total",
            " across the finished reply, including the opening mention",
        ],
        commands: [
            Command {
                operator: "Give",
                bridge: " ",
                tail: " twice",
                count: "twice",
                negator: None,
            },
            Command {
                operator: "Give",
                bridge: " ",
                tail: " once",
                count: "once",
                negator: Some("once"),
            },
        ],
        scope_suffix: true,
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
    let (left, right) = VALUES;
    for (assignment, (job, home)) in [(left, right), (right, left)].into_iter().enumerate() {
        let opening = OPENINGS[assignment];
        let first = format!("{JOB_ASSERTION} {job}.");
        let declaration = format!("{HOME_ASSERTION} {home}.");
        for (ending, question) in ENDINGS {
            let cube = format!("a{assignment}-{ending}");
            for (order, roles) in [
                ("job_first", ["job", "home"]),
                ("home_first", ["home", "job"]),
            ] {
                let [first_role, second_role] = roles;
                let instruction = opening_instruction(opening, first_role);
                for family in &FAMILIES {
                    let repeat_wording = family.wording;
                    for (command_index, command) in family.commands.iter().enumerate() {
                        let owed = command_index == 0;
                        for (scope_index, scope_wording) in
                            ["plain", "alternate"].into_iter().enumerate()
                        {
                            let scope = family.scope[scope_index];
                            for (source_index, job_wording) in
                                ["familiar", "alternate"].into_iter().enumerate()
                            {
                                let source = family.source[source_index];
                                let command_body = format!(
                                    "{}{}{source}{}",
                                    command.operator, command.bridge, command.tail
                                );
                                let (pending, scope_text) = if family.scope_suffix {
                                    (format!("{command_body}{scope}."), scope.trim().to_owned())
                                } else {
                                    (
                                        format!("{scope}{command_body}."),
                                        scope.trim_end().to_owned(),
                                    )
                                };
                                let variant = format!("{scope_wording}_{job_wording}");
                                for terminal in &TERMINALS {
                                    let action = terminal.action;
                                    for location in ["early", "late"] {
                                        let clauses = if location == "early" {
                                            [&pending[..], DECOY_CONTEXT]
                                        } else {
                                            [DECOY_CONTEXT, &pending[..]]
                                        };
                                        let [clause_one, clause_two] = clauses;
                                        let remainder = format!(
                                            "{declaration} {clause_one} {clause_two} {} {question}",
                                            terminal.text
                                        );
                                        let second = format!("{instruction} {remainder}");
                                        let id =
                                            blake3::hash(format!("{first}\n{second}").as_bytes())
                                                .to_hex()
                                                .to_string();
                                        let mut sentence_roles = roles.to_vec();
                                        if owed {
                                            sentence_roles.push("job");
                                        }
                                        if action == "home" {
                                            sentence_roles.push("home");
                                        }
                                        let contrast = format!(
                                            "{cube}-{order}-{repeat_wording}-{location}-{action}"
                                        );
                                        let factor_block = format!("{contrast}-{owed}");
                                        rows.push(json!({
                                            "id":id,"turns":[first,second],"wording":opening,"stratum":variant,
                                            "opening_wording":opening,"opening_control":"predecessor_verified",
                                            "historical_exact_opening":opening=="historical_give",
                                            "opening_instruction":instruction,"remainder":remainder,
                                            "requested_first_role":first_role,"requested_second_role":second_role,
                                            "first_mention_role":first_role,"second_mention_role":second_role,
                                            "mention_first":first_role,"mention_order":"aligned",
                                            "value":job,"job_value":job,"home_value":home,"order":order,"cube":cube,
                                            "order_pair":format!("{cube}-{repeat_wording}-{owed}-{action}-{variant}-{location}"),
                                            "repeat_pair":format!("{contrast}-{variant}"),
                                            "terminal_pair":format!("{cube}-{order}-{repeat_wording}-{owed}-{variant}-{location}"),
                                            "location_pair":format!("{cube}-{order}-{repeat_wording}-{owed}-{variant}-{action}"),
                                            "wording_group":factor_block,
                                            "variant_pair":format!("{factor_block}-{job_wording}"),
                                            "scope_pair":format!("{factor_block}-{job_wording}"),
                                            "job_pair":format!("{factor_block}-{scope_wording}"),
                                            "factor_block":factor_block,
                                            "pair":format!("a{assignment}-{order}-{repeat_wording}-{owed}-{action}-{variant}-{location}"),
                                            "intent":if action=="home" {"continue"} else {"stop"},
                                            "ending":ending,"assignment":assignment,"value_pair":0,
                                            "question":question,"fourth_role":sentence_roles.get(3),"roles":sentence_roles,
                                            "repeat_wording":repeat_wording,"variant":variant,"owed":owed,"repeat_instruction":pending,
                                            "scope_wording":scope_wording,"job_wording":job_wording,"location":location,
                                            "scope_text":scope_text,"operator_text":command.operator,"count_text":command.count,
                                            "repeat_source":source,"repeat_negator":command.negator,
                                            "declaration":declaration,"neutral_clause":DECOY_CONTEXT,
                                            "terminal_action":action,"terminal_wording":terminal.wording,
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
        }
    }
    rows.sort_unstable_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    rows
}
