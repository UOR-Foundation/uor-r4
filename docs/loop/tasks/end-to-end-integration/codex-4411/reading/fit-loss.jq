# Aggregate losses logged during fitting, before each stock parameter update.
def need($ok;$msg): if $ok then . else error($msg) end;
need(length==768 and ($tape|length)==24;"incomplete fit") |
need(([$tape[].group_id]|unique|length)==24;"duplicate training group") |
[to_entries[]|.key as $k|.value as $s|
  $tape[(($k%24)+(($k/24)|floor))%24] as $g |
  need($s.step==$k+1 and $s.group==$g.group_id and ($s.loss|type)=="number" and
       $s.loss>=0 and ($s.loss|floor)==$s.loss and
       $s.supervised_ids==([$g.lanes[].response_mask|add]|add);"wrong training tape or step") |
  $s] as $steps |
[$steps[:24][]|{key:.group,value:.loss}]|from_entries as $start |
[$steps[-24:][]|.loss-$start[.group]] as $delta |
[range(32) as $epoch|$steps[$epoch*24:($epoch+1)*24]|
  {epoch:($epoch+1),loss:(map(.loss)|add),targets:(map(.supervised_ids)|add)}] as $ep |
need(all($ep[];.targets==654);"target count changed") |
{arm:$arm,cohort:"TRAIN",step_ledger_sha256:$ledger,
 epochs:$ep,article_groups_lower_final_pass:([$delta[]|select(.<0)]|length),
 article_groups_equal_final_pass:([$delta[]|select(.==0)]|length),
 article_groups_higher_final_pass:([$delta[]|select(.>0)]|length),
 loss_reduction_first_to_last_percent:(100*($ep[0].loss-$ep[-1].loss)/$ep[0].loss)}
