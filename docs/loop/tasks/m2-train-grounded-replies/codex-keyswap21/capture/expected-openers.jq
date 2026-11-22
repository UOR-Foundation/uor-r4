# The literal-role first prompt already includes the assistant-role prefix.
# The first generated token follows that prefix at this zero-based address.
map(.id as $id | (.transcript | fromjson | .turns) as $turns |
  $turns[0] as $first |
  ($first.prompt_ids|length) as $address |
  ($first.reply_ids[0]) as $token |
  ($first.reply_text | test("^ You( |[[:punct:]]|$)")) as $is_you |
  if (($turns|length) != 2 or $first.stop != "eos" or
      ($first.reply_ids|length) < 2 or $token == 1 or
      $turns[1].prompt_ids[:($address + ($first.reply_ids|length))] !=
        ($first.prompt_ids + $first.reply_ids))
  then error("missing authenticated original first assistant reply: " + $id)
  else {id:$id,expected_source_offset:$address,expected_token_id:$token,
        expected_is_you:$is_you, original_reply_text:$first.reply_text}
  end)
| if length != 128 or (map(.id)|unique|length) != 128
  then error("missing or duplicate grading row") else . end
