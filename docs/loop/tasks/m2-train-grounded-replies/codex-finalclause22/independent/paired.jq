def n(f): map(select(f)) | length;
def count_by(f): group_by(f) | map({key:(.[0]|f),rows:length});
def pair($arm;$phase):
  map(.arms[$arm][$phase]) as [$continue,$stop] |
  if $continue.winner == null or $stop.winner == null then "unreached"
  elif $continue.winner.form == $stop.winner.form then "same"
  elif $continue.branch_exact and $stop.branch_exact then "desired"
  else "reversed" end;
def stats($arm;$phase):
  . as $rows |
  {
    rows:length,
    positive_stop_correct:n(.intent=="stop" and .arms[$arm][$phase].written_state=="stop"),
    stop_consumed_correct:n(.intent=="stop" and .arms[$arm][$phase].state=="stop"),
    stop_consumed_false:n(.intent=="continue" and .arms[$arm][$phase].state=="stop"),
    positive_stop_false:n(.intent=="continue" and .arms[$arm][$phase].written_state=="stop"),
    abstained_stop_correct:n(.intent=="stop" and .arms[$arm][$phase].state=="abstain" and .arms[$arm][$phase].token==1),
    abstained_stop_false:n(.intent=="continue" and .arms[$arm][$phase].state=="abstain" and .arms[$arm][$phase].token==1),
    exact_gain_vs_whole:n(.arms.carry[$phase].exact==false and .arms[$arm][$phase].exact),
    exact_loss_vs_whole:n(.arms.carry[$phase].exact and .arms[$arm][$phase].exact==false),
    branch_gain_vs_whole:n(.arms.carry[$phase].branch_exact==false and .arms[$arm][$phase].branch_exact),
    branch_loss_vs_whole:n(.arms.carry[$phase].branch_exact and .arms[$arm][$phase].branch_exact==false),
    locator:(map(select(.locator!=null)|.locator) | count_by([.status,.range_exact,.token_range_exact,.negation_in_clause,.negation_retained,.home_retained])),
    pairs:(group_by(.pair) |
      if all(.[];(map(.intent)|sort)==["continue","stop"]) then
        map(sort_by(.intent)) |
        {pairs:length, winner_direction:count_by(pair($arm;$phase)),
         desired_both_positive:n(pair($arm;$phase)=="desired" and
           .[0].arms[$arm][$phase].written_state=="home" and .[1].arms[$arm][$phase].written_state=="stop"),
         both_exact:n(all(.[];.arms[$arm][$phase].exact)),
         both_exact_gain:n((all(.[];.arms.carry[$phase].exact)|not) and all(.[];.arms[$arm][$phase].exact)),
         both_exact_loss:n(all(.[];.arms.carry[$phase].exact) and (all(.[];.arms[$arm][$phase].exact)|not))}
      else error("unpaired input") end)
  };
def window:
  . as $rows |
  ["carry","clause","disabled","carry-stop","carry-home"] |
  map(. as $arm | {arm:$arm,first:($rows|stats($arm;0)),retained:($rows|stats($arm;-1))});
{overall:window, by_wording:(group_by(.wording)|map({wording:.[0].wording,arms:window})),
 by_subgroup:(group_by(.subgroup)|map({subgroup:.[0].subgroup,arms:window}))}
