#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
capture=$runs/codex-4414-cold-CvUSmFz9
device=$runs/codex-4414-p4-run-K74RhyGS
truth=$runs/codex-4414-p4-ordinary.AAONqtrM/packet-v1/truth/truth.jsonl
printf '%s  %s\n' '10a6fa2695b36ee59656e47a55c5223969c0d079b729c5c4ef78dd24fa9b0453' "$truth" '4953fa142f035e2b9e65ed6939e988c48e4d74ca19dcf93058aae0d7a5ea7870' "$capture/members.sha256" 'ff00c9261e823182d67dd445f81739b4f7963de1ef834e667e18e9af44a53f3b' "$device/members.sha256" | sha256sum --strict --status -c -
(cd "$capture" && sha256sum --strict --status -c members.sha256)
(cd "$device" && sha256sum --strict --status -c members.sha256)
while IFS= read -r row; do
  id=$(jq -er '.id|select(test("^[0-9a-f]{24}$"))' <<<"$row")
  jq -c --argjson row "$row" --slurpfile raw "$capture/zero/$id.stdout.json" '
    [.rows[]|select(.arm=="zero" and .id==$row.id)] |
    if length!=1 or .[0].prefix_u16le_sha256 != .[0].greedy.prior_trace.prefix_sha256 then error("trace join") else
    $row + {trace:.[0].greedy.prior_trace,greedy:.[0].greedy.id,prompt_ids:$raw[0].prompt_ids} end
  ' "$device/pre-fit-probes.json"
done < "$truth" | jq -es -f "$here/localize.jq"
