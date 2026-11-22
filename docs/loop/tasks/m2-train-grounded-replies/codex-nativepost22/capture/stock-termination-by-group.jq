INDEX($physical[0].records[]; .id) as $records |
map(. as $label | $records[$label.id] as $record |
  if $record == null then error("missing physical stock row: " + $label.id)
  else {ending, intent, stop:$record.second_stop, tokens:$record.second_reply_tokens}
  end) |
group_by([.ending,.intent]) |
map({
  ending:.[0].ending, intent:.[0].intent, rows:length,
  eos:(map(select(.stop=="eos"))|length),
  capped:(map(select(.stop=="max_tokens" and .tokens==48))|length),
  token_range:(map(.tokens)|[min,max])
}) |
if length == 4 and all(.[]; .rows==64 and .eos+.capped==64)
then .
else error("incomplete stock terminal coverage")
end
