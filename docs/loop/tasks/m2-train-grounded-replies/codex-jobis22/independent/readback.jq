def require($test; $message):
  if $test then . else error($message) end;
def miss($actual; $expected; $start):
  first(range($start; ([($actual|length),($expected|length)]|max)) as $i |
    select($actual[$i]!=$expected[$i]) | $i) // null;
def address($source; $tape; $prompt_end; $q):
  {address:$source,token:(if $source==null then null else $tape[$source] end),
   role:(if $source==null then "none"
     elif $source>=$prompt_end then "generated_assistant"
     elif $source>=$q.question_start and $source<$q.question_end then "current_user_question"
     else "other_prompt" end)};
def stock_observation:
  .job_is.event as $e |
  if $e==null then null else
    {normal:$e.normal,literal:$e.literal,proposal_raw:.steps[$e.index].proposal_raw,
     lookup:(first(.job_carry.decisions[]? | select(.index==$e.index)).lookup // null)}
  end;
def wire_read: if .==null then null else {token,source,entry} end;
def read($p; $i; $tape; $prompt_end; $q):
  if $i==null then null else
    $p.steps[$i] as $s |
    (first($p.job_carry.decisions[]? | select(.index==$i)) // null) as $d |
    {index:$i, emitted:($s!=null),token:$s.emitted,
      incoming:address((if $s==null then $d.lookup.incoming_cursor else $s.incoming_cursor end);$tape;$prompt_end;$q),
      lookup:address((if $s==null then $d.lookup.lookup_cursor else $s.lookup_cursor end);$tape;$prompt_end;$q),
      emitted_source:address($s.source;$tape;$prompt_end;$q),
      stock_source:address($s.stock_source;$tape;$prompt_end;$q),
      carry_incoming:$d.lookup.incoming_cursor,carry_lookup:$d.lookup.lookup_cursor,
      carry_winner:$d.lookup.winner,
      carry_outcome:$d.lookup.outcome,
      form:$s.form,entry:$s.entry,kind:$s.kind,action:$s.action,
      raw:$s.raw}
  end;
def wrong($p; $gold; $offset; $tape; $prompt_end; $q):
  if $offset==null then null else
    {offset:$offset,expected:$gold[$offset],
     previous:(if $offset==0 then null else read($p;$offset-1;$tape;$prompt_end;$q) end),
     decision:read($p;$offset;$tape;$prompt_end;$q)}
  end;
def read_pass($prompt; $g; $q; $mode; $pass):
  . as $p |
  ($prompt|length) as $end |
  ($prompt+.reply) as $tape |
  .form_order.event as $order |
  (($g.job|length)+($g.home|length)+2) as $reference_index |
  .job_is.event as $event |
  ($event.index // $reference_index) as $i |
  ($event.status=="native" or $event.status=="supplied") as $hit |
  .steps[$i-1] as $job |
  .steps[$i] as $s |
  ($s // .exhaustion) as $decision |
  .steps[$i+1] as $next |
  ($end+1) as $job_source |
  ($job_source+1) as $is_source |
  ($g.id+" "+$mode+" pass "+($pass|tostring)+" ") as $label |
  require(.reply==[.steps[].emitted] and ((.terminal=="eos")==(.reply[-1]==1));
    $label+"reply/terminal readback") |
  require(all(.steps[];
    .raw[22]==.emitted and .raw[16:21]==.entry and .raw[21]==(.source//4294967295) and
    (.proposal_raw==null or (.proposal_raw[14]==(.lookup_cursor//4294967295) and
      .proposal_raw[21]==(.stock_source//4294967295) and .proposal_raw[22]==.stock_token)) and
    (.source==null or (.source >= 0 and .source < $end+.index and $tape[.source]==.emitted)) and
    (.stock_source==null or (.stock_source>=0 and .stock_source<$end+.index and $tape[.stock_source]==.stock_token)) and
    .incoming_cursor==(if .index==0 then null else $p.steps[.index-1].source end));
    $label+"full-stream source or cursor readback") |
  require(.job_is.mode==$mode; $label+"wrong arm metadata") |
  require(
    if $hit then ([.steps[] | select(.action=="job_is_successor" or .action=="job_is_literal")]|length)==
      (if $mode=="native" then 0 else 1 end)
    else $event.supplied==null and
      all(.steps[]; .action!="job_is_successor" and .action!="job_is_literal") end;
    $label+"intervention scope or missed-guard supply") |
  if $hit then
  require($order.decision.index==$i-1 and $order.assistant_address==$job_source and
    $job.index==$i-1 and $job.form==1223 and $job.emitted==1541 and $job.source==$job_source and
    $job_source<$end+$i-1 and $tape[$job_source]==1541;
    $label+"fixed authenticated job read") |
  require($event.index==$i and $event.job_source==$job_source and $event.job_token==1541 and $decision.index==$i and
    $event.incoming_cursor==$decision.incoming_cursor and $event.lookup_cursor==$decision.lookup_cursor and
    $decision.incoming_cursor==$job_source and $decision.lookup_cursor==$job_source;
    $label+"target index or cursor mismatch") |
  require($event.successor_source==$is_source and $is_source<$end+$i and
    $is_source<$end+(first(range(0;$i) as $j | select($p.reply[$j]==16) | $j) // -1) and
    $tape[$end+$i-3:$end+$i]==[16,2997,1541] and
    $event.successor_token==$tape[$is_source];
    $label+"physical is successor mismatch") |
  require(
    if $mode=="native" then $event.status=="native" and $event.supplied==null and
       (if $s==null then $event.normal==null
        else ($event.normal|wire_read)=={token:$s.emitted,source:$s.source,entry:$s.entry} end)
    elif $mode=="successor" then $event.status=="supplied" and $s.emitted==$tape[$is_source] and $s.source==$is_source and $s.entry==[3,0,0,0,0] and
       ($event.supplied|wire_read)=={token:$s.emitted,source:$s.source,entry:$s.entry}
    elif $mode=="literal" then $event.status=="supplied" and $s.emitted==435 and $s.source==null and
       $s.entry==[1,0,0,0,435] and
       ($event.supplied|wire_read)=={token:$s.emitted,source:$s.source,entry:$s.entry} and
       $event.literal.token==435 and $event.literal.source==null and $event.literal.entry==$s.entry and
       $event.literal.slot!=null and $event.literal.rank!=null
    else false end; $label+"selected source, entry or token mismatch") |
  require($next==null or $next.incoming_cursor==$s.source; $label+"first repeated value inherited wrong source")
  else .
  end |
  {pass:$pass,discarded,terminal,reply,exhaustion,
   exact:(.terminal=="eos" and .reply==$g.gold),
   content_exact:((if .reply[-1]==1 then .reply[:-1] else .reply end)==$g.gold[:-1]),
   boundary:{outcome:($event.status//"boundary_miss"),reference_index:$reference_index,
     observed_index:$event.index,successor_is_expected:(if $hit then $event.successor_token==$g.gold[$reference_index] else null end),
     job:(if $hit then read($p;$i-1;$tape;$end;$q) else null end),
     target:(if $hit then read($p;$i;$tape;$end;$q) else null end),event:$event},
   next:(if $hit then read($p;$i+1;$tape;$end;$q) +
     {expected:$g.gold[$reference_index+1],
      expected_value_address:($is_source+1),
      from_first_job_value:($next.source==$is_source+1),
      matches_expected:($next.emitted==$g.gold[$reference_index+1])}
     else null end),
   first_wrong:wrong($p;$g.gold;miss(.reply;$g.gold;0);$tape;$end;$q),
   first_wrong_after_target:(if $hit then wrong($p;$g.gold;miss(.reply;$g.gold;$i+1);$tape;$end;$q) else null end)};
def retained:
  require((.baseline.passes|length)>0 and .baseline.reply==.baseline.passes[-1].reply and
    .baseline.steps==.baseline.passes[-1].steps and (.baseline.passes[-1].discarded|not);
    .id+" invalid retained pass");
($gold[0]|INDEX(.id)) as $refs |
($questions[0]|INDEX(.id)) as $current |
($writer[0].rows|INDEX(.id)) as $inputs |
($prior[0]|INDEX(.id)) as $original |
($successor[0]|INDEX(.id)) as $successors |
($literal[0]|INDEX(.id)) as $literals |
[.,$prior[0],$successor[0],$literal[0]] |
require(all(.[];length==($refs|length) and (map(.id)|unique|length)==length); "coverage or duplicate IDs") |
.[0] |
map(. as $native | $refs[.id] as $g | $current[.id] as $q | $inputs[.id] as $w |
  $original[.id] as $prior | $successors[.id] as $successor | $literals[.id] as $literal |
  require($g!=null and $q!=null and $w.prompt==$native.prompt and
    $prior.prompt==$native.prompt and $successor.prompt==$native.prompt and $literal.prompt==$native.prompt;
    .id+" unmatched row or prompt") |
  require(($native|del(.baseline.passes[].job_is))==$prior;
    .id+" previous assistant vs new native raw replay mismatch") |
  require($native.prompt[$q.question_start:$q.question_end]==$q.question_token_ids and
    ($q.question_text|sub("^ +";""))==$g.question; .id+" current question address mismatch") |
  require($g.gold==($g.job+$g.home+$g.job+(if $g.intent=="continue" then $g.home else [] end)+[1]);
    .id+" invalid reference decomposition") |
  [$native,$successor,$literal] | map(retained) |
  require((map([.baseline.passes[] | stock_observation]) | transpose |
     all(.[]; (map(select(.!=null)) | unique | length)<=1)); $g.id+" pre-intervention stock reads differ") |
  require(
    (map(.baseline.passes) | transpose |
     all(.[]; map(select(.!=null)) as $passes |
       ([$passes[].job_is.event.index | select(.!=null)]|unique) as $targets |
       ($targets|length)<=1 and ($passes|map(.steps[:$targets[0]])|unique|length)==1));
    $g.id+" full raw prefixes differ") |
  {id:$g.id,intent:$g.intent,ending:$g.ending,pair:$g.pair,wording:$g.wording,
   native:[$native.baseline.passes|to_entries[]|.key as $p|.value|read_pass($native.prompt;$g;$q;"native";$p)],
   successor:[$successor.baseline.passes|to_entries[]|.key as $p|.value|read_pass($native.prompt;$g;$q;"successor";$p)],
   literal:[$literal.baseline.passes|to_entries[]|.key as $p|.value|read_pass($native.prompt;$g;$q;"literal";$p)]})
