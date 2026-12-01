#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -r "$tmp"' EXIT
jq -n '[range(1;20) as $i|($i|tostring) as $s|{pair:$i,reader:(if $i<16 then "fit" else "internal" end), article:["a"+$s],wording:["w"+$s],intervention:["i"+$s],stem:["s"+$s],literal:["q"+$s,"p"+$s]}]' > "$tmp/pairs"
jq -e -f "$here/partition.jq" "$tmp/pairs" > "$tmp/split"
verify() { jq -e --slurpfile pairs "$1" -f "$here/validate-split.jq" "$tmp/split" >/dev/null; }
verify "$tmp/pairs"
jq -e '(.fit|length)==15 and (.internal|length)==4' "$tmp/split" >/dev/null
for field in article wording intervention stem literal; do
  jq --arg f "$field" '.[15][$f]=.[0][$f]' "$tmp/pairs" > "$tmp/bad"
  if verify "$tmp/bad" 2>/dev/null; then echo "accepted shared $field" >&2; exit 1; fi
done
jq '.[0].reader="internal"' "$tmp/pairs" > "$tmp/bad"
if verify "$tmp/bad" 2>/dev/null; then echo "accepted wrong reader split" >&2; exit 1; fi
echo "Split positive, five shared-field controls and inherited membership control passed."
