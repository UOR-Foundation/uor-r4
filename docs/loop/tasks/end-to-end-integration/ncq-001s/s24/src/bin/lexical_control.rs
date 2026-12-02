//! S24L: posthoc no-model lexical subtoken identity negative control.
#[path = "../../../s21b/src/roster.rs"]
#[allow(dead_code)]
mod roster;
use roster::{passage, text, ACTORS, TRAIN};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs;
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn t(tok: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    tok.encode(s)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}
fn find_one(hay: &[u16], needle: &[u16]) -> usize {
    assert!(!needle.is_empty());
    let hits: Vec<usize> = hay
        .windows(needle.len())
        .enumerate()
        .filter_map(|(j, v)| (v == needle).then_some(j))
        .collect();
    assert_eq!(hits.len(), 1, "actor token span must be unambiguous");
    hits[0]
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 2, "usage S24L PINNED_TOKENIZER");
    let input = fs::read(&args[1]).unwrap();
    assert_eq!(
        sha(&input),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&input).unwrap();
    let proto = DialogueProtocol::literal_roles_v2(&tok).unwrap();
    let enc = proto.bind(&tok).unwrap();
    for article in 0..TRAIN {
        for reversed in [false, true] {
            for side in [0, 1] {
                let content = text(article, side, reversed);
                let full = enc.encode_assistant_prefix(&[Message {
                    role: "user",
                    content: &content,
                }]);
                assert_eq!(full.special_token_occurrences, 0);
                let ids: Vec<u16> = full
                    .tokens
                    .iter()
                    .map(|&x| u16::try_from(x).unwrap())
                    .collect();
                assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
                let source = t(&tok, &format!(" {}", passage(article, reversed)));
                let end = source.len() + 4;
                assert_eq!(&ids[4..end], source);
                let mut source_actors = Vec::new();
                for idx in [0, 1] {
                    let phrase = t(&tok, &format!(" {}", ACTORS[2 * article + idx]));
                    let j = 4 + find_one(&ids[4..end], &phrase);
                    assert_eq!(&ids[j..j + phrase.len()], phrase);
                    source_actors.push(phrase);
                }
                let query = &source_actors[side];
                let j = end + find_one(&ids[end..], query);
                assert_eq!(&ids[j..j + query.len()], query);
                let actual = ids[j + query.len() - 1];
                let own = *source_actors[side].last().unwrap();
                let other = *source_actors[1 - side].last().unwrap();
                assert_eq!(actual, own);
                println!(
                    "{}",
                    json!({
                     "article":article,"reversed":reversed,"side":side,
                     "source_actor":ACTORS[2*article+side],
                     "source_actor_token_ids":source_actors[side],
                     "other_actor":ACTORS[2*article+1-side],
                     "other_actor_token_ids":source_actors[1-side],
                     "question_actor_token_ids":query,
                     "question_final_actor_token":actual,
                     "own_source_actor_final_token":own,
                     "other_source_actor_final_token":other,
                     "entire_token_span_identical":query==&source_actors[side],
                     "last_token_matches_own_source":actual==own,
                     "last_token_ties_competing_source":actual==other,
                     "unique_last_token_identifies_own_actor":actual==own&&actual!=other,
                     "no_native_model_forward":true
                    })
                );
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actor_roster_count() {
        assert_eq!(TRAIN, 18);
        assert_eq!(ACTORS.len(), 60);
    }
}
