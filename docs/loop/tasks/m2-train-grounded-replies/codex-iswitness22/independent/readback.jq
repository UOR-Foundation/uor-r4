def require($ok; $why): if $ok then . else error($why) end;
def cursor($x): $x // 4294967295;
def old_resolution($m; $s; $tape; $end):
  $m.decision as $d | $d.witness as $w |
  if $s==null or $w==null or $m.entry[0]!=2 or $w.origin!="selected_row"
     or $w.right<2 or $w.entry==$m.entry or $w.source>=$end
     or $s.stock_source!=$w.source or $s.stock_token!=$w.token
     or $s.raw[21:23]!=[$w.source,$w.token] or $tape[$w.source]!=$w.token
  then "unresolved"
  elif $d.expected_copy==$w.source and $s.attempt_source==$w.source then "combined_copy"
  elif $w.entry[0]==2 and $w.entry[2]==0 and $m.entry[2]>0 and $m.entry[1]!=$w.entry[1]
       and $w.source>=$d.current_turn_floor and $w.source==$end-1-$w.entry[1] then "direct_anchor"
  else "unresolved" end;
def target($p):
  [$p.miss_events|to_entries[]|.value as $m| $m.index as $i |
    select($i>=3 and $p.reply[$i-3:$i]==[16,2997,1541] and
      $m.form==1223 and $m.form_index==0 and $m.tier=="own" and $m.rank==0 and $m.slot==0 and
      $m.entry==[2,0,2,0,1085] and $m.dependency.kind=="pointer_stand" and
      $m.dependency.failure=="no_bound_stand" and $m.dependency.stand_by=="pair")];
def address_proof($p; $m; $end; $tape; $original):
  $m.index as $i | $p.steps[$i] as $is | $p.steps[$i-1] as $job |
  $p.form_order.event as $order |
  $p.job_is.event as $event |
  (first(range(0;$i) as $j | select($p.reply[$j]==16)|$j) // -1) as $period |
  $job.source as $job_address | ($job_address+1) as $source |
  ($p.job_copy.event // {}) as $copy |
  ($is.proposal_raw) as $proposal |
  ({form:$m.form,form_index:$m.form_index,history:$m.history,tail:$m.tail,empty:$m.empty}) as $row |
  if $i<=3 or $period<=2 or $period>=$i-3 or
     $p.reply[:3]!=[2997,1541,435] or $job_address!=$end+1 or
     $tape[$job_address:$source+1]!=[1541,435] or
     $job.raw[21:23]!=[$job_address,1541] or
     $order.assistant_sentence!=[$end,$end+$period+1] or
     $order.assistant_address!=$job_address or $order.decision.index!=$i-1 or
     $order.winner.source!=$job_address or $order.winner.token!=1541 or
     $event.index!=$i or $event.status!="supplied" or $event.job_source!=$job_address or
     $is.incoming_cursor!=$job_address or $is.lookup_cursor!=$job_address or
     $event.successor_source!=$source or $event.successor_token!=435 or
     $is.source!=$source or $is.attempt_source!=$source or $is.action!="job_is_successor" or
     $is.kind!=5 or $is.emitted!=435 or $is.entry!=[3,0,0,0,0] or
     $is.raw[21:23]!=[$source,435] or
     $m.decision.raw!=$is.raw or $m.decision.proposal_raw!=$proposal or
     $proposal[:3]!=[0,$m.form_index,$m.form] or
     $proposal[4]!=(if $m.empty then 1 else 0 end) or $proposal[5]!=$m.tail or
     $proposal[6:14]!=$m.history or $proposal[14]!=$job_address or
     ($event.normal.entry!=$proposal[16:21]) or $event.normal.source!=$is.stock_source or
     $event.normal.token!=$is.stock_token or
     (if $m.empty then $event.normal.entry!=[1,0,0,0,435] or
        $event.normal.rank!=3 or $event.normal.slot!=3 or $event.normal.source!=null
      else $event.normal.entry!=[2,13,0,0,0] or $event.normal.rank!=1 or $event.normal.slot!=1 or
        $m.decision.witness==null or
        ($m.decision.witness|{form,form_index,history,tail,empty})!=$row or
        ($m.decision.witness|{slot,rank,entry,source,token})!=($event.normal|{slot,rank,entry,source,token})
      end)
  then null
  else {index:$i, assistant_job:$job_address, assistant_is:$source,
        earlier_period:$period, immediate_period:($i-3), original_user_is:$original,
        raw_read:$is.raw, proposal:$proposal, row:$row, prior_job_action:$job.action,
        prior_job:$job.raw, prior_copy:$copy, failed_pointer:($m|del(.decision)), normal:$event.normal,
        next_cursor:$p.steps[$i+1].incoming_cursor} end;
def first_wrong($gold; $tape):
  . as $p |
  first(range(0; ([($p.reply|length),($gold|length)]|max)) as $i |
    select($p.reply[$i]!=$gold[$i]) |
    {index:$i,expected:$gold[$i],actual:$p.reply[$i],
      step:$p.steps[$i],source_token:(if $p.steps[$i].source!=null then $tape[$p.steps[$i].source] else null end),
      exhaustion:(if $i>=($p.reply|length) then $p.exhaustion else null end)}) // null;
def pass($id; $prompt; $ref; $original; $mode; $n):
  . as $p | ($prompt|length) as $end | ($prompt+.reply) as $tape |
  ($id+" "+$mode+" pass "+($n|tostring)+" ") as $where |
  require(.retry_policy=="selective" and .empty_read==($n==1) and
    .reply==[.steps[].emitted] and (.terminal=="eos")==(.reply[-1]==1);
    $where+"pass or terminal mismatch") |
  require(all(.steps|to_entries[]; .key as $i | .value |
    .index==$i and .raw[21:23]==[cursor(.source),.emitted] and
    .entry==.raw[16:21] and
    .incoming_cursor==(if $i==0 then null else $p.steps[$i-1].source end) and
    (.source==null or (.source>=0 and .source<$end+$i and $tape[.source]==.emitted)) and
    (.stock_source==null or (.stock_source>=0 and .stock_source<$end+$i and $tape[.stock_source]==.stock_token)));
    $where+"raw integer source/cursor mismatch") |
  [$p.miss_events|to_entries[]|. as $e |
     {ordinal:.key,index:.value.index,dependency:.value.dependency,
      entry:.value.entry,tier:.value.tier,form:.value.form,recorded:.value.resolution,
      old:old_resolution(.value; $p.steps[$e.value.index]; $tape; $end)}] as $misses |
  [target($p)[] | .key as $ordinal | .value as $m |
    select($misses[$ordinal].old=="unresolved") |
    {ordinal:$ordinal, index:$m.index, proof:address_proof($p;$m;$end;$tape;$original)}] as $targets |
  require(($targets|length)<=1; $where+"more than one repeated is target") |
  ($targets[0] // null) as $target |
  ($target.proof!=null and $mode=="authenticated") as $accepted |
  [$misses[] | . as $m |
    .+{expected:(if $accepted and .ordinal==$target.ordinal then "is_alternative" else .old end)}] as $accounting |
  [$accounting[]|select(.expected=="unresolved")] as $retry |
  require(all($accounting[]; .expected==.recorded) and
    .unresolved_missed==(($retry|length)>0) and
    .discarded==($n==0 and ($retry|length)>0);
    $where+"independent miss resolution or discard mismatch") |
  if $mode=="prior" then .
  else
    .is_witness as $w |
    require(($w|type)=="object" and $w.policy==$mode and
       $w.retry_event_ordinals==[$retry[].ordinal];
       $where+"policy or retry evidence mismatch") |
    if $target.proof!=null then
      require($w.candidate_event==$target.ordinal and $w.expected_source==$target.proof.assistant_is;
         $where+"claimed witness event or expected source mismatch") |
      if $mode=="wrong" and $original!=null then
        require($w.outcome=="wrong_source_address" and $w.presented_source==$original and $w.presented_token==435 and
          $original<$end and $original!=$target.proof.assistant_is and $tape[$original]==435;
          $where+"wrong address was not physically presented")
      elif $mode=="authenticated" then
        require($w.outcome=="accepted" and $w.presented_source==$target.proof.assistant_is and $w.presented_token==435;
          $where+"authenticated address was not physically presented")
      else
        require($w.presented_source==null and $w.presented_token==null;
          $where+"baseline or unavailable wrong address presented a witness")
      end
    else
      require($w.presented_source==null;
        $where+"out-of-scope witness presentation")
    end
  end |
  {terminal, eosed:(.terminal=="eos"), reply,
   exact:(.terminal=="eos" and .reply==$ref.gold), discarded,
   first_wrong:first_wrong($ref.gold;$tape), target:$target,
   candidate_outcome:.is_witness.outcome, presentation:(.is_witness|{presented_source,presented_token}),
   retry_required:(($retry|length)>0), retry_reasons:$retry, misses:$accounting};
def row($ref; $wire; $mode):
  . as $r | .baseline as $b | .prompt as $prompt | ($wire.job_entry_start-1) as $wrong |
  (first(range(0;($prompt|length)) as $k | select($prompt[$k]==1)|$k) // -1) as $first_eos |
  (first(range(0;($prompt|length)-5) as $k |
     select($prompt[$k:$k+6]==[201,35,560,652,714,28]) | $k) // -1) as $role_start |
  (if $wrong>=1 and $role_start>$wrong and $role_start<$first_eos and
       $prompt[$wrong-1:$wrong+1]==[1541,435] then $wrong else null end) as $original |
  require($wire.prompt==$prompt and $r.id==$wire.id and $r.id==$ref.id;
    $r.id+" prompt or reference join mismatch") |
  require($ref.gold==($ref.job+$ref.home+$ref.job+(if $ref.intent=="continue" then $ref.home else [] end)+[1]);
    $r.id+" independent reference structure mismatch") |
  [$b.passes|to_entries[]|.key as $n|.value|pass($r.id;$prompt;$ref;$original;$mode;$n)] as $passes |
  require(($passes|length)==(if $passes[0].discarded then 2 else 1 end) and
    $b.empty_read_retry==$passes[0].discarded and ($passes[-1].discarded|not) and
    $b.reply==$b.passes[-1].reply and $b.steps==$b.passes[-1].steps;
    $r.id+" outward retry selection mismatch") |
  {id:$r.id,ending:$ref.ending,intent:$ref.intent,pair:$ref.pair,
   original_user_is:$original, passes:$passes, retry:$passes[0].discarded};
($gold[0]|INDEX(.id)) as $refs |
($writer[0].rows|INDEX(.id)) as $wires |
require(length==($refs|length) and length==($wires|length) and
 (map(.id)|unique|length)==length; "incomplete or duplicate panel") |
map(.id as $id|row($refs[$id];$wires[$id];$mode))
