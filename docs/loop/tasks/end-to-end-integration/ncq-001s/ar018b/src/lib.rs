use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub const MODEL_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
pub const TOKENIZER_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
pub const BOOKS: [u32; 8] = [11, 84, 98, 345, 1342, 1661, 1952, 2701];
pub const NUM_TOKENS: usize = 256;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variant {
    pub condition: String,
    pub tokens: Vec<u16>,
    pub sequence_sha256: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub gutenberg_id: u32,
    pub source_url: String,
    pub source_sha256: String,
    pub selection_offset_bytes: usize,
    pub sample_window_sha256: String,
    pub encoded_window_tokens: usize,
    pub variants: Vec<Variant>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub schema: String,
    pub frozen_model_sha256: String,
    pub original_tokenizer_sha256: String,
    pub documents: Vec<Document>,
}
pub fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
pub fn token_bytes(tokens: &[u16]) -> Vec<u8> {
    tokens.iter().flat_map(|v| v.to_le_bytes()).collect()
}
pub fn shuffle<T>(data: &mut [T], mut seed: u64) {
    assert!(seed != 0);
    if data.is_empty() {
        return;
    }
    for i in (1..data.len()).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let j = (seed % ((i + 1) as u64)) as usize;
        data.swap(i, j);
    }
}
pub fn variants(ids: &[u16], book_id: u32) -> Vec<Variant> {
    assert_eq!(ids.len(), NUM_TOKENS);
    let original = ids.to_vec();
    let mut shuffled = original.clone();
    shuffle(&mut shuffled, 18_018 + u64::from(book_id));
    let mut blocks = original
        .chunks_exact(16)
        .map(|c| c.to_vec())
        .collect::<Vec<_>>();
    assert_eq!(blocks.len(), 16);
    shuffle(&mut blocks, 18_019 + u64::from(book_id));
    let block = blocks.into_iter().flatten().collect::<Vec<_>>();
    let mut out = Vec::new();
    for (condition, tokens) in [
        ("ordered", original),
        ("token_shuffled", shuffled),
        ("block16_shuffled", block),
    ] {
        let mut a = tokens.clone();
        a.sort_unstable();
        let mut b = ids.to_vec();
        b.sort_unstable();
        assert_eq!(a, b, "all controls preserve EXACT same BPE multiset");
        out.push(Variant {
            condition: condition.to_owned(),
            sequence_sha256: sha(&token_bytes(&tokens)),
            tokens,
        });
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserve_multiset_and_repeatability() {
        let a = (0..NUM_TOKENS as u16).collect::<Vec<_>>();
        assert_eq!(variants(&a, 11).len(), 3);
        assert_eq!(variants(&a, 11)[1].tokens, variants(&a, 11)[1].tokens);
        assert_ne!(variants(&a, 11)[0].tokens, variants(&a, 11)[1].tokens);
    }
    #[test]
    fn reversible_token_bytes() {
        assert_eq!(token_bytes(&[258, 123]), [2, 1, 123, 0]);
    }
}
