#!/usr/bin/env bash
# Incremental research evidence; the prior D11 and trained reader are already retained.
set -euo pipefail
r=$(realpath "${1:?run}")
a=$(realpath -m "${2:?new archive root}")
mkdir "$a"
cd "$r"
{
  find analysis grade results grades diagnosis verification recipes -type f
  find capture -type f ! -path '*/target/*' ! -path '*/replay/*' ! -path '*/unsealed-build-*/*' \
    ! -name prior-rows.json ! -name prior-turns.txt
  find statement -maxdepth 1 -type f
  find statement/bin -type f
  for f in statement/finite-final statement/finite-v4 statement/readback statement/sensitivity; do
    [[ ! -d $f ]] || find "$f" -type f ! -path '*/target/*'
  done
  find release -maxdepth 1 -type f
  for f in release/recipe release/finite release/old-requests release/finite-final; do
    [[ ! -d $f ]] || find "$f" -type f ! -path '*/target/*'
  done
  [[ ! -d release/finite-sealed ]] || find release/finite-sealed -type f
  echo release/target/release/statement-release
  for f in statement.replay.check release.replay.check drop-exact.replay.check; do [[ ! -f $f ]] || echo "$f"; done
} | LC_ALL=C sort -u > "$a/files.txt"
tar -I 'zstd -T2 -8' -cf "$a/evidence.tar.zst" -T "$a/files.txt"
(cd "$a" && sha256sum evidence.tar.zst > SHA256SUMS)
test "$(tar -I zstd -tf "$a/evidence.tar.zst"|wc -l)" -eq "$(wc -l < "$a/files.txt")"
mkdir "$a/readback"
tar -I zstd -xf "$a/evidence.tar.zst" -C "$a/readback"
while IFS= read -r f; do cmp "$r/$f" "$a/readback/$f"; done < "$a/files.txt"
for lane in statement release; do
  (cd "$a/readback/results/$lane" && sha256sum --strict --quiet -c raw.sha256)
  (cd "$a/readback/grades/$lane" && sha256sum --strict --quiet -c graded.sha256)
  bash "$a/readback/grade/grade-wick.sh" "$a/readback" "$lane" "$a/readback/results/$lane" "$a/offline-$lane"
  cmp "$a/offline-$lane/graded.sha256" "$r/grades/$lane/graded.sha256"
done
(cd "$a/readback/results/sensitivity" && sha256sum --strict --quiet -c result.sha256)
sc="$a/readback/capture/statement"
jq -ce --slurpfile raw "$a/readback/results/sensitivity/drop-exact.json" --slurpfile blind "$sc/blind.json" --slurpfile copy "$sc/copy.json" \
  -f "$a/readback/grade/grade.jq" "$sc/reference.json" > "$a/offline-sensitivity.rows.json"
cmp "$a/offline-sensitivity.rows.json" "$a/readback/results/sensitivity/drop-exact.rows.json"
wc -c "$a/evidence.tar.zst"
wc -l "$a/files.txt"
cat "$a/SHA256SUMS"
echo 'Every archive member is byte-identical to the Wick original. Offline grades for both primary lanes and the exact-witness sensitivity reproduced.'
