($grades[0].rows | map({key: .id, value: .}) | from_entries) as $by_id
| [
    .[] | $by_id[.id] as $grade | .nothing.passes[0] as $pass
    | select($grade.intent == "stop" and $pass.discarded and $pass.reply == $grade.gold)
    | {id, wording: $grade.wording, reply:$pass.reply, terminal:$pass.terminal, miss_events:$pass.miss_events}
  ]
| if length == 32 then . else error("historical exact discarded stop cohort changed") end
