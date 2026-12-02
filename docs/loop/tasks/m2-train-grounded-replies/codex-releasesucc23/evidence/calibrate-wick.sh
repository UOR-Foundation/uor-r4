#!/usr/bin/env bash
set -eu -o pipefail
r=$(realpath "$1")
p=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-uniqueoperands
cd "$r/readback-calibration"
jq -c --arg arm unique --slurpfile refs "$p/capture/reference-final.json" --slurpfile conditions "$p/capture/conditions.json" --slurpfile primary "$p/capture/primary-addresses.jsonl" --slurpfile inputs "$p/capture/home-writer-input.json" -f "$r/analysis/row.jq" "$p/results/unique.json" > unique.jsonl
jq -se 'map(select(.cohort=="bound")) |
 [length,(map(select(.passes[0].physical))|length),(map(select(.passes[-1].physical))|length),(map(select(.passes[-1].crossing))|length),
 (map(select(.passes[-1].crossing and .passes[-1].read==true))|length),
 (map(select(.passes[-1].crossing and .passes[-1].applied==false and .passes[-1].read==null))|length)] |
 if .==[576,180,234,162,54,108] then . else error("prior physical calibration failed "+tostring) end' unique.jsonl
