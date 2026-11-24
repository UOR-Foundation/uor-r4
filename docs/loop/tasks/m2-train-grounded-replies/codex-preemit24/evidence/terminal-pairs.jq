def count_if(f): map(select(f)) | length;
def hist(f): group_by(f) | map({value:(.[0]|f),n:length});
def firstdiff($x;$y): first(range(0;([$x,$y]|map(length)|max)) as $i|select($x[$i]!=$y[$i])|$i) // null;
def token($id): if $id==null then null elif $id==1 then "<EOS>" else $pieces[0][$id]|implode end;
def req($id): if $id==1 then "stop" elif $id==617 then "home" else error("unknown paired terminal row") end;
# Compute a separate first physical error against the sentence referent at every
# copied value token, including its period. Independent of the writer's receipts.
def source_tape($gold;$job;$home):
 reduce $gold[] as $t ({i:0,start:null,tape:[]};
   if .i==0 then .start=(if $t==617 then $home elif $t==2997 then $job else null end) else . end |
   .tape += [(if .i>=3 and .start!=null then .start+.i-3 else null end)] |
   .i=(if $t==16 then 0 else .i+1 end))|.tape;
def physical($p;$g;$s):
 $p.terminal=="eos" and $p.reply==$g and $g[-1]==1 and
 all(range(0;($g|length));. as $i|$s[$i]==null or $p.steps[$i].source==$s[$i]);
def totals: {
 rows:length,first_exact:count_if(.a[0].exact),last_exact:count_if(.a[-1].exact),last_opposite:count_if(.a[-1].opposite),
 first_eos:count_if(.a[0].eos),last_eos:count_if(.a[-1].eos),last_wrong_eos:count_if(.a[-1].eos and (.a[-1].exact|not)),
 last_abstained:count_if(.a[-1].abstained), retries:count_if(.retry),first_steps:(map(.a[0].steps)|add//0),
 retry_steps:(map(.a[1].steps//0)|add//0),first_wrong:hist(.a[0].wrong_emission),last_wrong:hist(.a[-1].wrong_emission),
 next_expected_on_abstain:(map(select(.a[-1].abstained))|hist(.a[-1].first_missing)),
 prior_first_generation_equal:count_if(.fixed_first),second_prefix_equal:count_if(.retry and .fixed_prefix),
 full_second_equals_native_correct:count_if(.retry and .second_matches_correct),second_refusal_equals_native_prefix:count_if(.a[-1].abstained and .refusal_prefix),
 swap_logged_on_fallback:count_if(.retry and .a[1].swap!=null),final_check:hist(.a[-1].check),
 source_finish_fields_vs_correct:(map(select(.retry))|hist(.source_finish_fields))
};
($raw[0]|INDEX(.id)) as $rows|($baseline[0]|INDEX(.id)) as $prior|($oracle[0]|INDEX(.id)) as $correct|
($refs[0]|INDEX(.id)) as $ref|($conditions[0]|INDEX(.id)) as $cond|
($conditions[0]|group_by(.terminal_pair)|map({key:.[0].terminal_pair,value:map(.id)})|from_entries) as $pairs|
map(. as $s|.id as $id|$ref[$id] as $r|$cond[$id] as $c|$pairs[$c.terminal_pair] as $pair|
 ($pair-[$id])[0] as $mate|$r.gold as $g|$ref[$mate].gold as $alt|firstdiff($g;$alt) as $k|
 $rows[$id].baseline as $b|$b.passes as $ps|$prior[$id].baseline.passes as $stock|
 $correct[$id].baseline.passes[1] as $oracle_pass|
 if (($pair|length)!=2 or ($ps|length)<1 or ($ps|length)>2 or $g[$k-1]!=16 or $alt[$k-1]!=16 or
     req($g[$k])!=$c.terminal_action or req($alt[$k])==$c.terminal_action or
     $b.reply!=$ps[-1].reply or $b.steps!=$ps[-1].steps or $b.empty_read_retry!=(($ps|length)==2))
 then error("invalid pairing, return or budget "+$id) else . end|
 source_tape($g;$s.job;$s.home) as $src|source_tape($alt;$s.job;$s.home) as $alt_src|
 [range(0;($ps|length)) as $j | $ps[$j] as $p | firstdiff($p.reply;$g) as $i |
  physical($p;$g;$src) as $exact|physical($p;$alt;$alt_src) as $opp|
  if ([$p.steps[].emitted]!=$p.reply or $p.empty_read!=($j==1) or
     $p.discarded!=($j==0 and $b.empty_read_retry) or $s.passes[$j].physical!=$exact)
  then error("independent pass count or source grade disagrees "+$id) else . end |
  {end:$p.terminal,steps:($p.steps|length),eos:($p.terminal=="eos" and $p.reply[-1]==1),exact:$exact,opposite:$opp,
   abstained:($p.terminal=="preemit_abstained"),
   wrong_emission:(if $i!=null and $i<($p.reply|length) then [$i,token($g[$i]),token($p.reply[$i])] else null end),
   first_missing:(if $i!=null and $i==($p.reply|length) then [$i,token($g[$i])] else null end),
   decision:($p.steps[$k]|if .==null then null else {index,emitted,entry,form,source,incoming_cursor,lookup_cursor} end),
   release:($p.steps[$k-1]|{index,emitted,source}),swap:$p.terminal_swap,check:$p.terminal_check.status}
 ] as $a|
 {id:$id,mate:$mate,pair:$c.terminal_pair,request:$c.terminal_action,owed:$r.owed,index:$k,retry:$b.empty_read_retry,a:$a,
  fixed_first:($ps[0].steps==$stock[0].steps and $ps[0].reply==$stock[0].reply and
    $ps[0].miss_events==$stock[0].miss_events and $ps[0].period_evidence==$stock[0].period_evidence and
    $ps[0].terminal_check==$stock[0].terminal_check and $ps[0].terminal_swap==$stock[0].terminal_swap and
    $ps[0].mismatch_retry==$stock[0].mismatch_retry and $ps[0].exhaustion_retry==$stock[0].exhaustion_retry),
  fixed_prefix:($ps[1].steps[:$k]==$stock[1].steps[:$k] and $ps[1].steps[:$k]==$oracle_pass.steps[:$k]),
  second_matches_correct:($ps[1].steps==$oracle_pass.steps),refusal_prefix:($ps[1].steps==$oracle_pass.steps[:$k]),
  source_finish_fields:([$ps[1].source_finish,$oracle_pass.source_finish]|map(.//{}) as [$actual,$expected]|
    [([$actual,$expected]|map(keys)|add|unique)[] as $field|select($actual[$field]!=$expected[$field])|$field])}) |
 {overall:totals,groups:(group_by([.request,.owed])|map({request:.[0].request,owed:.[0].owed,counts:totals})),
  pairs:(group_by(.pair)|{n:length,both_original:count_if(all(.[];.a[-1].exact)),both_opposite:count_if(all(.[];.a[-1].opposite)),both_abstained:count_if(all(.[];.a[-1].abstained))}),
  witnesses:(group_by([.request,.owed,.a[-1].end])|map(.[0]))}
