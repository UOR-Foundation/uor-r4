def require($condition; $reason):
  if $condition then . else error($reason) end;

INDEX($physical[0].records[]; .id) as $stock |
INDEX($spans[0][]; .id) as $role |
INDEX($packet[0].rows[]; .id) as $inputs |
INDEX($references[0][]; .id) as $gold |
INDEX($diff[0][]; .pair_id) as $contrasts |
group_by(.pair) |
require(length == 256; "expected 256 matched pairs") |
map(
  .[0].pair as $pair |
  require(length == 2 and (map(.intent)|sort) == ["continue","stop"]; "invalid pair members: "+$pair) |
  (map(select(.intent=="stop"))[0]) as $stop |
  (map(select(.intent=="continue"))[0]) as $continue |
  $contrasts[$pair] as $contrast |
  require($contrast.stop.id == $stop.id and $contrast.continue.id == $continue.id;
    "changed instruction span disagrees with pair members: "+$pair) |
  require(all(.[]; .id as $id |
    $role[$id] != null and $stock[$id] != null and $inputs[$id] != null and $gold[$id] != null and
    .token_start >= .history_tokens and .token_end <= $role[$id].terminal_address and
    .token_start < .token_end and
    $stock[$id].first_stop == "eos" and
    ($stock[$id].second_stop == "eos" or
      ($stock[$id].second_stop == "max_tokens" and $stock[$id].second_reply_tokens == 48)) and
    ($gold[$id].gold|length) <= 48 and $gold[$id].gold[-1] == 1);
    "missing or invalid stock, reference or clause span: "+$pair) |
  require($stop.history_tokens == $continue.history_tokens and
    $inputs[$stop.id].prompt[:$stop.history_tokens] == $inputs[$continue.id].prompt[:$continue.history_tokens] and
    $gold[$stop.id].gold[:-1] == $gold[$continue.id].gold[:$contrast.common_answer_tokens_before_eos] and
    $gold[$continue.id].gold[$contrast.common_answer_tokens_before_eos] == 617;
    "stock history or reference continuation mismatch: "+$pair) |
  {
    pair:$pair, wording:$stop.wording, subgroup:$stop.subgroup, ending:$stop.ending,
    stock_history_tokens:$stop.history_tokens,
    reference_common_tokens:$contrast.common_answer_tokens_before_eos,
    members:map(.id as $id |
      $role[$id].job_tokens as $job |
      $role[$id].home_tokens as $home |
      ([range(0; ([$job,$home]|map(length)|min)) as $offset |
        select($job[$offset] != $home[$offset]) | $offset][0]) as $first_differ |
      require($first_differ != null and $first_differ > 0; "fact source tokens lack physical contrast: "+$id) |
      {id,intent, first_job_home_difference:$first_differ, stock_first_stop:$stock[$id].first_stop,
      stock_second_stop:$stock[$id].second_stop, stock_second_tokens:$stock[$id].second_reply_tokens,
      reference_tokens:($gold[$id].gold|length)})
  }
)
