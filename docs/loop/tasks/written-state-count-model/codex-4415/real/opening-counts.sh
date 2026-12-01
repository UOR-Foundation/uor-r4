#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
r=/mnt/plexpool/uor-r4-corpus/runs
run=$r/codex-4415-frequency-train-run-7aJzoAff
truth=$r/codex-4414-p4-ordinary.AAONqtrM/packet-v1/truth/truth.jsonl
printf '%s  %s\n' '965deb1bf771bb55cafc5684d9797771585844b7ae8645c3130017f6f3a8871a' "$run/members.sha256" '10a6fa2695b36ee59656e47a55c5223969c0d079b729c5c4ef78dd24fa9b0453' "$truth" | sha256sum --strict --status -c -
(cd "$run" && sha256sum --strict --status -c members.sha256)
od -An -v -tu2 --endian=little -j40 -N512 "$run/frequency.bin" |
  jq -Rsc '[scan("[0-9]+")|tonumber]' |
  jq -en --slurpfile words /dev/stdin --slurpfile fit "$run/fit.json" --slurpfile truth "$truth" --slurpfile device "$run/gpu-generations.jsonl" -f "$here/opening-counts.jq"
