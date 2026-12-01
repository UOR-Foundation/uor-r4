#!/usr/bin/env bash
set -euo pipefail
umask 077
grader=$(realpath "${1:?grader}")
out=${2:?fresh directory}
mkdir "$out"
cd "$out"
runs=/mnt/plexpool/uor-r4-corpus/runs
tok="$runs/20261128-codex-release-oracle.hw5FNXmg/inputs/tokenizer.json"
cases="$runs/20261128-codex-4374-panel.MYIRjSH0/cases"
old="$runs/20261128-codex-4374-run.otby5jOy/capture/zero"
"$grader" "$tok" "$cases" "$old" regression > positive.json
jq -e '.verified==16 and ([.rows[]|select(.exact)]|length)==8' positive.json >/dev/null
for flaw in wrong_source missing_trace duplicate_input wrong_eos wrong_state; do
    cp -r "$old" "$flaw"
    c="$cases"
    case "$flaw" in
        wrong_source) jq '.source_action.source_tokens_absolute[0] += 1' "$old/0001/trace.json" > "$flaw/0001/trace.json";;
        missing_trace) mv "$flaw/0002/trace.json" "$flaw/0002/missing-for-test.json";;
        duplicate_input) cp -r "$cases" duplicate-cases; c=duplicate-cases; jq -sc '.[1]=.[0]|.[]' "$cases/cases.jsonl" > "$c/cases.jsonl";;
        wrong_eos) jq '.emitted[-1]=16' "$old/0001/trace.json" > "$flaw/0001/trace.json";;
        wrong_state) jq -c 'if .pair_id==1 then .a.native.after.carry[0][0]+=1 else . end' "$old/cuda.jsonl" > "$flaw/cuda.jsonl";;
    esac
    if "$grader" "$tok" "$c" "$flaw" regression > "$flaw.grade" 2> "$flaw.stderr"; then exit 1; fi
    printf 'REFUSED %s\n' "$flaw"
done
