#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run}")
a=$(realpath "${2:?verified archive}")
store=caseyallard/uor-r4-store
folder=results/codex/ordinary-fact-bind-20261124
hf="$HOME/.local/bin/hf"
(cd "$a" && sha256sum -c SHA256SUMS)
"$hf" upload "$store" "$a" "$folder" --repo-type dataset --include evidence.tar.zst --include SHA256SUMS \
  --commit-message 'Preserve ordinary requested-fact binding comparison and frozen native reader' > "$r/store-upload.txt"
rev=$(sed -nE 's/.*\/commit\/([0-9a-f]{40}).*/\1/p' "$r/store-upload.txt")
test "${#rev}" = 40
dest=$(mktemp -d "$r/hub-readback.XXXXXX")
HF_XET_CACHE="$dest/xet" "$hf" download --repo-type dataset --revision "$rev" --local-dir "$dest" \
  "$store" "$folder/evidence.tar.zst" "$folder/SHA256SUMS" > "$r/store-download.txt"
(cd "$dest/$folder" && sha256sum -c SHA256SUMS)
cmp "$a/evidence.tar.zst" "$dest/$folder/evidence.tar.zst"
cmp "$a/SHA256SUMS" "$dest/$folder/SHA256SUMS"
printf 'pinned revision %s\n' "$rev"
