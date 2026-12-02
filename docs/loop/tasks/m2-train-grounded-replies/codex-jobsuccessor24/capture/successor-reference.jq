def require($valid; $why): if $valid then . else error($why) end;
($opener[0].rows | INDEX(.id)) as $openers
| [$reference[0].rows[] | select(.reached) | . as $row
    | $openers[.id].decoy_opener_index as $old
    | [.prompt | to_entries[] | select(.value == 2997) | .key] as $your
    | require(($your | length) == 2 and $your[0] == $old; "expected two ordered physical Your tokens")
    | $your[1] as $rival
    | require(($rival > .sources.home.period) and
              ($rival >= .user_ranges[1][0]) and ($rival+2 < .user_ranges[1][1]) and
              .prompt[$rival:$rival+2] == [2997,1541] and
              .prompt[$rival+2] > 1 and .prompt[$rival+2] != 435 and
              .expected[:3] == [2997,1541,435] and
              (.context | contains($label[0])); "invalid rival user job continuation")
    | {id, pair, rival_your_index:$rival, rival_job_index:($rival+1),
       rival_next_index:($rival+2), rival_next_token_id:.prompt[$rival+2],
       assistant_your_index:(.prompt|length), assistant_job_index:((.prompt|length)+1),
       assistant_next_index:((.prompt|length)+2), assistant_next_token_id:.expected[2],
       first_prompt_length:(.first_prompt|length), first_reply_length:(.first_reply|length),
       second_prompt_length:(.prompt|length), second_user: .user_ranges[1],
       job:[.sources.job.start,.sources.job.period], home:[.sources.home.start,.sources.home.period],
       reference_length:(.expected|length)}] as $reached
| require(($reached | group_by(.pair) |
           all(.[]; length == 1 or (map([.rival_your_index,.rival_next_token_id]) | unique | length) == 1));
          "physical rival differs inside a pair")
| {rows:$reached}
