#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed root}")
a=$(realpath -m "${2:?new archive directory}")
fit=${3:?detached FIT digest}
mkdir "$a"
cd "$r"
{
  find analysis shared results grades recount verification grade recipes -type f ! -path '*/target/*' ! -path '*/cargo-home/*'
  find capture -type f ! -path '*/target/*' ! -path '*/cargo-home/*' ! -name prior-rows.json ! -name prior-turns.txt
  find writer -type f ! -path '*/source/*' ! -path '*/develop/*' ! -path '*/target/*' ! -path '*/cargo-home/*'
  echo writer/target/release/statement-release
  echo writer/rebuild/target/release/statement-release
  find late-lookup -maxdepth 1 -type f
  find late-lookup/recipe late-lookup/readback -type f
  echo late-lookup/build/target/release/late-ladder-observer
  for file in replay/results/{raw.sha256,runtime.sha256,start.utc,end.utc} replay/grades/SCORES.sha256 \
      replay/recount/recount.sha256 replay/same-action/same-action.sha256; do echo "$file"; done
} | LC_ALL=C sort -u > "$a/files.txt"
tar -I 'zstd -T2 -8' -cf "$a/evidence.tar.zst" -T "$a/files.txt"
(cd "$a" && sha256sum evidence.tar.zst > SHA256SUMS && sha256sum --strict -c SHA256SUMS)
mkdir "$a/restored"
tar --zstd -xf "$a/evidence.tar.zst" -C "$a/restored"
test "$(find "$a/restored" -type f | wc -l)" -eq "$(wc -l < "$a/files.txt")"
while IFS= read -r file; do cmp "$file" "$a/restored/$file"; done < "$a/files.txt"
o="$a/restored"
bash "$o/grade/grade-offline.sh" "$o" "$o/results" "$a/offline-grades" "$fit"
bash "$o/analysis/recount-wick.sh" "$o" "$o/results" "$a/offline-recount"
bash "$o/analysis/verify-wick.sh" "$o" "$a/offline-grades" "$a/offline-recount" "$a/offline-agreement"
bash "$o/analysis/same-action-wick.sh" "$o" "$o/results" "$a/offline-same-action"
jq -e -f "$o/grade/supplement/stock-terminal.jq" "$a/offline-grades/rows.json" > "$a/offline-stock.json"
cmp "$o/grades/SCORES.sha256" "$a/offline-grades/SCORES.sha256"
cmp "$o/recount/recount.sha256" "$a/offline-recount/recount.sha256"
cmp "$o/verification/same-action/same-action.sha256" "$a/offline-same-action/same-action.sha256"
cmp "$o/grade/supplement/stock-terminal.json" "$a/offline-stock.json"
(cd "$o/late-lookup/readback" && sha256sum --strict --quiet -c CHECKS.sha256)
jq --slurpfile observed "$o/late-lookup/readback/reader.json" -f "$o/late-lookup/recipe/enrich.jq" \
  "$o/late-lookup/readback/raw-prefixes.json" > "$a/offline-lookup-sites.json"
jq -f "$o/late-lookup/recipe/summarize.jq" "$a/offline-lookup-sites.json" > "$a/offline-lookup-summary.json"
cmp "$o/late-lookup/readback/sites.json" "$a/offline-lookup-sites.json"
cmp "$o/late-lookup/readback/summary.json" "$a/offline-lookup-summary.json"
for file in "$a/offline-agreement"/*; do cmp "$file" "$o/verification/agreement/$(basename "$file")"; done
wc -c "$a/evidence.tar.zst"
wc -l "$a/files.txt"
cat "$a/SHA256SUMS"
echo 'Every extracted member matched Wick. Both scores, the six per-arm agreements and the native Ladder addresses reproduced after extraction.'
