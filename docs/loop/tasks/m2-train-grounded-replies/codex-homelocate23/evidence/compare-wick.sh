#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
cd "$r/recount"
jq -s --slurpfile conditions "$r/capture/conditions.json" -f "$r/analysis/location.jq" supplied.json discovered.json job.json late.json > location.json
tmp=$(mktemp -d "$r/compare.XXXXXX")
for arm in supplied discovered; do
 jq -c --slurpfile rows discovered.json '($rows[0]|map(select(.admitted))|INDEX(.id)) as $ok | .[]|select($ok[.id]!=null)|del(.home_locator)' "$r/results/$arm.json" > "$tmp/$arm"
done
cmp "$tmp/supplied" "$tmp/discovered"
printf 'All admitted discovery rows match the supplied rows in every field after removing only the locator receipt: %s rows.\n' "$(wc -l < "$tmp/discovered")" > raw-parity.check
sha256sum *.jsonl counts.json location.json raw-parity.check > recount.sha256
