def normalized: .baseline.passes |= map(.role_handoff |= del(.mode,.relation));
($frozen[0]|INDEX(.id)) as $baseline |
[.[] as $row |
  $baseline[$row.id] as $old |
  ($old.baseline.passes[0].role_handoff.key_recovery.status=="consumed") as $active |
  select($mode=="relation-wrong" or ($active|not)) |
  {id:$row.id,active:$active,equal:(($row|normalized)==($old|normalized))}]
| if all(.[];.equal) then {mode:$mode,compared:length,active:(map(select(.active))|length),discordant:[]}
  else error({mode:$mode,discordant:(map(select(.equal|not)|.id))}|tostring) end
