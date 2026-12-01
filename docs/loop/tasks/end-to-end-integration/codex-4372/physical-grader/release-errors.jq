# Descriptive localization on sealed GPU A histories. Invoke jq -n -f.
reduce inputs as $row ({total:0,selected_eos:0,wrong_group:0,wrong_group_with_eos_first_within_group:0,
                       correct_group_wrong_fine:0,wrong_elected_ids:{}};
  $row.a.native as $n | $n.own as $target |
  if $target.token != 1 or $n.emitted != [$n.first.greedy_token]
    or $target.admitted != ($n.first.greedy_coarse==$target.cell)
  then error("malformed native release election") else . end |
  .total+=1 |
  if $n.first.greedy_token == 1 then
    if $target.admitted and $target.admitted_within_cell_rank==1 then .selected_eos+=1
    else error("inconsistent EOS election") end
  else
    .wrong_elected_ids[$n.first.greedy_token|tostring]+=1 |
    if $target.admitted then .correct_group_wrong_fine+=1
    else .wrong_group+=1 |
      if $target.diagnostic_within_cell_rank==1 then .wrong_group_with_eos_first_within_group+=1 else . end
    end
  end)
| if .total!=177 or .total!=(.selected_eos+.wrong_group+.correct_group_wrong_fine)
  then error("incomplete release census") else . end
