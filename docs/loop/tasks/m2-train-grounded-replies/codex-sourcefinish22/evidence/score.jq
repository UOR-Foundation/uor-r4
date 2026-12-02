def require($ok;$reason):if $ok then . else error($reason) end;
def mismatch($x;$g):
 first(range(0;([$x,$g]|map(length)|max)) as $i|select($x[$i]!=$g[$i])|[$i,$g[$i],$x[$i]])//null;
def role($sentence;$g):
 if $sentence==$g.job then "job" elif $sentence==$g.home then "home" else "other" end;
def phase($r;$s;$g):
 . as $p|.third_period as $t|$t.original_lookup.index as $at|($r.prompt+.reply) as $tape|
 require([.steps[].emitted]==.reply and all(.steps[];.source==null or
   (.source>=0 and .source<($r.prompt|length)+.index and $tape[.source]==.emitted));"emitted/source "+$r.id)|
 require($at==null or (.job_copy.release.index+1==$at and .job_copy.release.token==16);"source release "+$r.id)|
 [.steps[]|select(.emitted==16)|.index] as $periods|
 (if ($periods|length)>=2 then [role(.reply[0:$periods[0]+1];$g),role(.reply[$periods[0]+1:$periods[1]+1];$g)] else null end) as $actual_order|
 [.steps[]|select($at!=null and .index>=$at and .source!=null)|[.index,.source,.emitted]] as $sourced|
 ([($s.job_entry_start),($s.home_entry_start)]) as $starts|
 (if $at==null then [] else [range(0;2) as $j|
     ($sourced|map(.[1])) as $actual |
     ($actual|index($starts[$j])) as $from |
     (if $j==0 then $g.job else $g.home end) as $sentence |
     (if $j==0 then $s.job_value_end else $s.home_value_end end) as $end |
     {role:(if $j==0 then "job" else "home" end),start:$starts[$j],period:$end,
      continuous:($from!=null and ([$sourced[$from:][]|.[1]]==[range($starts[$j];$end+1)]) and
        ($sourced[-1][2]==16) and (.reply[$at:-1]==$sentence) and .terminal=="eos" and .reply[-1]==1)}] end) as $copy|
 {exact:(.reply==$g.gold and .terminal=="eos"),terminal,wrong:mismatch(.reply;$g.gold),
  actual_order:$actual_order,release:.job_copy.release,at:$at,prefix_exact:($at!=null and .reply[:$at]==$g.prefix),
  suffix_exact:($at!=null and .terminal=="eos" and .reply[$at:]==$g.gold[($g.prefix|length):]),
  suffix_wrong:(if $at!=null then mismatch(.reply[$at:];$g.gold[($g.prefix|length):]) else null end),
  winner:$t.state_lookup.winner.form,branch:$t.actual_token,placements:$t.placements,
  read_state:.instruction_carry.consume.state,proposed:.instruction_carry.written_state,
  released_copy:($copy|map(select(.continuous)|.role)),source_trace:$sourced,finish:.source_finish,
  terminal_index:((.reply|length)-1),reply:.reply}
;
($gold[0]|INDEX(.id)) as $refs|($spans[0]|INDEX(.id)) as $sources|
require(length==($refs|length) and (map(.id)|unique|length)==length;"id census")|
map(. as $r|$refs[.id] as $g|$sources[.id] as $s|
 require($g!=null and $s!=null and .id==$g.id and $g.job!=$g.home and $g.gold[-1]==1;"gold/source binding")|
 .baseline.passes as $ps|
 require((($ps|length)==1 or ($ps|length)==2) and $ps[-1].reply==.baseline.reply and $ps[-1].discarded==false and
  $ps[0].discarded==(($ps|length)==2) and $ps[0].unresolved_missed==(($ps|length)==2);"retry "+.id)|
 {id,stratum:$g.stratum,order:$g.order,order_pair:$g.order_pair,ending:$g.ending,wording:$g.wording,intent:$g.intent,
  fourth:($g.fourth_role//"stop"),passes:[$ps[]|phase($r;$s;$g)]})
