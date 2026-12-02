($raw[0]|INDEX(.id)) as $r | ($cap|INDEX(.id)) as $h |
[.[]|select(.intent=="continue" and .home_entry.rebased) | . as $t | $r[.id].baseline as $a |
 ($h[.id].transcript|fromjson|.turns[0]) as $hist |
 {id,previous_assistant:(.home_entry.inherited_source >= ($hist.prompt_ids|length)
 and .home_entry.inherited_source < ($hist.prompt_ids|length)+($hist.reply_ids|length)-1
 and .home_entry.inherited_token==$hist.reply_ids[.home_entry.inherited_source-($hist.prompt_ids|length)]),
 inherited_token:.home_entry.inherited_token,terminal:$a.passes[-1].terminal,returned_length:($a.reply|length),
 source_after_period:($r[.id].prompt[.home_span[1]+1]),actual_after_period:.first_wrong.rebase.actual,
 no_source_through_first_error:(all(.actual_trajectory[]|select(.index>$t.home_entry.index and .index<=$t.first_wrong.rebase.first); .kind==2 and .source==null)),
 next_cursor:(.actual_trajectory[1].incoming_cursor),address:.home_entry.actual_source}]
