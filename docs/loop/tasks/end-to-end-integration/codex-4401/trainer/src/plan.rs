use crate::Result;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use uor_r4_native_vector::{butterfly_rotor::LossKind, butterfly_rotor_v4::ButterflyV4Model};

pub const PARENT: &str = "2189f4baf2bb03d8ec7f36aff449bfb51606ea3ce81ea0504c687bdc0f876820";
pub const PASSES: usize = 4;
pub const PAIRS: usize = 32;
pub const MAX_PREFIX: usize = 192;
pub const MAX_REPLY: usize = 8;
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

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    pub pair: usize,
    pub a: Row,
    pub b: Row,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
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

fn validate(row: &Row) -> bool {
    (1..=MAX_PREFIX).contains(&row.prefix.len())
        && row.prefix[0] == 0
        && row.prefix[1..].iter().all(|id| (1..4096).contains(id))
        && (2..=MAX_REPLY).contains(&row.expected.len())
        && row.expected.last() == Some(&EOS)
        && row.expected[..row.expected.len() - 1]
            .iter()
            .all(|id| (2..4096).contains(id))
}

pub fn prepare(parent: &Path, roster: &Path, roster_pin: &Path) -> Result<Prepared> {
    let pin = roster_pin.to_str().ok_or("invalid fit roster pin")?;
    let roster_bytes = pinned(roster, pin, "authenticated 4401 fit roster")?;
    let Roster { schema, pairs } = serde_json::from_slice(&roster_bytes)?;
    require(
        schema == "uor-v4-finality-fit-v1" && pairs.len() == PAIRS,
        "wrong full-reply roster schema, roster length, or original row order",
    )?;

    let mut row_ids = [false; 2 * PAIRS];
    for (index, pair) in pairs.iter().enumerate() {
        require(
            pair.pair == index
                && validate(&pair.a)
                && validate(&pair.b)
                && pair.a.prefix != pair.b.prefix
                && pair.a.expected.len() == 2
                && pair.b.expected.len() > 2
                && pair.a.expected[0] == pair.b.expected[0],
            "invalid fit pair IDs, distinct histories, shared opening, or STOP/CONTINUE answers",
        )?;
        for row in pair.rows() {
            require(
                row.id < row_ids.len() && !row_ids[row.id],
                "fit case ID is duplicated or outside the fit split",
            )?;
            row_ids[row.id] = true;
        }
    }
    let parent_bytes = pinned(parent, PARENT, "frozen 4398 true parent")?;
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
            && parent.step == 2595,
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
    for (index, pair) in pairs.iter().cycle().take(PAIRS * PASSES).enumerate() {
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
    let receipt = json!({
        "schema": "uor-r4.4401-plan/1",
        "inputs": {
            "checkpoint_sha256": PARENT,
            "roster_sha256": sha(&roster_bytes)
        },
        "parent_step": parent.step,
        "final_fit_step": parent.step + (PASSES * PAIRS) as u64,
        "parameter_words": parent.param_count(),
        "permutation_u16le_sha256": sha(&parent.vocab_perm.iter().flat_map(|id| id.to_le_bytes()).collect::<Vec<_>>()),
        "schedule_sha256": hex::encode(schedule.finalize()),
        "batch_schedule_sha256": {"true": truth, "exchanged": exchanged},
        "pairs": pairs.iter().map(|pair| json!({
            "pair": pair.pair,
            "rows": pair.rows().map(|row| row.id),
            "opening_original_id": pair.a.expected[0],
            "prefix_ids": pair.rows().map(|row| row.prefix.len()),
            "reply_ids_including_eos": pair.rows().map(|row| row.expected.len())
        })).collect::<Vec<_>>(),
        "passes": PASSES,
        "pair_batches_per_fit": PASSES * PAIRS,
        "original_prefix_ids_per_fit": PASSES * prefix_ids,
        "causal_ids_per_fit": PASSES * (prefix_ids + supervision - 2 * PAIRS),
        "supervised_reply_ids_per_fit": PASSES * supervision,
        "eos_targets_per_fit": PASSES * 2 * PAIRS,
        "batch_size": 2, "batch_stride": STRIDE,
        "mask_bytes_per_fit": PASSES * PAIRS * 2 * STRIDE,
        "token_bytes_per_fit": PASSES * PAIRS * 2 * STRIDE * size_of::<u16>(),
        "record_length_bytes_per_fit": PASSES * PAIRS * 2 * size_of::<u32>(),
        "target_mask": {"prompt": 0, "reply_including_eos": 1, "padding": 0},
        "loss": {"name": "HB64 full coarse and target fine fields", "eos_original_id": EOS, "eos_shift": EOS_SHIFT},
        "optimizer": {
            "first_moment": "i32", "second_moment": "u64", "accumulated_gradient": "i64",
            "initial_moments": "zero", "seed": SEED, "lr_q8": LR_Q8,
            "wd_shift": WEIGHT_DECAY_SHIFT, "epsilon": EPSILON, "sparse_skip": true,
            "learn_pkm_keys": true, "step_key": "seed XOR (absolute_step * 0x9e3779b97f4a7c15 mod 2^64)"
        }
    });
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
                expected: vec![100, 201, 202, 1],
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
