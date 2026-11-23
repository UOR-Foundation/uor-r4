#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1"); stage=$(mktemp -d "$r/trajectory.XXXXXX")
arms=(baseline unique correct wrong)
for arm in "${arms[@]}"; do
  # JSON strings escape tabs and newlines, so each row is three literal tab-delimited fields.
  jq -r '.[]|[.id, (.baseline.passes[-1].role_handoff.pending_action.reader_inference.consumption.consumed_bit|tojson),
     ([.baseline.passes[]|{steps,reply,terminal,discarded,unresolved_missed}]|tojson)]|join("\t")' \
    "$r/results/$arm.json" > "$stage/$arm.tsv"
done
(cd "$stage"; paste "${arms[@]/%/.tsv}") |
awk -F '\t' '{
 if (NF!=12) exit 1;
 for(i=1;i<=12;i+=3){
   if($i!=$1) exit 1;
   for(j=i+3;j<=12;j+=3) if($(i+1)==$(j+1)) {aligned++; if($(i+2)!=$(j+2)) bad++}
 }
} END {print "{\"rows\":" NR ",\"aligned\":" aligned+0 ",\"differences\":" bad+0 "}"}' > "$r/recount/trajectory.json"
jq -r '.cohort' "$r/recount/unique.jsonl" > "$stage/cohort"
(cd "$stage"; paste cohort baseline.tsv unique.tsv correct.tsv wrong.tsv) |
awk -F '\t' 'NF!=13 || $2!=$5 || $2!=$8 || $2!=$11 {exit 1}
 {k=$1; n[k]++; uc[k]+=($7==$10); ub[k]+=($7==$4); wb[k]+=($13==$4);
   same[k]+=($6==$9); wbit[k]+=($12==$3)}
 END {for(k in n) print k,n[k],uc[k]+0,ub[k]+0,wb[k]+0,same[k]+0,wbit[k]+0}' |
LC_ALL=C sort | jq -R -s 'split("\n")|map(select(length>0)|split(" ")|
 {cohort:.[0],n:(.[1]|tonumber),unique_eq_correct:(.[2]|tonumber),unique_eq_baseline:(.[3]|tonumber),
 wrong_eq_baseline:(.[4]|tonumber),unique_correct_same_bit:(.[5]|tonumber),wrong_baseline_same_bit:(.[6]|tonumber)})' \
 > "$r/recount/pair-trajectories.json"
