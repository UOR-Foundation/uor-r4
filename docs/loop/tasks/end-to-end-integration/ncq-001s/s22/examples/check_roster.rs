//! Structural preflight only. No checkpoint, scores, or model forward are used.
#[path = "../src/roster.rs"]
mod roster;

use std::{collections::HashSet, env, fs};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args_os()
        .nth(1)
        .ok_or("supply the pinned tokenizer JSON path")?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(path)?).ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer).map_err(|e| e.to_string())?;
    let encoder = protocol.bind(&tokenizer).map_err(|e| e.to_string())?;

    // Exact quoted ASCII words form the historical literal arrays, including S21.
    // Compare mechanically without emitting those rosters or evaluating their rows.
    let historical = [
        include_str!("../../s13/src/main.rs"),
        include_str!("../../s14/src/main.rs"),
        include_str!("../../s15/src/main.rs"),
        include_str!("../../s16/src/main.rs"),
        include_str!("../../s17/src/main.rs"),
        include_str!("../../s18/src/main.rs"),
        include_str!("../../s18b/src/main.rs"),
        include_str!("../../s19/src/main.rs"),
        include_str!("../../s20/src/main.rs"),
        include_str!("../../s21/src/roster.rs"),
        include_str!("../../s21b/src/roster.rs"),
    ]
    .join("\n")
    .to_ascii_lowercase();
    let mut distinct = HashSet::new();
    for &word in roster::ACTORS.iter().chain(roster::VALUES.iter()) {
        assert!(word.bytes().all(|b| b.is_ascii_alphabetic()));
        let lower = word.to_ascii_lowercase();
        assert!(
            !historical.contains(&format!("\"{lower}\"")),
            "literal occurs in a prior roster"
        );
        assert!(distinct.insert(lower), "duplicate S22 literal");
    }
    let mut all_lengths = HashSet::new();
    let mut source_positions = HashSet::new();
    let mut rows_by_split = [0; 3];
    for a in 0..roster::TOTAL {
        let split = match roster::split(a) {
            "train" => 0,
            "dev" => 1,
            "test" => 2,
            _ => return Err("invalid split".into()),
        };
        let mut prior_sources = Vec::new();
        for reversed in [false, true] {
            let source = tokenizer.encode(&format!(" {}", roster::passage(a, reversed)));
            let mut positions = Vec::new();
            for side in 0..2 {
                let i = 2 * a + side;
                assert_eq!(
                    tokenizer.encode(&format!(" {}", roster::ACTORS[i])).len(),
                    3
                );
                let value = tokenizer.encode(&format!(" {}", roster::VALUES[i]));
                assert_eq!(value.len(), 1);
                let occurrences: Vec<_> = source
                    .iter()
                    .enumerate()
                    .filter(|(_, token)| **token == value[0])
                    .map(|(index, _)| index)
                    .collect();
                assert_eq!(occurrences.len(), 1, "ambiguous source occurrence");
                positions.push(occurrences[0]);
                let prompt = roster::text(a, side, reversed);
                let encoded = encoder.encode_assistant_prefix(&[Message {
                    role: "user",
                    content: &prompt,
                }]);
                assert_eq!(encoded.special_token_occurrences, 0);
                assert_eq!(encoded.tokens[..4], [0, 55, 2728, 28]);
                assert!(encoded.tokens[4..].starts_with(&source));
                all_lengths.insert(encoded.tokens.len());
                rows_by_split[split] += 1;
            }
            if reversed {
                positions.reverse();
                assert_eq!(positions, prior_sources, "reversal shifted source slots");
            } else {
                prior_sources = positions.clone();
            }
            assert!(positions[0] < positions[1]);
            source_positions.insert((positions[0], positions[1]));
        }
    }
    assert_eq!(all_lengths.len(), 1, "unequal full prompt lengths");
    assert_eq!(
        source_positions.len(),
        1,
        "source positions vary across articles"
    );
    assert_eq!(rows_by_split, [16, 16, 24]);
    println!("unique_literals={} prior_quoted_word_overlap=0 actor_tokens=3 value_tokens=1 rows_by_split={rows_by_split:?} prompt_tokens={all_lengths:?} passage_only_value_offsets={source_positions:?}", distinct.len());
    Ok(())
}
