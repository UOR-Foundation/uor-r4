#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $(hostname -s) == wick ]] || { echo 'Wick is required' >&2; exit 1; }
script=$(dirname "$(realpath "$0")")
packet=/mnt/plexpool/uor-r4-corpus/runs/codex-4411-recurrent.zh5StPOb/train-v1
expected=e0981a016038053231a5818f27d6ac5c3b354c470d0435fe0e43041f30b6a9a1
[[ $(cat "$packet/SEALED") == "$expected  members.sha256" ]]
(cd "$packet"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c members.sha256)
jq -n --slurpfile census "$packet/census.json" --slurpfile truth "$packet/truth.json" \
    --slurpfile proj "$packet/projection.json" --slurpfile aligned "$packet/aligned.jsonl" \
    --slurpfile exchanged "$packet/exchanged.jsonl" --arg packet "$expected" -f "$script/census.jq"
