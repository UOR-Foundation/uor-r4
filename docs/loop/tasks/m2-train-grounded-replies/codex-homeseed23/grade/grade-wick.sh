#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?sealed Wick root}")
raw=$(realpath "${2:?completed arm outputs}")
out=$(realpath -m "${3:?new grade results directory}")
mkdir "$out"
cd "$root/grade"
sha256sum --strict --quiet -c FIT.sha256 dispatch-inputs.sha256 seals.sha256
(cd "$raw" && sha256sum --strict --quiet -c inputs.sha256 raw.sha256)
cmp <(cat dispatch-inputs.sha256; sha256sum "$root/grade/FIT.sha256") "$raw/inputs.sha256"
arms=(prior-native native verified rival)
cmp <(printf '%s\n' "${arms[@]/%/.json}") <(cut -c67- "$raw/raw.sha256")
cmp "$raw/prior-native.json" "$raw/native.json"
last=$(cat FIT.utc)
for arm in "${arms[@]}"; do
  start=$(cat "$raw/$arm.start.utc")
  end=$(cat "$raw/$arm.end.utc")
  [[ $last < $start && $start < $end ]]
  test ! -s "$raw/$arm.stderr"
  printf '%s %s %s\n' "$arm" "$start" "$end"
  last=$end
done > "$out/chronology.check"
pieces="$(dirname "$root")/20261122-codex-negator-action/audit/token-pieces.json"
for arm in native verified rival; do
  jq -ce --slurpfile pieces "$pieces" --arg arm "$arm" --slurpfile raw "$raw/$arm.json" -f score.jq packet.json > "$out/$arm.rows.json"
  jq -ce -f summary.jq "$out/$arm.rows.json" > "$out/$arm.summary.json"
done
jq -n --slurpfile native "$out/native.rows.json" --slurpfile verified "$out/verified.rows.json" \
  --slurpfile rival "$out/rival.rows.json" -f comparison.jq > "$out/comparison.json"
(cd "$out" && sha256sum *.rows.json *.summary.json comparison.json > READBACK.sha256 && sha256sum --quiet --strict -c READBACK.sha256)
