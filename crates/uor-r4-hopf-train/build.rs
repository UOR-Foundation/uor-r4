//! Ahead-of-time nvcc build of `src/kernels.cu` into PTX (NVRTC is banned project-wide).
//! CPU-only builds skip nvcc. The PTX targets `compute_80`, so the driver JIT-compiles it for the
//! 4090 (sm_89) and newer cards on rented pods.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=src/kernels.cu");
    println!("cargo:rerun-if-changed=src/attn.cu");
    println!("cargo:rerun-if-changed=src/moe.cu");
    println!("cargo:rerun-if-env-changed=NVCC");
    if env::var_os("CARGO_FEATURE_CUDA").is_none() {
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("hopf_kernels.ptx");
    let nvcc = env::var("NVCC").unwrap_or_else(|_| "/usr/local/cuda/bin/nvcc".to_string());
    let status = Command::new(&nvcc)
        .args([
            "-ptx",
            "-arch=compute_80",
            "-O3",
            // Exact IEEE: the Studio parity tests compare bits.
            "-ftz=false",
            "-prec-div=true",
            "-prec-sqrt=true",
            "--fmad=false",
            "-o",
        ])
        .arg(&out)
        .arg("src/kernels.cu")
        .status()
        .unwrap_or_else(|e| panic!("cannot run {nvcc}: {e}"));
    assert!(status.success(), "nvcc failed on src/kernels.cu");
}
