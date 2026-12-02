#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed run}")
out=$(realpath -m "${2:?new output directory}")
(cd "$r/grade" && sha256sum --quiet --strict -c FIT.sha256 dispatch-inputs.sha256)
mapfile -t files < <(cut -c67- "$r/grade/dispatch-inputs.sha256")
test "${#files[@]}" -eq 5
prior=${files[0]}
exe=${files[1]}
d11=${files[2]}
blind=${files[3]}
test "$(realpath "${files[4]}")" = "$(realpath "$0")"
mkdir "$out"
cd "$out"
sha256sum "${files[@]}" "$r/grade/FIT.sha256" > inputs.sha256
arms=(prior-clean prior-transient prior-fallback clean-off clean-on transient-off transient-on persistent-off persistent-on)
for arm in "${arms[@]}"; do
  binary="$exe"
  case "$arm" in
    prior-clean|clean-off) mode=terminal-check ;;
    prior-transient|transient-off) mode=terminal-swap-check ;;
    prior-fallback) mode=exhaust-wrong ;;
    clean-on) mode=mismatch-clean ;;
    transient-on) mode=mismatch-transient ;;
    persistent-off) mode=mismatch-persistent-observe ;;
    persistent-on) mode=mismatch-persistent ;;
  esac
  if [[ $arm == prior-* ]]; then binary="$prior"; fi
  date -u +%FT%T.%NZ > "$arm.start.utc"
  "$binary" "$d11" "$mode" both "$blind" > "$arm.json" 2> "$arm.stderr"
  date -u +%FT%T.%NZ > "$arm.end.utc"
  test ! -s "$arm.stderr"
  jq -e --slurpfile b "$blind" 'map(.id)==($b[0].rows|map(.id)) and (map(.id)|unique|length)==length' "$arm.json" > /dev/null
done
cmp prior-clean.json clean-off.json
cmp prior-transient.json transient-off.json
sha256sum "${arms[@]/%/.json}" > raw.sha256
sha256sum -c --strict raw.sha256
