use crate::{
    dialogue, json_lines, pinned, require, sha, Result, CAP, EOS, HELD_ROSTER, TOKENIZER,
    TRAIN_ROLES, TRAIN_ROSTER, TRAIN_TAPE,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use uor_r4_tokenizer::ByteBpeTokenizer;

#[derive(Deserialize)]
pub(crate) struct Tape {
    pub id: usize,
    pub pair: usize,
    pub side: String,
    pub prefix: Vec<u16>,
    pub expected: Vec<u16>,
}
#[derive(Deserialize)]
struct Source {
    id: usize,
    pair: usize,
    side: String,
    role_messages: Vec<dialogue::RoleText>,
    original_target: String,
}
pub(crate) struct Example {
    pub tape: Tape,
    pub messages: Vec<dialogue::RoleText>,
    pub target: String,
    pub family: String,
    pub top_family: bool,
}
pub(crate) struct Intake {
    pub split: &'static str,
    pub examples: Vec<Example>,
    pub release_sha256: Option<String>,
    authorized_endpoints: Option<[String; 2]>,
}
impl Intake {
    pub(crate) fn check_endpoint(&self, arm: &str, pin: &str) -> Result<()> {
        if let Some(endpoints) = &self.authorized_endpoints {
            let index = match arm {
                "zero" => 0,
                "paired" => 1,
                _ => return Err("held release authorizes only the matched endpoints".into()),
            };
            require(
                endpoints[index] == pin,
                "held checkpoint differs from released TRAIN endpoint",
            )?;
        }
        Ok(())
    }
}
fn family(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn str_field<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value[key]
        .as_str()
        .ok_or_else(|| format!("missing {key}").into())
}
fn history(value: &Value) -> Result<Vec<String>> {
    serde_json::from_value(value["original_questions"].clone()).map_err(Into::into)
}
pub(crate) fn supported_target(example: &Example) -> Result<String> {
    let canonical = example.target.replace("\r\n", "\n").replace('\r', "\n");
    require(!canonical.trim().is_empty(), "missing original target")?;
    Ok(format!(" {}", canonical.trim()))
}

fn assemble(
    split: &'static str,
    mut examples: Vec<Example>,
    release_sha256: Option<String>,
) -> Result<Intake> {
    let pairs = if split == "train" { 89 } else { 26 };
    require(examples.len() == pairs * 2, "wrong split row count")?;
    let mut families = BTreeMap::<String, usize>::new();
    let mut seen_pairs = BTreeSet::new();
    for (i, row) in examples.iter().enumerate() {
        let tape = &row.tape;
        let earlier = (row.messages.len().saturating_sub(1)) / 2;
        require(
            tape.id == i + 1
                && row.messages.len() == 2 * earlier + 1
                && earlier > 0
                && tape.prefix.first() == Some(&0)
                && tape.prefix.len() < crate::CONTEXT
                && tape.prefix[1..]
                    .iter()
                    .all(|id| (1..4096).contains(id) && *id != 2)
                && tape.prefix.iter().filter(|&&id| id == EOS).count() == earlier
                && (2..=CAP).contains(&tape.expected.len())
                && tape.expected.last() == Some(&EOS)
                && tape.expected[..tape.expected.len() - 1]
                    .iter()
                    .all(|id| (3..4096).contains(id))
                && row.messages.iter().enumerate().all(|(j, m)| {
                    !m.content.trim().is_empty()
                        && m.role == if j % 2 == 0 { "user" } else { "assistant" }
                })
                && !row.family.is_empty(),
            format!("noncanonical role or target input row {}", tape.id),
        )?;
    }
    for pair in examples.chunks_exact(2) {
        let [a, b] = pair else {
            return Err("incomplete pair".into());
        };
        require(
            a.tape.side == "A"
                && b.tape.side == "B"
                && a.tape.pair == b.tape.pair
                && seen_pairs.insert(a.tape.pair)
                && a.family == b.family
                && a.messages.last() == b.messages.last()
                && a.tape.expected[0] != b.tape.expected[0],
            "pair identity, question, or original answer IDs disagree",
        )?;
        *families.entry(a.family.clone()).or_default() += 1;
    }
    let top = families
        .iter()
        .max_by_key(|(_, n)| *n)
        .ok_or("no question families")?;
    let (family_count, maximum) = if split == "train" { (16, 73) } else { (21, 3) };
    require(
        families.len() == family_count
            && *top.1 == maximum
            && families.values().filter(|&&n| n == maximum).count() == 1,
        "question-family registration mismatch",
    )?;
    for row in &mut examples {
        row.top_family = &row.family == top.0;
    }
    Ok(Intake {
        split,
        examples,
        release_sha256,
        authorized_endpoints: None,
    })
}

pub(crate) fn train(tape: &str, roles: &str) -> Result<Intake> {
    let tape: Vec<Tape> = json_lines(&pinned(tape, TRAIN_TAPE)?)?;
    let roles: Vec<Source> = json_lines(&pinned(roles, TRAIN_ROLES)?)?;
    require(
        tape.len() == roles.len(),
        "TRAIN tape and role metadata counts differ",
    )?;
    let mut examples = Vec::new();
    for (row, source) in tape.into_iter().zip(roles) {
        require(
            row.id == source.id
                && row.pair == source.pair
                && row.side == source.side
                && ![33, 120].contains(&row.pair),
            "TRAIN tape and roles mismatch",
        )?;
        let family = sha(family(
            &source
                .role_messages
                .last()
                .ok_or("missing final question")?
                .content,
        )
        .as_bytes());
        examples.push(Example {
            tape: row,
            messages: source.role_messages,
            target: source.original_target,
            family,
            top_family: false,
        });
    }
    assemble("train", examples, None)
}

fn rejoin_held(
    row: &Value,
    render: &dialogue::Render<'_>,
    id: usize,
    pair: usize,
    side: &str,
) -> Result<Example> {
    let questions = history(row)?;
    let messages: Vec<dialogue::RoleText> = serde_json::from_value(row["role_messages"].clone())?;
    let earlier: usize = row["turn"]
        .as_u64()
        .ok_or("missing original turn")?
        .try_into()?;
    let earlier = earlier.checked_sub(1).ok_or("missing earlier turns")?;
    require(
        earlier > 0 && messages.len() == earlier * 2 + 1 && questions.len() == earlier + 1,
        "missing original held history",
    )?;
    require(
        questions[1..]
            .iter()
            .zip(messages.iter().skip(2).step_by(2))
            .all(|(q, m)| q == &m.content),
        "held later user text differs from recorded questions",
    )?;
    let literal = &questions[earlier];
    require(
        sha(literal.as_bytes()) == str_field(row, "literal_question_sha256")?,
        "held literal question digest mismatch",
    )?;
    let answer = str_field(row, "original_target")?;
    require(
        !answer.is_empty() && answer != "CANNOTANSWER",
        "missing positive original held target",
    )?;
    let first = messages[0]
        .content
        .strip_suffix(&format!("\n\n{}", questions[0]))
        .and_then(|s| {
            s.strip_prefix(&format!(
                "{}\n{}\n\n",
                str_field(row, "original_article_title").ok()?,
                str_field(row, "original_section_title").ok()?
            ))
        })
        .ok_or("held passage has incomplete original framing")?;
    let start: usize = row["original_target_support_bytes"]["start"]
        .as_u64()
        .ok_or("missing support byte start")?
        .try_into()?;
    let end: usize = row["original_target_support_bytes"]["end"]
        .as_u64()
        .ok_or("missing support byte end")?
        .try_into()?;
    let scalar: usize = row["original_target_support_scalar_start"]
        .as_u64()
        .ok_or("missing support scalar")?
        .try_into()?;
    let matches = first
        .match_indices("\n\n")
        .filter(|(i, _)| {
            let body = &first[i + 2..];
            body.get(start..end) == Some(answer)
                && body
                    .get(..start)
                    .is_some_and(|leading| leading.chars().count() == scalar)
        })
        .count();
    require(
        matches == 1,
        "held positive source span does not rejoin uniquely",
    )?;
    let (prefix, expected) = render
        .encode(&messages, answer, earlier)?
        .map_err(|reason| format!("held role replay refused: {reason}"))?;
    require(
        row["prefix"] == serde_json::json!(prefix)
            && row["target"] == serde_json::json!(expected)
            && row["first_content_id"] == expected[0],
        "held original IDs differ from role re-encode",
    )?;
    let prefix: Vec<u16> = prefix
        .into_iter()
        .map(u16::try_from)
        .collect::<std::result::Result<_, _>>()?;
    let expected: Vec<u16> = expected
        .into_iter()
        .map(u16::try_from)
        .collect::<std::result::Result<_, _>>()?;
    Ok(Example {
        tape: Tape {
            id,
            pair,
            side: side.to_owned(),
            prefix,
            expected,
        },
        messages,
        target: answer.to_owned(),
        family: sha(family(literal).as_bytes()),
        top_family: false,
    })
}

pub(crate) fn held(
    split: &str,
    train: &str,
    tok: &str,
    release: &str,
    release_pin: &str,
) -> Result<Intake> {
    // This archive has one completed, cold-verified comparison. A different
    // experiment cannot use its own report to open this unit's reserved rows.
    const COMPLETED_TRAIN_COMPARISON: &str =
        "4cacb5f3e52ff3a69e8cff2d77efe4cde25f44ee87121e245267c544d4a708a9";
    // Release authentication deliberately precedes any attempt to open the held path.
    let auth: Value = serde_json::from_slice(&pinned(release, release_pin)?)?;
    require(
        auth["schema"] == "uor-r4-held-release/1"
            && auth["held_roster_sha256"] == HELD_ROSTER
            && auth["comparison_sha256"] == COMPLETED_TRAIN_COMPARISON
            && auth["train_first_both_correct_max"]
                .as_u64()
                .is_some_and(|n| n >= 1 && n <= 89),
        "held release does not authenticate a passed TRAIN opening gate",
    )?;
    let comparison_path = std::path::Path::new(release).with_file_name("comparison.json");
    let comparison: Value = serde_json::from_slice(&pinned(
        comparison_path,
        str_field(&auth, "comparison_sha256")?,
    )?)?;
    require(
        auth["decision"] == "release"
            && auth["lab"] == "codex"
            && comparison["schema"] == "uor-matched-human-comparison/1"
            && comparison["split"] == "train"
            && comparison["train_held_gate_met"] == true
            && comparison["train_first_both_correct_max"] == auth["train_first_both_correct_max"]
            && comparison["held_roster_sha256"] == HELD_ROSTER,
        "held release has no authenticated TRAIN comparison",
    )?;
    let train: Vec<Value> = json_lines(&pinned(train, TRAIN_ROSTER)?)?;
    let sealed_held: Vec<Value> = json_lines(&pinned(split, HELD_ROSTER)?)?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tok, TOKENIZER)?)
        .ok_or("invalid pinned tokenizer")?;
    let render = dialogue::Render::new(&tok)?;
    let inventories =
        |rows: &[Value]| -> Result<(BTreeSet<String>, BTreeSet<String>, BTreeSet<String>)> {
            let (mut targets, mut earlier, mut components) =
                (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
            for side in rows.iter().flat_map(|pair| [&pair["a"], &pair["b"]]) {
                let mut questions = history(side)?;
                targets.insert(family(&questions.pop().ok_or("missing target question")?));
                earlier.extend(questions.iter().map(|q| family(q)));
                require(
                    components.insert(str_field(side, "component_sha256")?.to_owned()),
                    "duplicate source component",
                )?;
            }
            Ok((targets, earlier, components))
        };
    let (tt, te, tc) = inventories(&train)?;
    let (ht, he, hc) = inventories(&sealed_held)?;
    require(
        tt.len() == 18
            && ht.len() == 21
            && tc.len() == 202
            && hc.len() == 52
            && tt.is_disjoint(&ht)
            && tt.is_disjoint(&he)
            && ht.is_disjoint(&te)
            && tc.is_disjoint(&hc),
        "held component/wording/chronology exclusion violated",
    )?;
    let mut examples = Vec::new();
    for record in sealed_held {
        let pair: usize = record["pair"]
            .as_u64()
            .ok_or("missing held pair identity")?
            .try_into()?;
        for side in ["A", "B"] {
            examples.push(rejoin_held(
                &record[side.to_ascii_lowercase()],
                &render,
                examples.len() + 1,
                pair,
                side,
            )?);
        }
    }
    let mut result = assemble("held", examples, Some(release_pin.to_owned()))?;
    result.authorized_endpoints = Some([
        str_field(&comparison, "zero_artifact_sha256")?.to_owned(),
        str_field(&comparison, "paired_artifact_sha256")?.to_owned(),
    ]);
    Ok(result)
}
