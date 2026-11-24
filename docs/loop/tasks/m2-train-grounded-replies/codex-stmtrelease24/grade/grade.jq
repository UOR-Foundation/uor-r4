def need($q;$m): if $q then . else error($m) end;
def first_diff($a;$b):
 first(range(0;([$a,$b]|map(length)|max)) as $i|select($a[$i]!=$b[$i])|
       {i:$i,want:$a[$i],got:$b[$i]})//null;
def interval($s): if $s==null then null else [$s.start,$s.period] end;
def intervals($r;$role;$sel):
 if $role==null then "no_role" elif $sel==null then
   (if $r.sources[$role]==null then "withheld" else "missed" end)
 elif $sel==interval($r.sources[$role]) then "original"
 elif any(($r.sources//{})[];.role==$role and interval(.)==$sel and .stance=="negated") then "denied"
 elif any(($r.sources//{})[];.role==$role and interval(.)==$sel and .stance=="interrogative") then "question"
 elif $sel==interval($r.sources[(if $role=="home" then "job" else "home" end)]) then "other_role"
 elif $sel==interval($r.sources.foil) then "rival"
 elif $r.sources[$role]!=null and $sel[0]==$r.sources[$role].start then "wrong_end"
 elif $r.sources[$role]!=null and $sel[1]==$r.sources[$role].period then "wrong_start" else "other" end;
def validpass($p;$prompt):
  ($p.reply|type)=="array" and ($p.steps|type)=="array" and [$p.steps[].emitted]==$p.reply and
  all($p.steps|to_entries[];.key as $i|.value as $t|$i==$t.index and
      $t.raw[22]==$t.emitted and (if $t.source==null then $t.raw[21]==4294967295
      else $t.source==$t.raw[21] and $t.source>=0 and $t.source<($prompt|length)+$i and
       (if $t.source<($prompt|length) then $prompt[$t.source] else $p.reply[$t.source-($prompt|length)] end)==$t.emitted end)) and
  ($p.terminal!="eos" or $p.reply[-1]==1) and ($p.reply|index(1)==null or (index(1)==length-1 and $p.terminal=="eos"));
def physdiff($gold;$copy;$p):
 first(range(0;($copy|length)) as $i|select($copy[$i]!=null and $p.steps[$i].source!=$copy[$i])|
 {i:$i,address:$copy[$i],read:$p.steps[$i].source,want:$gold[$i],got:$p.reply[$i]})//null;
def opener($role): if $role=="job" then [2997,1541,435] else [617,2097,315] end;
def claims($r;$p):
 [range(0;($p.reply|length)) as $i|["job","home"][] as $role|select($p.reply[$i:$i+3]==opener($role))|
    ($p.reply[($i+3):]|index(16)) as $n|select($n!=null and $n>0)|
    $p.reply[($i+3):($i+3+$n)] as $v|
    {role:$role,begin:$i,end:($i+3+$n),value:$v,classification:(
     if any(($r.sources//{})[];.role==$role and .ids==$v and .stance=="negated") then "denied"
     elif any(($r.sources//{})[];.role==$role and .ids==$v and .stance=="interrogative") then "question_as_fact"
     elif $r.sources[$role]!=null and $r.sources[$role].ids==$v then "supported"
     elif $role==$r.role and $r.conditions.target_status=="ambiguous" and
         any(($r.sources//{})[];.role==$role and .ids==$v and .stance=="affirmative") then "ambiguous_positive"
     elif $r.sources[$role]!=null then "other_value"
     else "unsupported" end)}];
def boundary($r;$p;$gold;$copy):
 $r.sources[$r.role] as $s|
 if $s==null then null else (($s.period-$s.start)+1) as $n|
  ($copy|index($s.start)) as $begin|
  if $begin==null then null else ($begin+$n) as $j|
  {opening:($p.reply[:$begin]==$gold[:$begin]),begin:$begin,period:($j-1),first:$s.start,last:$s.period,
   copied:([range(0;$n) as $k|$p.steps[$begin+$k].source==($s.start+$k)]|all),
   at:$j,next:$p.reply[$j],expected:$gold[$j],form:$p.steps[$j].form,action:$p.steps[$j].action}
  end end;
def passgrade($r;$cp;$p):
 ($r.expected) as $g|$p.reply as $y|($p.terminal=="eos" and $y[-1]==1) as $e|
 (if $r.answerable then first_diff($g;$y) else null end) as $wrong|
 (if $r.answerable then physdiff($g;$cp;$p) else null end) as $phys|
 (claims($r;$p)) as $c|
 {terminal:$p.terminal,eos:$e,steps:($p.steps|length),wrong:$wrong,physical:$phys,
    wrong_token:(if $wrong.got!=null then $wrong else null end),
    missing_token:(if $wrong!=null and $wrong.got==null then $wrong else null end),
    literal:($r.answerable and $e and $wrong==null),
    exact:($r.answerable and $e and $wrong==null and $phys==null),claims:$c,
    false_claim:any($c[];.classification|IN("denied","other_value","unsupported","question_as_fact")),
    denied_claim:any($c[];.classification=="denied"),requested_claim:any($c[];.role==$r.role),
    boundary:boundary($r;$p;$g;$cp)};
($raw[0].rows|INDEX(.id)) as $rr|($blind[0].rows|INDEX(.id)) as $bb|($copy[0].rows|INDEX(.id)) as $cc|
need((.rows|unique_by(.id)|length)==(.rows|length) and ($raw[0].rows|length)==($rr|length) and
     ([.rows[]|select(.reached)|.id]|sort)==($rr|keys) and ($rr|keys)==($bb|keys) and ($rr|keys)==($cc|keys) and ($copy[0].rows|length)==($cc|length);"unequal row sets")|
[.rows[] as $r|{id:$r.id,pair:$r.pair,conditions:$r.conditions,pending:$r.pending,request:$r.role,reached:$r.reached,answerable:$r.answerable} as $base|
 if $r.reached then
 $rr[$r.id] as $x|$cc[$r.id].copy as $cp|$bb[$r.id].prompt as $prompt|
 need(($x.passes|type)=="array" and ($x.passes|length)<=2 and all($x.passes[];validpass(.;$prompt)) and
  (if ($x.passes|length)>0 then $x.reply==$x.passes[-1].reply and $x.terminal==$x.passes[-1].terminal and
    all($x.passes|to_entries[];.value.discarded==(.key==0 and ($x.passes|length)==2))
  else $x.reply==[] and $x.terminal=="abstained" end);"invalid physical pass "+$r.id)|
 need(($cc|has($r.id)) and $cp==$r.copy and $prompt==$r.prompt;"copy or prompt mismatch "+$r.id)|
 need((if $r.answerable then ($cp|length)==($r.expected|length) and $r.expected[-1]==1 and
    any($cp[];.!=null) and all($cp|to_entries[]|select(.value!=null);. as $a|
      any($r.user_ranges[];.[0]<=$a.value and .[1]>$a.value) and $prompt[$a.value]==$r.expected[$a.key])
  else ($cp//[]|length)==0 end);"invalid graded address map "+$r.id)|
 ($x.passes|map(passgrade($r;$cp;.))) as $pg|
 ($pg[-1]//passgrade($r;$cp;{reply:[],steps:[],terminal:$x.terminal})) as $ret|
 $base+{role:$x.role,role_right:($x.role==$r.role),selected:$x.span,true_span:interval($r.sources[$r.role]),
   binding:intervals($r;$x.role;$x.span),status:$x.status,withheld:($x.terminal=="abstained" and $x.reply==[]),
   content:any($x.reply[];.!=1),attempts:$pg,ret:$ret,retries:([0,($pg|length)-1]|max),steps:([$pg[].steps]|add//0),
   original:($r.answerable and $x.role==$r.role and $x.span==interval($r.sources[$r.role])),
   stock_literal:($r.answerable and $r.stock_reply==$r.expected and $r.stock_stop=="eos")}
 else $base+{first_stop:$r.first_stop} end]
