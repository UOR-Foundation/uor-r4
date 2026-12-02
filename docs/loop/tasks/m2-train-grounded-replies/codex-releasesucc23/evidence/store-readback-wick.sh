#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
d=$(realpath "$2")
cd "$d"
sha256sum -c SHA256SUMS
folder=results/codex/releasesucc-20261123
store=caseyallard/uor-r4-store
hf="$HOME/.local/bin/hf"
"$hf" upload "$store" "$d" "$folder" --repo-type dataset --include evidence.tar.zst --include SHA256SUMS \
  --commit-message 'Archive second-period successor interventions and physical address control' > "$r/store-upload.txt"
rev=$(sed -nE 's/.*\/commit\/([0-9a-f]{40}).*/\1/p' "$r/store-upload.txt")
test "${#rev}" = 40
dest=$(mktemp -d "$r/hub-readback.XXXXXX")
HF_XET_CACHE="$dest/xet" "$hf" download --repo-type dataset --revision "$rev" --local-dir "$dest" \
  "$store" "$folder/evidence.tar.zst" "$folder/SHA256SUMS" > "$r/store-download.txt"
cd "$dest/$folder"
sha256sum -c SHA256SUMS
cmp "$d/evidence.tar.zst" evidence.tar.zst
cmp "$d/SHA256SUMS" SHA256SUMS
printf 'pinned revision %s\n' "$rev"
