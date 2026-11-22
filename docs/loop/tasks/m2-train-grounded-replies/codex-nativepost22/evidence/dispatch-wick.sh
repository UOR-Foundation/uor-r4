#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
fit=$(realpath "$2")
audit=$(dirname "$fit")
(cd "$audit" && sha256sum -c "$(basename "$fit")" dispatch-inputs.sha256 >/dev/null)
mapfile -t files < <(cut -c67- "$audit/dispatch-inputs.sha256")
test "${#files[@]}" -eq 4
mkdir "$r/results"
cd "$r/results"
sha256sum "${files[@]}" "$fit" > inputs.sha256
for name in prior-nothing prior-home nothing home native ordinary; do
  writer=${files[1]}
  if [[ $name == prior-* ]]; then writer=${files[0]}; fi
  date -u +%FT%T.%NZ > "$name.start.utc"
  "$writer" "${files[2]}" "${name#prior-}" both "${files[3]}" > "$name.json" 2> "$name.stderr"
  date -u +%FT%T.%NZ > "$name.end.utc"
  jq -e '(map(.id)|unique|length)==256 and length==256' "$name.json" >/dev/null
done
for state in nothing home; do cmp "prior-$state.json" "$state.json"; done
sha256sum {prior-nothing,prior-home,nothing,home,native,ordinary}.json > raw.sha256
sha256sum -c raw.sha256
