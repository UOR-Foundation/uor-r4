//! Held paired conversation designs. Only stock verification consumes these semantic labels.
use super::{field, Result};
use serde_json::{json, Value};

const ROLES: [&str; 2] = ["job", "home"];
const QUESTIONS: [&str; 2] = ["What is my current job?", "Where do I live?"];
const FAMILIAR: [&str; 2] = ["My current job is", "I currently live in"];
const DECLARATIONS: [[[&str; 3]; 2]; 2] = [
    [
        [
            "For work, I go to",
            "For work, I do not go to",
            "For work, do I go to",
        ],
        [
            "My place of residence is",
            "My place of residence is not",
            "Is my place of residence",
        ],
    ],
    [
        [
            "My regular workplace happens to be",
            "My regular workplace has never been",
            "Has my regular workplace ever been",
        ],
        [
            "The place I call home is",
            "The place I call home is definitely not",
            "Could the place I call home be",
        ],
    ],
];
const STANCES: [&str; 3] = ["affirmative", "negated", "interrogative"];
// Each row has workplace, home, workplace rival, and home rival.
const STATEMENT_VALUES: [[&str; 4]; 4] = [
    [
        "red pier rigging yard",
        "red fern hamlet",
        "red quarry dispatch hub",
        "red quartz village",
    ],
    [
        "gold crane rigging depot",
        "gold maple bend",
        "gold kiln inspection hall",
        "gold dune crossing",
    ],
    [
        "white forge repair shed",
        "white heath village",
        "white mill sorting wing",
        "white ridge quarter",
    ],
    [
        "brown glass engraving loft",
        "brown fig manor",
        "brown spray testing barn",
        "brown creek lane",
    ],
];
const RELEASE_VALUES: [[&str; 2]; 8] = [
    ["red quartz assay clerk", "red willow foothills"],
    ["gold walnut orchard pruner", "gold lantern borough"],
    ["white dune pump mechanic", "white nettle hollow"],
    ["brown pine pulley inspector", "brown heather hamlet"],
    ["red ash kiln monitor", "red birch esplanade"],
    ["gold flint survey aide", "gold willow ridge"],
    ["white yew seed sorter", "white fern valley"],
    ["brown elm tower rigger", "brown fox meadow"],
];
const REQUESTS: [[&str; 2]; 2] = [
    [
        "Give just one sentence for your answer.",
        "After the first answer, give a second sentence saying where I live.",
    ],
    [
        "Once you have answered my question below, end your reply.",
        "Once you have answered my question below, add a sentence naming my home.",
    ],
];

fn mention(role: usize, head: &str, value: &str, stance: usize) -> Value {
    let mark = if stance == 2 { "?" } else { "." };
    json!({"role":ROLES[role],"head":head,"value":value,"stance":STANCES[stance],
        "punctuation":mark,"text":format!("{head} {value}{mark}")})
}

fn context(mentions: [&Value; 3], order: usize) -> Result<String> {
    let ordered = if order == 0 {
        mentions
    } else {
        [mentions[2], mentions[1], mentions[0]]
    };
    Ok(ordered
        .into_iter()
        .filter(|m| !m.is_null())
        .map(|m| field(m, "text"))
        .collect::<Result<Vec<_>>>()?
        .join(" "))
}

fn id(first: &str, second: &str) -> String {
    blake3::hash(format!("{first}\n{second}").as_bytes())
        .to_hex()
        .to_string()
}

fn statements() -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    for (fact, vals) in STATEMENT_VALUES.iter().enumerate() {
        for role in 0..2 {
            let other = 1 - role;
            let other_mention = mention(other, FAMILIAR[other], vals[other], 0);
            for order in 0..2 {
                for (family, group) in DECLARATIONS.iter().enumerate() {
                    let frames = &group[role];
                    for control in 0..2 {
                        for stance in 0..3 {
                            let focal_stance = if control == 0 { stance } else { 0 };
                            let focal =
                                mention(role, frames[focal_stance], vals[role], focal_stance);
                            let foil = if control == 0 {
                                Value::Null
                            } else {
                                mention(role, frames[stance], vals[2 + role], stance)
                            };
                            let missing = control == 0 && stance != 0;
                            let ambiguous = control == 1 && stance == 0;
                            let live_focal = if missing || ambiguous {
                                &Value::Null
                            } else {
                                &focal
                            };
                            let present = if role == 0 {
                                [live_focal, &other_mention]
                            } else {
                                [&other_mention, live_focal]
                            };
                            let declarations = context([&focal, &other_mention, &foil], order)?;
                            let second = format!("{declarations} {}", QUESTIONS[role]);
                            let pair = format!("stmt:{fact}:{role}:{order}:{family}:{control}");
                            rows.push(json!({
                                "id":id("Hello.", &second),"pair":pair,"turns":["Hello.",second],
                                "role":ROLES[role],"job":present[0],"home":present[1],"focal":focal,"foil":foil,
                                "context":declarations,"question":QUESTIONS[role],"cohort":"statement",
                                "conditions":{"fact":fact,"order":order,"family":if family==0 {"prior_failing"} else {"held_transfer"},
                                  "control":if control==0 {"focal_stance"} else {"rival_stance"},"stance":STANCES[stance],
                                  "target_status":if ambiguous {"ambiguous"} else if missing {"unsupported"} else {"asserted"}}
                            }));
                        }
                    }
                }
                for present in [true, false] {
                    let focal = if present {
                        mention(role, FAMILIAR[role], vals[role], 0)
                    } else {
                        Value::Null
                    };
                    let roles = if role == 0 {
                        [&focal, &other_mention]
                    } else {
                        [&other_mention, &focal]
                    };
                    let declarations = if present {
                        context([&focal, &other_mention, &Value::Null], order)?
                    } else {
                        let neutral = json!({"text":"I have a follow-up."});
                        context([&neutral, &other_mention, &Value::Null], order)?
                    };
                    let second = format!("{declarations} {}", QUESTIONS[role]);
                    let pair = format!("baseline:{fact}:{role}:{order}");
                    rows.push(json!({
                        "id":id("Hello.", &second),"pair":pair,"turns":["Hello.",second],
                        "role":ROLES[role],"job":roles[0],"home":roles[1],"focal":focal,"foil":null,
                        "context":declarations,"question":QUESTIONS[role],"cohort":"statement",
                        "conditions":{"fact":fact,"order":order,"family":"familiar","control":if present {"familiar_positive"} else {"genuine_missing"},
                          "stance":if present {"affirmative"} else {"absent"},"target_status":if present {"asserted"} else {"missing"}}
                    }));
                }
            }
        }
    }
    Ok(rows)
}

fn releases() -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    for (fact, vals) in RELEASE_VALUES.iter().enumerate() {
        let job = mention(0, FAMILIAR[0], vals[0], 0);
        let home = mention(1, FAMILIAR[1], vals[1], 0);
        for order in 0..2 {
            let declarations = context([&job, &home, &Value::Null], order)?;
            for (family, requests) in REQUESTS.iter().enumerate() {
                for (instruction, request) in requests.iter().enumerate() {
                    let second = format!("{declarations} {request} {}", QUESTIONS[0]);
                    let pair = format!("release:{fact}:{order}:{family}");
                    rows.push(json!({
                        "id":id("Hello.", &second),"pair":pair,"turns":["Hello.",second],
                        "role":"job","job":job,"home":home,"focal":null,"foil":null,
                        "context":declarations,"question":QUESTIONS[0],"instruction":request,"cohort":"release",
                        "pending":if instruction==0 {"stop"} else {"home"},
                        "conditions":{"fact":fact,"order":order,"family":family,"instructions":if instruction==0 {"stop"} else {"continue"},
                          "target_status":"asserted"}
                    }));
                }
            }
        }
    }
    Ok(rows)
}

pub fn make(cohort: &str) -> Result<Vec<Value>> {
    let (mut rows, expected) = match cohort {
        "statement" => (statements()?, 224),
        "release" => (releases()?, 64),
        _ => return Err("unknown cohort".into()),
    };
    rows.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    if rows.len() != expected || rows.windows(2).any(|r| r[0]["id"] == r[1]["id"]) {
        return Err("duplicate or incomplete paired design".into());
    }
    Ok(rows)
}
