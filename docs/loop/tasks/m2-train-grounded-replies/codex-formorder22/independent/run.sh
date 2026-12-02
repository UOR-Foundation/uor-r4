#!/usr/bin/env bash
set -euo pipefail
n=$(realpath "${1:?run directory}")
recipes=$(cd "$(dirname "$0")" && pwd)
cd "$n"
test -s results/raw.sha256
mkdir -p independent
(cd results && sha256sum -c raw.sha256 && sha256sum -c inputs.sha256) > independent/seals.txt
(cd capture && sha256sum -c CAPTURE.sha256 && sha256sum -c PRESEAL.sha256) >> independent/seals.txt
for state in nothing home; do
  jq -n --slurpfile manifest capture/manifest.json --slurpfile gold capture/reference-final.json \
    --slurpfile tip capture/terminal-role-spans.json --slurpfile input capture/home-writer-input.json \
    --slurpfile prior "results/prior-$state.json" --slurpfile native "results/native-$state.json" \
    --slurpfile reverse "results/reversed-$state.json" -f "$recipes/readback.jq" > "independent/$state.json"
done
deps=capture/owned-capture-target/release/deps
rustc --edition=2021 -L dependency="$deps" \
  --extern blake3="$(ls "$deps"/libblake3-*.rlib)" \
  --extern serde_json="$(ls "$deps"/libserde_json-*.rlib)" \
  --extern uor_r4_tokenizer="$(ls "$deps"/libuor_r4_tokenizer-*.rlib)" \
  "$recipes/identity.rs" -o independent/identity
tokenizer=$(awk 'NR==3 {print $2}' capture/frozen-inputs.sha256)
(cd capture && sha256sum -c frozen-inputs.sha256) >> independent/seals.txt
independent/identity capture/manifest.json capture/reference-final.json "$tokenizer" > independent/identity.tsv
jq -r '.[] | [.id,.ending,.terminal_token,33] | @tsv' capture/terminal-role-spans.json > independent/terminal.tsv
diff -u <(sort independent/identity.tsv) <(sort independent/terminal.tsv)
jq -s -f "$recipes/census.jq" independent/{nothing,home}.json > independent/census.json
for state in nothing home; do
  jq --slurpfile rev "results/reversed-$state.json" -f "$recipes/trace-scope.jq" \
    "results/native-$state.json" > "independent/scope-$state.json"
done
