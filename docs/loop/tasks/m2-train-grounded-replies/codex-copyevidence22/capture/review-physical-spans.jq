def require($ok; $message): if $ok then . else error($message) end;
INDEX($packet[0].rows[]; .id) as $rows |
INDEX($source[0][]; .id) as $sources |
INDEX($span[0][]; .id) as $spans |
INDEX($reference[0][]; .id) as $refs |
$vocab[0].model.vocab as $ids |
require(length == 384 and (map(.id)|unique|length) == 384; "record coverage") |
map(.id as $id |
  (.transcript|fromjson|.turns) as $turns |
  $rows[$id] as $row | $sources[$id] as $source |
  $spans[$id] as $span | $refs[$id] as $reference |
  ($turns[0].prompt_ids|length) as $reply_start |
  ($reply_start + ($turns[0].reply_ids|length)) as $reply_end |
  $row.job_entry_start as $entry |
  $row.prompt as $prompt |
  require(($turns|length) == 2 and $turns[0].stop == "eos" and
    all($turns[]; (.reply_ids|length)<=48 and
      ((.stop == "eos" and .reply_ids[-1] == 1) or (.stop == "max_tokens" and (.reply_ids|length)==48 and .reply_ids[-1]!=1)) and
      (.reply_ids[:-1]|all(.[]; .!=1)));
    "stock first EOS and bounded stock replies: " + $id) |
  require($source.first_prompt_ids == $turns[0].prompt_ids and $prompt == $turns[1].prompt_ids and
    $row.ordinary_reply == $turns[1].reply_ids and
    $reply_start == $span.assistant_reply_range[0] and $reply_end == $span.assistant_reply_range[1] and
    $prompt[$reply_start:$reply_end] == $turns[0].reply_ids;
    "assistant role offsets: " + $id) |
  require($entry == 11 and $entry + 1 == 12 and $entry + 1 < $source.job_value_end and
    $prompt[$entry + 1] == $reference.job[4] and
    $entry == $span.job_start and $entry == $source.job_entry_start and
    $source.job_value_end < $reply_start and
    $prompt[:$entry] == (["<|bos|>","U","ser",":","ĠMy","Ġc","ur","re","nt","Ġjob","Ġis"] | map($ids[.])) and
    $prompt[$source.job_value_end:$reply_start] == ([".","Ċ","A","ss","ist","ant",":"] | map($ids[.])) and
    $prompt[$reply_end:$reply_end+4] == (["Ċ","U","ser",":"] | map($ids[.])) and
    $prompt[$entry:$source.job_value_end+1] == $reference.job[3:] and
    $prompt[$source.job_value_end] == $ids["."] and
    $span.home_start > $reply_end and $span.home_period < $span.terminal_address;
    "original user job fact or current second-turn user span: " + $id) |
  {id:$id,first_stop:$turns[0].stop,second_stop:$turns[1].stop, first_reply_tokens:($turns[0].reply_ids|length), second_reply_tokens:($turns[1].reply_ids|length), job_entry:$entry,job_successor:($entry+1),job_successor_token:$prompt[$entry+1],job_period:$source.job_value_end,
   first_assistant_range:[$reply_start,$reply_end],current_user_range:$span.current_user_range,
   first_assistant_job_token_rivals:[$span.same_token_job_rivals[] | select(. >= $reply_start and . < $reply_end)]}) |
{rows:length,job_entries:(map(.job_entry)|unique),job_successors:(map(.job_successor)|unique),
 rows_with_same_token_in_first_assistant:(map(select(.first_assistant_job_token_rivals|length>0))|length),
 assistant_reply_starts:(map(.first_assistant_range[0])|unique), job_value_token_lengths:(map(.job_period-.job_entry)|unique), job_period_addresses:(map(.job_period)|unique),
 first_reply_range:(map(.first_reply_tokens)|[min,max]), second_reply_range:(map(.second_reply_tokens)|[min,max]),
 first_stop_counts:(group_by(.first_stop)|map({stop:.[0].first_stop,rows:length})),
 second_stop_counts:(group_by(.second_stop)|map({stop:.[0].second_stop,rows:length})),records:.} |
require((.job_value_token_lengths|length)>=2; "at least two physical job-value lengths")
