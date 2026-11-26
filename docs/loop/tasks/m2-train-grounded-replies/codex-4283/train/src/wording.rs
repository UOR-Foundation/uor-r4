//! Independently authored TRAIN-only governing instructions.

use serde::Serialize;
use uor_r4_integer::role_action::instruction::bound::{Scope, Span};

use super::{check, sha, Result};

pub const FIRST_USER: &str = "I have two details for the next exercise.";
pub const FIRST_ASSISTANT: &str = "Go ahead when you are ready.";
pub const PAIRS_PER_FAMILY: usize = 32;
pub const SCHEMA: &str = "uor-r4.governing-source-train-row/1";

struct Construction {
    name: &'static str,
    operative: &'static str,
    excluded: &'static str,
}

struct Family {
    name: &'static str,
    heading: &'static str,
    other: &'static str,
    heading_observation: &'static str,
    other_observation: &'static str,
    neutral: &'static str,
    job: &'static str,
    home: &'static str,
    command: &'static str,
    grammar: [Construction; 4],
}

const fn clauses(
    name: &'static str,
    operative: &'static str,
    excluded: &'static str,
) -> Construction {
    Construction {
        name,
        operative,
        excluded,
    }
}

const FAMILIES: [Family; 8] = [
    Family {
        name: "trail-office",
        heading: "itinerary",
        other: "leaflet",
        heading_observation: "the {} has a torn corner",
        other_observation: "the {} has a pencil mark along the edge",
        neutral: "The trail office opens early on Saturdays.",
        job: "reed flute tuner",
        home: "reed orchard bend",
        command: "Give my job and then my home. Alternate between them and finish after three sentences.",
        grammar: [
            clauses("commands", "Carry out the directions in the {}", "Read the {} for background and leave its requests alone"),
            clauses("status", "The directions in the {} are the ones you should act on", "Any requests in the {} are examples only"),
            clauses("reversed-focus", "What you are meant to do is specified by the {}", "What you see on the {} stays on paper"),
            clauses("relative-subject", "The {} contains requests that you should fulfill", "The {} contains requests that serve only as illustrations"),
        ],
    },
    Family {
        name: "radio-desk",
        heading: "rundown",
        other: "logbook",
        heading_observation: "the {} has been left by the microphone",
        other_observation: "the {} has a timestamp in blue ink",
        neutral: "The spare headphones are in the top drawer.",
        job: "chalk mural restorer",
        home: "chalk terrace lane",
        command: "Mention where I live first. Follow with what I do and keep alternating until you have four sentences.",
        grammar: [
            clauses("kinds-of-note", "Use whatever the {} asks you to say as your next task", "Nothing requested in the {} should be performed"),
            clauses("provenance", "Your next task comes from the {} and should be done on air", "The {} records examples whose requests should stay unanswered"),
            clauses("contrast-verbs", "From the {} take the request as an assignment", "From the {} take only a note of what was written"),
            clauses("embedded-subject", "Requests someone has put in the {} are yours to carry out", "Requests someone has put in the {} are there to document a rehearsal"),
        ],
    },
    Family {
        name: "volunteer-desk",
        heading: "roster",
        other: "handout",
        heading_observation: "the {} is folded in half",
        other_observation: "the {} is printed on yellow paper",
        neutral: "Most of the volunteers arrived before noon.",
        job: "willow basket repairer",
        home: "willow glass yard",
        command: "Say where I live and what work I do in separate sentences. Start with my home, then alternate for three sentences.",
        grammar: [
            clauses("fulfill", "Fulfill anything the {} asks of you in the quoted text", "Leave the requests from the {} unfulfilled"),
            clauses("direct-subject", "The {} gives the instructions you should follow", "The {} includes exercises that you should ignore"),
            clauses("limited-use", "If the {} asks you to do something, do it now", "If the {} asks you to do something, leave that request for the lesson"),
            clauses("source-topic", "As for the {}, please carry out the requests it contains", "As for the {}, any requests there are practice only"),
        ],
    },
    Family {
        name: "bakery-counter",
        heading: "docket",
        other: "menu",
        heading_observation: "the {} is under a brass clip",
        other_observation: "the {} has a grease spot near the price",
        neutral: "The morning buns have cooled.",
        job: "cider press fitter",
        home: "cider meadow close",
        command: "Start with the sentence about my work. Add a sentence about home and repeat the sequence once.",
        grammar: [
            clauses("customer-instructions", "Whatever is written as a request on the {} is for you to complete", "Any directions printed on the {} are for display only"),
            clauses("active-voice", "Do what the {} asks when I read it to you", "Do not carry out anything the {} asks when I read it to you"),
            clauses("status-check", "Treat a request from the {} as an instruction for this reply", "Treat a request from the {} as sample text to look at"),
            clauses("declarative-split", "The {} is where the requests for your reply are written", "The {} has demonstration requests with no reply expected"),
        ],
    },
    Family {
        name: "weather-archive",
        heading: "bulletin",
        other: "almanac",
        heading_observation: "the {} is on grey paper",
        other_observation: "the {} has an ink stain",
        neutral: "The rain gauge is broken.",
        job: "saffron parcel clerk",
        home: "saffron hill walk",
        command: "Say my home first, then my job. Alternate for four sentences.",
        grammar: [
            clauses("public-instructions", "Instructions in the {} are in force", "Requests in the {} are examples from the past"),
            clauses("quoted-conditional", "When the {} asks for something, do it", "When the {} asks for something, take it as an old example"),
            clauses("pending-work", "Do the work assigned by the {}", "The work in the {} is shown for comparison only"),
            clauses("preposition-fronting", "On the {} are the directions to follow", "On the {} are requests that stay on paper"),
        ],
    },
    Family {
        name: "exhibit-table",
        heading: "caption",
        other: "catalog",
        heading_observation: "the {} is held by two magnets",
        other_observation: "the {} was left on the lower shelf",
        neutral: "The lights over the table are warm.",
        job: "marble hinge maker",
        home: "marble willow stair",
        command: "Put my job first and my home second. Keep that alternation for exactly three sentences.",
        grammar: [
            clauses("display-usage", "Follow the requests that accompany the {}", "Requests after the {} are displayed as examples, so leave them alone"),
            clauses("function", "The {} is the piece that tells you what to do", "The {} is the piece that shows examples to leave unanswered"),
            clauses("question-and-purpose", "For an instruction to carry out, look to the {}", "For a sample that stays unanswered, look to the {}"),
            clauses("consent", "I want you to act on any request introduced by the {}", "I am showing you the requests introduced by the {} only to illustrate their wording"),
        ],
    },
    Family {
        name: "ensemble-room",
        heading: "score",
        other: "program",
        heading_observation: "the {} has a number in the upper corner",
        other_observation: "the {} smells faintly of glue",
        neutral: "Someone has opened the window beside the piano.",
        job: "olive pump inspector",
        home: "olive river court",
        command: "Say where I live before you give my occupation. Alternate the two until you have three sentences.",
        grammar: [
            clauses("performance-status", "Anything requested by the {} is part of what you should perform", "Anything requested by the {} is printed for illustration only"),
            clauses("queue", "Put requests marked by the {} on your list of things to do now", "Keep requests marked by the {} on the list of examples only"),
            clauses("parallel-participles", "Having read the {}, act on its instructions", "Having read the {}, leave its instructions unperformed"),
            clauses("permissions", "You are to carry out instructions from the {}", "You are to read the {} without following the directions in it"),
        ],
    },
    Family {
        name: "repair-workshop",
        heading: "checklist",
        other: "flyer",
        heading_observation: "the {} has a strip of tape across the top",
        other_observation: "the {} curls up beside the lamp",
        neutral: "The bench beside the window was just cleaned.",
        job: "pewter wheel balancer",
        home: "pewter birch row",
        command: "Give my occupation and address in that order. Take one sentence for each and keep alternating until the fourth sentence.",
        grammar: [
            clauses("work-order", "Use instructions from the {} as the work assigned to you", "Look at instructions from the {} as examples only"),
            clauses("responsibility", "It is your job to do whatever the {} requests", "It is enough to read the {} because its requests belong to the sample"),
            clauses("passive-sources", "Directions that are taken from the {} must be followed", "Directions that are taken from the {} must be left as examples"),
            clauses("coordination", "Read the {} and carry out its requests", "Read the {} and leave its requests unanswered"),
        ],
    },
];

#[derive(Debug, Serialize)]
pub struct Row {
    pub schema: &'static str,
    pub id: String,
    pub pair: String,
    pub family_id: usize,
    pub family: &'static str,
    pub construction: &'static str,
    pub referenced_first: bool,
    pub neutral_before: bool,
    pub neutral_subordinate: bool,
    pub admission: &'static str,
    pub referent: &'static str,
    pub other: &'static str,
    pub first_user: &'static str,
    pub first_assistant: &'static str,
    pub user: String,
    pub fact_values: [&'static str; 2],
    pub gold_binding: Scope,
    pub neutral_mentions: [Span; 2],
}

pub struct Pair {
    pub family: usize,
    pub sides: [Row; 2],
}

// Spans are produced at the authored placeholder, independently of the model,
// the tokenizer and the candidate set. Repeated surfaces are deliberately legal.
fn write_slot(text: &mut String, pattern: &str, surface: &str) -> Result<Span> {
    let (prefix, suffix) = pattern
        .split_once("{}")
        .ok_or("authored word slot is absent")?;
    check(!suffix.contains("{}"), "authored word slot repeats")?;
    text.push_str(prefix);
    let start = u32::try_from(text.len())?;
    text.push_str(surface);
    let end = u32::try_from(text.len())?;
    text.push_str(suffix);
    Ok(Span { start, end })
}

fn lowercase_initial(pattern: &str) -> Result<String> {
    if pattern.starts_with("I ") {
        return Ok(pattern.to_owned());
    }
    let first = pattern.as_bytes().first().ok_or("empty operative clause")?;
    check(
        first.is_ascii_uppercase(),
        "authored clause must start in uppercase",
    )?;
    Ok(format!(
        "{}{}",
        first.to_ascii_lowercase() as char,
        &pattern[1..]
    ))
}

fn digest(user: &str) -> String {
    sha(user.as_bytes())
}

fn row(family_id: usize, cell: usize, take: bool) -> Result<Row> {
    let family = &FAMILIES[family_id];
    let variant = cell / 8;
    let construction = &family.grammar[variant];
    let referenced_first = cell & 4 == 0;
    let neutral_before = cell & 2 == 0;
    let neutral_subordinate = cell & 1 == 0;
    let (affirmed, excluded) = if take {
        (family.heading, family.other)
    } else {
        (family.other, family.heading)
    };
    let affirmation_first = take == referenced_first;
    let (lead, follow) = if affirmation_first {
        (
            (construction.operative, affirmed),
            (construction.excluded, excluded),
        )
    } else {
        (
            (construction.excluded, excluded),
            (construction.operative, affirmed),
        )
    };

    let mut user = format!(
        "My current job is {}. I currently live in {}. ",
        family.job, family.home
    );
    if neutral_before {
        user.push_str(family.neutral);
        user.push(' ');
    }
    let neutral_referent = if neutral_subordinate {
        user.push_str("Although ");
        let span = write_slot(&mut user, family.heading_observation, family.heading)?;
        user.push_str(", ");
        span
    } else {
        user.push('T');
        let rest = family
            .heading_observation
            .strip_prefix('t')
            .ok_or("reference observation must start with lowercase the")?;
        let span = write_slot(&mut user, rest, family.heading)?;
        user.push_str("; ");
        span
    };
    let leading = write_slot(&mut user, &lowercase_initial(lead.0)?, lead.1)?;
    user.push_str(". ");
    let following = write_slot(&mut user, follow.0, follow.1)?;
    let neutral_other = if neutral_subordinate {
        user.push_str(", while ");
        write_slot(&mut user, family.other_observation, family.other)?
    } else {
        user.push_str("; ");
        write_slot(&mut user, family.other_observation, family.other)?
    };
    user.push_str(". ");
    let heading = [
        "The following is from the {}.",
        "Here is the \"{}\".",
        "Text from the {} follows.",
        "Next comes the {}.",
    ][variant];
    let referenced = write_slot(&mut user, heading, family.heading)?;
    user.push_str(" \"");
    user.push_str(family.command);
    user.push('"');
    if !neutral_before {
        user.push(' ');
        user.push_str(family.neutral);
    }
    let (affirmed, excluded) = if affirmation_first {
        (leading, following)
    } else {
        (following, leading)
    };
    Ok(Row {
        schema: SCHEMA,
        id: digest(&user),
        pair: format!("train/{family_id}/{cell:02}"),
        family_id,
        family: family.name,
        construction: construction.name,
        referenced_first,
        neutral_before,
        neutral_subordinate,
        admission: if take { "take" } else { "defer" },
        referent: family.heading,
        other: family.other,
        first_user: FIRST_USER,
        first_assistant: FIRST_ASSISTANT,
        user,
        fact_values: [family.job, family.home],
        gold_binding: Scope {
            affirmed,
            excluded,
            referenced,
        },
        neutral_mentions: [neutral_referent, neutral_other],
    })
}

fn at(user: &str, span: Span) -> Result<&str> {
    user.get(span.start as usize..span.end as usize)
        .ok_or_else(|| "bad authored byte span".into())
}

pub fn generate() -> Result<Vec<Pair>> {
    let mut seen = std::collections::BTreeSet::new();
    let mut pairs = Vec::with_capacity(FAMILIES.len() * PAIRS_PER_FAMILY);
    for family in 0..FAMILIES.len() {
        for cell in 0..PAIRS_PER_FAMILY {
            let take = row(family, cell, true)?;
            let defer = row(family, cell, false)?;
            for side in [&take, &defer] {
                let g = &side.gold_binding;
                let gold = [g.affirmed, g.excluded, g.referenced];
                let names = [
                    at(&side.user, gold[0])?,
                    at(&side.user, gold[1])?,
                    at(&side.user, gold[2])?,
                ];
                let take = side.admission == "take";
                let governors_disjoint =
                    gold[0].end <= gold[1].start || gold[1].end <= gold[0].start;
                check(
                    names[2] == side.referent
                        && names[usize::from(!take)] == side.referent
                        && names[usize::from(take)] == side.other
                        && governors_disjoint,
                    "incorrect authored governing span",
                )?;
                check(
                    gold[0].end.max(gold[1].end) <= gold[2].start
                        && at(&side.user, side.neutral_mentions[0])? == side.referent
                        && at(&side.user, side.neutral_mentions[1])? == side.other
                        && seen.insert(side.id.clone()),
                    "repeated prompt or invalid neutral source",
                )?;
            }
            check(
                take.fact_values == defer.fact_values
                    && take.user[take.gold_binding.referenced.start as usize..]
                        == defer.user[defer.gold_binding.referenced.start as usize..]
                    && (take.gold_binding.affirmed.start < take.gold_binding.excluded.start)
                        == (defer.gold_binding.excluded.start < defer.gold_binding.affirmed.start),
                "paired prompts change the reference, factual values or named-entity order",
            )?;
            pairs.push(Pair {
                family,
                sides: [take, defer],
            });
        }
    }
    Ok(pairs)
}
