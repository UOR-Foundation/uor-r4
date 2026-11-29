#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
r=/mnt/plexpool/uor-r4-corpus/runs
intake=$r/private-4416-p4-source-entry.Ao7SOMQT
tokenizer=$r/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json
stage=$(mktemp -d "$r/codex-4416-role-occurrence.XXXXXXXX")
(cd "$intake" && sha256sum --strict --status -c members.sha256)
for source in codex-role-assertion-inventory.Ehjt53xb codex-role-assertion-expansion.3WdbwMRs; do
  d=$stage/$source
  mkdir "$d"
  (cd "$r/$source" && sha256sum --check --strict --status members.sha256)
  jq -ce '.[]|if (.messages|length)==1 and .messages[0].role=="user" then {case_id:.id,text:.messages[0].content} else error("non-user opening") end' "$r/$source/slice-v1/blind.json" > "$d/input.jsonl"
  "$intake/bin/p4-source-entry-intake" capture "$tokenizer" "$d/input.jsonl" "$d/proposals.jsonl" "$d/capture.json"
  (cd "$d" && sha256sum input.jsonl proposals.jsonl capture.json > proposal-seal.sha256)
  jq -en --arg packet "$source" --slurpfile proposals "$d/proposals.jsonl" --slurpfile truthfile "$r/$source/slice-v1/truth.json" -f "$here/occurrences.jq" > "$d/report.json"
done
jq -s 'add' "$stage"/*/report.json
