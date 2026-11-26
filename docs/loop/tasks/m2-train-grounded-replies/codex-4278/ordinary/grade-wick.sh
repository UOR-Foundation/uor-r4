#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
new=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$new/panel-input/predecessor-paths.sh"
inputs=$(realpath "${1:?stock-bound panel path}")
capture=$(realpath "${2:?sealed capture path}")
out=$(realpath -m "${3:?new grade path}")
on_wick
[[ $inputs == "$new"/panel-v* && $capture == "$new"/capture-* && $out == "$new"/grade-* && ! -e $out ]]
check_hash "$codec_sha" "$codec"
(cd "$inputs" && sha256sum --strict --quiet -c SHA256SUMS)
(cd "$capture" && sha256sum --strict --quiet -c SHA256SUMS)
mkdir "$out"
sha256sum "$0" "$here/"{raw,score,grade,summary}.jq "$codec" "$inputs/SHA256SUMS" "$capture/SHA256SUMS" > "$out/inputs.sha256"
baseline_grades=()
if [[ -n ${4:-} ]]; then
    baseline=$(realpath "$4")
    [[ $baseline == "$new"/grade-* && -d $baseline/native ]]
    (cd "$baseline" && sha256sum --strict --quiet -c SHA256SUMS)
    grep -Fqx "$(digest "$inputs/SHA256SUMS")  $inputs/SHA256SUMS" "$baseline/inputs.sha256"
    if grep -q $'^native\t' "$capture/jobs.tsv"; then exit 2; fi
    sha256sum "$baseline/SHA256SUMS" >> "$out/inputs.sha256"
    baseline_grades=("$baseline/native/"*.json)
fi
awk -F '\t' '!seen[$1 FS $2]++ {print $1 FS $2}' "$capture/jobs.tsv" |
while IFS=$'\t' read -r arm cohort; do
    raw="$capture/$arm/$cohort"
    test "$(cat "$raw/processes.ok")" = true
    mkdir -p "$out/$arm"
    jq -ne -L "$here" --slurpfile codec "$codec" --slurpfile reference "$inputs/$cohort/reference.json" \
        --slurpfile raw "$raw/rows.jsonl" --arg arm "$arm" --arg cohort "$cohort" -f "$here/grade.jq" \
        > "$out/$arm/$cohort.json"
    awk -v arm="$arm" -v cohort="$cohort" -F '\t' '$1==arm && $2==cohort {print $4}' "$capture/jobs.tsv" |
        cmp - <(jq -r '.[].id' "$out/$arm/$cohort.json")
done
jq -se -f "$here/summary.jq" "$out"/*/*.json "${baseline_grades[@]}" > "$out/summary.json"
(
    cd "$out"
    find . -type f ! -name .seal.pending -print0 |
        LC_ALL=C sort -z | xargs -0 sha256sum > .seal.pending
    mv .seal.pending SHA256SUMS
)
