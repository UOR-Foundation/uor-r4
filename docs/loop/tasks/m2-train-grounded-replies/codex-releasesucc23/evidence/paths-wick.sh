#!/usr/bin/env bash
set -eu -o pipefail
r=$(realpath "$1"); temp=$(mktemp -d "$r/paths.XXXXXX")
e="$r/analysis"
# Raw packet order is verified by the capture/grade join; compare sorted case IDs.
for arm in baseline block handoff both wrong address; do
  jq -c -f "$e/paths.jq" "$r/results/$arm.json" > "$temp/$arm.jsonl"
done
for arm in block handoff both wrong address; do
  jq -cn --slurpfile base "$temp/baseline.jsonl" --slurpfile test "$temp/$arm.jsonl"     -f "$e/path-load.jq" > "$r/recount/path-$arm.json"
done
