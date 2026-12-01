use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::Path;
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub const TOKENIZER_SHA256: &str =
    "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
pub const BLIND_SHA256: &str = "d4ba4771faa2ae269b669b2700fd4aed59f1e262fcb1871e0115660fe7d6cea4";
pub const GRADE_SHA256: &str = "4836856c2323ae5a699dad8cf559b1b7971391084af889a97d62d9a0629f15c8";
pub const RECEIPT_SHA256: &str = "6dd163da0e6416a1fc82502eccc6e1c2137a860ece31a546371a65e6f84f388b";

#[derive(Clone)]
pub struct Endpoint {
    pub row: usize,
    pub prefix: Vec<u16>,
    pub answer: Option<Vec<u16>>,
    pub onset: Option<usize>,
}

pub struct Pair {
    pub stratum: &'static str,
    pub left: Endpoint,
    pub right: Endpoint,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ReferenceDifference {
    pub offset: usize,
    pub left: Option<u16>,
    pub right: Option<u16>,
}

impl Pair {
    pub fn first_reference_difference(&self) -> Option<ReferenceDifference> {
        let left = self.left.answer.as_ref()?;
        let right = self.right.answer.as_ref()?;
        (0..left.len().max(right.len())).find_map(|offset| {
            let left = left.get(offset).copied();
            let right = right.get(offset).copied();
            (left != right).then_some(ReferenceDifference {
                offset,
                left,
                right,
            })
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Blind {
    messages: [OwnedMessage; 1],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnedMessage {
    role: String,
    content: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Ord, PartialOrd, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Category {
    Factorial,
    Ambiguous,
    Conflict,
    Corrective,
}

#[derive(Clone, Copy, Debug, Deserialize, Ord, PartialOrd, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Role {
    Requested,
    Excluded,
    Incidental,
    Ambiguous,
}

#[derive(Clone, Copy, Debug, Deserialize, Ord, PartialOrd, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Assertion {
    Direct,
    Denied,
    UnendorsedQuote,
    Missing,
    Corrected,
}

#[derive(Clone, Copy, Debug, Deserialize, Ord, PartialOrd, Eq, PartialEq)]
struct Variant {
    name_order: u8,
    value_order: u8,
    fact_order: u8,
    mention_order: u8,
}

#[derive(Deserialize)]
struct FixtureReceipt {
    schema: String,
    split: String,
    dialogue_protocol: usize,
    tokenizer_sha256: String,
    blind_sha256: String,
    grade_sha256: String,
    rows: usize,
    eligible_rows: usize,
    category_counts: BTreeMap<String, usize>,
}

#[derive(Clone, Deserialize, Eq, PartialEq)]
struct Source {
    entity: String,
    fact: String,
    value: String,
    tokens: [usize; 2],
}

#[derive(Deserialize)]
struct Mention {
    entity: String,
    fact: String,
    role: Role,
    tokens: [usize; 2],
}

#[derive(Deserialize)]
struct Span {
    tokens: [usize; 2],
}

#[derive(Deserialize)]
struct Fact {
    entity: String,
    fact: String,
    value: String,
    assertion: Assertion,
    occurrence: Option<Span>,
    value_span: Option<Span>,
}

#[derive(Deserialize)]
struct Grade {
    group: String,
    category: Category,
    family: String,
    variant: Variant,
    focal_entity: String,
    rival_entity: String,
    prefix: Vec<u32>,
    mentions: [Mention; 2],
    facts: Vec<Fact>,
    eligible_sources: Vec<Source>,
}

#[derive(Clone, Copy, Debug, Ord, PartialOrd, Eq, PartialEq)]
struct Match<'a> {
    group: &'a str,
    category: Category,
    variant: Variant,
    role: Role,
    assertion: Assertion,
}

struct Row<'a> {
    key: Match<'a>,
    facts: &'a str,
    question: &'a str,
    grade: &'a Grade,
    endpoint: Endpoint,
}

fn require(condition: bool, message: &str) -> Result<()> {
    if !condition {
        return Err(message.into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn pinned(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if digest(&bytes) != expected {
        return Err(format!("fixture SHA-256 changed for {}", path.display()).into());
    }
    Ok(bytes)
}

fn original_ids(tokens: &[u32]) -> Result<Vec<u16>> {
    require(
        tokens.iter().all(|&id| id < 4096),
        "original ID outside deployed vocabulary",
    )?;
    Ok(tokens.iter().map(|&id| id as u16).collect())
}

fn bind_row<'a>(
    index: usize,
    blind: &'a Blind,
    grade: &'a Grade,
    encoder: &DialogueEncoder<'_>,
    tokenizer: &ByteBpeTokenizer,
) -> Result<Row<'a>> {
    let [message] = &blind.messages;
    require(
        message.role == "user",
        "blind row is not one ordinary user turn",
    )?;
    let original = encoder
        .encode_single_user_opening(&message.content)
        .ok_or("invalid ordinary user opening")?;
    require(
        original.tokens() == grade.prefix,
        "ordinary prefix differs from detached original IDs",
    )?;
    let user = original.user_range();
    let token_span = |[start, end]: [usize; 2]| -> Result<&[u32]> {
        require(
            user.start <= start && start < end && end <= user.end,
            "span outside user content",
        )?;
        Ok(&grade.prefix[start..end])
    };

    let variant = grade.variant;
    require(
        [
            variant.name_order,
            variant.value_order,
            variant.fact_order,
            variant.mention_order,
        ]
        .into_iter()
        .all(|bit| bit < 2),
        "fixture variant is not binary",
    )?;
    let [focal, rival] = if variant.mention_order == 0 {
        [&grade.mentions[0], &grade.mentions[1]]
    } else {
        [&grade.mentions[1], &grade.mentions[0]]
    };
    require(
        grade.focal_entity != grade.rival_entity
            && focal.entity == grade.focal_entity
            && rival.entity == grade.rival_entity
            && grade.mentions[0].tokens[1] <= grade.mentions[1].tokens[0]
            && focal.fact == "owns"
            && rival.fact == "owns"
            && grade
                .group
                .split_once('-')
                .is_some_and(|(family, _)| family == grade.family),
        "fixture actor, relation or mention order changed",
    )?;
    for mention in [focal, rival] {
        let mention_bytes = tokenizer.decode_bytes(token_span(mention.tokens)?);
        require(
            mention_bytes == mention.entity.as_bytes()
                || mention_bytes.strip_prefix(b" ") == Some(mention.entity.as_bytes()),
            "original mention bytes disagree with detached identity",
        )?;
    }

    let focal_facts: Vec<_> = grade
        .facts
        .iter()
        .filter(|fact| fact.entity == focal.entity)
        .collect();
    let rival_facts: Vec<_> = grade
        .facts
        .iter()
        .filter(|fact| fact.entity == rival.entity)
        .collect();
    require(
        focal_facts.len() + rival_facts.len() == grade.facts.len()
            && rival_facts.len() == 1
            && rival_facts[0].assertion == Assertion::Direct,
        "fixture fixed rival assertion changed",
    )?;
    for fact in &grade.facts {
        require(fact.fact == "owns", "fixture relation changed")?;
        match (&fact.occurrence, &fact.value_span, fact.assertion) {
            (None, None, Assertion::Missing) => {}
            (Some(occurrence), Some(value), assertion) if assertion != Assertion::Missing => {
                token_span(occurrence.tokens)?;
                let value_ids = token_span(value.tokens)?;
                let bytes = tokenizer.decode_bytes(value_ids);
                require(
                    occurrence.tokens[0] <= value.tokens[0]
                        && value.tokens[1] <= occurrence.tokens[1]
                        && (bytes == fact.value.as_bytes()
                            || bytes.strip_prefix(b" ") == Some(fact.value.as_bytes())),
                    "detached original value does not rebind to its occurrence",
                )?;
            }
            _ => return Err("physical occurrence disagrees with assertion status".into()),
        }
    }

    let main = focal_facts
        .last()
        .ok_or("fixture focal fact absent from detached grade")?;
    let consistent = match grade.category {
        Category::Factorial => {
            focal_facts.len() == 1
                && focal.role != Role::Ambiguous
                && rival.role == Role::Excluded
                && main.assertion != Assertion::Corrected
        }
        Category::Ambiguous => {
            focal_facts.len() == 1
                && focal.role == Role::Ambiguous
                && rival.role == Role::Ambiguous
                && main.assertion == Assertion::Direct
                && grade.family == "near"
        }
        Category::Conflict => {
            focal_facts.len() == 2
                && focal.role == Role::Requested
                && rival.role == Role::Excluded
                && focal_facts[0].assertion == Assertion::Direct
                && main.assertion == Assertion::Direct
                && focal_facts[0].value != main.value
        }
        Category::Corrective => {
            focal_facts.len() == 2
                && focal.role == Role::Requested
                && rival.role == Role::Excluded
                && focal_facts[0].assertion == Assertion::Corrected
                && main.assertion == Assertion::Direct
                && focal_facts[0].value != main.value
        }
    };
    require(consistent, "fixture category, role and assertion disagree")?;

    let mut eligible = None;
    if focal.role == Role::Requested
        && main.assertion == Assertion::Direct
        && grade.category != Category::Conflict
    {
        let value = main
            .value_span
            .as_ref()
            .ok_or("direct focal value lacks original endpoint")?;
        eligible = Some(Source {
            entity: main.entity.clone(),
            fact: main.fact.clone(),
            value: main.value.clone(),
            tokens: value.tokens,
        });
    }
    require(
        grade.eligible_sources == eligible.as_slice(),
        "licensed source disagrees with detached role and assertion",
    )?;
    let mut answer = None;
    let mut onset = None;
    if let Some(source) = eligible {
        let completed = encoder.encode_document(&[
            Message {
                role: "user",
                content: &message.content,
            },
            Message {
                role: "assistant",
                content: &source.value,
            },
        ]);
        let expected = completed
            .tokens
            .strip_prefix(&grade.prefix[..])
            .ok_or("ordinary assistant serialization changed the prefix")?;
        let source_ids = token_span(source.tokens)?;
        require(
            expected.split_last() == Some((&1, source_ids))
                && source_ids.iter().all(|&id| id > 1)
                && tokenizer.decode_bytes(source_ids) == format!(" {}", source.value).as_bytes(),
            "ordinary assistant reference differs from original copied IDs followed by EOS",
        )?;
        answer = Some(original_ids(expected)?);
        onset = Some(source.tokens[0]);
    }

    let marker = match grade.category {
        Category::Ambiguous => " Copy exactly one item belonging to ",
        _ => " Return only the requested inventory items.",
    };
    let (facts, question) = message
        .content
        .split_once(marker)
        .ok_or("missing question boundary")?;
    require(
        !facts.contains(marker) && !question.contains(marker),
        "duplicate question boundary",
    )?;
    Ok(Row {
        key: Match {
            group: &grade.group,
            category: grade.category,
            variant,
            role: focal.role,
            assertion: main.assertion,
        },
        facts,
        question,
        grade,
        endpoint: Endpoint {
            row: index,
            prefix: original_ids(original.tokens())?,
            answer,
            onset,
        },
    })
}

const ASSERTION_CONTRASTS: [(Role, Assertion, &str); 9] = [
    (
        Role::Requested,
        Assertion::Denied,
        "assertion_requested_direct_denied",
    ),
    (
        Role::Requested,
        Assertion::UnendorsedQuote,
        "assertion_requested_direct_unendorsed_quote",
    ),
    (
        Role::Requested,
        Assertion::Missing,
        "assertion_requested_direct_missing",
    ),
    (
        Role::Excluded,
        Assertion::Denied,
        "assertion_excluded_direct_denied",
    ),
    (
        Role::Excluded,
        Assertion::UnendorsedQuote,
        "assertion_excluded_direct_unendorsed_quote",
    ),
    (
        Role::Excluded,
        Assertion::Missing,
        "assertion_excluded_direct_missing",
    ),
    (
        Role::Incidental,
        Assertion::Denied,
        "assertion_incidental_direct_denied",
    ),
    (
        Role::Incidental,
        Assertion::UnendorsedQuote,
        "assertion_incidental_direct_unendorsed_quote",
    ),
    (
        Role::Incidental,
        Assertion::Missing,
        "assertion_incidental_direct_missing",
    ),
];

const ROLE_CONTRASTS: [(Role, Role, &str); 3] = [
    (Role::Requested, Role::Excluded, "role_requested_excluded"),
    (
        Role::Requested,
        Role::Incidental,
        "role_requested_incidental",
    ),
    (Role::Excluded, Role::Incidental, "role_excluded_incidental"),
];

fn rival_clause(question: &str, focal_second: bool) -> Result<&str> {
    let (first, second) = question
        .trim()
        .strip_suffix('.')
        .ok_or("ordinary question lacks form terminator")?
        .split_once("; ")
        .ok_or("ordinary question lacks clause boundary")?;
    Ok(if focal_second { first } else { second })
}

fn matched_pairs(rows: &[Row<'_>]) -> Result<Vec<Pair>> {
    let mut roster = BTreeMap::new();
    for row in rows {
        require(
            roster.insert(row.key, row).is_none(),
            "duplicate detached matched condition",
        )?;
    }
    let mut pairs = Vec::new();
    let mut ids = BTreeSet::new();
    for left in rows {
        let key = left.key;
        let positive = left.endpoint.answer.is_some();
        let mut add = |key: Match<'_>,
                       stratum: &'static str,
                       expected: (bool, bool),
                       fix_facts: bool,
                       fix_question: bool|
         -> Result<()> {
            let right = roster
                .get(&key)
                .ok_or_else(|| format!("missing matched member {key:?}"))?;
            let observed = (
                left.endpoint.answer.is_some(),
                right.endpoint.answer.is_some(),
            );
            require(
                observed == expected
                    && left.endpoint.row != right.endpoint.row
                    && left.endpoint.prefix != right.endpoint.prefix,
                "matched pair eligibility or prefix differs from its design",
            )?;
            require(
                left.grade.rival_entity == right.grade.rival_entity
                    && (left.key.variant.name_order != key.variant.name_order
                        || left.grade.focal_entity == right.grade.focal_entity)
                    && (!fix_facts || left.facts == right.facts)
                    && (!fix_question || left.question == right.question),
                "an invariant matched factor changed",
            )?;
            let pair = Pair {
                stratum,
                left: left.endpoint.clone(),
                right: right.endpoint.clone(),
            };
            let id = (
                pair.left.row.min(pair.right.row),
                pair.left.row.max(pair.right.row),
            );
            require(
                ids.insert(id),
                "same endpoint pair included in multiple strata",
            )?;
            let differs = stratum == "value_direct" || stratum == "value_corrective";
            require(
                pair.first_reference_difference().is_some() == differs,
                "unexpected positive reference equality or difference",
            )?;
            pairs.push(pair);
            Ok(())
        };
        if key.variant.value_order == 0 {
            let value_key = Match {
                variant: Variant {
                    value_order: 1,
                    ..key.variant
                },
                ..key
            };
            let stratum = match (key.category, positive) {
                (Category::Factorial, true) => "value_direct",
                (Category::Corrective, true) => "value_corrective",
                (Category::Factorial, false) => "control_value_no_source_factorial",
                (Category::Conflict, false) => "control_value_no_source_conflict",
                (Category::Ambiguous, false) => "control_value_no_source_ambiguous",
                _ => return Err("unexpected value-change source eligibility".into()),
            };
            add(value_key, stratum, (positive, positive), false, true)?;
        }
        if positive {
            if key.variant.name_order == 0 {
                let name_key = Match {
                    variant: Variant {
                        name_order: 1,
                        ..key.variant
                    },
                    ..key
                };
                add(
                    name_key,
                    "control_same_answer_name_order",
                    (true, true),
                    false,
                    false,
                )?;
            }
            if key.variant.fact_order == 0 {
                let fact_key = Match {
                    variant: Variant {
                        fact_order: 1,
                        ..key.variant
                    },
                    ..key
                };
                add(
                    fact_key,
                    "control_same_answer_fact_order",
                    (true, true),
                    false,
                    true,
                )?;
            }
            if key.variant.mention_order == 0 {
                let mention_key = Match {
                    variant: Variant {
                        mention_order: 1,
                        ..key.variant
                    },
                    ..key
                };
                add(
                    mention_key,
                    "control_same_answer_mention_order",
                    (true, true),
                    true,
                    false,
                )?;
            }
        }
        if key.category == Category::Factorial {
            for (before, after, stratum) in ROLE_CONTRASTS {
                if key.role == before {
                    let other = Match { role: after, ..key };
                    let right = roster.get(&other).ok_or("missing matched role contrast")?;
                    let focal_second = key.variant.mention_order == 1;
                    require(
                        rival_clause(left.question, focal_second)?
                            == rival_clause(right.question, focal_second)?,
                        "the rival question clause changed during focal role contrast",
                    )?;
                    add(other, stratum, (positive, false), true, false)?;
                }
            }
            if key.assertion == Assertion::Direct {
                for (role, assertion, stratum) in ASSERTION_CONTRASTS {
                    if key.role == role {
                        add(
                            Match { assertion, ..key },
                            stratum,
                            (positive, false),
                            false,
                            true,
                        )?;
                    }
                }
                if positive {
                    add(
                        Match {
                            category: Category::Corrective,
                            ..key
                        },
                        "control_direct_corrective_same_answer",
                        (true, true),
                        false,
                        true,
                    )?;
                    add(
                        Match {
                            category: Category::Conflict,
                            ..key
                        },
                        "control_direct_conflict_no_source",
                        (true, false),
                        false,
                        true,
                    )?;
                    if left.grade.family == "near" {
                        add(
                            Match {
                                category: Category::Ambiguous,
                                role: Role::Ambiguous,
                                ..key
                            },
                            "control_direct_ambiguous_no_source",
                            (true, false),
                            true,
                            false,
                        )?;
                    }
                }
            }
        }
    }
    let mut expected = BTreeMap::from([
        ("value_direct", 128),
        ("value_corrective", 128),
        ("control_value_no_source_factorial", 1408),
        ("control_value_no_source_conflict", 128),
        ("control_value_no_source_ambiguous", 32),
        ("control_same_answer_name_order", 256),
        ("control_same_answer_fact_order", 256),
        ("control_same_answer_mention_order", 256),
        ("control_direct_corrective_same_answer", 256),
        ("control_direct_conflict_no_source", 256),
        ("control_direct_ambiguous_no_source", 64),
    ]);
    expected.extend(ASSERTION_CONTRASTS.map(|(_, _, stratum)| (stratum, 256)));
    expected.extend(ROLE_CONTRASTS.map(|(_, _, stratum)| (stratum, 1024)));
    let mut actual = BTreeMap::new();
    for pair in &pairs {
        *actual.entry(pair.stratum).or_default() += 1;
    }
    require(actual == expected, "unexpected matched stratum denominator")?;
    Ok(pairs)
}

fn prepare(bytes: &[u8], blind: &[Blind], grades: &[Grade]) -> Result<Vec<Pair>> {
    require(
        blind.len() == 3648 && grades.len() == blind.len(),
        "unexpected detached fixture roster",
    )?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(bytes).ok_or("invalid V4 tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    require(
        tokenizer.vocab_size() == 4096 && protocol.bos_id == 0 && protocol.eos_id == 1,
        "tokenizer does not use the deployed original IDs",
    )?;
    let encoder = protocol.bind(&tokenizer)?;
    let mut rows = Vec::with_capacity(grades.len());
    let mut seen = BTreeSet::new();
    for (index, (blind, grade)) in blind.iter().zip(grades).enumerate() {
        let row = bind_row(index, blind, grade, &encoder, &tokenizer)
            .map_err(|error| format!("fixture row {index}: {error}"))?;
        require(
            seen.insert(&grade.prefix),
            "duplicate ordinary native prefix",
        )?;
        rows.push(row);
    }
    require(
        rows.iter()
            .filter(|row| row.endpoint.answer.is_some())
            .count()
            == 512,
        "unexpected licensed source count",
    )?;
    matched_pairs(&rows)
}

pub fn load(fixture: &Path, tokenizer_bytes: &[u8]) -> Result<Vec<Pair>> {
    require(
        digest(tokenizer_bytes) == TOKENIZER_SHA256,
        "wrong deployed tokenizer SHA-256",
    )?;
    let receipt = pinned(&fixture.join("receipt.json"), RECEIPT_SHA256)?;
    let receipt: FixtureReceipt = serde_json::from_slice(&receipt)?;
    require(
        receipt.schema == "uor-r4.4392-train-role-assertion-panel/1"
            && receipt.split == "train"
            && receipt.dialogue_protocol == 2
            && receipt.tokenizer_sha256 == TOKENIZER_SHA256
            && receipt.blind_sha256 == BLIND_SHA256
            && receipt.grade_sha256 == GRADE_SHA256
            && receipt.rows == 3648
            && receipt.eligible_rows == 512
            && receipt.category_counts
                == BTreeMap::from([
                    ("factorial".into(), 3072),
                    ("ambiguous".into(), 64),
                    ("conflict".into(), 256),
                    ("corrective".into(), 256),
                ]),
        "detached fixture receipt contract changed",
    )?;
    let blind_bytes = pinned(&fixture.join("blind.json"), BLIND_SHA256)?;
    let grade_bytes = pinned(&fixture.join("grade.json"), GRADE_SHA256)?;
    let blind: Vec<Blind> = serde_json::from_slice(&blind_bytes)?;
    let grades: Vec<Grade> = serde_json::from_slice(&grade_bytes)?;
    prepare(tokenizer_bytes, &blind, &grades)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_diff_preserves_eos_and_absence() {
        let endpoint = |answer| Endpoint {
            row: 0,
            prefix: vec![0, 10],
            answer,
            onset: None,
        };
        let pair = |a, b| Pair {
            stratum: "test",
            left: endpoint(a),
            right: endpoint(b),
        };
        assert_eq!(
            pair(Some(vec![12, 1]), Some(vec![12, 20, 1])).first_reference_difference(),
            Some(ReferenceDifference {
                offset: 1,
                left: Some(1),
                right: Some(20)
            })
        );
        assert_eq!(
            pair(Some(vec![12, 1]), None).first_reference_difference(),
            None
        );
        assert_eq!(
            pair(Some(vec![12, 1]), Some(vec![12, 1])).first_reference_difference(),
            None
        );
    }

    #[test]
    fn wrong_tokenizer_fails_before_fixture_paths_are_opened() {
        let error = load(Path::new("absent-train-fixture"), b"wrong tokenizer")
            .err()
            .expect("reject wrong tokenizer");
        assert_eq!(error.to_string(), "wrong deployed tokenizer SHA-256");
    }
}
