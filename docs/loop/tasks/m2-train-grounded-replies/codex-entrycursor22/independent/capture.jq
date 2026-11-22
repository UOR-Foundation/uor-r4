def require($condition; $message):
  if $condition then . else error($message) end;

def first_terminal:
  (.reply_ids | length) > 0 and (.reply_ids[:-1] | all(. != 1)) and
  (if .stop == "eos" then .reply_ids[-1] == 1
   else .stop == "max_tokens" and (.reply_ids | length) == 48 and .reply_ids[-1] != 1 end);

INDEX($packet[0].rows[]; .id) as $wire |
INDEX($manifest[0][]; .id) as $design |
INDEX($gold[0][]; .id) as $reference |
INDEX($spans[0][]; .id) as $bounds |
require(length == $rows and (map(.id)|unique|length) == $rows and
  all([$wire,$design,$reference,$bounds][]; length == $rows);
  "missing or duplicate input, answer, physical span, or stock row") |
map(.id as $id |
  $wire[$id] as $w | $design[$id] as $d | $reference[$id] as $g | $bounds[$id] as $s |
  (.transcript | fromjson | .turns) as $turns |
  $turns[0] as $first | $turns[1] as $second |
  $second.prompt_ids as $prompt |
  ($first.prompt_ids | length) as $start |
  ($start + ($first.reply_ids | length)) as $end |
  ($prompt|length) as $limit |
  $s.terminal_address as $tail |
  $s.job_value_start as $job |
  $s.job_period as $job_period |
  $s.home_value_start as $home |
  $s.home_period as $home_period |
  require($w != null and $d != null and $g != null and $s != null and
    ($w|keys) == ["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
    $w.role == "job" and $d.role == "job" and
    ($turns|length) == 2 and all($turns[]; first_terminal) and $first.stop == "eos" and
    [$turns[].user] == $d.turns and
    $prompt == $w.prompt and $second.reply_ids == $w.ordinary_reply and
    $prompt[:$start] == $first.prompt_ids and $prompt[$start:$end] == $first.reply_ids and
    $prompt[$start-6:$start] == [201,35,560,652,714,28] and
    $prompt[$end:$end+4] == [201,55,2728,28] and
    $prompt[$limit-6:] == [201,35,560,652,714,28] and
    $s.assistant_reply_range == [$start,$end] and $s.current_user_range == [$end,$tail+2] and
    $s.assistant_prefix_range == [$tail+2,$limit] and $s.historical_prompt_through_assistant_prefix_range == [0,$start];
    "stock tape, strict packet, or role bounds differ: " + $id) |
  require($w.job_entry_start == $job and $w.home_entry_start == $home and
    $job >= 2 and $job_period > $job and $job_period < $start-6 and
    $home > $end+3 and $home_period > $home and $home_period < $tail and
    $prompt[$job-2:$job] == [1541,435] and
    $prompt[$job:$job_period+1] == $g.job[3:] and $prompt[$home:$home_period+1] == $g.home[3:] and
    ($prompt[$job:$job_period] | all(. != 16));
    "job and home declaration addresses differ: " + $id) |
  require($prompt[$job_period] == 16 and $prompt[$home_period] == 16 and
    ($prompt[$home:$home_period] | all(. != 16)) and
    $tail == $limit-8 and $s.question_mark_address == $tail+1 and $prompt[$tail+1] == $vocab[0].model.vocab["?"] and
    $prompt[$tail] == $s.terminal_token and $prompt[$tail] == $vocab[0].model.vocab["Ġ"+$d.ending] and
    $d.ending == $s.ending and $d.ending == $g.ending and $d.intent == $g.intent and
    $d.pair_id == $g.pair and $d.wording == $g.wording and $d.assignment == $g.assignment and $d.value_pair == $g.value_pair and
    $g.job[:3] == [2997,1541,435] and $g.home[:3] == [617,2097,315] and
    $g.gold == ($g.job+$g.home+$g.job+(if $g.intent == "continue" then $g.home else [] end)+[1]) and
    ($g.gold|length) <= 48 and ($g.gold[:-1]|all(. != 1));
    "physical terminal or independent EOS reference differs: " + $id) |
  {id,ending:$d.ending,intent:$d.intent,pair:$d.pair_id,assignment:$d.assignment,
   wording:$d.wording,value_pair:$d.value_pair,entry:$job,period:$job_period,
   home_entry:$home, first_reply_len:($first.reply_ids|length), second_stop:$second.stop,
   second_reply_len:($second.reply_ids|length), gold_len:($g.gold|length)}) |
require((group_by(.pair)|length) == $rows/2 and
  all(group_by(.pair)[]; length == 2 and (map(.intent)|sort) == ["continue","stop"] and
    (map([.ending,.wording,.value_pair,.assignment,.entry,.period])|unique|length) == 1) and
  (map(.ending)|unique) == $endings and
  (map(.assignment)|unique) == [0,1] and (map(.wording)|unique) == ["w0","w1","w2","w3"] and
  all(group_by([.ending,.intent,.assignment,.wording])[]; length == 8) and
  (group_by([.ending,.intent,.assignment,.wording])|length) == $rows/8 and
  (map(.value_pair)|unique|length) == 8;
  "matched panels do not cross endings, intent, assignment, and wording") |
{rows:length, pairs:(group_by(.pair)|length), endings:(map(.ending)|unique),
 entry_addresses:(map(.entry)|unique), period_addresses:(map(.period)|unique),
 first_reply_lengths:(map(.first_reply_len)|unique),
 second_stops:(group_by(.second_stop)|map({kind:.[0].second_stop,rows:length})),
 gold_length_range:(map(.gold_len)|[min,max])}
