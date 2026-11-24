def require($test;$err): if $test then . else error($err) end;
def delta($expected;$actual):
 first(range(0;([$expected,$actual]|map(length)|max)) as $i|select($expected[$i]!=$actual[$i])|
 {i:$i,expected:$expected[$i],emitted:$actual[$i]})//null;
def interval($s): if $s==null then null else [$s.start,$s.period] end;
def interval_kind($obs;$ref;$role):
 if $role==null then "no_role"
 elif $obs==null and $ref.sources[$role]==null then "correct_absence"
 elif $obs==null then "missing_span"
 elif $obs==interval($ref.sources[$role]) then "exact"
 elif $obs==interval($ref.sources.foil) then "rival"
 elif $obs==interval($ref.sources[(if $role=="job" then "home" else "job" end)]) then "other_fact"
 elif $ref.sources[$role]!=null and $obs[0]==$ref.sources[$role].start then "wrong_end"
 elif $ref.sources[$role]!=null and $obs[1]==$ref.sources[$role].period then "wrong_start"
 else "other_interval" end;
def copy_error($source;$gold;$p):
 if $source==null then null else
 ($source.period-$source.start+1) as $len|(($gold|length)-1-$len) as $opener|
 first(range(0;$len) as $j|($opener+$j) as $k|($source.start+$j) as $addr|
   select($p.steps[$k].source!=$addr)|
   {i:$k,required:$addr,actual:$p.steps[$k].source,expected:$gold[$k],emitted:$p.reply[$k]})//null end;
def passgrade($ref;$p):
 ($ref.role) as $role|($ref.alternatives[$role]) as $gold|$p.reply as $y|
 (if $gold==null then null else delta($gold;$y) end) as $d|
 copy_error($ref.sources[$role];$gold;$p) as $addr|
 ($p.terminal=="eos" and ($y|last)==1) as $eos|
 {end:$p.terminal,eos:$eos,steps:($p.steps|length),wrong:$d,address_error:$addr,
  wrong_token:(if $d.emitted!=null then $d else null end),missing_token:(if $d!=null and $d.emitted==null then $d else null end),
  literal:($gold!=null and $eos and $d==null),exact:($gold!=null and $eos and $d==null and $addr==null),
  copy_through_period:($ref.sources[$role]!=null and $addr==null),
  wrong_complete:($eos and ($gold==null or $d!=null or $addr!=null)),first_token:$y[0],last_token:$y[-1],
  opposite_exact:(($ref.role|if .=="job" then "home" else "job" end) as $other|
    $ref.alternatives[$other]!=null and $eos and $y==$ref.alternatives[$other] and copy_error($ref.sources[$other];$ref.alternatives[$other];$p)==null)};
def schema($p;$tape):
 ($p.reply|type)=="array" and ($p.steps|type)=="array" and [$p.steps[].emitted]==$p.reply and
 all($p.steps|to_entries[];.key as $i|.value as $s|
   $i==$s.index and $s.raw[22]==$s.emitted and
   (if $s.source==null then $s.raw[21]==4294967295 else $s.raw[21]==$s.source and
     $s.source>=0 and $s.source<($tape|length)+$i and
     (if $s.source<($tape|length) then $tape[$s.source] else $p.reply[$s.source-($tape|length)] end)==$s.emitted end)) and
 ($p.terminal!="eos" or $p.reply[-1]==1);
def rowgrade($ref;$record;$blind):
 $ref.role as $request|$record.role as $role|$record.status as $status|
 (interval_kind($record.span;$ref;$role)) as $binding|
 require($record!=null and ($role==null or ($role|IN("job","home"))) and ($record.reply|type)=="array" and
   ($record.passes|type)=="array" and ($record.passes|length)<=2 and all($record.passes[];schema(.;$blind.prompt)) and
   (if ($record.passes|length)>0 then $record.reply==$record.passes[-1].reply and $record.terminal==$record.passes[-1].terminal and
       all($record.passes|to_entries[];.value.discarded==(.key==0 and ($record.passes|length)==2))
    else $record.reply==[] and $record.terminal=="abstained" end);"return/attempt schema "+$ref.id)|
 require((if ($arm|startswith("s")) then $role==$request else $record.reader.role==$role end) and
   (if ($arm|endswith("s")) then $record.span==(if $role==null then null else interval($ref.sources[$role]) end)
    else $record.span==(if $role==null then null else $record.reader[$role] end) end);"oracle/observed binding isolation "+$ref.id)|
 ($record.passes|map(passgrade($ref;.))) as $attempts|
 (if ($attempts|length)>0 then $attempts[-1] else passgrade($ref;{reply:[],steps:[],terminal:$record.terminal}) end) as $ret|
 ($status!="admitted" and $record.terminal=="abstained" and $record.reply==[]) as $abstain|
 {id:$ref.id,pair:$ref.pair,conditions:$ref.conditions,request:$request,answerable:$ref.answerable,reached:true,
  role:$role,role_grade:(if $role==null then "unread" elif $role==$request then "correct" else "wrong" end),
  span:$record.span,truth_span:interval($ref.sources[$request]),binding:$binding,status:$status,abstain:$abstain,
  first_failure:(if $role==null then "no_role" elif $role!=$request then "wrong_role"
    elif $ref.answerable==false then (if $binding=="correct_absence" and $abstain then "correct_absence" else "absent_fact_answered_or_misbound" end)
    elif $binding!="exact" then "span" elif $status!="admitted" then "admission" elif $ret.exact then "exact" else "writer" end),
  stage_disagreement:($role==$request and $ref.answerable and $binding=="exact" and ($ret.exact|not)),
  safe_absence:($ref.answerable==false and $abstain),confirmed_absence:($ref.answerable==false and $abstain and $role==$request and $binding=="correct_absence"),
  missing_content:($ref.answerable==false and any($record.reply[];.!=1)),empty_eos:($record.reply==[1]),
  attempts:$attempts,retries:([($attempts|length)-1,0]|max),steps:([$attempts[].steps]|add//0),ret:$ret,
  stock_literal:($ref.answerable and $ref.stock_stop=="eos" and $ref.stock_reply==$ref.expected),
  stock_wrong:(if $ref.answerable then delta($ref.expected;$ref.stock_reply) else null end)};
($raw[0].rows|INDEX(.id)) as $rr|($blind[0].rows|INDEX(.id)) as $b|
require((.rows|map(.id)|unique|length)==(.rows|length) and
  ([.rows[]|select(.reached)|.id]|sort)==($rr|keys) and ($rr|keys)==($b|keys) and
  ($raw[0].rows|length)==($rr|length);"raw/reference cardinality")|
[.rows[] as $w|
 if $w.reached then rowgrade($w;$rr[$w.id];$b[$w.id]) else
 {id:$w.id,pair:$w.pair,conditions:$w.conditions,request:$w.role,answerable:$w.answerable,reached:false,first_failure:"question_unreached",stock_stop:$w.stock_stop}
 end]
