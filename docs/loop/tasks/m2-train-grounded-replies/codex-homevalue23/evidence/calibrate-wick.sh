#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
p=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-homelive
mkdir -p "$r/readback-calibration"
cd "$r/readback-calibration"
jq -c --arg arm old --slurpfile refs "$p/capture/reference-with-history.json" --slurpfile inputs "$p/capture/home-writer-input.json" -f "$r/analysis/recount.jq" "$p/results/auth.json" > old.jsonl
jq -se '[length,(map(select(.passes[0].physical))|length),(map(select(.passes[-1].physical))|length),
  (map(select(.stop=="home" and .passes[-1].in_word and (.passes[-1].entered|not)))|length),
  (map(select(.stop=="home" and .passes[-1].copied))|length)] |
 if .==[576,504,504,72,216] then . else error("Wrong prior physical grade "+tostring) end' old.jsonl
