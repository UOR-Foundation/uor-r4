# Reconcile emitted integer words with the physical tape visible before each emission.
def require($ok;$why): if $ok then . else error($why) end;
def word($dict;$id):
  if $id==null then null else ($dict[($id|tostring)]//error("unmapped token"))|gsub("Ġ";" ")|gsub("Ċ";"\n") end;
def count(f):map(select(f))|length;
def hist(f):map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def point($p;$i;$dict):
  $p.steps[$i] as $s |
  if $s==null then {offset:$i} else
    {offset:$i,id:$s.raw[22],token:word($dict;$s.raw[22]),
     address:(if $s.raw[21]==4294967295 then null else $s.raw[21] end),
     incoming:$s.incoming_cursor,lookup:$s.lookup_cursor,action:$s.action,form:$s.form,
     raw_ahead:(if $s.raw[15]==4294967295 then null else $s.raw[15] end),
     raw_layer:$s.raw[0],entry:$s.raw[16:21]}
  end;
def physical_pass($r;$p;$rival;$dict):
  ($r.prompt|length) as $base | ($r.home_period+1) as $i |
  ($r.prompt + $p.reply) as $tape |
  require((($p.reply|length)==($p.steps|length)) and
    all(($p.steps|to_entries[]); . as $s |
      $s.value.index==$s.key and $s.value.emitted==$p.reply[$s.key] and $s.value.raw[22]==$s.value.emitted and
      (if $s.value.raw[21]==4294967295 then $s.value.source==null else
         $s.value.source==$s.value.raw[21] and $s.value.source>=0 and $s.value.source<$base+$s.key and
         $tape[$s.value.source]==$s.value.emitted end));
    "invalid raw word or impossible read address on "+$r.id) |
  point($p;$i;$dict) as $your | point($p;$i+1;$dict) as $job |
  point($p;$i+2;$dict) as $is | point($p;$i+3;$dict) as $value |
  ($r.sources.job.period-$r.sources.job.start+1) as $n |
  ($your.id==2997) as $opened | ($opened and $job.id==1541) as $job_word |
  ($job_word and $is.id==435) as $connector |
  ($connector and $value.id==$r.prompt[$r.sources.job.start]) as $value_word |
  ([range(0;$n) as $k | ($p.steps[$i+3+$k].source==$r.sources.job.start+$k and
         $p.reply[$i+3+$k]==$r.prompt[$r.sources.job.start+$k])] | all) as $whole_value |
  {offset:$i, terminal:$p.terminal, your:$your,job:$job,is:$is,value:$value,
   exhaustion:$p.exhaustion,exhaustion_retry:$p.exhaustion_retry,discarded:$p.discarded,
   successor_exhausted:($p.terminal=="exhausted" and $p.exhaustion.index==$i+1),
   exhausted_cursor_is_opener:($p.terminal=="exhausted" and $p.exhaustion.index==$i+1 and $opened and
           $your.address!=null and $p.exhaustion.incoming_cursor==$your.address and $p.exhaustion.lookup_cursor==$your.address),
   exhaustion_next_inside_native_prompt:(if $p.terminal=="exhausted" and $p.exhaustion.index==$i+1 and $p.exhaustion.lookup_cursor!=null
       then ($p.exhaustion.lookup_cursor+1 < $base) else null end),
   opener_receipt:$p.job_opener_receipt,
   output_job_start:$base,rival:$rival,actual_job_start:$r.sources.job.start,
   job_source_end:$r.sources.job.period,
   observed_assistant_prefix:($p.reply[:3]==[2997,1541,435]),
   genuine_source_token:$tape[$base],genuine_successor:word($dict;$tape[$base+1]),
   rival_source_token:$r.prompt[$rival],rival_successor:word($dict;$r.prompt[$rival+1]),
   two_copies:all(range(0;$i); . as $k|$p.reply[$k]==$r.expected[$k] and
        ($r.copy[$k]==null or $p.steps[$k].source==$r.copy[$k])),
   opened:$opened, authentic_open:($opened and $your.address==$base),
   wrong_open:($opened and $your.address==$rival), job_word:$job_word,
   assistant_job_successor:($job_word and $job.address==$base+1),
   rival_physical_successor:($opened and $job.address==$rival+1),
   successor_id_matches_rival:($opened and $job.id==$r.prompt[$rival+1]),
   connector:$connector, first_value_token:$value_word,
   original_entry:($value_word and $value.address==$r.sources.job.start),
   full_third:($connector and $whole_value),
   literal_exact:($p.terminal=="eos" and $p.reply==$r.expected and $p.reply[-1]==1),
   final:point($p;$i+3+$n;$dict)};
def counts:
  {n:length,home_period:count(.two_copies),opener_word:count(.opened),
   assistant_opener:count(.authentic_open),rival_opener:count(.wrong_open),job_word:count(.job_word),
   successor_exhaustions:count(.successor_exhausted),retained_cursor_at_exhaustion:count(.exhausted_cursor_is_opener),
   exhausted_with_address_inside_native_prompt:count(.exhaustion_next_inside_native_prompt==true),
   assistant_job_successor:count(.assistant_job_successor),rival_physical_successor:count(.rival_physical_successor),
   successor_id_matches_rival:count(.successor_id_matches_rival),full_opener:count(.connector),
   first_value_token:count(.first_value_token),original_value_start:count(.original_entry),
   full_third_through_source_period:count(.full_third),literal_exact:count(.literal_exact),
   next_after_opener:(map(select(.opened))|hist([.job.token,.job.action])),
   value_after_full_opener:(map(select(.connector))|hist([.value.token,.value.action]))};
($tok[0].model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries) as $words |
($words+($tok[0].added_tokens|map({key:(.id|tostring),value:.content})|from_entries)) as $dict |
($ref[0].rows|INDEX(.id)) as $rs | ($rivals[0].rows|INDEX(.id)) as $aside |
($raw[0].rows|INDEX(.id)) as $results |
[.rows[] | . as $base | $rs[.id] as $r | $results[.id] as $x | $aside[.id].decoy_opener_index as $a |
 require(($a|type)=="number" and $r.prompt[$a]==2997 and $r.prompt[$a+1]!=1541 and
   any($r.user_ranges[];.[0]<=$a and $a+1<.[1]);"invalid equal-token decoy: "+.id) |
 {reply:[],steps:[],terminal:$x.terminal} as $none |
 {id,pair,action,wording,job,home,job_text:$r.sources.job.value,home_text:$r.sources.home.value,
  first_wrong:.first.wrong,returned_wrong:.returned.wrong,first_exact:.first.exact,
  returned_exact:.returned.exact,retries,steps,
  first:physical_pass($r;($x.passes[0]//$none);$a;$dict),
  returned:physical_pass($r;($x.passes[-1]//$none);$a;$dict)}] as $rows |
{rows:$rows,
 thirds:($rows|map(select(.action=="job"))|{first:(map(.first)|counts),returned:(map(.returned)|counts)}),
 stops:($rows|map(select(.action=="stop"))|
   {n:length,first_exact:count(.first_exact),returned_exact:count(.returned_exact),emitted_eos_at_home:count(.returned.your.id==1)})}
