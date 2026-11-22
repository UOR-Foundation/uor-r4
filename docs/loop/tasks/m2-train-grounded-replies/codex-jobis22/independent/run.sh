#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?run directory}")
recipes=$(cd "$(dirname "$0")" && pwd)
cd "$run"
test "$(wc -l < results/raw.sha256)" -eq 8
for state in nothing home; do
  for arm in prior native successor literal; do
    awk -v target="$arm-$state.json" '$2==target {n++} END {exit n!=1}' results/raw.sha256
  done
done
(cd results && sha256sum -c raw.sha256 && sha256sum -c inputs.sha256) > independent/seals.txt
(cd capture && sha256sum -c CAPTURE.sha256 && sha256sum -c QUESTION.sha256) >> independent/seals.txt
for state in nothing home; do
  for arm in native successor literal; do
    jq -cr '.[] | .id as $id | .baseline.passes | to_entries[] |
       {id:$id,pass:.key,mode:.value.job_is.mode,
        status:(.value.job_is.event.status // "boundary_miss")}'        "results/$arm-$state.json" > "independent/targets-$arm-$state.jsonl"
  done
  jq -e --slurpfile gold capture/reference-final.json \
     --slurpfile questions capture/question-bounds.json \
     --slurpfile writer capture/home-writer-input.json \
     --slurpfile prior "results/prior-$state.json" \
     --slurpfile successor "results/successor-$state.json" \
     --slurpfile literal "results/literal-$state.json" \
     -f "$recipes/readback.jq" "results/native-$state.json" > "independent/$state.json" 2> "independent/$state.validation.log"
done
jq -es -f "$recipes/counts.jq" independent/{nothing,home}.json > independent/counts.json
jq -es -f "$recipes/cases.jq" independent/{nothing,home}.json > independent/cases.json
(cd independent && sha256sum readback.jq counts.jq cases.jq run.sh SOURCE.md calibration.json seals.txt targets-*.jsonl *.validation.log nothing.json home.json counts.json cases.json > independent.sha256)
