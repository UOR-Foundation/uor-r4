#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
a="$r/grade"
c="$r/capture"
mkdir "$a"
cd "$r/results"
sha256sum --strict --quiet -c inputs.sha256 raw.sha256
arms=(slot-bind pending-reader pending-force-true pending-force-false)
for arm in "${arms[@]}"; do
 jq -ecf "$e/score.jq" --slurpfile refs "$c/reference-final.json" --slurpfile spans "$c/source-spans.json" "$arm.json" > "$a/$arm.json"
 jq -ecf "$e/prefix.jq" "$arm.json" > "$a/prefix-$arm.json"
done
cd "$a"
jq -escf "$e/join.jq" --slurpfile refs "$c/reference-final.json" "${arms[@]/%/.json}" > paired.json
for key in outcomes movement errors; do jq -ef "$e/$key.jq" paired.json > "$key.json"; done
jq -ef "$e/recognition.jq" --slurpfile manifest "$c/manifest.json" paired.json > recognition.json
jq -esf "$e/parity.jq" prefix-slot-bind.json prefix-pending-force-true.json prefix-pending-force-false.json > controls-parity.json
jq -esf "$e/reader-parity.jq" prefix-{slot-bind,pending-reader,pending-force-true,pending-force-false}.json > reader-parity.json
jq -c '.[]|{id,order,owed,repeat_wording,variant,variant_pair,terminal_action,ending,wording_group,repeat_pair,
 results:(.arms|with_entries(.value|=map({exact,exact_physical,first_two,branch_ok,wrong,terminal,old_bit:.pending.bit,reader_bit:.pending.reader_inference.bit}))) }' paired.json > rows.jsonl
sha256sum outcomes.json movement.json errors.json recognition.json controls-parity.json reader-parity.json rows.jsonl > grade.sha256
pieces="$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json"
if test -e "$r/results/pending-reader.start.utc"; then
 jq -ef "$e/evidence-spans.jq" --slurpfile pieces "$pieces" --slurpfile manifest "$c/manifest.json" "$r/results/pending-reader.json" > spans.json
 sha256sum spans.json >> grade.sha256
fi
