def require($ok;$message): if $ok then . else error($message) end;
def first_wrong($actual;$gold):
  ([range(0; ([($actual|length),($gold|length)] | max)) |
    select($actual[.] != $gold[.])][0]) as $offset |
  if $offset == null then null else
    {offset:$offset, expected:$gold[$offset], actual:$actual[$offset]}
  end;
def opposite($role): if $role == "job" then "home" elif $role == "home" then "job" else null end;
def opening($role): if $role == "job" then [2997,1541,435] elif $role == "home" then [617,2097,315] else [] end;
def from_token($token): if $token == 2997 then "job" elif $token == 617 then "home" else null end;
def from_form($form): if $form == 1223 then "job" elif $form == 1553 then "home" else null end;
def step_at($p;$index):
  $p.steps[$index] | {index,form,form_index,entry,source,emitted,action,incoming_cursor,lookup_cursor};
def role_span($s;$role):
  if $role == "job" then [$s.job_value_start,$s.job_value_end]
  else [$s.home_value_start,$s.home_value_end] end;
def lineage($p;$i;$g;$s;$index;$role):
  $g[$role] as $gold |
  role_span($s;$role) as [$first,$period] |
  ($p.steps[$index:($index+($gold|length))]) as $steps |
  ($steps | map(.emitted))==$gold and ($steps[3:] | map(.source))==[range($first;$period+1)] and
  ($steps[3:] | map(.emitted))==$i.prompt[$first:($period+1)] and $steps[-1].emitted==16;
def receipt_at($p;$i;$g;$s;$index):
  if $index==null then null else
    from_token($p.reply[$index]) as $role |
    if $role==null then {index:$index,role:null,actual:$p.reply[$index]} else
      ($g[$role]|length) as $length |
      role_span($s;$role) as [$first,$period] |
      {index:$index,role:$role,actual:$p.reply[$index],opener:$p.reply[$index:($index+3)],
       opener_exact:($p.reply[$index:($index+3)]==opening($role)),
       entry:(step_at($p;$index+3)),expected_source:$first,expected_period:$period,
       entered:($p.steps[$index+3].source==$first and $p.reply[$index+3]==$i.prompt[$first]),
       period:(step_at($p;$index+$length-1)),
       physical:lineage($p;$i;$g;$s;$index;$role)}
    end
  end;
def valid_span($span;$prompt;$start;$end):
  $span.token_start>=$start and $span.token_end<=$end and $span.token_start<$span.token_end and
  $span.token_ids==$prompt[$span.token_start:$span.token_end] and
  $span.byte_first_in_token>=0 and $span.byte_end_in_last_token>0 and
  ($span.byte_first_in_token<($pieces[0][$prompt[$span.token_start]]|length)) and
  ($span.byte_end_in_last_token<=($pieces[0][$prompt[$span.token_end-1]]|length)) and
  ($span.token_end>($span.token_start+1) or $span.byte_end_in_last_token>$span.byte_first_in_token);
def valid_intake($trace;$arm;$i;$s):
  ($s.history_tokens+4) as $start |
  (($i.prompt|length)-6) as $end |
  $trace.mode==$arm and [$trace.scan_start,$trace.scan_end,$trace.consume_index]==[$start,$end,0] and
  $trace.consumed==(if $arm=="first-role" or $arm=="first-stored" then $trace.inferred
    elif $arm=="first-inverted" then opposite($trace.inferred)
    elif $arm=="first-job" then "job"
    elif $arm=="first-home" then "home"
    else null end) and
  all($trace.signals[]; . as $signal | ["job","home"]|index($signal.first)!=null) and
  all($trace.signals[]; valid_span(.anchor;$i.prompt;$start;$end) and
    valid_span(.subject;$i.prompt;$start;$end) and
    (.counterpart==null or valid_span(.counterpart;$i.prompt;$start;$end))) and
  (if $trace.inferred!=null then $trace.recognition=="recognized" and
    ($trace.signals|length)>0 and all($trace.signals[];.first==$trace.inferred)
   elif ($trace.signals|length)>0 then $trace.recognition=="conflicting_order_relations" and
    ($trace.signals|map(.first)|unique|length)==2
   else $trace.recognition=="no_order_relation" or $trace.recognition=="unknown_token_piece" end);
def opening_witness($phase;$trace;$arm):
  $trace.lookup as $look | $look.state_lookup as $lookup |
  $lookup.winner as $winner | $phase.steps[0] as $step |
  [$lookup.rows[] | select(.tier=="own" and .stage=="answer" and .present and
    (.form==1223 or .form==1553) and
    [.history,.tail,.empty]==[$winner.history,$winner.tail,$winner.empty] and
    any(.entries[];.status=="qualified"))] as $rows |
  ($rows | sort_by(.form) | map([.form,.history,.tail,.empty])) as $row_keys |
  ($look.placements|sort_by(.form)|map([.form,.history,.tail,.empty,.entry,.right,.wrong])) as $placed |
  (if $trace.consumed=="home" then [1553,1223] else [1223,1553] end) as $order |
  {forms:($rows|map(.form)),lookup_forms:$lookup.forms, index:$lookup.index,
   stored_overlay_status:($look.placements|map(.status)),
   support:($rows|map([.entries[]|{entry,right,wrong,status,source}])),
   real_pair:(($rows|length)==2 and ($row_keys|map(.[0]))==[1223,1553] and
     $row_keys[0][1:]==$row_keys[1][1:] and
     (if $arm=="first-stored" then
       all($look.placements[];.status=="stored" or .status=="literal_absent") and
       all($rows[]; . as $r |
         all($r.entries[]; . as $e |
           .status=="qualified" and .right>0 and .wrong==0 and
            .source==null and .entry==([1,0,0,0]+opening(from_form($r.form))[:1]) and
            any($look.placements[]; .form==$r.form and .empty==$r.empty and .status=="stored" and
              any(.stored_slots[];[.slot,.entry,.right,.wrong]==[$e.slot,$e.entry,$e.right,$e.wrong]))))
      else
       ($rows | sort_by(.form) | map([.form,.history,.tail,.empty]+(.entries[0]|[.entry,.right,.wrong])))==$placed and
       all($look.placements[]; .status=="installed" or .status=="matches_stored" or .status=="shadows_stored") and
       all($rows[]; .form as $form | (.entries|length)==1 and
         all(.entries[]; .status=="qualified" and .source==null and
           .entry==([1,0,0,0]+opening(from_form($form))[:1]))) and
       ($rows[0].entries[0]|[.right,.wrong])==($rows[1].entries[0]|[.right,.wrong]) and
       $rows[0].entries[0].right>0
      end)),
   bound:($lookup.index==0 and $lookup.outcome=="form" and $lookup.reads.across and $lookup.forms==$order and
     $winner!=null and $winner.tier=="own" and
     ($winner.form as $form|$winner.form_index==($order|index($form))) and
     ($arm=="first-stored" or $winner.form==$order[0]) and
     [$winner.form,$winner.form_index,$winner.entry,$winner.token,$winner.source]==
     [$step.form,$step.form_index,$step.entry,$step.emitted,$step.source] and
     [$look.emitted_token,$look.emitted_source]==[$step.emitted,$step.source] and
     from_form($winner.form)==from_token($step.emitted) and
     $step.stock_token==$step.emitted and $step.fallback==false),
   winner_form:$winner.form,winner_token:$winner.token};
def verify_pass($p;$n;$npass;$id):
  require($p.empty_read==($n==1) and $p.discarded==($n<($npass-1)) and
    ($p.steps|map(.index))==[range(0;($p.reply|length))] and
    ($p.steps|map(.emitted))==$p.reply and
    (($p.terminal=="eos")==($p.reply[-1]==1)) and
    all($p.reply[:-1][];.!=1) and
    $p.unresolved_missed==any($p.miss_events[];.resolution=="unresolved");
    "emitted IDs, phases and first EOS for "+$id);
($refs[0] | INDEX(.id)) as $gold |
($spans[0] | INDEX(.id)) as $sources |
($strict[0].rows | INDEX(.id)) as $inputs |
($orders[0] | INDEX(.id)) as $addresses |
require(length==($gold|length) and (map(.id)|unique|length)==($gold|length);
  "complete unique output rows for "+$arm) |
map(. as $row | $gold[$row.id] as $g | $sources[$row.id] as $s | $inputs[$row.id] as $i |
  $addresses[$row.id] as $order |
  require($g!=null and $s!=null and $i!=null and $order!=null and $row.prompt==$i.prompt;
    "same dispatch and independent reference for "+$row.id) |
  $row.baseline.passes as $phases | ($phases|length) as $npass |
  require(($npass==1 or $npass==2) and
    $row.baseline.reply==$phases[-1].reply and $row.baseline.empty_read_retry==($npass==2) and
    $phases[0].unresolved_missed==($npass==2);
    "actual retry phase and returned tape for "+$row.id) |
  {id:$row.id,arm:$arm,stratum:$g.stratum,order:$g.order,wording:$g.wording,ending:$g.ending,
   order_pair:$g.order_pair,first_mention_role:$order.first_mention_role,
   desired:$order.requested_first_role,fourth_role:$g.fourth_role,retried:($npass==2),
   passes:[
     range(0;$npass) as $n | $phases[$n] as $p |
     verify_pass($p;$n;$npass;$row.id) |
     $p.first_role as $trace |
     (if $arm=="source-finish" then null else opening_witness($p;$trace;$arm) end) as $witness |
     require(if $arm=="source-finish" then $trace==null
       else valid_intake($trace;$arm;$i;$s) and $witness.real_pair and $witness.bound and
         $p.source_finish.policy=="source-finish" and
         ($p.third_period==null or $p.third_period.policy=="source-finish") end;
       "physical opening rows and emitted winner for "+$arm+" "+$row.id+" "+($witness|tostring)) |
     (first_wrong($p.reply;$g.gold)) as $wrong |
     ([range(0;($p.reply|length)) | select($p.reply[.]==16)]) as $periods |
     [receipt_at($p;$i;$g;$s;0),
       receipt_at($p;$i;$g;$s;(if $periods[0]==null then null else $periods[0]+1 end)),
       receipt_at($p;$i;$g;$s;(if $periods[1]==null then null else $periods[1]+1 end)),
       receipt_at($p;$i;$g;$s;(if $periods[2]==null then null else $periods[2]+1 end))] as $receipts |
     $order.requested_first_role as $desired |
     ($g[$desired]+$g[opposite($desired)]) as $two |
     ($g[opposite($desired)]+$g[$desired]) as $reverse |
     {phase:$n,terminal:$p.terminal,reply:$p.reply,opening:$receipts[0].role,receipt:$receipts,
      step_zero:step_at($p;0),lookup:$witness,role_trace:$trace,
      wrong:$wrong,wrong_step:(if $wrong==null then null else step_at($p;$wrong.offset) end),
      exact:($p.terminal=="eos" and $p.reply==$g.gold),
      desired_two:($p.reply[:($two|length)]==$two and all($receipts[:2][];.physical)),
      reverse_two:($p.reply[:($reverse|length)]==$reverse and all($receipts[:2][];.physical)),
      two_ids_exact:($p.reply[:($two|length)]==$two),
      three_ids_exact:($p.reply[:($g.prefix|length)]==$g.prefix),
      three_physical:($p.reply[:($g.prefix|length)]==$g.prefix and all($receipts[:3][];.physical)),
      terminal_step:step_at($p;($p.steps|length)-1),
      third_period:$p.third_period,
      source_finish:$p.source_finish,
      misses:$p.miss_events,discarded:$p.discarded}
   ]}
)
