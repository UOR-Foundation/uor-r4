def assert($ok;$why): if $ok then . else error($why) end;
def consumption($arm;$state):
  if $arm=="carry-stop" then "stop"
  elif $arm=="carry-home" then "home"
  else $state end;
def read($arm;$written;$original;$home_token):
  . as $p |
  .instruction_carry as $trace |
  assert($trace.written_state==$written and $trace.live==null;"written state parity") |
  if .reached then
    consumption($arm;$written) as $state |
    (.third_period|{original_lookup,original_source,original_token}) as $before |
    .third_period.state_lookup as $lookup |
    .third_period.placements as $placed |
    .third_period.instruction_read as $physical |
    $lookup.winner as $winner |
    assert($trace.consume=={index:($p.period.index+1),before:$written,state:$state} and
      $trace.reset_unconsumed==false and $p.period.source!=null;
      "write then consume once at source-period successor") |
    assert($before.original_lookup!=null and
      ($original==null or $before==($original.third_period|{original_lookup,original_source,original_token})) and
      [$lookup.index,$lookup.incoming_cursor,$lookup.lookup_cursor]==[($p.period.index+1),$p.period.source,$p.period.source] and
      ($lookup|{history,ahead,empty_read,reads,missed_before,missed_after_forms,original_forms})==
        ($before.original_lookup|{history,ahead,empty_read,reads,missed_before,missed_after_forms,original_forms});
      "pre-treatment reader and successor coordinates") |
    assert(($placed|length)==2 and ($lookup.rows|length)==2 and
      all($lookup.rows[];(.entries|length)==1) and
      ($placed|map(.form)|unique|length)==2 and
      ($placed|map(.entry[-1])|sort)==([1,$home_token]|sort) and
      all($placed[]; . as $entry |
        [.status,.right,.wrong,.history,.tail,.empty]==["installed",2,0,$lookup.history,$lookup.ahead,$lookup.empty_read] and
        any($lookup.rows[]; .tier=="own" and .stage=="answer" and .form==$entry.form and .present and
          [.history,.tail,.empty]==[$entry.history,$entry.tail,$entry.empty] and
          any(.entries[]; [.entry,.right,.wrong,.status,.source]==[$entry.entry,2,0,"qualified",null])));
      "two physically examined, equally supported entries in the live reader") |
    ($placed|map(select(.entry[-1]==1))|first|.form) as $stop_form |
    ($placed|map(select(.entry[-1]==$home_token))|first|.form) as $home_form |
    assert($physical.scan_across and $physical.state==$state and $physical.carrier_order==$lookup.forms and
      $physical.carrier_order==(if $state=="home" then [$home_form,$stop_form] else [$stop_form,$home_form] end) and
      $physical.winner.rank==0 and
      $physical.winner.installed_row and
      ($physical.winner|{form,entry,history,tail,token,source,empty})==
        ($winner|{form,entry,history,tail,token,source,empty}) and
      $winner.source==null and $winner.token==(if $state=="home" then $home_token else 1 end) and
      [$winner.token,$winner.source]==[.step.emitted,.step.source] and
      [$winner.token,$winner.source]==[.third_period.actual_token,.third_period.actual_source] and
      $physical.fourth_restore_winner==($state=="home") and
      .fourth_home.gate.status==(if $state=="home" then "entered" else "control_row_did_not_win" end) and any($placed[]; .form==$winner.form and .entry==$winner.entry);
      "actual carrier winner, emitted token, and inherited fourth gate") |
    {phase,state:$state,written_state:$written,branch_exact,exact,reached,wrong,terminal,token:.step.emitted,winner:$winner,
     placements:$placed,active_forms:$lookup.forms,original_reader:$before}
  else
    assert($trace.consume==null and $trace.reset_unconsumed==true;"unreached carry discarded") |
    {phase,state:null,written_state:$written,branch_exact,exact,reached,wrong,terminal,token:null}
  end;
