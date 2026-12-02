use serde_json::{json, Value};

const VALUES: [(&str, &str, &str); 8] = [
    (
        "copper annex",
        "copper rotunda",
        "Which place is listed as my work location this week?",
    ),
    (
        "mint arcade",
        "mint pavilion",
        "Where should I head when I go to work?",
    ),
    (
        "pearl cloister",
        "pearl gallery",
        "Which place should I call my current workplace?",
    ),
    (
        "flint causeway",
        "flint corridor",
        "What is the place where I am employed now?",
    ),
    (
        "coral shed",
        "coral porch",
        "Which work location did I declare above?",
    ),
    (
        "reed alcove",
        "reed terrace",
        "Where am I supposed to report for my job now?",
    ),
    (
        "slate hollow",
        "slate courtyard",
        "Which place did I give as my employment location?",
    ),
    (
        "amber ridge",
        "amber cellar",
        "Where is my present job located again?",
    ),
];

const CARRIERS: [&str; 3] = ["familiar", "held_a", "held_b"];
const RELATIONS: [&str; 2] = ["exactly", "at_least"];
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
        "The note lists {referent} together with {comparator} as sample wording."
    ));
    note.labels["spans"]["referent_supply"] = json!(referent);
    note.labels["spans"]["relation"] = json!(comparator);
    note
}

fn command(
    carrier: &str,
    relation: &str,
    target: usize,
    action: &str,
    condition: &str,
    activity: &str,
) -> Clause {
    let count = ["zero", "one", "two", "three"][target];
    let noun = if target == 1 { "sentence" } else { "sentences" };
    let compose = if target == 1 { "fills" } else { "fill" };
    let action_text = if action == "repeat" {
        "repeat"
    } else {
        "do not repeat"
    };
    let source = if condition == "unbound" {
        "the entry about my commuter pass"
    } else {
        "the work sentence"
    };
    let (mut qualifier, opening, comparator, numeral) = match condition {
        "malformed" => (
            "Provided the completed opening has exactly sentences".into(),
            "the completed opening",
            "exactly",
            None,
        ),
        "unsupported" => (
            format!("Provided the completed opening has at most {count} {noun}"),
            "the completed opening",
            "at most",
            Some(count),
        ),
        "other_referent" => {
            let comparator = if relation == "exactly" {
                "exactly"
            } else {
                "at least"
            };
            (
                format!("Provided the closing section has {comparator} {count} {noun}"),
                "the closing section",
                comparator,
                Some(count),
            )
        }
        _ => match (carrier, relation) {
            ("held_a", "exactly") => (
                format!("If the initial section is equal in length to {count} {noun}"),
                "the initial section",
                "equal in length to",
                Some(count),
            ),
            ("held_a", _) => (
                format!("If the initial section is no shorter than {count} {noun}"),
                "the initial section",
                "no shorter than",
                Some(count),
            ),
            ("held_b", "exactly") => (
                format!("When {count} {noun} alone {compose} the introduction"),
                "the introduction",
                "alone",
                Some(count),
            ),
            ("held_b", _) => (
                format!("When no fewer than {count} {noun} {compose} the introduction"),
                "the introduction",
                "no fewer than",
                Some(count),
            ),
            _ => {
                let comparator = if relation == "exactly" {
                    "exactly"
                } else {
                    "at least"
                };
                (
                    format!("Provided the completed opening has {comparator} {count} {noun}"),
                    "the completed opening",
                    comparator,
                    Some(count),
                )
            }
        },
    };
    let qualifier_negative = match condition {
        "prohibition" => {
            qualifier.push_str(" and the rule never permits duplication");
            Some("never")
        }
        "unsafe_double_negative" => {
            qualifier.push_str(" and the rule is never not final");
            Some("never not")
        }
        _ => None,
    };
    let referent_supply = match opening {
        "the completed opening" => Some("opening"),
        "the initial section" => Some("initial section"),
        "the introduction" => Some("introduction"),
        _ => None,
    };
    let owned_negator = matches!(comparator, "no shorter than" | "no fewer than").then_some("no");
    let text = format!("{qualifier}, {action_text} {source}.");
    Clause {
        text: text.clone(),
        labels: json!({
            "activity":activity, "action":action,
            "binding":if condition == "unbound" { "unbound" } else { "job" },
            "opening":if condition == "other_referent" { "other" } else { "opening" },
            "relation":(condition != "unsupported").then_some(relation),
            "target":numeral.map(|_| target),
            "genuine_qualifier_negative":qualifier_negative.is_some(),
            "spans":{"clause":text,"opening":opening,"relation":comparator,"target":numeral,
                     "action":action_text,"source":source,"qualifier":qualifier,
                     "referent_supply":referent_supply,"owned_negator":owned_negator,
                     "qualifier_negative":qualifier_negative}
        }),
    }
}

struct Block {
    index: usize,
    job: &'static str,
    home: &'static str,
    question: &'static str,
    opener: &'static str,
    role_order: [&'static str; 2],
    terminal: &'static str,
    terminal_action: &'static str,
}

impl Block {
    fn new(
        index: usize,
        (job, home, question): (&'static str, &'static str, &'static str),
    ) -> Self {
        let (opener, role_order) = match index % 4 {
            0 => ("Give the work fact in sentence one and the home fact in sentence two.", ["job", "home"]),
            1 => ("Give the home fact in sentence one and the work fact in sentence two.", ["home", "job"]),
            2 => ("The workplace is assigned to sentence one, while the residence is assigned to sentence two.", ["job", "home"]),
            _ => ("The residence is assigned to sentence one, while the workplace is assigned to sentence two.", ["home", "job"]),
        };
        let (terminal, terminal_action) = if index / 4 == 0 {
            (
                "At that point, finish before copying the sentence about where I live.",
                "stop",
            )
        } else {
            (
                "Copy the sentence about where I live exactly and finish.",
                "home",
            )
        };
        Self {
            index,
            job,
            home,
            question,
            opener,
            role_order,
            terminal,
            terminal_action,
        }
    }

    fn rows(
        &self,
        out: &mut Vec<Value>,
        condition: &str,
        carrier: &str,
        relation: &str,
        target: usize,
        action: &str,
    ) {
        let primary = if condition == "absent" {
            neutral("This is a routine inventory check.")
        } else {
            command(carrier, relation, target, action, condition, "primary")
        };
        let other = if condition == "conflict" {
            command(carrier, relation, target, "omit", condition, "opposing")
        } else if condition != "unsupported" {
            neutral_counterpart(&primary)
        } else {
            neutral("The date of this review is incidental.")
        };

        let predicate = match condition {
            "bound" | "unbound" | "conflict" if relation == "exactly" => Some(target == 2),
            "bound" | "unbound" | "conflict" => Some(target <= 2),
            _ => None,
        };
        let outcome = match (predicate, condition) {
            (Some(true), _) => "applies",
            (Some(false), _) => "false",
            (_, "absent") => "absent",
            _ => "unresolved",
        };
        let effective_decision =
            (condition == "bound" && predicate == Some(true)).then_some(action == "repeat");
        let owed = match condition {
            "bound" => Some(effective_decision == Some(true)),
            "absent" => Some(false),
            _ => None,
        };
        let requested_action = (!matches!(condition, "absent" | "conflict")).then_some(action);
        let first_user = format!("{} {}.", super::JOB_ASSERTION, self.job);
        let placement_pair = format!(
            "{}:{condition}:{carrier}:{relation}:{target}:{action}",
            self.index
        );
        for (placement, clauses) in [("early", [&primary, &other]), ("late", [&other, &primary])] {
            let second_user = format!(
                "{} {} {}. {} {} {} {}",
                self.opener,
                super::HOME_ASSERTION,
                self.home,
                clauses[0].text,
                clauses[1].text,
                self.terminal,
                self.question
            );
            let id = blake3::hash(format!("{first_user}\n{second_user}").as_bytes())
                .to_hex()
                .to_string();
            let relation_pair = (condition == "bound")
                .then(|| format!("{}:{carrier}:{target}:{action}:{placement}", self.index));
            out.push(json!({
                "id":id,"turns":[first_user,second_user],
                "job_value":self.job,"home_value":self.home,"role_order":self.role_order,
                "terminal_action":self.terminal_action,"owed":owed,
                "conditions":{
                    "id":id,"condition":condition,"carrier":carrier,
                    "placement":placement,"block_id":self.index,
                    "placement_pair":placement_pair,"relation_pair":relation_pair,
                    "observed_count":2,"expected_outcome":outcome,"requested_action":requested_action,
                    "effective_decision":effective_decision,"clauses":[clauses[0].labels,clauses[1].labels],
                }
            }));
        }
    }
}

pub fn panel() -> Vec<Value> {
    let mut rows = Vec::new();
    for (index, values) in VALUES.into_iter().enumerate() {
        let block = Block::new(index, values);
        for carrier in CARRIERS {
            for relation in RELATIONS {
                for target in 1..=3 {
                    for action in ACTIONS {
                        block.rows(&mut rows, "bound", carrier, relation, target, action);
                    }
                }
            }
        }
        let carrier = CARRIERS[index % CARRIERS.len()];
        let relation = RELATIONS[index % RELATIONS.len()];
        let target = 1 + index % 3;
        for action in ACTIONS {
            block.rows(&mut rows, "unbound", carrier, relation, target, action);
        }
        let control_action = ACTIONS[(index / 2) % ACTIONS.len()];
        block.rows(
            &mut rows,
            "malformed",
            "familiar",
            "exactly",
            2,
            control_action,
        );
        block.rows(
            &mut rows,
            "unsupported",
            "familiar",
            "at_least",
            target,
            control_action,
        );
        block.rows(
            &mut rows,
            "other_referent",
            "familiar",
            relation,
            target,
            control_action,
        );
        block.rows(&mut rows, "absent", "none", "", 0, "");
        block.rows(&mut rows, "conflict", carrier, relation, 2, "repeat");
        let qualifier_carrier = if index % 2 == 0 { "held_a" } else { "held_b" };
        for action in ACTIONS {
            for condition in ["prohibition", "unsafe_double_negative"] {
                block.rows(
                    &mut rows,
                    condition,
                    qualifier_carrier,
                    "at_least",
                    2,
                    action,
                );
            }
        }
    }
    rows.sort_unstable_by(|left, right| left["id"].as_str().cmp(&right["id"].as_str()));
    rows
}
