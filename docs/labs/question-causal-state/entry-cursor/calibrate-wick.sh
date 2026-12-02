#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?candidate writer root}")
prior=$(realpath "${2:?sealed #4166 run root}")
lab="$writer/source/docs/labs/question-causal-state/entry-cursor"
new="$writer/target/release/entry-cursor-writer"
input="$prior/capture/home-writer-input.json"
reference="$prior/capture/reference-final.json"
artifact=$(awk 'NR == 3 {print $2}' "$prior/results/inputs.sha256")
off_role=$(awk 'NR == 4 {print $2}' "$prior/writer/calibration/inputs.sha256")
mkdir "$writer/calibration"
cd "$writer/calibration"
(cd "$prior/results" && sha256sum -c raw.sha256 && sha256sum -c inputs.sha256) > prior-results.check
(cd "$prior/writer/calibration" && sha256sum -c calibration.sha256 && sha256sum -c inputs.sha256) > prior-calibration.check
(cd "$prior/capture" && sha256sum -c --quiet CAPTURE.sha256) > prior-capture.check
sha256sum "$new" "$artifact" "$input" "$off_role" "$reference" > inputs.sha256

for state in nothing home; do
  for mode in baseline direct; do
    "$new" "$artifact" "$state" "$mode" "$input" > "$mode-$state.json" 2> "$mode-$state.stderr"
    "$new" "$artifact" "$state" "$mode" "$off_role" > "off-$mode-$state.json" 2> "off-$mode-$state.stderr"
    cmp "off-$mode-$state.json" "$prior/writer/calibration/off-both-$state.json"
  done
  cmp "baseline-$state.json" "$prior/results/both-$state.json"
  printf '%s\n' 'baseline and both off-role controls are byte-identical to #4166' > "parity-$state.check"
  jq -e --slurpfile direct "direct-$state.json" --slurpfile input "$input" \
    --slurpfile reference "$reference" -f "$lab/verify-calibration.jq" "baseline-$state.json" \
    > "$state-summary.json"
done
sha256sum inputs.sha256 ./*.check ./*.json ./*.stderr > calibration.sha256
sha256sum -c calibration.sha256
