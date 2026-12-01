def check($p; $why): if $p then . else error($why) end;
def lcp($a;$b): [range(0;([($a|length),($b|length)]|min)) as $i|select($a[$i] != $b[$i])|$i] | first;
def site($row;$k):
  ($row.prompt + $row.answer[:$k]) as $history |
  ($history|length) as $n |
  check($n >= 3 and $n <= 2048; "outside certified window") |
  ($row.start+$k-$row.offset) as $pos |
  ($k >= $row.offset and $pos < $row.end) as $source |
  check(($source|not) or $history[$pos]==$row.answer[$k]; "source target mismatch") |
  [range(1;$n-1) as $p | select($history[$p]==$history[-1] and $history[$p-1]==$history[-2])|$p+1] as $sites |
  ($source and ($sites|index($pos)) != null) as $has |
  {has_source:$source, exact_predecessor:($sites|length>0), gold_site:$has,
   later_exact_blocks_gold:($has and $sites[-1]>$pos),
   latest_is_gold_site:($has and $sites[-1]==$pos),
   latest_has_gold_id:(($sites|length)>0 and $history[$sites[-1]]==$row.answer[$k]),
   any_site_has_gold_id:any($sites[]; . as $p| $history[$p] == $row.answer[$k])};
def tally: length as $n | . as $rows |
  reduce (["has_source","exact_predecessor","gold_site","later_exact_blocks_gold","latest_is_gold_site","latest_has_gold_id","any_site_has_gold_id"][]) as $k
   ({rows:$n}; .[$k]=([$rows[]|select(.[$k])]|length));
def both($key): map(select(all(.[];.[$key])))|length;
($open|INDEX(.case_id)) as $opens | ($gold|INDEX(.case_id)) as $golds |
$truth | check(length==294 and (map(.case_id)|unique|length)==294; "truth roster") |
check(($gold|length)==294 and ($golds|length)==294 and ($open|length)==302 and ($opens|length)==302; "source roster") |
map(select(.tape=="positive-positive") | . as $t | $golds[.case_id] as $g | $opens[.case_id] as $o |
 check($o!=null and $g.swapped_case_id==$t.swapped_case_id and $g.start>=0 and $g.end>$g.start and $g.end<=($o.ids|length); "bad join/span") |
 ($o.ids[$g.start:$g.end]) as $span | ($t.expected_ids[$t.response_lexical_offset:-1]) as $body |
 check($span==$t.source_ids and $body==$span and $t.expected_ids[-1]==1; "unaligned original IDs") |
 {id:.case_id,swap:.swapped_case_id,pg:.passage_sha256,group:$g.group,prompt:$o.ids,answer:.expected_ids,
  start:$g.start,end:$g.end,offset:.response_lexical_offset}) |
group_by(.group) | check(length==87 and all(.[];length==2); "expected 87 reciprocal pairs") |
map(. as $p|check($p[0].swap==$p[1].id and $p[1].swap==$p[0].id and $p[0].pg==$p[1].pg; "wrong reciprocal pair") |
 lcp($p[0].answer;$p[1].answer) as $k | check($k!=null; "identical answers") |
 {k:$k,first:[.[]|site(.;0)],contrast:[.[]|site(.;$k)],entered:[.[]|select(.end-.start>=3)|site(.;.offset+2)]}) as $pairs |
{pairs:($pairs|length),first_differing_offset_histogram:($pairs|group_by(.k)|map({offset:.[0].k,pairs:length})),
 first_token:([$pairs[].first[]]|tally),first_differing_token:([$pairs[].contrast[]]|tally),
 first_differing_both_gold_sites:([$pairs[].contrast]|both("gold_site")),
 first_differing_both_latest_gold_sites:([$pairs[].contrast]|both("latest_is_gold_site")),
 first_differing_both_any_gold_id:([$pairs[].contrast]|both("any_site_has_gold_id")),
 third_token_inside_gold_source:([$pairs[].entered[]]|tally)}
