#![forbid(unsafe_code)]

use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, path::Path, process::Command};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn pin(path: &Path, expected: &str) -> Result<Vec<u8>> {
    println!("cargo:rerun-if-changed={}", path.display());
    let bytes = fs::read(path)?;
    if format!("{:x}", Sha256::digest(&bytes)) != expected {
        return Err(format!("SHA-256 mismatch: {}", path.display()).into());
    }
    Ok(bytes)
}

fn main() -> Result<()> {
    if env::var_os("CARGO_FEATURE_CUDA").is_none() {
        return Ok(());
    }
    println!("cargo:rerun-if-env-changed=UOR_PRIOR_OPENING_CUBIN");
    let manifest = env::current_dir()?;
    let source = manifest.join("../../antigravity-5/butterfly-v3/src/cuda_backend.rs");
    let patch = manifest.join("../../codex-4364/train/opening.patch");
    let out = std::path::PathBuf::from(env::var_os("OUT_DIR").ok_or("missing OUT_DIR")?);
    let cubin = std::path::PathBuf::from(
        env::var_os("UOR_PRIOR_OPENING_CUBIN").ok_or("missing UOR_PRIOR_OPENING_CUBIN")?,
    );
    fs::write(
        out.join("cuda_backend.rs"),
        pin(
            &source,
            "9822da970dc304fd0d13979667d515475a75b27e0e527fcbf845218500ac2ad2",
        )?,
    )?;
    let prior_patch = pin(
        &patch,
        "1dbdd60223eda9a6d89637ae43b1821c992f40a1096a1c69ce9f27a7a457ee98",
    )?;
    let patch_text = std::str::from_utf8(&prior_patch)?;
    let (backend_patch, _) = patch_text
        .split_once("--- a/butterfly_kernels_v3.cu")
        .ok_or("missing pinned patch section")?;
    let backend_patch_path = out.join("backend.patch");
    fs::write(&backend_patch_path, backend_patch)?;
    if !Command::new("patch")
        .current_dir(&out)
        .args(["-f", "-p1", "-i"])
        .arg(backend_patch_path)
        .status()?
        .success()
    {
        return Err("prior Rust backend patch did not apply".into());
    }
    let pinned_cubin = out.join("prior.sm_89.cubin");
    fs::write(
        &pinned_cubin,
        pin(
            &cubin,
            "9b8185fd00e3d7896569476b1160102dc0305ddc24fe29d63cb0bd231113d533",
        )?,
    )?;
    println!(
        "cargo:rustc-env=BFY_V3_INT_CUBIN={}",
        pinned_cubin.display()
    );
    fs::write(
        out.join("backend-module.rs"),
        format!(
            "#[path = {:?}] mod cuda_backend;\n",
            out.join("cuda_backend.rs")
        ),
    )?;
    Ok(())
}
