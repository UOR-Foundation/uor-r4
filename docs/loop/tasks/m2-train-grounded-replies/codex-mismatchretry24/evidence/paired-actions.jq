def n(f): map(select(f)) | length;
def hist(f): group_by(f) | map({value:(.[0]|f),n:length});
def word: if .==null then null elif .==1 then "<EOS>" else $pieces[0][.]|implode end;
def wrong($g;$p):
 first(range(0;([$g,$p]|map(length)|max)) as $i|select($g[$i]!=$p[$i])|
   [$i,($g[$i]|word),($p[$i]|word)])//null;
# The copied part begins after each three-token job or home opener.
def physical($pass;$gold;$job;$home):
 ($pass.reply==$gold and $pass.terminal=="eos" and $gold[-1]==1) and
 (reduce range(0;($gold|length)) as $i ({at:0,start:null,ok:true};
   $gold[$i] as $t |
   if .at==0 then .start=(if $t==617 then $home elif $t==2997 then $job else null end) else . end |
   if .at>=3 and .start!=null then .ok=(.ok and $pass.steps[$i].source==.start+.at-3) else . end |
   .at=(if $t==16 then 0 else .at+1 end))|.ok);
def signature: del(.discarded,.mismatch_retry);
def summarize: {
 rows:length, first_exact:n(.attempts[0].original),returned_exact:n(.attempts[-1].original),
 first_alternate:n(.attempts[0].alternate),returned_alternate:n(.attempts[-1].alternate),
 first_eos:n(.attempts[0].end=="eos"),returned_eos:n(.attempts[-1].end=="eos"),
 retries:n(.retry),first_steps:(map(.attempts[0].steps)|add),fallback_steps:(map(.attempts[1].steps//0)|add),
 first_wrong:hist(.attempts[0].wrong),returned_wrong:hist(.attempts[-1].wrong),
 returned_check:hist(.attempts[-1].status),reasons:hist(.attempts[0].causes),
 fallback_check:(map(select(.retry))|hist(.attempts[1].status)),old_fallback_compared:n(.oracle_compare)};
($raw[0]|INDEX(.id)) as $runs|($off[0]|INDEX(.id)) as $off|
($clean[0]|INDEX(.id)) as $base|($trans[0]|INDEX(.id)) as $trans|
($oracle[0]|INDEX(.id)) as $oracle|($refs[0]|INDEX(.id)) as $refs|
($conditions[0]|INDEX(.id)) as $labels|
($conditions[0]|group_by(.terminal_pair)|map({key:.[0].terminal_pair,value:map(.id)})|from_entries) as $pairs|
map(. as $s|.id as $id|$labels[$id] as $l|$pairs[$l.terminal_pair] as $pair|($pair-[$id])[0] as $mate|
 $refs[$id].gold as $g|$refs[$mate].gold as $alt|wrong($g;$alt)[0] as $k|
 $runs[$id].baseline as $b|$b.passes as $ps|$base[$id].baseline.passes[0] as $stock|
 $oracle[$id].baseline.passes[1] as $ref|$trans[$id].baseline.passes[1] as $t|
 if (($pair|length)!=2 or $l.terminal_action==$labels[$mate].terminal_action or
     ([$g[$k],$alt[$k]]|sort)!=[1,617] or $g[$k-1]!=16 or $b.reply!=$ps[-1].reply or
     $b.empty_read_retry!=(($ps|length)==2) or ($ps|length)>2 or
     ($ps[0]|signature)!=($off[$id].baseline.passes[0]|signature) or
     $ps[0].steps[:$k]!=$stock.steps[:$k]) then error("pair, frozen first pass, or return "+$id) else . end|
 [range(0;($ps|length)) as $j|$ps[$j] as $p|
   (physical($p;$g;$s.job;$s.home)) as $original|
   (physical($p;$alt;$s.job;$s.home)) as $alternate|
   if ($s.passes[$j].physical!=$original or ($original and $alternate) or
       $p.reply!=[$p.steps[].emitted] or $p.discarded!=($j==0 and $b.empty_read_retry) or
       ($j==1 and ($p.empty_read!=true or ($p.steps[:$k]!=$t.steps[:$k]) or
        ($ref!=null and $p.steps[:$k]!=$ref.steps[:$k]) or
        ($arm=="transient-on" and $ref!=null and $p.steps!=$ref.steps))))
   then error("attempt source, steps, fallback prefix or disposition "+$id) else . end|
   {original:$original,alternate:$alternate,wrong:wrong($g;$p.reply),steps:($p.steps|length),
    end:$p.terminal,status:$p.terminal_check.status,causes:($p.mismatch_retry.causes//[]),
    requested:$p.terminal_check.requested,executed:$p.terminal_check.executed}] as $attempts|
 {id:$id,pair:$l.terminal_pair,request:$l.terminal_action,owed:$refs[$id].owed,retry:$b.empty_read_retry,
  oracle_compare:($ref!=null and ($ps|length)==2),index:$k,attempts:$attempts}) |
 {overall:summarize,by_request:(group_by([.request,.owed])|map({request:.[0].request,owed:.[0].owed,counts:summarize})),
 witnesses:(group_by([.request,.owed])|map(.[0]))}
