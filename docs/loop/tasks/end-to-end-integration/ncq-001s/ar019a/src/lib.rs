use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uor_r4_tokenizer::ByteBpeTokenizer;
pub const BOOKS: [u32; 4] = [11, 84, 98, 345];
pub const RANDOM_BOOKS: [u32; 2] = [11, 84];
pub const MODEL_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
pub const TOKENIZER_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
pub const ORIGINAL_MANIFEST_SHA: &str =
    "a2415cbc458f487f3aa7be4a3875cbc26bdb8efb3d84b679f2615946bb5bc43d";
pub const STEPS: usize = 256;
pub const LOSS_PROBE_POS: [usize; 16] = [
    15, 31, 47, 63, 79, 95, 111, 127, 143, 159, 175, 191, 207, 223, 239, 254,
];
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variant {
    pub condition: String,
    pub tokens: Vec<u16>,
    pub sha256: String,
    pub group_count: usize,
    pub evaluable: bool,
    pub groups: Vec<usize>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub book: u32,
    pub variants: Vec<Variant>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub schema: String,
    pub prior_manifest_sha256: String,
    pub tokenizer_sha256: String,
    pub documents: Vec<Document>,
    pub random_book_ids: Vec<u32>,
    pub pretrained_model_sha256: String,
}
pub fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
pub fn bytes(x: &[u16]) -> Vec<u8> {
    x.iter().flat_map(|v| v.to_le_bytes()).collect()
}
pub fn shuffle<T>(x: &mut [T], mut state: u64) {
    assert!(state != 0);
    for i in (1..x.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let j = state % (i as u64 + 1);
        x.swap(i, j as usize);
    }
}
fn parts(x: &[u16], sizes: Vec<usize>, seed: u64) -> (Vec<u16>, usize, bool, Vec<usize>) {
    assert_eq!(sizes.iter().sum::<usize>(), x.len());
    let mut groups = Vec::new();
    let mut at = 0;
    for size in &sizes {
        groups.push(x[at..at + size].to_vec());
        at += size;
    }
    let n = groups.len();
    if n >= 2 {
        shuffle(&mut groups, seed);
    }
    (groups.into_iter().flatten().collect(), n, n >= 2, sizes)
}
pub fn segmented(t: &ByteBpeTokenizer, x: &[u16], paragraph: bool) -> Vec<usize> {
    let chunks = x
        .iter()
        .map(|&id| t.decode_bytes(&[u32::from(id)]))
        .collect::<Vec<_>>();
    let full = chunks.iter().flatten().copied().collect::<Vec<_>>();
    let mut ends = Vec::new();
    let mut cursor = 0usize;
    for c in &chunks {
        cursor += c.len();
        ends.push(cursor);
    }
    let mut cuts = Vec::new();
    if paragraph {
        for i in 1..full.len() {
            if full[i] == b'\n' && full[i - 1] == b'\n' {
                let token_cut = ends.partition_point(|&end| end <= i);
                if token_cut + 1 < x.len() {
                    cuts.push(token_cut + 1);
                }
            }
        }
    } else {
        for i in 0..full.len().saturating_sub(1) {
            if matches!(full[i], b'.' | b'!' | b'?') {
                let mut j = i + 1;
                while j < full.len() && matches!(full[j], b'"' | b'\'' | b')' | b']') {
                    j += 1;
                }
                if j < full.len() && full[j].is_ascii_whitespace() {
                    let token_cut = ends.partition_point(|&end| end <= j);
                    if token_cut + 1 < x.len() {
                        cuts.push(token_cut + 1);
                    }
                }
            }
        }
    }
    cuts.sort_unstable();
    cuts.dedup();
    cuts.retain(|&v| v > 0 && v < x.len());
    let mut starts = 0;
    let mut result = Vec::new();
    for cut in cuts {
        result.push(cut - starts);
        starts = cut;
    }
    result.push(x.len() - starts);
    result
}
pub fn variants(
    t: &ByteBpeTokenizer,
    id: u32,
    base: &[u16],
    orig_shuffled: &[u16],
    orig_block16: &[u16],
) -> Vec<Variant> {
    assert_eq!(base.len(), STEPS);
    let mut out = Vec::new();
    for (kind, x, count, evaluable, sizes) in [
        ("ordered".to_owned(), base.to_vec(), 1, true, vec![STEPS]),
        (
            "token_shuffled".to_owned(),
            orig_shuffled.to_vec(),
            STEPS,
            true,
            vec![1; STEPS],
        ),
        (
            "block16_shuffled".to_owned(),
            orig_block16.to_vec(),
            16,
            true,
            vec![16; 16],
        ),
    ] {
        out.push(Variant {
            condition: kind,
            sha256: sha(&bytes(&x)),
            tokens: x,
            group_count: count,
            evaluable,
            groups: sizes,
        });
    }
    for size in [2, 4, 8, 32, 64] {
        let (tokens, groups, evaluable, sizes) = parts(
            base,
            vec![size; STEPS / size],
            19019 + u64::from(id) * 100 + size as u64,
        );
        out.push(Variant {
            condition: format!("block{size}_shuffled"),
            sha256: sha(&bytes(&tokens)),
            tokens,
            group_count: groups,
            evaluable,
            groups: sizes,
        });
    }
    for (is_par, tag, seed) in [
        (false, "sentence_shuffled", 29019),
        (true, "paragraph_shuffled", 39019),
    ] {
        let groups = segmented(t, base, is_par);
        let (tokens, n, evaluable, sizes) = parts(base, groups, seed + u64::from(id));
        out.push(Variant {
            condition: tag.to_owned(),
            sha256: sha(&bytes(&tokens)),
            tokens,
            group_count: n,
            evaluable,
            groups: sizes,
        });
    }
    assert_eq!(out.len(), 10);
    let mut sorted = base.to_vec();
    sorted.sort_unstable();
    for item in &out {
        let mut x = item.tokens.clone();
        x.sort_unstable();
        assert_eq!(
            x, sorted,
            "all source BPE IDs must be unchanged under control"
        );
        assert_eq!(item.tokens.len(), STEPS);
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserve_group_multiset() {
        let x = (0..STEPS as u16).collect::<Vec<_>>();
        let (y, n, valid, parts) = parts(&x, vec![8; 32], 2132);
        assert_eq!((n, valid, parts.len()), (32, true, 32));
        let mut z = y.clone();
        z.sort_unstable();
        assert_eq!(x, z);
    }
    #[test]
    fn degenerate_paragraph_identity() {
        let x = (0..STEPS as u16).collect::<Vec<_>>();
        assert_eq!(parts(&x, vec![STEPS], 42).0, x);
    }
}
