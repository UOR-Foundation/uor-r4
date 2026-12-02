# Reconstruct the tape as it stood before each emitted word, then follow the requested third sentence.
def check($condition; $message): if $condition then . else error($message) end;
def text_of($dict; $id):
  if $id == null then null else ($dict[$id|tostring] // error("unmapped token")) | gsub("Ġ";" ") | gsub("Ċ";"\n") end;
def step_at($p; $k; $dict):
  $p.steps[$k] as $s |
  if $s == null then {offset:$k} else
    {offset:$k,id:$s.raw[22],token:text_of($dict;$s.raw[22]),
     source:(if $s.raw[21]==4294967295 then null else $s.raw[21] end),
     incoming:$s.incoming_cursor,lookup:$s.lookup_cursor,form:$s.form,action:$s.action,
     raw_kind:$s.raw[0],entry:$s.raw[16:21]}
  end;
def trace_pass($r; $p; $scored; $rival; $dict):
  ($r.prompt|length) as $base | ($r.prompt + $p.reply) as $tape |
  ($r.home_period+1) as $i | ($r.sources.job) as $original |
  check(all($p.steps|to_entries[]; .key as $k | .value as $s |
    $s.index==$k and $s.emitted==$s.raw[22] and $p.reply[$k]==$s.raw[22] and
    (if $s.raw[21]==4294967295 then $s.source==null
     else $s.source==$s.raw[21] and $s.source>=0 and $s.source<$base+$k and $tape[$s.source]==$s.raw[22] end));
    "raw token or physical address disagreement "+$r.id) |
  step_at($p;$i;$dict) as $your | step_at($p;$i+1;$dict) as $job |
  step_at($p;$i+2;$dict) as $is | step_at($p;$i+3;$dict) as $entry |
  ($scored.two_copies and $your.id==2997 and $your.source==$base) as $fixed |
  ($fixed and $job.id==1541) as $has_job | ($has_job and $is.id==435) as $has_is |
  ($has_is and $entry.id==$r.prompt[$original.start]) as $value_id |
  ($p.job_successor_receipt.connector_lookup // null) as $observed |
  {terminal:$p.terminal,discarded:$p.discarded,steps:($p.steps|length),retry:$p.exhaustion_retry,
   wrong:$scored.wrong,wrong_copy:$scored.first_physical_miss,
   two_copies:$scored.two_copies,exact:$scored.exact,
   literal_exact:($p.terminal=="eos" and $p.reply==$r.expected and $p.reply[-1]==1),
   your:$your,job:$job,is:$is,value:$entry,fixed_opener:$fixed,job_token:$has_job,
   job_from_assistant:($has_job and $job.source==$base+1),
   job_from_rival:($has_job and $job.source==$rival+1),
   is_token:$has_is, is_from_assistant:($has_is and $is.source==$base+2),
   is_from_rival:($has_is and $is.source==$rival+2),
   original_value_token:$value_id,original_entry:($value_id and $entry.source==$original.start),
   full_third_copy:$scored.third_copy, exhaustion:$p.exhaustion,
   reached_conn:($has_job and (($p.steps|length)>$i+2 or $p.exhaustion.index==$i+2)),
   receipt:($p.job_successor_receipt|if .==null then null else del(.connector_lookup) end),
   native_connector:($observed|if .==null then null else
     {index,incoming_cursor,lookup_cursor,native_floor,native_ceiling,
      candidate_address,candidate_token,physical_word:text_of($dict;.candidate_token),
      native_ahead,native_next_token:.native_next.token,native_next_source:.native_next.source,
      effective_forms,held_failed_read,held_winner,ladder_winner,emitted,source,outgoing_cursor,terminal} end)};
($tok[0].model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries) as $vocab |
($vocab+($tok[0].added_tokens|map({key:(.id|tostring),value:.content})|from_entries)) as $dict |
($ref[0].rows|INDEX(.id)) as $references | ($raw[0].rows|INDEX(.id)) as $runs |
($rivals[0].rows|INDEX(.id)) as $wrong |
[.rows[] | . as $baseline | $references[.id] as $r | $runs[.id] as $x | $wrong[.id].rival_your_index as $addr |
 check(($addr|type)=="number" and $r.prompt[$addr:$addr+2]==[2997,1541] and
   ($r.prompt[$addr+2]!=435 and $r.prompt[$addr+2]!=null) and
   ($r.user_ranges[-1]|.[0]<=$addr and $addr+2<.[1]);"invalid control bigram "+$r.id) |
 {id,pair,action,wording,original_job:.job,original_home:.home,job_text:$r.sources.job.value,home_text:$r.sources.home.value,
  base:($r.prompt|length),rival_your:$addr,rival_job:($addr+1),rival_after_job:text_of($dict;$r.prompt[$addr+2]),
  retries,steps,passes:($x.passes|length),
  first:trace_pass($r;$x.passes[0];$baseline.first;$addr;$dict),
  returned:trace_pass($r;$x.passes[-1];$baseline.returned;$addr;$dict)}]
