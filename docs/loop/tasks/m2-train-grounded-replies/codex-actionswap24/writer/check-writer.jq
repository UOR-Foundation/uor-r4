def ensure($x;$why): if $x then . else error($why) end;
def firstpass: .baseline.passes[0];
def strip_check: del(.baseline.passes[].terminal_check);
def physical($row;$x;$ref):
 ($row|firstpass) as $p | $x.index as $k | $p.steps[$k] as $s |
 ($s.form==$x.row_form and $s.emitted==$x.row_token and $s.source==$x.row_source and
  $s.entry==[1,0,0,0,$s.emitted] and $s.source==null and $p.terminal=="eos" and $p.reply[-1]==1 and
  $x.complete and $x.home_source==$ref.home.value_start and $x.period_source==$ref.home.period_at and
  (if $x.executed=="stop" then $s.emitted==1 and ($p.steps|length)==$k+1
   else $s.form==1553 and $p.reply[$k:($k+3)]==[617,2097,315] and
     $p.reply[($k+3):-1]==($ref.home.ids+[16]) and
     [$p.steps[($k+3):-1][]|.source]==[range($ref.home.value_start;$ref.home.period_at+1)]
   end));
($refs[0]|INDEX(.id)) as $ref | ($gold[0]|INDEX(.id)) as $gs | ($design[0]|INDEX(.id)) as $d | . as $all |
ensure(all(.[];length==8);"size") |
[range(0;8) as $i | [$all[]|.[$i]] as [$n,$s,$c,$sc] |
 $n.id as $id | $d[$id] as $row | $gs[$id] as $gold | $ref[$id] as $refrow |
 ($design[0][]|select(.pair==$row.pair and .id!=$id)|.id) as $partner |
 $gs[$partner].gold as $alternate | ($s|firstpass.terminal_swap) as $swap |
 ($sc|firstpass.terminal_check) as $bad | ($c|firstpass.terminal_check) as $good |
 ensure(($c|strip_check)==$n and ($sc|strip_check)==$s and all([$n,$s,$c,$sc][];
   all(.baseline.passes[1:][];has("terminal_swap")==false and has("terminal_check")==false));"readback altered generation or fallback") |
 ensure($swap.original==$row.stop and $swap.original!=$swap.effective and $swap.index==$bad.index and
   $swap.site==(if $row.owed then "restore" else "successor" end) and
   $swap.home_source==$refrow.home.value_start and $swap.period_source==$refrow.home.period_at and
   ($s|firstpass.steps[:$swap.index])==($n|firstpass.steps[:$swap.index]);"physical intervention boundary") |
 ensure($good.requested==$row.stop and $good.executed==$row.stop and $good.status=="match" and
   $bad.requested==$row.stop and $bad.executed==$swap.effective and $bad.status=="mismatch" and
   $good.reread_plan==$bad.reread_plan and physical($c;$good;$refrow) and physical($sc;$bad;$refrow);"independent readback") |
 ensure(($n|firstpass.reply)==$gold.gold and ($s|firstpass.reply)==$alternate and $s.baseline.reply==$alternate
   and $s.baseline.empty_read_retry==false;"actual alternate through EOS") |
 {id:$id,owed:$row.owed,original:$swap.original,effective:$swap.effective,site:$swap.site,index:$swap.index,
  selected_form:$bad.row_form,complete:$bad.complete,observed:$bad.status,retry:$s.baseline.empty_read_retry}
] | ensure((group_by([.owed,.original])|map(length))==[2,2,2,2];"paired coverage")
