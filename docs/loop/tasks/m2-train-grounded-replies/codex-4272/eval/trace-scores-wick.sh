#!/usr/bin/env bash
# Compare actual ordinary read decisions against the frozen out-of-fold device scorer.
set -euo pipefail
test "$#" -eq 5
recipe=$(realpath "$1")
arm=$2
device=$(realpath "$3")
reference=$(realpath "$4")
out=$(realpath -m "$5")
test "$(hostname -s)" = wick
root=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-joint-paired-margins
case "$arm" in joint|independent) ;; *) exit 2 ;; esac
case "$out" in "$root"/eval/*) ;; *) exit 2 ;; esac
lane="$root/eval/$arm-dev-v1"
train="$root/panel/train-v1"
(cd "$lane" && sha256sum --strict --quiet -c lane.sha256)
(cd "$train" && sha256sum --strict --quiet -c SHA256SUMS)
mkdir "$out"
jq -Rce 'split("\t")|if length==4 then
    {row:(.[0]|tonumber),fold:(.[1]|tonumber),placement:(.[2]|tonumber),id:.[3]}
    else error("invalid fit row map") end' "$train/rows.tsv" > "$out/ledger.jsonl"
jq -Rce 'split("\t")|map(tonumber)|if length==8 then
    {row:.[0],fold:.[1],head:.[2],target:.[3],d0:.[4],s0:.[5],d1:.[6],s1:.[7]}
    else error("invalid native score row") end' "$device" > "$out/device.jsonl"
jq -en --slurpfile reference "$reference" --slurpfile grade "$lane/rows.json" \
    --slurpfile ledger "$out/ledger.jsonl" --slurpfile device "$out/device.jsonl" -f "$recipe" > "$out/checked.json"
jq 'del(.rows)' "$out/checked.json" > "$out/summary.json"
sha256sum "$0" "$recipe" "$reference" "$lane/lane.sha256" "$train/rows.tsv" "$device" > "$out/inputs.sha256"
(cd "$out" && sha256sum ledger.jsonl device.jsonl checked.json summary.json inputs.sha256 > trace-scores.sha256)
jq -e '.enrolled==512 and .checked>0 and .checked==.matched' "$out/summary.json" >/dev/null
