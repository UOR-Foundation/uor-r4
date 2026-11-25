#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?registered Wick run root}")
panel=$(realpath "${2:?sealed panel}")
binary=$(realpath "${3:?final ordinary executable}")
out=$(realpath -m "${4:?new compatibility capture directory}")
portable=$(dirname "$root")/20261125-codex-repeated-value-release-archive/portable
reference="$root/raw/stock/regress"
original_grade="$root/grades/stock/regress"
mkdir "$out"
(cd "$reference" && sha256sum --strict --quiet -c raw.sha256 dispatch.sha256)
(cd "$original_grade" && sha256sum --strict --quiet -c grade.sha256)
UOR_ROLE_ACTION_WORKERS=1 bash "$panel/recipe/capture-wick.sh" "$panel" regress "$binary" \
    "$portable/model.d11" "$portable/tokenizer.json" "$out/raw"
bash "$panel/recipe/grade-wick.sh" "$panel" regress "$out/raw" "$out/grade"
cmp "$reference/rows.jsonl" "$out/raw/rows.jsonl"
for view in plain trace replay; do
    diff -qr --exclude='*.resources' "$reference/$view" "$out/raw/$view"
done > "$out/transcripts.diff"
cmp "$original_grade/rows.json" "$out/grade/rows.json"
cmp "$original_grade/summary.json" "$out/grade/summary.json"
jq -e '.overall.returned | .issued==16 and .reached==16 and .exact==16' \
    "$out/grade/summary.json" > "$out/retention.check"
(
    cd "$out"
    sha256sum "$0" "$binary" "$reference/raw.sha256" "$original_grade/grade.sha256" \
        raw/raw.sha256 grade/grade.sha256 transcripts.diff retention.check > comparison.sha256
    sha256sum --strict --quiet -c comparison.sha256
)
