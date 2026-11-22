#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?candidate writer root}")
prior=$(realpath "${2:?sealed #4167 run root}")
lab="$writer/source/docs/labs/question-causal-state/direct-retry"
new="$writer/target/release/direct-retry-writer"
old="$prior/writer/calibration"
artifact=$(awk 'NR == 3 {print $2}' "$prior/results/inputs.sha256")
fresh="$prior/capture/home-writer-input.json"
fresh_ref="$prior/capture/reference-final.json"
history=$(awk 'NR == 3 {print $2}' "$old/inputs.sha256")
history_ref=$(awk 'NR == 5 {print $2}' "$old/inputs.sha256")
off_role=$(awk 'NR == 4 {print $2}' "$old/inputs.sha256")

mkdir "$writer/calibration"
cd "$writer/calibration"
(cd "$prior/results" && sha256sum -c raw.sha256 && sha256sum -c inputs.sha256) > prior-results.check
(cd "$old" && sha256sum -c calibration.sha256 && sha256sum -c inputs.sha256) > prior-calibration.check
(cd "$prior/capture" && sha256sum -c --quiet CAPTURE.sha256) > prior-capture.check
sha256sum "$new" "$artifact" "$fresh" "$fresh_ref" "$history" "$history_ref" "$off_role" > inputs.sha256
printf '%s\n' '[]' > off-reference.json

for state in nothing home; do
  for population in prior-fresh prior-calibration off-role; do
    case "$population" in
      prior-fresh)
        input=$fresh; reference=$fresh_ref; expected="$prior/results/direct-$state.json" ;;
      prior-calibration)
        input=$history; reference=$history_ref; expected="$old/direct-$state.json" ;;
      off-role)
        input=$off_role; reference=off-reference.json; expected="$old/off-direct-$state.json" ;;
    esac
    for arm in baseline form advance both; do
      file="$population-$state-$arm"
      "$new" "$artifact" "$state" "$arm" "$input" > "$file.json" 2> "$file.stderr"
      if [[ $arm == baseline ]]; then
        cmp "$file.json" "$expected"
        printf '%s\n' 'byte-identical to #4167 direct' > "$file.check"
      else
        jq -e --arg arm "$arm" --slurpfile before "$expected" --slurpfile input "$input" \
          --slurpfile reference "$reference" -f "$lab/verify-calibration.jq" "$file.json" \
          > "$file-check.json"
      fi
      printf '%s %s %s verified\n' "$population" "$state" "$arm"
    done
  done
done
sha256sum inputs.sha256 ./*.check ./*.json ./*.stderr > calibration.sha256
sha256sum -c --quiet calibration.sha256
