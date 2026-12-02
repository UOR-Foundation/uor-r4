def require($ok; $message): if $ok then . else error($message) end;
def token($id):
  if $id == null then null
  elif $id == 1 then {id:$id,text:"EOS"}
  else {id:$id,text:($vocab[0][$id|tostring] | if . == null then null else gsub("Ġ";" ") end)}
  end;
def at($r;$p;$i):
  {offset:$i, expected:token($r.expected[$i]), observed:token($p.reply[$i]),
   expected_source:$r.copy[$i], observed_source:$p.steps[$i].source,
   incoming_cursor:$p.steps[$i].incoming_cursor, lookup_cursor:$p.steps[$i].lookup_cursor,
   release_armed:($p.steps[$i].release_armed == true), action:$p.steps[$i].action};
def span($r;$p;$start;$end):
  if $start == null or $end == null then null else
    ($start+3) as $value |
    {opening:($p.reply[$start:$value] == $r.expected[$start:$value]),
     literal:($p.reply[$value:($end+1)] == $r.expected[$value:($end+1)]),
     physical:(all(range($value;$end+1); . as $i |
       $p.reply[$i] == $r.expected[$i] and $r.copy[$i] != null and $p.steps[$i].source == $r.copy[$i])),
     contradictory_source:(any(range($value;$end+1); . as $i |
       $p.steps[$i].source != null and $p.steps[$i].source != $r.copy[$i])),
     period:at($r;$p;$end), value_entry:at($r;$p;$value),
     observations:[range($value;$end+1)|at($r;$p;.)]}
  end;
def score($r;$p;$has_steps):
  ($r.expected|length) as $expected_count |
  ($p.reply|length) as $observed_count |
  ($expected_count-1) as $eos_at |
  (first(range([$expected_count,$observed_count]|max) | . as $i |
    select($p.reply[$i] != $r.expected[$i]) | at($r;$p;$i)) // null) as $first_wrong |
  ([$p.reply | to_entries[] | select(.value==1) | .key]) as $eos |
  ($p.terminal == "eos" and $eos == [$observed_count-1] and
    (if $has_steps then ($p.steps[-1].emitted==1 and $p.steps[-1].source==null) else true end)) as $true_eos |
  (span($r;$p;($r.home_period+1);$r.third_period)) as $third |
  (span($r;$p;($r.third_period+1);$r.fourth_period)) as $fourth |
  (first(range($expected_count)|. as $i|
    select($r.copy[$i]!=null and $p.steps[$i].source!=$r.copy[$i])|at($r;$p;$i)) // null) as $wrong_source |
  {
    literal_exact:($first_wrong==null and $true_eos),
    original_address_exact:(if $has_steps then $first_wrong==null and $true_eos and $wrong_source==null else null end),
    first_wrong_token:$first_wrong,first_wrong_source:(if $has_steps then $wrong_source else null end),
    observed_ids:$p.reply, terminal:$p.terminal,
    eos:{at:$eos, expected_at:$eos_at, observed_at_expected:at($r;$p;$eos_at),
         valid_terminal:$true_eos,early:any($eos[];. < $eos_at),
         late:any($eos[];. > $eos_at),missing:($eos==[]),extra_token:($observed_count>$expected_count or
         ($p.reply[$eos_at]!=null and $p.reply[$eos_at]!=1))},
    steps:(if $has_steps then ($p.steps|length) else null end), tokens:$observed_count,
    discarded:$p.discarded, mismatch_retry:$p.mismatch_retry, exhaustion_retry:$p.exhaustion_retry,
    first_job:span($r;$p;0;$r.first_period),
    second_home:span($r;$p;($r.first_period+1);$r.home_period),
    third_job:$third,
    third_transition:at($r;$p;($r.third_period+1)),
    fourth_home:$fourth, fourth_release:(
      if $fourth==null then null
      else {boundary_reached:($third.physical and $third.period.release_armed),
            opening:$fourth.opening, matched_through_period:($fourth.opening and $fourth.literal),
            physical_through_period:$fourth.physical,
            contradictory_source:$fourth.contradictory_source,
            wrong_period:($fourth.period.observed != null and $fourth.period.observed.id != 16),
            early_period:any($fourth.observations[];
              .offset<$r.fourth_period and .observed.id==16),
            native_or_gate_eos:($p.steps[$r.fourth_period+1].action),
            diagnostic_eos:($p.steps[$r.fourth_period+1].action=="fourth_home_eos"),
            early_divergence:($first_wrong != null and $first_wrong.offset < $r.fourth_period),
            period_release_armed:$fourth.period.release_armed,
            after_period:at($r;$p;($r.fourth_period+1)),receipt:$p.fourth_home_transfer_receipt}
      end)
  };
def writer($r;$row):
  ($row.passes | length) as $count |
  require($count > 0 and ($row.passes[-1].reply==$row.reply) and ($row.passes[-1].terminal==$row.terminal) and
    all($row.passes[]; . as $p |
      ($p.reply|length)<=48 and ($p.steps|map(.emitted))==$p.reply and
      ($p.steps|to_entries|all(.[];.key==.value.index)) and
      ($p.terminal=="eos")==($p.reply[-1]==1) and
      all($p.steps[]; . as $step |
        .source==null or (($r.prompt+$p.reply[:$step.index])[$step.source]==$step.emitted))); "invalid emitted receipts on "+$r.id) |
  {attempts:$count,retries:($count-1),first:score($r;$row.passes[0];true),
   returned:score($r;$row.passes[-1];true),pass_steps:[$row.passes[]|.steps|length],
   all_passes:[$row.passes[]|score($r;.;true)]};
if $calibration then
  .[] | {id,actual:score(.ref;.pass;true),expect}
else
  .rows as $refs |
  require(($refs|length)==64 and ($refs|map(.id)|unique|length)==64 and
    ($refs|map(.release_action=="stop")|map(select(.))|length)==32 and
    all($refs[];.reached and .expected[-1]==1 and (.expected|length)<=48);
    "incomplete issued panel") |
  require(all($arms[0][]; (.[1].rows|map(.id))==($refs|map(.id))); "writer rows differ from issued IDs") |
  ($arms[0]|map([.[0],(.[1].rows|INDEX(.id))])) as $by_arm |
  [$refs[]| . as $r |
    reduce $by_arm[] as [$name,$rows]
      ({}; .[$name]=writer($r;$rows[$r.id])) as $graded |
    (if $r.release_action=="stop" then "-stop" else "" end) as $suffix |
    ([$by_arm[]|select(.[0]|if $suffix=="-stop" then endswith($suffix) else endswith("-stop")|not end)]) as $matched |
    {id,pair,conditions,release_action,expected:[$r.expected[]|token(.)],expected_sources:.copy,
     original_sources:.sources,third_period,fourth_period,stock:
       score($r;{reply:$r.stock_reply,terminal:$r.stock_stop};false),
       arms:($graded|with_entries(select(.key | if $suffix=="-stop" then endswith($suffix) else endswith("-stop")|not end)|.key|=rtrimstr("-stop"))),
       opposite_action:($graded|with_entries(select(.key | if $suffix=="-stop" then endswith($suffix)|not else endswith("-stop") end)|.key|=rtrimstr("-stop"))),
       unchanged_prefixes:(
         [$matched[]|.[1][$r.id].passes[0].steps[:($r.third_period+1)]]|unique|length==1),
       unchanged_stop:(
         if $r.release_action=="stop"
         then ([$matched[]|.[1][$r.id].passes|map(del(.fourth_home_transfer_receipt))]|unique|length==1)
         else null end)}]
end
