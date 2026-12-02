include "physical";
include "guard";

include "successor";
($ref[0].rows|INDEX(.id)) as $refs |
def capped($p;$size): $p.terminal=="cap" and ($p.reply|length)==$size and $p.exhaustion==null and $p.discarded==false;
def no_successor($p): $p.job_successor_receipt==null and all($p.steps[];next_read|not);
[ [$before[0],"before-home"],[$home[0],"at-home"],[$opener[0],"at-opener"],[$job[0],"at-job"]][] as [$raw,$label] |
need(($raw.rows|length)==2;"missing cap pair") |
[$raw.rows[] | . as $x | $refs[$x.id] as $w | $x.passes[0] as $p |
  ($w.home_period+1) as $n |
  check_row($w;$x) |
  need(($x.passes|length)==1;"a valid cap must retain the first attempt") |
  need(
    if $label=="before-home" then
      capped($p;$n-1) and no_successor($p) and $p.post_home_receipt==null and
       $p.job_opener_receipt==null and ($p.steps[-1].release_armed|not)
    elif $label=="at-home" then
      capped($p;$n) and no_successor($p) and verified_home($w;$p) and
       $p.post_home_receipt==null and $p.job_opener_receipt==null
    elif $w.pending=="stop" then
      $p.terminal=="eos" and ($p.reply|length)==$n+1 and $p.reply[-1]==1 and
       ($p.post_home_receipt.ladder_read|authentic_eos_row) and no_successor($p)
    elif $label=="at-opener" then
      capped($p;$n+1) and $p.job_opener_receipt.status=="selected" and $p.steps[-1].raw[0]==11 and no_successor($p)
    else
      capped($p;$n+2) and $p.job_opener_receipt.status=="selected" and $p.job_successor_receipt.status=="selected" and
      $p.job_successor_receipt.connector_lookup==null and $p.steps[-1].raw[0]==12
    end;"cap, exhaustion or no-trigger confused at "+$label+" "+$w.id) |
  {id:$w.id,pending:$w.pending,terminal:$p.terminal,steps:($p.steps|length),last:$p.reply[-1],
   opener:$p.job_opener_receipt.status,successor:$p.job_successor_receipt.status}] |
{boundary:$label,rows:.}
