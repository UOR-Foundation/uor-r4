#!/usr/bin/env bash
set -euo pipefail
umask 077
stage=$(dirname "$(realpath "$0")")
out=$(mktemp -d "$stage/host-plan.XXXXXXXX")
trap 'rm -rf -- "$out"' EXIT
host="$stage/target-host/release/kv-sequential-driver"
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
prefix=$(printf '\0\0\22\0\23\0' | sha256sum | cut -d' ' -f1)
ones=$(printf 'fixture' | sha256sum | cut -d' ' -f1)
jq -n '{schema:"uor-r4.4402-natural-prefixes/1",tokenizer_sha256:"a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
    rows:[range(12)|{id:.,prefix:[0,18,19]}]}' >"$out/projection.json"
jq -nc --arg prefix "$prefix" --arg digest "$ones" '
    range(12)|{id:.,prefix_u16le_sha256:$prefix,emitted:[1],stop:"eos",
    state_boundaries:[{tokens_seen:3,carry_i32le_sha256:$digest,shift_hist_i32le_sha256:$digest}]}' >"$out/ordinary.jsonl"
"$host" dry-plan "$out/projection.json" "$(sha "$out/projection.json")" "$out/ordinary.jsonl" "$(sha "$out/ordinary.jsonl")" |     jq -e '.device_execution==false and .rows==12 and .consumed==36'
jq -c 'if .id==2 then .state_boundaries[0].tokens_seen=4 else . end' "$out/ordinary.jsonl" >"$out/off-by-one.jsonl"
if "$host" dry-plan "$out/projection.json" "$(sha "$out/projection.json")" "$out/off-by-one.jsonl" "$(sha "$out/off-by-one.jsonl")"; then exit 1; fi
if "$host" device-playback; then exit 1; fi
