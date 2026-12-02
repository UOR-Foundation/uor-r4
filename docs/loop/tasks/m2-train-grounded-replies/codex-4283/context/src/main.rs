//! Build matching legacy and clause-context address packets without scoring.
#![forbid(unsafe_code)]

mod packet;
mod reserve;

use sha2::{Digest, Sha256};
use std::{env, fs, io::Write, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn ensure(condition: bool, reason: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(reason.to_owned().into())
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn checked_read(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    ensure(
        sha(&bytes) == expected,
        &format!("unexpected SHA-256 for {}", path.display()),
    )?;
    Ok(bytes)
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?
        .write_all(bytes)?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["stage", artifact, codec, reference, out] => {
            reserve::stage(artifact.as_ref(), codec.as_ref(), reference.as_ref(), out.as_ref())
        }
        ["compare-packets", legacy, alternate] => {
            packet::compare(legacy.as_ref(), alternate.as_ref())
        }
        _ => Err("usage: stage D11 TOKENIZER RESERVE_REFERENCE NEW_DIR | compare-packets LEGACY_V2 ALT_V2".into()),
    }
}
