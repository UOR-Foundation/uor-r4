#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}"); a=$(realpath -m "${2:?new archive directory}")
mkdir "$a"; cd "$r"
{
 find evidence shared results/primary grades/primary recount -type f ! -name '*.stripped' ! -name 'arms.json'
 find ordinary/holdout ordinary/fit ordinary/grades ordinary/loci -type f
 find ordinary/panel -type f ! -path '*/build/target/*' ! -name earlier-turns.txt
 find ordinary/results ordinary/traces -type f
 find compact -type f
 find ordinary/reader/recipe -type f
 find ordinary/reader/calibration -maxdepth 1 -type f
 find ordinary/reader/build -maxdepth 1 -type f
 echo ordinary/reader/build/target/release/uor-chat
 find ordinary/reader/stock-trace -maxdepth 1 -type f
 find capture -type f ! -path '*/target/*' ! -path '*/cargo-home/*' ! -name prior-rows.json ! -name prior-turns.txt
 find grade -type f ! -name arms.json ! -path '*/fixture-archived/*' ! -path '*/writer-audit-1/*' ! -path '*/calibration-archived/*' ! -path '*/calibration-archived-2/*' ! -path '*/calibration-archived-3/*'
 find writer -maxdepth 1 -type f
 find writer/recipe -type f
 echo writer/target/release/statement-release
 echo results/replay.check
 for f in raw.sha256 runtime.sha256 start.utc end.utc; do echo "results/replay/$f"; done
} | LC_ALL=C sort -u > "$a/files.txt"
tar -I 'zstd -T2 -7' -cf "$a/evidence.tar.zst" -T "$a/files.txt"
(cd "$a" && sha256sum evidence.tar.zst > SHA256SUMS && sha256sum --strict --quiet -c SHA256SUMS)
o="$a/restored"; mkdir "$o"; tar --zstd -xf "$a/evidence.tar.zst" -C "$o"
test "$(find "$o" -type f|wc -l)" = "$(wc -l < "$a/files.txt")"
while IFS= read -r file; do cmp "$file" "$o/$file"; done < "$a/files.txt"
bash "$o/evidence/ordinary-grade-wick.sh" "$o" "$o/ordinary/results" "$a/ordinary-grades"
cmp "$a/ordinary-grades/graded.sha256" "$o/ordinary/grades/graded.sha256"
bash "$o/grade/grade-wick.sh" "$o/capture/primary/reference.json" "$o/results/primary" "$a/writer-grades"
cmp "$o/grades/primary/rows.json" "$a/writer-grades/rows.json"
cmp "$o/grades/primary/summary.json" "$a/writer-grades/summary.json"
bash "$o/evidence/recount-wick.sh" "$o" "$o/results/primary" "$a/recount"
cmp "$o/recount/recount.sha256" "$a/recount/recount.sha256"
bash "$o/evidence/loci-wick.sh" "$o" "$a/loci"
cmp "$a/loci/loci.sha256" "$o/ordinary/loci/loci.sha256"
wc -c "$a/evidence.tar.zst"; wc -l "$a/files.txt"; cat "$a/SHA256SUMS"
echo 'Every extracted member matched Wick. Both independent writer grades, the ordinary-client grade and the ordinary source readbacks reproduced.'
