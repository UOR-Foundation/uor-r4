include "common";

def verify_member($member;$base;$n;$input;$base_input;$user;$base_user;$span;$intent):
  $input.prompt as $prompt | $base_input.prompt as $reference |
  ($n+$member.home_period_suffix_token) as $period |
  $member.insertion as $cue |
  require($member.suffix_tokens==($prompt|length)-$n and $member.home_period_prompt_token==$period and
     $member.home_period_id==16 and $prompt[$period]==16 and
     $user[$member.home_period_user_byte:($member.home_period_user_byte+1)]=="." and
     $prompt[$period+1]==$member.home_next_id and
     $span.id==$member.id and $span.home_value_end==$period and
     $span.home_entry_start==$input.home_entry_start and
     $input.job_entry_start==$base_input.job_entry_start;
     "relocated current source or lookahead was mislabeled \($member.id)") |
  if $intent=="continue" then
    require($cue==null and $prompt==$reference and $user==$base_user;
       "two-sentence scaffold differs \($member.id)")
  else
    $cue.suffix_token_range[0] as $lo | $cue.suffix_token_range[1] as $hi |
    $cue.current_user_byte_range[0] as $b | $cue.current_user_byte_range[1] as $e |
    " Repeat the first job sentence exactly as the third sentence." as $clause |
    require(($lo|is_u32) and ($hi|is_u32) and $hi==$lo+22 and
       $cue.prompt_token_range==[$n+$lo,$n+$hi] and
       $cue.token_ids==$prompt[$n+$lo:$n+$hi] and
       $cue.text==$clause and ($b|is_u32) and ($e|is_u32) and $e==$b+($clause|utf8bytelength) and
       ($user|length)==($user|utf8bytelength) and
       $user[$b:$e]==$clause and ($user[:$b]+$user[$e:])==$base_user and
       ($prompt[:$n+$lo]+$prompt[$n+$hi:])==$reference and
       (if $intent=="near" then
          $n+$lo==$period+1 and $b==$member.home_period_user_byte+1 and
          $input.home_entry_start==$base_input.home_entry_start and
          $member.home_period_suffix_token==$base.home_period_suffix_token
        else
          $n+$hi<$input.home_entry_start-2 and
          $input.home_entry_start==$base_input.home_entry_start+22 and
          $member.home_period_suffix_token==$base.home_period_suffix_token+22 and
          $member.home_next_id==$base.home_next_id end);
       "moving the intact clause changed the normalized prompt or its open source \($member.id)")
  end;
def verify_group($group;$manifest;$dispatch;$spans;$records):
  $group.continue as $base |
  $records[$base.id].transcript.turns[0] as $lead |
  ($lead.prompt_ids+$lead.reply_ids|length) as $n |
  $dispatch[$base.id] as $base_input |
  $manifest[$base.id].turns[1] as $base_user |
  reduce ("continue","near","away") as $intent (.;
    $group[$intent] as $member | $manifest[$member.id] as $m | $dispatch[$member.id] as $d |
    require($m.intent==$intent and $m.pair_id==$group.pair_id and
        $m.wording==$group.wording and $records[$member.id].transcript.turns[0]==$lead;
        "real matched history or intent differs") |
    verify_member($member;$base;$n;$d;$base_input;$m.turns[1];$base_user;$spans[$member.id];$intent)) |
  require($group.near.insertion.token_ids==$group.away.insertion.token_ids and
    $group.near.home_next_id==$group.near.insertion.token_ids[0] and
    $group.near.home_next_id!=$group.continue.home_next_id;
    "near/away clause differs or displacement did not alter lookahead");

only_document("captured placement";$placements) as $p |
only_document("presealed placement";$planned) as $prior |
only_document("manifest";$manifest) as $m |
only_document("dispatch";$dispatch).rows as $d |
only_document("source spans";$spans) as $s |
([$p[]|.continue.id,.near.id,.away.id]|sort) as $ids |
require(($p|length)==64 and ($ids|length)==192 and $ids==($ids|unique) and
    $ids==([$m[].id]|sort) and $ids==([$d[].id]|sort) and $ids==([$records[].id]|sort) and
    ($p|map(del(.history_tokens)|(.continue,.near,.away)|=del(.home_period_prompt_token) |
        (.near,.away).insertion|=del(.prompt_token_range)))==$prior;
    "captured relocation differs from the presealed token slices") |
(INDEX($m[];.id)) as $m | (INDEX($d[];.id)) as $d | (INDEX($s[];.id)) as $s |
(INDEX($records[]|.transcript|=fromjson;.id)) as $r |
reduce $p[] as $group (.;verify_group($group;$m;$d;$s;$r)) |
{triplets:($p|length),same_job_address:($p|length),same_normalized_user_and_prompt:($p|length),
 moved_tokens:22,moved_bytes:61,home_lookahead:([$p[]|[.continue.home_next_id,.near.home_next_id,.away.home_next_id]]
    |group_by(.)|map({tokens:.[0],rows:length}))}
