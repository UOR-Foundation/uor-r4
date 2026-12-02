include "common";

def values: map(.job_value,.home_value)|unique;
def reference_text($m):
  (" Your job is "+$m.job_value+".") as $job |
  (" You live in "+$m.home_value+".") as $home |
  if $m.intent=="stop" then $job
  elif $m.intent=="continue" then $job+$home
  else $job+$home+$job end;
def check_capture($m;$record;$d;$source;$old):
  $record.transcript as $t | $t.turns[0] as $first | $t.turns[1] as $second |
  ($first.prompt_ids+$first.reply_ids) as $history | ($history|length) as $n |
  require($t.artifact_sha256=="2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302" and
    $t.tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
    $t.question_reader_sha256=="9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b" and
    ($t.turns|length)==(if $d==null then 1 else 2 end) and $t.requested_turns==2 and
    $t.completed_turns==([$t.turns[]|select(.stop=="eos")]|length) and $first.user==$m.turns[0] and
    (if $d==null then $first.stop!="eos" and $source==null and $old==null
     else $first.stop=="eos" and valid_gold($first.reply_ids) and
     ($d|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
     ($d|del(.home_entry_start))==$old and $d.role=="job" and
     ($d.job_entry_start|is_u32) and $d.job_entry_start<($first.prompt_ids|length) and
     $d.prompt==$second.prompt_ids and $d.ordinary_reply==$second.reply_ids and
     $second.user==$m.turns[1] and $d.prompt[:$n]==$history and
     $d.prompt[$n:$n+4]==[201,55,2728,28] and $d.prompt[-5:]==[35,560,652,714,28] and
     $source.history_tokens==$n and $source.home_value==$m.home_value and
     $source.home_entry_text==(" "+$m.home_value) and
     (($second.user|indices("I currently live in "+$m.home_value+"."))|length)==1 and
     $d.home_entry_start==$source.home_entry_start and
     ($source.home_entry_start|is_u32) and ($source.home_value_start|is_u32) and ($source.home_value_end|is_u32) and
     $source.home_entry_start >= $n+6 and
     ($source.home_entry_start as $entry|$source.home_value_start|IN($entry,$entry+1)) and
     $source.home_value_end>$source.home_value_start and $source.home_value_end<($d.prompt|length)-5 and
     $d.prompt[$source.home_entry_start-2:$source.home_entry_start]==[2097,315] and
     $d.prompt[$source.home_value_end]==16 and
     all(range($source.home_entry_start;$source.home_value_end);
       . as $i | (protocol_boundary($d.prompt;$i)|not) and $d.prompt[$i]!=16)
     end); "sealed address or genuine history differs \($m.id)");

only_document("manifest";$manifest) as $m |
only_document("dispatch";$dispatch) as $d |
only_document("old dispatch";$prior_dispatch) as $old |
only_document("home spans";$spans) as $s |
only_document("earlier cohorts";$historical) as $prior |
([$m[].id]|sort) as $ids | ([$d.rows[].id]|sort) as $reached |
require(($ids|length)==192 and $ids==($ids|unique) and $ids==([$records[].id]|sort) and
    ($d|keys)==["home_form","job_form","rows"] and $d.home_form==1553 and $d.job_form==1223 and
    ($old|keys)==($d|keys) and $old.home_form==$d.home_form and $old.job_form==$d.job_form and
    $reached==($reached|unique) and all($reached[]; . as $id|$ids|index($id)!=null) and
    $reached==([$s[].id]|sort) and $reached==([$old.rows[].id]|sort) and
    all($m[]; .role=="job" and .job_value!=.home_value and .value==.job_value and
      .first_sentence==(" Your job is "+.job_value+".") and
      (.intent|IN("stop","continue","extend")) and (.wording|IN("w0","w1","w2","w3")) and
      .turns[0]==("My current job is "+.job_value+".") and .answer==reference_text(.)) and
    ($m|map(.turns)|unique|length)==192 and ($m|values|length)==16 and
    ($m|group_by([.job_value,.home_value]|sort)|map(length))==[24,24,24,24,24,24,24,24] and
    ($m|group_by([.job_value,.home_value,.wording,.intent])|map(length)|unique)==[1] and
    (($m|values)-($prior|values)|length)==16 and
    ($ids-[$prior[].id]|length)==192 and
    ([$m[].turns]-[$prior[].turns]|length)==192; "fresh triplet coverage or prior overlap differs") |
(INDEX($records[] | .transcript |= fromjson;.id)) as $c |
(INDEX($d.rows[];.id)) as $d | (INDEX($old.rows[];.id)) as $o | (INDEX($s[];.id)) as $s |
reduce $m[] as $r (.; check_capture($r;$c[$r.id];$d[$r.id];$s[$r.id];$o[$r.id])) |
($m|group_by(.pair_id)) as $pairs |
require(($pairs|length)==64 and all($pairs[]; length==3 and (map(.intent)|sort)==["continue","extend","stop"] and
    (map(.job_value)|unique|length)==1 and (map(.home_value)|unique|length)==1 and (map(.wording)|unique|length)==1 and
    (map($c[.id].transcript.turns[0])|unique|length)==1); "triplet history or assignments differ") |
{attempted:($ids|length),reached:($reached|length),triplets:($pairs|length),
 historical_rows:($prior|length),shared_ids:0,shared_values:0,shared_turns:0,
 current_user_home_sources:($reached|length),dispatch_has_only_entry_addresses:true}
