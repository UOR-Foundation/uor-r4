#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed root}")
out=$(realpath -m "${2:?new raw output directory}")
(cd "$r/grade" && sha256sum --quiet --strict -c FIT.sha256 dispatch-inputs.sha256)
mapfile -t files < <(cut -c67- "$r/grade/dispatch-inputs.sha256")
test "${#files[@]}" -eq 7
prior=${files[0]}
candidate=${files[1]}
d11=${files[2]}
blind=${files[3]}
matching=${files[4]}
opposite=${files[5]}
test "$(realpath "${files[6]}")" = "$(realpath "$0")"
mkdir "$out"
cd "$out"
sha256sum "${files[@]}" "$r/grade/FIT.sha256" > inputs.sha256
arms=(prior-clean prior-persistent prior-transient clean persistent verified matching wrong)
for arm in "${arms[@]}"; do
  exe=$candidate
  extra=()
  case "$arm" in
    prior-clean) exe=$prior; mode=mismatch-clean ;;
    prior-persistent) exe=$prior; mode=mismatch-persistent ;;
    prior-transient) exe=$prior; mode=mismatch-transient ;;
    clean) mode=preemit-clean ;;
    persistent) mode=mismatch-persistent ;;
    verified) mode=preemit-verified ;;
    matching) mode=preemit-wrong; extra=("$matching") ;;
    wrong) mode=preemit-wrong; extra=("$opposite") ;;
  esac
  date -u +%FT%T.%NZ > "$arm.start.utc"
  "$exe" "$d11" "$mode" both "$blind" "${extra[@]}" > "$arm.json" 2> "$arm.stderr"
  date -u +%FT%T.%NZ > "$arm.end.utc"
  test ! -s "$arm.stderr"
  jq -e --slurpfile b "$blind" 'map(.id)==($b[0].rows|map(.id)) and (map(.id)|unique|length)==length' "$arm.json" > /dev/null
done
cmp prior-persistent.json persistent.json
sha256sum "${arms[@]/%/.json}" > raw.sha256
sha256sum --strict -c raw.sha256
