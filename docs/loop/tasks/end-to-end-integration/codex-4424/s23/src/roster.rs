//! S23 public development corpus. All facts and the question are ordinary, separate user turns.
//! The two tasks deliberately use the same value vocabulary per article. TRAIN and DEV source
//! names and values are disjoint; roles and literal-key templates are shared by design.
use std::collections::BTreeSet;

use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const NAMES: [[&str; 4]; 5] = [
    ["Deirdra", "Corwin", "Talwen", "Garvin"],
    ["Nasrin", "Velmar", "Helwin", "Brenlen"],
    ["Merelle", "Jorlin", "Seldra", "Edrin"],
    ["Ilmar", "Norlen", "Renwin", "Pernell"],
    ["Jorwen", "Ulmar", "Endrin", "Kelmar"],
];
const VALUES: [[&str; 4]; 5] = [
    ["bracelet", "cereal", "radio", "flashlight"],
    ["magnet", "candle", "yogurt", "notebook"],
    ["camera", "glove", "bandage", "waffle"],
    ["cushion", "folder", "cactus", "melon"],
    ["pastry", "violin", "cable", "drum"],
];
const SLOTS: [&str; 4] = ["job", "home", "pet", "car"];

#[derive(Clone, Debug)]
pub struct Row {
    pub id: String,
    pub split: &'static str,
    pub task: &'static str,
    pub article: usize,
    pub load: usize,
    pub form: &'static str,
    pub swapped: bool,
    pub reversed: bool,
    pub side: usize,
    pub turns: Vec<String>,
    pub tokens: Vec<u16>,
    /// Original zero-based cache step for the last BPE piece of each named person or slot.
    pub actor_steps: Vec<usize>,
    /// Original cache step for the one-token value. Its stored key comes from the previous step.
    pub value_steps: Vec<usize>,
    /// Source values in canonical key order (target side, partner 1-side, distractors 2/3).
    pub values: Vec<String>,
    pub query_step: usize,
    pub suffix_step: usize,
    pub boundary_step: usize,
    /// Raw decoded strings. Exact bytes including punctuation plus natural EOS are required.
    pub expected: Vec<String>,
}

fn checked_tokens(ids: Vec<u32>) -> Result<Vec<u16>, String> {
    ids.into_iter()
        .map(|x| u16::try_from(x).map_err(|e| e.to_string()))
        .collect()
}

fn only_span(hay: &[u16], needle: &[u16]) -> Result<usize, String> {
    if needle.is_empty() {
        return Err("empty token span".into());
    }
    let mut hits = hay
        .windows(needle.len())
        .enumerate()
        .filter(|(_, w)| *w == needle);
    match (hits.next(), hits.next()) {
        (Some((i, _)), None) => Ok(i),
        _ => Err("expected one token-aligned occurrence in the specified turn".into()),
    }
}

fn source_word(tok: &ByteBpeTokenizer, text: &str) -> Result<Vec<u16>, String> {
    checked_tokens(tok.encode(&format!(" {text}")))
}

fn question(task: &str, form: &str, split: &str, key: &str, side: usize) -> (String, String) {
    if form == "literal" {
        return (format!("{key}?"), key.into());
    }
    if task == "actor" {
        let q = if split == "train" {
            format!("What did {key} carry?")
        } else {
            format!("Which object was {key} carrying?")
        };
        return (q, key.into());
    }
    match (split, side) {
        ("train", 0) => ("What is my current job?".into(), "job".into()),
        ("train", _) => ("Where is my current home?".into(), "home".into()),
        (_, 0) => (
            "Which occupation did I mention?".into(),
            "occupation".into(),
        ),
        (_, _) => ("Where did I say I live?".into(), "live".into()),
    }
}

fn accepted(task: &str, key: &str, value: &str) -> Vec<String> {
    let mut surfaces = vec![format!("{value}.")];
    match (task, key) {
        ("actor", _) => {
            surfaces.push(format!("The {value}."));
            surfaces.push(format!("{key} carried the {value}."));
        }
        ("slot", "job") => surfaces.push(format!("Your job is {value}.")),
        ("slot", "home") => {
            surfaces.push(format!("Your home is {value}."));
            surfaces.push(format!("You live in {value}."));
        }
        _ => unreachable!("the two registered slot targets are job and home"),
    }
    surfaces
        .into_iter()
        .flat_map(|s| [format!(" {s}"), s])
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn make_row(
    tok: &ByteBpeTokenizer,
    split: &'static str,
    task: &'static str,
    article: usize,
    load: usize,
    form: &'static str,
    swapped: bool,
    reversed: bool,
    side: usize,
) -> Result<Row, String> {
    let id = format!(
        "{split}-{task}-{article}-{load}-{form}-a{}-r{}-q{side}",
        u8::from(swapped),
        u8::from(reversed)
    );
    let keys = if task == "actor" {
        &NAMES[article]
    } else {
        &SLOTS
    };
    let mut values: Vec<_> = VALUES[article][..load]
        .iter()
        .map(|v| (*v).to_owned())
        .collect();
    if swapped {
        values.swap(0, 1);
    }
    let mut order = if load == 2 {
        vec![0, 1]
    } else {
        vec![0, 2, 3, 1]
    };
    if reversed {
        order.reverse();
    }
    let mut turns: Vec<_> = order
        .iter()
        .map(|&j| {
            if task == "actor" {
                format!("{} carried the {}.", keys[j], values[j])
            } else {
                format!("My current {} is {}.", keys[j], values[j])
            }
        })
        .collect();
    let (q, cue) = question(task, form, split, keys[side], side);
    turns.push(q);
    let messages: Vec<_> = turns
        .iter()
        .map(|s| Message {
            role: "user",
            content: s,
        })
        .collect();
    let protocol = DialogueProtocol::literal_roles_v2(tok).map_err(|e| e.to_string())?;
    let enc = protocol.bind(tok).map_err(|e| e.to_string())?;
    let (full, q_range) = enc.encode_assistant_prefix_with_user_range(&messages);
    if full.emitted_turns != load + 1 || full.special_token_occurrences != 0 {
        return Err(format!("invalid dialogue prefix in {id}"));
    }
    let q_range = q_range.ok_or("question has no range")?;
    let tokens = checked_tokens(full.tokens)?;
    let mut actor_steps = vec![0; load];
    let mut value_steps = vec![0; load];
    for (i, &j) in order.iter().enumerate() {
        // Resolve the original user's token range through the same native serializer. Verify
        // this prefix's content matches the corresponding original passage bytes and positions.
        let (partial, range) = enc.encode_assistant_prefix_with_user_range(&messages[..=i]);
        let range = range.ok_or("source has no range")?;
        let partial = checked_tokens(partial.tokens)?;
        let content = source_word(tok, &turns[i])?;
        if partial[..range.end] != tokens[..range.end] || tokens[range.clone()] != content {
            return Err(format!("source turn tokenization drift at {id}:{j}"));
        }
        let name = source_word(tok, keys[j])?;
        let value = source_word(tok, &values[j])?;
        if value.len() != 1 || (task == "actor" && name.len() != 4) {
            return Err(format!(
                "target pieces differ from the fixed design at {id}:{j}"
            ));
        }
        actor_steps[j] = range.start + only_span(&content, &name)? + name.len() - 1;
        value_steps[j] = range.start + only_span(&content, &value)?;
        if actor_steps[j] >= value_steps[j] - 1 {
            return Err("key/value stages overlap".into());
        }
    }
    let cue = source_word(tok, &cue)?;
    let query_step = q_range.start + only_span(&tokens[q_range.clone()], &cue)? + cue.len() - 1;
    let suffix_step = q_range.end - 1;
    let boundary_step = tokens.len() - 1;
    if !(query_step < suffix_step && suffix_step < boundary_step) {
        return Err(format!(
            "unseparated cue, final punctuation, or assistant boundary in {id}"
        ));
    }
    let expected = accepted(task, keys[side], &values[side]);
    Ok(Row {
        id,
        split,
        task,
        article,
        load,
        form,
        swapped,
        reversed,
        side,
        turns,
        tokens,
        actor_steps,
        value_steps,
        values,
        query_step,
        suffix_step,
        boundary_step,
        expected,
    })
}

pub fn rows_for_split(tok: &ByteBpeTokenizer, split: &str) -> Result<Vec<Row>, String> {
    let (split, articles) = match split {
        "train" => ("train", 0..2),
        "dev" => ("dev", 2..5),
        _ => return Err("public S23 roster has TRAIN and DEV splits".into()),
    };
    let mut out = Vec::new();
    for task in ["actor", "slot"] {
        for article in articles.clone() {
            for load in [2, 4] {
                for form in ["literal", "paraphrase"] {
                    for swapped in [false, true] {
                        for reversed in [false, true] {
                            for side in [0, 1] {
                                out.push(make_row(
                                    tok, split, task, article, load, form, swapped, reversed, side,
                                )?);
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(out)
}

pub fn rows(tok: &ByteBpeTokenizer) -> Result<Vec<Row>, String> {
    let mut out = rows_for_split(tok, "train")?;
    out.extend(rows_for_split(tok, "dev")?);
    let ids: BTreeSet<_> = out.iter().map(|r| &r.id).collect();
    if ids.len() != out.len() || out.len() != 320 {
        return Err("duplicate or missing S23 row".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roster_names_and_values_are_disjoint() {
        let mut words = BTreeSet::new();
        for i in 0..5 {
            for word in NAMES[i].into_iter().chain(VALUES[i]) {
                assert!(words.insert(word.to_lowercase()));
            }
        }
        assert_eq!(words.len(), 40);
    }

    #[test]
    fn dev_paraphrases_differ_from_training_and_literal_is_a_key_query() {
        for (task, key, side) in [
            ("actor", "Corwin", 0),
            ("slot", "job", 0),
            ("slot", "home", 1),
        ] {
            assert_ne!(
                question(task, "paraphrase", "train", key, side).0,
                question(task, "paraphrase", "dev", key, side).0
            );
            assert_eq!(
                question(task, "literal", "dev", key, side).0,
                format!("{key}?")
            );
        }
    }
}
