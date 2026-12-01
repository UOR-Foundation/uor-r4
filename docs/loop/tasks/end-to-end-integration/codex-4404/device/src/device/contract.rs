use cudarc::driver::{CudaContext, LaunchConfig, Ptx, PushKernelArg};
use published_layout::FlatV4AdamWBuffers;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{error::Error, fs, io::Write};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4Model, SHIFT_MIX_TAPS_V4,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const BOS: u16 = 0;
const EOS: u16 = 1;
const VOCAB: usize = 4096;

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn pinned_bytes(path: &str, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(
        format!("{:x}", Sha256::digest(&bytes)) == expected,
        &format!("input SHA-256 mismatch for {path}"),
    )?;
    Ok(bytes)
}

fn hash_words<const N: usize>(words: impl IntoIterator<Item = [u8; N]>) -> String {
    let mut hash = Sha256::new();
    for word in words {
        hash.update(word);
    }
    format!("{:x}", hash.finalize())
}

fn validate_prefix(prefix: &[u16]) -> Result<()> {
    require(
        prefix.first() == Some(&BOS)
            && prefix.len() <= 4096
            && prefix[1..]
                .iter()
                .all(|&token| token != BOS && usize::from(token) < VOCAB),
        "invalid prefill prefix",
    )
}

fn launch_environment() -> Result<()> {
    require(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1")
            && std::env::var("CUDA_DISABLE_JIT").as_deref() == Ok("1")
            && std::env::var_os("CUDA_FORCE_PTX_JIT").is_none()
            && std::env::var_os("CUDA_FORCE_JIT").is_none(),
        "CUDA JIT must be disabled",
    )
}

fn write_json_line(mut out: impl Write, row: &impl Serialize) -> Result<()> {
    serde_json::to_writer(&mut out, row)?;
    out.write_all(b"\n")?;
    Ok(())
}
