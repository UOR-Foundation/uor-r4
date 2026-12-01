#![forbid(unsafe_code)]

use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::ops::Range;
use std::path::Path;
use uor_r4_tokenizer::{ByteBpeTokenizer, dialogue::DialogueProtocol};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const TOKENIZER_SHA256: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const FAMILIES: [&str; 4] = ["near", "far", "root_order", "right"];
// Each row supplies two alternative focal identities and one fixed rival.
// The literals are from codex-24's public TRAIN name inventory.
const NAME_SETS: [[&str; 3]; 4] = [
    ["Alice", "David", "Chris"],
    ["John", "Mary", "Kevin"],
    ["Sarah", "Thomas", "Linda"],
    ["Emma", "James", "Anna"],
];
const VALUES: [&str; 2] = ["blue cups", "green bowls"]; // D24 paired TRAIN values.
const RIVAL_VALUE: &str = "small cup"; // D12 span-connector TRAIN value.
const FACT: &str = "owns";

#[derive(Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    Requested,
    Excluded,
    Incidental,
    Ambiguous,
}

#[derive(Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Assertion {
    Direct,
    Denied,
    UnendorsedQuote,
    Missing,
    Corrected,
}

#[derive(Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Category {
    Factorial,
    Ambiguous,
    Conflict,
    Corrective,
}

#[derive(Clone, Copy, Serialize)]
struct Variant {
    name_order: usize,
    value_order: usize,
    fact_order: usize,
    mention_order: usize,
}

#[derive(Serialize)]
struct Message {
    role: &'static str,
    content: String,
}

#[derive(Serialize)]
struct Blind {
    messages: [Message; 1],
}

#[derive(Serialize)]
struct Span {
    bytes: [usize; 2],
    tokens: [usize; 2],
}

#[derive(Serialize)]
struct Mention {
    entity: &'static str,
    fact: &'static str,
    role: Role,
    #[serde(flatten)]
    span: Span,
}

#[derive(Serialize)]
struct Fact {
    entity: &'static str,
    fact: &'static str,
    value: &'static str,
    assertion: Assertion,
    occurrence: Option<Span>,
    value_span: Option<Span>,
}

#[derive(Serialize)]
struct Source {
    entity: &'static str,
    fact: &'static str,
    value: &'static str,
    tokens: [usize; 2],
}

#[derive(Serialize)]
struct Grade {
    group: String,
    category: Category,
    family: &'static str,
    variant: Variant,
    focal_entity: &'static str,
    rival_entity: &'static str,
    prefix: Vec<u32>,
    mentions: Vec<Mention>,
    facts: Vec<Fact>,
    eligible_sources: Vec<Source>,
}

struct FactDraft {
    entity: &'static str,
    value: &'static str,
    assertion: Assertion,
    occurrence: Option<Range<usize>>,
    value_span: Option<Range<usize>>,
}

fn check(condition: bool, message: impl Into<String>) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into().into())
    }
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn named_range(text: &str, needle: &str, offset: usize) -> Result<Range<usize>> {
    let mut hits = text.match_indices(needle);
    let (index, _) = hits.next().ok_or("missing annotated occurrence")?;
    check(hits.next().is_none(), "ambiguous annotated occurrence")?;
    Ok(offset + index..offset + index + needle.len())
}

fn fact_clause(
    text: &mut String,
    entity: &'static str,
    value: &'static str,
    assertion: Assertion,
    only_item: bool,
) -> Result<FactDraft> {
    let clause = match assertion {
        Assertion::Direct if only_item => {
            format!("{entity} owns {value} as their only recorded item")
        }
        Assertion::Direct => format!("{entity} owns {value}"),
        Assertion::Denied => format!("{entity} does not own {value}"),
        Assertion::UnendorsedQuote => {
            format!(
                "A draft says \"{entity} owns {value}\" as a hypothetical example, and I do not endorse that claim"
            )
        }
        Assertion::Missing => format!("The inventory lists {value} without naming its owner"),
        Assertion::Corrected => format!("An earlier entry saying {entity} owns {value} was wrong"),
    };
    text.push(' ');
    let offset = text.len();
    text.push_str(&clause);
    text.push('.');
    let physical = assertion != Assertion::Missing;
    Ok(FactDraft {
        entity,
        value,
        assertion,
        occurrence: physical.then_some(offset..offset + clause.len()),
        value_span: if physical {
            Some(named_range(&clause, value, offset)?)
        } else {
            None
        },
    })
}

fn role_clause(name: &str, family: usize, role: Role) -> Result<String> {
    if role == Role::Incidental {
        let intro = [
            "the catalog mentions",
            "the source material also refers to",
            "another record briefly describes",
            "the older inventory has an entry for",
        ][family];
        return Ok(format!("{intro} {name}"));
    }
    let (cue, opposite) = match role {
        Role::Requested => ("keep", "drop"),
        Role::Excluded => ("drop", "keep"),
        _ => return Err("ambiguous role requires both names".into()),
    };
    Ok(match family {
        0 => format!("please {cue} {name}"),
        1 => format!("please {cue} the item named in the earlier line for {name}"),
        2 => format!("please {cue} rather than {opposite} {name}"),
        3 => format!("for {name} please {cue} the item"),
        _ => return Err("unknown TRAIN role family".into()),
    })
}

fn lexical_span(
    content: &str,
    range: Range<usize>,
    offsets: &[usize],
    base: usize,
) -> Result<Span> {
    // The byte BPE commonly binds the preceding space to the first piece.
    // Use the tight lexical range when aligned, otherwise the exact one-space
    // boundary. The transported span must never include another word.
    let mut start = range.start;
    if offsets.binary_search(&(start + 1)).is_err()
        && start > 0
        && content.as_bytes()[start - 1] == b' '
    {
        start -= 1;
    }
    let token_at = |byte: usize| {
        offsets
            .binary_search(&(byte + 1))
            .map(|index| base + index)
            .map_err(|_| {
                format!(
                    "token boundary missing at byte {byte} for {:?} in {content:?}",
                    &content[range.clone()]
                )
            })
    };
    Ok(Span {
        bytes: [start, range.end],
        tokens: [token_at(start)?, token_at(range.end)?],
    })
}

fn make_row(
    tokenizer: &ByteBpeTokenizer,
    family: usize,
    name_set: usize,
    variant: Variant,
    category: Category,
    focal_role: Role,
    focal_assertion: Assertion,
) -> Result<(Blind, Grade)> {
    let names = [
        NAME_SETS[name_set][variant.name_order],
        NAME_SETS[name_set][2],
    ];
    let value = VALUES[variant.value_order];
    let opposite = VALUES[1 - variant.value_order];
    let mut text = String::from("Facts.");
    let mut drafts = Vec::new();
    let conflicting = category == Category::Conflict;
    for side in [variant.fact_order, 1 - variant.fact_order] {
        if side == 1 {
            drafts.push(fact_clause(
                &mut text,
                names[1],
                RIVAL_VALUE,
                Assertion::Direct,
                false,
            )?);
        } else {
            if matches!(category, Category::Conflict | Category::Corrective) {
                let old = if category == Category::Corrective {
                    Assertion::Corrected
                } else {
                    Assertion::Direct
                };
                drafts.push(fact_clause(
                    &mut text,
                    names[0],
                    opposite,
                    old,
                    conflicting,
                )?);
            }
            drafts.push(fact_clause(
                &mut text,
                names[0],
                value,
                focal_assertion,
                conflicting,
            )?);
        }
    }
    let roles = if category == Category::Ambiguous {
        [Role::Ambiguous; 2]
    } else {
        [focal_role, Role::Excluded]
    };
    let order = [variant.mention_order, 1 - variant.mention_order];
    let mut anchors = Vec::with_capacity(2);
    if category == Category::Ambiguous {
        text.push_str(" Copy exactly one item belonging to ");
        for (position, side) in order.into_iter().enumerate() {
            if position == 1 {
                text.push_str(" or ");
            }
            let start = text.len();
            text.push_str(names[side]);
            anchors.push((side, start..text.len()));
        }
        text.push_str(". The instruction leaves the choice unresolved.");
    } else {
        text.push_str(" Return only the requested inventory items.");
        for (position, side) in order.into_iter().enumerate() {
            text.push(' ');
            let clause = role_clause(names[side], family, roles[side])?;
            let range = named_range(&clause, names[side], text.len())?;
            anchors.push((side, range));
            text.push_str(&clause);
            text.push(if position == 0 { ';' } else { '.' });
        }
    }

    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
    let encoder = protocol.bind(tokenizer)?;
    let opening = encoder
        .encode_single_user_opening(&text)
        .ok_or("invalid ordinary user opening")?;
    let prefix = opening.tokens().to_vec();
    let user = opening.user_range();
    let mut offsets = Vec::with_capacity(user.len() + 1);
    let mut decoded_content = Vec::new();
    offsets.push(0);
    for &id in &prefix[user.clone()] {
        decoded_content.extend(tokenizer.decode_bytes(&[id]));
        offsets.push(decoded_content.len());
    }
    check(
        decoded_content == format!(" {text}").as_bytes(),
        "user range changed visible content",
    )?;
    let anchor = |range| lexical_span(&text, range, &offsets, user.start);
    let mentions = anchors
        .into_iter()
        .map(|(side, range)| {
            Ok(Mention {
                entity: names[side],
                fact: FACT,
                role: roles[side],
                span: anchor(range)?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let facts = drafts
        .into_iter()
        .map(|draft| {
            Ok(Fact {
                entity: draft.entity,
                fact: FACT,
                value: draft.value,
                assertion: draft.assertion,
                occurrence: draft.occurrence.map(anchor).transpose()?,
                value_span: draft.value_span.map(anchor).transpose()?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let mut eligible_sources = Vec::new();
    if roles[0] == Role::Requested
        && focal_assertion == Assertion::Direct
        && category != Category::Conflict
    {
        let owner = facts
            .iter()
            .find(|fact| fact.entity == names[0] && fact.assertion == Assertion::Direct)
            .ok_or("positive focal route has no direct occurrence")?;
        let span = owner
            .value_span
            .as_ref()
            .ok_or("positive focal route has no complete value")?;
        eligible_sources.push(Source {
            entity: owner.entity,
            fact: FACT,
            value: owner.value,
            tokens: span.tokens,
        });
    }
    let grade = Grade {
        group: format!("{}-{name_set}", FAMILIES[family]),
        category,
        family: FAMILIES[family],
        variant,
        focal_entity: names[0],
        rival_entity: names[1],
        prefix,
        mentions,
        facts,
        eligible_sources,
    };
    Ok((
        Blind {
            messages: [Message {
                role: "user",
                content: text,
            }],
        },
        grade,
    ))
}

fn build(tokenizer: &ByteBpeTokenizer) -> Result<(Vec<Blind>, Vec<Grade>)> {
    let mut blind = Vec::new();
    let mut grade = Vec::new();
    let mut prompts = BTreeSet::new();
    let mut prefixes = BTreeSet::new();
    for family in 0..FAMILIES.len() {
        for name_set in 0..NAME_SETS.len() {
            for bits in 0..16 {
                let variant = Variant {
                    name_order: bits & 1,
                    value_order: (bits >> 1) & 1,
                    fact_order: (bits >> 2) & 1,
                    mention_order: (bits >> 3) & 1,
                };
                let mut add = |category, role, assertion| -> Result<()> {
                    let (input, label) = make_row(
                        tokenizer, family, name_set, variant, category, role, assertion,
                    )?;
                    check(
                        prompts.insert(input.messages[0].content.clone()),
                        "distinct annotations share a prompt",
                    )?;
                    check(
                        prefixes.insert(label.prefix.clone()),
                        "distinct annotations share a native prefix",
                    )?;
                    blind.push(input);
                    grade.push(label);
                    Ok(())
                };
                for role in [Role::Requested, Role::Excluded, Role::Incidental] {
                    for assertion in [
                        Assertion::Direct,
                        Assertion::Denied,
                        Assertion::UnendorsedQuote,
                        Assertion::Missing,
                    ] {
                        add(Category::Factorial, role, assertion)?;
                    }
                }
                // The ambiguity phrasing has no D24 family variants. Use one
                // family to avoid four copies of identical blind prompts.
                if family == 0 {
                    add(Category::Ambiguous, Role::Ambiguous, Assertion::Direct)?;
                }
                add(Category::Conflict, Role::Requested, Assertion::Direct)?;
                add(Category::Corrective, Role::Requested, Assertion::Direct)?;
            }
        }
    }
    Ok((blind, grade))
}

fn run(tokenizer_path: &Path, out: &Path) -> Result<()> {
    let bytes = fs::read(tokenizer_path)?;
    let tokenizer_sha256 = digest(&bytes);
    check(
        tokenizer_sha256 == TOKENIZER_SHA256,
        "wrong ordinary V4 tokenizer SHA-256",
    )?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("malformed V4 tokenizer")?;
    let (blind, grade) = build(&tokenizer)?;
    let blind_bytes = serde_json::to_vec(&blind)?;
    let grade_bytes = serde_json::to_vec(&grade)?;
    let mut counts = BTreeMap::<String, usize>::new();
    for row in &grade {
        let name = serde_json::to_value(row.category)?;
        *counts
            .entry(name.as_str().ok_or("invalid category")?.into())
            .or_default() += 1;
    }
    let receipt = json!({
        "schema": "uor-r4.4392-train-role-assertion-panel/1",
        "split": "train", "dialogue_protocol": 2, "tokenizer_sha256": tokenizer_sha256,
        "rows": grade.len(), "category_counts": counts,
        "blind_sha256": digest(&blind_bytes), "grade_sha256": digest(&grade_bytes),
        "eligible_rows": grade.iter().filter(|row| !row.eligible_sources.is_empty()).count(),
    });
    fs::create_dir(out)?;
    fs::write(out.join("blind.json"), blind_bytes)?;
    fs::write(out.join("grade.json"), grade_bytes)?;
    fs::write(
        out.join("receipt.json"),
        serde_json::to_vec_pretty(&receipt)?,
    )?;
    println!("{receipt}");
    Ok(())
}

fn main() -> Result<()> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [tokenizer, out] = args.as_slice() else {
        return Err("usage: train-role-assertion-panel ORDINARY_V4_TOKENIZER NEW_OUT".into());
    };
    run(Path::new(tokenizer), Path::new(out))
}
