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
if [[ -d "$ordinary/raw/legacy" ]]; then
    for cohort in held regress stops; do
        for arm in original legacy; do
            rows="$ordinary/raw/$arm/$cohort/rows.jsonl"
            # The new carrier adds routing diagnostics and has different artifact and reader hashes.
            # The same current executable must otherwise reproduce every returned field and physical step.
            jq -cS 'del(.record.artifact_sha256,.record.role_action_sha256,.record.turns[].role_action_trace.routing)' \
                "$rows" | sha256sum | cut -d' ' -f1 > "$out/$cohort-$arm.sha256"
        done
        cmp "$out/$cohort-original.sha256" "$out/$cohort-legacy.sha256"
    done
fi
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
