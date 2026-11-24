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
  "$old/results/clean-extra.json" "$artifact" "$abstain" > inputs.sha256
jq --slurpfile refs "$old/capture/conditions.json" --slurpfile gold "$old/capture/reference-with-history.json" '
  ($refs[0]|INDEX(.id)) as $r | ($gold[0]|INDEX(.id)) as $g |
  map(.id as $id | {id:$id, pair:$r[$id].terminal_pair, stop:$r[$id].terminal_action,
      owed:$g[$id].owed,gated:(.baseline.passes[0].period_evidence!=null)}) |
  group_by(.pair) | group_by([.[0].owed,.[0].gated]) | map(sort_by(.[0].pair) | first[])' \
  "$old/results/clean-extra.json" > design.json
jq --slurpfile chosen design.json '.rows |= map(select(.id as $id | any($chosen[0][];.id==$id)))' \
    "$old/capture/blind-writer-input.json" > blind.json
run() {
    local exe=$1 mode=$2 packet=$3 label=$4
    "$exe" "$artifact" "$mode" both "$packet" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
exe="$writer/target/release/direct-retry-writer"
run "$prior/target/release/direct-retry-writer" exhaust-clean blind.json predecessor
for arm in clean swap check swap-check; do
    case "$arm" in clean) mode=exhaust-clean ;; *) mode=terminal-$arm ;; esac
    run "$exe" "$mode" blind.json "$arm"
    run "$exe" "$mode" blind.json "$arm-replay"
    cmp "$arm.json" "$arm-replay.json"
    run "$exe" "$mode" "$abstain" "abstain-$arm"
    cmp abstain-clean.json "abstain-$arm.json"
done
cmp clean.json predecessor.json
jq -c --slurpfile cases design.json 'map(select(.id as $id|any($cases[0][];.id==$id)))' "$old/results/clean-extra.json" > old.compact.json
jq -c . clean.json | cmp - old.compact.json
jq -e 'length==1 and .[0].baseline.passes==[] and .[0].home_locator.admitted_start==null' abstain-clean.json > abstain.check
jq -es --slurpfile design design.json --slurpfile gold "$old/capture/reference-with-history.json" \
    --slurpfile refs "$old/capture/source-spans.json" -f "$recipe/check-writer.jq" \
    clean.json swap.json check.json swap-check.json > cases.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
