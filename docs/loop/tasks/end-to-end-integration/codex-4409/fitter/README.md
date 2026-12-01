# [codex] Final native product-key fit and matched head control

Both fits start with the same sealed 4408 crossed checkpoint. Each replays the 24 complete crossed TRAIN histories from zero carry and shift, masks all prompt and padding tokens, and supervises exactly the same 108 original IDs per sweep, including 24 EOS targets. The adapter reconstructs each history by checking that successive blind prefixes extend by exactly the prior labeled original ID. It refuses unmatched boundaries, internal BOS or EOS, and any change in the packed mask's target order. The stock device reports the supervised count separately on each sweep.

The stock band-aware V4 forward/backward and optimizer kernels are loaded from the SHA-pinned AOT SM89 cubin. The output head computes its existing per-cell geometric loss. Stock backward computes the signed gradients through the two heads and through the active product-key value and positive-score key paths. Every batch uses the same operator, native Q15 weights, gradients, zero-initialized integer optimizer moments, LR Q8 2048, epsilon 16, deterministic seeds, zero weight decay and no EOS reweighting. Updates run once per whole batch for 256 optimizer steps. A first-step failure to change an allowed bank stops that arm. The per-sweep receipt records the counted targets, loss, nonzero gradients, gradients with absolute magnitude at least 8, and changed words for every allowed bank.

| Arm | Native tensor slices the optimizer may write | Zero-based byte window, end exclusive |
| --- | --- | --- |
| Final PKM | Layer 6 key A, key B, value | 21,177,404–21,734,460 |
| Matched head | Fine readout rows, coarse centroid rows | 8,396,860–16,916,540 |

The stock packer's flat shape and offsets cross-check each permitted window independently of the UORBFY04 serializer. Only the allowed slices are given to the optimizer. The fitter verifies that other moments remain zero, and that the entire serialized artifact outside the selected window and eight-byte checksum is byte-identical to the parent. The step counter is part of the frozen header. The output is written with the stock serializer and independently reopened from disk through its checksum and format parser.

## Build and run

Populate a stage with repository dependencies, overlay the band-aware native-vector crate and V4 source from commit `814b5012eee76def3496ff8a497fef5aa4d53c0e`, and place this fitter at the same workspace-relative path. Use the stock source under that commit's `docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src`. The archived stock cubin used in 4404 includes the training and optimizer, as well as the evaluator. The build verifies all three source and binary digests before creating the driver. A build without the CUDA feature supports host preflight with the same band-aware dependency.

```sh
export PKM_V4_STOCK_CUDA="$stock/butterfly_kernels_v4.cu"
export PKM_V4_STOCK_BACKEND="$stock/cuda_backend.rs"
export PKM_V4_STOCK_CUBIN="$build/stock.sm89.cubin"
/usr/local/cuda/bin/nvcc -cubin -arch=sm_89 -O3 -x cu "$PKM_V4_STOCK_CUDA" -o "$PKM_V4_STOCK_CUBIN"
cargo build --locked --offline --release --features cuda --manifest-path "$fitter/Cargo.toml"
"$fitter/audit-stock.sh" "$PKM_V4_STOCK_CUBIN" "$binary" "$build/audit"
"$binary" preflight "$parent" "$train/blind.jsonl" "$train/crossed.jsonl"
```

Use the unit dispatcher and its exclusive Wick lock for device work, and bind the exact fitted binary and cubin in the release before either actual TRAIN fit. The fitter requires an isolated GPU UUID, SM89, and PTX JIT disabled.

```text
v4-final-pkm-fit finite PARENT NEW_FINITE_DIR
v4-final-pkm-fit fit-pkm PARENT TRAIN_BLIND CROSSED_LABELS NEW_PKM_DIR
v4-final-pkm-fit fit-head PARENT TRAIN_BLIND CROSSED_LABELS NEW_HEAD_DIR
```

The finite fixture uses four synthetic histories on the pinned checkpoint. A zero-label mask and a zero optimizer rate exercise the negative path. One active update must change every final PKM bank and each changed word must have a nonzero raw gradient. The stock CUDA and portable Rust paths compare raw final-bank gradients and every carry and shift word before and after reopening, then compare original-ID elections at all 15 supervised boundaries. The output includes the blind synthetic prefixes and the gradient and delta row indices for independent active-slot coverage and route checks.

Prepared and stock CUDA election comparisons apply only where the stock evaluation kernel records an election. Both paths still consume the full prefix. Ordinary client and held comparators live outside this fitter.
