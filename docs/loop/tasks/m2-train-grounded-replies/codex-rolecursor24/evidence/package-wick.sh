#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?completed run root}")
archive=$(realpath -m "${2:?new archive directory}")
mkdir "$archive"
cd "$r"
test -s raw/end.utc && test -s verified/rows.sha256 && test -s comparison/baseline.check
(cd raw && sha256sum --strict --quiet -c streams.sha256)
(cd verified && sha256sum --strict --quiet -c rows.sha256)
(cd recount && sha256sum --strict --quiet -c recount.sha256)
(cd panel/frozen && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
for group in roles long regress; do
    (cd "grades/$group" && sha256sum --strict --quiet -c grade.sha256)
done
mkdir portable
mapfile -t fixed < <(sed 's/.*  //' panel/frozen/fixed.sha256)
cp --reflink=auto "${fixed[1]}" portable/model.d11
cp --reflink=auto "${fixed[2]}" portable/tokenizer.json
old=$(dirname "$r")/20261124-codex-hometransfer/ordinary/reader/build/target/release/uor-chat
cp "$old" portable/predecessor-chat
(cd portable && sha256sum model.d11 tokenizer.json predecessor-chat > inputs.sha256)
cmp <(cut -d' ' -f1 portable/inputs.sha256) <(sed -n '2,3p' panel/frozen/fixed.sha256 | cut -d' ' -f1; sha256sum "$old" |cut -d' ' -f1)
{
  find raw grades recount comparison verified evidence review-fit smoke portable -type f -print0
  find panel/recipe panel/frozen panel/novelty-rejected-v1 panel/grade-finite-controls \
      -type d -name build -prune -o -type f -print0
  find panel/anchor-{roles,long,regress} -type f -print0
  find build/preseal-format -type f -print0
  printf '%s\0' build/target/release/uor-chat build/*.log build/final.utc build/BINARY.sha256 \
     cursor/freeze.sha256 cursor/calibration/summary.json cursor/calibration/grade.sha256 \
     role/archived-summary.json
  cut -d' ' -f3- evidence/source.sha256 | while IFS= read -r file; do printf 'build/source/%s\0' "$file"; done
} | LC_ALL=C sort -uz > "$archive/files.nul"
xargs -0 -a "$archive/files.nul" sha256sum > "$archive/files.sha256"
tar --null --files-from="$archive/files.nul" -cf - | zstd -q -T2 -3 -o "$archive/evidence.tar.zst"
cd "$archive"
sha256sum files.sha256 files.nul evidence.tar.zst > archive.sha256
sha256sum --strict --quiet -c archive.sha256
mkdir restore-check
zstd -dqc evidence.tar.zst | tar -C restore-check -xf -
(cd restore-check && sha256sum --strict --quiet -c ../files.sha256)
for g in roles long regress; do
    root="$archive/restore-check"
    jq -en --argjson test false --slurpfile reference "$root/panel/frozen/$g/reference.json" \
       --slurpfile baseline "$root/raw/$g-baseline/rows.jsonl" --slurpfile role "$root/raw/$g-role/rows.jsonl" \
       --slurpfile cursor "$root/raw/$g-cursor/rows.jsonl" --slurpfile combined "$root/raw/$g-combined/rows.jsonl" \
       -f "$root/panel/recipe/grade.jq" | cmp - "$root/grades/$g/rows.json"
done
id=$(jq -r '.[0].id' restore-check/panel/frozen/roles/reference.json)
restore-check/build/target/release/uor-chat --discrete restore-check/portable/model.d11 \
    --tokenizer restore-check/portable/tokenizer.json --protocol 2 --max-tokens 48 \
    --question-reader-pair-agreement --question-reader-role --question-reader-cursor --question-reader-trace \
    --script "restore-check/panel/frozen/roles/scripts/$id.json" | cmp - "restore-check/raw/roles-combined/trace/$id.json"
date -u +%FT%T.%NZ > verified.utc
printf 'Verified %s files, three four-arm regrades, and a new ordinary combined trace from the restored model and client.\n' "$(wc -l < files.sha256)" > restore.check
sha256sum archive.sha256 restore.check verified.utc
