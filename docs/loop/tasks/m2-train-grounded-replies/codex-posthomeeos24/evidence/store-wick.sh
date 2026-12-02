#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed run}")
a=$(realpath "${2:?verified archive}")
store=caseyallard/uor-r4-store
folder=results/codex/post-home-eos-20261124
hf="$HOME/.local/bin/hf"
(cd "$a" && sha256sum --strict -c SHA256SUMS)
"$hf" upload "$store" "$a" "$folder" --repo-type dataset --include evidence.tar.zst --include SHA256SUMS \
  --commit-message 'Preserve matched stop and third-sentence home-release traces' > "$r/store-upload.txt"
rev=$(sed -nE 's/.*\/commit\/([0-9a-f]{40}).*/\1/p' "$r/store-upload.txt")
test "${#rev}" = 40
dest=$(mktemp -d "$r/hub-readback.XXXXXX")
HF_XET_CACHE="$dest/xet" "$hf" download "$store" "$folder/evidence.tar.zst" "$folder/SHA256SUMS" \
  --repo-type dataset --revision "$rev" --local-dir "$dest" > "$r/store-download.txt"
(cd "$dest/$folder" && sha256sum --strict -c SHA256SUMS)
cmp "$a/evidence.tar.zst" "$dest/$folder/evidence.tar.zst"
printf 'pinned revision %s\n' "$rev"
