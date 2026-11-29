# [codex] Frozen ordinary and physical free generation

This adapter uses the retained 4388 shipping `uor-chat` executable and the canonical 4386 SM89 replay evaluator. It consumes the label-free `projection.jsonl` and the ordinary role files adjacent to that projection. Each history starts cold and permits eight greedy proposals including EOS or an invalid BOS stop. EOS and BOS terminate without a state commit. The final content token at the cap is committed and its state boundary is retained.

Build on Wick without launching a model or CUDA context.

```sh
cargo build --locked --offline --release --features physical --manifest-path client/Cargo.toml
```

Run host preflight before releasing the captures. The top session supplies the independent hash of the common `uor-r4.4396-eval/1` GO and the listed GPU UUID. The preflight re-encodes all 64 authenticated literal role files. The physical path only requires the projection file. Supply fresh output paths whose parents already exist.

```text
v4-frozen-client preflight GO GO_SHA PROJECTION TOKENIZER
v4-frozen-client ordinary GO GO_SHA PROJECTION TOKENIZER CHAT ARM CHECKPOINT CANONICAL_MANIFEST ORDINARY_ROOT/ARM
v4-frozen-client physical GO GO_SHA PROJECTION TOKENIZER ARM CHECKPOINT CUBIN PHYSICAL_ROOT/ARM
v4-frozen-client parity GO GO_SHA PROJECTION TOKENIZER ORDINARY_ROOT PHYSICAL_ROOT NEW_PARITY_JSON
```

Set `CUDA_VISIBLE_DEVICES` to the GO UUID for the physical path. Set `CUDA_DISABLE_PTX_JIT=1` and `CUDA_DISABLE_JIT=1`, and unset `CUDA_FORCE_PTX_JIT` and `CUDA_FORCE_JIT`. Dispatch the `frozen`, `true`, and `exchanged` arms against the corresponding sealed 4395 checkpoint. The retained cubin and tokenizer are under 4395's `dispatch/inputs` directory.

Use the original 304-byte 4391 frozen canonical manifest. Its SHA-256 is `6318212581f3fe18f187662088454b75d7b366f4fb43685b893a24408640baaa`. The ordinary driver substitutes only the known checkpoint digest and passes those manifest bytes to the shipping client. Each arm verifies the checkpoint, tokenizer and manifest total of 20,661,285 bytes before serving. Each ordinary trace binds the substituted canonical manifest hash.

Captures are written to `capture.json` under each arm directory. The parity command validates provenance and compares every emitted original token ID, response byte, stop decision and boundary. A boundary is the consumed token count and the SHA-256 hashes of raw little-endian i32 carry and shift history. The adapter does not expose internal routes or addresses. A matching invalid BOS remains an invalid termination and is counted in the parity summary.
