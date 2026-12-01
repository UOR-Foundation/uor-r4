use crate::stage::{ensure, Result, Tape};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

pub(crate) const PARENT: &str = "20262de550c2a96a9cc87a7fecfd178567a11cf58dbd6ad2cb1ffc3e5bddb589";
pub(crate) const RECEIPT: &str = "d9f7bdb8a9b30f8add81359a4999c58f0fbc07d196c75e0e1dddc73f1eff9c60";
pub(crate) const TOKENS: &str = "e4f056aa985575e4c7efdc7495801500de812e9598f7845073b77fce3a1f61be";
pub(crate) const MASK: &str = "f8f3e1f3b2e6efc236ef89e40fb7746499bfdd2fba2cb36710cfc17b41e5c34d";
pub(crate) const LENGTHS: [u32; 2] = [1088, 879];
pub(crate) const OPENINGS: [u32; 2] = [1058, 849];
pub(crate) const LABELS: [u16; 2] = [376, 1155];
pub(crate) const GROUPS: [usize; 2] = [3, 4];
pub(crate) const STRIDE: usize = 1088;
pub(crate) const TRANSITIONS: usize = 1965;
const PRIOR_EOS: [[usize; 4]; 2] = [[896, 961, 993, 1031], [677, 724, 783, 822]];

pub(crate) fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub(crate) fn read(receipt: &Path, tokens: &Path, mask: &Path) -> Result<Tape> {
    let receipt = fs::read(receipt)?;
    ensure(sha(&receipt) == RECEIPT, "rejoin receipt pin mismatch")?;
    let proof: Value = serde_json::from_slice(&receipt)?;
    ensure(
        proof["schema"] == "uor-pair89-train-source-rejoin/1"
            && proof["verdict"] == "PASS"
            && proof["pair"] == 89
            && proof["artifact_sha256"] == PARENT
            && proof["tokens_u16le_sha256"] == TOKENS
            && proof["mask_sha256"] == MASK
            && proof["causal_transitions"] == TRANSITIONS
            && proof["supervised_ids_including_eos"] == 60,
        "receipt identity or exposure mismatch",
    )?;
    let token_words = fs::read(tokens)?;
    let source_mask = fs::read(mask)?;
    let extent = LENGTHS.iter().map(|&len| len as usize).sum::<usize>();
    ensure(
        token_words.len() == 2 * extent && source_mask.len() == extent,
        "unpacked tape extent mismatch",
    )?;
    let flat = token_words
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect::<Vec<_>>();
    let mut tape = Tape {
        tokens: vec![0; 2 * STRIDE],
        mask: vec![0; 2 * STRIDE],
        lens: LENGTHS,
        openings: OPENINGS,
        stride: STRIDE,
    };
    let mut offset = 0;
    for row in 0..2 {
        let len = LENGTHS[row] as usize;
        let opening = OPENINGS[row] as usize;
        let end = offset + len;
        let words = &flat[offset..end];
        let mask = &source_mask[offset..end];
        let prior_eos = words[..opening]
            .iter()
            .enumerate()
            .filter_map(|(i, &id)| (id == 1).then_some(i))
            .collect::<Vec<_>>();
        ensure(
            proof["rows"][row]["sequence_ids"] == len
                && proof["rows"][row]["opening_label_index"] == opening
                && proof["rows"][row]["token_offset_u16"] == offset
                && proof["rows"][row]["first_content_id"] == LABELS[row]
                && proof["rows"][row]["target_group"] == GROUPS[row]
                && proof["rows"][row]["turn"] == 5
                && proof["rows"][row]["prefix_u16le_sha256"]
                    == sha(&token_words[2 * offset..2 * (offset + opening)])
                && proof["rows"][row]["expected_u16le_sha256"]
                    == sha(&token_words[2 * (offset + opening)..2 * end])
                && words[0] == 0
                && prior_eos == PRIOR_EOS[row]
                && words[opening] == LABELS[row]
                && words[len - 1] == 1
                && words[1..].iter().all(|&id| (1..4096).contains(&id))
                && words[opening..len - 1]
                    .iter()
                    .all(|&id| (2..4096).contains(&id))
                && len - opening == 30
                && mask[..opening].iter().all(|&m| m == 0)
                && mask[opening..].iter().all(|&m| m == 1),
            "authentic row identity, contents, EOS or opening boundary mismatch",
        )?;
        let start = row * STRIDE;
        tape.tokens[start..start + len].copy_from_slice(words);
        tape.mask[start..start + len].copy_from_slice(mask);
        offset = end;
    }
    ensure(
        sha(&token_words) == TOKENS && sha(&source_mask) == MASK,
        "full tape or mask pin mismatch",
    )?;
    Ok(tape)
}
