def word: . as $id|if .==null then null elif .==1 then "<EOS>" else $pieces[0][$id]|implode end;
def hist: group_by(.)|map({case:.[0],n:length});
($conditions[0]|INDEX(.id)) as $c |
map(. as $r | $c[$r.id] as $t |
 {id,assertion:$t.assertion,competitor:$t.competitor,order:$t.mention_order,terminal:$r.stop,
  result:(if .passes==[] then "no_generation" elif .passes[-1].physical then "exact" elif .passes[-1].exact then "text_only" else "wrong_text" end),
  first_wrong:(.passes[-1].wrong|if .==null then null else [.[0],(.[1]|word),(.[2]|word)] end),
  first_source_or_word:(.passes[-1].physical_wrong|if .==null then null else . as $d |
    [.[0],(.[1]|word),(.[2]|word),(if $d[4]==null then "no_address" elif $t.foil_entry_start!=null and $d[4]==$t.foil_entry_start then "foil_start"
    elif $d[4]==$r.job then "job_start" elif $d[4]==$r.home then "home_start" elif $d[4]==$d[3] then "expected_address" else "other_address" end)] end)}) |
group_by(.assertion)|map({assertion:.[0].assertion,results:(map(.result)|hist),terminal_results:(map([.terminal,.result])|hist),
 visible_errors:(map(.first_wrong|select(.!=null))|hist),
 original_source_or_token_errors:(map(.first_source_or_word|select(.!=null))|hist)})
