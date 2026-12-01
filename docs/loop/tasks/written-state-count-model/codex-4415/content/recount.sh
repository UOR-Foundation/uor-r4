#!/usr/bin/env bash
set -euo pipefail
# Detached, read-only scoring using sealed cold ordinary process output.
here=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
arms=(frozen zero geometry-441400 geometry-441401 ordered-441400 ordered-441401)
case "${1:-4414}" in
  4414)
    capture=$runs/codex-4414-cold-CvUSmFz9
    manifest=4953fa142f035e2b9e65ed6939e988c48e4d74ca19dcf93058aae0d7a5ea7870
    ;;
  4415)
    capture=$runs/codex-4415-cold-RGW3qKbx
    manifest=7bd91995d67fed029f9dd753bdf6e58d5d7204fb11d188411a0e9a59097c735f
    arms+=(frequency-additive frequency-count-first)
    ;;
  *) exit 2 ;;
esac
truth=$runs/codex-4414-p4-ordinary.AAONqtrM/packet-v1/truth/truth.jsonl
printf '%s  %s\n' '10a6fa2695b36ee59656e47a55c5223969c0d079b729c5c4ef78dd24fa9b0453' "$truth" "$manifest" "$capture/members.sha256" | sha256sum --strict --status -c -
(cd "$capture" && sha256sum --strict --status -c members.sha256)
for arm in "${arms[@]}"; do
  while IFS= read -r row; do
    id=$(jq -er '.id|select(test("^[0-9a-f]{24}$"))' <<<"$row")
    jq -c --argjson row "$row" ' $row + {generated_ids: .generated_ids} ' "$capture/$arm/$id.stdout.json"
  done < "$truth" | jq -es -f "$here/pairs.jq" | jq -c --arg arm "$arm" '. + {$arm}'
done | jq -s .
