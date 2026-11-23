#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
a="$r/grade"
c="$r/capture"
mkdir "$a"
cd "$r/results"
sha256sum -c inputs.sha256 raw.sha256 > "$a/verified"
arms=(relation-veto pending-none pending-job pending-inferred)
for arm in "${arms[@]}"; do
 jq -ecf "$e/score.jq" --slurpfile refs "$c/reference-final.json" --slurpfile spans "$c/source-spans.json" "$arm.json" > "$a/$arm.json"
done
cd "$a"
jq -escf "$e/join.jq" "${arms[@]/%/.json}" > paired.json
jq -ef "$e/outcomes.jq" paired.json > outcomes.json
jq -ef "$e/movement.jq" paired.json > movement.json
jq -c '.[]|.arms|=with_entries(.value|=map({exact,exact_physical,wrong,terminal,discarded,first_two,branch_ok,physical_third_job:.third_job.physical,at_second:.second_release,bank:.terminal_lookup.index,bank_token:.terminal_lookup.winner}))' paired.json > rows.jsonl
jq -e 'group_by([.order,.owed,.terminal_action,.repeat_wording])|map(.[0]|.arms|=with_entries(.value|=map(del(.pending))))' paired.json > examples.json
sha256sum outcomes.json movement.json rows.jsonl examples.json > grade.sha256
jq -ef "$e/boundary.jq" paired.json > boundary.json
sha256sum boundary.json >> grade.sha256
jq -ef "$e/receipts.jq" paired.json > receipts.json
sha256sum receipts.json >> grade.sha256
jq -ef "$e/terminal.jq" paired.json > terminal.json
sha256sum terminal.json >> grade.sha256
for arm in "${arms[@]}"; do
 jq -ecf "$e/tapes.jq" "$r/results/$arm.json" > "tapes-$arm.json"
done
jq -esf "$e/parity.jq" tapes-relation-veto.json tapes-pending-none.json tapes-pending-job.json tapes-pending-inferred.json > parity.json
sha256sum parity.json >> grade.sha256
jq -ef "$e/inference.jq" paired.json > inference.json
sha256sum inference.json >> grade.sha256
