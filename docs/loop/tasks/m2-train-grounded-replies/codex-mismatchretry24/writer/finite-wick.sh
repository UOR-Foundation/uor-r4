#!/usr/bin/env bash
set -euo pipefail
writer=$(realpath "${1:?built writer root}")
prior=$(realpath "${2:?sealed preceding writer root}")
old=$(dirname "$prior")
recipe=$(realpath "$(dirname "$0")")
artifact=$(awk 'NR==2 {print $2}' "$old/capture/frozen-inputs.sha256")
abstain=$(awk '$2 ~ /\/abstain.json$/ {print $2}' "$prior/finite/inputs.sha256")
mkdir "$writer/finite"
cd "$writer/finite"
(cd "$writer" && sha256sum -c --quiet executables.sha256)
(cd "$old/capture" && sha256sum -c --quiet CAPTURE.sha256 frozen-inputs.sha256)
(cd "$old/results" && sha256sum -c --quiet raw.sha256)
(cd "$old/recount" && sha256sum -c --quiet recount.sha256)
sha256sum "$old"/capture/{blind-writer-input.json,conditions.json,reference-with-history.json,source-spans.json} \
  "$old/results/check.json" "$old/results/swap-check.json" "$artifact" "$abstain" > inputs.sha256
jq --slurpfile refs "$old/capture/conditions.json" --slurpfile gold "$old/capture/reference-with-history.json" '
  ($refs[0]|INDEX(.id)) as $r | ($gold[0]|INDEX(.id)) as $g |
  map(.id as $id | {id:$id, pair:$r[$id].terminal_pair, stop:$r[$id].terminal_action,
      owed:$g[$id].owed,gated:(.baseline.passes[0].period_evidence!=null)}) |
  group_by(.pair) | group_by([.[0].owed,.[0].gated]) | map(sort_by(.[0].pair) | first[])' \
  "$old/results/check.json" > design.json
jq --slurpfile chosen design.json '.rows |= map(select(.id as $id | any($chosen[0][];.id==$id)))' \
    "$old/capture/blind-writer-input.json" > blind.json
run() {
    local exe=$1 mode=$2 packet=$3 label=$4
    "$exe" "$artifact" "$mode" both "$packet" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
exe="$writer/target/release/direct-retry-writer"
prior_exe="$prior/target/release/direct-retry-writer"
run "$prior_exe" exhaust-wrong blind.json oracle
run "$prior_exe" cap21-exhaust blind.json cap-prior
for arm in clean-off transient-off persistent-off clean-on transient-on persistent-on cap-on exhaust-on; do
    case "$arm" in
        clean-off) mode=terminal-check; prev=check ;;
        transient-off) mode=terminal-swap-check; prev=swap-check ;;
        persistent-off) mode=mismatch-persistent-observe ;;
        clean-on) mode=mismatch-clean ;;
        transient-on) mode=mismatch-transient ;;
        persistent-on) mode=mismatch-persistent ;;
        cap-on) mode=mismatch-cap21 ;;
        exhaust-on) mode=mismatch-exhaust ;;
    esac
    run "$exe" "$mode" blind.json "$arm"
    run "$exe" "$mode" blind.json "$arm-replay"
    cmp "$arm.json" "$arm-replay.json"
    run "$exe" "$mode" "$abstain" "abstain-$arm"
    cmp abstain-clean-off.json "abstain-$arm.json"
    if [[ "$arm" == clean-off || "$arm" == transient-off ]]; then
        run "$prior_exe" "$mode" blind.json "predecessor-$arm"
        cmp "$arm.json" "predecessor-$arm.json"
        jq -c --slurpfile cases design.json 'map(select(.id as $id|any($cases[0][];.id==$id)))' "$old/results/$prev.json" > "historical-$arm.json"
        jq -c . "$arm.json" | cmp - "historical-$arm.json"
    fi
done
jq -e 'length==1 and .[0].baseline.passes==[] and .[0].home_locator.admitted_start==null' abstain-clean-off.json > abstain.check
jq -es --slurpfile design design.json --slurpfile gold "$old/capture/reference-with-history.json" -f "$recipe/check-writer.jq" \
    clean-off.json transient-off.json persistent-off.json clean-on.json transient-on.json persistent-on.json \
    cap-on.json cap-prior.json exhaust-on.json oracle.json > cases.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
