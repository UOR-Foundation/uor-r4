#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?run directory}")
recipes=$(cd "$(dirname "$0")" && pwd)
cd "$run"
mkdir -p independent
test ! -e independent/independent.sha256
if [[ "$recipes" != "$(realpath independent)" ]]; then
  cp "$recipes"/{readback.jq,counts.jq,causal.jq,run.sh,SOURCE.md} independent/
fi
test "$(wc -l < results/raw.sha256)" -eq 6
for state in nothing home; do
  for arm in prior native advance; do
    awk -v target="$arm-$state.json" '$2==target {n++} END {exit n!=1}' results/raw.sha256
  done
done
(cd results && sha256sum -c raw.sha256 && sha256sum -c inputs.sha256) > independent/seals.txt
(cd capture && sha256sum -c PRESEAL.sha256 CAPTURE.sha256 QUESTION.sha256 git-novelty.sha256) >> independent/seals.txt
(cd audit && sha256sum -c FIT.sha256) >> independent/seals.txt
for state in nothing home; do
  jq -e --slurpfile gold capture/reference-final.json \
     --slurpfile spans capture/terminal-role-spans.json \
     --slurpfile sources capture/source-spans.json \
     --slurpfile openers capture/expected-first-assistant-openers.json \
     --slurpfile writer capture/home-writer-input.json \
     --slurpfile prior "results/prior-$state.json" \
     --slurpfile advance "results/advance-$state.json" \
     -f "$recipes/readback.jq" "results/native-$state.json" \
     > "independent/$state.json" 2> "independent/$state.validation.log"
done
jq -es -f "$recipes/counts.jq" independent/{nothing,home}.json > independent/counts.json
jq -es -f "$recipes/causal.jq" independent/{nothing,home}.json > independent/causal.json
(cd independent && sha256sum readback.jq counts.jq causal.jq run.sh SOURCE.md seals.txt nothing.validation.log home.validation.log nothing.json home.json counts.json causal.json > independent.sha256)
