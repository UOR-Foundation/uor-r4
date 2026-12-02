#!/usr/bin/env bash
set -euo pipefail

run=${1:?Wick run root required}
audit="$run/audit"
capture="$run/capture"
strict=$(sed -n '4s/^.*  //p' "$audit/dispatch-inputs.sha256")
arms=(prior-handoff-key handoff-key relation-veto relation-source relation-wrong)

(cd "$audit" && sha256sum --strict -c FIT.sha256 dispatch-inputs.sha256) > "$audit/postrun-fit.check"
(cd "$run/results" && sha256sum --strict -c inputs.sha256 raw.sha256) > "$audit/postrun-raw.check"
cmp "$run/results/prior-handoff-key.json" "$run/results/handoff-key.json"
mkdir "$audit/scored"
for arm in "${arms[@]}"; do
  jq -ecf "$audit/score.jq" --arg mode "${arm#prior-}" --slurpfile strict "$strict" \
    --slurpfile references "$capture/reference-final.json" --slurpfile spans "$capture/source-spans.json" \
    "$run/results/$arm.json" > "$audit/scored/$arm.json"
done
cd "$audit"
cmp scored/prior-handoff-key.json scored/handoff-key.json
jq -esf summary.jq scored/{handoff-key,relation-veto,relation-source,relation-wrong}.json > arm-summary.json
jq -esf compare-arms.jq scored/{handoff-key,relation-veto,relation-source,relation-wrong}.json > arm-parity.json
jq -esf compare-primary.jq "$run/grade/paired.json" scored/{handoff-key,relation-veto,relation-source,relation-wrong}.json > primary-parity.json
sha256sum postrun-fit.check postrun-raw.check scored/*.json arm-summary.json arm-parity.json primary-parity.json > READBACK.sha256
sha256sum --strict -c READBACK.sha256
