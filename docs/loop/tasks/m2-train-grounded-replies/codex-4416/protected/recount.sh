#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=/mnt/plexpool/uor-r4-corpus/runs
roster=$root/20261127-codex-natural-reciprocal-repair/archive-result.6TbGOB4B/private-readback-repair/roster
intake=$root/private-4416-p4-source-entry.Ao7SOMQT
tokenizer=$root/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json
out=$(mktemp -d "$root/codex-4416-duplicate-controls.XXXXXXXX")
(cd "$intake" && sha256sum --strict --status -c members.sha256)
cd "$roster"
sha256sum --strict --status -c <<'SUM'
17048e57248b052e0e89deaa3d8d47d930e84fe9db938383be41b6d2c737a048  blind/protected/input.jsonl
724263720470d93b63c1f99d19f6d0f78d6c9bb809022ee69bff12adc9ce043d  protected.json
SUM
"$intake/bin/p4-source-entry-intake" capture "$tokenizer" blind/protected/input.jsonl "$out/proposals.jsonl" "$out/summary.json"
(cd "$out" && sha256sum proposals.jsonl summary.json > proposal-seal.sha256)
jq -en --slurpfile gold protected.json --slurpfile rows "$out/proposals.jsonl" -f "$here/check.jq" > "$out/report.json"
(cd "$out" && sha256sum report.json proposal-seal.sha256 > members.sha256 && cat report.json)
