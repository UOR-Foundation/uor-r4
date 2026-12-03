use serde_json::json;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;
const PREFIXES: [&str; 20] = [
    "Ziv", "Nol", "Rav", "Kel", "Mor", "Tan", "Vel", "Pax", "Dur", "Fim", "Lem", "Sov", "Rid",
    "Var", "Kis", "Bun", "Fov", "Rim", "Tov", "Pal",
];
const SUFFIXES: [&str; 16] = [
    "ason", "anell", "ilen", "odar", "alet", "veth", "onor", "odine", "itine", "oren", "adra",
    "ofen", "odin", "amire", "ulune", "orin",
];
const WORDS: [&str; 26] = [
    "teapot",
    "badge",
    "suitcase",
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
    "lantern",
    "wrench",
    "backpack",
    "notebook",
];
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 2);
    let bytes = fs::read(&args[1]).unwrap();
    let hash = format!("{:x}", Sha256::digest(&bytes));
    assert_eq!(
        hash,
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    let t = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).unwrap();
    let ro = include_str!("../panel.rs")
        .split("const ROSTER:")
        .nth(1)
        .unwrap()
        .split("];")
        .next()
        .unwrap();
    let quoted = ro
        .split('"')
        .enumerate()
        .filter_map(|(i, v)| (i % 2 == 1).then_some(v.to_string()))
        .collect::<Vec<_>>();
    assert!(quoted.len() >= 128);
    let prior = quoted.chunks_exact(4).take(32).collect::<Vec<_>>();
    let prev_names = prior
        .iter()
        .flat_map(|r| r[..2].iter().cloned())
        .collect::<BTreeSet<_>>();
    let prev_values = prior
        .iter()
        .flat_map(|r| r[2..].iter().cloned())
        .collect::<BTreeSet<_>>();
    let mut used_stems = BTreeSet::new();
    let mut entries = Vec::new();
    for suffix in SUFFIXES {
        let mut found = None;
        for (i, &pa) in PREFIXES.iter().enumerate() {
            if used_stems.contains(pa) {
                continue;
            }
            let a = format!("{pa}{suffix}");
            let xa = t.encode(&format!(" {a}"));
            if xa.len() < 2 || prev_names.contains(&a) {
                continue;
            }
            for &pb in PREFIXES.iter().skip(i + 1) {
                if used_stems.contains(pb) {
                    continue;
                }
                let b = format!("{pb}{suffix}");
                let xb = t.encode(&format!(" {b}"));
                if xb.len() < 2
                    || xa.len() != xb.len()
                    || xa.last() != xb.last()
                    || prev_names.contains(&b)
                {
                    continue;
                }
                found = Some((pa, pb, a, b, xa, xb));
                break;
            }
            if found.is_some() {
                break;
            }
        }
        if let Some((pa, pb, a, b, xa, xb)) = found {
            used_stems.insert(pa);
            used_stems.insert(pb);
            entries.push((a, b, xa, xb, pa, pb, suffix));
        }
        if entries.len() == 4 {
            break;
        }
    }
    assert_eq!(
        entries.len(),
        4,
        "not enough uniquely stem-disjoint BPE actor pairs"
    );
    let mut values = Vec::new();
    let mut ids = BTreeSet::new();
    for word in WORDS {
        if prev_values.contains(word) {
            continue;
        }
        let x = t.encode(&format!(" {word}"));
        if x.len() == 1 && ids.insert(x[0]) {
            values.push((word.to_string(), x[0]));
        }
        if values.len() == 8 {
            break;
        }
    }
    assert_eq!(values.len(), 8, "not enough novel atomic values");
    let records = entries
        .iter()
        .enumerate()
        .map(|(i, (a, b, xa, xb, pa, pb, suffix))| {
            json!({"actors":[a,b],"actor_token_ids":[xa,xb],"stems":[pa,pb],"suffix":suffix,
         "values":[values[2*i].0,values[2*i+1].0],
         "value_token_ids":[values[2*i].1,values[2*i+1].1],
         "shared_final_subtoken":xa.last()==xb.last()})
        })
        .collect::<Vec<_>>();
    println!("{}",serde_json::to_string_pretty(&json!({
  "schema":"ncq001s34-bpe-only-roster/1","tokenizer_sha256":hash,"pairs":records,
  "distinct_prefix_stems":used_stems.len(),"original_model_executed":false,
  "templates":[
   {"source":"On Tuesday, ACTOR inspected the VALUE.","question":"Which object did ACTOR inspect?"},
   {"source":"Near the river, ACTOR displayed the VALUE.","question":"What did ACTOR display?"}
  ]
 })).unwrap());
}
