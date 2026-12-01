def check($b;$why): if $b then . else error($why) end;
$truthfile[0] as $truth |
($proposals | INDEX(.case_id)) as $p |
check(($proposals|length)==($p|length) and ($p|keys)==($truth|map(.id)|sort); "row identity") |
[$truth[] as $t | $p[$t.id] as $row |
 $row.user_range as [$lo,$hi] | ($row.candidates|map(.address.token_id)) as $ids |
 check($t.prompt_ids[$lo:$hi]==$ids and ($row.prefix_tokens==($t.prompt_ids|length));"opening mismatch") |
 {licensed:$t.licensed_requested_fact, site:($t.site!=null), policy:$t.answer_policy} +
 (if $t.site!=null then
    $t.site.tokens as [$start,$end] | $t.site.original_ids as $span |
    check($lo <= $start and $start < $end and $end <= $hi and $t.prompt_ids[$start:$end]==$span; "site identity") |
    [range(0;($ids|length)) as $i | select($ids[$i]==$span[0]) | $i] as $matches |
    {distinct_sites_with_first_id:($matches|length),
     distinct_sites_with_whole_span:([$matches[] as $i | select($ids[$i:($i+($span|length))]==$span)|$i]|length)}
  else {} end)] |
group_by(.licensed) | map({
 packet:$packet, licensed:.[0].licensed, rows:length, with_site:(map(select(.site))|length),
 with_other_same_first_id:(map(select(.distinct_sites_with_first_id>1))|length),
 with_other_same_whole_span:(map(select(.distinct_sites_with_whole_span>1))|length),
 answer_policies:(group_by(.policy)|map({policy:.[0].policy,rows:length}))})
