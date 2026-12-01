#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if env::var_os("CARGO_FEATURE_CUDA").is_none() {
        return Ok(());
    }
    let backend = env::current_dir()?
        .join("../../antigravity-5/butterfly-v3/src/cuda_backend.rs")
        .canonicalize()?;
    println!("cargo:rerun-if-changed={}", backend.display());
    let digest = format!("{:x}", Sha256::digest(fs::read(&backend)?));
    if digest != "9822da970dc304fd0d13979667d515475a75b27e0e527fcbf845218500ac2ad2" {
        return Err("historical base Rust backend SHA-256 mismatch".into());
    }
    println!("cargo:rerun-if-env-changed=UOR_RELEASE_CUBIN");
    let cubin = PathBuf::from(env::var_os("UOR_RELEASE_CUBIN").ok_or("missing UOR_RELEASE_CUBIN")?)
        .canonicalize()?;
    println!("cargo:rerun-if-changed={}", cubin.display());
    let digest = format!("{:x}", Sha256::digest(fs::read(&cubin)?));
    if digest != "d7594dab97fd490bee2cad35d595a12054f64b2cdebe1eb628ac96ac8f56328a" {
        return Err("historical AOT sm_89 cubin SHA-256 mismatch".into());
    }
    println!("cargo:rustc-env=BFY_V3_INT_CUBIN={}", cubin.display());
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing OUT_DIR")?);
    fs::write(
        out.join("backend.rs"),
        format!("#[path = {backend:?}] mod cuda_backend;\n"),
    )?;
    Ok(())
}
