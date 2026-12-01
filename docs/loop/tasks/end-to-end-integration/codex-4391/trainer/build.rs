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
    println!("cargo:rerun-if-changed=../../codex-4390/trainer/kernel/opening.cuh");
    println!("cargo:rerun-if-changed=kernel/contrast.cuh");
    println!("cargo:rerun-if-env-changed=UOR_NVCC_ARCH");
    println!("cargo:rerun-if-env-changed=NVCC");
    if env::var_os("CARGO_FEATURE_CUDA").is_none() {
        return;
    }
    let backend = read_pinned(&format!("{UPSTREAM}/cuda_backend.rs"), BACKEND_PIN);
    let base = read_pinned(&format!("{UPSTREAM}/butterfly_kernels_v4.cu"), KERNEL_PIN);
    let opening = include_str!("../../codex-4390/trainer/kernel/opening.cuh");
    let contrast = include_str!("kernel/contrast.cuh");
    let source = replace_once(
        &base,
        "__device__ void scores_64_to_q24_probs_dev(",
        &format!("{opening}\n{contrast}\n__device__ void scores_64_to_q24_probs_dev("),
    );
    let source = replace_once(
        &source,
        "s_loss_c = loss_and_grad_64_dev(s_scores64, t_coarse, loss_code, loss_param, s_dc);",
        "s_loss_c = contrast_or_opening_loss(pair_phase, mask[t + 1U], s_scores64, t_slot, partner_slot, vocab_perm[0], false, weaker, loss_code, loss_param, s_dc);",
    );
    let source = replace_once(
        &source,
        "s_loss_f = loss_and_grad_64_dev(s_scores64, t_fine, loss_code, loss_param, s_df);",
        "s_loss_f = contrast_or_opening_loss(pair_phase, mask[t + 1U], s_scores64, t_slot, partner_slot, vocab_perm[0], true, weaker, loss_code, loss_param, s_df);",
    );
    let source = replace_once(
        &source,
        "uint64_t* __restrict__ out_seq_sup           // [batch_size]",
        "uint64_t* __restrict__ out_seq_sup,          // [batch_size]\n    uint32_t pair_phase,\n    int32_t* __restrict__ pair_gaps               // [gap A, gap B, separating head]",
    );
    let source = replace_once(
        &source,
        "            block_head_dots_64(s_buf2, coarse_centroids, s_scores64, dim, stages);\n            if (tid == 0U) {",
        r#"            uint32_t partner_slot = t_slot;
            if (pair_phase != 0U) {
                const uint32_t other = 1U - b_idx;
                partner_slot = vocab_perm[batch_tokens[(size_t)other * stride_tok + batch_lens[other] - 1U]];
            }
            if (pair_phase == PAIR_STAGE) {
                const bool fine = pair_distinguishes_fine(t_slot, partner_slot);
                const int16_t* field = fine
                    ? readout_emb + (size_t)t_coarse * HIER_FINE * dim
                    : coarse_centroids;
                block_head_dots_64(fine ? s_buf3 : s_buf2, field, s_scores64, dim, stages);
                if (tid == 0U) {
                    pair_gaps[b_idx] = s_scores64[pair_head_row(t_slot, fine)] -
                        s_scores64[pair_head_row(partner_slot, fine)];
                    if (b_idx == 0U) pair_gaps[2] = fine ? 1 : 0;
                }
                // Only the authenticated tail is supervised. All threads
                // exit together before any weight-gradient writes.
                return;
            }
            const bool weaker = pair_phase == PAIR_BACKWARD && b_idx == pair_weaker_lane(pair_gaps);
            block_head_dots_64(s_buf2, coarse_centroids, s_scores64, dim, stages);
            if (tid == 0U) {"#,
    );

    let arch = env::var("UOR_NVCC_ARCH").unwrap_or_else(|_| "compute_89".to_owned());
    let digits = arch
        .strip_prefix("compute_")
        .filter(|digits| digits.len() >= 2 && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .expect("UOR_NVCC_ARCH must be compute_<decimal capability>");
    let (major, minor) = digits.split_at(digits.len() - 1);
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("missing OUT_DIR"));
    // Keep the ordinary compatibility entry point at phase zero. The paired
    // launcher uses the identical kernel ABI with phase 1 and then phase 2.
    let backend = replace_once(
        &backend,
        "            b.arg(&mut d_sup);\n            #[allow(unsafe_code)]",
        "            let pair_phase = 0u32;\n            let mut d_gaps = self.stream.alloc_zeros::<i32>(3).map_err(|e| e.to_string())?;\n            b.arg(&mut d_sup);\n            b.arg(&pair_phase);\n            b.arg(&mut d_gaps);\n            #[allow(unsafe_code)]",
    );
    let (_, backend_module) = backend
        .split_once("#[cfg(feature = \"cuda\")]")
        .expect("find pinned Rust backend imports");
    fs::write(
        out_dir.join("cuda_backend.rs"),
        format!("#[cfg(feature = \"cuda\")]{backend_module}"),
    )
    .expect("write patched Rust CUDA backend");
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
