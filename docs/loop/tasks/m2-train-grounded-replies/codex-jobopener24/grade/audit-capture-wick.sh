#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed Wick root}")
out=$(realpath -m "${2:?new audit directory}")
g="$r/grade"
c="$r/capture"
p="$c/primary"
mkdir "$out"
(cd "$r/shared" && sha256sum --strict -c inherited.sha256) > "$out/shared.check"
(cd "$c" && sha256sum --strict -c DESIGN.sha256 frozen-inputs.sha256 script-files.sha256) > "$out/design.check"
(cd "$p" && sha256sum --strict -c CAPTURE.sha256 packets.sha256 raw.sha256) > "$out/capture.check"
(cd "$c/replay-stock" && sha256sum --strict -c "$p/packets.sha256" "$p/raw.sha256") > "$out/stock-reload.check"
cmp "$p/reference.json" "$c/replay-stock/reference.json"
awk '$2 ~ /\/tokenizer.json$/ {print $1 "  tokenizer.json"}' "$c/frozen-inputs.sha256" |   (cd "$r/shared" && sha256sum --strict -c -) > "$out/tokenizer.check"
test "$(date -d "$(cat "$c/design-seal.utc")" +%s)" -le "$(date -d "$(cat "$p/capture-start.utc")" +%s)"
test "$(date -d "$(cat "$p/capture-start.utc")" +%s)" -le "$(date -d "$(cat "$p/capture-end.utc")" +%s)"
jq -e -L "$g"   --slurpfile vocab <(jq '.model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries' "$r/shared/tokenizer.json")   --slurpfile blind "$p/blind.json" --slurpfile spans "$p/spans.json" --slurpfile first "$p/first-home.json"   --slurpfile pending "$p/pending.json" --slurpfile rival "$p/rival.json" --slurpfile opener "$p/opener-reference.json"   --slurpfile copy "$p/copy.json" -f "$g/references.jq" "$p/reference.json" > "$out/references.json"
jq -e '.pairs==32 and .reached==64 and .distinct_facts==8 and (.request_families|length)==4'   "$out/references.json" > "$out/planned.check"
jq -e '.distinct_job_home_values==16 and .values_prior_hits==0 and .values_training_hits==0 and
  .shared_ids==[] and .full_second_turns==64 and .full_second_turn_archive_hits==0 and .full_second_turn_train_hits==0'   "$p/novelty.json" > "$out/novelty.check"
jq -en --slurpfile ref "$p/reference.json" --slurpfile transcripts "$p/stock-transcripts.jsonl" '
  ($transcripts | INDEX(.id)) as $t |
  ($ref[0].rows|length)==($transcripts|length) and
  all($ref[0].rows[]; . as $row |
    ($t[.id]) as $saved |
    $saved.pending==.pending and $saved.exit==.stock_exit and $saved.turns[0].stop==.first_stop and
    $saved.turns[1].stop==.stock_stop and
    $saved.turns[1].user==(.context+" "+.instruction+" "+.question))
' > "$out/transcripts.check"
(cd "$out" && sha256sum ./*.check references.json > CAPTURE-AUDIT.sha256)
