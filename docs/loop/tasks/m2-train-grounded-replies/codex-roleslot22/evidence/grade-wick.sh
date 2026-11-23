#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
a="$r/grade"
c="$r/capture"
mkdir "$a"
cd "$r/results"
sha256sum -c inputs.sha256 raw.sha256 > "$a/verified"
arms=(pending-inferred slot-bind slot-job slot-home)
for arm in "${arms[@]}"; do
 jq -ecf "$e/score.jq" --slurpfile refs "$c/reference-final.json" --slurpfile spans "$c/source-spans.json" "$arm.json" > "$a/$arm.json"
done
cd "$a"
jq -escf "$e/join.jq" "${arms[@]/%/.json}" > paired.json
jq -ef "$e/outcomes.jq" paired.json > outcomes.json
jq -ef "$e/movement.jq" paired.json > movement.json
jq -c '.[]|del(.gold)|.arms|=with_entries(.value|=map({opening_role,opener_ok,exact,exact_physical,wrong,terminal,discarded,first_two,branch_ok,pending_bit:.pending.bit}))' paired.json > rows.jsonl
jq -e 'group_by([.wording,.order,.mention_first])|map(.[0]|{id,wording,order,mention_first,owed,terminal_action,gold,arms:(.arms|with_entries(select(.key!="job" and .key!="home") | .value|=map({opening,opening_winner,opener_ok,first_two,branch_ok,exact,wrong,wrong_step,reply})))})' paired.json > examples.json
sha256sum outcomes.json movement.json rows.jsonl examples.json > grade.sha256
for arm in "${arms[@]}"; do
 jq -ecf "$e/tapes.jq" "$r/results/$arm.json" > "tapes-$arm.json"
done
jq -esf "$e/parity.jq" tapes-pending-inferred.json tapes-slot-bind.json tapes-slot-job.json tapes-slot-home.json > parity.json
sha256sum parity.json >> grade.sha256
jq -ef "$e/residual.jq" paired.json > residual.json
sha256sum residual.json >> grade.sha256
jq -ef "$e/pairs.jq" paired.json > pairs.json
sha256sum pairs.json >> grade.sha256
jq -ef "$e/binding.jq" paired.json > binding.json
sha256sum binding.json >> grade.sha256
jq -ef "$e/example-pairs.jq" --slurpfile packet "$r/audit/packet-checked.json" paired.json > example-pairs.json
sha256sum example-pairs.json >> grade.sha256
