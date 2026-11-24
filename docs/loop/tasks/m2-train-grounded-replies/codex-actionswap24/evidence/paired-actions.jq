def n(f): map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def word:if .==null then null elif .==1 then "<EOS>" else $pieces[0][.]|implode end;
def diff($left;$right):first(range(0;([($left|length),($right|length)]|max)) as $i|select($left[$i]!=$right[$i])|$i)//null;
def obligations($seq;$job;$home):
 reduce $seq[] as $t ({index:0,source:null,out:[]};
   if .index==0 then .source=(if $t==617 then $home elif $t==2997 then $job else null end) else . end|
   .out += [(if .index>=3 and .source!=null then .source+.index-3 else null end)]|
   .index=(if $t==16 then 0 else .index+1 end))|.out;
def matches($p;$g;$copy):
 $p.terminal=="eos" and $p.reply==$g and $p.reply[-1]==1 and
 all(range(0;($copy|length));. as $i|$copy[$i]==null or $p.steps[$i].source==$copy[$i]);
def summary:{rows:length,first:n(.first),returned:n(.ret),first_eos:n(.end=="eos"),returned_eos:n(.final_end=="eos"),
 first_opposite:n(.first_opposite),returned_opposite:n(.returned_opposite),retries:n(.retry),correct_discarded:n(.retry and .first),accepted_inexact:n((.retry|not) and (.first|not)),
 first_steps:(map(.steps[0])|add//0),retry_steps:(map(.steps[1])|add//0),total_steps:(map(.steps|add)|add//0),
 common_prefix_held:n(.matched_prefix),first_divergence:hist(.first_diff),returned_divergence:hist(.ret_diff),decisions:hist([.expected,.choice]),
 reader_status:hist(.observed),swap_applied:n(.swapped),reader_true_positive:n(.opposite_action and .observed=="mismatch"),
 reader_false_positive:n((.opposite_action|not) and .observed=="mismatch"),reader_true_negative:n((.opposite_action|not) and .observed=="match"),
 reader_false_negative:n(.opposite_action and .observed=="match"), verified_flags_returned:n(.observed=="mismatch" and (.retry|not)),
 reasons:hist(.reason),first_terminal:hist(.end),paired_step_cost:(map(.delta)|add//0)};
($raw[0]|INDEX(.id)) as $raw|($clean[0]|INDEX(.id)) as $native|($unobserved[0]|INDEX(.id)) as $off|
($reference[0]|INDEX(.id)) as $refs|($conditions[0]|INDEX(.id)) as $cond|($conditions[0]|group_by(.terminal_pair)|map({key:.[0].terminal_pair,value:map(.id)})|from_entries) as $pairs|
map(. as $s|.id as $id|$cond[$id] as $c|$pairs[$c.terminal_pair] as $ids|
 (if ($ids|length)!=2 then error("unpaired capture") else ($ids-[$id])[0] end) as $pid|$refs[$id] as $ref|$ref.gold as $g|$refs[$pid].gold as $other|
 diff($g;$other) as $k|$raw[$id].baseline as $b|$native[$id].baseline as $base|$off[$id].baseline as $off|
 $b.passes[0] as $p|$b.passes[-1] as $z|diff($p.reply;$g) as $i|diff($z.reply;$g) as $j|
 (obligations($other;$s.job;$s.home)) as $copy|($p.reply==$g or $p.reply==$other) as $legit|
 {id:$id,partner:$pid,pair:$c.terminal_pair,terminal:$c.terminal_action,owed:$ref.owed,fact:$c.fact_id,wording:$c.question_id,
 expected:($g[$k]|word),choice:($p.reply[$k]|word),decision_index:$k,
 first:.passes[0].physical,ret:.passes[-1].physical,end:$p.terminal,final_end:$z.terminal,
 first_opposite:matches($p;$other;$copy),returned_opposite:matches($z;$other;$copy),
 first_diff:(if $i==null then null else [$i,($g[$i]|word),($p.reply[$i]|word)] end),
 ret_diff:(if $j==null then null else [$j,($g[$j]|word),($z.reply[$j]|word)] end),
 matched_prefix:($k!=null and $g[$k-1]==16 and $p.reply[:$k]==$g[:$k] and $p.steps[:$k]==$base.passes[0].steps[:$k]),
 raw_step_match:([$b.passes[].steps]==[$off.passes[].steps] and $b.empty_read_retry==$off.empty_read_retry and $b.reply==$off.reply and
   [$b.passes[]|[.miss_events,.period_evidence,.exhaustion_retry,.terminal,.reply]]
    ==[$off.passes[]|[.miss_events,.period_evidence,.exhaustion_retry,.terminal,.reply]]),
 cursor:$p.steps[$k].incoming_cursor,emitted_source:$p.steps[$k].source,release_source:$p.steps[$k-1].source,
 swapped:($p.terminal_swap!=null),observed:$p.terminal_check.status,
 opposite_action:($p.reply[$k]==$other[$k]),reader_request:$p.terminal_check.requested,reader_result:$p.terminal_check.executed,
 retry,reason:$p.exhaustion_retry.reason,delta:(($p.steps|length)-($base.passes[0].steps|length)),
 steps:[($p.steps|length),([$b.passes[1:][]|.steps|length]|add//0)],boundary_action:$p.steps[$k].action,
 legal_pair:($k!=null and ([$g[$k],$other[$k]]|sort)==[1,617] and $cond[$pid].terminal_action!=$c.terminal_action and
 $refs[$pid].owed==$ref.owed and $refs[$pid].job==$ref.job and $refs[$pid].home==$ref.home),legit:$legit})|
if any(.[];(.legal_pair|not) or (.raw_step_match|not)) then error("pair or observation isolation mismatch") else . end|
{overall:summary,by_request:(group_by([.terminal,.owed])|map({terminal:.[0].terminal,owed:.[0].owed,counts:summary})),
 by_wording:(group_by(.wording)|map({wording:.[0].wording,counts:summary})),
 both_pair_exact:(group_by(.pair)|{pairs:length,returned:n(all(.[];.ret)),both_opposite:n(all(.[];.returned_opposite))}),
 witnesses:(group_by([.terminal,.owed,.choice,.ret])|map(.[0]))}
