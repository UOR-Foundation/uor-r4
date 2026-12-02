#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
cd "$r/recount"
jq -s --slurpfile prompts "$r/capture/home-writer-input.json" --slurpfile pieces "$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json" --slurpfile pending "$r/capture/pending-addresses.jsonl" --slurpfile neutral "$r/capture/neutral-addresses.jsonl" \
  -f "$e/locator-identity.jq" native.json correct.json neutral.json > visible-locator-identity.json
jq -e '.rows>0 and .early==.late and .early+.late==.rows and .invalid==[]' visible-locator-identity.json
sha256sum visible-locator-identity.json > identity.sha256
