#!/usr/bin/env bash
# Aggregate sealed grades without copying raw TRAIN conversations out of private storage.
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
physical=${1:?sealed GPU capture}
gpu_grade=${2:?sealed GPU grade}
ordinary_grade=${3:?sealed ordinary grade}
provenance=${4:?frozen provenance}
out=${5:?fresh aggregate directory}
for directory in "$physical" "$gpu_grade" "$ordinary_grade"; do
    (cd "$directory" && sha256sum -c --status members.sha256)
done
test "$(cat "$ordinary_grade/status")" = 0
printf '%s  %s\n' 5d217b5376e5e45e28b8939ddfdc45f8ed76b37554b009bce15ebc8dd42dc592 "$provenance" | sha256sum -c --status
mkdir "$out"
for arm in zero paired; do
    jq 'del(.verdicts)' "$gpu_grade/$arm.json" > "$out/$arm-gpu.json"
    jq -f "$here/physical-grader/paired-summary.jq" "$gpu_grade/$arm.json" > "$out/$arm-pairs.json"
    jq -n -f "$here/physical-grader/release-errors.jq" "$physical/$arm.rows.jsonl" > "$out/$arm-release-errors.json"
    jq -n --slurpfile provenance "$provenance" -f "$here/physical-grader/terminal-id.jq" "$physical/$arm.rows.jsonl" > "$out/$arm-period-id.json"
done
jq -s -f "$here/ordinary/summarize.jq" "$ordinary_grade/rows.jsonl" > "$out/ordinary.json"
cp "$ordinary_grade/summary.json" "$out/ordinary-checks.json"
(cd "$out" && sha256sum *.json > members.sha256 && sha256sum -c --status members.sha256)
