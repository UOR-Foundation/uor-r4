#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed Wick root}")
a=$(realpath -m "${2:?new archive directory}")
fit=${3:?detached FIT digest}
mkdir "$a"
cd "$r"
{
  find shared analysis grade results grades recount observations verification recipes -type f ! -path '*/target/*' ! -path '*/cargo-home/*'
  find writer -maxdepth 1 -type f
  find writer/recipe -type f
  for sub in writer/finite* writer/controls; do
    if [[ -d $sub ]]; then find "$sub" -type f ! -path '*/target/*'; fi
  done
  echo writer/target/release/statement-release
  find writer/observer -maxdepth 1 -type f
  echo writer/observer/target/release/statement-release
  find capture -maxdepth 1 -type f ! -name prior-rows.json ! -name prior-turns.txt
  find capture/primary capture/calibration -type f ! -path '*/target/*'
  if [[ -d capture/replay-stock ]]; then find capture/replay-stock -type f -name '*.sha256'; fi
} | LC_ALL=C sort -u > "$a/files.txt"
tar -I 'zstd -T2 -8' -cf "$a/evidence.tar.zst" -T "$a/files.txt"
(cd "$a" && sha256sum evidence.tar.zst > SHA256SUMS && sha256sum --strict -c SHA256SUMS)
mkdir "$a/readback"
tar --zstd -xf "$a/evidence.tar.zst" -C "$a/readback"
test "$(find "$a/readback" -type f | wc -l)" -eq "$(wc -l < "$a/files.txt")"
while IFS= read -r path; do cmp "$path" "$a/readback/$path"; done < "$a/files.txt"
o="$a/readback"
bash "$o/grade/grade-offline.sh" "$o" "$o/results" "$a/offline-grades" "$fit"
cmp "$o/grades/SCORES.sha256" "$a/offline-grades/SCORES.sha256"
bash "$o/analysis/recount-wick.sh" "$o" "$o/results" "$a/offline-traces"
cmp "$o/recount/recount.sha256" "$a/offline-traces/recount.sha256"
for arm in authenticated wrong-address; do
  jq -c 'del(.rows[].passes[].job_opener_receipt.successor_lookup)' "$o/observations/$arm.json" | cmp - "$o/results/$arm.json"
  jq -ce --slurpfile ref "$o/capture/primary/reference.json" -f "$o/analysis/observed.jq" \
    "$o/observations/$arm.json" | cmp - "$o/observations/$arm.summary.json"
done
wc -c "$a/evidence.tar.zst"
wc -l "$a/files.txt"
cat "$a/SHA256SUMS"
echo 'All archived members matched Wick. Both scorers reproduced the saved grades from the extracted archive.'
