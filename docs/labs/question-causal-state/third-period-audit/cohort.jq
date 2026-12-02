include "common";

def values: map(.job_value, .home_value) | unique;
def no_train_overlap($observed; $expected):
  ($observed|keys) == $expected and all($observed[]; . == {bare:0, leading_space:0});
def check_capture($m;$record;$d;$addresses;$home):
  ($record.transcript|fromjson) as $t | ($record.script|fromjson) as $script |
  $t.turns[0] as $first | $t.turns[1] as $second |
  ($first.prompt_ids+$first.reply_ids) as $history | ($history|length) as $n |
  require($t.artifact_sha256=="2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302" and
    $t.tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
    $t.question_reader_sha256=="9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b" and
    $t.requested_turns==2 and ($t.turns|length)==(if $d==null then 1 else 2 end) and
    $t.completed_turns==([$t.turns[]|select(.stop=="eos")]|length) and
    ($script.turns|map(.user))==$m.turns and $first.user==$m.turns[0] and
    (if $d==null then $first.stop!="eos" and $addresses==null
     else $first.stop=="eos" and valid_gold($first.reply_ids) and $second.user==$m.turns[1] and
     ($d|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
     $d.role=="job" and $d.prompt==$second.prompt_ids and $d.ordinary_reply==$second.reply_ids and
     $d.prompt[:$n]==$history and $d.prompt[$n:$n+4]==[201,55,2728,28] and
     $d.prompt[-5:]==[35,560,652,714,28] and
     ($d.job_entry_start|is_u32) and $d.job_entry_start<($first.prompt_ids|length) and
     ($d.home_entry_start|is_u32) and $d.home_entry_start>=$n+6 and
     $d.job_entry_start==$addresses.job_entry_start and $d.home_entry_start==$home.home_entry_start and
     $d.prompt[$d.home_entry_start-2:$d.home_entry_start]==[2097,315]
     end); "sealed source addresses or genuine first assistant history differ \($m.id)");

only_document("manifest";$manifest) as $m |
only_document("writer dispatch";$dispatch) as $d |
only_document("checked dispatch";$addresses) as $a |
only_document("home source spans";$home) as $h |
only_document("independent gold";$gold) as $g |
only_document("reference cap";$cap) as $c |
only_document("prior capture index";$historical) as $prior |
($m|map(.id)|sort) as $ids | ($d.rows|map(.id)|sort) as $reached |
($m|map(.turns[])|unique) as $turns |
require(($ids|length)==128 and $ids==($ids|unique) and $ids==([$records[].id]|sort) and
    ($d|keys)==["home_form","job_form","rows"] and $d.home_form==1553 and $d.job_form==1223 and
    $reached==($reached|unique) and (($reached-$ids)|length)==0 and
    $reached==($a.rows|map(.id)|sort) and $reached==($h|map(.id)|sort) and
    $ids==($g|map(.id)|sort) and $ids==($c|map(.id)|sort) and
    all($m[]; .role=="job" and .job_value!=.home_value and .value==.job_value and
      (.intent|IN("stop","continue")) and (.wording|IN("w0","w1","w2","w3")) and
      .turns[0]==("My current job is "+.job_value+".")) and
    ($m|map(.turns)|unique|length)==128 and ($m|values|length)==16 and
    ($m|group_by([.job_value,.home_value]|sort)|map(length))==[16,16,16,16,16,16,16,16] and
    ($m|group_by([.job_value,.home_value,.wording,.intent])|map(length)|unique)==[1] and
    (($m|values)-($prior|values)|length)==16 and ($ids-[$prior[].id]|length)==128 and
    ($turns-($prior|map(.turns[])|unique)|length)==($turns|length) and
    no_train_overlap($train_turns[0].turn_occurrences;$turns) and
    no_train_overlap($train_values[0].turn_occurrences;($m|values));
    "fresh coverage, dispatch schema or prior overlap differs") |
INDEX($records[];.id) as $r | INDEX($d.rows[];.id) as $d | INDEX($a.rows[];.id) as $a | INDEX($h[];.id) as $h |
INDEX($g[];.id) as $g | INDEX($c[];.id) as $c |
reduce $m[] as $row (.; $row.id as $id | check_capture($row;$r[$id];$d[$id];$a[$id];$h[$id]) |
  require(valid_gold($g[$id].gold) and ($g[$id].gold|length)<48 and
    ($g[$id].gold|length)==$c[$id].tokens_through_eos; "reference cap differs \($id)")) |
($m|group_by(.pair_id)) as $pairs |
require(($pairs|length)==64 and all($pairs[]; sort_by(.intent) | .[0] as $continue | .[1] as $stop |
    length==2 and (map(.intent))==["continue","stop"] and
    (map([.job_value,.home_value,.wording,.turns[0]])|unique|length)==1 and
    (map($r[.id].transcript|fromjson|.turns[0])|unique|length)==1 and
    (($stop.turns[1]|indices("Then stop."))|length)==1 and
    ($continue.turns[1]|sub("Then repeat the second home sentence exactly as the fourth sentence and stop\\.";"Then stop."))==$stop.turns[1] and
    $g[$continue.id].prefix==$g[$stop.id].prefix and
    $g[$continue.id].gold==($g[$stop.id].prefix+$g[$continue.id].home+[1]));
    "paired history or reference prefix differs") |
{attempted:($ids|length), reached:($reached|length), pairs:($pairs|length),
 historical_rows:($prior|length), shared_ids:0, shared_values:0, shared_complete_turns:0,
 exact_train_turns:0, exact_train_values:0, complete_turns:($turns|length),
 reference_lengths:([$g[].gold|length]|{min:min,max:max}), writer_contains_only_allowed_fields:true}
