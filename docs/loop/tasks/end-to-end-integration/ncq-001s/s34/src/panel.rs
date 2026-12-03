//! Frozen lexical fixtures. Only the framed token IDs are inputs to a streaming reader.
use std::collections::BTreeSet;
use std::error::Error;

use uor_r4_tokenizer::dialogue::DialogueProtocol;
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

// Ranges below partition whole pairs. All names are coined for this fixture.
const ROSTER: [([&str; 2], [&str; 2]); 36] = [
    (["Meravelle", "Melovelle"], ["blueberries", "boots"]),
    (["Tavothan", "Davithan"], ["carrots", "coins"]),
    (["Dalilis", "Dorulis"], ["dolls", "buttons"]),
    (["Covolan", "Rovilan"], ["cards", "beetle"]),
    (["Peramir", "Pamumir"], ["boxes", "crayons"]),
    (["Virodis", "Narodis"], ["cookies", "balloons"]),
    (["Solamer", "Sumimer"], ["apples", "shells"]),
    (["Livorit", "Bavirit"], ["ants", "boats"]),
    (["Remason", "Riluson"], ["rocks", "vegetables"]),
    (["Felanell", "Colunell"], ["cups", "sticks"]),
    (["Kavilen", "Karolen"], ["hats", "popcorn"]),
    (["Helodar", "Mivudar"], ["sandwiches", "scissors"]),
    (["Bemalet", "Borilet"], ["leaves", "blocks"]),
    (["Demarveth", "Denorveth"], ["feathers", "thread"]),
    (["Gilonor", "Geminor"], ["flowers", "papers"]),
    (["Navodine", "Semudine"], ["shoes", "treats"]),
    (["Toritine", "Talutine"], ["nuts", "cocoa"]),
    (["Valoren", "Firuren"], ["celery", "bubbles"]),
    (["Kemadra", "Kolidra"], ["oats", "seeds"]),
    (["Darofen", "Pivufen"], ["spaghetti", "cherries"]),
    (["Sivodin", "Senudin"], ["shrimp", "broccoli"]),
    (["Lumamire", "Ronumire"], ["trucks", "eggs"]),
    (["Bivulune", "Berolune"], ["tools", "wheels"]),
    (["Jelorin", "Vorurin"], ["berries", "yarn"]),
    // S32B tokenizer-preselected prospective fixtures; no model outcomes used.
    (["Zivavelle", "Nolavelle"], ["pencil", "marble"]),
    (["Zivothan", "Nolothan"], ["blanket", "ladder"]),
    (["Zivilis", "Nolilis"], ["helmet", "candle"]),
    (["Zivolan", "Nololan"], ["mirror", "guitar"]),
    (["Zivamir", "Nolamir"], ["pillow", "wallet"]),
    (["Zivodis", "Nolodis"], ["ticket", "bicycle"]),
    (["Zivamer", "Nolamer"], ["jacket", "clock"]),
    (["Zivorit", "Nolorit"], ["puzzle", "whistle"]),
    // S34 tokenizer-only preselected prospective actors: eight distinct stems.
    (["Zivason", "Nolason"], ["bucket", "hammer"]),
    (["Ravanell", "Kelanell"], ["bottle", "towel"]),
    (["Morilen", "Tanilen"], ["sweater", "spoon"]),
    (["Velodar", "Paxodar"], ["umbrella", "radio"]),
];

#[derive(Debug, Clone)]
pub struct Row {
    pub pair: usize,
    pub template: usize,
    pub order: usize,
    pub assignment: usize,
    pub ask: usize,
    pub ids: Vec<u16>,
    /// Last consumed BPE token of the first fact actor, second fact actor, then queried actor.
    pub actor_end: [usize; 3],
    /// Input token timesteps of the two atomic values, in physical statement order.
    pub values: [usize; 2],
    /// Physical slot of the queried actor's value.
    pub target: usize,
    pub names: [String; 2],
    pub words: [String; 2],
}

fn unique_end(haystack: &[u32], needle: &[u32]) -> Result<usize> {
    if needle.is_empty() {
        return Err("empty fixture literal".into());
    }
    let mut hits = haystack
        .windows(needle.len())
        .enumerate()
        .filter(|(_, w)| *w == needle);
    let start = hits.next().ok_or("fixture literal missing")?.0;
    if hits.next().is_some() {
        return Err("ambiguous fixture literal".into());
    }
    Ok(start + needle.len() - 1)
}

fn fact(actor: &str, value: &str, long: bool) -> String {
    if long {
        format!("That morning, {actor} carefully carried the {value}.")
    } else {
        format!("{actor} carried the {value}.")
    }
}

fn question(actor: &str, long: bool) -> String {
    if long {
        format!("Which item was {actor} carrying that day?")
    } else {
        format!("What did {actor} carry?")
    }
}

fn fresh_fact(actor: &str, value: &str, template: usize) -> String {
    match template {
        0 => format!("Earlier, {actor} held the {value}."),
        1 => format!("At noon, {actor} picked up the {value}."),
        2 => format!("In the courtyard, {actor} kept the {value}."),
        3 => format!("Before sunset, {actor} took the {value}."),
        _ => panic!("unregistered S32B source wording"),
    }
}
fn fresh_question(actor: &str, template: usize) -> String {
    match template {
        0 => format!("Which object did {actor} hold?"),
        1 => format!("What did {actor} pick up?"),
        2 => format!("What item did {actor} keep?"),
        3 => format!("Which thing did {actor} take?"),
        _ => panic!("unregistered S32B question wording"),
    }
}
fn prospective_fact(actor: &str, value: &str, template: usize) -> String {
    match template {
        0 => format!("On Tuesday, {actor} inspected the {value}."),
        1 => format!("Near the river, {actor} displayed the {value}."),
        _ => panic!("invalid S34 unseen relation"),
    }
}
fn prospective_question(actor: &str, template: usize) -> String {
    match template {
        0 => format!("Which object did {actor} inspect?"),
        1 => format!("What did {actor} display?"),
        _ => panic!("invalid S34 unseen question"),
    }
}
/// Source and question wording vary independently in the same four cells in each split.
/// All eight permutations of each pair stay together. Pair numbers are global to the manifest.
pub fn panel(tok: &ByteBpeTokenizer, split: &str) -> Result<Vec<Row>> {
    let pairs: Vec<usize> = match split {
        "train" => (0..12).collect(),
        "dev" => (12..16).collect(),
        "test" | "holdout" | "transfer" => (16..24).collect(),
        "fresh" => (24..32).collect(),
        "multi_train" => (0..12).chain(24..30).collect(),
        "multi_dev" => (30..31).collect(),
        "multi_posthoc" => (31..32).collect(),
        "prospective" => (32..36).collect(),
        _ => return Err(format!("unknown S34 panel split {split}").into()),
    };
    let protocol = DialogueProtocol::literal_roles_v2(tok)?;
    let encoder = protocol.bind(tok)?;
    let spaced = |s: &str| tok.encode(&format!(" {s}"));
    let mut rows = Vec::new();
    let mut seen_ids = BTreeSet::new();
    for pair in pairs {
        let (names, words) = ROSTER[pair];
        let actor_tokens = names.map(spaced);
        let value_tokens = words.map(spaced);
        if actor_tokens[0].len() < 2
            || actor_tokens[0].len() != actor_tokens[1].len()
            || actor_tokens[0] == actor_tokens[1]
            || actor_tokens[0].last() != actor_tokens[1].last()
        {
            return Err(format!(
                "actor token length or final-token collision invalid in pair {pair}"
            )
            .into());
        }
        if value_tokens.iter().any(|v| v.len() != 1) || value_tokens[0] == value_tokens[1] {
            return Err(format!("value is ambiguous or not one token in pair {pair}").into());
        }
        for template in 0..(if pair >= 32 { 2 } else { 4 }) {
            for order in 0..2 {
                for assignment in 0..2 {
                    for ask in 0..2 {
                        let fragments = if pair >= 32 {
                            [
                                prospective_fact(names[order], words[order ^ assignment], template),
                                prospective_fact(
                                    names[1 ^ order],
                                    words[1 ^ order ^ assignment],
                                    template,
                                ),
                                prospective_question(names[ask], template),
                            ]
                        } else if pair >= 24 {
                            [
                                fresh_fact(names[order], words[order ^ assignment], template),
                                fresh_fact(
                                    names[1 ^ order],
                                    words[1 ^ order ^ assignment],
                                    template,
                                ),
                                fresh_question(names[ask], template),
                            ]
                        } else {
                            [
                                fact(names[order], words[order ^ assignment], template & 2 != 0),
                                fact(
                                    names[1 ^ order],
                                    words[1 ^ order ^ assignment],
                                    template & 2 != 0,
                                ),
                                question(names[ask], template & 1 != 0),
                            ]
                        };
                        let input = encoder
                            .encode_single_user_opening(&fragments.join(" "))
                            .ok_or("invalid framed fixture")?;
                        let mut at = input.user_range().start;
                        let mut actor_end = [0; 3];
                        let mut values = [0; 2];
                        for (i, text) in fragments.iter().enumerate() {
                            let segment = spaced(text);
                            let end = at + segment.len();
                            if input.tokens().get(at..end) != Some(segment.as_slice()) {
                                return Err(
                                    "piece tokenization disagrees with framed prompt".into()
                                );
                            }
                            let actor = if i == 2 { ask } else { order ^ i };
                            actor_end[i] = at + unique_end(&segment, &actor_tokens[actor])?;
                            if i < 2 {
                                let value = &value_tokens[actor ^ assignment];
                                values[i] = at + unique_end(&segment, value)?;
                                if unique_end(input.tokens(), value)? != values[i]
                                    || actor_end[i] >= values[i]
                                {
                                    return Err(
                                        "source value timestep is ambiguous or precedes the actor"
                                            .into(),
                                    );
                                }
                            }
                            at = end;
                        }
                        if at != input.user_range().end {
                            return Err("framed content extent differs from annotation".into());
                        }
                        let ids = input
                            .tokens()
                            .iter()
                            .copied()
                            .map(u16::try_from)
                            .collect::<std::result::Result<Vec<_>, _>>()?;
                        if !seen_ids.insert(ids.clone()) {
                            return Err("duplicated tokenized fixture".into());
                        }
                        rows.push(Row {
                            pair,
                            template,
                            order,
                            assignment,
                            ask,
                            ids,
                            actor_end,
                            values,
                            target: ask ^ order,
                            names: names.map(str::to_owned),
                            words: words.map(str::to_owned),
                        });
                    }
                }
            }
        }
    }
    Ok(rows)
}
