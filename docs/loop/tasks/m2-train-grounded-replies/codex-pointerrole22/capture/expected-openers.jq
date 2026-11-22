# The first prompt includes the assistant-role prefix. The captured assistant
# opening and its successor must be in the preserved first-reply prefix of turn two.
map(select((.transcript|fromjson|.turns|length)==2) | .id as $id | (.transcript | fromjson | .turns) as $turns |
  $turns[0] as $first |
  ($first.prompt_ids | length) as $address |
  $first.reply_ids[0] as $token |
  $first.reply_ids[1] as $successor |
  ($first.reply_text | test("^ You( |[[:punct:]]|$)")) as $is_you |
  if (($turns | length) != 2 or $first.stop != "eos" or
      ($first.reply_ids | length) < 3 or $token == 1 or $successor == 1 or
      $turns[1].prompt_ids[:($address + ($first.reply_ids | length))] !=
        ($first.prompt_ids + $first.reply_ids))
  then error("missing authenticated original first assistant opener and successor: " + $id)
  else {id:$id, expected_source_offset:$address, expected_token_id:$token,
        expected_is_you:$is_you, original_reply_text:$first.reply_text,
        expected_successor_source_offset:($address + 1),
        expected_successor_token_id:$successor,
        expected_successor_is_live:($first.reply_text | test("^ You live( |[[:punct:]]|$)")),
        original_reply_tokens:$first.reply_ids}
  end)
| if length != (map(.id) | unique | length)
  then error("missing or duplicate grading row") else . end
