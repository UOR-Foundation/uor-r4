#![forbid(unsafe_code)]

use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const UPSTREAM: &str = "../../antigravity-7/butterfly-v4/src";
const KERNEL: &str = "ed9a17640948e0d5e96aafe13a1d82650dc266a7dc9d56d5fc23c160fbcb0d69";
const BACKEND: &str = "721f7929b85f53c177c507cf3a76f5cdb0f661e8036b1fb936fa05da5b55813e";

fn pinned(file: &str, pin: &str) -> PathBuf {
    let path = Path::new(UPSTREAM).join(file);
    println!("cargo:rerun-if-changed={}", path.display());
    let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    assert_eq!(
        hex::encode(Sha256::digest(&bytes)),
        pin,
        "{} SHA-256",
        path.display()
    );
    path
}

fn main() {
    let cu = pinned("butterfly_kernels_v4.cu", KERNEL);
    pinned("cuda_backend.rs", BACKEND);
    println!("cargo:rerun-if-env-changed=UOR_NVCC_ARCH");
    println!("cargo:rerun-if-env-changed=NVCC");
    if env::var_os("CARGO_FEATURE_CUDA").is_none() {
        return;
    }
    let arch = env::var("UOR_NVCC_ARCH").unwrap_or_else(|_| "compute_89".to_owned());
    let digits = arch
        .strip_prefix("compute_")
        .filter(|d| d.len() >= 2 && d.bytes().all(|b| b.is_ascii_digit()))
        .expect(
            "UOR_NVCC_ARCH must be compute_<decimal capability> (e.g. compute_89 or compute_120)",
        );
    let (cap_major, cap_minor) = digits.split_at(digits.len() - 1);

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let nvcc = env::var("NVCC").unwrap_or_else(|_| "nvcc".to_owned());

    let cubin = out_dir.join(format!("butterfly_kernels_v4.sm_{digits}.cubin"));
    let status = Command::new(&nvcc)
        .arg("-cubin")
        .arg(format!("-arch=sm_{digits}"))
        .arg("-O3")
        .arg("-x")
        .arg("cu")
        .arg(&cu)
        .arg("-o")
        .arg(&cubin)
        .status()
        .expect("invoke nvcc");
    assert!(status.success(), "nvcc failed building {}", cubin.display());
    println!("cargo:rustc-env=BFY_V4_INT_CUBIN={}", cubin.display());
    println!("cargo:rustc-env=BFY_V4_CAP_MAJOR={cap_major}");
    println!("cargo:rustc-env=BFY_V4_CAP_MINOR={cap_minor}");
}
