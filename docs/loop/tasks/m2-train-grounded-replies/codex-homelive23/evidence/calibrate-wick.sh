#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
p=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-releasesucc
cd "$r/readback-calibration"
jq -c --slurpfile refs "$p/capture/reference-final.json" '($refs[0]|map(select(.gold!=null))|INDEX(.id)) as $g | map(select($g[.id]!=null))' "$p/results/handoff.json" |
  jq -c --arg arm baseline --slurpfile refs "$p/capture/reference-with-history.json" --slurpfile inputs "$p/capture/home-writer-input.json" -f "$r/analysis/recount.jq" > old.jsonl
jq -se '[length,(map(select(.passes[-1].physical))|length),(map(select(.passes[0].physical))|length),
  (map(select(.passes[-1].wrong[1:]==[1,617] and .passes[-1].opened and (.passes[-1].entered|not)))|length)] |
  if .==[608,372,336,76] then . else error("old source calibration "+tostring) end' old.jsonl
