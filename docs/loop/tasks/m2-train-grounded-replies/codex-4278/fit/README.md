# Wick fit and readback

The learned payload contains seven banks in order. They locate affirmed, excluded and referenced source occurrences, first role Home and Job, and pending Stop and Continue. A point occupies 192 bytes. The per-bank prototype count is a u32 followed by that many points, each with three ordered 32-coordinate signed i16 projections. All words in the binary interface are little-endian. The payload is the selected native state. It carries no teacher, prompt IDs, lexical names, tags for individual prompts, or expected replies.

The source-query contract is implemented in `role_action/instruction/learned/query.rs`. Original dialogue token IDs and the signed D11 codebook produce the integer points. Unicode lexical term boundaries and physical clause fences propose addresses. Exact repetition in the decoded current user turn, diagnostic byte offsets, and checked BPE token coverage establish physical source identity. Nearest scope ranks whole triples and withholds ties. Role and ending ranks retain their own original supporting clause and withhold ties across classes. The role-only and ending-only replay arms receive the same independently supplied fields as the ordinary diagnostic. CUDA rank receives the same already projected integer candidate points and source addresses as portable Rust. It does not implement another tokenizer or source proposal operator.

## Repack the measured fit on Wick

Use the frozen Rust executable at `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state/build/fit-v1/target/release/bound-instruction-fit` or a byte-identical copy. The wrapper verifies its SHA-256 before invoking the historical packer. Run the commands from a checkout containing this recipe on Wick. Set `REPACK_INPUT_RUNS` to a read-only snapshot of the dataset's `runs` directory when available. The teacher and tokenizer paths below point to the files themselves so the archived absolute symlinks do not escape a snapshot.

The wrapper checks the exact tokenizer, teacher, training points and provenance, fit config, and both device fits. It checks each matched ACT04 base against that fold's recorded artifact digest. It then verifies the nine D11 digests through the regenerated `models.sha256`, the nine readers and the per-fold `manifest.jsonl` against the pinned `PACK.sha256`. It publishes the output directory only after every check passes.

```sh
set -e
fit=docs/loop/tasks/m2-train-grounded-replies/codex-4278/fit
runs=/mnt/plexpool/uor-r4-corpus/runs
inputs="${REPACK_INPUT_RUNS:-$runs}"
run="$inputs/20261125-codex-bound-instruction-state"
bases="$inputs/20261125-codex-admission-quartets/relation-models-v1/matched"
tool="$run/build/fit-v1/target/release/bound-instruction-fit"
codec="$inputs/20261125-codex-instruction-admission-phase-archive/payload/signed/tokenizer.json"
teacher="$inputs/20261125-codex-joint-paired-margins/panel/train-v1/teacher.jsonl"
pre="$run/fit-preflight-v1"
physical="$run/fit-physical-v1"
out="$runs/20261125-codex-bound-instruction-state-repack-new"
mkdir "$out"
"$tool" stage "$bases/fold-8/ordered-all.d11" "$codec" "$teacher" "$out/train"
bash "$fit/repack-wick.sh" "$tool" "$bases" "$codec" "$teacher" "$out/train" \
    "$physical" "$pre/fit-config-final.sha256" "$physical/models/PACK.sha256" "$out/models"
```

This repack uses the two previously measured device files. Verification on Wick used the read-only ZFS snapshot `zfs-auto-snap_hourly-2026-11-26-0117`. A fresh stage and repack matched the measured bytes. Nine altered inputs were refused before publication, including a valid same-writer ACT04 from the wrong fold and two altered device fits that agreed with each other. The receipts and logs live under `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state-repack-verify-v1`. The digest of `receipt.sha256` is `05519cd3b5e6070b7ef27e91979bbd0309b9c72cb1aa96710b1542ba2bcf368a`.

## Repeat the device fit and readback

Use the archived AOT executable for exact historical reproduction. For source inspection, the stand-alone fit source can be built in a separate writable checkout with `cargo build --release --offline --locked --manifest-path "$fit/Cargo.toml"`. The original AOT recipe was `nvcc --std=c++17 -O3 --generate-code arch=compute_89,code=sm_89 "$fit/device.cu" -o bound-device-aot`. The explicit code-generation target emits sm_89 SASS without embedded PTX. Inspect both with `cuobjdump`. Use the Wick device lease wrapper for each GPU phase.

```sh
source="$run/build/fit-v1/source"
recipe="$source/docs/loop/tasks/m2-train-grounded-replies/codex-4278/fit/device-wick-run.sh"
lease="$source/docs/loop/tasks/m2-train-grounded-replies/codex-4267/device-wick.sh"
device="$run/build/fit-v1/bound-device-aot"
"$tool" fixture "$out/finite"
bash "$lease" "$out/finite-lease" bash "$recipe" finite "$device" "$tool" "$out/finite"
bash "$lease" "$out/train-lease" bash "$recipe" fit "$device" "$out/train/observations.bin" "$out/fit"
bash "$fit/repack-wick.sh" "$tool" "$bases" "$codec" "$teacher" "$out/train" \
    "$out/fit" "$pre/fit-config-final.sha256" "$physical/models/PACK.sha256" "$out/device-models"
mkdir "$out/readback"
for cohort in dev natural; do
    "$tool" replay "$bases/fold-8/ordered-all.d11" "$codec" "$out/device-models" "$run/panel-v3/$cohort/reference.json" "$out/readback/$cohort"
done
bash "$lease" "$out/readback-lease" bash "$recipe" rank "$device" "$out/fit/primary.words" "$out/readback"
```

The repack requires both freshly emitted fit files to equal the historical fit bytes. The CUDA readback words must match the portable raw words exactly. The Rust JSON files record field matches, abstentions, false TAKE cases and source spans for independent ordinary-client scoring. Full completion, writer state and expected reply measurements live outside these standalone head replays.

## Inspect frozen source candidates

Use the later inspection executable in `build/fit-inspect-v1/target/release/bound-instruction-fit` for the per-row source inventory. It reads the original measured models and writes to a fresh output directory. Compare every reproduced packet and original readback file before interpreting the new inventory.

```sh
inspect="$run/build/fit-inspect-v1"
inspector="$inspect/target/release/bound-instruction-fit"
filter="$inspect/source/docs/loop/tasks/m2-train-grounded-replies/codex-4278/fit/summarize-source-inventory.jq"
for cohort in dev natural; do
    original="$run/fit-readback-v1/$cohort"
    "$inspector" inspect-frozen-candidates "$bases/fold-8/ordered-all.d11" "$codec" "$run/fit-physical-v1/models" "$run/panel-v3/$cohort/reference.json" "$out/inspect-$cohort"
    for file in queries.bin rust.words rust.json rust.jsonl; do
        cmp "$out/inspect-$cohort/$file" "$original/$file"
    done
    jq -s -f "$filter" "$out/inspect-$cohort/source-inventory.jsonl" > "$out/inspect-$cohort/inventory.json"
done
```
