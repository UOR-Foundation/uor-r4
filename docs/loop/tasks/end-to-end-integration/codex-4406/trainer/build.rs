use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=kernel/fit.cu");
    println!("cargo:rerun-if-env-changed=NVCC");
    if env::var_os("CARGO_FEATURE_CUDA").is_none() {
        return;
    }
    let cubin = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("answer-fit.sm_89.cubin");
    let status = Command::new(env::var_os("NVCC").unwrap_or_else(|| "nvcc".into()))
        .args(["-cubin", "-arch=sm_89", "-O3", "kernel/fit.cu", "-o"])
        .arg(&cubin)
        .status()
        .expect("invoke nvcc");
    assert!(status.success(), "nvcc failed to build SM89 fitter");
    println!("cargo:rustc-env=ANSWER_FIT_CUBIN={}", cubin.display());
}
