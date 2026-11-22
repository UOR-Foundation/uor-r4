def other($role): if $role=="job" then "home" else "job" end;
def primary_arm:
  if .=="source-finish" then "baseline"
  elif .=="first-role" then "inferred"
  else ltrimstr("first-") end;
def wrong_ids:
  if .==null then null else [.offset,.expected,.actual] end;
def physical($receipt;$asked):
  $receipt.role==$asked and $receipt.physical==true;
def source_pair($a;$b):
  ($b.authenticated|not) or [$a.entry.source,$a.period.source]==[$b.entry,$b.period];

def require_rows($published):
  if ($published|length)==288 and length==2016 and (map([.id,.arm])|unique|length)==2016 then .
  else error("readback rows or arm census") end;
($primary[0]|INDEX(.id)) as $published |
require_rows($published) |
[
  .[] as $independent |
  ($independent.arm|primary_arm) as $key |
  $published[$independent.id] as $primary_row |
  $primary_row.arms[$key] as $phases |
  if $phases==null or ($phases|length)!=($independent.passes|length)
    or [$primary_row.stratum,$primary_row.order,$primary_row.pair]!=
       [$independent.stratum,$independent.order,$independent.order_pair]
  then error("grader case or phase mismatch for "+$independent.id+" "+$key)
  else
    range(0;($phases|length)) as $n |
    $independent.passes[$n] as $mine |
    $phases[$n] as $primary |
    (physical($mine.receipt[0];$independent.desired)) as $first |
    (physical($mine.receipt[1];other($independent.desired))) as $second |
    if [$mine.exact,($mine.wrong|wrong_ids),$mine.wrong_step,$mine.terminal,$mine.reply,$first,$second]==
       [$primary.exact,$primary.wrong,$primary.wrong_step,$primary.terminal,$primary.reply,
        $primary.first.authenticated,$primary.second.authenticated] and
       source_pair($mine.receipt[0];$primary.first) and source_pair($mine.receipt[1];$primary.second)
    then {id:$independent.id,arm:$key,phase:$n,physical_first:$first,physical_second:$second}
    else error("reply, errors or physical source graders diverged on "+$independent.id+" "+$key) end
  end
] |
{case_arms:2016, phases:length, identical:true,
 authenticated_first:(map(select(.physical_first))|length),
 authenticated_second:(map(select(.physical_second))|length)}
