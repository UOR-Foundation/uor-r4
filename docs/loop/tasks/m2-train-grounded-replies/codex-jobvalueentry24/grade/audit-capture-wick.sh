#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run root}")
out=$(realpath -m "${2:?new capture-audit directory}")
g="$r/grade"
c="$r/capture"
p="$c/primary"
mkdir "$out"
(cd "$r/shared" && sha256sum --strict -c inherited.sha256) > "$out/shared.check"
(cd "$c" && sha256sum --strict -c DESIGN.sha256 frozen-inputs.sha256 script-files.sha256) > "$out/design.check"
(cd "$p" && sha256sum --strict -c CAPTURE.sha256 packets.sha256 raw.sha256) > "$out/capture.check"
(cd "$c/replay-stock" && sha256sum --strict -c "$p/packets.sha256" "$p/raw.sha256") > "$out/stock-reload.check"
cmp "$p/reference.json" "$c/replay-stock/reference.json"
cmp "$p/value-reference.json" "$c/replay-stock/value-reference.json"
cmp "$p/stock-transcripts.jsonl" "$c/replay-stock/stock-transcripts.jsonl"
awk '$2 ~ /\/tokenizer.json$/ {print $1 "  tokenizer.json"}' "$c/frozen-inputs.sha256" |
  (cd "$r/shared" && sha256sum --strict -c -) > "$out/tokenizer.check"
test "$(date -d "$(cat "$c/design-seal.utc")" +%s)" -le "$(date -d "$(cat "$p/capture-start.utc")" +%s)"
test "$(date -d "$(cat "$p/capture-start.utc")" +%s)" -le "$(date -d "$(cat "$p/capture-end.utc")" +%s)"
jq -e -L "$g" -L "$g/inherited" --argjson budget 48 --argjson vocab '[]' \
  --slurpfile blind "$p/blind.json" --slurpfile spans "$p/spans.json" --slurpfile first "$p/first-home.json" \
  --slurpfile pending "$p/pending.json" --slurpfile rival "$p/rival.json" --slurpfile opener "$p/opener-reference.json" \
  --slurpfile next "$p/successor-rival.json" --slurpfile meta "$p/successor-reference.json" \
  --slurpfile value "$p/value-reference.json" -f "$g/check-references.jq" "$p/reference.json" > "$out/references.json"
jq -e '.pairs==32 and .rows==64 and .facts==8 and .families==4 and .distinct_color_codes==8 and (.length_combinations|length)>1 and .unequal_length_rows>0' "$out/references.json" > "$out/planned.check"
jq -e '.distinct_job_home_values==16 and .values_prior_hits==0 and .values_training_hits==0 and
  .shared_ids==[] and .full_second_turns==64 and .full_second_turn_archive_hits==0 and .full_second_turn_train_hits==0' \
  "$p/novelty.json" > "$out/novelty.check"
jq -en --slurpfile ref "$p/reference.json" --slurpfile transcripts "$p/stock-transcripts.jsonl" '
  ($transcripts|INDEX(.id)) as $t |
  ($ref[0].rows|length)==($transcripts|length) and
  all($ref[0].rows[]; . as $row |
    $t[$row.id] as $saved |
    $saved.pending==$row.pending and $saved.exit==$row.stock_exit and
    $saved.turns[0].stop==$row.first_stop and
    (if $row.reached then
       $saved.turns[1].stop==$row.stock_stop and
       $saved.turns[1].user==($row.context+" "+$row.instruction+" "+$row.question)
     else true end))
' > "$out/transcripts.check"
(cd "$out" && sha256sum ./*.check references.json > CAPTURE-AUDIT.sha256)
