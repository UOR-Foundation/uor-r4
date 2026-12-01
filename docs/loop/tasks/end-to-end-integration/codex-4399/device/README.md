# [codex] Frozen first-boundary GPU observer

The driver starts a new native session per authenticated 4398 prefix and observes the first ordinary proposal. It accepts no answer IDs or labels. It checks the input prefix projection, the three saved checkpoint digests, the stock CUDA binary and the released observer binary and driver. The checkpoint parser validates the original-ID to internal-slot permutation. Capture requires the selected SM89 device UUID and disabled CUDA JIT.

The generated observer extends the SHA-256-pinned stock CUDA evaluator. It copies the stock signed integer coarse scores and the two live fine cells for the EOS placeholder and the elected cell. After the ordinary election, it uses the stock head operator on all 64 fine cells and key-addresses the resulting Q48 masses by original token ID. The live fine snapshots must match the sweep word for word. An independent launch of the unmodified stock cubin then tests EOS, the winner and a probe in a losing cell on each row. It checks stock first ID, every carry and shift word and the sampled native target masses. The losing probe rotates by row. These checks do not independently verify every losing raw score or internal route. The prior ordinary client outputs are checked by the downstream grader.

The capture writes one JSON object per condition, with rows indexed by blind projection ID. Scores are stored as 64 signed coarse words in cell order and 4,096 signed fine words in internal-slot order. Resolve an original ID to its slot using the captured `vocab_perm`. BOS has a physical fine score but is ineligible to win. Its mass entry is zero. The hierarchical writer elects the best coarse cell first, breaking coarse ties by lower cell, then elects the eligible highest fine score in that cell, breaking fine ties by lower fine slot. Native Q48 masses are a separate diagnostic and do not determine the writer's proposal.

## Build and release

Build in an owned Wick staging directory with the source tree available. These build and preflight commands do not execute inference.

```sh
task=docs/loop/tasks/end-to-end-integration/codex-4399/device
stock_source=docs/loop/tasks/end-to-end-integration/antigravity-7/butterfly-v4/src/butterfly_kernels_v4.cu
export CARGO_TARGET_DIR="$stage/device-target"
cargo test --locked --offline --release --manifest-path "$task/Cargo.toml"
cargo build --locked --offline --release --manifest-path "$task/Cargo.toml"
driver="$CARGO_TARGET_DIR/release/v4-first-boundary-device"
"$driver" generate-observer "$stock_source" "$stage/observer.cu"
/usr/local/cuda/bin/nvcc -cubin -arch=sm_89 -O3 -x cu "$stage/observer.cu" -o "$stage/observer.sm89.cubin"
/usr/local/cuda/bin/cuobjdump --list-elf "$stage/observer.sm89.cubin"
/usr/local/cuda/bin/cuobjdump --list-ptx "$stage/observer.sm89.cubin"
sha256sum "$driver" "$stage/observer.cu" "$stage/observer.sm89.cubin"
```

The top-session release uses schema `uor-r4.4399-eval/1` and the fields `observer_sha256`, `observer_driver_sha256` and `gpu_uuid`. Pass the exact release digest. The 4398 projection, checkpoints and stock cubin have fixed digest pins in the driver.

```text
v4-first-boundary-device preflight GO GO_SHA PROJECTION ARM CHECKPOINT STOCK_CUBIN OBSERVER_CUBIN
v4-first-boundary-device capture GO GO_SHA PROJECTION ARM CHECKPOINT STOCK_CUBIN OBSERVER_CUBIN NEW_OUTPUT
```

Dispatch only with the released UUID in `CUDA_VISIBLE_DEVICES`, `CUDA_DISABLE_JIT=1` and `CUDA_DISABLE_PTX_JIT=1`, and both force-JIT variables unset. Use fresh output files named `frozen.json`, `true.json` and `exchanged.json` in a new capture directory. Keep truth out of these launches and seal the three captures before grading.
