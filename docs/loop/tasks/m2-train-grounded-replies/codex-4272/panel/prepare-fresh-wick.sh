#!/usr/bin/env bash
set -euo pipefail

panel=$(realpath "${1:?Wick panel root}")
train=$(realpath "${2:?current sealed TRAIN directory}")
design=$(realpath "${3:?fresh design created after authorization}")
models=$(realpath "${4:?full frozen artifact SHA256SUMS}")
out=$(realpath -m "${5:?new fresh receipt directory}")
recipe=$(realpath "$(dirname "$0")")
case "$out" in "$panel/"*) ;; *) exit 2 ;; esac
test "$(findmnt -no FSTYPE --target "$panel")" = zfs
test ! -e "$out"
(cd "$train" && sha256sum --strict --quiet -c SHA256SUMS provenance/INPUTS.sha256)
(cd "$(dirname "$models")" && sha256sum --strict --quiet -c "$models")

runs=$(dirname "$(dirname "$panel")")
previous="$runs/20261125-codex-window-pair-ending/panel"
prior="$runs/20261125-codex-instruction-admission-phase-archive/payload/signed"
tokenizer="$prior/tokenizer.json"
greeting="$previous/train-v3/provenance/greeting.json"
builder="$panel/builder"
tool="$builder/target/release/post-home-ordinary-capture"
mkdir "$out"
sha256sum "$models" "$design" "$tool" "$tokenizer" "$recipe"/{held-preregistration.md,prepare-fresh-wick.sh,novelty.jq} \
    > "$out/pre-exposure.sha256"
"$tool" "$tokenizer" "$design" fresh "$greeting" "$out/targets" "$out/ordinary"
jq -en --slurpfile old_train "$previous/train-v3/train/reference.json" \
    --slurpfile old_held "$previous/frozen-v2/held/reference.json" \
    --slurpfile new_train "$train/reference.json" \
    --slurpfile target "$out/targets/reference.json" -f "$recipe/novelty.jq" > "$out/novelty.json"
jq -e '.rows==512 and .history_rows==5632 and .writing_pass and .values_pass' "$out/novelty.json"
jq -e '.matched_rows==512 and .pairs==[256,128,64,64] and .neutral_checks==256 and .problems==0' \
    "$out/targets/paired-census.json"
(cd "$out/ordinary" && find held -type f -print0 |
    LC_ALL=C sort -z | xargs -0 sha256sum > freeze.sha256)
(cd "$out/ordinary" && sha256sum --strict --quiet -c freeze.sha256)
(cd "$(dirname "$models")" && sha256sum --strict --quiet -c "$models")
(cd "$out" && sha256sum --strict --quiet -c pre-exposure.sha256)
(cd "$out" && find . -type f ! -name SHA256SUMS -print0 |
    LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
(cd "$out" && sha256sum --strict --quiet -c SHA256SUMS)
sha256sum "$out/SHA256SUMS"
