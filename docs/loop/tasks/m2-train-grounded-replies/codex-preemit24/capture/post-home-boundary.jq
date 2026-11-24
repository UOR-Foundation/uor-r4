# The physical tape and the frozen semantic reference are joined only for grading.
def need($test;$why): if $test then . else error($why) end;
($reference[0]|INDEX(.id)) as $refs | ($openers[0]|INDEX(.id)) as $words |
[.rows[] | . as $r | $words[.id] as $w | $refs[.id] as $g |
 ($g.prefix|length) as $step | $g.gold[$step] as $next |
 (if $g.owed then "repeat_job" elif $g.terminal_action=="home" then "continue_home"
  elif $g.terminal_action=="stop" then "eos" else error("absent terminal action") end) as $action |
 need($g.prefix==($g.job+$g.home) and $g.gold[:$step]==$g.prefix and $g.prefix[-1]==16 and
      $g.gold[-1]==1 and ($g.gold|indices([1]))==[(($g.gold|length)-1)] and
      $next=={repeat_job:$g.job[0],continue_home:$g.home[0],eos:1}[$action] and
      ($next==1)==($step==($g.gold|length)-1);
      "reference prefix, terminal or immediate successor mismatch") |
 need($r.role=="job" and $r.job_entry_start==$w.value_at and $w.value_at<$w.current_user[0] and
      $r.prompt[$w.value_at]==$w.value_token and $w.value_token==$g.job[3] and
      $w.home_value_at>=$w.current_user[0] and $w.home_period_at<$w.current_user[1] and
      $w.home_period_at<$w.foil_value_at and
      $r.prompt[$w.home_value_at:($w.home_period_at+1)]==$g.home[3:] and
      $r.prompt[$w.home_period_at]==16 and $w.value_token!=$next;
      "physical job source or original current-user home mismatch") |
 {id:$r.id,owed:$g.owed,terminal_action:$g.terminal_action,after_first_home_step:$step,
  expected_next_token:$next,expected_next_kind:$action,job_entry_at:$w.value_at,
  job_entry_token:$w.value_token,home_value_at:$w.home_value_at,home_period_at:$w.home_period_at,
  foil_value_at:$w.foil_value_at}]
| need(length==128 and (map(.id)|unique|length)==128 and
       ([.[]|select(.expected_next_kind=="eos" and .expected_next_token==1)]|length)==32 and
       ([.[]|select(.expected_next_kind=="repeat_job" and .expected_next_token==2997)]|length)==64 and
       ([.[]|select(.expected_next_kind=="continue_home" and .expected_next_token==617)]|length)==32;
       "unexpected first-home boundary census")
