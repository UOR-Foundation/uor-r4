#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
p=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-uniqueoperands
cd "$r/readback-calibration"
jq -c '.[0:2]' "$p/results/unique.json" |
  jq -c -f "$r/analysis/paths.jq" > original.jsonl
jq -cs '.[0].passes[0].pre[-1].source += 1 | .[]' original.jsonl > altered.jsonl
for arm in original altered; do
  jq -cn --slurpfile base original.jsonl --slurpfile test "$arm.jsonl" -f "$r/analysis/path-load.jq" > "$arm.check"
done
jq -e '.disagreements.total==0 and .common_attempts>=2' original.check >/dev/null
jq -e '.disagreements.total==1 and .disagreements.example.raw==false and .disagreements.example.read==true' altered.check >/dev/null
# Idempotent self-comparison has no wins or losses and both phase totals agree with calibration above.
jq -s . unique.jsonl | jq -s -f "$r/analysis/summary.jq" |
  jq -e '.[0].results|map(.detail.bound)|map([.physical,.gain,.loss])==[[180,0,0],[234,0,0]]' >/dev/null
echo 'Prior packet self-comparison and one altered pre-release source verified.'
