#!/usr/bin/env bash
set -euo pipefail

review=$(realpath "$(dirname "$0")")
root=$(realpath "${1:?Wick run root}")
setname=${2:?fresh or regress}
arm=${3:?candidate arm, conditional comparison or anchor}
panel=$root/panel/frozen

case "$setname" in fresh) paired=true ;; regress) paired=false ;; *) exit 2 ;; esac
case "$arm" in
    anchor) raw=$root/panel/anchor-$setname; grade=$raw-grade ;;
    baseline|entry|opener|both|wrong_entry|wrong_opener|conditional_opener|conditional_both)
        raw=$root/raw/$setname-$arm; grade=$root/grades/$setname-$arm ;;
    *) exit 2 ;;
esac

(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
(cd "$raw" && sha256sum --strict --quiet -c raw.sha256)
(cd "$grade" && sha256sum --strict --quiet -c grade.sha256)
test ! -s "$raw/replay-mismatches.txt"
mapfile -t fixed < <(sed 's/.*  //' "$panel/fixed.sha256")

out=$review/scored/$setname-$arm
mkdir -p "$review/scored"
mkdir "$out"
sha256sum "$panel/freeze.sha256" "$raw/raw.sha256" "$grade/grade.sha256" \
    "$review"/{recount,compare-primary}.jq > "$out/inputs.sha256"
jq -n --argjson paired "$paired" --slurpfile codec "${fixed[2]}" \
    --slurpfile ref "$panel/$setname/reference.json" --slurpfile raw "$raw/rows.jsonl" \
    -f "$review/recount.jq" > "$out/recount.json"
jq -e --slurpfile primary "$grade/rows.json" -f "$review/compare-primary.jq" \
    "$out/recount.json" > "$out/primary-parity.json"
(cd "$out" && sha256sum inputs.sha256 recount.json primary-parity.json > audit.sha256)
