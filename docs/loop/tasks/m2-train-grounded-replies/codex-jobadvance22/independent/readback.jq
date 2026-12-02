def require($ok; $label): if $ok then . else error($label) end;
def miss($a; $b; $start):
  first(range($start;([($a|length),($b|length)]|max)) as $i | select($a[$i]!=$b[$i]) | $i) // null;
def role($a; $span; $p):
  if $a==null then "none"
  elif $a>=$p then "live_assistant"
  elif $a>=$span.job_start and $a<=$span.job_period then "original_user_job"
  elif $a>=$span.assistant_reply_range[0] and $a<$span.assistant_reply_range[1] then "historical_assistant"
  elif $a>=$span.home_start and $a<=$span.home_period then "current_user_home"
  elif $a>=$span.current_user_range[0] and $a<$span.current_user_range[1] then "current_user_other"
  else "other_prompt" end;
def observation($pass; $i; $span; $p):
  if $i==null then null else
    (if $pass.steps[$i]!=null then $pass.steps[$i]
     elif $pass.exhaustion.index==$i then $pass.exhaustion else null end) as $o |
    (first($pass.job_carry.decisions[]? | select(.index==$i)) // null) as $carry |
    {index:$i,step:$o,lookup_state:($carry.lookup | {outcome,winner,history,forms}),incoming_role:role($o.incoming_cursor;$span;$p),
     lookup_role:role($o.lookup_cursor;$span;$p),source_role:role($o.source;$span;$p),
     stock_role:role($o.stock_source;$span;$p)}
  end;
def wrong($pass; $gold; $from; $span; $p):
  miss($pass.reply;$gold;$from) as $i |
  if $i==null then null else
    {index:$i,expected:$gold[$i],actual:$pass.reply[$i],
     previous:(if $i==0 then null else observation($pass;$i-1;$span;$p) end),
     decision:observation($pass;$i;$span;$p)}
  end;
def selected: if .==null then null else {entry,source,token:(.emitted // .token)} end;
def decision($pass;$i):
  $pass.steps[$i] // ($pass.exhaustion | select(.index==$i)) // null;
def authenticated($a;$span;$prompt):
  $a.job_value.event as $v | $v.index as $j | $span.job_start as $start |
  $v.status=="supplied" and $v.supplied.source==$start and
  $v.supplied.token==$prompt[$start] and $a.steps[$j].action=="job_value_user" and
  $a.steps[$j].attempt_source==$start and
  ($a.steps[$j]|selected)==($v.supplied|selected) and
  ($a.job_is.event.status=="supplied" and $a.job_is.event.index+1==$j and
   $a.steps[$j-1].source==(($prompt|length)+2) and $a.steps[$j-1].emitted==435) and
  all(range(0;$span.job_period-$start+1);
    . as $offset | $a.steps[3+$offset] as $copied |
    $copied.source==$start+$offset and $copied.attempt_source==$copied.source and
    $copied.emitted==$prompt[$start+$offset] and
    $copied.action==(if $offset==0 then "entry_latch" else "continue" end));
def pass_checks($prompt;$id;$mode):
  . as $a | ($prompt|length) as $p | ($prompt+.reply) as $tape |
  require(.job_advance.mode==$mode and .reply==[.steps[].emitted] and
    ((.terminal=="eos")==(.reply[-1]==1)) and ([.steps[].index]==[range(0;(.steps|length))]); $id+" reply/terminal") |
  require(all(.steps[];
    .raw[22]==.emitted and .raw[16:21]==.entry and .raw[21]==(.source//4294967295) and
    (.proposal_raw==null or (.proposal_raw[14]==(.lookup_cursor//4294967295) and
      .proposal_raw[21]==(.stock_source//4294967295) and .proposal_raw[22]==.stock_token)) and
    (.source==null or (.source>=0 and .source<$p+.index and $tape[.source]==.emitted)) and
    (.stock_source==null or (.stock_source>=0 and .stock_source<$p+.index and $tape[.stock_source]==.stock_token)) and
    .incoming_cursor==(if .index==0 then null else $a.steps[.index-1].source end));
    $id+" full-stream raw token/source/cursor") |
  require(([.steps[]|select(.action=="job_value_advance")]|length)==
    (if .job_advance.event.supplied!=null then 1 else 0 end); $id+" action count");
def retain:
  .baseline.passes as $passes |
  require(($passes|length)==(if $passes[0].unresolved_missed then 2 else 1 end) and
    all($passes|to_entries[]; .value.empty_read==(.key==1) and
      .value.discarded==(.key==0 and .value.unresolved_missed) and
      .value.unresolved_missed==any(.value.miss_events[]?; .resolution=="unresolved")) and
    .baseline.reply==$passes[-1].reply and .baseline.steps==$passes[-1].steps;
    .id+" retry trigger or retained pass");
def verify_event($a;$e;$i;$span;$native;$supplied):
  decision($a;$i) as $d |
  $e.index==$i and $e.incoming_cursor==$d.incoming_cursor and
  $e.lookup_cursor==$d.lookup_cursor and $e.first_source==$span.job_start and
  $e.span_end==$span.job_period and ($e.native|selected)==$native and
  ($e.supplied|selected)==$supplied;
def verify_pair($n;$a;$span;$prompt;$id):
  (($n.job_value.event.index // -2)+1) as $i |
  authenticated($n;$span;$prompt) as $armed |
  decision($n;$i) as $nd | decision($a;$i) as $ad |
  ($n.job_advance.event) as $ne | ($a.job_advance.event) as $ae |
  ($span.job_start) as $start | ($start+1) as $successor |
  (if $nd.proposal_raw==null then null else
     {entry:$nd.proposal_raw[16:21],source:$nd.stock_source,token:$nd.stock_token} end) as $native |
  ($armed and $nd.source==$start and ($nd|selected)==$native and $nd.incoming_cursor==$start and
   $nd.lookup_cursor==$start and $nd.proposal_raw[21]==$start and
   $nd.emitted==$prompt[$start] and
   ($nd.release_pending|not) and ($nd.release_consumed|not)) as $reread |
  ($reread and $successor<$span.job_period) as $eligible |
  require(($n|pass_checks($prompt;$id;"native"))!=null and
    ($a|pass_checks($prompt;$id;"advance"))!=null; $id+" stream check") |
  require(if $eligible then
    ($n.steps[:$i]==$a.steps[:$i]) and
    ($n|{home_span,form_order,job_is,misses:[.miss_events[]?|select(.index<$i)],
      carry:[.job_carry.decisions[]?|select(.index<$i)]})==
    ($a|{home_span,form_order,job_is,misses:[.miss_events[]?|select(.index<$i)],
      carry:[.job_carry.decisions[]?|select(.index<$i)]}) and
    ($n.job_value|del(.event.next_lookup,.event.next_exhaustion))==
      ($a.job_value|del(.event.next_lookup,.event.next_exhaustion)) and
    ($n|[.job_carry.decisions[]?|select(.index==$i)|{lookup,global_history_before,local_history_before}])==
    ($a|[.job_carry.decisions[]?|select(.index==$i)|{lookup,global_history_before,local_history_before}]) and
    $nd.proposal_raw==$ad.proposal_raw and $ad.stock_source==$nd.stock_source and
    $ad.incoming_cursor==$start and $ad.lookup_cursor==$start and
    $ne.status=="native" and $ae.status=="advanced" and
    $ad.action=="job_value_advance" and $ad.source==$successor and
    $ad.emitted==$prompt[$successor] and $ad.raw[0]==7 and $ad.entry==[3,0,0,0,0] and
    ($ae.successor|selected)==($ad|selected) and
    verify_event($n;$ne;$i;$span;$native;null) and
    verify_event($a;$ae;$i;$span;$native;($ad|selected)) and
    ((decision($a;$i+1)) as $next | $next==null or $next.incoming_cursor==$successor)
  else
    ($n|del(.job_advance))==($a|del(.job_advance)) and
    (if $armed and $nd!=null then
       $ne!=null and $ae!=null and $ne.status!="advanced" and
       ($ne|del(.status))==($ae|del(.status)) and
       verify_event($n;$ne;$i;$span;$native;null) and
       verify_event($a;$ae;$i;$span;$native;null)
     else $ne==null and $ae==null end)
  end; $id+" advance eligibility or full no-op parity") |
  require($n.unresolved_missed==$a.unresolved_missed and $n.discarded==$a.discarded and
    (first($n.miss_events[]? | select(.resolution=="unresolved")) // null)==
    (first($a.miss_events[]? | select(.resolution=="unresolved")) // null);
    $id+" changed retry or its first unresolved miss") |
  $eligible;
def score($g;$span;$prompt;$i):
  . as $s | ($prompt|length) as $p | .job_advance.event as $e |
  {pass:$i,discarded,terminal,reply,exhaustion,miss_events,unresolved_missed,
   first_unresolved:(first(.miss_events[]?|select(.resolution=="unresolved")) // null),
   exact:(.terminal=="eos" and .reply==$g.gold),
   content_exact:((if .reply[-1]==1 then .reply[:-1] else .reply end)==$g.gold[:-1]),
   entry:(if $e==null then null else observation($s;$e.index-1;$span;$p) end),
   target:(if $e==null then null else observation($s;$e.index;$span;$p) end),
   next:(if $e==null then null else observation($s;$e.index+1;$span;$p) end),
   event:$e, first_wrong:wrong($s;$g.gold;0;$span;$p),
   wrong_after_target:(if $e==null then null else wrong($s;$g.gold;$e.index+1;$span;$p) end)};
($gold[0]|INDEX(.id)) as $refs |
($spans[0]|INDEX(.id)) as $roles |
($writer[0].rows|INDEX(.id)) as $inputs |
($prior[0]|INDEX(.id)) as $old |
($advance[0]|INDEX(.id)) as $new |
($sources[0]|INDEX(.id)) as $source |
($openers[0]|INDEX(.id)) as $history |
[.,$prior[0],$advance[0],$gold[0],$spans[0],$writer[0].rows,$sources[0],$openers[0]] |
require(all(.[];length==384 and (map(.id)|unique|length)==384); "coverage or duplicate IDs") |
.[0] |
map(. as $native | $refs[.id] as $g | $roles[.id] as $span | $inputs[.id] as $input |
  $old[.id] as $prior | $new[.id] as $advance | .prompt as $prompt |
  $source[.id] as $first | $history[.id] as $opener | .id as $id |
  require($g!=null and $span!=null and $first!=null and $input.prompt==$prompt and
    $prior.prompt==$prompt and $advance.prompt==$prompt; $id+" unmatched ID or prompt") |
  require(($native|del(.baseline.passes[].job_advance))==$prior; $id+" #4162 user/native mismatch") |
  require($span.job_start==11 and $prompt[:11]==[0,55,2728,28,2496,280,456,275,349,1541,435] and
    $prompt[$span.job_period]==16 and $span.job_period<$span.historical_prompt_through_assistant_prefix_range[1] and
    $span.job_period+2<($first.first_prompt_ids|length) and
    $span.job_start==$first.job_entry_start and $span.job_period==$first.job_value_end and
    $span.job_start==$input.job_entry_start and $span.job_value_start==$first.job_value_start and
    $opener.expected_source_offset==$span.assistant_reply_range[0] and
    ($first.first_prompt_ids|length)==$opener.expected_source_offset and
    $prompt[:$span.assistant_reply_range[1]]==($first.first_prompt_ids+$opener.original_reply_tokens) and
    $prompt[$span.job_start:$span.job_period+1]==$span.job_tokens;
    $id+" original user fact authentication") |
  require($g.gold==($g.job+$g.home+$g.job+(if $g.intent=="continue" then $g.home else [] end)+[1]);
    $id+" reference decomposition") |
  [$native,$advance]|map(retain) |
  require(($native.baseline.passes|length)==($advance.baseline.passes|length);$id+" pass count") |
  ([range(0;($native.baseline.passes|length)) as $i |
    verify_pair($native.baseline.passes[$i];$advance.baseline.passes[$i];$span;$prompt;$id)]) as $eligible |
  require($g.ending=="job" or all($eligible[];not);$id+" non-job control changed") |
  require(if all($eligible[];not) then
    ($native|del(.baseline.passes[].job_advance))==($advance|del(.baseline.passes[].job_advance))
    else true end; $id+" full unmodified row parity") |
  {id:$id,intent:$g.intent,ending:$g.ending,pair:$g.pair,wording:$g.wording,roles:$span,eligible:$eligible,
   native:[$native.baseline.passes|to_entries[]|.key as $p|.value|score($g;$span;$prompt;$p)],
   advance:[$advance.baseline.passes|to_entries[]|.key as $p|.value|score($g;$span;$prompt;$p)]})
