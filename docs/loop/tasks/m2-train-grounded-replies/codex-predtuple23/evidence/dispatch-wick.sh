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
rows=$(jq -er '.rows|length|select(.>0 and .%2==0)' "${inputs[3]}")
mkdir "$root/results"
cd "$root/results"
sha256sum "${inputs[@]}" "$fit" > inputs.sha256
for arm in prior baseline native eq1 eq2 eq3 ge1 ge2 ge3; do
  exe=${inputs[1]}
  mode=pending-scope-gate
  case "$arm" in
    prior) exe=${inputs[0]} ;;
    native) mode=pending-opening-tuple ;;
    eq[123]|ge[123]) mode="pending-opening-${arm:0:2}-${arm:2:1}" ;;
  esac
  date -u +%FT%T.%NZ > "$arm.start.utc"
  "$exe" "${inputs[2]}" "$mode" both "${inputs[3]}" > "$arm.json" 2>"$arm.stderr"
  date -u +%FT%T.%NZ > "$arm.end.utc"
  test ! -s "$arm.stderr"
  jq -e --argjson n "$rows" 'length==$n and (map(.id)|unique|length)==$n' "$arm.json" > /dev/null
done
cmp prior.json baseline.json
sha256sum prior.json baseline.json native.json eq1.json eq2.json eq3.json ge1.json ge2.json ge3.json > raw.sha256
sha256sum -c raw.sha256
