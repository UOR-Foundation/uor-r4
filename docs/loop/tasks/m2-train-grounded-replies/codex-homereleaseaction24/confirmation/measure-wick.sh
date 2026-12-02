#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?completed confirmation}")
out=$(realpath -m "${2:?new output directory}")
filters="$r/evidence"
test -s "$r/raw/end.utc"
(cd "$r/raw" && sha256sum --strict --quiet -c streams.sha256)
(cd "$r/grades" && sha256sum --strict --quiet -c candidate.sha256)
mkdir "$out"; cd "$out"
for group in fresh regress historical; do
    for arm in native previous wording correct swapped; do
        grade="$r/grades/$group-$arm"
        (cd "$grade" && sha256sum --strict --quiet -c grade.sha256 inputs.sha256)
        jq -ce --arg arm "$arm" --slurpfile raw "$r/raw/$group-$arm/rows.jsonl" \
           --slurpfile reference "$r/panel/frozen/$group/reference.json" -f "$filters/sites.jq" "$grade/rows.json" > "$group-$arm.jsonl"
    done
    jq -cs -f "$filters/counts.jq" "$group"-*.jsonl > "$group-counts.json"
    jq -cs -f "$filters/compare.jq" "$group"-*.jsonl > "$group-comparison.json"
done
for arm in native previous wording; do
    grade="$r/grades/abstain-$arm"
    (cd "$grade" && sha256sum --strict --quiet -c grade.sha256 inputs.sha256)
    jq -c . "$grade/summary.json" > "abstain-$arm-summary.json"
    jq -c . "$grade/rows.json" > "abstain-$arm-rows.json"
done
jq -e '(.pairs|length)==64 and all(.pairs[];(.arms|keys)==["correct","native","previous","swapped","wording"] and
  all(.arms[];(.members|length)==2 and (.members|map(.completion)|sort)==["continue","stop"]))' fresh-comparison.json > pairs.check
jq -en --slurpfile f fresh-counts.json --slurpfile g regress-counts.json --slurpfile h historical-counts.json '
  [$f[0],$g[0],$h[0]] as $groups | [128,16,4] as $sizes | if all(range(0;3); . as $i|
    ($groups[$i].overall|length)==5 and all($groups[$i].overall[];.issued==$sizes[$i]))
  then [$groups[].overall[].issued]|add else error("missing issued conversations") end' > scored-issued.txt
jq -cs -f "$filters/repeat-successor.jq" fresh-*.jsonl > repeat-successor.json
cp "$r/raw/streams.sha256" "$r/evidence/dispatch.sha256" .
sha256sum ./*.json ./*.jsonl ./*.txt ./*.check ./*.sha256 > measured.sha256
