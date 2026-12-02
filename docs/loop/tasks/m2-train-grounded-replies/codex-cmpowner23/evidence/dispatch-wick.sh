#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
fit=$(realpath "$2")
runner=$(realpath "$0")
cd "$(dirname "$fit")"
sha256sum --strict --quiet -c "$(basename "$fit")" dispatch-inputs.sha256
mapfile -t inputs < <(cut -c67- dispatch-inputs.sha256)
test "${#inputs[@]}" -eq 7
test "$(realpath "${inputs[6]}")" = "$runner"
rows=$(jq -er '.rows|length|select(.>0)' "${inputs[3]}")
mkdir "$root/results"
cd "$root/results"
sha256sum "${inputs[@]}" "$fit" > inputs.sha256
arms=(prior baseline owner supply both wrong owner_wrong)
for arm in "${arms[@]}"; do
  exe=${inputs[1]}
  mode=pending-opening-tuple
  side=()
  case "$arm" in
    prior) exe=${inputs[0]} ;;
    owner) mode=pending-opening-owner ;;
    supply) mode=pending-opening-addressed; side=("${inputs[4]}") ;;
    both) mode=pending-opening-owner-addressed; side=("${inputs[4]}") ;;
    wrong) mode=pending-opening-addressed; side=("${inputs[5]}") ;;
    owner_wrong) mode=pending-opening-owner-addressed; side=("${inputs[5]}") ;;
  esac
  date -u +%FT%T.%NZ > "$arm.start.utc"
  "$exe" "${inputs[2]}" "$mode" both "${inputs[3]}" "${side[@]}" > "$arm.json" 2>"$arm.stderr"
  date -u +%FT%T.%NZ > "$arm.end.utc"
  test ! -s "$arm.stderr"
  jq -e --argjson n "$rows" 'length==$n and (map(.id)|unique|length)==$n' "$arm.json" >/dev/null
done
cmp prior.json baseline.json
sha256sum "${arms[@]/%/.json}" > raw.sha256
sha256sum --strict -c raw.sha256
