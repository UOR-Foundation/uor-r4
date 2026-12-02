#!/usr/bin/env bash
set -euo pipefail

writer="$(realpath "$1")"
prior="$(realpath "$2")"
d11="$(realpath "$3")"
package="$writer/source/docs/labs/question-causal-state/assistant-next"
new="$writer/target/release/assistant-next"
old="$prior/audit/fit-final/post-job-key-swap"
input="$prior/capture/home-writer-input.json"
out="$writer/calibration"
mkdir "$out"
cd "$out"
sha256sum "$new" "$old" "$d11" "$input" > inputs.sha256
date -u +%FT%T.%NZ > start.utc

for state in nothing home; do
  for mode in same swap; do
    "$old" "$d11" "$state" "$mode" "$input" > "$state-$mode.json"
    cmp "$state-$mode.json" "$prior/results/$mode-$state.json"
  done
  "$new" "$d11" "$state" native "$input" > "$state-native.json"
  "$new" "$d11" "$state" next "$input" > "$state-next.json"
  jq -e -S --slurpfile swap "$state-swap.json" '
    def passing:[0,0,1432256,33558528,0,0,0,1];
    def failing:[0,0,1432216,339111936,0,0,0,1];
    if length != ($swap[0]|length) or length != 128 then error("row count") else . end |
    to_entries | map(
      .key as $i | .value as $same |
      ($swap[0][$i]) as $other |
      if $same.id != $other.id or $same.prompt != $other.prompt then error("row mismatch") else . end |
      ([$same.baseline.passes[].post_job.key_swap | select(.status=="known") | .native_key] | unique) as $keys |
      if $keys == [passing] then $same
      elif $keys == [failing] then $other
      else error("ambiguous historical key")
      end
    ) | map(.baseline.passes[] |= if has("post_job") then .post_job.key_swap.mode = "passing" else . end)
  ' "$state-same.json" > "$state-expected.json"
  jq -S 'map(.baseline.passes[] |= del(.assistant_next))' "$state-native.json" > "$state-actual.json"
  cmp "$state-expected.json" "$state-actual.json"
  jq -en --slurpfile native "$state-native.json" --slurpfile next "$state-next.json"     -f "$package/verify-calibration.jq" > "$state-summary.json"
done

date -u +%FT%T.%NZ > end.utc
sha256sum inputs.sha256 {start,end}.utc ./*.json > calibration.sha256
sha256sum -c calibration.sha256
