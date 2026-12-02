//! Pre-registered TOKENIZER-ONLY first-eligible actor/value fixture construction.
//! This binary DOES NOT load original V4 model, score, train or inspect outcomes.
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;
const PREFIXES: [&str; 20] = [
    "Ziv", "Nol", "Rav", "Kel", "Mor", "Tan", "Vel", "Pax", "Dur", "Fim", "Lem", "Sov", "Rid",
    "Var", "Kis", "Bun", "Fov", "Rim", "Tov", "Pal",
];
const SUFFIXES: [&str; 24] = [
    "avelle", "othan", "ilis", "olan", "amir", "odis", "amer", "orit", "ason", "anell", "ilen",
    "odar", "alet", "veth", "onor", "odine", "itine", "oren", "adra", "ofen", "odin", "amire",
    "ulune", "orin",
];
const VALUE_CANDIDATES: [&str; 44] = [
    "pencil",
    "marble",
    "ribbon",
    "lantern",
    "wrench",
    "blanket",
    "ladder",
    "helmet",
    "candle",
    "mirror",
    "guitar",
    "pillow",
    "wallet",
    "ruler",
    "ticket",
    "bicycle",
    "teapot",
    "jacket",
    "badge",
    "clock",
    "puzzle",
    "suitcase",
    "whistle",
    "backpack",
    "notebook",
    "keychain",
    "sapphire",
    "bucket",
    "hammer",
    "bottle",
    "towel",
    "sweater",
    "spoon",
    "flowerpot",
    "postcard",
    "umbrella",
    "sled",
    "radio",
    "violin",
    "cabin",
    "basket",
    "pearl",
    "shovel",
    "telephone",
];
fn original_roster() -> (BTreeSet<String>, BTreeSet<String>) {
    let s = include_str!("../panel.rs");
    let roster = s
        .split("const ROSTER:")
        .nth(1)
        .unwrap()
        .split("];")
        .next()
        .unwrap();
    let quoted = roster
        .split('"')
        .enumerate()
        .filter_map(|(i, t)| (i % 2 == 1).then_some(t.to_string()))
        .collect::<Vec<_>>();
    assert!(quoted.len() >= 96);
    let quoted = &quoted[..96];
    let names = quoted
        .chunks_exact(4)
        .flat_map(|v| v[..2].iter().cloned())
        .collect();
    let values = quoted
        .chunks_exact(4)
        .flat_map(|v| v[2..].iter().cloned())
        .collect();
    (names, values)
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    assert_eq!(a.len(), 2, "USAGE s32b_roster PINNED_TOKENIZER");
    let bytes = fs::read(&a[1]).unwrap();
    let sha = format!("{:x}", Sha256::digest(&bytes));
    assert_eq!(
        sha,
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    let t = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).unwrap();
    let (prior_names, prior_values) = original_roster();
    let mut actors = Vec::<(String, String, Vec<u32>, Vec<u32>)>::new();
    for suffix in SUFFIXES {
        let mut found = None;
        for (i, &pa) in PREFIXES.iter().enumerate() {
            let name_a = format!("{pa}{suffix}");
            if prior_names.contains(&name_a) {
                continue;
            }
            let ea = t.encode(&format!(" {name_a}"));
            if ea.len() < 2 {
                continue;
            }
            for &pb in PREFIXES.iter().skip(i + 1) {
                let name_b = format!("{pb}{suffix}");
                if name_a == name_b || prior_names.contains(&name_b) {
                    continue;
                }
                let eb = t.encode(&format!(" {name_b}"));
                if eb.len() >= 2 && ea.len() == eb.len() && ea.last() == eb.last() {
                    found = Some((name_a.clone(), name_b, ea.clone(), eb));
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        if let Some(pair) = found {
            actors.push(pair)
        }
        if actors.len() == 8 {
            break;
        }
    }
    assert_eq!(
        actors.len(),
        8,
        "registered suffix list has insufficient eligible actor pairs"
    );
    let mut distinct = BTreeSet::new();
    for (a, b, _, _) in &actors {
        assert!(distinct.insert(a.clone()));
        assert!(distinct.insert(b.clone()))
    }
    let mut values = Vec::<(String, u32)>::new();
    let mut seen = BTreeSet::new();
    for word in VALUE_CANDIDATES {
        if prior_values.contains(word) {
            continue;
        }
        let enc = t.encode(&format!(" {word}"));
        if enc.len() == 1 && seen.insert(enc[0]) {
            values.push((word.into(), enc[0]))
        }
        if values.len() == 16 {
            break;
        }
    }
    assert_eq!(
        values.len(),
        16,
        "registered values missing 16 eligible BPE single tokens"
    );
    let mut pairs = Vec::new();
    for (i, (a, b, ea, eb)) in actors.iter().enumerate() {
        let va = &values[2 * i];
        let vb = &values[2 * i + 1];
        pairs.push(json!({
         "actors":[a,b],"actor_token_ids":[ea,eb],
         "values":[va.0,vb.0],"value_token_ids":[va.1,vb.1],
         "same_final_actor_subtoken":ea.last()==eb.last(),
         "actor_bpe_length":ea.len(),
         "prior_actor_name_overlap":false,
         "prior_value_name_overlap":false
        }));
    }
    let out = json!({
      "schema":"ncq001s32b-tokenizer-only-fixture-v1",
      "registered_protocol":"S32B-ORDER.md",
      "tokenizer_sha256":sha,
      "pair_count":pairs.len(),"value_count":16,
      "new_actor_names_disjoint_from_codex4432":true,
      "new_values_disjoint_from_codex4432":true,
      "no_original_v4_forward_or_scoring":true,
      "source_and_question_templates":[
       {"fact":"Earlier, ACTOR held the VALUE.","question":"Which object did ACTOR hold?"},
       {"fact":"At noon, ACTOR picked up the VALUE.","question":"What did ACTOR pick up?"},
       {"fact":"In the courtyard, ACTOR kept the VALUE.","question":"What item did ACTOR keep?"},
       {"fact":"Before sunset, ACTOR took the VALUE.","question":"Which thing did ACTOR take?"}
      ],
      "pairs":pairs
    });
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
