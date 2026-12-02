#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?sealed original Wick run}")
out=$(realpath -m "${2:?new results directory}")
pinned="$root/grade/dispatch-inputs.sha256"
(cd "$root/grade" && sha256sum --strict --quiet -c FIT.sha256 && sha256sum --strict --quiet -c dispatch-inputs.sha256)
mapfile -t files < <(cut -c67- "$pinned")
test "${#files[@]}" -eq 7
prior=${files[0]}
candidate=${files[1]}
d11=${files[2]}
supplied=${files[3]}
blind=${files[4]}
negative=${files[5]}
test "$(realpath "${files[6]}")" = "$(realpath "$0")"
mkdir "$out"
cd "$out"
sha256sum "${files[@]}" "$root/grade/FIT.sha256" > inputs.sha256
arms=(prior-literal supplied literal relation literal-negative relation-negative)
for arm in "${arms[@]}"; do
  exe="$candidate"
  mode=pending-home-locate-auth
  packet="$blind"
  case "$arm" in
    prior-literal) exe="$prior" ;;
    supplied) mode=pending-home-supplied-oracle; packet="$supplied" ;;
    literal) ;;
    relation) mode=pending-home-relation-auth ;;
    literal-negative) packet="$negative" ;;
    relation-negative) mode=pending-home-relation-auth; packet="$negative" ;;
  esac
  date -u +%FT%T.%NZ > "$arm.start.utc"
  "$exe" "$d11" "$mode" both "$packet" > "$arm.json" 2>"$arm.stderr"
  date -u +%FT%T.%NZ > "$arm.end.utc"
  test ! -s "$arm.stderr"
  jq -e --slurpfile input "$packet" 'map(.id)==($input[0].rows|map(.id)) and (map(.id)|unique|length)==length' "$arm.json" >/dev/null
done
cmp prior-literal.json literal.json
sha256sum "${arms[@]/%/.json}" > raw.sha256
sha256sum --strict -c raw.sha256
