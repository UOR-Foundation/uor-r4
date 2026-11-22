def hist:group_by(.)|map({value:.[0],count:length});
($ann[0]|INDEX(.id)) as $labels|
map(. as $r|($labels[.id]//error("missing annotation")) as $a|
 (.baseline.passes[0].instruction_carry.feature) as $f|$f.clause as $c|$c.token_offsets as $offsets|
 if $c==null or ($offsets|type)!="array" or $f.token_ids!=[$offsets[] as $i|$r.prompt[$i]]
 then error("token-offset discrepancy "+$r.id) else . end|
 {id,pair:$a.pair,intent:$a.intent,wording:$a.wording,ending:$a.ending,subgroup:$a.subgroup,
  negated_home_stop:$a.negated_home_stop,negated_home_pair:$a.negated_home_pair,text:$a.clause_text,
  expected:[$a.token_start,$a.token_end],actual:[$f.scan_start,$f.scan_end],within:all($offsets[];. >= $a.token_start and . < $a.token_end),
  negation_expected:$a.negation_in_clause,status:$c.status,holes:(if ($offsets|length)==0 then 0 else ($offsets|max)-($offsets|min)+1-($offsets|length) end),
  negation_kept:(if ($a.negation_token_start|type)=="number" and ($a.negation_token_end|type)=="number" then
    ([range($a.negation_token_start;$a.negation_token_end)]-$offsets|length)==0 else null end)} )|
{rows:length,equal:(map(select(.expected==.actual))|length),within:(map(select(.within))|length),status:(map(.status)|hist),
 holes:(map(.holes)|hist),negations:(map(select(.negation_kept!=null)|[.negation_expected,.negation_kept])|hist),
 negated_home_stops:(map(select(.negated_home_stop==true))|{n:length,equal:map(select(.actual==.expected))|length,
 negation_kept:(map(.negation_kept)|hist)}),mismatches:map(select(.actual!=.expected or (.within|not) or .negation_kept!=.negation_expected))}
