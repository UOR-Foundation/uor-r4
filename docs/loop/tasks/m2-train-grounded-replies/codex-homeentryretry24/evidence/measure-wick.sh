#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
out=$(realpath -m "${2:?new measurement directory}")
helpers=$(realpath "$(dirname "$0")")
codec=$(sed -n '3s/.*  //p' "$r/panel/frozen/fixed.sha256")
arms=(baseline entry opener both wrong_entry wrong_opener)
expected=1248
if [[ ${3:-} == independent ]]; then
    arms+=(conditional_opener conditional_both)
    expected=896
fi
test -s "$r/raw/end.utc"
(cd "$r/raw" && sha256sum --strict --quiet -c streams.sha256)
mkdir "$out"; cd "$out"
for group in fresh regress; do
    for arm in "${arms[@]}"; do
        jq -ce --arg arm "$arm" --slurpfile records "$r/raw/$group-$arm/rows.jsonl" --slurpfile codec "$codec" \
          -f "$helpers/boundaries.jq" "$r/panel/frozen/$group/reference.json" > "$group-$arm.jsonl"
        jq -ens --slurpfile got "$group-$arm.jsonl" --slurpfile scored "$r/grades/$group-$arm/rows.json" '
          ($scored[0]|INDEX(.id)) as $index |
          def eq($ob;$sc): $ob.token_exact==$sc.exact and $ob.steps==$sc.steps and
            $ob.wrong.offset==$sc.first_wrong.offset and $ob.wrong.expected==$sc.first_wrong.expected and $ob.wrong.actual==$sc.first_wrong.actual;
          if ($got|map(.id)|sort)==($index|keys|sort) and all($got[];
              . as $g|$index[.id].grade as $s | $g.exact==$s.returned.exact and
              $g.retried==$s.retry and $g.reached==$s.reached and eq($g.first;$s.first) and eq($g.returned;$s.returned))
          then ($got|length) else error("per-attempt score mismatch") end' > "$group-$arm.check"
    done
done
jq -es --argjson n "$expected" 'add|select(.==$n)' ./*.check > verified-records.txt
for group in fresh regress; do
    jq -cs --slurpfile old "$group-baseline.jsonl" -f "$helpers/summary.jq" "$group"-*.jsonl > "$group-summary.json"
    for arm in "${arms[@]}"; do
        jq -ce --arg arm "$arm" -f "$helpers/readout.jq" "$r/grades/$group-$arm/rows.json"
    done > "$group-cases.jsonl"
    jq -cs -f "$helpers/effects.jq" "$group-cases.jsonl" > "$group-effects.json"
done
sha256sum *.json *.jsonl *.check *.txt > measured.sha256
