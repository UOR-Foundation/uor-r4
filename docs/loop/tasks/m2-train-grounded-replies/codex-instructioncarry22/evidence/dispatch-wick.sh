#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
fit=$(realpath "$2")
audit=$(dirname "$fit")
(cd "$audit" && sha256sum -c "$(basename "$fit")" dispatch-inputs.sha256 >/dev/null)
mapfile -t files < <(cut -c67- "$audit/dispatch-inputs.sha256")
test "${#files[@]}" -eq 4
mkdir "$root/results"
cd "$root/results"
sha256sum "${files[@]}" "$fit" > inputs.sha256
arms=(prior-native prior-nothing prior-home native nothing home disabled carry inverted carry-stop carry-home)
for arm in "${arms[@]}"; do
  writer=${files[1]}
  if [[ $arm == prior-* ]]; then writer=${files[0]}; fi
  date -u +%FT%T.%NZ > "$arm.start.utc"
  "$writer" "${files[2]}" "${arm#prior-}" both "${files[3]}" > "$arm.json" 2>"$arm.stderr"
  date -u +%FT%T.%NZ > "$arm.end.utc"
  test ! -s "$arm.stderr"
  jq -e 'length==256 and (map(.id)|unique|length)==256' "$arm.json" >/dev/null
done
for arm in native nothing home; do cmp "prior-$arm.json" "$arm.json"; done
sha256sum "${arms[@]/%/.json}" > raw.sha256
sha256sum -c raw.sha256
