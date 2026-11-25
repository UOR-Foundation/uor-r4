#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath "${1:?sealed panel}")
setname=${2:?roles, long or regress}
out=$(realpath -m "${3:?new grading output directory}")
shift 3
if (( $# != 4 )); then
    echo "Expected exactly four raw directories in baseline, role, cursor, combined order" >&2
    exit 2
fi
(
    cd "$panel"
    sha256sum --strict --quiet -c freeze.sha256 fixed.sha256
)
mkdir "$out"
for raw in "$@"; do
    (cd "$raw" && sha256sum --strict --quiet -c raw.sha256 && test ! -s replay-mismatches.txt)
done
jq -en --argjson test false --slurpfile reference "$panel/$setname/reference.json" \
    --slurpfile baseline "$1/rows.jsonl" --slurpfile role "$2/rows.jsonl" \
    --slurpfile cursor "$3/rows.jsonl" --slurpfile combined "$4/rows.jsonl" \
    -f "$recipe/grade.jq" > "$out/rows.json"
jq -e -f "$recipe/summarize.jq" "$out/rows.json" > "$out/summary.json"
{
    sha256sum "$panel/freeze.sha256"
    for raw in "$@"; do sha256sum "$raw/raw.sha256"; done
} > "$out/inputs.sha256"
(cd "$out" && sha256sum rows.json summary.json inputs.sha256 > grade.sha256)
