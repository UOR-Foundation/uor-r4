INDEX($refs[0][];.id) as $refs |
INDEX($inputs[0].rows[];.id) as $input |
INDEX($opens[0][];.id) as $opens |
INDEX($homes[0][];.id) as $homes |
INDEX($manifest[0][];.id) as $manifest |
if length != 128 or ([ $refs,$input,$opens,$homes,$manifest ] | any(.[]; length != 128))
then error("row coverage")
else
  map(. as $row | .id as $id | $refs[$id] as $ref | select($ref.intent == $intent) |
    if $ref == null or $row.prompt != $input[$id].prompt or
      $ref.home[0:2] != [$opens[$id].expected_token_id,$opens[$id].expected_successor_token_id // 2097] or
      $row.prompt[$homes[$id].home_entry_start:$homes[$id].home_value_end+1] != $ref.home[3:] or
      $ref.home[-1] != 16 or
      $row.baseline.passes[-1].discarded != false or
      $row.baseline.reply != $row.baseline.passes[-1].reply
    then error("invalid reference, strict prompt or retained pass: "+$id)
    else {id:$id,pair:$ref.pair,intent:$intent,wording:$ref.wording,prompt:$row.prompt,
      cohort:(if $row.baseline.passes[0].post_job.global_history==[0,0,1432216,339111936,0,0,0,1] then "recovered"
              elif $row.baseline.passes[0].post_job.global_history==[0,0,1432256,33558528,0,0,0,1] then "passing"
              else error("unknown history cohort")
              end),
      job:$ref.job,home:$ref.home,home_value:$manifest[$id].home_value,
      assistant_start:$opens[$id].expected_source_offset,home_start:$homes[$id].home_entry_start,
      passes:[$row.baseline.passes[] | {reply,steps,discarded}]}
    end)
  | if length != 64 or (map(.id)|unique|length) != 64 then error("intent coverage") else . end
end
