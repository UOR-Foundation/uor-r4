use crate::{Result, input};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, fs, path::Path};
use uor_r4_native_vector::{butterfly_rotor::LossKind, butterfly_rotor_v4::ButterflyV4Model};

pub const PARENT: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";
const TAPE: &str = "04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072";
const ROLES: &str = "23ee79414e0b8dca87cd3c81df8e71e2d5077973908f2ee77afac4b8cfffc92c";
const CANDIDATES: &str = "12cd1bef84af672078cd530caa5f18da96f44cd6ef5c775d78109a2e6a53b103";
pub const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const ROSTER_SHA256: &str = "8e3e9fdde924095de76bc0c825a5bd273ae4796267648d40b9153ad276b7f2dc";
pub const PASSES: usize = 16;
pub const PAIRS: usize = 8;
pub const MAX_PREFIX: usize = 1078;
pub const MAX_REPLY: usize = 32;
pub const EOS: u16 = 1;
pub const EOS_SHIFT: u32 = 2;
const SEED: u64 = 4390;
pub const LR_Q8: i32 = 128;
pub const WEIGHT_DECAY_SHIFT: u32 = 0;
pub const EPSILON: u64 = 1;
pub const STRIDE: usize = MAX_PREFIX + MAX_REPLY;

pub fn optimizer_seed(step: u64) -> u64 {
    SEED ^ step.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

pub fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub fn require(accept: bool, reason: &str) -> Result<()> {
    if !accept {
        return Err(reason.into());
    }
    Ok(())
}

pub fn pinned(path: &Path, pin: &str, label: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(sha(&bytes) == pin, &format!("{label} SHA-256 mismatch"))?;
    Ok(bytes)
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub id: usize,
    pub prefix: Vec<u16>,
    pub expected: Vec<u16>,
}

#[derive(Deserialize)]
struct TapeRow {
    id: usize,
    pair: usize,
    prefix: Vec<u16>,
    expected: Vec<u16>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    pub pair: usize,
    pub a: Row,
    pub b: Row,
}

#[derive(Deserialize)]
struct Roster {
    schema: String,
    pairs: Vec<Pair>,
}

impl Pair {
    pub fn rows(&self) -> [&Row; 2] {
        [&self.a, &self.b]
    }

    pub fn pack(&self, exchanged: bool, tokens: &mut [u16], mask: &mut [u8]) -> [u32; 2] {
        tokens.fill(0);
        mask.fill(0);
        let rows = self.rows();
        std::array::from_fn(|lane| {
            let offset = lane * STRIDE;
            let prefix = &rows[lane].prefix;
            let reply = &rows[lane ^ usize::from(exchanged)].expected;
            let start = offset + prefix.len();
            let end = start + reply.len();
            tokens[offset..start].copy_from_slice(prefix);
            tokens[start..end].copy_from_slice(reply);
            mask[start..end].fill(1);
            (end - offset) as u32
        })
    }
}

#[cfg_attr(not(feature = "cuda"), allow(dead_code))]
pub struct Prepared {
    pub parent: ButterflyV4Model,
    pub pairs: Vec<Pair>,
    pub receipt: Value,
    pub sha256: String,
}

impl Prepared {
    pub fn summary(&self) -> Value {
        json!({ "plan": self.receipt, "plan_sha256": self.sha256 })
    }
}

fn validate(row: &Row, original: &TapeRow, prefix: &[u16]) -> bool {
    row.id == original.id
        && row.prefix == original.prefix
        && row.prefix == prefix
        && row.expected == original.expected
        && valid_layout(row)
}

fn valid_layout(row: &Row) -> bool {
    (1..=MAX_PREFIX).contains(&row.prefix.len())
        && row.prefix[0] == 0
        && row.prefix[1..].iter().all(|id| (1..4096).contains(id))
        && (2..=MAX_REPLY).contains(&row.expected.len())
        && row.expected.last() == Some(&EOS)
        && row.expected[..row.expected.len() - 1]
            .iter()
            .all(|id| (2..4096).contains(id))
}

pub fn prepare(
    parent: &Path,
    tape: &Path,
    roles: &Path,
    candidates: &Path,
    tokenizer: &Path,
    roster: &Path,
) -> Result<Prepared> {
    let validated = input::read(tape, roles, candidates, tokenizer)?;
    let original = pinned(tape, TAPE, "4381 TRAIN tape")?;
    let original = std::str::from_utf8(&original)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<Vec<TapeRow>, _>>()?;
    let roster_bytes = pinned(roster, ROSTER_SHA256, "fixed 4395 roster")?;
    let Roster { schema, pairs } = serde_json::from_slice(&roster_bytes)?;
    require(
        schema == "uor-v4-full-reply-roster-v1"
            && pairs.len() == PAIRS
            && pairs.windows(2).all(|w| w[0].pair < w[1].pair),
        "wrong full-reply roster schema, roster length, or original row order",
    )?;

    for pair in &pairs {
        let a = pair.a.id.checked_sub(1).ok_or("zero roster row id")?;
        let b = a.checked_add(1).ok_or("roster row id overflow")?;
        let original_a = original.get(a).ok_or("missing original side A")?;
        let original_b = original.get(b).ok_or("missing original side B")?;
        let source = validated.get(a / 2).ok_or("missing authenticated pair")?;
        require(
            a.is_multiple_of(2)
                && pair.pair == original_a.pair
                && pair.pair == original_b.pair
                && !source.prior_answer
                && validate(&pair.a, original_a, &source.a)
                && validate(&pair.b, original_b, &source.b)
                && pair.a.expected != pair.b.expected,
            "roster member differs from eligible released conversation and answer",
        )?;
    }

    let inputs = json!({
        "checkpoint_sha256": PARENT, "tape_sha256": TAPE, "roles_sha256": ROLES,
        "candidates_sha256": CANDIDATES, "tokenizer_sha256": TOKENIZER,
        "roster_sha256": sha(&roster_bytes)
    });
    finish(parent, pairs, PASSES, 4395, inputs)
}

pub fn prepare_weighting(
    parent: &Path,
    tokenizer: &Path,
    roster: &Path,
    pin: &Path,
) -> Result<Prepared> {
    pinned(tokenizer, TOKENIZER, "released tokenizer")?;
    let pin = pin.to_str().ok_or("invalid fit roster digest")?;
    let roster_bytes = pinned(roster, pin, "4402 fit roster")?;
    let Roster { schema, pairs } = serde_json::from_slice(&roster_bytes)?;
    let mut seen_rows = HashSet::new();
    let mut seen_answers = HashSet::new();
    require(
        schema == "uor-v4-full-reply-roster-v1"
            && pairs.len() == 32
            && pairs.windows(2).all(|w| w[0].pair < w[1].pair)
            && pairs.iter().all(|pair| pair.a.prefix != pair.b.prefix)
            && pairs.iter().flat_map(Pair::rows).all(|row| {
                seen_rows.insert(row.id) && seen_answers.insert(&row.expected) && valid_layout(row)
            }),
        "expected 32 ordered pairs, distinct histories within pairs, 64 unique row ids and 64 unique valid complete responses",
    )?;
    let inputs =
        json!({ "checkpoint_sha256": PARENT, "tokenizer_sha256": TOKENIZER, "roster_sha256": pin });
    finish(parent, pairs, 4, 4402, inputs)
}

fn finish(
    parent: &Path,
    pairs: Vec<Pair>,
    passes: usize,
    unit: u32,
    inputs: Value,
) -> Result<Prepared> {
    let pair_count = pairs.len();
    let updates = passes * pair_count;
    let parent_bytes = pinned(parent, PARENT, "original frozen 4391 parent")?;
    let parent = ButterflyV4Model::from_bytes(&parent_bytes)?;
    let cfg = parent.cfg;
    require(
        (
            cfg.vocab,
            cfg.dim,
            cfg.layers,
            cfg.reglu_branches,
            cfg.pkm_heads,
            cfg.pkm_sub_keys,
        ) == (4096, 512, 10, 4, 8, 32)
            && cfg.loss_kind == LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 }
            && parent.to_bytes() == parent_bytes
            && parent.step.checked_add(updates as u64).is_some(),
        "parent configuration, native loss, checkpoint round trip, or step mismatch",
    )?;

    let prefix_ids = pairs
        .iter()
        .flat_map(Pair::rows)
        .map(|row| row.prefix.len())
        .sum::<usize>();
    let supervision = pairs
        .iter()
        .flat_map(Pair::rows)
        .map(|row| row.expected.len())
        .sum::<usize>();
    let mut schedule = Sha256::new();
    let mut assignment = [Sha256::new(), Sha256::new()];
    let mut tokens = vec![0; 2 * STRIDE];
    let mut mask = vec![0; 2 * STRIDE];
    for (index, pair) in pairs.iter().cycle().take(updates).enumerate() {
        let step = parent.step + index as u64 + 1;
        schedule.update((pair.pair as u64).to_le_bytes());
        schedule.update(optimizer_seed(step).to_le_bytes());
        for row in pair.rows() {
            schedule.update((row.id as u64).to_le_bytes());
            schedule.update((row.prefix.len() as u32).to_le_bytes());
            for &token in &row.prefix {
                schedule.update(token.to_le_bytes());
            }
        }
        for (arm, digest) in assignment.iter_mut().enumerate() {
            let lengths = pair.pack(arm != 0, &mut tokens, &mut mask);
            record_batch(digest, pair.pair, step, lengths, &tokens, &mask);
        }
    }
    let [truth, exchanged] = assignment.map(|digest| hex::encode(digest.finalize()));
    require(truth != exchanged, "exchanged-label schedule matches truth")?;
    let mut receipt = json!({
        "schema": format!("uor-r4.{unit}-plan/1"),
        "inputs": inputs,
        "parent_step": parent.step,
        "parameter_words": parent.param_count(),
        "permutation_u16le_sha256": sha(&parent.vocab_perm.iter().flat_map(|id| id.to_le_bytes()).collect::<Vec<_>>()),
        "schedule_sha256": hex::encode(schedule.finalize()),
        "batch_schedule_sha256": {"true": truth, "exchanged": exchanged},
        "pairs": pairs.iter().map(|pair| json!({
            "pair": pair.pair,
            "rows": pair.rows().map(|row| row.id),
            "prefix_ids": pair.rows().map(|row| row.prefix.len()),
            "reply_ids_including_eos": pair.rows().map(|row| row.expected.len())
        })).collect::<Vec<_>>(),
        "passes": passes,
        "pair_batches_per_fit": updates,
        "original_prefix_ids_per_fit": passes * prefix_ids,
        "causal_ids_per_fit": passes * (prefix_ids + supervision - 2 * pair_count),
        "supervised_reply_ids_per_fit": passes * supervision,
        "eos_targets_per_fit": updates * 2,
        "batch_size": 2, "batch_stride": STRIDE,
        "target_mask": {"prompt": 0, "reply_including_eos": 1, "padding": 0},
        "loss": {"name": "HB64 full coarse and target fine fields", "eos_original_id": EOS, "eos_shift": EOS_SHIFT},
        "optimizer": {
            "first_moment": "i32", "second_moment": "u64", "accumulated_gradient": "i64",
            "initial_moments": "zero", "seed": SEED, "lr_q8": LR_Q8,
            "wd_shift": WEIGHT_DECAY_SHIFT, "epsilon": EPSILON, "sparse_skip": true,
            "learn_pkm_keys": true, "step_key": "seed XOR (absolute_step * 0x9e3779b97f4a7c15 mod 2^64)"
        }
    });
    if unit == 4402 {
        receipt["loss"]
            .as_object_mut()
            .ok_or("missing loss object")?
            .remove("eos_shift");
        receipt["loss"]["eos_shifts"] = json!({"one": 0, "four": EOS_SHIFT});
    }
    let sha256 = sha(&serde_json::to_vec(&receipt)?);
    Ok(Prepared {
        parent,
        pairs,
        receipt,
        sha256,
    })
}

pub fn record_batch(
    digest: &mut Sha256,
    pair: usize,
    step: u64,
    lengths: [u32; 2],
    tokens: &[u16],
    mask: &[u8],
) {
    digest.update((pair as u64).to_le_bytes());
    digest.update(step.to_le_bytes());
    for length in lengths {
        digest.update(length.to_le_bytes());
    }
    for &token in tokens {
        digest.update(token.to_le_bytes());
    }
    digest.update(mask);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exchanges_complete_variable_length_answers_without_exchanging_history() {
        let pair = Pair {
            pair: 100,
            a: Row {
                id: 1,
                prefix: vec![0, 21, 22],
                expected: vec![100, 1],
            },
            b: Row {
                id: 2,
                prefix: vec![0, 31],
                expected: vec![200, 201, 202, 1],
            },
        };
        let mut tokens = vec![u16::MAX; 2 * STRIDE];
        let mut mask = vec![u8::MAX; 2 * STRIDE];
        for exchanged in [false, true] {
            let lengths = pair.pack(exchanged, &mut tokens, &mut mask);
            let rows = pair.rows();
            for lane in 0..2 {
                let offset = lane * STRIDE;
                let start = offset + rows[lane].prefix.len();
                let end = offset + lengths[lane] as usize;
                assert_eq!(&tokens[offset..start], &rows[lane].prefix);
                assert_eq!(
                    &tokens[start..end],
                    &rows[lane ^ usize::from(exchanged)].expected
                );
                assert!(mask[offset..start].iter().all(|&m| m == 0));
                assert!(mask[start..end].iter().all(|&m| m == 1));
                assert!(mask[end..offset + STRIDE].iter().all(|&m| m == 0));
                assert!(tokens[end..offset + STRIDE].iter().all(|&t| t == 0));
            }
        }
    }
}
