# Read each emitted word and source from the raw integer record. Track the two physical source
# intervals independently, so the shorter control can release before the requested job period.
def demand($ok;$why): if $ok then . else error($why) end;
def word($dict;$id):
  if $id==null or $id==4294967295 then null else ($dict[$id|tostring]//error("unknown token"))|gsub("Ġ";" ")|gsub("Ċ";"\n") end;
def site($p;$i;$dict):
  $p.steps[$i] as $s |
  if $s==null then {offset:$i} else
   {offset:$i,id:$s.raw[22],word:word($dict;$s.raw[22]),
    source:(if $s.raw[21]==4294967295 then null else $s.raw[21] end),
    incoming:$s.incoming_cursor,lookup:$s.lookup_cursor,before:$s.active_before,after:$s.active_after,
    action:$s.action,form:$s.form,kind:$s.raw[0],entry:$s.raw[16:21],
    release_armed:$s.release_armed,release_pending:$s.release_pending,
    proposal_word:word($dict;$s.stock_token),proposal_source:$s.stock_source}
  end;
def trace_span($p;$r;$v;$role;$dict):
  $r.sources[$role] as $span | ($span.period-$span.start+1) as $width |
  [range(0;$width) as $d | site($p;$v+$d;$dict) as $s |
    {k:$d,offset:($v+$d),want:$r.prompt[$span.start+$d],want_source:($span.start+$d),
     id:$s.id,word:$s.word,source:$s.source,
     matches_id:($s.id==$r.prompt[$span.start+$d]),matches_source:($s.source==$span.start+$d),
     before:$s.before,after:$s.after,action:$s.action,release_armed:$s.release_armed}] as $path |
  site($p;$v+$width-1;$dict) as $period | site($p;$v+$width;$dict) as $next |
  (all($path[];.matches_id)) as $all_words |
  (all($path[];.matches_id and .matches_source)) as $all_reads |
  (if $all_reads and $period.release_armed then
     first($p.job_value_entry_receipt.lookups[]? | select(.index==$next.offset)) // null
   else null end) as $post |
  {start:$span.start,end:$span.period,width:$width,path:$path,
   head_id:$path[0].matches_id,head_read:($path[0].matches_id and $path[0].matches_source),
   second_id:$path[1].matches_id,second_read:($path[1].matches_id and $path[1].matches_source),
   all_words:$all_words,all_reads:$all_reads,first_bad_word:([$path[]|select(.matches_id|not)|.offset]|first),
   first_bad_source:([$path[]|select(.matches_source|not)|.offset]|first),
   period:$period,physical_period:($period.id==$r.prompt[$span.period] and $period.source==$span.period),
   cleared_at_period:($all_reads and $period.before==$span.period-1 and $period.after==null),
   armed_at_period:($all_reads and $period.release_armed==true),after_period:$next,
   post_decision:($post|if .==null then null else
     {index,incoming_cursor,lookup_cursor,release_pending:.decision.release_pending,release_consumed:.decision.release_consumed,
      candidate_address,candidate_token,physical_next:word($dict;.candidate_token),native_ahead,
      native_next_source:.native_next.source,native_next_id:.native_next.token,effective_forms,held_failed_read,
      held_winner,ladder_winner,emitted,source,outgoing_cursor,action,terminal} end),
   eos_immediately_after:($all_reads and $next.id==1 and $p.terminal=="eos" and ($p.reply|length)==$next.offset+1)};
def trace_attempt($p;$r;$prior;$dict):
  ($r.home_period+4) as $v | ($r.prompt|length) as $b |
  (if $p==null then {passes:[],steps:[],reply:[],terminal:"absent"} else $p end) as $pass |
  ($prior.two_copies and $prior.fixed_opener and $prior.job_from_assistant and $prior.is_token and
    $prior.is.source==null and $pass.job_successor_receipt.connector_lookup.ladder_winner.ladder_winner=="row_agreement") as $ready |
  {terminal:$pass.terminal,steps:($pass.steps|length),discarded:$pass.discarded,
   eligible:($r.pending=="job" and $ready),two_copies:$prior.two_copies,
   physical_exact:$prior.exact,literal_exact:$prior.literal_exact,wrong:$prior.wrong,wrong_copy:$prior.wrong_copy,
   exhaustion:$pass.exhaustion,retry:$pass.exhaustion_retry,
   your:site($pass;$v-3;$dict),job:site($pass;$v-2;$dict),is:site($pass;$v-1;$dict),
   entry:site($pass;$v;$dict),second:site($pass;$v+1;$dict),
   spans:(if $r.pending=="job" and $ready then
     {job:trace_span($pass;$r;$v;"job";$dict),home:trace_span($pass;$r;$v;"home";$dict)} else null end)};
($tok[0].model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries) as $vocab |
($vocab+($tok[0].added_tokens|map({key:(.id|tostring),value:.content})|from_entries)) as $dict |
($ref[0].rows|INDEX(.id)) as $refs | ($raw[0].rows|INDEX(.id)) as $runs |
[.[] | . as $baseline | $refs[.id] as $r | $runs[.id] as $x |
  $r.sources.job as $j | $r.sources.home as $h |
  demand($j.period-$j.start>=2 and $h.period-$h.start>=2 and
    ($j.period<$h.start or $h.period<$j.start) and
    $r.prompt[$j.start]==$r.prompt[$h.start] and $r.prompt[$j.start+1]!=$r.prompt[$h.start+1] and
    $r.prompt[$j.period]==16 and $r.prompt[$h.period]==16 and
    ($r.user_ranges[-1]|.[0]<=$j.start and $j.period<.[1] and .[0]<=$h.start and $h.period<.[1]);
    "sources fail the same-head, distinct second-token, period or current-user controls "+.id) |
  {id,pair,action,wording,job_text:.job_text,home_text:.home_text,original_job,original_home,base,retries,steps,
   expected_head:word($dict;$r.prompt[$j.start]),job_second:word($dict;$r.prompt[$j.start+1]),
   home_second:word($dict;$r.prompt[$h.start+1]),expected_job_period:$r.third_period,
   first:trace_attempt($x.passes[0];$r;$baseline.first;$dict),
   returned:trace_attempt($x.passes[-1];$r;$baseline.returned;$dict)}]
