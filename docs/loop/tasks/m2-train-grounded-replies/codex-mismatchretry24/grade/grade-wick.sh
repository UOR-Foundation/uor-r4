#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?sealed run}")
raw=$(realpath "${2:?completed dispatch}")
out=$(realpath -m "${3:?new grade results}")
mkdir "$out"
cd "$root/grade"
sha256sum --strict --quiet -c FIT.sha256 inherited.sha256 dispatch-inputs.sha256 seals.sha256
(cd "$raw" && sha256sum --strict --quiet -c inputs.sha256 raw.sha256)
cmp <(cat dispatch-inputs.sha256; sha256sum "$root/grade/FIT.sha256") "$raw/inputs.sha256"
arms=(prior-clean prior-transient prior-fallback clean-off clean-on transient-off transient-on persistent-off persistent-on)
cmp <(printf '%s\n' "${arms[@]/%/.json}") <(cut -c67- "$raw/raw.sha256")
cmp "$raw/prior-clean.json" "$raw/clean-off.json"
cmp "$raw/prior-transient.json" "$raw/transient-off.json"
last=$(cat FIT.utc)
for arm in "${arms[@]}"; do
  start=$(cat "$raw/$arm.start.utc")
  end=$(cat "$raw/$arm.end.utc")
  [[ $last < $start && $start < $end ]]
  test ! -s "$raw/$arm.stderr"
  printf '%s %s %s\n' "$arm" "$start" "$end"
  last=$end
done > "$out/chronology.check"
for arm in "${arms[@]:3}"; do
 bash score-wick.sh "$root" packet.json "$raw/prior-clean.json" "$raw/prior-transient.json" "$raw/prior-fallback.json" "$raw/transient-on.json" "$raw/$arm.json" "$arm" "$out/$arm"
done
jq -n -f report.jq "$out"/*.rows.json > "$out/report.json"
(cd "$out" && sha256sum *.rows.json report.json > READBACK.sha256 && sha256sum --strict --quiet -c READBACK.sha256)
