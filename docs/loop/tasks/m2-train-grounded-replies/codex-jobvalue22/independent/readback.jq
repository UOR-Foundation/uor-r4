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
    {index:$i,step:$o,incoming_role:role($o.incoming_cursor;$span;$p),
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
def score_pass($prompt;$g;$span;$arm;$pass_index):
  . as $s | ($prompt|length) as $p | ($prompt+.reply) as $tape |
  .job_is.event as $is | .job_value.event as $v |
  ($is.index+1) as $i |
  (($g.job|length)+($g.home|length)+3) as $reference |
  ($g.id+" "+$arm+" pass "+($pass_index|tostring)+": ") as $label |
  require(.reply==[.steps[].emitted] and ((.terminal=="eos")==(.reply[-1]==1)) and
    ([.steps[].index]==[range(0;(.steps|length))]); $label+"reply/terminal") |
  require(all(.steps[];
    .raw[22]==.emitted and .raw[16:21]==.entry and .raw[21]==(.source//4294967295) and
    (.proposal_raw==null or (.proposal_raw[14]==(.lookup_cursor//4294967295) and
      .proposal_raw[21]==(.stock_source//4294967295) and .proposal_raw[22]==.stock_token)) and
    (.source==null or (.source>=0 and .source<$p+.index and $tape[.source]==.emitted)) and
    (.stock_source==null or (.stock_source>=0 and .stock_source<$p+.index and $tape[.stock_source]==.stock_token)) and
    .incoming_cursor==(if .index==0 then null else $s.steps[.index-1].source end));
    $label+"raw token/source/cursor") |
  require(.job_value.mode==$arm; $label+"arm") |
  require(([.steps[] | select(.action=="job_value_assistant" or .action=="job_value_user")]|length)==
    (if $v.supplied!=null then 1 else 0 end); $label+"intervention count") |
  require(if $is.status=="supplied" then
    $is.successor_source==$p+2 and $i>3 and
    .steps[$i-2].source==$p+1 and .steps[$i-2].emitted==1541 and
    .steps[$i-1].source==$p+2 and .steps[$i-1].emitted==$tape[$p+2] and
    .steps[$i-1].emitted==435 and .steps[$i-1].entry==[3,0,0,0,0] and
    ($is.supplied|selected)==(.steps[$i-1]|selected) and $v.index==$i
    else $v==null end; $label+"supplied is or boundary") |
  require(if $v==null then true else
    ($s.steps[$i] // $s.exhaustion) as $d |
    $v.incoming_cursor==$p+2 and $v.is_source==$p+2 and
    $d.incoming_cursor==$v.incoming_cursor and $d.lookup_cursor==$v.lookup_cursor and
    $v.original_user_entry==$span.job_start and $v.emitted_step==$s.steps[$i] and
    $v.next_lookup==$s.steps[$i+1] and
    $v.next_exhaustion==(if $s.exhaustion.index==$i+1 then $s.exhaustion else null end) and
    ($v.assistant==null or ($v.assistant.source==$p+3 and $v.assistant.token==$tape[$p+3] and
      (first(range(0;$i-3) as $j | select($s.reply[$j]==16) | $j) // -1)>3)) and
    ($v.user==null or (
      $v.user.source==$span.job_start and $v.user.token==$tape[$span.job_start] and
      all(range(0; $span.job_period-$span.job_start+1);
        . as $offset | $s.steps[3+$offset] as $copied |
        $copied.source==$span.job_start+$offset and $copied.attempt_source==$copied.source and
        $copied.action==(if $offset==0 then "entry_latch" else "continue" end))
    )) and
    (if $v.normal!=null and $s.steps[$i].proposal_raw!=null then
       $v.normal.source==$s.steps[$i].stock_source and $v.normal.token==$s.steps[$i].stock_token and
       $v.normal.entry==$s.steps[$i].proposal_raw[16:21] else true end) and
    (if $v.supplied!=null then
       $v.status=="supplied" and $s.steps[$i].action==("job_value_"+$arm) and
       $v.supplied.entry==[3,0,0,0,0] and $v.supplied==$v[$arm] and
       ($v.supplied|selected)==($s.steps[$i]|selected) and
       ($v.supplied.source==(if $arm=="assistant" then $p+3 elif $arm=="user" then $span.job_start else null end)) and
       $v.supplied.token==$tape[$v.supplied.source] and
       (if $arm=="assistant" then $p+3<$p+$i and $tape[$p:$p+3]==[2997,1541,435]
        else $span.job_start<$span.assistant_reply_range[0] and
          $prompt[$span.job_start:$span.job_period+1]==$span.job_tokens end)
     else $v.status!="supplied" end) and
    (($s.steps[$i+1] // $v.next_exhaustion) as $next |
      $next==null or $next.incoming_cursor==$s.steps[$i].source)
    end; $label+"value source, raw decision or next incoming cursor") |
  {pass:$pass_index,discarded,terminal,reply,exhaustion,empty_read,retry_policy,unresolved_missed,
   first_unresolved:(first(.miss_events[]? | select(.resolution=="unresolved")) // null),
   exact:(.terminal=="eos" and .reply==$g.gold),
   content_exact:((if .reply[-1]==1 then .reply[:-1] else .reply end)==$g.gold[:-1]),
   is:(if $v==null then null else observation($s;$i-1;$span;$p) end),
   boundary:{outcome:($v.status//"boundary_miss"),observed_index:$v.index,reference_index:$reference,
     expected:$g.gold[$reference],event:$v},
   value:(if $v==null then null else observation($s;$i;$span;$p)+
     {expected:$g.gold[$reference],matches_expected:($s.steps[$i].emitted==$g.gold[$reference]),
      from_user:($s.steps[$i].source==$span.job_start),from_live:($s.steps[$i].source==$p+3)} end),
   next:(if $v==null then null else observation($s;$i+1;$span;$p) end),
   first_wrong:wrong($s;$g.gold;0;$span;$p),
   first_wrong_after_target:(if $v==null then null else wrong($s;$g.gold;$i+1;$span;$p) end)};
def retained:
  .baseline.passes as $passes |
  require(($passes|length)==(if $passes[0].unresolved_missed then 2 else 1 end) and
    $passes[0].empty_read==false and
    all($passes|to_entries[]; .value.empty_read==(.key==1) and
      .value.discarded==(.key==0 and .value.unresolved_missed) and
      .value.unresolved_missed==any(.value.miss_events[]?; .resolution=="unresolved"));
      .id+" verified-retry trigger") |
  require((.baseline.passes|length)>0 and .baseline.reply==.baseline.passes[-1].reply and
    .baseline.steps==.baseline.passes[-1].steps and (.baseline.passes[-1].discarded|not) and
    all(.baseline.passes[:-1][]; .discarded); .id+" retained pass");
($gold[0]|INDEX(.id)) as $refs |
($spans[0]|INDEX(.id)) as $roles |
($writer[0].rows|INDEX(.id)) as $inputs |
($prior[0]|INDEX(.id)) as $old |
($assistant[0]|INDEX(.id)) as $assist |
($user[0]|INDEX(.id)) as $original |
($sources[0]|INDEX(.id)) as $source |
($openers[0]|INDEX(.id)) as $history |
[.,$prior[0],$assistant[0],$user[0],$gold[0],$spans[0],$writer[0].rows,$sources[0],$openers[0]] |
require(all(.[];length==384 and (map(.id)|unique|length)==384); "coverage or duplicate IDs") |
.[0] |
map(. as $native | $refs[.id] as $g | $roles[.id] as $span | $inputs[.id] as $input |
  $old[.id] as $prior | $assist[.id] as $assistant | $original[.id] as $user |
  $source[.id] as $first | $history[.id] as $opener | .id as $id |
  require($g!=null and $span!=null and $first!=null and $input.prompt==.prompt and
    $prior.prompt==.prompt and $assistant.prompt==.prompt and $user.prompt==.prompt;
    $id+" unmatched ID or prompt") |
  require(($native|del(.baseline.passes[].job_value))==$prior; $id+" predecessor/native mismatch") |
  require($span.job_start>=4 and $span.job_period<$span.historical_prompt_through_assistant_prefix_range[1] and
    $span.job_period+2<($first.first_prompt_ids|length) and
    $span.job_start==$first.job_entry_start and $span.job_period==$first.job_value_end and
    $span.job_start==$input.job_entry_start and $span.job_value_start==$first.job_value_start and
    $opener.expected_source_offset==$span.assistant_reply_range[0] and
    ($first.first_prompt_ids|length)==$opener.expected_source_offset and
    $native.prompt[:$span.assistant_reply_range[1]]==($first.first_prompt_ids+$opener.original_reply_tokens) and
    $native.prompt[$span.job_start:$span.job_period+1]==$span.job_tokens;
    $id+" original user source mismatch") |
  require($g.gold==($g.job+$g.home+$g.job+(if $g.intent=="continue" then $g.home else [] end)+[1]);
    $id+" invalid reference decomposition") |
  [$native,$assistant,$user] | map(retained) |
  require((map(.baseline.passes) | transpose | all(.[]; map(select(.!=null)) as $passes |
    ([$passes[].job_value.event.index|select(.!=null)]|unique) as $targets |
    ($targets|length)<=1 and
    (if ($targets|length)==0 then ($passes|map(del(.job_value))|unique|length)==1 else true end) and
    ($passes|map({steps:.steps[:$targets[0]],job_is,decision:.job_value.event |
      del(.status,.supplied,.emitted_step,.next_lookup,.next_exhaustion)})|unique|length)==1));
    $id+" pretarget parity") |
  {id:$id,intent:$g.intent,ending:$g.ending,pair:$g.pair,wording:$g.wording,roles:$span,
   native:[$native.baseline.passes|to_entries[]|.key as $p|.value|score_pass($native.prompt;$g;$span;"native";$p)],
   assistant:[$assistant.baseline.passes|to_entries[]|.key as $p|.value|score_pass($native.prompt;$g;$span;"assistant";$p)],
   user:[$user.baseline.passes|to_entries[]|.key as $p|.value|score_pass($native.prompt;$g;$span;"user";$p)]})
