# [codex] Frozen V4 physical observer

The driver uses the published 4386 SM89 cubin for the complete greedy continuation. It replays the same original-ID prefix with a separate observer generated from the SHA-256-pinned V4 CUDA source. The observer writes the final normalized integer hidden vector and all 64 coarse score words. It records the fine score field of the elected cell, and computes two fixed candidate cells after the native election. Each score field is indexed by original token ID with BOS omitted. The fixed candidate order is 677, 924. The capture includes per-boundary hashes of all carry and shift words and the first boundary's physical product-key read slots and Q15 weights in layer, head, top-four order. Those indices address the learned product-key table.

The observer has to match the exact cubin's first greedy original ID and first carry and shift hashes. Reconstructing both branches of the hierarchical election from the observer must reproduce that ID, including the stock lower-slot tie rule. Duplicate fine cells have to agree bit for bit. Two stock cubin launches per arm replace the masked final probe with each fixed candidate as a mass sentinel. These terminal sentinels are never consumed. Each original-ID winner must remain invariant, and each canonical target Q48 mass must equal the mass reconstructed from the observed coarse and candidate-cell raw scores using the shared integer transform. This independently catches score or address discrepancies that change mass. Distinct raw fields can have the same mass.

## Build and release

Run from the repository root on the dispatch build host, with outputs in an owned directory. The host build and tests perform no model inference.

```sh
task=docs/loop/tasks/end-to-end-integration/codex-4396/device
stock=docs/loop/tasks/end-to-end-integration/antigravity-7/butterfly-v4/src/butterfly_kernels_v4.cu
CARGO_TARGET_DIR="$work/device-target" cargo test --locked --offline --release --manifest-path "$task/Cargo.toml"
CARGO_TARGET_DIR="$work/device-target" cargo build --locked --offline --release --manifest-path "$task/Cargo.toml"
driver="$work/device-target/release/v4-frozen-fact-device"
"$driver" generate-observer "$stock" "$work/observer.cu"
/usr/local/cuda/bin/nvcc -cubin -arch=sm_89 -O3 -x cu "$work/observer.cu" -o "$work/observer.sm89.cubin"
/usr/local/cuda/bin/cuobjdump --list-elf "$work/observer.sm89.cubin"
/usr/local/cuda/bin/cuobjdump --list-ptx "$work/observer.sm89.cubin"
/usr/local/cuda/bin/cuobjdump --dump-sass "$work/observer.sm89.cubin" > "$work/observer.sass"
sha256sum "$driver" "$work/observer.cu" "$work/observer.sm89.cubin"
```

The independently pinned GO uses schema `uor-r4.4396-eval/1`. The observer reads `projection_sha256`, `candidate_ids_sha256`, `cubin_sha256`, `observer_sha256`, `observer_driver_sha256`, the three `checkpoints` hashes, and `gpu_uuid`. Keep the label-bearing roster off the device launch path. The host preflight checks all file identities, the frozen arm pins, the checkpoint format and the ordered projection.

```text
v4-frozen-fact-device preflight GO GO_SHA PROJECTION CANDIDATE_IDS ARM CHECKPOINT CANONICAL_CUBIN OBSERVER_CUBIN
v4-frozen-fact-device capture GO GO_SHA PROJECTION CANDIDATE_IDS ARM CHECKPOINT CANONICAL_CUBIN OBSERVER_CUBIN NEW_OUTPUT
```

The capture command requires an existing output parent and writes a new file, conventionally `observer/ARM/capture.json`. Dispatch with the released `CUDA_VISIBLE_DEVICES` UUID and `CUDA_DISABLE_PTX_JIT=1` and `CUDA_DISABLE_JIT=1`. The observer checks the physical device UUID and SM89 capability directly through the driver. A continuation stops after EOS or eight proposals. The native boundary convention records the state that proposed EOS and leaves EOS uncommitted. An invalid BOS later in continuation is preserved as `invalid_bos` and left uncommitted. At the cap the driver records the additional boundary after committing the last emitted content ID. The observer's raw score and feature trace is confined to the final input-prefix boundary.
