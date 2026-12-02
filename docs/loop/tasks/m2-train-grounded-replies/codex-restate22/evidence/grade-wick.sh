#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
a="$r/grade"
c="$r/capture"
mkdir "$a"
cd "$r/results"
sha256sum --strict --quiet -c inputs.sha256 raw.sha256
arms=(slot-bind pending-force-true pending-force-false)
for arm in "${arms[@]}"; do
  jq -ecf "$e/score.jq" --slurpfile refs "$c/reference-final.json" --slurpfile spans "$c/source-spans.json" "$arm.json" > "$a/$arm.json"
  jq -ecf "$e/prefix.jq" "$arm.json" > "$a/prefix-$arm.json"
done
cd "$a"
jq -escf "$e/join.jq" --slurpfile refs "$c/reference-final.json" "${arms[@]/%/.json}" > paired.json
for report in outcomes movement wording; do
  jq -ef "$e/$report.jq" paired.json > "$report.json"
done
jq -esf "$e/parity.jq" prefix-slot-bind.json prefix-pending-force-true.json prefix-pending-force-false.json > parity.json
jq -c '.[]|{id,order,owed,repeat_wording,terminal_action,ending,wording_group,repeat_pair,results:(.arms|with_entries(.value|=map({exact,exact_physical,first_two,branch_ok,wrong,terminal,bit:.pending.bit,gate:.pending.opportunity.index})))}' paired.json > rows.jsonl
sha256sum outcomes.json movement.json wording.json parity.json rows.jsonl > grade.sha256
jq -ef "$e/matched.jq" --slurpfile manifest "$c/manifest.json" paired.json > matched.json
sha256sum matched.json >> grade.sha256
jq -ef "$e/errors.jq" paired.json > errors.json
sha256sum errors.json >> grade.sha256
