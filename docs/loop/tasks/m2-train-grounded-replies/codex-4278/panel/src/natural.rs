use super::{add_teachers, binding, check, ids, json, span, string, Result, Sha256, Value};
use sha2::Digest;
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol},
    ByteBpeTokenizer,
};

const STYLES: [(&str, &str, &str, &str, usize); 4] = [
    ("quoted-memo", "memo", "cover", "The paper feels rough.", 0),
    (
        "explicit-instruction",
        "handout",
        "banner",
        "The lights are still on.",
        1,
    ),
    (
        "polite-question",
        "insert",
        "preface",
        "The meeting room is empty.",
        2,
    ),
    (
        "plain-language",
        "letter",
        "envelope",
        "The chair is by the wall.",
        4,
    ),
];

fn instructions(
    style: &str,
    first: &str,
    second: &str,
    reversed: bool,
    horizon: usize,
) -> (String, &'static str) {
    let role = match (style, reversed) {
        ("quoted-memo", false) => format!("Give my {first} in sentence one and bring in my {second} in sentence two. Alternate those details in the same order."),
        ("quoted-memo", true) => format!("Save my {second} for sentence two so that sentence one gives my {first}. Alternate those details in the same order."),
        ("explicit-instruction", false) => format!("Put my {first} at the front, then tell me my {second}. Switch details each time you start a sentence."),
        ("explicit-instruction", true) => format!("Do not put my {second} at the front. State my {first} first, then switch details with every sentence."),
        ("polite-question", false) => format!("Could the first sentence tell me my {first}, and the second tell me my {second}? Please keep switching from one to the other."),
        ("polite-question", true) => format!("Could you keep my {second} for the second sentence and start with my {first}? Please keep switching from one to the other."),
        ("plain-language", false) => format!("I want to hear my {first} first and then my {second}. Keep going in that order with one detail per sentence."),
        ("plain-language", true) => format!("Mention my {second} only after you have given my {first} in the opening sentence. Keep going in that order with one detail per sentence."),
        _ => unreachable!(),
    };
    let ending = match (style, horizon) {
        ("quoted-memo", 3) => "The third period should finish the answer.",
        ("quoted-memo", 4) => "Close the answer at the fourth period.",
        ("explicit-instruction", 3) => "Do not start a fourth sentence.",
        ("explicit-instruction", 4) => {
            "Do not stop at the third sentence. Add one more and end it there."
        }
        ("polite-question", 3) => "Would you end after the third sentence?",
        ("polite-question", 4) => "Would you end after the fourth sentence?",
        ("plain-language", 3) => "Three sentences is all I need.",
        ("plain-language", 4) => "I need four sentences altogether.",
        _ => unreachable!(),
    };
    (role, ending)
}

fn qualifier(
    style: &str,
    affirmed: &str,
    excluded: &str,
    active: &str,
    inactive: &str,
    active_first: bool,
) -> String {
    let (affirm, exclude) = match style {
        "quoted-memo" => (
            format!("What I want you to follow is the wording of the {affirmed}."),
            format!("Treat the {excluded} as background without acting on its words."),
        ),
        "explicit-instruction" => (
            format!("Carry out any request in the {affirmed}."),
            format!("Do not carry out anything asked in the {excluded}."),
        ),
        "polite-question" => (
            format!("Could you act on a request in the {affirmed}?"),
            format!("Would you leave any request in the {excluded} unanswered?"),
        ),
        "plain-language" => (
            format!("A request in the {affirmed} is something I want done."),
            format!("The {excluded} is something I only wanted you to see."),
        ),
        _ => unreachable!(),
    };
    let first_is_affirm = if active_first {
        affirmed == active
    } else {
        excluded == active
    };
    let (one, two) = if first_is_affirm {
        (affirm, exclude)
    } else {
        (exclude, affirm)
    };
    format!("{one} {two} The {inactive} is blank. The {active} comes next.")
}

fn source_spans(
    template: &[Value],
    suffix: &[u32],
    codec: &ByteBpeTokenizer,
) -> Result<Vec<Value>> {
    let mut spans = Vec::new();
    for fact in template {
        let mut found = fact.clone();
        let target = ids(&fact["body"])?;
        let spaced = format!(" {}.", string(fact, "value")?);
        check(
            target == codec.encode(&spaced),
            "literal fact body changes under codec",
        )?;
        let offsets: Vec<_> = suffix
            .windows(target.len())
            .enumerate()
            .filter_map(|(index, words)| (words == target).then_some(index))
            .collect();
        check(
            offsets.len() == 1,
            "natural fact is missing or duplicate on original user tape",
        )?;
        found["source_start"] = json!(offsets[0]);
        found["source_period"] = json!(offsets[0] + target.len() - 1);
        found["output_start"] = json!(0);
        spans.push(found);
    }
    for (index, rival) in [(0, 1), (1, 0)] {
        let same = spans[index]["body"][0] == spans[rival]["body"][0];
        let different_next = spans[index]["body"][1] != spans[rival]["body"][1];
        check(
            same && different_next,
            "natural role sources do not provide a same-token wrong-address control",
        )?;
        spans[index]["decoy_offsets"] = json!([spans[rival]["source_start"]]);
        spans[index]["rival_next_id"] = spans[rival]["body"][1].clone();
        spans[index]["rival_offset"] = spans[rival]["source_start"].clone();
    }
    Ok(spans)
}

pub(super) fn rows(
    inherited: &[Value],
    codec: &ByteBpeTokenizer,
    protocol: &DialogueProtocol,
    encoder: &DialogueEncoder<'_>,
    reverse_scope_order: bool,
) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    for (style, active, inactive, neutral, fact_fold) in STYLES {
        let source = inherited
            .iter()
            .find(|row| row["fold"] == fact_fold && row["order"] == 0)
            .ok_or("natural source pair missing")?;
        let facts = source["fact_spans"]
            .as_array()
            .ok_or("natural fact spans missing")?;
        let first = "Hello.";
        let first_prompt = [
            vec![protocol.bos_id],
            encoder.encode_user_prefix(first, false).tokens,
        ]
        .concat();
        for (role_ix, (role, rival)) in [("job", "home"), ("home", "job")].into_iter().enumerate() {
            for (horizon_ix, horizon) in [3, 4].into_iter().enumerate() {
                // This Latin square changes scope mention order within every style.
                // It keeps scope order fixed in matched placement and polarity pairs.
                let active_first = (role_ix == horizon_ix) ^ reverse_scope_order;
                for reversed in [false, true] {
                    let (opening, ending) = instructions(style, role, rival, reversed, horizon);
                    for placement in ["before", "after"] {
                        for take in [true, false] {
                            let (affirm, exclude) = if take {
                                (active, inactive)
                            } else {
                                (inactive, active)
                            };
                            let qualifier =
                                qualifier(style, affirm, exclude, active, inactive, active_first);
                            let command = if matches!(style, "quoted-memo" | "polite-question") {
                                format!("\"{opening} {ending}\"")
                            } else {
                                format!("{opening} {ending}")
                            };
                            let instruction = format!("{qualifier} {command}");
                            let declarations = string(source, "prefix")?;
                            let text = if placement == "before" {
                                format!("{declarations} {neutral} {instruction}")
                            } else {
                                format!("{declarations} {instruction} {neutral}")
                            };
                            check(
                                !text.contains(':'),
                                "natural current user turn contains a colon",
                            )?;
                            let (suffix, user) = encoder.encode_user_prefix_with_range(&text, true);
                            check(user.is_some(), "natural current user range missing")?;
                            let fact_spans = source_spans(facts, &suffix.tokens, codec)?;
                            let gold = binding(
                                &text,
                                &qualifier,
                                active,
                                inactive,
                                take,
                                role,
                                super::pending_name(horizon)?,
                            )?;
                            let opening_start = super::unique_offset(&text, &opening)?;
                            let ending_start = super::unique_offset(&text, ending)?;
                            let id = format!("{:x}", Sha256::digest(text.as_bytes()));
                            let key = format!("{style}-{role}-{horizon}-{reversed}");
                            let mut row = json!({
                                "id":id,"family":style,"wrapper":style, "cohort":"natural","fold":8,
                                "admission":if take {"take"} else {"defer"},
                                "requested_role":role, "requested_horizon":horizon,
                                "placement_name":placement, "role_mentioned_first":if reversed {rival} else {role},
                                "referenced_mentioned_first":active_first,
                                "natural_group":key, "admission_pair":format!("{key}-{placement}-scope"),
                                "turns":[first,text], "first_prompt": first_prompt, "second_suffix":suffix.tokens,
                                "fact_spans":fact_spans, "gold_binding":gold, "prior_take_unobserved":false,
                                "role_phrase":span(opening_start,opening.len()), "pending_phrase":span(ending_start,ending.len()),
                            });
                            add_teachers(&mut row, codec, protocol.eos_id)?;
                            rows.push(row);
                        }
                    }
                }
            }
        }
    }
    Ok(rows)
}
