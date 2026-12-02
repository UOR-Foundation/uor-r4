#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/paths-wick.sh"
inputs=$(realpath "${1:?stock-bound panel path}")
capture=$(realpath "${2:?sealed capture path}")
out=$(realpath -m "${3:?new grade path}")
study=$(dirname "$inputs")
on_wick
[[ $study == "$held"/primary && $inputs == "$study"/panel-v* &&
    $capture == "$study"/capture-* && $out == "$study"/grade-* && ! -e $out ]]
check_hash "$codec_sha" "$codec"
check_hash 7b98ba6438c951edef3acc7938d8d47de3d8f008d0f2d4657d9e13dcd4174433 "$prior/raw.jq"
check_hash f98ff93e98a38873f747b0fa9df57f45ee93929ef7cb0caea69cb7e2c2311f98 "$prior/score.jq"
check_hash 324b3ebdfc3f6e6ec15f57a52f5878620c9eaee86c80a56cc44689a9e44c5800 "$methods/grade.jq"
check_hash 1e245bbaedb80b9f397767a38573aa220a1316ad3e20e77b6204108cdf6e3bc5 "$methods/summary.jq"
(cd "$inputs" && sha256sum --strict --quiet -c SHA256SUMS)
(cd "$capture" && sha256sum --strict --quiet -c SHA256SUMS)
grep -Fqx "$(digest "$inputs/SHA256SUMS")  $inputs/SHA256SUMS" "$capture/dispatch.sha256"
mkdir "$out"
sha256sum "$0" "$methods/"{grade,summary}.jq "$prior/"{raw,score}.jq \
  "$codec" "$inputs/SHA256SUMS" "$capture/SHA256SUMS" > "$out/inputs.sha256"
awk -F '\t' '!seen[$1 FS $2]++ {print $1 FS $2}' "$capture/jobs.tsv" |
while IFS=$'\t' read -r arm cohort; do
    raw="$capture/$arm/$cohort"
    test "$(cat "$raw/processes.ok")" = true
    mkdir -p "$out/$arm"
    jq -ne -L "$prior" --slurpfile codec "$codec" --slurpfile reference "$inputs/$cohort/reference.json" \
        --slurpfile raw "$raw/rows.jsonl" --arg arm "$arm" --arg cohort "$cohort" -f "$methods/grade.jq" \
        > "$out/$arm/$cohort.json"
    awk -v arm="$arm" -v cohort="$cohort" -F '\t' '$1==arm && $2==cohort {print $4}' "$capture/jobs.tsv" |
        cmp - <(jq -r '.[].id' "$out/$arm/$cohort.json")
done
jq -se -f "$methods/summary.jq" "$out"/*/*.json > "$out/summary.json"
seal "$out"
