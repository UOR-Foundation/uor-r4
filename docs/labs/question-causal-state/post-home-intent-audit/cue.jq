include "common";

def verify_cue($pair;$manifest;$dispatch;$records):
  $pair.continue as $c | $pair.extend as $e |
  $manifest[$c.id] as $cm | $manifest[$e.id] as $em |
  $dispatch[$c.id] as $cinput | $dispatch[$e.id] as $einput |
  $records[$c.id].transcript.turns[0] as $first |
  ($first.prompt_ids+$first.reply_ids) as $history |
  ($history|length) as $n |
  $cinput.prompt as $cp | $einput.prompt as $ep |
  $c.prompt_token_range[0] as $i | $e.prompt_token_range[1] as $j |
  $e.current_user_byte_range[0] as $b | $e.current_user_byte_range[1] as $t |
  " Repeat the first job sentence exactly as the third sentence." as $cue |
  require($cm.pair_id==$pair.pair_id and $em.pair_id==$pair.pair_id and
    $cm.intent=="continue" and $em.intent=="extend" and
    $cm.wording==$pair.wording and $em.wording==$pair.wording and
    $first==$records[$e.id].transcript.turns[0] and
    $n==$pair.history_tokens and $cp[:$n]==$history and $ep[:$n]==$history and
    ($i|is_u32) and ($j|is_u32) and $j==$i+22 and $i>=$n and
    $c.prompt_token_range==[$i,$i] and $e.prompt_token_range==[$i,$j] and
    $c.suffix_token_range==[$i-$n,$i-$n] and $e.suffix_token_range==[$i-$n,$j-$n] and
    $pair.common_prefix_tokens==$i-$n and $pair.common_suffix_tokens==($ep|length)-$j and
    $c.suffix_tokens==($cp|length)-$n and $e.suffix_tokens==($ep|length)-$n and
    $cp[:$i]==$ep[:$i] and $cp[$i:]==$ep[$j:] and
    $c.token_ids==[] and $e.token_ids==$ep[$i:$j] and
    $c.text=="" and $e.text==$cue and
    ($b|is_u32) and ($t|is_u32) and $t-$b==($cue|utf8bytelength) and
    ($cm.turns[1]|length)==($cm.turns[1]|utf8bytelength) and
    ($em.turns[1]|length)==($em.turns[1]|utf8bytelength) and
    $c.current_user_byte_range==[$b,$b] and
    $em.turns[1][$b:$t]==$cue and ($em.turns[1][:$b]+$em.turns[1][$t:])==$cm.turns[1] and
    $cinput.job_entry_start==$einput.job_entry_start and
    $cinput.home_entry_start==$einput.home_entry_start and
    $cinput.home_entry_start<$i;
    "paired token insertion or source addresses differ \($pair.pair_id)");

only_document("intent diff";$pairs) as $p |
only_document("manifest";$manifest) as $m |
only_document("dispatch";$dispatch).rows as $d |
([$p[]|.continue.id,.extend.id]|sort) as $ids |
require(($p|length)==64 and ($ids|length)==128 and $ids==($ids|unique) and
    $ids==([$m[].id]|sort) and $ids==([$d[].id]|sort) and $ids==([$records[].id]|sort);
    "difference receipt identities changed") |
(INDEX($m[];.id)) as $m | (INDEX($d[];.id)) as $d |
(INDEX($records[]|.transcript|=fromjson;.id)) as $c |
reduce $p[] as $pair (.; verify_cue($pair;$m;$d;$c)) |
{pairs:($p|length),unchanged_assistant_histories:($p|length),unchanged_job_and_home_sources:($p|length),
 inserted_tokens:22,removed_tokens:0}
