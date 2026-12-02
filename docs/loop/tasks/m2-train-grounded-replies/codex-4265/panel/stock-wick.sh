#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?registered Wick run root}")
panel=$(realpath "${2:?sealed panel}")
portable=$(dirname "$root")/20261125-codex-repeated-value-release-archive/portable
cd "$root"
mkdir -p raw grades
mkdir raw/stock grades/stock
printf '%s\n' "$$" > raw/stock/runner.pid
for cohort in regress stops held role-order prior; do
    bash "$panel/recipe/capture-wick.sh" "$panel" "$cohort" "$portable/signed-stock" \
        "$portable/model.d11" "$portable/tokenizer.json" "$root/raw/stock/$cohort"
    bash "$panel/recipe/grade-wick.sh" "$panel" "$cohort" "$root/raw/stock/$cohort" "$root/grades/stock/$cohort"
    jq -c --arg cohort "$cohort" '
      .overall.returned | {cohort:$cohort,issued,reached,exact,exact_with_sources}' \
        "$root/grades/stock/$cohort/summary.json"
done
sha256sum raw/stock/*/raw.sha256 grades/stock/*/grade.sha256 > grades/stock/stock.sha256
sha256sum --strict --quiet -c grades/stock/stock.sha256
