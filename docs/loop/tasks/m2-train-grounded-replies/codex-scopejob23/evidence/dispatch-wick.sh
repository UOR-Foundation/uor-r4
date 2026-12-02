#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
fit=$(realpath "$2")
audit=$(dirname "$fit")
(cd "$audit" && sha256sum -c "$(basename "$fit")" dispatch-inputs.sha256 >/dev/null)
mapfile -t files < <(cut -c67- "$audit/dispatch-inputs.sha256")
test "${#files[@]}" -eq 4
rows=$(jq -er '.rows|length|select(.>0 and .%2==0)' "${files[3]}")
mkdir "$r/results"
cd "$r/results"
sha256sum "${files[@]}" "$fit" > inputs.sha256
arms=(prior-pending-reader pending-reader pending-scope pending-job-ref pending-scope-job pending-force-true pending-force-false slot-bind)
for arm in "${arms[@]}"; do
  writer=${files[1]}
  if [[ $arm == prior-* ]]; then writer=${files[0]}; fi
  date -u +%FT%T.%NZ > "$arm.start.utc"
  "$writer" "${files[2]}" "${arm#prior-}" both "${files[3]}" > "$arm.json" 2>"$arm.stderr"
  date -u +%FT%T.%NZ > "$arm.end.utc"
  test ! -s "$arm.stderr"
  jq -e --argjson expected "$rows" 'length==$expected and (map(.id)|unique|length)==$expected' "$arm.json" >/dev/null
done
cmp prior-pending-reader.json pending-reader.json
sha256sum "${arms[@]/%/.json}" > raw.sha256
sha256sum -c raw.sha256
