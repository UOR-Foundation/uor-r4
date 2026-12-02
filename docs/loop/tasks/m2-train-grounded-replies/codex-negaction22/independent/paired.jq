def n(f): map(select(f))|length;
def census(f): group_by(f)|map({key:(.[0]|f),rows:length});
def arms: ["clause","action-buffer","global-negator","bound-negator","carry-stop","carry-home"];
def direction($arm;$phase):
  map(.arms[$arm][$phase]) as [$home,$stop] |
  if $home.winner==null or $stop.winner==null then "unreached"
  elif $home.winner.form==$stop.winner.form then "same"
  elif $home.branch_exact and $stop.branch_exact then "desired"
  else "reversed" end;
def pairs($arm;$phase):
  group_by(.pair)|map(select((map(.intent)|sort)==["continue","stop"])|sort_by(.intent)) |
  {pairs:length, physical_direction:census(direction($arm;$phase)),
   desired_both_written:n(direction($arm;$phase)=="desired" and
      .[0].arms[$arm][$phase].written_state=="home" and .[1].arms[$arm][$phase].written_state=="stop"),
   desired_both_consumed:n(direction($arm;$phase)=="desired" and
      .[0].arms[$arm][$phase].state=="home" and .[1].arms[$arm][$phase].state=="stop"),
   both_eos:n(all(.[];.arms[$arm][$phase].exact))};
def compared($arm;$phase;$other):
  {gain_eos:n(.arms[$arm][$phase].exact and (.arms[$other][$phase].exact|not)),
   loss_eos:n((.arms[$arm][$phase].exact|not) and .arms[$other][$phase].exact),
   gain_branch:n(.arms[$arm][$phase].branch_exact and (.arms[$other][$phase].branch_exact|not)),
   loss_branch:n((.arms[$arm][$phase].branch_exact|not) and .arms[$other][$phase].branch_exact),
   changed_physical_winners:n(.arms[$arm][$phase].winner!=null and .arms[$other][$phase].winner!=null and
                           .arms[$arm][$phase].winner.form!=.arms[$other][$phase].winner.form)};
def counts($arm;$phase):
  . as $rows |
  {rows:length,
   positive_stop_written_true:n(.intent=="stop" and .arms[$arm][$phase].written_state=="stop"),
   positive_stop_written_false:n(.intent=="continue" and .arms[$arm][$phase].written_state=="stop"),
   positive_stop_consumed_true:n(.intent=="stop" and .arms[$arm][$phase].state=="stop"),
   positive_stop_consumed_false:n(.intent=="continue" and .arms[$arm][$phase].state=="stop"),
   stop_by_abstention_true:n(.intent=="stop" and .arms[$arm][$phase].state=="abstain" and .arms[$arm][$phase].token==1),
   stop_by_abstention_false:n(.intent=="continue" and .arms[$arm][$phase].state=="abstain" and .arms[$arm][$phase].token==1),
   exact_eos:n(.arms[$arm][$phase].exact), reached:n(.arms[$arm][$phase].reached),
   immediate_correct:n(.arms[$arm][$phase].branch_exact),
   retries:n((.arms[$arm]|length)==2),
   terminal:(map(.arms[$arm][$phase])|census(.terminal)),
   first_errors:(map(.arms[$arm][$phase]|.wrong|select(.!=null))|census([.index,.relative,.expected,.actual])),
   diagnostics:(map(.arms[$arm][$phase].interpretation|select(.!=null))|
      census([.disposition,.action_exact,.negator_exact,.expected_binding,.actual_binding,.applied_polarity])),
   vs_clause:compared($arm;$phase;"clause"), vs_unsigned:compared($arm;$phase;"action-buffer"),
   vs_global:compared($arm;$phase;"global-negator"), pairs:pairs($arm;$phase)};
def slice:
  . as $rows |
  arms|map(. as $arm|{arm:$arm,first:($rows|counts($arm;0)),retained:($rows|counts($arm;-1))});
def subgroup(f):
  group_by(f)|map({key:(.[0]|f),arms:slice});
{overall:slice, ranges:census([.locator.status,.locator.range_exact,.locator.action_covered,.locator.negator_covered]),
 by_intent:subgroup(.intent),by_ending:subgroup(.ending),by_family:subgroup(.family),
 by_wording:subgroup(.wording),by_intent_ending:subgroup([.intent,.ending]),
 by_intent_wording:subgroup([.intent,.wording]),by_action:subgroup(.expected_action)}
