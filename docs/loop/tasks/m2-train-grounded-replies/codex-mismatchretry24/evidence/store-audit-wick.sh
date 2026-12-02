#!/usr/bin/env bash
# Add the post-review scoring audit without modifying the sealed run archive.
set -euo pipefail
src=$(realpath "${1:?directory containing the reviewed audit recipes and receipts}")
out=$(realpath -m "${2:?new Wick archive directory}")
mkdir "$out"
cd "$src"
tar -I 'zstd -8' -cf "$out/audit.tar.zst" .
cd "$out"
mkdir extracted
tar --zstd -xf audit.tar.zst -C extracted
diff -qr "$src" extracted
sha256sum audit.tar.zst > AUDIT.sha256
repo=caseyallard/uor-r4-store
folder=results/codex/mismatchretry-20261124/review-audit
hf="$HOME/.local/bin/hf"
"$hf" upload "$repo" "$out" "$folder" --repo-type dataset --include audit.tar.zst --include AUDIT.sha256 \
 --commit-message 'Add coordinated counterfeit controls and sealed-output rescore' > uploaded.txt
rev=$(sed -nE 's/.*\/commit\/([0-9a-f]{40}).*/\1/p' uploaded.txt)
test "${#rev}" = 40
"$hf" download --repo-type dataset --revision "$rev" --local-dir "$out/readback" \
 "$repo" "$folder/audit.tar.zst" "$folder/AUDIT.sha256" > downloaded.txt
cmp AUDIT.sha256 "$out/readback/$folder/AUDIT.sha256"
cmp audit.tar.zst "$out/readback/$folder/audit.tar.zst"
(cd "$out/readback/$folder" && sha256sum --strict -c AUDIT.sha256)
cat AUDIT.sha256
printf 'pinned audit revision %s\n' "$rev"
