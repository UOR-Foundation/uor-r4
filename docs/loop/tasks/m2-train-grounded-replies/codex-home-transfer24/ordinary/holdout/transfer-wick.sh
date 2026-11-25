#!/usr/bin/env bash
set -euo pipefail
panel=$(realpath "${1:?sealed role panel}")
cap=$(realpath "${2:?separately captured fresh primary directory}")
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256)
mkdir "$panel/long"
cd "$panel/long"
cp -a "$cap/scripts" .
jq '[.rows[]|{id,pair,role:.release_action,wording:.conditions.family,expected:.expected_full,expected_text}]' "$cap/reference.json" > reference.json
jq -e 'length==64 and (map(.id)|unique|length)==64 and (group_by(.pair)|length==32 and all(.[];length==2 and (map(.expected)|unique|length)==2))
  and all(.[];(.expected|type)=="array" and .expected[-1]==1 and (.expected|length)<=48)' reference.json >/dev/null
sha256sum reference.json scripts/*.json "$cap/reference.json" > long.sha256
