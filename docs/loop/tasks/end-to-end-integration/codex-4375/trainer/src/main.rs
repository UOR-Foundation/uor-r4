#![deny(unsafe_code)]

#[cfg(feature = "cuda")]
#[allow(dead_code)]
mod backend {
    include!(concat!(env!("OUT_DIR"), "/backend.rs"));
    pub use cuda_backend::{
        gpu::{CudaV3ButterflyEngine, INT_V3_CUBIN_BYTES},
        FlatV3AdamWBuffers,
    };
}
#[cfg(feature = "cuda")]
mod finite;
#[cfg(feature = "cuda")]
mod paired;

use serde::Deserialize;
use sha2::{Digest, Sha256};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const EOS: u16 = 1;
const VOCAB: u16 = 4096;

fn require(condition: bool, message: &'static str) -> Result<()> {
    if !condition {
        return Err(message.into());
    }
    Ok(())
}

#[derive(Deserialize)]
struct Case {
    id: u64,
    pair: u64,
    condition: String,
    source_range: [usize; 2],
    prompt_ids: Vec<u16>,
    emitted_ids: Vec<u16>,
    expected_ids: Vec<u16>,
    expected_release_id: u16,
    release_prefix_sha256: String,
}

struct Row {
    tokens: Vec<u16>,
    mask: Vec<u8>,
    release: usize,
}

impl Row {
    fn from_case(case: &Case) -> Result<Self> {
        let [start, end] = case.source_range;
        require(
            !case.emitted_ids.is_empty()
                && case.prompt_ids.get(start..end) == Some(case.emitted_ids.as_slice()),
            "source slice differs from authenticated copy",
        )?;
        let suffix = case
            .expected_ids
            .strip_prefix(case.emitted_ids.as_slice())
            .ok_or("reference must begin with the authenticated copy")?;
        let target = *suffix.first().ok_or("missing release label")?;
        require(
            target == case.expected_release_id
                && suffix.last() == Some(&EOS)
                && ((case.condition == "stop" && suffix == [EOS])
                    || (case.condition == "continue" && target > EOS && suffix.len() > 1))
                && case.expected_ids[..case.expected_ids.len() - 1]
                    .iter()
                    .all(|&id| id > EOS),
            "reference does not match the declared release action",
        )?;
        let mut tokens = [&case.prompt_ids[..], &case.emitted_ids[..]].concat();
        let digest = format!(
            "{:x}",
            Sha256::digest(
                tokens
                    .iter()
                    .flat_map(|id| id.to_le_bytes())
                    .collect::<Vec<_>>()
            )
        );
        require(
            digest == case.release_prefix_sha256,
            "release prefix digest mismatch",
        )?;
        let release = tokens.len();
        tokens.push(target);
        let mut mask = vec![0; tokens.len()];
        mask[release] = 1;
        let row = Self {
            tokens,
            mask,
            release,
        };
        row.check_mask(&row.mask)?;
        Ok(row)
    }

    fn check_mask(&self, mask: &[u8]) -> Result<()> {
        require(
            self.release > 0
                && self.release == self.tokens.len() - 1
                && mask.len() == self.tokens.len()
                && self.tokens.first() == Some(&0)
                && self.tokens[1..].iter().all(|&id| (1..VOCAB).contains(&id))
                && mask[..self.release].iter().all(|&bit| bit == 0)
                && mask[self.release] == 1,
            "mask must supervise exactly the target immediately after the copied span",
        )
    }
}

fn main() -> Result<()> {
    #[cfg(feature = "cuda")]
    {
        let args = std::env::args().skip(1).collect::<Vec<_>>();
        if args.first().map(String::as_str) == Some("--paired-fit") {
            return paired::cli(&args[1..]);
        }
        if args.first().map(String::as_str) == Some("--check-fit-input") {
            return paired::check(&args[1..]);
        }
    }
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let (capacity, fixture) = match args.as_slice() {
        [flag, fixture @ ..] if flag == "--capacity" => (true, fixture),
        fixture => (false, fixture),
    };
    let [cases, pin] = fixture else {
        return Err("usage: release-mask-finite [--capacity] VERIFIED_CASES_JSONL SHA256".into());
    };
    let bytes = std::fs::read(cases)?;
    require(
        format!("{:x}", Sha256::digest(&bytes)) == *pin,
        "case SHA-256 mismatch",
    )?;
    let mut lines = std::str::from_utf8(&bytes)?.lines();
    let first: Case = serde_json::from_str(lines.next().ok_or("missing stop fixture")?)?;
    let second: Case = serde_json::from_str(lines.next().ok_or("missing continuation fixture")?)?;
    require(
        first.id == 1
            && second.id == 2
            && first.pair == 1
            && second.pair == 1
            && first.condition == "stop"
            && second.condition == "continue"
            && first.emitted_ids == second.emitted_ids,
        "fixture must use the first authenticated stop/continue pair",
    )?;
    let rows = [Row::from_case(&first)?, Row::from_case(&second)?];
    for row in &rows {
        let mut shifted = row.mask.clone();
        shifted.swap(row.release, row.release - 1);
        require(
            row.check_mask(&shifted).is_err(),
            "accepted off-by-one mask",
        )?;
        require(
            row.check_mask(&vec![0; row.mask.len()]).is_err(),
            "accepted absent label",
        )?;
    }
    #[cfg(feature = "cuda")]
    {
        if capacity {
            finite::capacity(&rows)?;
        } else {
            finite::run(&rows)?;
        }
    }
    #[cfg(not(feature = "cuda"))]
    {
        require(!capacity, "capacity fixture requires the CUDA feature")?;
        println!("Host mask check passed for two authenticated release rows");
    }
    Ok(())
}
