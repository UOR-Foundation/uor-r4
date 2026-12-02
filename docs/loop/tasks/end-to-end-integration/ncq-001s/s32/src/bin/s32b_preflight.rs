//! BPE-only prospective new-actor/new-wording panel seal. NO model forward.
#[path = "../panel.rs"]
mod panel;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 2);
    let tbytes = fs::read(&args[1]).unwrap();
    assert_eq!(
        sha(&tbytes),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    let t = ByteBpeTokenizer::from_tokenizer_json_bytes(&tbytes).unwrap();
    let manifest: Value = serde_json::from_str(include_str!(
        "../../../s32b/evidence/PROSPECTIVE-ROSTER.json"
    ))
    .unwrap();
    assert_eq!(manifest["schema"], "ncq001s32b-tokenizer-only-fixture-v1");
    let historical: Vec<_> = ["train", "dev", "holdout"]
        .into_iter()
        .flat_map(|split| panel::panel(&t, split).unwrap())
        .collect();
    let historical_names: BTreeSet<_> = historical
        .iter()
        .flat_map(|r| r.names.iter().cloned())
        .collect();
    let historical_values: BTreeSet<_> = historical
        .iter()
        .flat_map(|r| r.words.iter().cloned())
        .collect();
    let prospective = panel::panel(&t, "fresh").unwrap();
    assert_eq!(prospective.len(), 256);
    let mut seen = BTreeSet::new();
    for r in prospective {
        assert!(r.pair >= 24 && r.pair < 32);
        let fixture = &manifest["pairs"][r.pair - 24];
        assert_eq!(&r.names[0], fixture["actors"][0].as_str().unwrap());
        assert_eq!(&r.names[1], fixture["actors"][1].as_str().unwrap());
        assert_eq!(&r.words[0], fixture["values"][0].as_str().unwrap());
        assert_eq!(&r.words[1], fixture["values"][1].as_str().unwrap());
        assert!(!historical_names.contains(&r.names[0]) && !historical_names.contains(&r.names[1]));
        assert!(
            !historical_values.contains(&r.words[0]) && !historical_values.contains(&r.words[1])
        );
        assert!(seen.insert(r.ids.clone()));
        assert_eq!(
            r.ids[r.values[0]],
            t.encode(&format!(" {}", r.words[r.order ^ r.assignment]))[0] as u16
        );
        let source_ids = &r.ids;
        assert!(r.actor_end[0] < r.values[0] && r.actor_end[1] < r.values[1]);
        assert!(r.actor_end[0] < r.actor_end[1] && r.actor_end[1] < r.actor_end[2]);
        assert!(source_ids.len() > r.actor_end[2]);
        let expected = r.ids[r.values[r.target]];
        println!(
            "{}",
            json!({"schema":"ncq001s32b/segmented-bpe-only","pair":r.pair,
    "template":r.template,"order":r.order,"assignment":r.assignment,"ask":r.ask,
    "names":r.names,"words":r.words,"ids":r.ids,"ends":r.actor_end,
    "values":r.values,"target":r.target,"expected_id":expected,
    "original_model_scored":false,"split":"fresh"})
        );
    }
    assert_eq!(seen.len(), 256);
}
