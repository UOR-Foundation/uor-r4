include "common";
include "events";

def arms: ["baseline","nothing","home"];
def prior_pass: del(.retry_policy,.unresolved_missed,.miss_events);
def prior_arm: .passes |= map(prior_pass);
def retry_projection($trace;$selected):
  {reply:$selected.reply,steps:$selected.steps,empty_read_retry:$selected.empty_read}
  == ($trace|{reply,steps,empty_read_retry});
def compare_arm($input;$old;$blanket;$selective;$name):
  ($blanket.passes[0].missed) as $missed |
  ($blanket.passes[0].unresolved_missed) as $unresolved |
  require(($blanket|prior_arm)==$old and
       $blanket.empty_read_retry==$missed and
       all($blanket.passes[];.retry_policy=="blanket") and
       $blanket.passes[0].discarded==$missed and
       ($blanket.passes|length)==(if $missed then 2 else 1 end) and
       retry_projection($blanket;$blanket.passes[-1]);
       "blanket replay differs \($name)") |
  require(($unresolved|type)=="boolean" and ($unresolved|not or $missed);
       "invalid unresolved state \($name)") |
  if $selective==null then .
  else
    require(($selective.passes[0]|del(.discarded,.retry_policy))==
            ($blanket.passes[0]|del(.discarded,.retry_policy)) and
          $selective.empty_read_retry==$unresolved and
          all($selective.passes[];.retry_policy=="selective") and
          $selective.passes[0].discarded==$unresolved and
          ($selective.passes|length)==(if $unresolved then 2 else 1 end) and
          retry_projection($selective;$selective.passes[-1]) and
          (if $unresolved then
             ($selective.passes[1]|del(.retry_policy))==($blanket.passes[1]|del(.retry_policy))
           else true end);
          "policy changed generation or selected the wrong pass \($name)")
  end |
  (reduce range(0;$blanket.passes|length) as $i (.;
     audit_events($input;$blanket.passes[$i];"\($name)/\($i)"))) |
  {missed:$missed,unresolved:$unresolved,blanket_retry:$blanket.empty_read_retry,
   selective_retry:$selective.empty_read_retry,blanket_reply:$blanket.reply,
   selective_reply:$selective.reply,earlier_reply:$blanket.passes[0].reply,
   first_pass:$blanket.passes[0],blanket_terminal:$blanket.passes[-1].terminal,
   selective_terminal:$selective.passes[-1].terminal};

only_document("dispatch";$dispatch) as $d |
only_document("prior";$prior) as $old |
only_document("blanket";$blanket) as $b |
(if ($selective|length)>0 then only_document("selective";$selective) else null end) as $s |
([$d.rows[].id]|sort) as $ids |
require(($d|keys)==["home_form","job_form","rows"] and $d.job_form==1223 and $d.home_form==1553
   and $ids==($ids|unique) and $ids==([$old[].id]|sort) and $ids==([$b[].id]|sort)
   and ($s==null or $ids==([$s[].id]|sort)); "dispatch or prediction identities differ") |
(INDEX($old[];.id)) as $o | (INDEX($b[];.id)) as $b |
(INDEX($s[]?;.id)) as $s |
[$d.rows[] as $r |
  $o[$r.id] as $old | $b[$r.id] as $b | $s[$r.id] as $s |
  require(($r|keys)==["id","job_entry_start","ordinary_reply","prompt","role"] and $r.role=="job"
         and $r.prompt==$old.prompt and $r.prompt==$b.prompt and ($s==null or $s.prompt==$r.prompt) and
         ($r.job_entry_start|is_u32) and $r.job_entry_start<($r.prompt|length);
         "prediction changed writer input \($r.id)") |
  {id:$r.id,arms:(reduce arms[] as $k ({}; .[$k]=
     compare_arm($r;$old[$k];$b[$k];$s[$k];"\($r.id)/\($k)")))}] |
{reached:length,rows:.}
