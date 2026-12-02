#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1"); stage=$(mktemp -d "$r/trajectory.XXXXXX")
arms=(baseline owner supply both wrong owner_wrong)
for arm in "${arms[@]}"; do
  # JSON strings escape tabs and newlines, so each row is three literal tab-delimited fields.
  jq -r '.[]|[.id, (.baseline.passes[-1].role_handoff.pending_action.reader_inference.consumption.consumed_bit|tojson),
     ([.baseline.passes[]|{steps,reply,terminal,discarded,unresolved_missed}]|tojson)]|join("\t")' \
    "$r/results/$arm.json" > "$stage/$arm.tsv"
done
(cd "$stage"; paste "${arms[@]/%/.tsv}") |
awk -F '\t' '{
 if (NF!=18) exit 1;
 for(i=1;i<=18;i+=3){
   if($i!=$1) exit 1;
   for(j=i+3;j<=18;j+=3) if($(i+1)==$(j+1)) {aligned++; if($(i+2)!=$(j+2)) bad++}
 }
} END {print "{\"rows\":" NR ",\"aligned\":" aligned+0 ",\"differences\":" bad+0 "}"}' > "$r/recount/trajectory.json"
