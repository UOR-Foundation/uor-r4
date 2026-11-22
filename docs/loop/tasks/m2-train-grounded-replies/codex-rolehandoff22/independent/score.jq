def assert($ok;$why): if $ok then . else error($why) end;
def opposite($r): if $r=="job" then "home" else "job" end;
def role_for($id): if $id==2997 then "job" elif $id==617 then "home" else null end;
def form_for($r): if $r=="job" then 1223 elif $r=="home" then 1553 else null end;
def bounds($s;$r):
  if $r=="job" then [$s.job_value_start,$s.job_period_at] else [$s.home_value_start,$s.home_period_at] end;
def row_identity: {form,history,tail,empty};
def step_at($p;$at):
  $p.steps[$at] | if .==null then null else
  {index,emitted,source,incoming_cursor,lookup_cursor,action,form,form_index,entry,fallback,stock_token} end;
def inspect_span($p;$tape;$g;$s;$start;$role):
  bounds($s;$role) as [$left,$period] |
  $g[$role] as $ids | ($start+($ids|length)) as $end |
  $p.steps[$start:$end] as $steps |
  {role:$role,start:$start,opener:($p.reply[$start:$start+3]==$ids[:3]),
   text:($p.reply[$start:$end]==$ids),range:[$left,$period],entry:step_at($p;$start+3),
   addresses:($steps[3:]|map(.source)),
   walked:($steps[3:]|map(.incoming_cursor)),
   period:step_at($p;$end-1),
   physical:(($steps|map(.emitted))==$ids and
     ($steps[3:]|map(.source))==[range($left;$period+1)] and
     ($steps[3:]|map(.emitted))==$tape[$left:$period+1])};
def mismatch($p;$g;$roles):
  ([range(0; ([($p.reply|length),($g.gold|length)]|max)) |
    select($p.reply[.]!=$g.gold[.])][0]) as $at |
  if $at==null then null else
    ([0,($g[$roles[0]]|length),(($g[$roles[0]]+$g[$roles[1]])|length),
      ($g.prefix|length),($g.gold|length)-1]) as $starts |
    ([range(0;4)|select($at>=$starts[.] and $at<$starts[.+1])][0]) as $span |
    {offset:$at, expected:$g.gold[$at], actual:$p.reply[$at], step:step_at($p;$at),
     phase:(if $span==null then "eos"
       elif $at<$starts[$span]+3 then "sentence_"+(($span+1)|tostring)+"_opening"
       else "sentence_"+(($span+1)|tostring)+"_value_period" end)}
  end;
def opening_receipt($p;$arm;$id):
  $p.first_role as $reader | $reader.lookup as $look |
  $look.state_lookup as $lookup | $lookup.winner as $winner | $p.steps[0] as $step |
  ($look.placements|sort_by(.form)) as $original |
  ($lookup.effective_forms // $lookup.forms) as $forms |
  (if ($arm=="handoff-wrong" or $arm=="handoff-home") then "home"
   elif $arm=="role-eligible" or $arm=="role-handoff" or $arm=="handoff-key" or $arm=="handoff-bad-key" then $reader.inferred
   else null end) as $restricted |
  assert($reader!=null and ($original|map(.form))==[1223,1553] and
    all($original[]; . as $r | .wrong==0 and
      (if .status=="literal_absent" then .right==0 and .stored_slots==[]
       else .status=="stored" and .right>0 and
         any(.stored_slots[]; [.entry,.right,.wrong]==[$r.entry,$r.right,$r.wrong])
       end)) and
    ($original|map([.history,.tail,.empty])|unique|length)==1 and
    ($original|map(.entry))==[[1,0,0,0,2997],[1,0,0,0,617]] and
    $lookup.index==0;
    "opening native row receipts for "+$id) |
  assert($winner!=null and $lookup.outcome=="form" and
    [$winner.form,$winner.form_index,$winner.entry,$winner.token,$winner.source]==
    [$step.form,$step.form_index,$step.entry,$step.emitted,$step.source] and
    [$look.emitted_token,$look.emitted_source]==[$step.emitted,$step.source] and
    $winner.tier=="own" and $step.fallback==false and
    (if $restricted==null then ($forms|sort)==[1223,1553]
     else $forms==[form_for($restricted)] and $winner.form==form_for($restricted) end) and
    any($original[]; . as $row |
      [.form,.history,.tail,.entry]==[$winner.form,$winner.history,$winner.tail,$winner.entry] and
      any($lookup.rows[]; (. | row_identity)==($winner|row_identity) and
        .tier=="own" and .stage=="answer" and .present and
        any(.entries[]; .status=="qualified" and .entry==$row.entry and
          (if $row.empty==$winner.empty then .right==$row.right and .wrong==$row.wrong
           else $row.empty and ($winner.empty|not) and .right>0 and .wrong==0
           end))));
    "chosen opening must be a consulted original native row and bind to emitted step for "+$id) |
  {reader:($reader|{inferred,recognition,signals,scan_start,scan_end}), selected:role_for($step.emitted),
   restricted:$restricted, forms:$forms, chosen:$winner,
   chosen_support:([$lookup.rows[]|select((.|row_identity)==($winner|row_identity))|.entries[]|
     select(.entry==$winner.entry and .status=="qualified")|{entry,right,wrong}][0]),
   rows:($original|map({form,history,tail,empty,entry,right,wrong,stored_slots}))};
def signal_span($span;$tape;$start;$end):
  $span.token_start>=$start and $span.token_end<=$end and $span.token_start<$span.token_end and
  $span.token_ids==$tape[$span.token_start:$span.token_end] and
  $span.byte_first_in_token>=0 and $span.byte_end_in_last_token>0;
def reader_bound($reader;$tape;$s):
  [$reader.scan_start,$reader.scan_end]==[$s.history_tokens+4,($tape|length)-6] and
  all($reader.signals[]; signal_span(.anchor;$tape;$reader.scan_start;$reader.scan_end) and
    signal_span(.subject;$tape;$reader.scan_start;$reader.scan_end) and
    (.counterpart==null or signal_span(.counterpart;$tape;$reader.scan_start;$reader.scan_end))) and
  (if $reader.inferred==null then $reader.recognition!="recognized"
   else $reader.recognition=="recognized" and ($reader.signals|length)>0 and
     all($reader.signals[];.first==$reader.inferred)
   end);
def verify_pass($p;$phase;$count;$id):
  assert($p.empty_read==($phase==1) and $p.discarded==($phase<($count-1)) and
    ($p.steps|map(.index))==[range(0;($p.reply|length))] and ($p.steps|map(.emitted))==$p.reply and
    (($p.terminal=="eos")==($p.reply[-1]==1)) and all($p.reply[:-1][];.!=1) and
    $p.unresolved_missed==any($p.miss_events[];.resolution=="unresolved");
    "trace steps, retry stage and first EOS for "+$id);
def check_read($read;$p;$tape;$role):
  $p.steps[$read.index] as $step |
  [$read.source,$read.token,$read.incoming_cursor,$read.lookup_cursor]==
    [$step.source,$step.emitted,$step.incoming_cursor,$step.lookup_cursor] and
  $step.action==("role_"+$role+"_copy") and $tape[$read.source]==$read.token and
  $read.cursor==($read.source-1);
def check_copy($p;$tape;$captured;$role):
  $p.role_handoff as $h | $h[$role+"_entry"] as $entry |
  $h[$role+"_reads"] as $reads | $h[$role+"_period"] as $period |
  ($h.release.index // 0) as $release |
  (if $role=="home" then 3 else $release+3 end) as $start |
  bounds($captured;$role) as [$left,$right] |
  if $entry==null then ($reads|length)==0 and $period==null
  else
    $entry.index==$start and $entry.expected_source==$left and
    $entry.expected_token==$tape[$left] and
    ($entry.candidate_source==null or $entry.candidate_token==$tape[$entry.candidate_source]) and
    $entry.same_token==($entry.expected_token==$entry.candidate_token) and
    (if $entry.status=="authenticated" then
      $entry.span=={start:$left,period:$right} and $entry.candidate_source==$left
     else $entry.span==null and ($reads|length)==0
     end) and
    ($reads|map(.index))==[range($start;$start+($reads|length))] and
    ($reads|map(.source))==[range($left;$left+($reads|length))] and
    all($reads[]; check_read(.;$p;$tape;$role)) and
    all($reads[1:][];.incoming_cursor==.cursor and .lookup_cursor==.cursor) and
    (if $period==null then all($reads[];.token!=16)
     else $period==$reads[-1] and $period.source==$right and $period.token==16 end)
  end;
def real_release_row($look):
  $look.winner as $w |
  $w!=null and $w.form==1223 and $w.entry==[1,0,0,0,2997] and
  $w.source==null and $w.token==2997 and
  any($look.rows[]; [.form,.history,.tail,.empty,.tier]==[$w.form,$w.history,$w.tail,$w.empty,$w.tier] and
    .stage=="answer" and .present and any(.entries[];
      .entry==$w.entry and .source==null and .token==2997 and .status=="qualified" and .right>.wrong));
def valid_saved_key($p;$h):
  $h.key_recovery as $key |
  if $arm!="handoff-key" and $arm!="handoff-bad-key" then $key==null else
    (if $arm=="handoff-key" then 1223 else 1553 end) as $form |
    ($p.first_role.lookup.placements[]|select(.form==$form)) as $stored |
    $key.origin.index==0 and $key.origin.forms==[$form] and
    ($key.identity|del(.empty))==($stored|row_identity|del(.empty)) and
    ($key.origin.winner|row_identity)==$key.identity and
    ($key.identity.empty==$stored.empty or ($stored.empty and ($key.identity.empty|not))) and
    $key.origin.winner.tier=="own" and $key.origin.winner.entry==$stored.entry and
    any($key.origin.rows[]; (. | row_identity)==$key.identity and .tier=="own" and
      .present and any(.entries[]; .status=="qualified" and .entry==$stored.entry and
        (if $key.identity.empty==$stored.empty then .right==$stored.right and .wrong==$stored.wrong
         else .right>0 and .wrong==0 end))) and
    (if $h.release==null or $h.release.lookup.winner!=null then
      $key.status=="captured" and $key.index==null and $key.reread==null and $key.consumed_token==null
     elif $arm=="handoff-bad-key" then
      $key.status=="pending_role_mismatch" and $key.index==$h.release.index and
      $key.reread==null and $key.consumed_token==null
     else
      $key.index==$h.release.index and
      $key.reread.index==$h.release.index and $key.reread.forms==[1223] and
      $key.reread.incoming_cursor==$h.home_period.source and
      $key.reread.lookup_cursor==$h.home_period.source and
      $key.reread.history==$key.identity.history and $key.reread.history!=$h.release.lookup.history and
      ($key.status=="stored_row_mismatch" and $key.consumed_token==null or
        (($key.status=="consumed" or $key.status=="emission_mismatch") and
         $key.origin.winner==$key.reread.winner and $key.origin.rows==$key.reread.rows and
         $key.consumed_token==(if $key.status=="consumed" then 2997 else null end)))
     end)
  end;
def validate_handoff($p;$tape;$s;$id):
  $p.role_handoff as $h |
  if $arm=="first-stored" or $arm=="prior-first-stored" then
    assert($h==null;"old mode emitted a handoff trace for "+$id)
  else
    assert($h.mode==$arm and $h.terminal==$p.terminal and
      check_copy($p;$tape;$s;"home") and check_copy($p;$tape;$s;"job") and valid_saved_key($p;$h);
      "copy trace disagrees with emitted tokens, fenced ranges or cursor for "+$arm+" "+$id) |
    assert(if $arm=="role-eligible" then
      $h.status=="disabled" and $h.home_entry==null and $h.release==null and $h.job_entry==null
    elif $arm=="handoff-wrong" then
      $h.status=="wrong_address" and $h.home_entry.status=="wrong_address" and
      $h.home_entry.candidate_source==$s.job_value_start and
      $h.home_entry.expected_source==$s.home_value_start and $h.home_entry.same_token and
      $h.release==null and $h.job_entry==null
    elif $p.reply[:3]!=[617,2097,315] then
      $h.home_entry==null and $h.release==null and $h.job_entry==null
    else
      $h.home_entry.status=="authenticated"
    end; "handoff control or opener gating for "+$arm+" "+$id) |
    $h.release as $r |
    assert(if $r==null then $h.job_entry==null else
      $r.period==$h.home_period and $r.index==($h.home_period.index+1) and $r.lookup.index==$r.index and
      $r.lookup.forms==[1223] and all($r.lookup.rows[];.form==1223) and
      $r.lookup.incoming_cursor==$h.home_period.source and $r.lookup.lookup_cursor==$h.home_period.source and
      [$r.emitted_token,$r.emitted_source]==[$p.steps[$r.index].emitted,$p.steps[$r.index].source] and
      $r.job_selected==((real_release_row($r.lookup) or $h.key_recovery.status=="consumed") and
        $r.emitted_token==2997 and $r.emitted_source==null) and
      (if $r.job_selected then
        (($r.lookup.winner // $h.key_recovery.reread.winner)|[.form,.form_index,.entry])==
          ($p.steps[$r.index]|[.form,.form_index,.entry]) and
        (($r.ladder==null)==($r.lookup.winner!=null))
       else $h.job_entry==null end)
    end; "release must follow its physical period and distinguish the native stored winner from fallback for "+$id)
  end;
def collect_pass($p;$phase;$id;$i;$s;$g;$desired):
  $i.prompt as $tape | [$desired,opposite($desired),"job",$g.fourth_role] as $roles |
  ([range(0;($p.reply|length))|select($p.reply[.]==16)]) as $periods |
  [0,($periods[0]//-2)+1,($periods[1]//-2)+1,($periods[2]//-2)+1] as $starts |
  [range(0;4) as $n | $starts[$n] as $start | $roles[$n] as $role |
    if $start<0 or $role==null then null else inspect_span($p;$tape;$g;$s;$start;$role) end] as $sentences |
  ([$g[$desired],$g[opposite($desired)]]|add) as $two |
  opening_receipt($p;$arm;$id) as $opening |
  assert(reader_bound($opening.reader;$tape;$s);
    "opening reader current user fence for "+$id) |
  validate_handoff($p;$tape;$s;$id) |
  {number:$phase,terminal:$p.terminal,returned:($p.discarded|not),reply:$p.reply,opening:$opening,
   sentences:$sentences, error:mismatch($p;$g;$roles),
   two_text:($p.reply[:($two|length)]==$two),
   first_physical:($sentences[0].physical==true),
   two_physical:($p.reply[:($two|length)]==$two and all($sentences[:2][];.physical==true)),
   three_text:($p.reply[:($g.prefix|length)]==$g.prefix),
   three_physical:($p.reply[:($g.prefix|length)]==$g.prefix and all($sentences[:3][];.physical==true)),
   exact:($p.terminal=="eos" and $p.reply==$g.gold),
   actual_second:(if $starts[1]<0 then null else step_at($p;$starts[1]) end),
   terminal_step:step_at($p;($p.reply|length)-1),
   fourth:($p.source_finish|{status,finish_queued_at,finish_eos,release,reads}),
   handoff:$p.role_handoff, misses:$p.miss_events};

($refs[0]|INDEX(.id)) as $ref |
($spans[0]|INDEX(.id)) as $source |
($strict[0].rows|INDEX(.id)) as $input |
($orders[0]|INDEX(.id)) as $order |
assert(length==($input|length) and (map(.id)|unique|length)==($input|length);
  "one output per strict row in "+$arm) |
map(. as $row | .id as $id | $ref[$id] as $g | $source[$id] as $s | $input[$id] as $i |
  $order[$id] as $o | $o.requested_first_role as $desired |
  $row.baseline.passes as $passes | ($passes|length) as $count |
  assert($g!=null and $s!=null and $i!=null and $o!=null and $row.prompt==$i.prompt and
    ($count==1 or $count==2) and $row.baseline.reply==$passes[-1].reply and
    $row.baseline.empty_read_retry==($count==2) and $passes[0].unresolved_missed==($count==2);
    "dispatch identity and original/returned retry phase for "+$id) |
  {id:$id,arm:$arm,stratum:$g.stratum,wording:($g.opening_wording // $g.wording),ending:$g.ending,
   pair:$g.order_pair,desired:$desired,alignment:($desired==$o.first_mention_role),fourth:$g.fourth_role,
   phases:[range(0;$count) as $n | $passes[$n] as $p |
     verify_pass($p;$n;$count;$id) | collect_pass($p;$n;$id;$i;$s;$g;$desired)]})
