#!/usr/bin/env bash
set -euo pipefail

writer="$(realpath "$1")"
prior="$(realpath "$2")"
d11="$(realpath "$3")"
package="$writer/source/docs/labs/question-causal-state/post-job-key-swap"
new="$writer/target/release/post-job-key-swap"
frozen="$prior/trace/target/release/post-job-trace"
input="$prior/capture/home-writer-input.json"
out="$writer/calibration"
mkdir "$out"
cd "$out"
sha256sum "$new" "$frozen" "$d11" "$input" > inputs.sha256
date -u +%FT%T.%NZ > start.utc

for state in nothing home; do
  "$frozen" "$d11" "$state" both "$input" > "$state-frozen.json"
  cmp "$state-frozen.json" "$prior/results/traced-$state.json"
  jq -S . "$state-frozen.json" > "$state-frozen-normalized.json"
  for mode in native same swap; do
    prefix="$state-$mode"
    "$new" "$d11" "$state" "$mode" "$input" > "$prefix.json"
    jq -e --arg mode "$mode" -f "$package/verify-key-trace.jq" "$prefix.json" >/dev/null
    jq -S 'map(.baseline.passes[] |= if has("post_job") then del(.post_job.key_swap) else . end)' \
      "$prefix.json" > "$prefix-stripped.json"
    if [[ "$mode" != swap ]]; then
      cmp "$prefix-stripped.json" "$state-frozen-normalized.json"
    fi
    jq -c '
      {rows:length, passes:([.[].baseline.passes[]] | length),
       post_job: ([.[].baseline.passes[] | (.post_job.key_swap.status // "unreached")] |
         group_by(.) | map({status:.[0], count:length})),
       keys: ([.[].baseline.passes[].post_job.key_swap | select(.status == "known")
         | {native_key,effective_key,applied}] | group_by(.) |
         map(.[0] + {count:length}))}' "$prefix.json" > "$prefix-summary.json"
  done
done
date -u +%FT%T.%NZ > end.utc
sha256sum inputs.sha256 {start,end}.utc ./*.json > calibration.sha256
sha256sum -c calibration.sha256
