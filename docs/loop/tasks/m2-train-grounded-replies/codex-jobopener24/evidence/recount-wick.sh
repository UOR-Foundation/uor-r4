#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
raw=$(realpath "${2:?raw results}")
out=$(realpath -m "${3:?new recount directory}")
c="$r/capture/primary"
mkdir "$out"
(cd "$r/shared" && sha256sum --strict --quiet -c inherited.sha256)
for arm in predecessor native authenticated wrong-address; do
  jq -ce --slurpfile tok "$r/shared/tokenizer.json" --slurpfile raw "$raw/$arm.json" \
    -f "$r/shared/independent.jq" "$c/reference.json" > "$out/$arm.json"
  jq -ce 'del(.rows)' "$out/$arm.json" > "$out/$arm.summary.json"
  jq -ce --slurpfile tok "$r/shared/tokenizer.json" --slurpfile ref "$c/reference.json" \
    --slurpfile rivals "$c/rival.json" --slurpfile raw "$raw/$arm.json" \
    -f "$r/analysis/trace.jq" "$out/$arm.json" > "$out/$arm.trace.json"
  jq -ce '{thirds,stops,examples:(.rows|map(select(.action=="job"))|group_by([.first.your.token,.first.job.token,
              .returned.your.token,.returned.job.token,.returned.job.action,.first_wrong.phase,.returned_wrong.phase])|
              map(sort_by(.id)|.[0]))}' \
    "$out/$arm.trace.json" > "$out/$arm.path.json"
  jq -ce --slurpfile ref "$c/reference.json" --slurpfile raw "$raw/$arm.json" \
    -f "$r/analysis/attempts.jq" "$out/$arm.trace.json" > "$out/$arm.attempts.json"
  if [[ $arm == authenticated || $arm == wrong-address ]]; then
    jq -ce --slurpfile previous "$out/native.json" -f "$r/shared/paired.jq" \
      "$out/$arm.json" > "$out/$arm.delta.json"
    jq -ce --slurpfile previous <(jq -c '.rows|=map(.returned=.first)' "$out/native.json") \
      -f "$r/shared/paired.jq" <(jq -c '.rows|=map(.returned=.first)' "$out/$arm.json") > "$out/$arm.first-delta.json"
  fi
done
cmp "$out/native.json" "$out/predecessor.json"
cmp <(jq -c 'del(.rows[].first.opener_receipt,.rows[].returned.opener_receipt)' "$out/native.trace.json") \
    <(jq -c 'del(.rows[].first.opener_receipt,.rows[].returned.opener_receipt)' "$out/predecessor.trace.json")
(cd "$out" && sha256sum *.json > recount.sha256 && sha256sum --strict --quiet -c recount.sha256)
