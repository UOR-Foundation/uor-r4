include "physical";
include "guard";
include "reference";
include "value";

def true_eos($p):
  ($p.terminal=="eos" and $p.reply[-1]==1 and ($p.reply|n(.==1))==1 and
   $p.steps[-1].emitted==1 and $p.steps[-1].raw[-1]==1 and
   $p.steps[-1].source==null and
   ($p.steps[-1].action=="native_eos" or $p.steps[-1].action=="released"));

def phase_at($g;$at):
  first([$g.job,$g.home,$g.third,$g.fourth][] |
    select(.!=null and .start<=$at and $at<=.period) |
    (if .start==0 then "first_job"
     elif .start==$g.home.start then "second_home"
     elif .start==$g.third.start then "third_job" else "fourth_home" end) +
    (if $at<.value_start then "_opening" elif $at==.period then "_period" else "_value" end)) //
    (if $at==(($g.expected|length)-1) then "required_eos" else "past_required_eos" end);

def observed($g;$p;$at):
  {offset:$at,phase:phase_at($g;$at),actual:tok($p.reply[$at]),expected:tok($g.expected[$at]),
   actual_source:$p.steps[$at].source,expected_source:$g.copy[$at],
   action:$p.steps[$at].action,terminal:$p.terminal};

def region_score($g;$p;$r):
  if $r==null then null
  else
    (all(range($r.value_start;$r.period+1); . as $i |
      $p.reply[$i]==$g.expected[$i] and $p.steps[$i].source==$g.copy[$i])) as $addressed |
    {opening:($p.reply[$r.start:$r.value_start]==$g.expected[$r.start:$r.value_start]),
     opening_tokens:[$p.reply[$r.start:$r.value_start][]|tok(.)],
     opening_observations:[range($r.start;$r.value_start)|observed($g;$p;.)],
     value:($p.reply[$r.value_start:$r.period+1]==$g.expected[$r.value_start:$r.period+1]),
     physical_value:$addressed,
     period:observed($g;$p;$r.period),
     continues_from_original:(all(range($r.value_start+1;$r.period+1); . as $i |
       $p.steps[$i].incoming_cursor==($g.copy[$i]-1) and $p.steps[$i].lookup_cursor==($g.copy[$i]-1))),
     physical_period:($p.steps[$r.period].source==$r.last_source and $p.reply[$r.period]==16),
     period_armed:($p.steps[$r.period].release_armed==true),
     expected_span:[$r.first_source,$r.last_source]}
  end;

def pass_score($w;$g;$p):
  ($g.third.period+1) as $at |
  ($p.steps[$at]) as $step |
  ($p.third_job_action_receipt) as $receipt |
  (first($p.job_value_entry_receipt.lookups[]?|select(.index==$at)) // null) as $post |
  ($receipt.ordinary.held_winner//$receipt.ordinary.ladder_winner//
   $post.held_winner//$post.ladder_winner) as $ordinary |
  (released_at($w;$p;$g.third.value_start;endpoint($w;"job"))) as $released |
  (([$g.expected,$p.reply]|map(length)|max)) as $len |
  first_index($len; . as $i | $g.expected[$i]!=$p.reply[$i]) as $text |
  first_index($g.copy|length; . as $i | $g.copy[$i]!=null and $g.copy[$i]!=$p.steps[$i].source) as $source |
  true_eos($p) as $eos |
  region_score($g;$p;$g.fourth) as $fourth |
  {reply:$p.reply,reply_tokens:[$p.reply[]|tok(.)],terminal:$p.terminal,steps:($p.steps|length),
   literal_exact:($eos and $text==null),
   original_address_exact:($eos and $text==null and $source==null),
   first_wrong_token:(if $text==null then null else observed($g;$p;$text) end),
   first_wrong_source:(if $source==null then null else observed($g;$p;$source) end),
   eos:{emitted:$eos,observed_offset:(if $eos then ($p.reply|length)-1 else null end),
     expected_offset:(($g.expected|length)-1),
     at_required_offset:($eos and ($p.reply|length)==($g.expected|length)),
     early:($eos and ($p.reply|length)<($g.expected|length)),
     late:($eos and ($p.reply|length)>($g.expected|length)),missing:($eos|not),
     expected_offset_observation:observed($g;$p;($g.expected|length)-1)},
   copy:{first_job:region_score($g;$p;$g.job),second_home:region_score($g;$p;$g.home),
     third_job:region_score($g;$p;$g.third),fourth_home:$fourth},
   boundary:(observed($g;$p;$at)+
     {third_release:$released,decision_attempted:($released and ($step!=null or $p.exhaustion.index==$at)),
      copied_period:$p.steps[$at-1].source,release_armed:$p.steps[$at-1].release_armed,
      incoming_cursor:($step.incoming_cursor//$p.exhaustion.incoming_cursor),
      lookup_cursor:($step.lookup_cursor//$p.exhaustion.lookup_cursor),
      ordinary_token:tok($ordinary.token),ordinary_source:$ordinary.source,
      raw:$step.raw,proposal_raw:$step.proposal_raw,predecessor_lookup:$post,receipt:$receipt,
      kind:(if ($released|not) then "unreached"
            elif $step==null and $p.terminal=="cap" then "cap"
            elif $step==null then "exhausted"
            elif $step.emitted==1 and $eos then "eos"
            elif $step.emitted==617 then "home_opener"
            else "other" end)}),
   fourth_failure:
     (if $fourth==null then null
      elif ($released|not) then "third_release"
      elif ($fourth.opening|not) then "fourth_opening"
      elif ($fourth.value|not) then "fourth_value_text"
      elif ($fourth.physical_value|not) then "fourth_value_source"
      elif ($eos|not) or ($p.reply|length)!=($g.expected|length) then "fourth_eos"
      else null end),
   discarded:$p.discarded,mismatch_retry:$p.mismatch_retry,exhaustion_retry:$p.exhaustion_retry};

def arm_score($w;$g;$r;$state):
  [$r.passes[]|pass_score($w;$g;.)] as $attempts |
  {state:$state,attempts:($attempts|length),retries:([($attempts|length)-1,0]|max),
   steps:([$attempts[].steps]|add//0),first:($attempts[0]//null),
   returned:($attempts[-1]//null),passes:$attempts};

def stock_score($w;$g):
  {reply:$w.stock_reply,terminal:$w.stock_stop} as $p |
  first_index(([$g.expected,$p.reply]|map(length)|max); . as $i | $g.expected[$i]!=$p.reply[$i]) as $i |
  $p + {literal_exact:($p.terminal=="eos" and $p.reply[-1]==1 and $i==null),
        first_wrong_token:(if $i==null then null else observed($g;$p;$i) end)};
