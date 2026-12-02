#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
out="$r/recount"
stage=$(mktemp -d "$r/trajectory.XXXXXX")
for arm in content command; do
 jq -cS --slurpfile conditions "$r/capture/conditions.json" '
 ($conditions[0]|INDEX(.id)) as $c|.[]|select($c[.id].condition=="determinate")|
 {id,retry:.baseline.empty_read_retry,passes:[.baseline.passes[]|{steps,terminal,reply,discarded,unresolved_missed}]}
 ' "$r/results/$arm.json" > "$stage/$arm.jsonl"
done
wc -l "$stage/"*.jsonl > "$out/trajectory-counts.txt"
(cd "$stage" && sha256sum content.jsonl command.jsonl) > "$out/trajectory.sha256"
paste "$stage/content.jsonl" "$stage/command.jsonl" |
  awk -F '\t' '{ if (NF!=2) exit 1; if ($1!=$2) different++ } END { print NR, different+0 }' > "$out/trajectory-differences.txt"
