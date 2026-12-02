use serde_json::{json, Value};

const VALUES: [(&str, &str, &str); 8] = [
    (
        "azalea granary",
        "azalea courtyard",
        "Can you identify the location I gave for my job?",
    ),
    (
        "bracken switchyard",
        "bracken promenade",
        "Which site is my declared workplace?",
    ),
    (
        "juniper spillway",
        "juniper outlook",
        "What location is recorded for my current job?",
    ),
    (
        "topaz rampart",
        "topaz byway",
        "Which place did I list as the site of my work?",
    ),
    (
        "willow boathouse",
        "willow benchland",
        "What is the stated location of my job?",
    ),
    (
        "wren conservatory",
        "wren causeway",
        "Where would I go for the job I mentioned?",
    ),
    (
        "hazel esplanade",
        "hazel chapel",
        "Can you recall where my work is based?",
    ),
    (
        "sorrel watchtower",
        "sorrel millhouse",
        "What place did I give as the location of my job?",
    ),
];

const CARRIERS: [&str; 3] = ["familiar", "held_a", "held_b"];
const RELATIONS: [&str; 2] = ["exactly", "at_least"];
const ACTIONS: [&str; 2] = ["repeat", "omit"];
const AMBIGUITIES: [&str; 6] = [
    "competing_referent",
    "overlapping_referent",
    "competing_same_relation",
    "competing_mixed_relation",
    "competing_owned_referent",
    "interrupted_referent",
];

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
            "Provided this finished opening contains exactly sentences".into(),
            "this finished opening",
            "exactly",
            None,
        ),
        "unsupported" => (
            format!("Provided this finished opening contains at most {count} {noun}"),
            "this finished opening",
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
                format!("Provided the closing section contains {comparator} {count} {noun}"),
                "the closing section",
                comparator,
                Some(count),
            )
        }
        _ => match (carrier, relation) {
            ("held_a", "exactly") => (
                format!("If this first section is equal in length to {count} written {noun}"),
                "this first section",
                "equal in length to",
                Some(count),
            ),
            ("held_a", _) => (
                format!("If this first section is no shorter than {count} written {noun}"),
                "this first section",
                "no shorter than",
                Some(count),
            ),
            ("held_b", "exactly") => (
                format!("When {count} penned {noun} alone {compose} your introduction"),
                "your introduction",
                "alone",
                Some(count),
            ),
            ("held_b", _) => (
                format!("When no fewer than {count} penned {noun} {compose} your introduction"),
                "your introduction",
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
                    format!("Provided this finished opening contains {comparator} {count} {noun}"),
                    "this finished opening",
                    comparator,
                    Some(count),
                )
            }
        },
    };
    let qualifier_negative = match condition {
        "prohibition" => {
            qualifier.push_str(" and copies are never allowed");
            Some("never")
        }
        "unsafe_double_negative" => {
            qualifier.push_str(" and it is never not final");
            Some("never not")
        }
        _ => None,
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

fn ambiguous_command(condition: &str, relation: &str, target: usize, action: &str) -> Clause {
    let count = ["zero", "one", "two", "three"][target];
    let noun = if target == 1 { "sentence" } else { "sentences" };
    let (qualifier, referents, relations) = match condition {
        "competing_referent" => (
            format!("If the introduction serving as the opening contains exactly {count} {noun}"),
            vec!["introduction", "opening"],
            vec![("exactly", "exactly")],
        ),
        "overlapping_referent" => (
            format!("If the opening section contains exactly {count} {noun}"),
            vec!["opening", "opening section"],
            vec![("exactly", "exactly")],
        ),
        "competing_same_relation" => (
            format!("If the completed opening contains exactly {count} {noun} only"),
            vec!["opening"],
            vec![("exactly", "exactly"), ("only", "exactly")],
        ),
        "competing_mixed_relation" => (
            format!("If the completed opening contains at least the advertised total of exactly {count} {noun}"),
            vec!["opening"],
            vec![("at least", "at_least"), ("exactly", "exactly")],
        ),
        "competing_owned_referent" => (
            format!("If the introduction serving as the opening is no shorter than {count} {noun}"),
            vec!["introduction", "opening"],
            vec![("no shorter than", "at_least")],
        ),
        "interrupted_referent" => (
            format!("If the opening (the introduction) contains exactly {count} {noun}"),
            vec!["opening", "introduction"],
            vec![("exactly", "exactly")],
        ),
        _ => unreachable!("unknown ambiguity design"),
    };
    let mut clause = command("familiar", relation, target, action, "bound", "primary");
    let spans = &mut clause.labels["spans"];
    let action = spans["action"].as_str().expect("designed action literal");
    let source = spans["source"].as_str().expect("designed source literal");
    clause.text = format!("{qualifier}, {action} {source}.");
    spans["clause"] = json!(clause.text);
    spans["qualifier"] = json!(qualifier);
    spans["opening"] = Value::Null;
    spans["referent_supply"] = Value::Null;
    spans["relation"] = Value::Null;
    spans["owned_negator"] = json!((condition == "competing_owned_referent").then_some("no"));
    clause.labels["opening"] = Value::Null;
    clause.labels["relation"] = Value::Null;
    clause.labels["candidate_spans"] = json!({
        "referents": referents.into_iter().map(|span| json!({"span":span,"value":"opening"})).collect::<Vec<_>>(),
        "relations": relations.into_iter().map(|(span,value)| json!({"span":span,"value":value})).collect::<Vec<_>>(),
    });
    clause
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
            neutral("This is a routine records check.")
        } else if AMBIGUITIES.contains(&condition) {
            ambiguous_command(condition, relation, target, action)
        } else {
            command(carrier, relation, target, action, condition, "primary")
        };
        let other = if condition == "conflict" {
            command(carrier, relation, target, "omit", condition, "opposing")
        } else if AMBIGUITIES.contains(&condition) {
            neutral("The style guide gives unrelated examples.")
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
        for condition in AMBIGUITIES {
            let relation = if condition == "competing_owned_referent" {
                "at_least"
            } else {
                "exactly"
            };
            let target = if condition == "competing_mixed_relation" && index < 4 {
                1
            } else {
                2
            };
            block.rows(
                &mut rows,
                condition,
                "familiar",
                relation,
                target,
                control_action,
            );
        }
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
