#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/paths.sh"
models=$(realpath "${1:?sealed quartet artifacts}")
cohort=${2:?dev or regress}
arm=${3:?registered treatment arm}
out=$(realpath -m "${4:?new ordinary output directory}")
on_wick
case "$models" in "$root"/ordinary-models-*) ;; *) exit 2 ;; esac
case "$out" in "$root"/ordinary-*) ;; *) exit 2 ;; esac
(cd "$models" && sha256sum --strict --quiet -c packaged.sha256 inputs.sha256)
grep -Fqx "$arm" "$models/arms.txt"
(cd "$models/$arm" && sha256sum --strict --quiet -c models.sha256)
verify_chain
case $cohort in
    dev) folds=(0 1 2 3 4 5 6 7) ;;
    regress) folds=(8) ;;
    *) exit 2 ;;
esac
mkdir "$out"
date -u +%FT%T.%NZ > "$out/start.utc"
sha256sum "$0" "$here/paths.sh" "$models/packaged.sha256" "$models/$arm/models.sha256" \
    "$recipe/capture-wick.sh" "$recipe/grade-wick.sh" "$recipe/grade.jq" "$recipe/raw.jq" > "$out/inputs.sha256"
for fold in "${folds[@]}"; do
    capture="$out/fold-$fold"
    frozen_panel="$panel/fold-$fold"
    label=held
    expected=64
    if [[ $fold == 8 ]]; then
        frozen_panel=$frozen
        label=regress
        expected=16
    fi
    model="$models/$arm/fold-$fold/ordered-all.d11"
    mkdir "$capture"
    printf '%s\n' "$arm" "$fold" "$label" > "$capture/enrollment.txt"
    date -u +%FT%T.%NZ > "$capture/start.utc"
    # The pinned recipe gives the process only the literal path, never the scorer reference.
    bash "$recipe/capture-wick.sh" "$frozen_panel" "$label" "$client" "$model" "$codec" "$capture/raw"
    bash "$recipe/grade-wick.sh" "$frozen_panel" "$label" "$capture/raw" "$capture/grade"
    date -u +%FT%T.%NZ > "$capture/complete.utc"
    sha256sum "$frozen_panel/$label/reference.json" "$capture/raw/raw.sha256" "$capture/grade/grade.sha256" > "$capture/readback.sha256"
    verify_capture "$capture" "$model" "$frozen_panel/$label" "$expected"
    printf '%s %s %s\n' "$arm" "fold-$fold" "$(cat "$capture/complete.utc")"
done
expected=16
[[ $cohort != dev ]] || expected=512
jq -se --argjson expected "$expected" 'add|select(length==$expected and (map(.id)|unique|length)==$expected)' \
    "$out"/fold-*/grade/rows.json > "$out/rows.json"
date -u +%FT%T.%NZ > "$out/complete.utc"
(cd "$out" && sha256sum rows.json inputs.sha256 fold-*/readback.sha256 > lane.sha256)
