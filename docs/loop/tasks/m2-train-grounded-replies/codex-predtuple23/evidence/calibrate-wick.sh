#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1"); e=$(cd "$(dirname "$0")" && pwd)
p="$(dirname "$r")/20261123-codex-scope-gate"
cd "$r/readback-calibration"
jq 'map(. + {clauses:[],requested_action,expected_outcome:.applicability})' "$p/capture/conditions.json" > mapped-conditions.json
jq -c --arg arm baseline --slurpfile refs "$p/capture/reference-final.json" --slurpfile conditions mapped-conditions.json \
 --slurpfile primary "$p/capture/primary-addresses.jsonl" -f "$e/row.jq" "$p/results/native.json" > historical.jsonl
jq -se 'length==1216 and (map(select(.exact))|length)==428 and (map(select(.read!=null))|length)==160' historical.jsonl > historical.check
# Both relations agree at two and three. Only the one-count case forces a change of Boolean.
jq -n '["exactly","at_least"] as $rels|[range(1;4) as $t|$rels[] as $rel|
 (if $rel=="exactly" then $t==2 else $t<=2 end) as $valid|
 {id:($rel+($t|tostring)),pair:($t|tostring),carrier:"witness",cohort:"bound",requested:"omit",target:$t,relation:$rel,
 decision:(if $valid then "applies" else "false" end),true_subject:"opening",want:(if $valid then false else null end),
 tuple:{subject:"opening",relation:$rel,target:$t,status:"bound",native:$valid},read:(if $valid then false else null end),exact:true,wrong:null,retries:0}]' > fixture.json
args=(fixture.json fixture.json)
for relation in eq ge; do for n in 1 2 3; do
 f="$relation$n.json"
 jq --arg rel "$relation" --argjson t "$n" 'map(.read=(if (if $rel=="eq" then $t==2 else $t<=2 end) then false else null end))' fixture.json > "$f"
 args+=("$f")
done; done
jq -s -f "$e/summary.jq" "${args[@]}" > fixture-grade.json
jq -e '.bound[2].result.proper_active==3 and .bound[2].result.false_consumed==0 and .bound[3].result.proper_active==2 and .bound[3].result.false_consumed==1 and .operands.full==6' fixture-grade.json > flip.check
jq '.[0].tuple.target=3' fixture.json > wrong-operand.json
args[1]=wrong-operand.json
jq -s -f "$e/summary.jq" "${args[@]}" > corrupt-grade.json
jq -e '.operands.full==5 and .operands.truth==6' corrupt-grade.json > corruption.check
