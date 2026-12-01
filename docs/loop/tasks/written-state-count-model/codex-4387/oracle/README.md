# Original trainer exposure oracle

The [Wick result](oracle.json) binds the original trainer commit `0e74766ca27b7495cc4199dfa91c26925abeb60d` and reproduces the dialogue, step, position, and target totals in the saved Arm 1 report. The host build extracts the original TRAIN-only prefix loaders, SplitMix64, scheduler, stage setup, and packed-window construction byte-for-byte from that git object. The observer uses the report's trainer configuration and checks every stage against the frozen report. Its target predicate is the pinned CUDA source's `mask[t+1] != 0`; it runs as integer data inspection without linking a model or CUDA.

The verified physical inputs are `train.tokens.u16` (1,475,085,304 bytes) and `train.mask.u8` (737,542,620 bytes) in `/mnt/plexpool/uor-r4-corpus/runs/20261127-antigravity-gate0-d87-proto2/corpus` on Wick. Each original loader checks its full-file SHA-256 before it returns the 252,000,000-position prefix for scheduling. The only other input is the frozen aggregate Arm 1 training report.

## Reproduce

Run from this repository's root. Wick needs Rust 1.97.1 or a compatible version and the locked dependencies in its Cargo cache.

```sh
unit=docs/loop/tasks/written-state-count-model/codex-4387/oracle
report=docs/loop/tasks/end-to-end-integration/antigravity-7/evidence/v4_d512_l10_reglu4_h8sk32_report.json
build=$(mktemp -d)
sh "$unit/extract.sh" "$build"
remote=$(ssh wick 'umask 077 && mktemp -d /mnt/plexpool/uor-r4-corpus/runs/codex-4387-oracle.XXXXXXXX')
scp -qr "$build/Cargo.toml" "$build/Cargo.lock" "$build/src" "$report" "wick:$remote/"
ssh wick "cd '$remote' && ~/.cargo/bin/cargo build --release --offline --locked && ./target/release/v4-exposure-oracle /mnt/plexpool/uor-r4-corpus/runs/20261127-antigravity-gate0-d87-proto2/corpus v4_d512_l10_reglu4_h8sk32_report.json > oracle.json"
ssh wick "sha256sum '$remote/oracle.json'"
```

Expected result SHA-256 is `99d30381a11b2a46e842f9cdb6061169d1c9535a03e17b6a334d9466b6bc8b01`.

## Digest convention

- `packed_window_tokens_sha256` hashes the lane's 513 token IDs per optimizer step in ascending step order, each as two little-endian bytes. `packed_window_mask_sha256` hashes the matching 513 effective mask bytes per step. Each interior boundary slot appears in both adjacent windows.
- `prefix_tokens_sha256` and `prefix_mask_sha256` hash the corresponding lane prefix once, including its final lookahead slot. Prefix length is `steps * 512 + 1`. Scheduled positions include the unused tail from balancing by shortest lane.
- A target uses the mask of the next slot, including lookahead for the last input in each window. A BOS input resets its lane at either position zero or a mid-window position. The run asserts every lane's first token is BOS and each noninitial window starts on the previous window's terminal lookahead token and mask.
- The 4× SFT EOS flag changes loss and gradients and the kernel still increments its supervised count by one. The nominal weighted count in the report is an arithmetic annotation for the 37,092 SFT EOS targets. The unweighted SFT exposure has 32,214,358 supervised positions.

## Source-coordinate witness

For this companion run, substitute `extract-coordinates.sh` for `extract.sh` in the recipe. The wrapper instruments the extracted scheduler immediately after `lanes_tok[min_lane].extend_from_slice(&tokens[ds..de]);` to record the exact half-open source extent and its selected lane. The original trainer source is read-only. Use the same build and run command and extract the small receipt with:

```sh
jq '{trainer_commit, batch_size, stages: [.stages[] | {stage, coordinates}]}' instrumented-output.json
```

Each lane digest is SHA-256 of its observed dialogue append extents in order. Each extent encodes `logical_start`, `source_start`, and `length` as three consecutive little-endian unsigned 64-bit integers. The last retained extent stops at `steps * 512 + 1` so the digest covers the final lookahead slot. Logical offsets are zero-based within each lane. Source offsets are zero-based token indices after the 64-byte UORT header. The stage digest hashes the concatenation of the 192 raw 32-byte lane digests in lane order, without separators.

The [coordinate receipt](coordinates.json) has SHA-256 `85ed8ce0772fa9e0598bf04637eb8591691353f1da76d6c80fbc152b8611cc3d`. Removing only `coordinates` from each stage in the full instrumented Wick result reproduced the original `oracle.json` byte for byte.

## Compare the witness to the compact tape

The [tape verifier](../tape/README.md) reproduces the coordinate comparison along with the content-digest comparison. From the tape crate with `tape` set to the generated tape's absolute path:

```sh
cargo run --release --locked -- verify "$tape" ../oracle/oracle.json ../oracle/coordinates.json
```

The [independent comparison receipt](coordinate-comparison.txt) records the three matching coordinate digests and extent counts for the compact tape with SHA-256 `ea40987e4f2f26c466156952d3e2ed27b8de021d83f09eabfe12f3ed7cf28210`.
