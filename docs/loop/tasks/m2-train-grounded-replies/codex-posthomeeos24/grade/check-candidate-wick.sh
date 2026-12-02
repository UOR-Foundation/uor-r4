#!/usr/bin/env bash
set -euo pipefail
g=$(cd "$(dirname "$0")" && pwd)
r=$(dirname "$g")
runs=$(dirname "$r")
past="$runs/20261124-codex-stmtrelease"
f="$r/writer/finite-pilot"
previous="$past/release/target/release/statement-release"
writer="$r/writer/target/release/statement-release"
d11=$(awk 'NR==2{print $2}' "$past/capture/frozen-inputs.sha256")
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
out=$(realpath -m "${1:?fresh candidate verification directory}")
mkdir "$out"
jq -c '.rows|=map(.job as $job|.job=.home|.home=$job)' "$f/spans.json" > "$out/crossed-spans.json"
"$previous" "$d11" selected "$f/blind.json" "$f/spans.json" "$f/first.json" > "$out/predecessor.json"
"$writer" "$d11" native "$f/blind.json" "$f/spans.json" "$f/first.json" > "$out/native.json"
for state in stop third; do
  "$writer" "$d11" controlled "$f/blind.json" "$f/spans.json" "$f/first.json" "$f/$state.json" > "$out/$state.json"
done
for cap in 18 19; do
  "$writer" "$d11" finite-cap "$f/blind.json" "$f/spans.json" "$f/first.json" "$f/stop.json" "$cap" > "$out/cap-$cap.json"
done
"$writer" "$d11" controlled "$f/blind.json" "$out/crossed-spans.json" "$f/first.json" "$f/stop.json" > "$out/crossed.json"
jq -en -L "$g" --slurpfile vocab "$g/finite/vocab.json" --slurpfile donor "$past/release/donors.json" \
  --slurpfile blind "$f/blind.json" --slurpfile spans "$f/spans.json" \
  --slurpfile previous "$out/predecessor.json" --slurpfile native "$out/native.json" \
  --slurpfile stop "$out/stop.json" --slurpfile job "$out/third.json" \
  --slurpfile cap18 "$out/cap-18.json" --slurpfile cap19 "$out/cap-19.json" \
  --slurpfile crossed "$out/crossed.json" -f "$g/candidate-calibration.jq" > "$out/candidate-calibration.json"
(cd "$out" && sha256sum *.json > CANDIDATE-AUDIT.sha256)
sha256sum "$previous" "$writer" "$d11" "$UOR_FACT_READER" "$f/"{blind,spans,first,stop,third}.json > "$out/runtime.sha256"
