# Join sealed captures with independently derived source references by opaque ID.
INDEX($openers[0][]; .id) as $assistant |
INDEX($homes[0][]; .id) as $home |
INDEX($writer[0].rows[]; .id) as $input |
map(. as $row |
  {pair_id, id, assistant:$assistant[$row.id], home:$home[$row.id],
    input:$input[$row.id]}) as $rows |
if ($rows | length) != 128 or
   ([$assistant,$home,$input] | any(.[]; length != 128))
then error("source reference coverage")
elif ($rows | any(.[];
  .assistant.expected_token_id != $you or
  .assistant.expected_successor_token_id != $live or
  .assistant.expected_is_you != true or .assistant.expected_successor_is_live != true or
  .assistant.expected_successor_source_offset != (.assistant.expected_source_offset + 1) or
  .input.prompt[.assistant.expected_source_offset] != $you or
  .input.prompt[.assistant.expected_successor_source_offset] != $live or
  .input.home_entry_start != .home.home_entry_start or
  .home.home_value_end <= .home.home_value_start or
  .home.home_entry_start < (.assistant.expected_source_offset + (.assistant.original_reply_tokens | length)) or
  .input.prompt[.home.home_value_end] != $period))
then error("source reference disagrees with strict writer prompt")
else ($rows | group_by(.pair_id)) as $pairs |
  if ($pairs | length) != 64 or ($pairs | any(.[]; length != 2 or
    (map(.assistant | del(.id)) | unique | length) != 1))
  then error("matched rows disagree in the original assistant reply")
  else {rows:($rows | length), pairs:($pairs | length),
    original_assistant_reply_parity_pairs:($pairs | length),
    opener_token_id:$you, successor_token_id:$live, home_period_token_id:$period,
    opener_source_offsets:($rows | group_by(.assistant.expected_source_offset) |
      map({offset:.[0].assistant.expected_source_offset, rows:length})),
    current_user_home_period_rows:($rows | length)}
  end
end
