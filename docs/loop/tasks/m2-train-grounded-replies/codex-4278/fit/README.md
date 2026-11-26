# Wick fit and readback

The learned payload contains seven banks in order. They locate affirmed, excluded and referenced source occurrences, first role Home and Job, and pending Stop and Continue. A point occupies 192 bytes. The per-bank prototype count is a u32 followed by that many points, each with three ordered 32-coordinate signed i16 projections. All words in the binary interface are little-endian. The payload is the selected native state. It carries no teacher, prompt IDs, lexical names, tags for individual prompts, or expected replies.

The source-query contract is implemented in `role_action/instruction/learned/query.rs`. Original dialogue token IDs and the signed D11 codebook produce the integer points. Unicode lexical term boundaries and physical clause fences propose addresses. Exact repetition in the decoded current user turn, diagnostic byte offsets, and checked BPE token coverage establish physical source identity. Nearest scope ranks whole triples and withholds ties. Role and ending ranks retain their own original supporting clause and withhold ties across classes. The role-only and ending-only replay arms receive the same independently supplied fields as the ordinary diagnostic. CUDA rank receives the same already projected integer candidate points and source addresses as portable Rust. It does not implement another tokenizer or source proposal operator.

## Restore the fit on Wick

The measured roots are `fit-preflight-v1`, `fit-finite-lease-v1`, `fit-train-lease-v1`, `fit-physical-v1` and `fit-readback-v1` under `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state`. Use separate empty directories when repeating the study.

Build the stand-alone Rust tool from the frozen source with `cargo build --release --offline --locked --manifest-path fit/Cargo.toml`. Build the device tool with `nvcc --std=c++17 -O3 --generate-code arch=compute_89,code=sm_89 fit/device.cu -o bound-device-aot`. The explicit code-generation target emits sm_89 SASS without embedded PTX. Inspect both with `cuobjdump`. Use the repository's Wick device lease wrapper for each GPU phase.

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
run="$runs/20261125-codex-bound-instruction-state"
prior="$runs/20261125-codex-joint-paired-margins"
bases="$runs/20261125-codex-admission-quartets/relation-models-v1/matched"
source="$run/build/fit-v1/source"
recipe="$source/docs/loop/tasks/m2-train-grounded-replies/codex-4278/fit/device-wick-run.sh"
lease="$source/docs/loop/tasks/m2-train-grounded-replies/codex-4267/device-wick.sh"
tool="$run/build/fit-v1/target/release/bound-instruction-fit"
device="$run/build/fit-v1/bound-device-aot"
codec="$prior/input/tokenizer.json"
teacher="$prior/input/teacher.jsonl"
pre="$run/fit-preflight-v1"
out="$run/fit-restore-new"
mkdir "$out"
"$tool" audit-bases "$bases" "$codec" "$out/matched-bases.jsonl"
"$tool" stage "$bases/fold-8/ordered-all.d11" "$codec" "$teacher" "$out/train"
cmp "$out/train/observations.bin" "$pre/train-matched/observations.bin"
"$tool" fixture "$out/finite"
bash "$lease" "$out/finite-lease" bash "$recipe" finite "$device" "$tool" "$out/finite"
bash "$lease" "$out/train-lease" bash "$recipe" fit "$device" "$out/train/observations.bin" "$out/fit"
"$tool" pack "$bases" "$codec" "$teacher" "$out/train/observations.bin" "$out/fit/primary.words" "$pre/fit-config-final.sha256" "$out/models"
mkdir "$out/readback"
for cohort in dev natural; do
    "$tool" replay "$bases/fold-8/ordered-all.d11" "$codec" "$out/models" "$run/panel-v3/$cohort/reference.json" "$out/readback/$cohort"
done
bash "$lease" "$out/readback-lease" bash "$recipe" rank "$device" "$out/fit/primary.words" "$out/readback"
```

The production study freezes the source, data, existing carrier, decoder, device and reviews before fit. This restore uses their measured config identity rather than generating new model metadata. The two fits must be byte-identical. The CUDA words must match the portable raw words exactly. The Rust JSON files record field matches, abstentions, false TAKE cases and source spans for independent ordinary-client scoring. Full completion, writer state and expected reply measurements live outside these standalone head replays.

## Inspect frozen source candidates

Use the separately built inspection tool and the existing query receipts without changing the model. The tool adds a per-row source inventory to a fresh output directory. Compare every reproduced packet and original readback file before interpreting the new inventory.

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
