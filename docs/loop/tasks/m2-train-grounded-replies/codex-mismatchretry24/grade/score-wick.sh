#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?root}")
packet=$(realpath "${2:?paired packet}")
clean=$(realpath "${3:?prior clean}")
swap=$(realpath "${4:?prior transient}")
oracle=$(realpath "${5:?prior fallback}")
transient=$(realpath "${6:?transient on}")
raw=$(realpath "${7:?actual arm}")
arm=${8:?arm}
prefix=${9:?output prefix}
store=$(dirname "$root")
jq -ce --arg arm verified --slurpfile pieces "$store/20261122-codex-negator-action/audit/token-pieces.json" \
 --slurpfile raw "$raw" -f "$store/20261123-codex-homeseed/grade/score.jq" "$packet" > "$prefix.base.json"
jq -ce -L "$root/grade" --arg arm "$arm" --slurpfile clean "$clean" --slurpfile swap "$swap" --slurpfile oracle "$oracle" --slurpfile transient "$transient" \
 --slurpfile raw "$raw" --slurpfile scores "$prefix.base.json" -f "$root/grade/mismatch.jq" "$packet" > "$prefix.rows.json"
