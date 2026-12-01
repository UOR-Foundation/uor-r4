#!/usr/bin/env bash
# Report literal outputs only, from sealed ordinary-client captures.
set -euo pipefail
if [[ $# != 4 ]]; then echo "usage: $0 PACKET BASELINE ALIGNED EXCHANGED" >&2; exit 2; fi
here=$(cd "$(dirname "$0")" && pwd)
for dir in "$@"; do (cd "$dir"; sha256sum --strict --status -c members.sha256); done
both(){ cat "$1/fresh$2.jsonl" "$1/retention$2.jsonl"; }
jq -n --slurpfile fresh_gold "$1/fresh-grade.jsonl" --slurpfile retention_gold "$1/retention-grade.jsonl" \
  --slurpfile messages <(both "$1" -input) --slurpfile old <(both "$2" "") --slurpfile fit <(both "$3" "") \
  --slurpfile control <(both "$4" "") -f "$here/transcripts.jq"
