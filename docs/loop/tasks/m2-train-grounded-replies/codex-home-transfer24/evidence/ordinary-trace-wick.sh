#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")"); r=$(realpath "${1:?root}"); results=$(realpath "${2:?ordinary results}"); out=$(realpath -m "${3:?fresh output}")
model="$r/ordinary/reader/build/target/release/uor-chat"
h="$r/ordinary/holdout"; p="$r/ordinary/panel"; mkdir "$out"
for section in roles regress long; do
  for mode in stock candidate; do
    args=(--question-reader-trace)
    if [[ $mode == candidate ]]; then args+=(--question-reader-pair-agreement); fi
    bash "$h/run-wick.sh" "$p" "$section" "$model" "$out/$section-$mode" "${args[@]}"
    jq -ef "$recipe/ordinary-trace.jq" --arg mode "$mode" --slurpfile records "$out/$section-$mode/rows.jsonl" \
      --slurpfile untraced "$results/$section-$mode/rows.jsonl" "$p/$section/reference.json" > "$out/$section.$mode.json"
  done
done
jq -n --slurpfile s "$out/long.stock.json" --slurpfile c "$out/long.candidate.json" --slurpfile cap "$r/capture/primary/reference.json" '
 ($c[0]|INDEX(.id)) as $candidate | ($cap[0].rows|INDEX(.id)) as $gold |
 [$s[0][]|. as $b|$candidate[.id] as $x|$gold[.id] as $g|
  {id,pair:$g.pair,action:$g.release_action,job:$g.sources.job.value,home:$g.sources.home.value,job_start:$g.sources.job.start,job_period:$g.sources.job.period,
  first:$b.first2,stock:$b.retained2,candidate:$x.retained2,by_original_connector:($x.retained2.address==$g.sources.job.start-1 and $x.retained2.token==435),
  entry:$x.retained3,next:$x.retained4,wrong:$x.retained_error,at_wrong:$x.at_error}]' > "$out/long.addresses.json"
(cd "$out" && sha256sum *.json > trace.sha256)
