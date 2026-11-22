include "bank";
def enforce($ok;$message): if $ok then . else error($message) end;
($strict[0].rows|INDEX(.id)) as $packet |
($stock[0]|INDEX(.id)) as $stock_by_id |
($baseline[0]|INDEX(.id)) as $baseline_by_id |
map(. as $row |
  $packet[$row.id].prompt as $prompt |
  ($stock_by_id[$row.id].history_tokens+4) as $start |
  (($prompt|length)-6) as $end |
  votes($prompt;[range($start;$end)];$keys[0]) as $baseline_vote |
  .passes |= map(. as $p |
    ($baseline_by_id[$row.id].passes|map(select(.phase==$p.phase))|first) as $frozen |
    .instruction_carry as $carry | .third_period as $physical |
    $physical.state_lookup as $lookup | $physical.instruction_read as $read |
    $lookup.winner as $winner |
    enforce(($carry.feature|del(.stop_matches,.home_matches))==($baseline_vote|del(.state,.stop_matches,.home_matches)) and
      ($carry.feature.stop_matches|sort)==$baseline_vote.stop_matches and
      ($carry.feature.home_matches|sort)==$baseline_vote.home_matches and
      $carry.written_state==$baseline_vote.state and $carry.live==null;
      "disabled preserves original unsuppressed whole-role vote "+$row.id) |
    enforce(($p.has_same_phase_control|not) or $p.prefix_parity;
      "disabled preserves physical prefix "+$row.id) |
    if .reached then
      enforce($carry.consume=={index:($p.period.index+1),before:$baseline_vote.state,state:"abstain"} and
        $carry.reset_unconsumed==false and $read.state=="abstain";
        "disabled explicitly consumes abstain "+$row.id) |
      enforce(($physical.placements|length)==2 and ($lookup.rows|length)==2 and
        ($frozen==null or $physical.placements==$frozen.third_period.placements) and
        all($physical.placements[];. as $placed |
          .status=="installed" and [.right,.wrong]==[2,0] and
          any($lookup.rows[];.form==$placed.form and .present and
            [.history,.tail,.empty]==[$placed.history,$placed.tail,$placed.empty] and
            (.entries|length)==1 and
            any(.entries[];[.entry,.status,.right,.wrong]==[$placed.entry,"qualified",2,0])));
        "disabled preserved both examined 2:0 rows "+$row.id) |
      enforce(($lookup.rows|map(.form))==$read.carrier_order and $read.scan_across and
        $read.winner.installed_row and $read.winner.rank==0 and
        $winner.form==$read.winner.form and $winner.form==$read.carrier_order[0] and
        [$winner.token,$read.winner.token,$physical.actual_token,.step.emitted]==[1,1,1,1] and
        .fourth_home.gate.status=="control_row_did_not_win";
        "disabled abstention chooses actual stop-first row "+$row.id)
    else
      enforce($carry.consume==null and $carry.reset_unconsumed;
        "disabled explicitly discards unconsumed state "+$row.id)
    end |
    {phase,exact,terminal,wrong,reached,winner:$winner,written:$carry.written_state,state:$carry.consume.state}
  ) |
  {id,intent,ending,wording,pair,passes})
