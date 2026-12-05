# Mainline integration compatibility: AR-019b–i

This directory was copied from original research commit `1bd4b06e7638ecd2e745a5e341342324e5a60edc` without changing frozen research evidence or scientific outcomes. To compile independently against the canonical mainline before stacked S56 PRs have merged, three research-only Rust binaries switch the imported fixture roster from `../../../s56/src/roster.rs` to `../../../s49/src/roster.rs`:

- `src/bin/assoc_binding.rs`
- `src/bin/query_delta.rs`
- `src/bin/query_learning.rs`

The S49 and S56 roster source files were verified byte-identical **SHA256 `3a86b86baa6a15d3014ff242549871ab2fb98cf27af4322e1f56424e9b59e50a`**, and S49 is already in protected main. This is a dependency-path compatibility fix, not a change to training data, BPE values, source/evaluation split, native algorithm, original checkpoint, or any reported receipt. All scripts and experiment receipts remain original.

The sole omitted original large binary is documented separately in `evidence/LARGE-NATIVE-RECEIPT.md` and remains available at the archived historical commit with verifiable compressed and decompressed SHA-256. The original full research branch is intentionally preserved.
