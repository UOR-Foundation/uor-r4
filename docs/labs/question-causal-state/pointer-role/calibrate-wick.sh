#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?writer root}")
prior=$(realpath "${2:?sealed form-order run root}")
out="$writer/calibration"
d11=$(awk 'NR == 2 {print $2}' "$prior/capture/frozen-inputs.sha256")
new="$writer/target/release/role-writer"
old="$prior/writer/target/release/form-order"
input="$prior/capture/home-writer-input.json"
mkdir "$out"
cd "$out"
(cd "$prior/writer" && sha256sum -c source-and-binary.sha256) > prior-writer.check
(cd "$prior/results" && sha256sum -c raw.sha256) > prior-results.check
(cd "$prior/capture" && sha256sum -c CAPTURE.sha256) > prior-inputs.check
sha256sum "$new" "$old" "$d11" "$input" > inputs.sha256
date -u +%FT%T.%NZ > start.utc
for state in nothing home; do
  "$old" "$d11" "$state" native "$input" > "$state-prior.json" 2> "$state-prior.stderr"
  cmp "$state-prior.json" "$prior/results/native-$state.json"
  for arm in native block assistant; do
    "$new" "$d11" "$state" "$arm" "$input" > "$state-$arm.json" 2> "$state-$arm.stderr"
  done
  jq 'map(.baseline.passes[].form_order.event |= if . == null then . else del(
    .user_span, .assistant_sentence, .assistant_address, .assistant_back,
    .assistant_in_trained_family, .assistant_native_addressable
  ) | .rows[] |= del(.blocked_slots, .bound_slot) end)' "$state-native.json" > "$state-native-clean.json"
  cmp "$state-native-clean.json" "$state-prior.json"
  jq -en --slurpfile native "$state-native.json" --slurpfile block "$state-block.json" \
    --slurpfile assistant "$state-assistant.json" -f "$writer/verify-calibration.jq" > "$state-summary.json"
done
date -u +%FT%T.%NZ > end.utc
sha256sum inputs.sha256 ./*.check ./*.utc ./*.json ./*.stderr > calibration.sha256
sha256sum -c calibration.sha256
