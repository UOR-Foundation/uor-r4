use crate::stage::{ensure, Result, Tape};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};

pub(crate) const PARENT: &str = "20262de550c2a96a9cc87a7fecfd178567a11cf58dbd6ad2cb1ffc3e5bddb589";
pub(crate) const AGGREGATE: &str =
    "ff2a5d57e4955a332cacf98d7a0af11c3ed2524ca6e6384e4c3e2621b9587d41";
pub(crate) const RECEIPTS: &str =
    "b256b8e577f38e90793292b96a5d240e9eaa0980c08c28831a9ad0228506e584";
pub(crate) const TOKENS: &str = "d8fe7e7527948b4c92de9f12ff54ece8a43a86488165e3921de6382d48604ed6";
pub(crate) const MASK: &str = "ae4d79e63ceabecc9a1c3f0c3161bfa4c76effe3925281dc54fff3f9bf80877d";
pub(crate) const STRIDE: usize = 1088;
pub(crate) const PAIRS: usize = 89;
pub(crate) const LABELS: usize = 5900;
pub(crate) const TRANSITIONS: usize = 177717;

#[derive(Deserialize)]
struct Row {
    id: usize,
    pair: u64,
    side: String,
    turn: usize,
    causal_messages: usize,
    first_content_id: u16,
    prefix_ids: usize,
    opening_label_index: usize,
    target_ids_including_eos: usize,
    sequence_ids: usize,
    token_offset_u16: usize,
    target_group: usize,
    prefix_u16le_sha256: String,
    expected_u16le_sha256: String,
    component_sha256: String,
    question_sha256: String,
    prior_assistant_eos_indices: Vec<usize>,
    omitted_turn_refused: bool,
    shifted_opening_refused: bool,
}

pub(crate) struct Pair {
    pub id: u64,
    pub tape: Tape,
    pub labels: [u16; 2],
    pub groups: [usize; 2],
    pub family: String,
    pub components: [String; 2],
    pub count: usize,
    pub transitions: usize,
}

pub(crate) fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn pinned(dir: &Path, file: &str, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(dir.join(file))?;
    ensure(sha(&bytes) == expected, "input member SHA-256 mismatch")?;
    Ok(bytes)
}

pub(crate) fn read(dir: &Path) -> Result<Vec<Pair>> {
    let aggregate: Value = serde_json::from_slice(&pinned(dir, "aggregate.json", AGGREGATE)?)?;
    ensure(
        aggregate["schema"] == "uor-distinct-group-train-source-rejoin/1"
            && aggregate["artifact_sha256"] == PARENT
            && aggregate["admitted_sides"] == PAIRS * 2
            && aggregate["failed_sides"] == 0
            && aggregate["failed_pairs"] == 0
            && aggregate["supervised_ids_including_eos"] == LABELS
            && aggregate["causal_transitions"] == TRANSITIONS
            && aggregate["tokens_u16le_sha256"] == TOKENS
            && aggregate["mask_sha256"] == MASK,
        "source receipt population or artifact mismatch",
    )?;
    let rows = pinned(dir, "row-receipts.jsonl", RECEIPTS)?;
    let rows: Vec<Row> = std::str::from_utf8(&rows)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    let words = pinned(dir, "tokens.u16le", TOKENS)?;
    let mask = pinned(dir, "mask.u8", MASK)?;
    ensure(
        rows.len() == PAIRS * 2
            && words.len() == (TRANSITIONS + rows.len()) * 2
            && mask.len() * 2 == words.len(),
        "source tape extent mismatch",
    )?;
    let flat: Vec<_> = words
        .chunks_exact(2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .collect();
    let mut output = Vec::with_capacity(PAIRS);
    let mut offset = 0_usize;
    let mut id = 0;
    let mut previous = 0;
    let mut components = BTreeSet::new();
    for members in rows.chunks_exact(2) {
        let (a, b) = (&members[0], &members[1]);
        ensure(
            a.side == "A"
                && b.side == "B"
                && a.pair == b.pair
                && a.pair > previous
                && ![33, 120].contains(&a.pair)
                && a.question_sha256 == b.question_sha256
                && a.target_group != b.target_group,
            "unexpected pair order, side, family or group",
        )?;
        previous = a.pair;
        let mut tape = Tape {
            tokens: vec![0; 2 * STRIDE],
            mask: vec![0; 2 * STRIDE],
            lens: [0; 2],
            openings: [0; 2],
            stride: STRIDE,
        };
        for (side, row) in members.iter().enumerate() {
            id += 1;
            let len = row.sequence_ids;
            let opening = row.opening_label_index;
            let end = offset.checked_add(len).ok_or("row extent overflow")?;
            ensure(
                row.id == id
                    && row.token_offset_u16 == offset
                    && len <= STRIDE
                    && end <= flat.len()
                    && opening < len
                    && opening == row.prefix_ids
                    && len - opening == row.target_ids_including_eos
                    && len - opening >= 2
                    && row.target_group < 64
                    && row.turn >= 2
                    && row.causal_messages == 2 * row.turn - 1
                    && row.omitted_turn_refused
                    && row.shifted_opening_refused
                    && components.insert(row.component_sha256.clone()),
                "bad row receipt, offset or source component",
            )?;
            let tokens = &flat[offset..end];
            let flags = &mask[offset..end];
            let prior_eos: Vec<_> = tokens[..opening]
                .iter()
                .enumerate()
                .filter_map(|(i, &token)| (token == 1).then_some(i))
                .collect();
            ensure(
                opening > 0
                    && tokens[0] == 0
                    && tokens[opening] == row.first_content_id
                    && tokens[len - 1] == 1
                    && tokens[1..opening].iter().all(|id| (1..4096).contains(id))
                    && tokens[opening..len - 1]
                        .iter()
                        .all(|id| (2..4096).contains(id))
                    && prior_eos.len() == row.turn - 1
                    && prior_eos == row.prior_assistant_eos_indices
                    && flags[..opening].iter().all(|&m| m == 0)
                    && flags[opening..].iter().all(|&m| m == 1)
                    && sha(&words[2 * offset..2 * (offset + opening)]) == row.prefix_u16le_sha256
                    && sha(&words[2 * (offset + opening)..2 * end]) == row.expected_u16le_sha256,
                "complete causal roles, boundary, contents, mask or supervised EOS mismatch",
            )?;
            let start = side * STRIDE;
            tape.tokens[start..start + len].copy_from_slice(tokens);
            tape.mask[start..start + len].copy_from_slice(flags);
            tape.lens[side] = len as u32;
            tape.openings[side] = opening as u32;
            offset = end;
        }
        output.push(Pair {
            id: a.pair,
            tape,
            labels: [a.first_content_id, b.first_content_id],
            groups: [a.target_group, b.target_group],
            family: a.question_sha256.clone(),
            components: [a.component_sha256.clone(), b.component_sha256.clone()],
            count: a.target_ids_including_eos + b.target_ids_including_eos,
            transitions: a.sequence_ids + b.sequence_ids - 2,
        });
    }
    ensure(
        offset == mask.len()
            && output.iter().map(|p| p.count).sum::<usize>() == LABELS
            && output.iter().map(|p| p.transitions).sum::<usize>() == TRANSITIONS,
        "unconsumed tape or unequal exposure",
    )?;
    Ok(output)
}
