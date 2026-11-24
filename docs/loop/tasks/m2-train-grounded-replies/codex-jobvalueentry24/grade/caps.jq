include "physical";
include "guard";
include "job-guard";
include "successor";
include "value";

($refs[0].rows|INDEX(.id)) as $rows |
($old[0].rows|INDEX(.id)) as $opens |
($next[0].rows|INDEX(.id)) as $rivals |
packet(.;$refs[0].rows|map(.id);"finite cap samples") |
[.rows[] |
  . as $r | $rows[$r.id] as $w |
  successor_reference($w;$opens[$r.id];$rivals[$r.id]) as $ref |
  check_row($w;$r) |
  verify_retry($w;$r) |
  need(($r.passes|length)==1;"cap triggered inherited fallback "+$w.id) |
  $r.passes[0] as $p |
  verify_gate($w;$p;$w.pending;$donor[0].stop.suffix) |
  verify_job($w;$opens[$r.id];$p;"authenticated") |
  verify_successor($w;$ref;$p;"authenticated") |
  verify_value($w;$ref;$p;$arm) |
  value_slot($w) as $at |
  ($at+$w.sources[$arm].period-$w.sources[$arm].start) as $end |
  value_score($w;$opens[$r.id];$ref;$p) as $graded |
  need(
    if $w.pending=="stop" then
      $graded.original_address_exact and $p.job_value_entry_receipt==null
    else
      $p.terminal=="cap" and $p.exhaustion==null and
      ($p.steps|length)==$budget and ($graded.original_address_exact|not) and
      (if $boundary=="connector" then
        $budget==$at and $graded.value.eligible and $p.job_value_entry_receipt==null and
        $graded.value.entry.actual==null
       elif $boundary=="entry" then
        $budget==$at+1 and $graded.value.entry.selected and ($graded.value.job.physical|not) and
        $graded.value.second.actual==null and ($p.job_value_entry_receipt.lookups|length)==1
       elif $boundary=="second" then
        $budget==$at+2 and $graded.value.second[("original_"+$arm)] and $graded.value.period.actual==null and
        ($p.job_value_entry_receipt.lookups|length)==2
       elif $boundary=="before_period" then
        $budget==$end and $graded.value.period.actual==null and ($p.steps[-1].release_armed|not)
       elif $boundary=="period" then
        $budget==$end+1 and $graded.value.period.released and
        $graded.value.post_period.terminal=="cap" and ($graded.value.post_period.native|not)
       else
        $budget==$end+2 and $graded.value.period.released and $graded.value.post_period.native and
        $graded.value.post_period.actual!=null
       end)
    end;
    "incorrect physical cap witness at "+$arm+" "+$boundary+" "+$w.id) |
  {id:$r.id,pending:$w.pending,terminal:$p.terminal,steps:($p.steps|length),
   last:$p.reply[-1],lookups:($p.job_value_entry_receipt.lookups|length),entry:$graded.value.status,
   release:$graded.value.period.released,post_period:($graded.value.post_period|{terminal,actual,native})}] |
{arm:$arm,boundary:$boundary,budget:$budget,rows:.}
