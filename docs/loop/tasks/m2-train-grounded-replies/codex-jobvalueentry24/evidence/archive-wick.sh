#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed root}")
a=$(realpath -m "${2:?new archive directory}")
fit=${3:?detached FIT digest}
mkdir "$a"
cd "$r"
{
  find analysis shared results grades recount verification grade recipes -type f ! -path '*/target/*' ! -path '*/cargo-home/*'
  find capture -maxdepth 1 -type f ! -name prior-rows.json ! -name prior-turns.txt
  find capture/primary capture/calibration -type f ! -path '*/target/*'
  for sub in capture/replay-stock capture/prepare-instrument* capture/stage-first-attempt; do
    if [[ -d $sub ]]; then find "$sub" -type f ! -path '*/target/*' ! -path '*/cargo-home/*'; fi
  done
  find writer -maxdepth 1 -type f
  for sub in writer/recipe writer/finite* writer/controls; do
    if [[ -d $sub ]]; then find "$sub" -type f ! -path '*/source/*' ! -path '*/target/*' ! -path '*/cargo-home/*'; fi
  done
  echo writer/target/release/statement-release
  find writer/rebuild -maxdepth 1 -type f
  find writer/rebuild/comparison -type f
  echo writer/rebuild/target/release/statement-release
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
bash "$o/analysis/release-wick.sh" "$o" "$o/results" "$a/offline-recount" "$a/offline-release"
cmp "$o/grades/SCORES.sha256" "$a/offline-grades/SCORES.sha256"
cmp "$o/recount/recount.sha256" "$a/offline-recount/recount.sha256"
cmp "$o/verification/release-primary/release.sha256" "$a/offline-release/release.sha256"
for file in "$a/offline-agreement"/*; do cmp "$file" "$o/verification/agreement/$(basename "$file")"; done
wc -c "$a/evidence.tar.zst"
wc -l "$a/files.txt"
cat "$a/SHA256SUMS"
echo 'Every member matched Wick. Both scoring paths, each per-arm agreement, and the post-period Ladder sources reproduced on extracted files.'
