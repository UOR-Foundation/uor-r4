#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
predecessor=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$predecessor/panel-input/predecessor-paths.sh"
baseline=$(realpath "${1:?sealed baseline grade}")
candidate=$(realpath "${2:?sealed candidate grade}")
out=$(realpath -m "${3:?new crossover readout}")
on_wick
[[ $baseline == "$study"/grade-baseline-* && $candidate == "$study"/grade-candidate-* &&
    $out == "$study"/ordinary-comparison-v* && ! -e $out ]]
panel="$study/panel-v2/SHA256SUMS"
panel_digest=$(digest "$panel")
for grade in "$baseline" "$candidate"; do
    (cd "$grade" && sha256sum --strict --quiet -c SHA256SUMS)
    grep -Fqx "$panel_digest  $panel" "$grade/inputs.sha256"
done
mkdir "$out"
for cohort in dev natural fresh regress; do
    case "$cohort" in
        dev) expected=512 ;;
        natural) expected=128 ;;
        fresh) expected=256 ;;
        regress) expected=16 ;;
    esac
    jq -ne --arg cohort "$cohort" --argjson expected "$expected" \
        --slurpfile baseline "$baseline/baseline/$cohort.json" \
        --slurpfile candidate "$candidate/candidate/$cohort.json" \
        -f "$here/compare.jq" > "$out/$cohort.json"
done
sha256sum "$0" "$here/compare.jq" "$baseline/SHA256SUMS" "$candidate/SHA256SUMS" "$panel" > "$out/inputs.sha256"
(cd "$out" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
sha256sum "$out/SHA256SUMS"
