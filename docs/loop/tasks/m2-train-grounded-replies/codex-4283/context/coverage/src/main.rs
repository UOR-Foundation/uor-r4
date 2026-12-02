//! Post-hoc structural inspection. This command reads no fitted banks or ranks.
#![forbid(unsafe_code)]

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
    ensure(sha(&bytes) == expected, "input identity changed")?;
    Ok(bytes)
}

#[allow(dead_code)]
fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}

#[allow(dead_code)]
#[path = "../../src/packet.rs"]
mod packet;

#[allow(dead_code)]
mod reserve {
    include!("../../src/reserve.rs");
    include!("diagnosis.rs");
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [d11, codec, reference, legacy, alternate] = args.as_slice() else {
        return Err(
            "usage: governing-source-coverage D11 TOKENIZER REFERENCE LEGACY_V2 ALT_V2".into(),
        );
    };
    reserve::diagnose(
        d11.as_ref(),
        codec.as_ref(),
        reference.as_ref(),
        legacy.as_ref(),
        alternate.as_ref(),
    )
}
