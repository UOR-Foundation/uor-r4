def require($ok;$why): if $ok then . else error($why) end;
($strict[0].rows|INDEX(.id)) as $strict_by_id |
($manifest[0]|INDEX(.id)) as $manifest_by_id |
require(length==($strict[0].rows|length) and (map(.id)|unique|length)==($strict[0].rows|length);"stock census") |
map(. as $stock |
  $manifest_by_id[.id] as $m | $strict_by_id[.id] as $p |
  .turns[0] as $first | .turns[1] as $second |
  (($first.prompt_ids|length) + ($first.reply_ids|length)) as $history |
  require(.artifact_sha256==$artifact and (.completed_turns==2 or (.completed_turns==1 and $second.stop=="max_tokens")) and .requested_turns==2 and
          (.turns|map(.user))==$m.turns and (.script.turns|map(.user))==$m.turns and $first.stop=="eos" and $first.reply_ids[-1]==1 and
          all($first.reply_ids[:-1][];.!=1) and
          $second.prompt_ids[:$history]==($first.prompt_ids + $first.reply_ids) and
          $second.prompt_ids==$p.prompt and $second.reply_ids==$p.ordinary_reply and
          (($second.stop=="eos" and $second.reply_ids[-1]==1 and all($second.reply_ids[:-1][];.!=1)) or
           (($second.reply_ids|length)==48 and all($second.reply_ids[];.!=1)));
         "raw stock binding for "+.id) |
  {id,history_tokens:$history,second_stop:$second.stop})
