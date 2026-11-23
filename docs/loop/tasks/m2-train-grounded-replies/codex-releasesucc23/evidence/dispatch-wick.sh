#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
fit=$(realpath "$2")
runner=$(realpath "$0")
cd "$(dirname "$fit")"
sha256sum --strict --quiet -c "$(basename "$fit")" dispatch-inputs.sha256
mapfile -t inputs < <(cut -c67- dispatch-inputs.sha256)
test "${#inputs[@]}" -eq 5
test "$(realpath "${inputs[4]}")" = "$runner"
rows=$(jq -er '.rows|length|select(.>0)' "${inputs[3]}")
mkdir "$root/results"
cd "$root/results"
sha256sum "${inputs[@]}" "$fit" > inputs.sha256
arms=(prior baseline block handoff both wrong address)
for arm in "${arms[@]}"; do
  exe=${inputs[1]}
  mode=pending-opening-owner-unique
  case "$arm" in
    prior) exe=${inputs[0]} ;;
    baseline) ;;
    *) mode="pending-release-$arm" ;;
  esac
  date -u +%FT%T.%NZ > "$arm.start.utc"
  "$exe" "${inputs[2]}" "$mode" both "${inputs[3]}" > "$arm.json" 2>"$arm.stderr"
  date -u +%FT%T.%NZ > "$arm.end.utc"
  test ! -s "$arm.stderr"
  jq -e --argjson n "$rows" 'length==$n and (map(.id)|unique|length)==$n' "$arm.json" >/dev/null
done
cmp prior.json baseline.json
sha256sum "${arms[@]/%/.json}" > raw.sha256
sha256sum --strict -c raw.sha256
