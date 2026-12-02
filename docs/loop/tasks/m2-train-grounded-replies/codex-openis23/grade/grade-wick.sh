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
for arm in native verified rival; do
  bash score-wick.sh "$root" packet.json "$raw/prior-native.json" "$raw/$arm.json" "$arm" "$out/$arm"
done
jq -n --slurpfile n "$out/native.rows.json" --slurpfile v "$out/verified.rows.json" \
  --slurpfile r "$out/rival.rows.json" -f report.jq > "$out/report.json"
(cd "$out" && sha256sum *.rows.json report.json > READBACK.sha256 && sha256sum --quiet --strict -c READBACK.sha256)
