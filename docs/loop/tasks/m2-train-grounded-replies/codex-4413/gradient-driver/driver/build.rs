use sha2::{Digest, Sha256};
use std::{env, fs, io, path::PathBuf};

fn pinned(variable: &str, digest: &str) -> io::Result<PathBuf> {
    println!("cargo:rerun-if-env-changed={variable}");
    let path = PathBuf::from(env::var(variable).map_err(io::Error::other)?).canonicalize()?;
    println!("cargo:rerun-if-changed={}", path.display());
    let actual = format!("{:x}", Sha256::digest(fs::read(&path)?));
    if actual != digest {
        return Err(io::Error::other(format!(
            "{variable} SHA-256 mismatch: {actual}"
        )));
    }
    Ok(path)
}

fn main() -> io::Result<()> {
    if env::var_os("CARGO_FEATURE_CUDA").is_none() {
        return Ok(());
    }
    let source = pinned(
        "PKM_V4_STOCK_CUDA",
        "d21b42e04ffd92b03c0afa3642725f9a2538e0849120c96be4dd3e4ea9426181",
    )?;
    let backend = pinned(
        "PKM_V4_STOCK_BACKEND",
        "d70083a123196660229b8652b2399ef82832e163cfb4dcf670c25298a34ee201",
    )?;
    let cubin = pinned(
        "PKM_V4_STOCK_CUBIN",
        "35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47",
    )?;
    pinned(
        "FACT_CREDIT_CUDA",
        "618fcc26e6c5e12dadd6e1a50631a50ffa3beff28992ba1bb8d3ba0ecd2b0709",
    )?;
    let observer = pinned(
        "FACT_CREDIT_CUBIN",
        "169e40d4b6389c89b6976701ed57c213b79119747931d31f1245eb16624df071",
    )?;
    println!("cargo:rustc-env=BFY_V4_INT_CUBIN={}", cubin.display());
    println!("cargo:rustc-env=PKM_V4_STOCK_CUDA={}", source.display());
    println!("cargo:rustc-env=FACT_CREDIT_CUBIN={}", observer.display());
    let omission = pinned(
        "OMISSION_CUBIN",
        "c650119d7b634992d6431d5f07d966c9d55ba49c2ea1684552a5a28eb1174e04",
    )?;
    println!("cargo:rustc-env=OMISSION_CUBIN={}", omission.display());
    let bridge = PathBuf::from(env::var("OUT_DIR").map_err(io::Error::other)?).join("stock.rs");
    fs::write(
        bridge,
        format!(
            "#[allow(dead_code)]\n#[path = {:?}]\nmod cuda_backend;\n",
            backend
        ),
    )
}
