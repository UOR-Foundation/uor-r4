# Rebuild the requested token and address tapes directly from the two current user intervals.
def check($ok; $why): if $ok then . else error($why) end;
def count(f): map(select(f)) | length;
def hist(f): map(f) | group_by(.) | map({value: .[0], n: length}) | sort_by(-.n, .value);
def clause($r; $role):
  $r.sources[$role] as $s |
  (if $role=="job" then [2997,1541,435] else [617,2097,315] end) as $opener |
  [range($s.start; $s.period+1)] as $addresses |
  {tokens: ($opener + [$addresses[] as $i | $r.prompt[$i]]),
   reads: ([null,null,null] + $addresses)};
def phase($i; $jp; $hp; $end):
  if $i == null then null
  elif $i < 3 then "job opener"
  elif $i <= $jp then "job copy"
  elif $i <= $jp+3 then "home opener"
  elif $i <= $hp then "home copy"
  elif $i == $hp+1 then "home release"
  elif $i >= $end then "after requested sentences"
  elif $i <= $hp+3 then "third opener"
  else "third copy" end;
def word($dict; $t):
  if $t==null then null
  else ($dict[($t|tostring)] // error("unknown token")) | gsub("Ġ";" ") | gsub("Ċ";"\n") end;
def pass($r; $p; $action; $dict):
  clause($r;"job") as $j | clause($r;"home") as $h |
  (($j.tokens|length)-1) as $jp | ($jp + ($h.tokens|length)) as $hp |
  ($j.tokens+$h.tokens+(if $action=="job" then $j.tokens else [] end)+[1]) as $want |
  ($j.reads+$h.reads+(if $action=="job" then $j.reads else [] end)+[null]) as $reads |
  ($p.reply//[]) as $out |
  ([($p.steps//[])[].raw[22]]) as $raw_ids |
  ([($p.steps//[])[].raw[21] | if .==4294967295 then null else . end]) as $src |
  check($want==$r.expected and $reads==$r.copy; "independently reconstructed reference differs " + $r.id) |
  check($out==$raw_ids and ($src|length)==($out|length); "emission differs from raw words " + $r.id) |
  ([range(0; ([($out|length),($want|length)]|max)) as $i | select($out[$i]!=$want[$i]) | $i] | first) as $w |
  ([range(0; ($reads|length)) as $i | select($reads[$i]!=null and $src[$i]!=$reads[$i]) | $i] | first) as $phys |
  (all(range(0;$hp+1); . as $i | $out[$i]==$want[$i] and ($reads[$i]==null or $src[$i]==$reads[$i]))) as $home_ok |
  {exact: ($w==null and $phys==null and $p.terminal=="eos" and $out[-1]==1),
   two_copies:$home_ok,
   third_copy:($action=="job" and (all(range(0;($want|length)-1); . as $i|
        $out[$i]==$want[$i] and ($reads[$i]==null or $src[$i]==$reads[$i])))),
   job_period_output:$jp,home_period_output:$hp,home_next:$out[$hp+1],
   home_next_source:$src[$hp+1],home_next_text:word($dict;$out[$hp+1]),
   right_boundary:($home_ok and $out[$hp+1]==$want[$hp+1]),
   terminal:$p.terminal,
   wrong:(if $w!=null then {offset:$w,phase:phase($w;$jp;$hp;(($want|length)-1)),
        expected:$want[$w],expected_text:word($dict;$want[$w]),got:$out[$w],got_text:word($dict;$out[$w]),
        read_address:$src[$w]} else null end),
   first_physical_miss:(if $phys!=null then {offset:$phys,needed:$reads[$phys],read:$src[$phys]} else null end)};
def summary:
  {n:length,home_release:count(.returned.two_copies),right_boundary:count(.returned.right_boundary),
   original_third:count(.returned.third_copy),first_exact:count(.first.exact),exact:count(.returned.exact),
   retry_rows:count(.retries>0),steps:([.[].steps]|add//0),
   failures:hist(.returned.wrong.phase),first_wrong:hist(.returned.wrong|if .==null then null else [.offset,.expected_text,.got_text] end),
   after_home:hist(.returned.home_next_text)};
($tok[0].model.vocab | to_entries | map({key:(.value|tostring),value:.key}) | from_entries) as $base |
($base+($tok[0].added_tokens|map({key:(.id|tostring),value:.content})|from_entries)) as $dict |
($raw[0].rows | INDEX(.id)) as $all |
check((.rows|map(select(.reached)|.id)|sort)==($all|keys) and ($raw[0].rows|length)==($all|length);"mismatched captures") |
[.rows[] | select(.reached) | . as $r | $all[$r.id] as $x |
  (if $r.pending=="stop" then "stop" elif $r.pending=="job" then "job" else error("unknown pending") end) as $action |
  ($x.passes//[]) as $ps | {reply:[],steps:[],terminal:$x.terminal} as $empty |
  {id:$r.id,pair:$r.pair,action:$action,wording:$r.conditions.family,
   job:[$r.sources.job.start,$r.sources.job.period],home:[$r.sources.home.start,$r.sources.home.period],
   retries:([($ps|length)-1,0]|max),steps:([$ps[].steps|length]|add//0),
   first:pass($r;($ps[0]//$empty);$action;$dict),
   returned:pass($r;($ps[-1]//$empty);$action;$dict)}] as $rows |
{attempted:(.rows|length),reached:($rows|length),
 by_action:($rows|group_by(.action)|map({action:.[0].action,counts:summary})),
 pairs:($rows|group_by(.pair)|{n:length,full:count(length==2 and (map(.action)|sort)==["job","stop"] and all(.[];.returned.exact))}),
 rows:$rows}
