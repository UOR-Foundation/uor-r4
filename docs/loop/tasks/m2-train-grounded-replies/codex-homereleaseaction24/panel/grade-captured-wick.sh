#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root on Wick}")
panel="$r/panel/frozen"
raw=$(realpath -m "${2:-$r/raw}")
deadline=$((SECONDS + 3600))
date -u +%FT%T.%NZ > "$r/grades/candidate-start.utc"
for arm in native wording correct swapped; do
    for group in fresh regress historical; do
        captured="$raw/$group-$arm"
        while [[ ! -s "$captured/raw.sha256" || ! -s "$raw/$group-$arm.coverage" ]]; do
            if (( SECONDS >= deadline )); then
                echo "Timed out waiting for a sealed and covered capture: $captured" >&2
                exit 1
            fi
            sleep 3
        done
        if [[ $arm == native ]]; then
            baseline="$r/grades/$group-anchor/rows.json"
        else
            baseline="$r/grades/$group-native/rows.json"
        fi
        test "$(cat "$raw/$group-$arm.coverage")" = true
        bash "$panel/recipe/grade-wick.sh" "$panel" "$group" "$captured" "$r/grades/$group-$arm" "$baseline"
    done
done
(cd "$r/grades" && sha256sum {fresh,regress,historical}-{native,wording,correct,swapped}/grade.sha256 > candidate.sha256)
date -u +%FT%T.%NZ > "$r/grades/candidate-complete.utc"
