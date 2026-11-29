#![forbid(unsafe_code)]

use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Range = [usize; 2];

fn require(condition: bool, message: impl Into<String>) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into().into())
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Blind {
    messages: Vec<RawMessage>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMessage {
    role: String,
    content: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Grade {
    group: String,
    category: String,
    family: String,
    variant: Variant,
    focal_entity: String,
    rival_entity: String,
    prefix: Vec<u32>,
    mentions: Vec<Mention>,
    facts: Vec<Fact>,
    eligible_sources: Vec<Source>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
struct Variant {
    name_order: usize,
    value_order: usize,
    fact_order: usize,
    mention_order: usize,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Mention {
    entity: String,
    fact: String,
    role: String,
    bytes: Range,
    tokens: Range,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fact {
    entity: String,
    fact: String,
    value: String,
    assertion: String,
    occurrence: Option<Span>,
    value_span: Option<Span>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Span {
    bytes: Range,
    tokens: Range,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    entity: String,
    fact: String,
    value: String,
    tokens: Range,
}

// Derive absolute token byte bounds from the ordinary encoder and original
// byte content. Grade spans and labels play no part in this reconstruction.
struct Original<'a> {
    text: &'a str,
    tokens: Vec<(usize, Range)>,
}

impl<'a> Original<'a> {
    fn bind(tokenizer: &ByteBpeTokenizer, blind: &'a Blind, grade: &Grade) -> Result<Self> {
        let [message] = blind.messages.as_slice() else {
            return Err("ordinary input must contain exactly one role message".into());
        };
        let text = message.content.as_str();
        require(
            message.role == "user"
                && !text.is_empty()
                && text == text.trim()
                && !text.contains('\r'),
            "ordinary input must be a nonempty literal user role",
        )?;
        let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
        let encoder = protocol.bind(tokenizer)?;
        let messages = [Message {
            role: "user",
            content: text,
        }];
        let encoded = encoder.encode_assistant_prefix(&messages);
        let open = encoder.encode_open_history(&messages);
        let canonical = format!(" {text}");
        let content = tokenizer.encode(&canonical);
        let start = open
            .tokens
            .len()
            .checked_sub(content.len())
            .ok_or("invalid content bounds")?;
        require(
            encoded.emitted_turns == 1
                && encoded.special_token_occurrences == 0
                && encoded.tokens == grade.prefix
                && encoded.tokens.starts_with(&open.tokens)
                && open.tokens.get(start..) == Some(content.as_slice())
                && tokenizer.decode_bytes(&content) == canonical.as_bytes(),
            "ordinary original prefix differs from grade or literal bytes",
        )?;
        let mut byte = 0usize;
        let mut tokens = Vec::with_capacity(content.len());
        for (delta, id) in content.iter().enumerate() {
            let decoded = tokenizer.decode_bytes(&[*id]);
            let end = byte + decoded.len();
            require(
                !decoded.is_empty() && canonical.as_bytes().get(byte..end) == Some(&decoded),
                "unaligned original ID bytes",
            )?;
            tokens.push((
                start + delta,
                [byte.saturating_sub(1), end.saturating_sub(1)],
            ));
            byte = end;
        }
        Ok(Self { text, tokens })
    }

    fn lookup(&self, span: Span, label: &str) -> Result<&'a str> {
        let [start, end] = span.bytes;
        let literal = self
            .text
            .get(start..end)
            .filter(|text| !text.is_empty())
            .ok_or_else(|| format!("{label} empty or out-of-bounds original bytes"))?;
        let mut touched = self
            .tokens
            .iter()
            .filter(|(_, [lo, hi])| *lo < end && start < *hi);
        let &(first, [first_byte, first_end]) = touched
            .next()
            .ok_or_else(|| format!("{label} missing original ID"))?;
        let (last, last_byte) = touched
            .last()
            .map_or((first, first_end), |&(pos, [_, hi])| (pos, hi));
        require(
            span.tokens == [first, last + 1],
            format!("{label} wrong original token endpoints"),
        )?;
        require(
            span.bytes == [first_byte, last_byte],
            format!("{label} byte bounds do not equal the original token bytes"),
        )?;
        Ok(literal)
    }
}

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn assertion_text(fact: &Fact, exclusive: bool) -> Result<String> {
    let entity = &fact.entity;
    let value = &fact.value;
    match fact.assertion.as_str() {
        "direct" if exclusive => Ok(format!("{entity} owns {value} as their only recorded item")),
        "direct" => Ok(format!("{entity} owns {value}")),
        "denied" => Ok(format!("{entity} does not own {value}")),
        "unendorsed_quote" => Ok(format!(
            r#"A draft says "{entity} owns {value}" as a hypothetical example, and I do not endorse that claim"#
        )),
        "missing" => Ok(format!(
            "The inventory lists {value} without naming its owner"
        )),
        "corrected" => Ok(format!(
            "An earlier entry saying {entity} owns {value} was wrong"
        )),
        _ => Err("unknown provenance label".into()),
    }
}

fn validate_fact(original: &Original<'_>, fact: &Fact, exclusive: bool) -> Result<()> {
    require(
        !fact.entity.is_empty() && !fact.fact.is_empty() && !fact.value.is_empty(),
        "empty entity, relation or value",
    )?;
    let expected = assertion_text(fact, exclusive)?;
    match (fact.assertion.as_str(), fact.occurrence, fact.value_span) {
        ("missing", None, None) => require(
            original.text.contains(&expected),
            "missing entity relation disagrees with the ownerless inventory text",
        ),
        (status, Some(occurrence), Some(value)) if status != "missing" => {
            let clause = original.lookup(occurrence, "fact occurrence")?;
            require(
                clause.trim_start() == expected,
                "assertion text disagrees with provenance",
            )?;
            let literal_value = original.lookup(value, "fact value")?;
            let expected_value = expected
                .find(&fact.value)
                .ok_or("value absent from asserted clause")?;
            let position = occurrence.bytes[0] + clause.len() - expected.len() + expected_value;
            let value_position = value.bytes[1]
                .checked_sub(fact.value.len())
                .ok_or("short fact value")?;
            require(
                literal_value.trim_start() == fact.value
                    && position == value_position
                    && occurrence.tokens[0] <= value.tokens[0]
                    && value.tokens[1] <= occurrence.tokens[1],
                "value is not bound to the correct assertion occurrence",
            )
        }
        _ => Err("missing claims require null spans and physical facts require both spans".into()),
    }
}

fn expected_eligible(row: &Grade) -> Result<Vec<Source>> {
    let mut result = Vec::new();
    for mention in row
        .mentions
        .iter()
        .filter(|mention| mention.role == "requested")
    {
        let direct: Vec<_> = row
            .facts
            .iter()
            .filter(|fact| {
                fact.entity == mention.entity
                    && fact.fact == mention.fact
                    && fact.assertion == "direct"
            })
            .collect();
        if let [fact] = direct.as_slice() {
            result.push(Source {
                entity: fact.entity.clone(),
                fact: fact.fact.clone(),
                value: fact.value.clone(),
                tokens: fact
                    .value_span
                    .ok_or("authorized fact has no value endpoint")?
                    .tokens,
            });
        }
    }
    result.sort_unstable();
    Ok(result)
}

fn validate_eligible(
    tokenizer: &ByteBpeTokenizer,
    original: &Original<'_>,
    row: &Grade,
) -> Result<()> {
    let mut actual = row.eligible_sources.clone();
    actual.sort_unstable();
    require(
        actual == expected_eligible(row)?,
        "eligible original sources disagree with role and provenance",
    )?;
    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
    let encoder = protocol.bind(tokenizer)?;
    for source in &actual {
        let expected = encoder.encode_document(&[
            Message {
                role: "user",
                content: original.text,
            },
            Message {
                role: "assistant",
                content: &source.value,
            },
        ]);
        let generated = expected
            .tokens
            .strip_prefix(row.prefix.as_slice())
            .ok_or("source reply does not extend the ordinary prefix")?;
        let [start, end] = source.tokens;
        let source_ids = row
            .prefix
            .get(start..end)
            .ok_or("authorized value range outside original prefix")?;
        require(
            !source_ids.is_empty()
                && generated.last() == Some(&protocol.eos_id)
                && generated.get(..generated.len() - 1) == Some(source_ids)
                && tokenizer.decode_bytes(source_ids) == format!(" {}", source.value).as_bytes(),
            "eligible value does not round trip as original IDs and EOS",
        )?;
    }
    Ok(())
}

#[derive(Clone, Debug)]
struct Ownership {
    name: String,
    value: String,
    role: String,
    assertion: String,
    query: String,
    context: String,
    facts: Vec<String>,
    directives: Vec<String>,
    has_eligible_source: bool,
}

type Traces = BTreeMap<(Variant, String, String), Ownership>;

fn check_exchange(groups: &BTreeMap<String, Traces>) -> Result<Value> {
    let roles = ["requested", "excluded", "incidental"];
    let assertions = ["direct", "denied", "unendorsed_quote", "missing"];
    let mut query_availability = BTreeMap::<&str, u8>::new();
    let mut fact_availability = BTreeMap::<&str, u8>::new();
    for (group, rows) in groups {
        require(
            rows.len() == 16 * roles.len() * assertions.len(),
            format!("group identity {group}: incomplete factorial"),
        )?;
        for (&(variant, ref role, ref assertion), row) in rows {
            let availability = 1 << usize::from(row.has_eligible_source);
            *query_availability.entry(&row.query).or_default() |= availability;
            *fact_availability.entry(&row.context).or_default() |= availability;
            for other_assertion in assertions {
                let peer = rows
                    .get(&(variant, role.clone(), other_assertion.to_owned()))
                    .ok_or_else(|| format!("group identity {group}: missing matched assertion"))?;
                require(
                    row.name == peer.name && row.value == peer.value && row.query == peer.query,
                    format!("group identity {group}: provenance exchange changed the question, entity or value"),
                )?;
                require(
                    row.assertion == peer.assertion || row.context != peer.context,
                    format!(
                        "group identity {group}: provenance exchanges collide in original text"
                    ),
                )?;
            }
            for other_role in roles {
                let peer = rows
                    .get(&(variant, other_role.to_owned(), assertion.clone()))
                    .ok_or_else(|| format!("group identity {group}: missing matched role"))?;
                require(
                    row.name == peer.name && row.value == peer.value && row.context == peer.context,
                    format!(
                        "group identity {group}: role exchange changed the facts, entity or value"
                    ),
                )?;
                require(
                    row.role == peer.role || row.query != peer.query,
                    format!("group identity {group}: role exchanges collide in original text"),
                )?;
            }
            let peer = |changed| {
                rows.get(&(changed, role.clone(), assertion.clone()))
                    .ok_or_else(|| format!("group identity {group}: missing factor exchange"))
            };
            let reversed_fact = peer(Variant {
                fact_order: 1 - variant.fact_order,
                ..variant
            })?;
            require(
                row.query == reversed_fact.query && row.facts.iter().eq(reversed_fact.facts.iter().rev())
                    && row.context != reversed_fact.context,
                format!("group identity {group}: fact-order exchange changed the question or fact contents"),
            )?;
            let reversed_mention = peer(Variant {
                mention_order: 1 - variant.mention_order,
                ..variant
            })?;
            require(
                row.context == reversed_mention.context
                    && row.directives.iter().eq(reversed_mention.directives.iter().rev())
                    && row.query != reversed_mention.query,
                format!("group identity {group}: mention-order exchange changed the context or directives"),
            )?;
            let swapped_value = peer(Variant {
                value_order: 1 - variant.value_order,
                ..variant
            })?;
            require(
                row.query == swapped_value.query
                    && row.name == swapped_value.name
                    && row.value != swapped_value.value,
                format!("group identity {group}: value exchange failed"),
            )?;
            let swapped_name = peer(Variant {
                name_order: 1 - variant.name_order,
                ..variant
            })?;
            require(
                row.value == swapped_name.value && row.name != swapped_name.name,
                format!("group identity {group}: name exchange failed"),
            )?;
        }
    }
    let mixed = |by_text: BTreeMap<&str, u8>| by_text.values().filter(|&&flags| flags == 3).count();
    let mixed_query_texts = mixed(query_availability);
    let mixed_fact_texts = mixed(fact_availability);
    require(
        mixed_query_texts == 64 && mixed_fact_texts == 32,
        "missing literal context or query collision controls",
    )?;
    Ok(json!({
        "identical_query_texts_with_mixed_copy_eligibility": mixed_query_texts,
        "identical_fact_texts_with_mixed_copy_eligibility": mixed_fact_texts,
        "factorial_groups": groups.len(),
        "rows_per_cell": groups.len() * 16,
        "rows_per_group": 16 * roles.len() * assertions.len(),
        "exact_same_question_provenances_per_group": 16 * roles.len(),
        "exact_same_facts_roles_per_group": 16 * assertions.len(),
        "paired_binary_axes": ["name", "value", "fact_order", "mention_order"]
    }))
}

const FAMILIES: [&str; 4] = ["near", "far", "root_order", "right"];
const SIGNED_NAMES: [[&str; 3]; 4] = [
    ["Alice", "David", "Chris"],
    ["John", "Mary", "Kevin"],
    ["Sarah", "Thomas", "Linda"],
    ["Emma", "James", "Anna"],
];
const VALUES: [&str; 2] = ["blue cups", "green bowls"];
const RIVAL_VALUE: &str = "small cup";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

fn verify_roles(
    original: &Original<'_>,
    grade: &Grade,
    family: usize,
    query: &str,
    query_start: usize,
) -> Result<Vec<String>> {
    let [first, second] = grade.mentions.as_slice() else {
        return Err("exactly two independently addressed query mentions required".into());
    };
    let names = if grade.variant.mention_order == 0 {
        [&grade.focal_entity, &grade.rival_entity]
    } else {
        [&grade.rival_entity, &grade.focal_entity]
    };
    require(
        first.entity == *names[0]
            && second.entity == *names[1]
            && first.fact == "owns"
            && second.fact == "owns"
            && first.bytes[1] <= second.bytes[0]
            && first.tokens[1] <= second.tokens[0],
        "wrong ordered original query participants",
    )?;
    let role_sentence = |mention: &Mention| -> Result<String> {
        let name = &mention.entity;
        let (verb, opposite) = match mention.role.as_str() {
            "requested" => ("keep", "drop"),
            "excluded" => ("drop", "keep"),
            "incidental" => {
                let cue = [
                    "the catalog mentions",
                    "the source material also refers to",
                    "another record briefly describes",
                    "the older inventory has an entry for",
                ][family];
                return Ok(format!("{cue} {name}"));
            }
            _ => return Err("normal query uses an unresolved or unknown role".into()),
        };
        Ok(match family {
            0 => format!("please {verb} {name}"),
            1 => format!("please {verb} the item named in the earlier line for {name}"),
            2 => format!("please {verb} rather than {opposite} {name}"),
            _ => format!("for {name} please {verb} the item"),
        })
    };
    let (phrases, anchors) = if grade.category == "ambiguous" {
        let lead = " Copy exactly one item belonging to ";
        let middle = " or ";
        let end = ". The instruction leaves the choice unresolved.";
        require(
            first.role == "ambiguous"
                && second.role == "ambiguous"
                && query == format!("{lead}{}{middle}{}{end}", first.entity, second.entity),
            "unresolved query is not the exact ambiguous control",
        )?;
        let start = query_start + lead.len();
        (
            Vec::new(),
            [start, start + first.entity.len() + middle.len()],
        )
    } else {
        let lead = " Return only the requested inventory items. ";
        let phrases = [role_sentence(first)?, role_sentence(second)?];
        require(
            query == format!("{lead}{}; {}.", phrases[0], phrases[1]),
            "literal directives disagree with query-role labels",
        )?;
        let first_at = phrases[0]
            .find(&first.entity)
            .ok_or("first mention missing from query")?;
        let second_at = phrases[1]
            .find(&second.entity)
            .ok_or("second mention missing from query")?;
        let start = query_start + lead.len();
        let anchors = [start + first_at, start + phrases[0].len() + 2 + second_at];
        (phrases.into(), anchors)
    };
    for (mention, anchor) in [first, second].into_iter().zip(anchors) {
        let span = Span {
            bytes: mention.bytes,
            tokens: mention.tokens,
        };
        let literal = original.lookup(span, "query mention")?;
        require(
            literal.trim_start() == mention.entity
                && mention.bytes[1] == anchor + mention.entity.len(),
            "mention endpoint points at the wrong original occurrence",
        )?;
    }
    Ok(phrases)
}

fn verify_row(
    tokenizer: &ByteBpeTokenizer,
    blind: &Blind,
    grade: &Grade,
) -> Result<(Ownership, usize, [usize; 2])> {
    let original = Original::bind(tokenizer, blind, grade)?;
    let family = FAMILIES
        .iter()
        .position(|&family| family == grade.family)
        .ok_or("group identity: unknown wording family")?;
    let variants = grade.variant;
    require(
        [
            variants.name_order,
            variants.value_order,
            variants.fact_order,
            variants.mention_order,
        ]
        .into_iter()
        .all(|order| order <= 1),
        "group identity: non-binary edit factor",
    )?;
    let roster = SIGNED_NAMES
        .iter()
        .position(|names| {
            names[variants.name_order] == grade.focal_entity && names[2] == grade.rival_entity
        })
        .ok_or("group identity: unregistered TRAIN names")?;
    require(
        grade.group == format!("{}-{roster}", grade.family),
        "group identity disagrees with the TRAIN name roster and family",
    )?;
    for fact in &grade.facts {
        validate_fact(
            &original,
            fact,
            grade.category == "conflict" && fact.entity == grade.focal_entity,
        )?;
    }
    let marker = if grade.category == "ambiguous" {
        " Copy exactly one item belonging to "
    } else {
        " Return only the requested inventory items."
    };
    let query_start = original
        .text
        .find(marker)
        .ok_or("missing registered query boundary")?;
    let (context, query) = original.text.split_at(query_start);
    let directives = verify_roles(&original, grade, family, query, query_start)?;
    let focal_role = grade
        .mentions
        .iter()
        .find(|mention| mention.entity == grade.focal_entity)
        .ok_or("missing focal query occurrence")?
        .role
        .as_str();
    let rival_role = grade
        .mentions
        .iter()
        .find(|mention| mention.entity == grade.rival_entity)
        .ok_or("missing rival query occurrence")?
        .role
        .as_str();

    let focal_value = VALUES[variants.value_order];
    let rival = |fact: &&Fact| fact.entity == grade.rival_entity;
    let focal = |fact: &&Fact| fact.entity == grade.focal_entity;
    let focal_facts: Vec<_> = grade.facts.iter().filter(focal).collect();
    let rivals: Vec<_> = grade.facts.iter().filter(rival).collect();
    require(
        grade.facts.len() == focal_facts.len() + rivals.len()
            && rivals.len() == 1
            && rivals[0].value == RIVAL_VALUE
            && rivals[0].assertion == "direct"
            && grade.facts.iter().all(|fact| fact.fact == "owns"),
        "fixed affirmative rival or relation changed",
    )?;
    let focal_status = match focal_facts.as_slice() {
        [fact] if fact.value == focal_value => fact.assertion.as_str(),
        [old, new]
            if old.value == VALUES[1 - variants.value_order]
                && new.value == focal_value
                && new.assertion == "direct" =>
        {
            old.assertion.as_str()
        }
        _ => return Err("focal fact/value exchange shape is invalid".into()),
    };
    let validity = match grade.category.as_str() {
        "factorial" => {
            focal_facts.len() == 1
                && ["requested", "excluded", "incidental"].contains(&focal_role)
                && ["direct", "denied", "unendorsed_quote", "missing"].contains(&focal_status)
                && rival_role == "excluded"
        }
        "ambiguous" => {
            family == 0
                && focal_facts.len() == 1
                && focal_status == "direct"
                && focal_role == "ambiguous"
                && rival_role == "ambiguous"
        }
        "conflict" => {
            focal_facts.len() == 2
                && focal_status == "direct"
                && focal_role == "requested"
                && rival_role == "excluded"
        }
        "corrective" => {
            focal_facts.len() == 2
                && focal_status == "corrected"
                && focal_role == "requested"
                && rival_role == "excluded"
        }
        _ => false,
    };
    require(
        validity,
        "wrong assertion or occurrence shape for the claimed category",
    )?;
    let rival_index = grade
        .facts
        .iter()
        .position(|fact| fact.entity == grade.rival_entity)
        .ok_or("missing rival original fact")?;
    require(
        rival_index
            == if variants.fact_order == 0 {
                focal_facts.len()
            } else {
                0
            },
        "fact order disagrees with original addressed statements",
    )?;
    let mut rebuilt = String::from("Facts.");
    let mut clauses = Vec::new();
    for fact in &grade.facts {
        let sentence = assertion_text(
            fact,
            grade.category == "conflict" && fact.entity == grade.focal_entity,
        )?;
        let expected_end = rebuilt.len() + 1 + sentence.len();
        if let Some(occurrence) = fact.occurrence {
            require(
                occurrence.bytes[1] == expected_end,
                "fact points at the wrong original occurrence",
            )?;
        }
        rebuilt.push(' ');
        rebuilt.push_str(&sentence);
        rebuilt.push('.');
        clauses.push(sentence);
    }
    require(
        rebuilt == context,
        "original facts contain an unlabeled, altered or duplicate clause",
    )?;
    validate_eligible(tokenizer, &original, grade)?;
    let longest_prompt = grade.prefix.len();
    let longest_source = grade
        .eligible_sources
        .iter()
        .map(|source| source.tokens[1] - source.tokens[0])
        .max()
        .unwrap_or(0);
    Ok((
        Ownership {
            name: grade.focal_entity.clone(),
            value: focal_value.to_owned(),
            role: focal_role.to_owned(),
            assertion: focal_status.to_owned(),
            query: query.to_owned(),
            context: context.to_owned(),
            facts: clauses,
            directives,
            has_eligible_source: !grade.eligible_sources.is_empty(),
        },
        grade.eligible_sources.len(),
        [longest_prompt, longest_source],
    ))
}

fn main() -> Result<()> {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    let [tokenizer_path, blind_path, grade_path] = arguments.as_slice() else {
        return Err("usage: train-role-assertion-verify TOKENIZER BLIND GRADE".into());
    };
    let tokenizer_bytes = fs::read(Path::new(tokenizer_path))?;
    require(
        digest(&tokenizer_bytes) == TOKENIZER,
        "wrong ordinary tokenizer",
    )?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes).ok_or("invalid tokenizer")?;
    let blind_bytes = fs::read(Path::new(blind_path))?;
    let grade_bytes = fs::read(Path::new(grade_path))?;
    let blind: Vec<Blind> = serde_json::from_slice(&blind_bytes)?;
    let grade: Vec<Grade> = serde_json::from_slice(&grade_bytes)?;
    require(
        blind.len() == grade.len() && grade.len() == 3648,
        "wrong blind/grade TRAIN roster size",
    )?;
    let mut groups = BTreeMap::<String, Traces>::new();
    let mut census = BTreeMap::<String, usize>::new();
    let mut eligible = BTreeMap::<String, usize>::new();
    let mut cross = BTreeMap::<String, BTreeMap<String, usize>>::new();
    let mut prompts = BTreeSet::new();
    let mut prefixes = BTreeSet::new();
    let mut controls = BTreeSet::new();
    let mut maxima = [0, 0];
    for (index, (input, row)) in blind.iter().zip(&grade).enumerate() {
        let (shape, admitted, lengths) =
            verify_row(&tokenizer, input, row).map_err(|error| format!("row {index}: {error}"))?;
        require(
            prompts.insert(input.messages[0].content.as_str()) && prefixes.insert(&row.prefix),
            "duplicate original message or native prefix",
        )?;
        *census.entry(row.category.clone()).or_default() += 1;
        *eligible.entry(row.category.clone()).or_default() += admitted;
        for index in 0..maxima.len() {
            maxima[index] = maxima[index].max(lengths[index]);
        }
        if row.category == "factorial" {
            *cross
                .entry(shape.role.clone())
                .or_default()
                .entry(shape.assertion.clone())
                .or_default() += 1;
            let key = (row.variant, shape.role.clone(), shape.assertion.clone());
            require(
                groups
                    .entry(row.group.clone())
                    .or_default()
                    .insert(key, shape)
                    .is_none(),
                "group identity contains duplicate factorial coordinate",
            )?;
        } else {
            require(
                controls.insert((&row.category, &row.group, row.variant)),
                "combined control identity duplicated",
            )?;
        }
    }
    require(
        groups.len() == 16
            && census.get("factorial") == Some(&3072)
            && census.get("ambiguous") == Some(&64)
            && census.get("conflict") == Some(&256)
            && census.get("corrective") == Some(&256)
            && eligible.get("factorial") == Some(&256)
            && eligible.get("corrective") == Some(&256)
            && eligible.get("ambiguous") == Some(&0)
            && eligible.get("conflict") == Some(&0),
        "incomplete group, control or eligible-source denominator",
    )?;
    let exchange = check_exchange(&groups)?;
    let output = json!({
        "schema": "uor-r4.4392-independent-coverage/1", "split": "train",
        "rows": grade.len(), "role_occurrences": 2 * grade.len(),
        "focal_factorial_role_assertion": cross, "category_rows": census,
        "eligible_exact_original_to_eos_by_category": eligible,
        "maximum_prefix_ids": maxima[0], "maximum_eligible_original_ids": maxima[1],
        "exchange": exchange, "blind_sha256": digest(&blind_bytes),
        "grade_sha256": digest(&grade_bytes), "tokenizer_sha256": TOKENIZER
    });
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
