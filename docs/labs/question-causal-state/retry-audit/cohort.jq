include "common";

def values: map(.job_value,.home_value)|unique;
def check_capture($m;$record;$dispatch):
  $record.transcript as $t | $t.turns[0] as $first | $t.turns[1] as $second |
  ($first.prompt_ids+$first.reply_ids) as $history |
  require($t.artifact_sha256=="2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302" and
    $t.tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
    $t.question_reader_sha256=="9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b" and
    ($t.turns|length)==(if $dispatch==null then 1 else 2 end) and $t.requested_turns==2 and
    $t.completed_turns==([$t.turns[]|select(.stop=="eos")]|length) and $first.user==$m.turns[0] and
    (if $dispatch==null then $first.stop!="eos"
     else $first.stop=="eos" and valid_gold($first.reply_ids) and
       $second.user==$m.turns[1] and $second.prompt_ids[:($history|length)]==$history and
       $second.prompt_ids==$dispatch.prompt and $second.reply_ids==$dispatch.ordinary_reply and
       ($dispatch|keys)==["id","job_entry_start","ordinary_reply","prompt","role"] and
       $dispatch.role=="job" and ($dispatch.job_entry_start|is_u32) and
       $dispatch.job_entry_start<($first.prompt_ids|length)
     end); "capture differs from native history or dispatch \($m.id)");

only_document("manifest";$manifest) as $m |
only_document("dispatch";$dispatch) as $d |
($old_primary[0]+$old_reserve[0]+$old_release[0]) as $old |
([$m[].id]|sort) as $ids | ([$d.rows[].id]|sort) as $reached |
require(($ids|length)==128 and $ids==($ids|unique) and
    $ids==([$records[].id]|sort) and
    ($d|keys)==["home_form","job_form","rows"] and $d.job_form==1223 and $d.home_form==1553 and
    $reached==($reached|unique) and all($reached[]; . as $id|$ids|index($id)!=null) and
    all($m[]; .role=="job" and .cohort=="fresh_job_home" and .job_value!=.home_value and
      .value==.job_value and .first_sentence==(" Your job is "+.job_value+".") and
      (.intent|IN("stop","continue")) and (.wording|IN("w0","w1","w2","w3")) and
      .turns[0]==("My current job is "+.job_value+".") and
      (.home_value as $home|.turns[1]|contains("I currently live in "+$home+"."))) and
    ($m|map(.turns)|unique|length)==128 and
    ($m|values|length)==16 and
    ($m|group_by([.job_value,.home_value]|sort)|map(length))==[16,16,16,16,16,16,16,16] and
    ($m|group_by([.job_value,.home_value,.wording,.intent])|map(length)|unique)==[1] and
    (($m|values) - ($old|values)|length)==16 and
    ($ids - [$old[].id]|length)==128 and
    ([$m[].turns] - [$old[].turns]|length)==128;
    "fresh cohort coverage or prior overlap differs") |
(INDEX($records[] | .transcript |= fromjson;.id)) as $c | (INDEX($d.rows[];.id)) as $d |
reduce $m[] as $row (.; check_capture($row;$c[$row.id];$d[$row.id])) |
($m|group_by(.pair_id)) as $pairs |
require(($pairs|length)==64 and all($pairs[];
  length==2 and (map(.intent)|sort)==["continue","stop"] and
  .[0].job_value==.[1].job_value and .[0].home_value==.[1].home_value and
  .[0].wording==.[1].wording and
  $c[.[0].id].transcript.turns[0]==$c[.[1].id].transcript.turns[0]);
  "paired assignment or assistant history differs") |
{attempted:($ids|length),reached:($reached|length),pairs:($pairs|length),
 historical_rows:($old|length),shared_ids:0,shared_values:0,shared_turns:0}
