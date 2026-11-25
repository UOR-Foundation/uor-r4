#!/usr/bin/env bash
set -euo pipefail

panel=${1:?Wick panel root}
train=${2:?new TRAIN directory}
dev=${3:?new ordinary Dev directory}
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath "$panel")
train=$(realpath -m "$train")
dev=$(realpath -m "$dev")
case "$train,$dev" in "$panel/"*,"$panel/"*) ;; *) exit 2 ;; esac
test "$(findmnt -no FSTYPE --target "$panel")" = zfs
test ! -e "$train"
test ! -e "$dev"

runs=$(dirname "$(dirname "$panel")")
previous="$runs/20261125-codex-window-pair-ending"
prior="$runs/20261125-codex-instruction-admission-phase-archive/payload/signed"
tokenizer="$prior/tokenizer.json"
greeting="$previous/panel/train-v3/provenance/greeting.json"
builder="$panel/builder"
tool="$builder/target/release/post-home-ordinary-capture"
printf '%s  %s\n' \
    a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tokenizer" \
    7e51255cf020774852205a0c0ff15728a777fdb7b1de5aa1c7510a89f3c6c47a "$greeting" |
    sha256sum --strict --quiet -c -

cmp "$recipe/targets.rs" "$builder/main.rs"
"$tool" "$tokenizer" "$recipe/wordings.json" train "$greeting" "$train" "$dev"

mkdir "$train/provenance"
sha256sum "$tool" "$builder"/{Cargo.toml,Cargo.lock,main.rs} \
    "$recipe"/{prepare-wick.sh,targets.rs,wordings.json} "$tokenizer" "$greeting" \
    > "$train/provenance/INPUTS.sha256"
(cd "$train" && find . -type f ! -name SHA256SUMS -print0 |
    LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
(cd "$train" && sha256sum --strict --quiet -c SHA256SUMS provenance/INPUTS.sha256)

for fold in "$dev"/fold-*; do
    (cd "$fold" && find held -type f -print0 |
        LC_ALL=C sort -z | xargs -0 sha256sum > freeze.sha256)
    (cd "$fold" && sha256sum --strict --quiet -c freeze.sha256)
done
cp "$train/paired-census.json" "$dev/paired-census.json"
sha256sum "$train/SHA256SUMS" > "$dev/TRAIN-RECEIPT.sha256"
(cd "$dev" && find . -type f ! -name SHA256SUMS -print0 |
    LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
(cd "$dev" && sha256sum --strict --quiet -c SHA256SUMS TRAIN-RECEIPT.sha256)
sha256sum "$train/SHA256SUMS" "$dev/SHA256SUMS"
