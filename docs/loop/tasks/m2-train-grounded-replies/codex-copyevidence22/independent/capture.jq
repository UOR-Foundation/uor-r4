def require($ok; $why): if $ok then . else error($why) end;
def terminal:
  (.reply_ids | length) <= 48 and (.reply_ids[:-1] | all(. != 1)) and
  (if .stop == "eos" then .reply_ids[-1] == 1
   else .stop == "max_tokens" and (.reply_ids | length) == 48 and .reply_ids[-1] != 1 end);

INDEX($wire[0].rows[]; .id) as $inputs |
INDEX($manifest[0][]; .id) as $design |
INDEX($gold[0][]; .id) as $refs |
INDEX($original[0][]; .id) as $origins |
require(length == 384 and (map(.id)|unique|length) == 384 and
        all([$inputs,$design,$refs,$origins][]; length == 384);
        "capture or join coverage") |
map(.id as $id |
  ($design[$id]) as $plan |
  ($inputs[$id]) as $row |
  ($refs[$id]) as $ref |
  ($origins[$id]) as $source |
  (.transcript|fromjson|.turns) as $turns |
  $turns[0] as $first |
  $turns[1] as $second |
  ($first.prompt_ids|length) as $first_start |
  ($first_start + ($first.reply_ids|length)) as $first_end |
  $second.prompt_ids as $prompt |
  $row.job_entry_start as $entry |
  $source.job_value_end as $period |
  require($row != null and $ref != null and $plan != null and $source != null and
    $row.role == "job" and ($turns|length) == 2 and $first.stop == "eos" and
    all($turns[]; terminal) and [ $turns[].user ] == $plan.turns and
    $first.prompt_ids == $source.first_prompt_ids and $prompt == $row.prompt and
    $prompt[:$first_start] == $first.prompt_ids and $prompt[$first_start:$first_end] == $first.reply_ids and
    $second.reply_ids == $row.ordinary_reply and
    $prompt[$first_start-6:$first_start] == [201,35,560,652,714,28] and
    $prompt[$first_end:$first_end+4] == [201,55,2728,28];
    "ordinary transcript or role mismatch: " + $id) |
  require($entry == $source.job_value_start and $entry == $source.job_entry_start and
    $entry > 2 and $period >= $entry+2 and $period < $first_start and
    $prompt[$entry-2:$entry] == [1541,435] and $prompt[$period] == 16 and
    $prompt[$entry:$period+1] == $ref.job[3:] and
    $row.home_entry_start > $first_end and $ref.job[:3] == [2997,1541,435] and
    $ref.intent == $plan.intent and $ref.ending == $plan.ending and $ref.pair == $plan.pair_id and
    $ref.gold == ($ref.job+$ref.home+$ref.job+(if $plan.intent == "continue" then $ref.home else [] end)+[1]) and
    ($ref.gold|length) <= 48 and ($ref.gold[:-1]|all(. != 1));
    "reference or declared role address mismatch: " + $id) |
  {id:$id, ending:$plan.ending, intent:$plan.intent, pair:$plan.pair_id, assignment:$plan.assignment,
   wording:$plan.wording, value_pair:$plan.value_pair,
   physical:{entry:$entry, period:$period, first_start:$first_start, first_end:$first_end,
     first_len:($first.reply_ids|length), second_len:($second.reply_ids|length), second_stop:$second.stop,
     ref_len:($ref.gold|length)}}) |
require((group_by(.pair)|length) == 192 and
  all(group_by(.pair)[]; length == 2 and (map(.intent)|sort) == ["continue","stop"] and
      (map([.ending,.wording,.value_pair,.assignment])|unique|length) == 1) and
  (group_by(.ending)|length) == 3 and all(group_by(.ending)[]; length == 128) and
  all(group_by(.intent)[]; length == 192) and
  (group_by(.value_pair)|length) == 8 and all(group_by(.value_pair)[]; length == 48) and
  (group_by(.wording)|length) == 4 and all(group_by(.wording)[]; length == 96) and
  (group_by(.assignment)|length) == 2 and all(group_by(.assignment)[]; length == 192);
  "matched fresh panel balance") |
{rows:length, pairs:(group_by(.pair)|length),
 entry_addresses:(map(.physical.entry)|unique), period_addresses:(map(.physical.period)|unique),
 first_reply_lengths:(map(.physical.first_len)|unique),
 second_stops:(group_by(.physical.second_stop)|map({kind:.[0].physical.second_stop,rows:length})),
 gold_length_range:(map(.physical.ref_len)|[min,max])}
