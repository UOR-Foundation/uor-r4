#!/usr/bin/env bash
# Exercise the complete offline entry point with deliberately absent attempts.
set -euo pipefail
r=$(realpath "${1:?run root}")
out=$(realpath -m "${2:?new fixture directory}")
p="$r/capture/primary"
mkdir "$out" "$out/raw"
jq -e '{rows:[.rows[]|{id,passes:[],reply:[],terminal:"abstained"}]}' "$p/blind.json" > "$out/raw/predecessor.json"
for arm in native stop home; do cp "$out/raw/predecessor.json" "$out/raw/$arm.json"; done
"$r/grade/score.sh" "$p" "$out/raw" "$out/scores" "$r/shared"
jq -e '
  .issued==64 and .reached==64 and .pairs==32 and
  all(.arms[];.all.attempts==0 and .all.first.issued==64 and .all.returned.issued==64 and
     .all.first.literal_exact==0 and .all.returned.original_address_exact==0 and
     .home.first.issued==32 and .stop.returned.issued==32) and
  all(.paired.first[];.issued==32 and .direction_correct==0 and .direction_reversed==0)
' "$out/scores/summary.json" > "$out/denominators.check"
(cd "$out" && sha256sum denominators.check scores/SCORES.sha256 > DENOMINATORS.sha256)
