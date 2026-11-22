#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?writer root}")
prior=$(realpath "${2:?sealed assistant-next run root}")
out="$writer/calibration"
package="$writer/source/docs/labs/question-causal-state/home-handoff"
d11=$(awk 'NR == 2 {print $2}' "$prior/capture/frozen-inputs.sha256")
new="$writer/target/release/home-handoff"
old="$prior/writer/target/release/assistant-next"
input="$prior/capture/home-writer-input.json"
mkdir "$out"
cd "$out"
(cd "$prior/writer" && sha256sum -c source-and-binary.sha256) > prior-writer.check
(cd "$prior/results" && sha256sum -c raw.sha256) > prior-results.check
(cd "$prior/capture" && sha256sum -c CAPTURE.sha256 && sha256sum -c GRADING-INPUTS.sha256) > prior-inputs.check
sha256sum "$new" "$old" "$d11" "$input" > inputs.sha256
date -u +%FT%T.%NZ > start.utc

for state in nothing home; do
  "$old" "$d11" "$state" next "$input" > "$state-prior.json" 2> "$state-prior.stderr"
  cmp "$state-prior.json" "$prior/results/next-$state.json"
  for arm in baseline handoff wrong; do
    "$new" "$d11" "$state" "$arm" "$input" > "$state-$arm.json" 2> "$state-$arm.stderr"
  done
  jq -S '.' "$state-prior.json" > "$state-prior-canonical.json"
  for arm in baseline wrong; do
    jq -S 'map(.baseline.passes[] |= del(.home_handoff))' "$state-$arm.json" > "$state-$arm-canonical.json"
    cmp "$state-prior-canonical.json" "$state-$arm-canonical.json"
  done
  jq -en --slurpfile base "$state-baseline.json" --slurpfile real "$state-handoff.json" \
    --slurpfile wrong "$state-wrong.json" -f "$package/verify-calibration.jq" > "$state-summary.json"
done

date -u +%FT%T.%NZ > end.utc
sha256sum inputs.sha256 ./*.check ./*.utc ./*.json ./*.stderr > calibration.sha256
sha256sum -c calibration.sha256
