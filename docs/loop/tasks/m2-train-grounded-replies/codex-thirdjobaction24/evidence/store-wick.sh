#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
a=$(realpath "${2:?verified archive}")
store=caseyallard/uor-r4-store
folder=results/codex/third-job-action-20261124
hf="$HOME/.local/bin/hf"
(cd "$a" && sha256sum --strict -c SHA256SUMS)
"$hf" upload "$store" "$a" "$folder" --repo-type dataset --include evidence.tar.zst --include SHA256SUMS \
  --commit-message 'Preserve the stop and fourth-home comparison at the original third job period' > "$r/store-upload.txt"
rev=$(sed -nE 's/.*\/commit\/([0-9a-f]{40}).*/\1/p' "$r/store-upload.txt")
test "${#rev}" = 40
dst=$(mktemp -d "$r/hub-readback.XXXXXX")
HF_XET_CACHE="$dst/xet" "$hf" download "$store" "$folder/evidence.tar.zst" "$folder/SHA256SUMS" \
  --repo-type dataset --revision "$rev" --local-dir "$dst" > "$r/store-download.txt"
(cd "$dst/$folder" && sha256sum --strict -c SHA256SUMS)
cmp "$a/evidence.tar.zst" "$dst/$folder/evidence.tar.zst"
cmp "$a/SHA256SUMS" "$dst/$folder/SHA256SUMS"
printf 'pinned revision %s\n' "$rev"
