#!/usr/bin/env bash
# Collect fresh, plain, matched, and repeated ordinary process output for both saved students.
set -euo pipefail
panel=$(realpath "${1:?sealed panel}")
binary=$(realpath "${2:?ordinary client}")
fit=$(realpath "${3:?sealed training run}")
tokenizer=$(realpath "${4:?pinned tokenizer}")
root=$(realpath "${5:?Wick run directory}")
test -s "$fit/train.json"
test -s "$root/identity/PRE-RUN.md"
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256)
for arm in token joint; do
    expected=$(jq -er --arg arm "$arm" '.artifacts[]|select(.arm==$arm)|.sha256' "$fit/train.json")
    printf '%s  %s\n' "$expected" "$fit/$arm.d11" | sha256sum --strict --quiet -c -
    mkdir -p "$root/raw/$arm" "$root/grades/$arm"
done
for cohort in held role-order regress stops prior; do
    for arm in token joint; do
        raw="$root/raw/$arm/$cohort"
        grade="$root/grades/$arm/$cohort"
        bash "$panel/recipe/capture-wick.sh" "$panel" "$cohort" "$binary" "$fit/$arm.d11" "$tokenizer" "$raw"
        bash "$panel/recipe/grade-wick.sh" "$panel" "$cohort" "$raw" "$grade"
    done
done
date -u +%FT%T.%NZ > "$root/identity/ordinary-complete.utc"
