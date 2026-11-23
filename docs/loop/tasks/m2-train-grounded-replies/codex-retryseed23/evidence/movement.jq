# Reconstruct the address expected at each copy slot from complete sentences and
# original role-local scans. Compute text and pure-address differences separately.
def piece: if .==null then null elif .==1 then "<EOS>" else $tokens[0][.]|implode end;
def sources($gold;$r):
 reduce $gold[] as $token ({at:null,index:0,out:[]};
 if .index==0 then .at=(if $token==2997 then $r.job elif $token==617 then $r.home else null end) else . end |
 .out += [(if .index>=3 and .at!=null then .at+.index-3 else null end)] |
 if $token==16 then .index=0 else .index+=1 end)|.out;
def measure($p;$step;$sources):
 (first(range(0;($sources|length)) as $i|
  select($sources[$i]!=null and $sources[$i]!=$step.steps[$i].source)|
  [$i,$sources[$i],$step.steps[$i].source]) // null) as $addr |
 {text_wrong:($p.wrong|if .==null then null else [.[0],(.[1]|piece),(.[2]|piece)] end),address_wrong:$addr,
 exact:$p.physical,text_exact:$p.exact,terminal:$p.terminal};
def n(f): map(select(f))|length;
def hist(f): group_by(f)|map({value:(.[0]|f),n:length});
def totals:
 {n:length,exact_first:n(.first.exact),exact_returned:n(.last.exact),text_exact:n(.last.text_exact),
  retries:n(.retry),first_attempt_wrong:hist(.first.text_wrong),returned_wrong:hist(.last.text_wrong),
  first_address_offset:hist(.first.address_wrong[0]),returned_address_offset:hist(.last.address_wrong[0])};
def pure: if .==null then null else [.index,.expected_source,.actual_source] end;
($grade[0]|INDEX(.id)) as $grade | ($cond[0]|INDEX(.id)) as $c | ($refs[0]|INDEX(.id)) as $g | ($raw[0]|INDEX(.id)) as $o |
map(. as $r | $o[.id].baseline.passes as $p | $c[.id] as $t | sources($g[.id].gold;$r) as $s |
 if any(range(0;($p|length));. as $i|measure($r.passes[$i];$p[$i];$s).address_wrong!=($grade[$r.id].attempts[$i].source_first_wrong|pure)) then error("address-only mismatch "+.id) else . end |
 {id,retry,fact:$t.fact_id,question:$t.question_id,terminal:$t.terminal_action,foil:$t.competitor,pair:$t.terminal_pair,
 first:measure($r.passes[0];$p[0];$s),last:measure($r.passes[-1];$p[-1];$s),
 home,home_period:.home_end,rival:$t.foil_entry_start,question_text:$g[.id].second_user,
 entry:$p[1].home_entry,gate:$p[1].home_gate,first_retry_source:($p[1].home_entry.index as $i|if $i==null then null else
 [$p[1].steps[$i:($i+$r.home_end-$r.home+1)][]|{index,source,emitted,piece:(.emitted|piece),action}] end)}) |
{all:totals,retried:(map(select(.retry))|totals),by_question:(group_by(.question)|map({question:.[0].question,counts:totals})),
 by_fact_question:(group_by([.fact,.question])|map({fact:.[0].fact,question:.[0].question,count:length,first:n(.first.exact),returned:n(.last.exact),retry:n(.retry)})),
 both_exact:(group_by(.pair)|map(if length!=2 or (map(.terminal)|unique|length)!=2 then error("unmatched terminal pair") else all(.[];.last.exact) end)|n(.)),
 witnesses:(group_by([.question,.retry,.last.exact])|map(.[0]))}
