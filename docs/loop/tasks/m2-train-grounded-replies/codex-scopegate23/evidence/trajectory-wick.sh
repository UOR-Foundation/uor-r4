#!/usr/bin/env bash
# On a given prompt and consumed bit, all paths into the fixed writer should be identical.
set -euo pipefail
r=$(realpath "$1")
stage=$(mktemp -d "$r/trajectory.XXXXXX")
for arm in baseline native allow block; do
  jq -cS '.[]|[.id,.baseline.passes[-1].role_handoff.pending_action.reader_inference.consumption.consumed_bit,
    [.baseline.passes[]|{steps,reply,terminal,discarded,unresolved_missed}]]' "$r/results/$arm.json" > "$stage/$arm.jsonl"
done
# Stream one four-arm prompt at a time; avoid loading all actor/source traces into memory.
paste "$stage/"{baseline,native,allow,block}.jsonl |
 jq -Rnc 'reduce inputs as $line ({rows:0,same_bit_pairs:0,differences:[]};
   ($line|split("\t")|map(fromjson)) as $x |
   if ($x|length)!=4 or ($x|map(.[0])|unique|length)!=1 then error("unaligned prompt") else . end |
   .rows+=1 |
   reduce (range(0;4) as $i|range($i+1;4) as $j|[$i,$j]) as $pair (.;
     $pair as [$i,$j]| if $x[$i][1]==$x[$j][1] then
       .same_bit_pairs+=1 | if $x[$i][2]!=$x[$j][2] then .differences+=[{id:$x[0][0],arms:$pair}] else . end
     else . end))' > "$r/recount/trajectory.json"
