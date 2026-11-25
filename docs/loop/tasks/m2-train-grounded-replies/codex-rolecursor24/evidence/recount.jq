def wrong($target;$words):
 first(range(0;[($target|length),($words|length)]|max) as $p | select($target[$p]!=$words[$p])
   |{offset:$p,expected:$target[$p],actual:$words[$p]})//null;
def physical($step): $step.words[21] | if .==4294967295 then null else . end;
def first_source($row;$t;$steps;$prefix):
 if ($row.units|length)==0 or $t==null then null else
 $row.units[0] as $u | ($u.body|length) as $n | ($u.output_start+($u.opener|length)) as $v |
 ($t.prompt_ids[$prefix:]) as $suffix |
 [range(0;($suffix|length)-$n+1) as $i|select($suffix[$i:$i+$n]==$u.body)|$prefix+$i] as $matches |
 if ($matches|length)!=1 then error("no unique first fact in the actual user's tape") else . end |
 $matches[0] as $s | ($s+$n-1) as $p |
 ($steps|map(.words[22])) as $tokens | ($steps[$v:$v+$n]|map(physical(.))) as $src |
 {original:$s,period:$p,observed:physical($steps[$v]),actual_period:physical($steps[$v+$n-1]),
  addresses:$src,correct_entry:(physical($steps[$v])==$s and $tokens[$v]==$u.body[0]),
  physical:($src==[range($s;$p+1)] and $tokens[$v:$v+$n]==$u.body),
  opener:($tokens[0:($u.opener|length)]==$u.opener),
  release:$steps[$v+$n-1].ordinary_cursor.transition,
  after_period:{n:$v+$n,target:$row.expected[$v+$n],got:$tokens[$v+$n],at:physical($steps[$v+$n]),incoming:$steps[$v+$n].words[14]}}
 end;
def pass($row;$turn;$s;$prefix):
 ($s|map(.words[22])) as $ids | wrong($row.expected;$ids) as $w |
 {first:$w,exact:($w==null and $ids[-1]==1),first_id:$ids[0],steps:($ids|length),
  source:first_source($row;$turn;$s;$prefix),events:([$s[]|.ordinary_cursor.transition // empty]|group_by(.)|map({key:.[0],value:length})|from_entries)};
($raw|INDEX(.id)) as $records |
if ([.[]|.id]|sort)!=($records|keys|sort) or ($raw|length)!=length then error("issued counts differ") else . end |
[.[] as $r | $records[$r.id] as $out | ($out.record.turns // []) as $turns |
 $turns[1] as $t | $t.question_reader_trace as $tr | ($tr.first//[]) as $f | ($tr.retry//$f) as $ret |
 (($turns[0].prompt_ids|length)+($turns[0].reply_ids|length)) as $prefix |
 if $t!=null and (($ret|map(.words[22]))!=$t.reply_ids or $t.prompt_ids[0:$prefix]!=($turns[0].prompt_ids+$turns[0].reply_ids))
 then error("uncoupled trace or history") else . end |
 {id:$r.id,pair:$r.pair,role:$r.role,wording:$r.wording,style:$r.style,arm:$arm,expected:$r.expected,
  initial:pass($r;$t;$f;$prefix),returned:pass($r;$t;$ret;$prefix),
  exact:($out.exit==0 and $t!=null and $t.stop=="eos" and $t.reply_ids==$r.expected),
  reached:($t!=null),stop:($t.stop//"unreached"),retry:($tr.retry!=null),inferred:$tr.role_acquisition,
  forms:$tr.forms,first_history:($turns[0].reply_ids//[])}]
