#!/usr/bin/env bash
set -euo pipefail
[[ $# == 6 ]] || {
    echo 'usage: strata.sh GRADE_DIR FREEZE_DIR FIT_SCHEDULE FROZEN_PRED ALIGNED_PRED EXCHANGED_PRED' >&2
    exit 64
}
score_dir=$(cd "$(dirname "$0")" && pwd)
grade=$1 freeze=$2 schedule=$3
expected=$(jq -nc \
    --slurpfile pairs "$grade/fit-rows.jsonl" \
    --slurpfile truth "$grade/questions.jsonl" \
    --slurpfile inputs "$freeze/fit-inputs.jsonl" \
    -f "$score_dir/prepare-training.jq" | jq -Scs .)
observed=$(jq -Scs . "$schedule")
[[ "$observed" == "$expected" ]] || {
    echo 'schedule differs from the exact frozen greedy TRAIN matching' >&2
    exit 65
}
jq -ne \
    --slurpfile pairs "$grade/pairs.jsonl" \
    --slurpfile accepted "$grade/fit-rows.jsonl" \
    --slurpfile truth "$grade/questions.jsonl" \
    --slurpfile inputs "$freeze/fit-inputs.jsonl" \
    --slurpfile schedule "$schedule" \
    --slurpfile frozen "$4" --slurpfile aligned "$5" --slurpfile exchanged "$6" \
    -f "$score_dir/strata.jq"
