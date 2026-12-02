#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed run root}")
a=$(realpath -m "${2:?new archive directory}")
mkdir "$a"
cd "$r"
{
  find analysis -maxdepth 1 -type f
  find grade results grades recount verification recipes -type f
  # The writer is rebuilt from the pinned predecessor and source diff.
  find writer -maxdepth 1 -type f
  find writer/recipe -type f
  for sub in writer/finite* writer/controls; do
    if [[ -d $sub ]]; then find "$sub" -type f; fi
  done
  echo writer/target/release/statement-release
  find capture -maxdepth 1 -type f ! -name prior-rows.json ! -name prior-turns.txt
  find capture/primary -type f
  find capture/v2 -maxdepth 1 -type f ! -name prior-rows.json ! -name prior-turns.txt
  find capture/v2/primary -type f
  for sub in capture/calibration capture/v2/calibration capture/receipts; do
    if [[ -d $sub ]]; then find "$sub" -type f ! -path '*/target/*'; fi
  done
  if [[ -d capture/v2/replay-stock ]]; then find capture/v2/replay-stock -type f -name '*.sha256'; fi
} | LC_ALL=C sort -u > "$a/files.txt"
tar -I 'zstd -T2 -8' -cf "$a/evidence.tar.zst" -T "$a/files.txt"
(cd "$a" && sha256sum evidence.tar.zst > SHA256SUMS && sha256sum --strict -c SHA256SUMS)
mkdir "$a/readback"
tar --zstd -xf "$a/evidence.tar.zst" -C "$a/readback"
test "$(find "$a/readback" -type f | wc -l)" -eq "$(wc -l < "$a/files.txt")"
while IFS= read -r file; do cmp "$file" "$a/readback/$file"; done < "$a/files.txt"
offline="$a/readback"
(cd "$offline/results" && sha256sum --strict --quiet -c raw.sha256)
bash "$offline/analysis/offline.sh" "$offline" "$a/offline-check"
wc -c "$a/evidence.tar.zst"
wc -l "$a/files.txt"
cat "$a/SHA256SUMS"
echo 'Each archived member is byte-identical to the Wick original. Recount reproduced all decisions from the unpacked raw streams.'
