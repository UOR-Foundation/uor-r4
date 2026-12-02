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
def pass_checks($prompt;$id):
  . as $a | ($prompt|length) as $p | ($prompt+.reply) as $tape |
  require(.reply==[.steps[].emitted] and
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
def copy_steps: [.steps[] | select(.action=="job_value_copy")];
def ordinary_at($pass;$i):
  if $pass.steps[$i]!=null then {lookup:$pass.steps[$i],exhaustion:null}
  else {lookup:null,exhaustion:($pass.exhaustion|select(.index==$i)//null)} end;
def before($pass;$i):
  {steps:$pass.steps[:$i],misses:[$pass.miss_events[]?|select(.index<$i)],
   job_carry:[$pass.job_carry.decisions[]?|select(.index<$i)],
   job_input:($pass.job_value|del(.event.next_lookup,.event.next_exhaustion)),
   job_is:$pass.job_is, form_order:$pass.form_order, home_span:$pass.home_span};
def verify_copy($advance;$copy;$span;$prompt;$id):
  $advance.job_advance.event as $event |
  ($event.status=="advanced") as $armed |
  require(($copy|pass_checks($prompt;$id))!=null; $id+" persistent stream") |
  require($advance.unresolved_missed==$copy.unresolved_missed and $advance.discarded==$copy.discarded and
    (first($advance.miss_events[]?|select(.resolution=="unresolved"))//null)==
    (first($copy.miss_events[]?|select(.resolution=="unresolved"))//null); $id+" retry cause drift") |
  require(if $armed then
    $event.index as $i | $span.job_start as $start | $span.job_period as $period |
    ($i+$period-$start-1) as $last |
    $copy.job_copy as $trace |
    $advance.steps[$i] as $a | $copy.steps[$i] as $b |
    ordinary_at($copy;$last+1) as $next |
    authenticated($advance;$span;$prompt) and $period>$start+1 and
    $i==$advance.job_value.event.index+1 and
    before($advance;$i+1)==before($copy;$i+1) and
    ($copy.job_advance.event|del(.next_lookup,.next_exhaustion))==
      ($event|del(.next_lookup,.next_exhaustion)) and
    $a.action=="job_value_advance" and $a.raw[0]==7 and $a.entry==[3,0,0,0,0] and
    $a.incoming_cursor==$start and $a.lookup_cursor==$start and $a.stock_source==$start and
    $a.stock_token==$prompt[$start] and $a.source==$start+1 and $a.emitted==$prompt[$start+1] and
    $b==$a and
    $trace.mode=="persistent" and $trace.arm_index==$i and $trace.first_source==$start and $trace.period_source==$period and
    $trace.reads==[$copy.steps[$i:$last+1][]|{index,entry,token:.emitted,source}] and
    all(range($i+1;$last+1);
      . as $k | $copy.steps[$k] as $read | ($start+1+$k-$i) as $address |
      $read.action=="job_value_copy" and $read.raw[0]==8 and $read.entry==[3,0,0,0,0] and
      $read.incoming_cursor==$address-1 and $read.lookup_cursor==$address-1 and
      ($read.release_pending|not) and ($read.release_consumed|not) and
      $read.attempt_source==$address and $read.source==$address and $read.emitted==$prompt[$address]) and
    ($copy|copy_steps|map(.index))==[range($i+1;$last+1)] and
    $trace.release=={index:$last,source:$period,token:$prompt[$period]} and
    $copy.steps[$last].emitted==16 and
    $trace.next_lookup==$next.lookup and $trace.next_exhaustion==$next.exhaustion and
    if $next.lookup!=null then
      $next.lookup.incoming_cursor==$period and
      ($next.lookup.action!="job_value_advance" and $next.lookup.action!="job_value_copy")
    else $next.exhaustion.incoming_cursor==$period and $copy.terminal=="exhausted" end
  else
    $copy.job_copy==null and ($copy|copy_steps|length)==0 and
    ($copy|del(.job_copy))==$advance
  end; $id+" persistent span, release, next decision, or unarmed raw parity") |
  $armed;
def score($g;$span;$prompt;$i):
  . as $s | ($prompt|length) as $p |
  (.job_advance.event | select(.status=="advanced")//null) as $e |
  {pass:$i,discarded,terminal,reply,exhaustion,miss_events,unresolved_missed,
   retry_cause:(first(.miss_events[]?|select(.resolution=="unresolved")) // null),
   exact:(.terminal=="eos" and .reply==$g.gold),
   content_exact:((if .reply[-1]==1 then .reply[:-1] else .reply end)==$g.gold[:-1]),
   target:(if $e==null then null else observation($s;$e.index;$span;$p) end),
   next_advance:(if $e==null then null else observation($s;$e.index+1;$span;$p) end),
   next_release:(if .job_copy.release==null then null else observation($s;.job_copy.release.index+1;$span;$p) end),
   job_copy, first_wrong:wrong($s;$g.gold;0;$span;$p)};
($gold[0]|INDEX(.id)) as $refs |
($spans[0]|INDEX(.id)) as $roles |
($writer[0].rows|INDEX(.id)) as $inputs |
($prior[0]|INDEX(.id)) as $old |
($persistent[0]|INDEX(.id)) as $new |
($sources[0]|INDEX(.id)) as $source |
($openers[0]|INDEX(.id)) as $history |
[.,$prior[0],$persistent[0],$gold[0],$spans[0],$writer[0].rows,$sources[0],$openers[0]] |
require(all(.[];length==384 and (map(.id)|unique|length)==384); "coverage or duplicate IDs") |
.[0] |
map(. as $candidate | $refs[.id] as $g | $roles[.id] as $span | $inputs[.id] as $input |
  $old[.id] as $prior | $new[.id] as $copy | .prompt as $prompt |
  $source[.id] as $first | $history[.id] as $opener | .id as $id |
  require($g!=null and $span!=null and $first!=null and $input.prompt==$prompt and
    $prior.prompt==$prompt and $copy.prompt==$prompt; $id+" unmatched ID or prompt") |
  require(($candidate|del(.baseline.passes[].job_copy))==$prior; $id+" #4163 advance parity") |
  require($span.job_start==11 and $prompt[:11]==[0,55,2728,28,2496,280,456,275,349,1541,435] and
    $prompt[$span.job_period]==16 and
    ($prompt[$span.job_start:$span.job_period]|index(16))==null and
    $span.job_period<$span.historical_prompt_through_assistant_prefix_range[1] and
    $span.job_period+2<($first.first_prompt_ids|length) and
    $span.job_start==$first.job_entry_start and $span.job_period==$first.job_value_end and
    $span.job_start==$input.job_entry_start and $span.job_value_start==$first.job_value_start and
    $opener.expected_source_offset==$span.assistant_reply_range[0] and
    ($first.first_prompt_ids|length)==$opener.expected_source_offset and
    $prompt[:$span.assistant_reply_range[1]]==($first.first_prompt_ids+$opener.original_reply_tokens) and
    $prompt[$span.job_start:$span.job_period+1]==$span.job_tokens;
    $id+" independently captured original user fact") |
  require($g.gold==($g.job+$g.home+$g.job+(if $g.intent=="continue" then $g.home else [] end)+[1]);
    $id+" reference decomposition") |
  [$candidate,$copy]|map(retain) |
  require(($candidate.baseline.passes|length)==($copy.baseline.passes|length);$id+" pass count") |
  ([range(0;($candidate.baseline.passes|length)) as $i |
    $candidate.baseline.passes[$i] as $a | $copy.baseline.passes[$i] as $p |
    if $historical then
      require(($a|pass_checks($prompt;$id))!=null; $id+" historic advance stream") |
      ($a.job_advance.event.status=="advanced")
    else verify_copy(($a|del(.job_copy));$p;$span;$prompt;$id) end]) as $eligible |
  require($g.ending=="job" or all($eligible[];not);$id+" non-job control armed") |
  require(if all($eligible[];not) then
    ($candidate|del(.baseline.passes[].job_copy))==($copy|del(.baseline.passes[].job_copy))
    else true end; $id+" full unarmed result parity") |
  {id:$id,intent:$g.intent,ending:$g.ending,pair:$g.pair,wording:$g.wording,roles:$span,eligible:$eligible,
   advance:[$candidate.baseline.passes|to_entries[]|.key as $p|.value|score($g;$span;$prompt;$p)],
   persistent:[$copy.baseline.passes|to_entries[]|.key as $p|.value|score($g;$span;$prompt;$p)]})
