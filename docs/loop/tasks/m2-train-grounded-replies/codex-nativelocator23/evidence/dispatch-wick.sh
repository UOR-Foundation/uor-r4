#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
fit=$(realpath "$2")
cd "$(dirname "$fit")"
sha256sum --strict --quiet -c "$(basename "$fit")" dispatch-inputs.sha256
mapfile -t inputs < <(cut -c67- dispatch-inputs.sha256)
test "${#inputs[@]}" -eq 7
test "$(realpath "${inputs[6]}")" = "$(realpath "$0")"
rows=$(jq -er '.rows|length|select(.>0 and .%2==0)' "${inputs[3]}")
mkdir "$root/results"
cd "$root/results"
sha256sum "${inputs[@]}" "$fit" > inputs.sha256
for arm in prior positional content command other; do
  exe=${inputs[1]}
  mode=pending-scope-job
  args=()
  case "$arm" in
    prior) exe=${inputs[0]} ;;
    content) mode=pending-content ;;
    command) args=("${inputs[4]}") ;;
    other) args=("${inputs[5]}") ;;
  esac
  date -u +%FT%T.%NZ > "$arm.start.utc"
  "$exe" "${inputs[2]}" "$mode" both "${inputs[3]}" "${args[@]}" > "$arm.json" 2>"$arm.stderr"
  date -u +%FT%T.%NZ > "$arm.end.utc"
  test ! -s "$arm.stderr"
  jq -e --argjson n "$rows" 'length==$n and (map(.id)|unique|length)==$n' "$arm.json" > /dev/null
done
cmp prior.json positional.json
sha256sum prior.json positional.json content.json command.json other.json > raw.sha256
sha256sum -c raw.sha256
