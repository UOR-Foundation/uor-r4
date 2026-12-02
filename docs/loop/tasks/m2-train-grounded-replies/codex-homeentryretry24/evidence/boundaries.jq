# Decode the first differing token of each real attempt and retain the actual
# addresses where the first job gives way to home. Reference data are scorer-only.
def addr($step):
  $step.words[21] | if . == 4294967295 then null else . end;
def word($step): $step.words[22];
def unit_at($case;$i):
  first(($case.units//[])[]|. as $u|($u.output_start+($u.opener|length)) as $first |
    select($i >= $first and $i < $first+($u.body|length)) |
    {offset:($i-$first),unit:$u})//null;
def gen($case;$steps;$base;$prompt;$v):
  ($steps|map(word(.))) as $ids | $case.expected as $gold |
  (first(range(0;[($ids|length),($gold|length)]|max) | select($ids[.]!=$gold[.]))//null) as $i |
  ($case.units[1]//null) as $home |
  (if $home!=null then $home.output_start+($home.opener|length) else null end) as $vpos |
  (if $i==null then null else $steps[$i] as $s | unit_at($case;$i) as $u |
    {offset:$i,expected:$gold[$i],actual:$ids[$i],
     expected_piece:($v[$gold[$i]|tostring]//null),actual_piece:($v[$ids[$i]|tostring]//null),
     original:(if $u then $base+$u.unit.source_start+$u.offset else null end),
     actual_address:addr($s),original_tape_id:(addr($s) as $a | if $a==null then null else $prompt[$a] end),
     ladder:$s.ladder.copy,cursor:$s.ordinary_cursor.transition,
     actual_entry:$s.home_entry,replayed:$s.retained_opening.action} end) as $wrong |
  {wrong:$wrong,steps:($ids|length),stopped:($ids[-1]==1),token_exact:($ids==$gold and $ids[-1]==1),
   prefix_to_home:(if $home==null then null else $ids[:$vpos]==$gold[:$vpos] end),
   home_start:(if $home==null then null else $base+$home.source_start end),
   home_period:(if $home==null then null else $base+$home.source_period end),
   home_actual:(if $home==null then null else addr($steps[$vpos]) end),
   home_successor:(if $home==null then null else addr($steps[$vpos+1]) end),
   home_through_period:(if $home==null then null else
      ($steps[$vpos:($vpos+($home.body|length))]|map(addr(.)))==[range($base+$home.source_start;$base+$home.source_period+1)] and
      $ids[$vpos:($vpos+($home.body|length))]==$home.body end),
   entry_events:[range(0;($steps|length)) as $j | $steps[$j] as $s | $s.home_entry as $e |
      select($e!=null) | {offset:$j,decision:$e.decision,reason:$e.reason,
      candidate:$e.candidate,proposed:$e.proposed,expected:$e.expected,period:$e.period,rival:$e.rival,actual:addr($s)}],
   opening_events:[range(0;($steps|length)) as $j | $steps[$j].retained_opening as $o |
      select($o!=null) | {offset:$j,action:$o.action,reason:$o.reason,index:$o.index,source:$o.read.source}]};
($records|INDEX(.id)) as $raw |
($codec[0].model.vocab|to_entries|map({key:(.value|tostring),value:(.key|gsub("Ġ";" "))})|from_entries) as $v |
if (map(.id)|sort)!=($raw|keys|sort) or ($records|length)!=length then error("case IDs differ") else . end |
.[] as $case | $raw[$case.id] as $out | ($out.record.turns//[]) as $turns |
($turns[1]//null) as $turn | $turn.question_reader_trace as $t |
(($turns[0].prompt_ids|length)+($turns[0].reply_ids|length)) as $base |
($t.first//[]) as $f | ($t.retry//$f) as $ret |
if $turn!=null and (($ret|map(word(.)))!=$turn.reply_ids or
  $turn.prompt_ids[:$base]!=($turns[0].prompt_ids+$turns[0].reply_ids) or
  ($turns[0].stop!="eos") or ($turns[0].reply_ids[-1]!=1)) then error("unverified transcript "+$case.id) else . end |
{id:$case.id,pair:$case.pair,arm:$arm,horizon:$case.horizon,completion:$case.completion,
 wording:$case.wording,order:$case.order,expected_text:$case.expected_text,
 reached:($turn!=null),retried:($t.retry!=null),stop:$turn.stop,
 exact:($out.exit==0 and $turn!=null and $turn.stop=="eos" and $turn.reply_ids==$case.expected),
 first:gen($case;$f;$base;$turn.prompt_ids;$v),returned:gen($case;$ret;$base;$turn.prompt_ids;$v)}
