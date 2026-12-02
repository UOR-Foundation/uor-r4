#!/usr/bin/env bash
# Compare held development scores to the admission actually reached by the ordinary client.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/paths.sh"
models=$(realpath "${1:?sealed quartet artifacts}")
fit=$(realpath "${2:?sealed quartet fit}")
served=$(realpath "${3:?sealed ordinary captures}")
reference=$(realpath "${4:?combined frozen development reference}")
out=$(realpath -m "${5:?new trace score directory}")
on_wick
case "$out" in "$root"/ordinary-trace-scores-*) ;; *) exit 2 ;; esac
(cd "$models" && sha256sum --strict --quiet -c packaged.sha256)
(cd "$fit" && sha256sum --strict --quiet -c receipt.sha256)
(cd "$served" && sha256sum --strict --quiet -c serving.sha256)
ledger="$joint/physical-wick-v1/matched/rows.tsv"
check_hash 0b5077b409622c7404eedb3d81f2201ca070e155fe2bb29633e3d6e4c0c5aeac "$ledger"
mkdir "$out"
sha256sum "$0" "$here/trace-scores.jq" "$models/packaged.sha256" "$fit/receipt.sha256" \
    "$served/serving.sha256" "$reference" "$ledger" > "$out/inputs.sha256"
jq -Rce 'split("\t")|{row:(.[0]|tonumber),fold:(.[1]|tonumber),placement:(.[2]|tonumber),id:.[3]}' \
    "$ledger" > "$out/ledger.jsonl"
while read -r arm; do
    score="$fit/$arm/scores.tsv"
    lane="$served/$arm-dev"
    (cd "$lane" && sha256sum --strict --quiet -c lane.sha256)
    jq -Rce 'split("\t")|map(tonumber)|if length==8 and .[2]==0 then
        {row:.[0],fold:.[1],target:.[3],d0:.[4],s0:.[5],d1:.[6],s1:.[7]}
        else error("invalid device admission score") end' "$score" > "$out/$arm-device.jsonl"
    jq -en --slurpfile reference "$reference" --slurpfile grade "$lane/rows.json" \
        --slurpfile ledger "$out/ledger.jsonl" --slurpfile device "$out/$arm-device.jsonl" \
        -f "$here/trace-scores.jq" > "$out/$arm.json"
    jq -e 'del(.rows)|select(.enrolled==512 and .reached==.matched)' "$out/$arm.json" > "$out/$arm-summary.json"
done < "$models/arms.txt"
(cd "$out" && sha256sum inputs.sha256 ledger.jsonl ./*-device.jsonl ./*.json > trace-scores.sha256)
