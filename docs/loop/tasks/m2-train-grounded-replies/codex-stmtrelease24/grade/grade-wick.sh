#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
lane=${2:?statement or release}
raw=$(realpath "${3:?raw results}")
out=$(realpath -m "${4:?new output}")
c="$r/capture/$lane"
g="$r/grade"
mkdir "$out"
(cd "$raw" && sha256sum --quiet --strict -c raw.sha256)
case "$lane" in
  statement) arms=(baseline candidate supplied rival);;
  release)
    arms=(predecessor native correct swapped)
    if [[ -f "$raw/donor-correct.json" ]]; then arms+=(donor-correct donor-swapped); fi;;
  *) exit 2;;
esac
for arm in "${arms[@]}"; do
  jq -ce --slurpfile raw "$raw/$arm.json" --slurpfile blind "$c/blind.json" --slurpfile copy "$c/copy.json" \
     -f "$g/grade.jq" "$c/reference.json" > "$out/$arm.rows.json"
  jq -ce -f "$g/summary.jq" "$out/$arm.rows.json" > "$out/$arm.summary.json"
done
if [[ $lane == statement ]]; then
  jq -ce --slurpfile base "$raw/baseline.json" --slurpfile candidate "$raw/candidate.json" --slurpfile oracle "$raw/supplied.json" \
    --slurpfile control "$raw/rival.json" --slurpfile good "$c/spans.json" --slurpfile bad "$c/ctrl-spans.json" \
    -f "$g/statement-check.jq" "$c/reference.json" > "$out/statement-check.json"
  jq -nc 'inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}' "$c"/transcripts/*.json > "$out/stock.tmp"
  for a in baseline candidate; do
    jq -nc 'inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}' "$raw/$a-client"/*.json > "$out/client.tmp"
    jq -ce --slurpfile c "$out/client.tmp" --slurpfile s "$out/stock.tmp" --slurpfile ii "$raw/$a.json" \
      --slurpfile b "$c/blind.json" --slurpfile manifest "$c/manifest.json" -f "$g/ordinary.jq" "$c/reference.json" > "$out/$a-ordinary.json"
  done
  rm "$out/client.tmp" "$out/stock.tmp"
else
  # The native mode and predecessor are invoked separately, with new processes.
  jq -ne --slurpfile p "$raw/predecessor.json" --slurpfile n "$raw/native.json" '$p==$n' > "$out/predecessor-equality.json"
  prefixes=("")
  if [[ -f "$raw/donor-correct.json" ]]; then prefixes+=("donor-"); fi
  for prefix in "${prefixes[@]}"; do
    jq -ce --slurpfile native "$raw/native.json" --slurpfile gold "$raw/${prefix}correct.json" --slurpfile swap "$raw/${prefix}swapped.json" \
      --slurpfile pending "$c/pending.json" --slurpfile opposite "$c/pending-swapped.json" \
      -f "$g/release-check.jq" "$c/reference.json" > "$out/${prefix}release-check.json"
  done
fi
(cd "$out" && sha256sum *.json > graded.sha256 && sha256sum --quiet --strict -c graded.sha256)
