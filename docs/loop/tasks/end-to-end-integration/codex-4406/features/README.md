# Native answer boundary feature capture

The runner consumes a blind JSONL file with one `{id, prefix}` per boundary. IDs are unique nonnegative integers. Each prefix is an original-ID stream including initial BOS. The evaluator runs from stock initial state and places a masked EOS sentinel beyond the prefix to request the head election at that boundary. The evaluator does not consume the sentinel.

For each boundary the pinned evaluation kernel elects an original ID. A second launch from the same initial state copies the final projected `h_coarse` and `h_fine` signed i32 words to global memory. This variant elects from the recorded words with the same stock integer head operators, weights, admission rules, and tie order. A winner mismatch or any changed word in the 6 × 1,024 carry and 6 × 7 × 1,024 shift history aborts capture. Records expose the stock winner and SHA-256 of the raw signed i32 state words in little-endian layer-major order. The diagnostic mass is never used as a target or as an input to fitting.

The output is a new JSONL file containing `id`, `h_coarse`, `h_fine`, `winner`, `carry_i32le_sha256` and `shift_hist_i32le_sha256`. The runner emits it only after all parity checks pass. The calling dispatch adds the output to the run's checksum manifest.

## Build and run

Use the pinned 4405 dependency staging tree and Claude 448 evaluator source, with the 4404 device contract present at its normal repo path. Copy this crate into the same relative directory in that tree.

```sh
unit=docs/loop/tasks/end-to-end-integration/codex-4406/features
trainer=docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4
export CARGO_TARGET_DIR="$build/target"
cargo build --release --locked --offline --manifest-path "$stage/$unit/Cargo.toml"
driver="$CARGO_TARGET_DIR/release/v4-native-answer-features"
"$driver" generate "$stage/$trainer/src/butterfly_kernels_v4.cu" "$build/features.cu"
nvcc -cubin -arch=sm_89 -O3 -x cu "$build/features.cu" -o "$build/features.sm89.cubin"
cuobjdump --list-elf "$build/features.sm89.cubin"
cuobjdump --list-ptx "$build/features.sm89.cubin"
```

The release JSON has schema `uor-r4.4406-features/1` and fields `driver_sha256`, `gpu_uuid`, `requests_sha256`, `checkpoint_sha256`, `stock_sha256` and `features_sha256`. The stock cubin digest is fixed to the 4404/4405 value. The pinned checkpoint must load as V4 D1024/L6/V4096 with band 1, ReGLU4, and PKM H8/S16. The dispatcher binds the frozen parent or validates a fitted child against the parent before issuing its release.

```text
v4-native-answer-features preflight GO GO_SHA REQUESTS CHECKPOINT STOCK_CUBIN FEATURES_CUBIN
v4-native-answer-features capture GO GO_SHA REQUESTS CHECKPOINT STOCK_CUBIN FEATURES_CUBIN NEW_JSONL
```

Preflight parses all inputs without opening CUDA. The capture dispatcher holds the shared Wick GPU lock before launch. It sets `CUDA_VISIBLE_DEVICES` to the released physical RTX 4090 UUID, sets `CUDA_DISABLE_PTX_JIT=1` and `CUDA_DISABLE_JIT=1`, and unsets both `CUDA_FORCE_PTX_JIT` and `CUDA_FORCE_JIT`.
