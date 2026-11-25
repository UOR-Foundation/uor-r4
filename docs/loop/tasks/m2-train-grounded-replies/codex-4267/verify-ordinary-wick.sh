#!/usr/bin/env bash
# One protected device replay per exported policy. Both signed references stay visible in the ordinary report.
set -euo pipefail
test "$#" -eq 6
fit=$(realpath "$1")
ordinary=$(realpath "$2")
codec=$(realpath "$3")
learner=$(realpath "$4")
device=$(realpath "$5")
out=$(realpath -m "$6")
test -s "$ordinary/complete.utc"
(cd "$ordinary" && sha256sum --strict --quiet -c input.sha256)
mkdir "$out"
while read -r arm hash; do
    model="$fit/$arm.d11"
    printf '%s  %s\n' "$hash" "$model" | sha256sum --strict --quiet -c -
    mkdir "$out/$arm"
    for cohort in held regress stops; do
        raw="$ordinary/raw/$arm/$cohort"
        (cd "$raw" && sha256sum --strict --quiet -c raw.sha256 dispatch.sha256)
        "$learner" verify "$model" "$codec" "$raw/rows.jsonl" "$device" "$out/$arm/$cohort"
    done
done < <(jq -r '.artifacts[] | [.arm,.sha256] | @tsv' "$fit/train.json")
date -u +%FT%TZ > "$out/complete.utc"
