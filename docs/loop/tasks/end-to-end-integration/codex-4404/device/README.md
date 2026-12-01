# [codex] Banded V4 first-boundary observer

The observer accepts blind JSONL records with only `id` and `prefix`. IDs must be unique. Prefixes must start with BOS and contain original vocabulary IDs. Each record starts from fresh recurrent carry and shift. The two original Q15 artifacts are pinned by complete digest and must match their band code and the shared D1024 L6 ReGLU4 H8 sk16 configuration.

The CUDA source is generated from the SHA-256-pinned Claude evaluator at `814b5012eee76def3496ff8a497fef5aa4d53c0e`. The hooks save the 64 coarse scores and the live fine scores for the EOS probe and elected cell. After stock emission, the stock head operator sweeps all 64 fine cells. The observer checks the two live fine vectors against the sweep, then launches the unmodified kernel with three unread target sentinels per row. EOS, the elected token and a rotating losing-cell token check target mass and every carry and shift word against the observed state. All launches must elect the identical original ID. These checks sample the target-mass sweep and verify the winner, whole carry and whole shift. They do not independently observe every losing fine score or internal route.

Output retains original-ID indices. BOS gets a native raw fine score and rank 0 because it is ineligible. Rank 1 is the actual emitted ID. The complete order compares descending coarse score, ascending cell, descending fine score and ascending physical slot. Thus different cells never exchange priority based on their fine scores. The strongest third token for any supplied pair is the eligible smallest rank after excluding those two IDs. Q48 target masses are separately recorded as diagnostics. They do not determine election.

Capture schema `uor-r4.4404-first-boundary-capture/2` adds `pkm_slots_by_layer_head`. Each row records the 6 layers × 8 heads × 4 selected value-row slots at the last consumed prefix token. The hook copies the stock reader's selected slots immediately before the value loads. In each head's distinct value bank, slot `a*16+b` addresses the row starting at `(head*256+slot)*head_dim` words from that layer's PKM value base. Order is `[A0B0,A0B1,A1B0,A1B1]`, with the two subkeys from each side in stock selection order. The unmodified CUDA kernel does not export the slots. Its stock parity checks cover emitted ID and carry and shift words. Independent portable route checks use the same four-slot order.

## Rebuild on Wick

Populate a standalone staging tree. Use the workspace dependencies from the intended integration head, then overlay the native-vector crate and Claude implementation from their exact pinned commit.

```sh
base=1021ffa9e
pin=814b5012eee76def3496ff8a497fef5aa4d53c0e
parent=docs/loop/tasks/end-to-end-integration
unit="$parent/codex-4404/device"
trainer="$parent/claude-448/butterfly-v4"
git archive "$base" Cargo.toml Cargo.lock crates third_party | tar -x -C "$stage"
git archive "$pin" crates/uor-r4-native-vector "$trainer" | tar -x -C "$stage"
mkdir -p "$stage/$unit"
cp -R "$unit/." "$stage/$unit"
export CARGO_TARGET_DIR="$build/target"
cargo test --locked --offline --release --manifest-path "$stage/$unit/Cargo.toml"
cargo build --locked --offline --release --manifest-path "$stage/$unit/Cargo.toml"
driver="$CARGO_TARGET_DIR/release/v4-banded-boundary-device"
stock="$stage/$trainer/src/butterfly_kernels_v4.cu"
"$driver" generate-observer "$stock" "$build/observer.cu"
nvcc -cubin -arch=sm_89 -O3 -x cu "$stock" -o "$build/stock.sm89.cubin"
nvcc -cubin -arch=sm_89 -O3 -x cu "$build/observer.cu" -o "$build/observer.sm89.cubin"
cuobjdump --list-elf "$build/stock.sm89.cubin"
cuobjdump --list-elf "$build/observer.sm89.cubin"
sha256sum "$driver" "$stock" "$build/stock.sm89.cubin" "$build/observer.cu" "$build/observer.sm89.cubin"
```

The release schema is `uor-r4.4404-eval/1` and accepts fields `gpu_uuid`, `projection_sha256`, `stock_sha256`, `observer_sha256` and `observer_driver_sha256`, together with the schema field. Supply the exact GO digest. Preflight authenticates and parses inputs without opening a CUDA context.

```text
v4-banded-boundary-device preflight GO GO_SHA BLIND_JSONL {band0,band1} ARTIFACT STOCK_CUBIN OBSERVER_CUBIN
v4-banded-boundary-device capture GO GO_SHA BLIND_JSONL {band0,band1} ARTIFACT STOCK_CUBIN OBSERVER_CUBIN NEW_OUTPUT
```

For capture run under the released exclusive lock. Set `CUDA_VISIBLE_DEVICES` to the released SM89 UUID and set both `CUDA_DISABLE_JIT` and `CUDA_DISABLE_PTX_JIT` to `1`. Leave both force-JIT variables unset. Compare original-ID proposals and carry and shift SHA-256 fingerprints to the independent ordinary and common-prefix client captures before interpreting scores.
