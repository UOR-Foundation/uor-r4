#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?diagnostic run root required}")
cd "$run/audit"
test ! -e READBACK.sha256
sha256sum --strict -c FIT.sha256 dispatch-inputs.sha256 inherited.sha256 > observed-postrun-fit.check
(cd "$run/results" && sha256sum --strict -c raw.sha256 inputs.sha256) > observed-postrun-raw.check
test -s strict-abstention-refusal.txt
modes=(pending-reader pending-scope pending-job-ref pending-scope-job pending-force-true pending-force-false slot-bind)
files=()
for mode in "${modes[@]}"; do
  files+=("scored/$mode.json")
done
jq -escf combine-observed-fallback.jq --slurpfile packet packet-checked.json "${files[@]}" > observed-joined.json
jq -ef summary.jq observed-joined.json > summary.json
jq -esf compare-primary.jq "$run/grade/paired.json" observed-joined.json > primary-parity.json
jq -e 'all(.[]; (.mismatches|length)==0)' primary-parity.json >/dev/null
jq '[.[].controls[]] | group_by(.arm) |
  map({arm:first.arm,phases:length,recognized:map(select(.bit!=null))|length,
       fallback:map(select(.bit==null))|length,
       slot_assumption_disagreed:map(select(.matches_old_assumption==false))|length,
       fallback_comparison:(map(select(.bit==null)|[.reference,.matches_reference,.matches_force_true,.matches_force_false,.legacy_bit])
         |group_by(.)|map({state:first,n:length}))})' observed-joined.json > fallback-summary.json
sha256sum "$run/grade/paired.json" > PRIMARY.sha256
sha256sum combine-observed-fallback.jq readback-observed-fallback-wick.sh strict-abstention-refusal.txt \
  chronology.check observed-postrun-fit.check observed-postrun-raw.check scored/*.json observed-joined.json \
  summary.json primary-parity.json fallback-summary.json PRIMARY.sha256 > READBACK.sha256
sha256sum --strict -c READBACK.sha256 PRIMARY.sha256
chmod a-w READBACK.sha256 PRIMARY.sha256 chronology.check summary.json primary-parity.json fallback-summary.json
