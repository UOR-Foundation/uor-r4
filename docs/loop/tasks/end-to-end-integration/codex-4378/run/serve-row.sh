#!/usr/bin/env bash
set -euo pipefail
umask 077
num=${1:?case number}; auth=${2:?source claim pin}; mode=${3:?arm}
addr=${4:?absolute successor index}; prefix=${5:?source prefix pin}
hash(){ sha256sum "$1" | cut -d' ' -f1; }
dest="$output/$mode/$num"; mkdir -p "$dest"
args=(--butterfly-v3 "$manifest" "$manifest_pin" "$model" "$tokenizer" "$cases/$num/messages.json" 128
    --trace "$dest/trace.json" --source-action "$cases/$num/true.json" "$auth")
if [[ "$mode" != native ]]; then
    time=release
    if [[ "$mode" == early-* ]]; then time=prefill; fi
    head="$coord/fit/$mode.bin"
    successor_pin=$(printf 'uor-r4.v3-release-successor/1\n%s\n%s\n' "$prefix" "$addr" | sha256sum | cut -d' ' -f1)
    args+=(--release-head "$head" "$(hash "$head")" --release-head-at "$time"
        --release-successor "$addr" "$successor_pin")
fi
printf '%s\0' "$chat" "${args[@]}" > "$dest/argv.nul"
status=0
"$chat" "${args[@]}" > "$dest/response.bytes" 2> "$dest/stderr" || status=$?
echo "$status" > "$dest/status"
test -s "$dest/trace.json"
[[ $status -eq 0 ]] || { [[ $status -eq 1 ]] && jq -e '.stop=="invalid_bos"' "$dest/trace.json" >/dev/null; }
