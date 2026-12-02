#!/usr/bin/env bash
set -euo pipefail
test "$#" -eq 3
run=$(realpath "$1")
panel=$(realpath "$2")
out=$(realpath -m "$3")
unit=$(realpath "$(dirname "$0")")
ordinary="$run/ordinary-v1"
mkdir "$out"
for contrast in previous:ordered-all previous:permuted-all ordered-all:permuted-all previous:native-all native-all:native-left native-all:native-right native-left:native-right ordered-all:ordered-left ordered-all:ordered-right ordered-left:ordered-right; do
    a=${contrast%:*}
    b=${contrast#*:}
    dir="$out/${a}_to_${b}"
    mkdir "$dir"
    for cohort in held regress stops; do
        for arm in "$a" "$b" stock; do
            while ! test -s "$ordinary/$arm/grade/$cohort/grade.sha256"; do sleep 8; done
        done
        if [[ $cohort == held ]]; then
            bash "$panel/recipe/pair-readback-wick.sh" "$ordinary/$a/grade/$cohort" "$ordinary/$b/grade/$cohort" "$a" "$b" "$dir/$cohort" "$ordinary/stock/grade/$cohort"
        else
            # Historical sentinels are individual replies. Their original partner is not enrolled.
            bash "$panel/recipe/compare-wick.sh" "$ordinary/$a/grade/$cohort" "$ordinary/$b/grade/$cohort" "$dir/$cohort"
        fi
    done
    jq -ne --slurpfile before "$ordinary/$a/grade/held/rows.json" --slurpfile after "$ordinary/$b/grade/held/rows.json" -f "$unit/../codex-4267/first-errors.jq" > "$dir/positive-errors.json"
done
date -u +%FT%TZ > "$out/complete.utc"
