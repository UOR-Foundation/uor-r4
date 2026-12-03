//! Tokenizer-only exact frozen native input preflight. Never loads V4 or trained gates.
#[path = "../panel.rs"]
mod panel;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 2);
    let bytes = fs::read(&args[1]).unwrap();
    assert_eq!(
        sha(&bytes),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).unwrap();
    let ro: Value = serde_json::from_str(include_str!("../../evidence/ROSTER.json")).unwrap();
    assert_eq!(ro["schema"], "ncq001s34-bpe-only-roster/1");
    assert_eq!(ro["distinct_prefix_stems"], 8);
    for (split, expected) in [
        ("multi_train", 576),
        ("multi_dev", 32),
        ("multi_posthoc", 32),
        ("prospective", 64),
    ] {
        let panel = panel::panel(&tok, split).unwrap();
        assert_eq!(panel.len(), expected);
        let ids = panel.iter().map(|r| r.ids.clone()).collect::<BTreeSet<_>>();
        assert_eq!(ids.len(), expected);
        for r in &panel {
            assert!(r.actor_end[0] < r.actor_end[1] && r.actor_end[1] < r.actor_end[2]);
            assert!(r.actor_end[0] < r.values[0] && r.actor_end[1] < r.values[1]);
            if split == "prospective" {
                assert!(r.pair >= 32 && r.pair < 36);
                let orig = &ro["pairs"][r.pair - 32];
                assert_eq!(r.names[0], orig["actors"][0].as_str().unwrap());
                assert_eq!(r.names[1], orig["actors"][1].as_str().unwrap());
                assert_eq!(r.words[0], orig["values"][0].as_str().unwrap());
                assert_eq!(r.words[1], orig["values"][1].as_str().unwrap());
                assert_eq!(
                    r.ids[r.values[0]],
                    tok.encode(&format!(" {}", r.words[r.order ^ r.assignment]))[0] as u16
                );
                assert_eq!(
                    r.ids[r.values[1]],
                    tok.encode(&format!(" {}", r.words[1 ^ r.order ^ r.assignment]))[0] as u16
                );
                println!(
                    "{}",
                    json!({"schema":"ncq001s34/bpe-only-input-v1",
       "split":split,"pair":r.pair,"template":r.template,"order":r.order,
       "assignment":r.assignment,"ask":r.ask,"names":r.names,
       "words":r.words,"ids":r.ids,"ends":r.actor_end,"values":r.values,
       "target":r.target,"expected_id":r.ids[r.values[r.target]],"original_model_run":false})
                );
            }
        }
        eprintln!("TOKENIZER_PREFLIGHT {split} {expected} unique prompts");
    }
}
