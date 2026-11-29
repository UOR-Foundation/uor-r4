#![cfg_attr(not(feature = "cuda"), forbid(unsafe_code))]
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
#[cfg(feature = "cuda")]
use std::path::Path;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};
use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Model;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const PARENT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
const BLIND: &str = "e247cf8077ddfe4ecb3745a6bec984d8ad4a701118e810fd20a367faff7e21cd";
const LABELS: &str = "3d51280152203bd5a0c711ef754e804cdf2ae152da33e6a6dfab6429f56d06a6";
const CUBIN: &str = "35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47";
const SWEEPS: usize = 256;
const VOCAB: u16 = 4096;
const EOS: u16 = 1;
const HEADER_AND_VOCAB: usize = 60 + 4096 * 2;
const HEAD_START: usize = HEADER_AND_VOCAB + 4096 * 1024 * 2;
const HEAD_END: usize = HEAD_START + (4096 + 64) * 1024 * 2;
const PKM_START: usize = 21_177_404;

#[cfg(feature = "cuda")]
include!(concat!(env!("OUT_DIR"), "/stock.rs"));
#[cfg(feature = "cuda")]
mod gpu;

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn require(condition: bool, reason: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(reason.into())
    }
}

fn read_pinned(path: &str, hash: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(sha(&bytes) == hash, &format!("SHA-256 mismatch: {path}"))?;
    Ok(bytes)
}

fn rows<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(bytes)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    id: usize,
    prefix: Vec<u16>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Label {
    id: usize,
    target: u16,
}

struct Batch {
    tokens: Vec<u16>,
    mask: Vec<u8>,
    lens: Vec<u32>,
    stride: usize,
    targets: Vec<u16>,
}

impl Batch {
    fn new(sequences: Vec<(Vec<u16>, usize)>) -> Result<Self> {
        let stride = sequences
            .iter()
            .map(|(toks, _)| toks.len())
            .max()
            .ok_or("empty batch")?;
        let mut batch = Self {
            tokens: vec![0; stride * sequences.len()],
            mask: vec![0; stride * sequences.len()],
            lens: Vec::with_capacity(sequences.len()),
            stride,
            targets: Vec::new(),
        };
        for (lane, (toks, start)) in sequences.into_iter().enumerate() {
            require(start > 0 && start < toks.len(), "invalid supervised suffix")?;
            require(
                toks[0] == 0 && toks[1..].iter().all(|&t| (1..VOCAB).contains(&t)),
                "invalid original-ID history",
            )?;
            require(
                toks.last() == Some(&EOS) && !toks[..toks.len() - 1].contains(&EOS),
                "EOS must end each history",
            )?;
            let base = lane * stride;
            batch.tokens[base..base + toks.len()].copy_from_slice(&toks);
            batch.mask[base + start..base + toks.len()].fill(1);
            batch.lens.push(toks.len().try_into()?);
        }
        batch.targets = batch
            .tokens
            .iter()
            .zip(&batch.mask)
            .filter_map(|(&id, &mask)| (mask == 1).then_some(id))
            .collect();
        Ok(batch)
    }

    fn from_tape(requests: Vec<Request>, labels: Vec<Label>) -> Result<Self> {
        let mut by_id = BTreeMap::new();
        let mut prefixes = BTreeSet::new();
        for row in requests {
            require(
                row.prefix.first() == Some(&0) && row.prefix.len() <= 2048,
                "invalid blind prefix",
            )?;
            require(
                prefixes.insert(row.prefix.clone()) && by_id.insert(row.id, row.prefix).is_none(),
                "duplicate blind boundary",
            )?;
        }

        let mut endpoints = Vec::new();
        let mut pending: Option<(Vec<u16>, usize)> = None;
        let order: Vec<u16> = labels.iter().map(|row| row.target).collect();
        require(order.len() == 108, "expected 108 ordered targets")?;
        for row in labels {
            let prefix = by_id
                .remove(&row.id)
                .ok_or("missing or repeated blind boundary")?;
            let (mut sequence, start) = match pending.take() {
                Some((sequence, start)) => {
                    require(
                        sequence == prefix,
                        "answer boundary does not extend the previous target",
                    )?;
                    (sequence, start)
                }
                None => {
                    let start = prefix.len();
                    (prefix, start)
                }
            };
            sequence.push(row.target);
            if row.target == EOS {
                endpoints.push((sequence, start));
            } else {
                pending = Some((sequence, start));
            }
        }
        require(
            pending.is_none() && endpoints.len() == 24,
            "expected 24 complete histories through EOS",
        )?;
        let batch = Self::new(endpoints)?;
        require(
            batch.targets == order,
            "packed mask changed ordered target IDs",
        )?;
        Ok(batch)
    }

    fn read(blind: &str, labels: &str) -> Result<Self> {
        Self::from_tape(
            rows(&read_pinned(blind, BLIND)?)?,
            rows(&read_pinned(labels, LABELS)?)?,
        )
    }

    fn receipt(&self) -> serde_json::Value {
        let ordered_targets_le: Vec<u8> = self
            .targets
            .iter()
            .flat_map(|id| id.to_le_bytes())
            .collect();
        let prompt = self.lens.iter().map(|&len| len as usize).sum::<usize>() - self.targets.len();
        json!({
            "histories": self.lens.len(),
            "tokens_per_lane_max": self.stride,
            "prompt_positions_with_loss": 0,
            "unsupervised_prompt_tokens_including_bos": prompt,
            "padding_tokens_with_loss": 0,
            "padding_tokens": self.tokens.len() - self.targets.len() - prompt,
            "supervised_original_ids_per_sweep": self.targets.len(),
            "supervised_original_eos_per_sweep": self.targets.iter().filter(|&&id| id == EOS).count(),
            "ordered_original_ids_le_sha256": sha(&ordered_targets_le),
            "packed_mask_sha256": sha(&self.mask),
        })
    }
}

fn parent(path: &str) -> Result<(Vec<u8>, ButterflyV4Model)> {
    let bytes = read_pinned(path, PARENT)?;
    let model = ButterflyV4Model::from_bytes(&bytes)?;
    let cfg = model.cfg;
    require(
        (
            cfg.vocab,
            cfg.dim,
            cfg.layers,
            cfg.reglu_branches,
            cfg.pkm_heads,
            cfg.pkm_sub_keys,
        ) == (4096, 1024, 6, 4, 8, 16),
        "unexpected crossed checkpoint geometry",
    )?;
    let tail = &model.layers.last().ok_or("no final layer")?.pkm;
    require(
        tail.key_a.len() == 8192 && tail.key_b.len() == 8192 && tail.values.len() == 262_144,
        "unexpected final PKM sizes",
    )?;
    require(
        bytes.len() == PKM_START + (8192 + 8192 + 262_144) * 2 + 8 && bytes == model.to_bytes(),
        "native lossless layout mismatch",
    )?;
    Ok((bytes, model))
}

fn print_receipt(value: serde_json::Value) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [mode, checkpoint, blind, labels] if mode == "preflight" => {
            let (bytes, _) = parent(checkpoint)?;
            let batch = Batch::read(blind, labels)?;
            print_receipt(json!({
                "schema": "uor-r4.4409-pkm-preflight/1",
                "checkpoint_sha256": sha(&bytes),
                "allowed_mutation_bytes": [PKM_START, bytes.len() - 8],
                "head_allowed_mutation_bytes": [HEAD_START, HEAD_END],
                "native_checksum_bytes": [bytes.len() - 8, bytes.len()],
                "blind_sha256": BLIND,
                "labels_sha256": LABELS,
                "expected_loaded_cubin_sha256": CUBIN,
                "planned_optimizer_steps": SWEEPS,
                "batch": batch.receipt(),
            }))
        }
        #[cfg(feature = "cuda")]
        [mode, checkpoint, out] if mode == "finite" => gpu::finite(checkpoint, Path::new(out)),
        #[cfg(feature = "cuda")]
        [mode, checkpoint, blind, labels, out] if mode == "fit-pkm" => {
            gpu::fit(checkpoint, blind, labels, Path::new(out), gpu::Arm::Pkm)
        }
        #[cfg(feature = "cuda")]
        [mode, checkpoint, blind, labels, out] if mode == "fit-head" => {
            gpu::fit(checkpoint, blind, labels, Path::new(out), gpu::Arm::Head)
        }
        _ => Err("usage: v4-final-pkm-fit preflight PARENT BLIND LABELS | finite PARENT NEW_DIR | {fit-pkm,fit-head} PARENT BLIND LABELS NEW_DIR (GPU modes require --features cuda)".into()),
    }
}
