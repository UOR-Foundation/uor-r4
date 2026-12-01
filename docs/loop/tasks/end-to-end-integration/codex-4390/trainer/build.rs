#![forbid(unsafe_code)]

use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf, process::Command};

const KERNEL_PIN: &str = "ed9a17640948e0d5e96aafe13a1d82650dc266a7dc9d56d5fc23c160fbcb0d69";
const BACKEND_PIN: &str = "721f7929b85f53c177c507cf3a76f5cdb0f661e8036b1fb936fa05da5b55813e";

fn read_pinned(path: &str, expected: &str) -> String {
    println!("cargo:rerun-if-changed={path}");
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    assert_eq!(
        hex::encode(Sha256::digest(&bytes)),
        expected,
        "{path} hash mismatch"
    );
    String::from_utf8(bytes).unwrap_or_else(|error| panic!("read {path}: {error}"))
}

fn replace_once(source: &str, from: &str, to: &str) -> String {
    assert_eq!(
        source.matches(from).count(),
        1,
        "unexpected patch context: {from}"
    );
    source.replacen(from, to, 1)
}

fn main() {
    const UPSTREAM: &str = "../../antigravity-7/butterfly-v4/src";
    println!("cargo:rerun-if-changed=kernel/opening.cuh");
    println!("cargo:rerun-if-env-changed=UOR_NVCC_ARCH");
    println!("cargo:rerun-if-env-changed=NVCC");
    if env::var_os("CARGO_FEATURE_CUDA").is_none() {
        return;
    }
    read_pinned(&format!("{UPSTREAM}/cuda_backend.rs"), BACKEND_PIN);
    let base = read_pinned(&format!("{UPSTREAM}/butterfly_kernels_v4.cu"), KERNEL_PIN);
    let addition = include_str!("kernel/opening.cuh");
    let source = replace_once(
        &base,
        "__device__ void scores_64_to_q24_probs_dev(",
        &format!("{addition}\n__device__ void scores_64_to_q24_probs_dev("),
    );
    let source = replace_once(
        &source,
        "s_loss_c = loss_and_grad_64_dev(s_scores64, t_coarse, loss_code, loss_param, s_dc);",
        "s_loss_c = opening_or_stock_loss(mask[t + 1U], s_scores64, t_slot, vocab_perm[0], false, loss_code, loss_param, s_dc, nullptr);",
    );
    let source = replace_once(
        &source,
        "s_loss_f = loss_and_grad_64_dev(s_scores64, t_fine, loss_code, loss_param, s_df);",
        "s_loss_f = opening_or_stock_loss(mask[t + 1U], s_scores64, t_slot, vocab_perm[0], true, loss_code, loss_param, s_df, nullptr);",
    );

    let arch = env::var("UOR_NVCC_ARCH").unwrap_or_else(|_| "compute_89".to_owned());
    let digits = arch
        .strip_prefix("compute_")
        .filter(|digits| digits.len() >= 2 && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .expect("UOR_NVCC_ARCH must be compute_<decimal capability>");
    let (major, minor) = digits.split_at(digits.len() - 1);
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("missing OUT_DIR"));
    let file = out_dir.join("paired_opening_v4.cu");
    let cubin = out_dir.join(format!("paired_opening_v4.sm_{digits}.cubin"));
    fs::write(&file, source).expect("write patched CUDA source");
    let nvcc = env::var_os("NVCC").unwrap_or_else(|| "nvcc".into());
    let status = Command::new(nvcc)
        .args(["-cubin", &format!("-arch=sm_{digits}"), "-O3", "-x", "cu"])
        .arg(&file)
        .arg("-o")
        .arg(&cubin)
        .status()
        .expect("invoke nvcc");
    assert!(
        status.success(),
        "nvcc failed building paired opening cubin"
    );
    println!("cargo:rustc-env=BFY_V4_INT_CUBIN={}", cubin.display());
    println!("cargo:rustc-env=BFY_V4_CAP_MAJOR={major}");
    println!("cargo:rustc-env=BFY_V4_CAP_MINOR={minor}");
}
