include "common";

def validate_entry($m;$d;$s;$p;$record):
  $record.transcript as $t |
  $t.turns[0] as $first | $t.turns[1] as $second |
  ($first.prompt_ids+$first.reply_ids) as $history |
  ($history|length) as $n |
  $s.home_entry_start as $entry | $s.home_value_end as $end |
  require(($d|del(.home_entry_start))==$p and
    ($d|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
    $d.role=="job" and ($d.prompt|type)=="array" and
    ($t.turns|length)==2 and $first.stop=="eos" and valid_gold($first.reply_ids) and
    $first.user==$m.turns[0] and $second.user==$m.turns[1] and
    $second.prompt_ids==$d.prompt and $second.reply_ids==$d.ordinary_reply and
    $d.prompt[:$n]==$history and $d.prompt[$n:$n+4]==[201,55,2728,28] and
    $d.prompt[-5:]==[35,560,652,714,28] and
    $s.history_tokens==$n and $s.home_value==$m.home_value and
    $s.home_entry_text==(" "+$m.home_value) and $entry==$d.home_entry_start and
    ($entry|is_u32) and ($s.home_value_start|is_u32) and ($end|is_u32) and
    $entry>=$n+6 and ($s.home_value_start|IN($entry,$entry+1)) and
    $end>$s.home_value_start and $end<($d.prompt|length)-5 and
    $d.prompt[$entry-2:$entry]==[2097,315] and $d.prompt[$end]==16 and
    all(range($entry;$end); . as $i | (protocol_boundary($d.prompt;$i)|not) and $d.prompt[$i]!=16) and
    (($second.user | indices("I currently live in "+$m.home_value+"."))|length)==1;
    "sealed home source is not in the current user's fact \($m.id)");

only_document("manifest";$manifest) as $m |
only_document("home dispatch";$dispatch) as $d |
only_document("prior dispatch";$prior) as $p |
only_document("source spans";$spans) as $s |
([$m[].id]|sort) as $ids |
([$d.rows[].id]|sort) as $reached |
require(($ids|length)==128 and $ids==($ids|unique) and $ids==([$records[].id]|sort) and
    $reached==($reached|unique) and $reached==([$s[].id]|sort) and $reached==([$p.rows[].id]|sort) and
    ($d|keys)==["home_form","job_form","rows"] and ($p|keys)==["home_form","job_form","rows"] and
    $d.home_form==$p.home_form and $d.job_form==$p.job_form; "sealed source or dispatch identities differ") |
(INDEX($records[] | .transcript |= fromjson;.id)) as $c |
(INDEX($d.rows[];.id)) as $d | (INDEX($p.rows[];.id)) as $p | (INDEX($s[];.id)) as $s |
reduce $m[] as $row (.;
  if $d[$row.id]==null then
    require(($c[$row.id].transcript.turns|length)==1 and $c[$row.id].transcript.turns[0].stop!="eos";
        "reached capture omitted from dispatch")
  else validate_entry($row;$d[$row.id];$s[$row.id];$p[$row.id];$c[$row.id]) end) |
{attempted:($ids|length),reached:($reached|length),current_home_addresses:($reached|length),
 external_states_in_writer_packet:false,endpoint_in_writer_packet:false}
