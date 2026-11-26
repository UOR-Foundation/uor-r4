# TRAIN staging and D11 readback on Wick

The fixture stages exact original user token spans from the signed TRAIN tape. The previously verified opposing qualifiers identify the three ordered gold byte ranges. The serving `Query::scope_triples` enumerates all candidate tuples in their native order. The packet preserves every address tuple, including same-admission rivals and coordinate aliases. Only staging and offline evaluation use gold annotations.

The learner packet uses little-endian words. A u32 version (2) and a u32 pair count precede the records. Each record has a u32 family followed by its TAKE and DEFER sides. A side contains a counted array of candidate byte spans (two u32 words) and native points (96 i16 words), a counted array of candidate triples (three u32 point indices), and the gold triple index (u32). Pairs follow the ascending signed pair ID. Folds 0 through 7 each exclude their numbered family. Fold 8 uses all eight families.

On Wick, build the locked fixture in an isolated source tree. The tree needs the checked-out workspace crates and the predecessor's `fit/measured/models.jsonl` alongside this study. Use a new output directory for each stage and pack invocation.

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
run="$runs/20261125-codex-within-prompt-scope-margin"
previous="$runs/20261125-codex-bound-instruction-state"
base="$previous/fit-physical-v1/models"
codec="$previous/custody-v1/signed/tokenizer.json"
teacher="$runs/20261125-codex-joint-paired-margins/panel/train-v1/teacher.jsonl"
build="$run/build-fixture-v2"
fit="$build/source/docs/loop/tasks/m2-train-grounded-replies/codex-4281/fit"
tool="$build/target/release/scope-margin-fixture"
CARGO_TARGET_DIR="$build/target" cargo build --release --offline --locked --manifest-path "$fit/Cargo.toml"
"$tool" stage "$base" "$codec" "$teacher" "$previous/fit-physical-v1/primary.words" "$run/train"
```

The packer checks the physical fit repeat, all bank counts and origin slots, and all four unchanged action banks. It regenerates the entire TRAIN packet from the pinned teacher and verifies the original ACT05 D11 and separate reader for every fold against the published predecessor manifest. Every output reader retains the complete original ACT04 bytes. The loaded D11 must reproduce the exact learned state and signed parent bytes at the predecessor's exact byte length for the same fold.

Seal the reviewed files before the physical fit. The standard `sha256sum` manifest supports absolute paths or paths relative to the manifest directory. It requires one line each for the new `device.cu`, `scope-margin-device-aot`, `scope-margin-fixture`, `scope-pairs.bin`, `baseline.words`, `PRE-RUN.md`, and `FIT.md`. The device build ledger also binds the predecessor CUDA rank source. Record the manifest's SHA-256 in the dispatch record and place it in `config_sha256` for the pack command.

```sh
device="$run/device-build-v1"
config="$run/fit-config.sha256"
sha256sum -- "$device/source/codex-4281/fit/device.cu" \
  "$device/scope-margin-device-aot" "$tool" "$run/train/scope-pairs.bin" \
  "$run/train/baseline.words" "$pre_run/PRE-RUN.md" "$review/FIT.md" \
  "$device/SHA256SUMS" > "$config"
sha256sum -- "$config"
```

After the authorized physical fit and repeat, supply both outputs and the recorded config digest. Each D11 stores its per-fold binding digest. The binding records the exact baseline D11 and fit config, TRAIN packet and annotations, physical outputs, and reviewed components. Ordinary capture and physical linking use the nine D11 entries in `models.sha256`. The full `PACK.sha256` also verifies the readers, bindings, model manifest and D11 checksum ledger.

```sh
physical="$run/device-fit-v1"
"$tool" pack "$base" "$codec" "$teacher" "$run/train" \
  "$physical/primary.words" "$physical/repeat.words" "$config" "$config_sha256" "$run/models"
(cd "$run/models" && sha256sum --strict --check PACK.sha256 models.sha256)
```

After the held reference is frozen and stock history is attached, use the same replay command with either model tree. Replay verifies and loads the actual D11s. The per-row inventory records exact address matches, the one-based gold rank, all gold-score ties, and the signed distance gap to the nearest wrong-address tuple. `queries.bin` and `rust.words` use the predecessor rank ABI. Under the device lease, compare the device-exported words to `rust.words` before interpreting reader outcomes.

```sh
"$tool" replay "$base" "$codec" "$base" "$reference" "$run/replay-baseline"
"$tool" replay "$base" "$codec" "$run/models" "$reference" "$run/replay-fit"
cmp "$run/replay-baseline/queries.bin" "$run/replay-fit/queries.bin"
```
