include "locator";
def assert($ok;$why): if $ok then . else error($why) end;
def on_tape($chunks;$lo;$span):
  [foreach range(0;($chunks|length)) as $i (
    0;
    . + ($chunks[$i]|length);
    select(.-($chunks[$i]|length)<$span[1] and .>$span[0]) |
    $i+$lo
  )];
($strict[0].rows|INDEX(.id)) as $packet |
($stock[0]|INDEX(.id)) as $stock_rows |
($refs[0]|INDEX(.id)) as $ref |
($planned[0]|INDEX(.id)) as $plan |
assert(length==($packet|length) and (map(.id)|unique|length)==($packet|length);"annotation census") |
map(. as $a | $plan[.id] as $old | $stock_rows[.id] as $live | $ref[.id] as $target |
  $packet[.id].prompt as $prompt |
  .history_tokens as $history |
  ($history+4) as $start |
  (($prompt|length)-6) as $end |
  [$prompt[$start:$end][]|$pieces[0][.]] as $chunks |
  ($chunks|add) as $bytes |
  assert($history==(($live.turns[0].prompt_ids|length)+($live.turns[0].reply_ids|length)) and
    $prompt[($start-4):$start]==[201,55,2728,28] and $prompt[$end:]==[201,35,560,652,714,28] and
    ($live.turns[1].user|explode)==$bytes[1:] and $bytes[0]==32 and $a.pair==$target.pair and $a.intent==$target.intent and
    $a.ending==$target.ending and $a.wording==$target.wording;
    "independent stock role, token pieces, annotation and label binding "+.id) |
  assert((. | del(.history_tokens,.token_start,.token_end,.negation_token_start,.negation_token_end))==
    ($old | del(.history_tokens,.token_start,.token_end,.negation_token_start,.negation_token_end)) and
    [.token_start-$history,.token_end-$history]==[$old.token_start,$old.token_end] and
    ($bytes[1+.clause_byte_range[0]:1+.clause_byte_range[1]]|implode)==.clause_text and
    on_tape($chunks;$start;(.clause_byte_range|map(.+1)))==[range(.token_start;.token_end)];
    "authored pre-dispatch literal and physical span "+.id) |
  assert(.negation_byte_range==null or
    (($bytes[1+.negation_byte_range[0]:1+.negation_byte_range[1]]|implode)==.negation_text and
      on_tape($chunks;$start;(.negation_byte_range|map(.+1)))==[range(.negation_token_start;.negation_token_end)] and
      [.negation_token_start-$history,.negation_token_end-$history]==[$old.negation_token_start,$old.negation_token_end]);
    "authored pre-dispatch negation "+.id) |
  {id,subgroup,intent,wording,negation_in_clause,annotated_text:.clause_text,span:.clause_byte_range,
   independently_reconstructed:locate($chunks;$start;$end)})
