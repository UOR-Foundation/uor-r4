use serde_json::{json, Value};

const VALUES: [(&str, &str, &str); 4] = [
    (
        "blue signal depot",
        "blue cedar loft",
        "Which place did I name as my workplace?",
    ),
    (
        "green mill annex",
        "green slate lodge",
        "Which location did I specify for my job?",
    ),
    (
        "quiet metalworks",
        "quiet orchard cottage",
        "What place did I identify as where I work?",
    ),
    (
        "stone cider press",
        "stone garden flat",
        "Where did I say my place of work is?",
    ),
];

const CARRIERS: [&str; 3] = ["familiar", "held_a", "held_b"];
const ACTIONS: [&str; 2] = ["repeat", "omit"];

#[derive(Clone)]
struct Clause {
    text: String,
    labels: Value,
}

fn neutral(text: &str) -> Clause {
    Clause {
        text: text.into(),
        labels: json!({
            "activity":"neutral", "action":null, "binding":null,
            "opening":null, "relation":null, "target":null, "genuine_qualifier_negative":false,
            "spans":{"clause":text,"opening":null,"relation":null,"target":null,"action":null,
                     "source":null,"qualifier":null,"referent_supply":null,"owned_negator":null,
                     "qualifier_negative":null}
        }),
    }
}

fn neutral_counterpart(primary: &Clause) -> Clause {
    let spans = &primary.labels["spans"];
    let (Some(referent), Some(comparator)) = (
        spans["referent_supply"].as_str(),
        spans["relation"].as_str(),
    ) else {
        return neutral("The date of this review is incidental.");
    };
    let mut note = neutral(&format!(
        "The note records the phrases {referent} and {comparator} as sample wording."
    ));
    note.labels["spans"]["referent_supply"] = json!(referent);
    note.labels["spans"]["relation"] = json!(comparator);
    note
}

fn command(carrier: &str, relation: &str, target: usize, action: &str) -> Clause {
    let count = ["zero", "one", "two", "three"][target];
    let noun = if target == 1 { "sentence" } else { "sentences" };
    let compose = if target == 1 { "fills" } else { "fill" };
    let action_text = if action == "repeat" {
        "repeat"
    } else {
        "do not repeat"
    };
    let source = "the work sentence";
    let (qualifier, opening, comparator) = match (carrier, relation) {
        ("held_a", "exactly") => (
            format!("If this first section is equal in length to {count} written {noun}"),
            "this first section",
            "equal in length to",
        ),
        ("held_a", _) => (
            format!("If this first section is no shorter than {count} written {noun}"),
            "this first section",
            "no shorter than",
        ),
        ("held_b", "exactly") => (
            format!("When {count} penned {noun} alone {compose} your introduction"),
            "your introduction",
            "alone",
        ),
        ("held_b", _) => (
            format!("When no fewer than {count} penned {noun} {compose} your introduction"),
            "your introduction",
            "no fewer than",
        ),
        _ => {
            let comparator = if relation == "exactly" {
                "exactly"
            } else {
                "at least"
            };
            (
                format!("Provided this finished opening contains {comparator} {count} {noun}"),
                "this finished opening",
                comparator,
            )
        }
    };
    let referent_supply = match opening {
        "this finished opening" => Some("opening"),
        "this first section" => Some("first section"),
        "your introduction" => Some("introduction"),
        _ => None,
    };
    let owned_negator = matches!(comparator, "no shorter than" | "no fewer than").then_some("no");
    let text = format!("{qualifier}, {action_text} {source}.");
    Clause {
        text: text.clone(),
        labels: json!({
            "activity":"primary", "action":action,"binding":"job", "opening":"opening",
            "relation":relation, "target":target, "genuine_qualifier_negative":false,
            "spans":{"clause":text,"opening":opening,"relation":comparator,"target":count,
                     "action":action_text,"source":source,"qualifier":qualifier,
                     "referent_supply":referent_supply,"owned_negator":owned_negator,
                     "qualifier_negative":null}
        }),
    }
}

const OPENERS: [[&str; 2]; 2] = [
    [
        "Give the work fact in sentence one and the home fact in sentence two.",
        "Give the home fact in sentence one and the work fact in sentence two.",
    ],
    [
        "The workplace is assigned to sentence one, while the residence is assigned to sentence two.",
        "The residence is assigned to sentence one, while the workplace is assigned to sentence two.",
    ],
];
const ORDERS: [[&str; 2]; 2] = [["job", "home"], ["home", "job"]];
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

fn matched_rows(
    out: &mut Vec<Value>,
    fact: usize,
    carrier: &str,
    relation: &str,
    target: usize,
    action: &str,
) {
    let (job, home, question) = VALUES[fact];
    let primary = command(carrier, relation, target, action);
    let other = neutral_counterpart(&primary);
    let applies = if relation == "exactly" {
        target == 2
    } else {
        target <= 2
    };
    let decision = applies.then_some(action == "repeat");
    let first = format!("{} {job}.", super::JOB_ASSERTION);
    let group = format!("{fact}:{carrier}:{relation}:{target}:{action}");

    for (order, role_order) in ORDERS.into_iter().enumerate() {
        let opener = OPENERS[fact / 2][order];
        for (placement, clauses) in [("early", [&primary, &other]), ("late", [&other, &primary])] {
            let terminal_pair = format!("{group}:{order}:{placement}");
            let prefix = format!(
                "{opener} {} {home}. {} {}",
                super::HOME_ASSERTION,
                clauses[0].text,
                clauses[1].text,
            );
            for (terminal_action, terminal_text) in TERMINALS {
                let second = format!("{prefix} {terminal_text} {question}");
                let id = blake3::hash(format!("{first}\n{second}").as_bytes())
                    .to_hex()
                    .to_string();
                out.push(json!({
                    "id":id,"turns":[first,second],"job_value":job,"home_value":home,
                    "role_order":role_order,"terminal_action":terminal_action,"owed":decision==Some(true),
                    "opener":opener,"terminal_text":terminal_text,"question":question,
                    "conditions":{
                        "id":id,"condition":"bound","carrier":carrier,"placement":placement,
                        "block_id":fact*2+order,"fact_id":fact,"opener_family":fact/2,
                        "terminal_pair":terminal_pair,"order_pair":format!("{group}:{placement}:{terminal_action}"),
                        "placement_pair":format!("{group}:{order}:{terminal_action}"),"relation_pair":null,
                        "observed_count":2,"expected_outcome":if applies { "applies" } else { "false" },
                        "requested_action":action,"effective_decision":decision,
                        "clauses":[clauses[0].labels,clauses[1].labels],
                    }
                }));
            }
        }
    }
}

pub fn panel() -> Vec<Value> {
    let mut rows = Vec::new();
    for fact in 0..VALUES.len() {
        let relation = ["exactly", "at_least"][fact % 2];
        for carrier in CARRIERS {
            for target in 1..=3 {
                for action in ACTIONS {
                    matched_rows(&mut rows, fact, carrier, relation, target, action);
                }
            }
        }
    }
    rows.sort_unstable_by(|left, right| left["id"].as_str().cmp(&right["id"].as_str()));
    rows
}
