# Ordinary V4 capture and independent CUDA replay

The ordinary browser-compatible native transition is exercised through the unchanged
`uor-chat --butterfly-v4` command from the band-aware study source. The capture tool
sends it only the original message objects and the common generation cap. It checks the
client's independently encoded prefix against the frozen token IDs and preserves the
actual response bytes, emitted IDs, stop reason and state boundary fingerprints. Each
row's message bytes and raw native trace are retained beside the JSONL.

The CUDA replay calls the unmodified AOT stock evaluator kernel. It restarts from the
same prompt on each step because this stock evaluator starts with zero state on every
launch. Each emitted ID is the stock CUDA kernel's own output. The replay never feeds
ordinary output IDs or grading targets to the kernel. It compares the two independently
generated sequences, stop reasons and SHA-256 of the raw little-endian i32 carry and
shift history at every reached boundary. It also checks the commit of the final content
token at cap. This checks the recurrent words observable through the stock kernel.
The stock kernel does not report per-layer PKM selections.

## Compile on Wick

Prepare a private archive of main at `838a25ff526d3c956509909a8ff79e1946d7d672`
with the root manifests, crates, third_party, xtask, tools/lab-runner and the M1
scorer instrument. Overlay exactly these sources from
`814b5012eee76def3496ff8a497fef5aa4d53c0e`.

- `crates/uor-r4-native-vector/` sources, retaining the base Cargo.toml for the locked workspace.
- `crates/uor-r4-integer/src/bin/uor-chat-butterfly-common.rs`
- `crates/uor-r4-integer/src/bin/uor-chat-butterfly-v4.rs`
- `crates/uor-r4-integer/src/ordinary_p4.rs`
- `crates/uor-r4-tokenizer/src/dialogue.rs`
- `docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src/cuda_backend.rs`

Copy this client directory into the staged tree and run both locked builds under
the same private target directory.

```sh
cargo build --release --locked -p uor-r4-integer --bin uor-chat \
  --no-default-features --features butterfly-v4-client
cargo build --release --locked --manifest-path \
  docs/loop/tasks/end-to-end-integration/codex-4404/client/Cargo.toml --bin v4-carry-client
```

## Run under the registered FIT and GO

```sh
v4-carry-client ordinary "$MODEL" "$MODEL_SHA" "$TOKENIZER" \
  "$PROJECTION" "$PROJECTION_SHA" "$CAP" "$PINNED_CHAT" "$NEW_OUTPUT"
v4-carry-client parity "$MODEL" "$MODEL_SHA" "$TOKENIZER" \
  "$PROJECTION" "$PROJECTION_SHA" "$CAP" "$STOCK_SM89_CUBIN" "$CUBIN_SHA" \
  "$NEW_OUTPUT/capture.jsonl"
```

Hold the shared Wick GPU lock and use the registered GPU UUID with CUDA JIT
disabled for parity. For the historical program check, run the `guard` mode twice
with the archived 4403 unbanded D512 artifact and the same projection, first with
the sealed 4403 ordinary executable and then with the pinned ordinary executable.
Compare the two resulting captures byte for byte. The guard uses the first two
rows with the same generation cap and passes no reader option.

## Independent PKM slot comparison

Use a separate copy of the pinned portable sources and a separate build target.
From that private source root, apply the minimal observation patch and compile
only the diagnostic binary.

```sh
patch -p1 < docs/loop/tasks/end-to-end-integration/codex-4404/client/portable-pkm.patch
cargo build --release --locked --manifest-path \
  docs/loop/tasks/end-to-end-integration/codex-4404/client/Cargo.toml --bin pkm-route
```

After FIT and GO, compare the native read on every original-ID request with the
corresponding device observer row.

```sh
pkm-route "$MODEL" "$MODEL_SHA" "$PREFIX_REQUESTS" "$REQUESTS_SHA" \
  "$OBSERVER_JSONL" "$OBSERVER_SHA"
```

The patch reports the stock prepared operator's selection immediately before
it reads each value row. Only the final consumed token is observed for each
prefix. Each head reports its four original local slots as
`a * 16 + b` in order `A0B0, A0B1, A1B0, A1B1`. The checker also compares the
winner and both native recurrent fingerprints. It caches duplicated prefix
requests without dropping any row checks. It measures route parity and has no
effect on the ordinary or stock CUDA rollout.
