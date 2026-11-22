#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
recipe=$(realpath "$2")
cd "$run"
mkdir -p independent
(cd capture && sha256sum -c HOME-HANDOFF.sha256) > independent/capture.check
(cd results && sha256sum -c raw.sha256 && sha256sum -c inputs.sha256) > independent/seal.check
for state in nothing home; do
  jq --slurpfile ref capture/reference-final.json --slurpfile rivals capture/home-rivals.json \
     --slurpfile input capture/home-writer-input.json --slurpfile prior "results/prior-$state.json" \
     --slurpfile base "results/baseline-$state.json" --slurpfile wrong "results/wrong-$state.json" \
     -f "$recipe" "results/handoff-$state.json" > "independent/$state.json"
done
