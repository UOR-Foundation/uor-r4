#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
a="$r/grade"
c="$r/capture"
mkdir "$a"
cd "$r/results"
sha256sum -c inputs.sha256 raw.sha256 > "$a/verified"
arms=(first-stored role-eligible home-handoff role-handoff handoff-wrong handoff-home handoff-key handoff-bad-key)
for arm in "${arms[@]}"; do
 jq -ecf "$e/score.jq" --slurpfile gold "$c/reference-final.json" --slurpfile spans "$c/source-spans.json" \
   "$arm.json" > "$a/$arm.json"
done
cd "$a"
jq -escf "$e/join.jq" "${arms[@]/%/.json}" > paired.json
jq -ef "$e/outcomes.jq" paired.json > outcomes.json
jq -c '.[]|.arms|=with_entries(.value|=map(del(.receipt,.handoff,.steps,.reply,.first.actual_read,.second.actual_read,.third.actual_read)))' paired.json > rows.jsonl
sha256sum rows.jsonl outcomes.json > grade.sha256
jq -ef "$e/examples.jq" paired.json > examples.json
sha256sum examples.json >> grade.sha256
jq -ef "$e/comparison.jq" paired.json > comparison.json
sha256sum comparison.json >> grade.sha256
jq -ef "$e/handoff.jq" paired.json > handoff.json
sha256sum handoff.json >> grade.sha256
jq -ef "$e/progress.jq" --slurpfile gold "$c/reference-final.json" paired.json > progress.json
sha256sum progress.json >> grade.sha256
jq -ef "$e/keys.jq" paired.json > keys.json
sha256sum keys.json >> grade.sha256
