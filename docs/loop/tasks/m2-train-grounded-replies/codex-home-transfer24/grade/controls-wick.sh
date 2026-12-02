#!/usr/bin/env bash
set -euo pipefail
grade=$(cd "$(dirname "$0")" && pwd -P)
ref=$(realpath "${1:?frozen reference.json}")
raw=$(realpath "${2:?frozen raw directory}")
(cd "$raw" && sha256sum --strict --quiet -c raw.sha256)
jq -en --slurpfile refs "$ref" \
    --slurpfile prior_home "$raw/predecessor-home.json" --slurpfile prior_stop "$raw/predecessor-stop.json" \
    --slurpfile native "$raw/native.json" --slurpfile native_stop "$raw/native-stop.json" \
    --slurpfile entry "$raw/entry.json" --slurpfile entry_stop "$raw/entry-stop.json" \
    --slurpfile eos "$raw/eos.json" --slurpfile eos_stop "$raw/eos-stop.json" \
    --slurpfile both "$raw/both.json" --slurpfile both_stop "$raw/both-stop.json" \
    --slurpfile decoy "$raw/decoy.json" --slurpfile decoy_stop "$raw/decoy-stop.json" \
    -f "$grade/controls.jq"
