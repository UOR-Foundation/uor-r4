#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
p=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-releasesucc
cd "$r/readback-calibration"
id=$(jq -sr 'first(.[]|select(.stop=="home" and .passes[-1].physical and .home!=null)).id' old.jsonl)
jq --arg id "$id" 'map(select(.id==$id))' "$p/results/handoff.json" > positive.json
jq --arg id "$id" --slurpfile g "$p/capture/reference-with-history.json" --slurpfile packet "$p/capture/home-writer-input.json" '
  ($g[0]|first(.[]|select(.id==$id))) as $ref |
  ($packet[0].rows|first(.[]|select(.id==$id))) as $row |
  (($ref.gold|length)-($ref.home|length)+2) as $entry |
  if (.[0].baseline.passes[-1].steps[$entry].source!=$row.home_entry_start or
   $row.prompt[$row.job_entry_start]!=$row.prompt[$row.home_entry_start] or $row.job_entry_start==$row.home_entry_start)
  then error("missing typed foil") else .[0].baseline.passes[-1].steps[$entry].source=$row.job_entry_start end
  ' positive.json > altered.json
for arm in positive altered; do
  jq -c --arg arm "$arm" --slurpfile refs "$p/capture/reference-with-history.json" --slurpfile inputs "$p/capture/home-writer-input.json" -f "$r/analysis/recount.jq" "$arm.json" > "$arm.row"
done
jq -se 'map(.passes[-1]|[.exact,.physical,.entered])==[[true,true,true],[true,false,false]]' positive.row altered.row
