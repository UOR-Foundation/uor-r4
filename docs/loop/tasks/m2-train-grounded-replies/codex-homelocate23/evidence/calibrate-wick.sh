#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
p=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-homevalue
mkdir -p "$r/readback-calibration"
cd "$r/readback-calibration"
score() {
  jq -c --arg arm supplied --slurpfile refs "$p/capture/reference-with-history.json" --slurpfile inputs "$1" -f "$r/analysis/recount.jq" "$2"
}
score "$p/capture/home-writer-input.json" "$p/results/auth.json" > old.jsonl
jq -se '[length,(map(select(.passes[0].physical))|length),(map(select(.passes[-1].physical))|length),(map(select(.retry))|length)]==[576,504,576,72]' old.jsonl
jq '.[0:1]' "$p/results/auth.json" > one.json
id=$(jq -r '.[0].id' one.json)
jq --arg id "$id" '.rows|=map(select(.id==$id) | .home_entry_start=.job_entry_start)' "$p/capture/home-writer-input.json" > bad-start.json
if score bad-start.json one.json > bad.out 2> bad.stderr; then exit 1; fi
rg -q 'independent value-address matching failed' bad.stderr
jq '.[0].baseline=null' one.json > empty.json
score "$p/capture/home-writer-input.json" empty.json |jq -se '.[0].admitted==false and .[0].passes==[] and .[0].retry==false'
