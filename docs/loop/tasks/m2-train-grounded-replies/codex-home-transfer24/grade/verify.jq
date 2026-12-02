def require($ok;$why): if $ok then . else error($why) end;
($labels[0].rows | INDEX(.id)) as $refs |
$grade_rows[0] as $scores |
($scores | INDEX(.id)) as $by_id |
.rows as $raw |
require(($raw|map(.id)) == ($scores|map(.id)); "grade coverage differs from raw "+$arm) |
[$raw[] | .id as $id | $refs[$id] as $r | $by_id[$id] as $s |
  (if $r.release_action==$intent then $s.arms[$arm] else $s.opposite_action[$arm] end) as $grade |
  require((.passes|length)==$grade.attempts; "attempt count changed " + $id) |
  . as $row |
  [range(.passes|length) as $i | $row.passes[$i] as $pass | $grade.all_passes[$i] as $g |
    require(([$pass.steps[].raw[22]]==$pass.reply) and ($pass.reply==$g.observed_ids) and
      $g.steps==($pass.steps|length) and all($pass.steps[];
        (if .raw[21]==4294967295 then null else .raw[21] end)==.source);
      "raw terminal, token or address word disagrees " + $id) |
    require(($pass.terminal=="eos")==($pass.steps[-1].raw[22]==1) and
      ($g.eos.valid_terminal==($pass.terminal=="eos" and $pass.steps[-1].raw[21]==4294967295));
      "EOS receipt disagrees with last raw step " + $id) |
    ($r.third_period+4) as $offset |
    ($r.fourth_period+1) as $end |
    require($r.fourth_period==null or
      $g.fourth_release.physical_through_period==
      ([$pass.steps[$offset:$end][]|[.raw[22],.raw[21]]]==
       [range($offset;$end) | [$r.expected[.],$r.copy[.]]]);
      "physical grade disagrees with original address range " + $id) |
    require(($g.fourth_release.physical_through_period|not) or
      all(range($offset+1;$end); . as $i |
        $pass.steps[$i].incoming_cursor==$r.copy[$i]-1 and
        $pass.steps[$i].lookup_cursor==$r.copy[$i]-1);
      "physical fourth span lost the actual predecessor cursor " + $id) |
    require(all($pass.steps[]|select(.action=="fourth_home_eos"); . as $step |
      ($pass.fourth_home_transfer_receipt | .status=="verified_period" and
        .token_aligned_through_period and .first_wrong_source==null and .period_index==$step.index-1) and
      $step.raw[22]==1 and $step.raw[21]==4294967295 and
      $pass.steps[$step.index-1].raw[22]==16 and
      $step.index==($pass.steps|length)-1);
      "diagnostic EOS lacked verified original period " + $id) |
    {steps:($pass.steps|length), diagnostic_eos:([$pass.steps[]|select(.action=="fourth_home_eos")]|length)}]
] | flatten | {arm:$arm,intent:$intent,issued:($raw|length),attempts:length,steps:(map(.steps)|add),
  diagnostic_eos:(map(.diagnostic_eos)|add)}
