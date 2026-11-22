# Input is the frozen writer output, scored with a separately tokenized manifest.
def must($ok;$msg): if $ok then . else error($msg) end;
def mismatch($a;$b):
  first(range(0;([($a|length),($b|length)]|max)) as $i | select($a[$i]!=$b[$i]) | $i) // null;
def symbols:
  reduce .[] as $s ({seq:[],last:null};
    if $s.source==null then .seq+=[$s.emitted]
    elif (.last==null or $s.source!=.last+1) then .seq+=[4096] else . end | .last=$s.source) | .seq;
# Exact base-8192 accumulation in four base-2^32 limbs per eight symbols.
def pack:
  reduce .[] as $s ([0,0,0,1]; . as $w |
    [range(0;4) as $i |
     (($w[$i]%524288)*8192 + (if $i==3 then $s else ($w[$i+1]/524288|floor) end))]);
def address: .[-16:] | (.[0:8]|pack)+(.[8:16]|pack);
def pass_grade($g;$context):
  . as $p | ($g.job|length) as $j |
  (mismatch($p.reply;$g.gold)) as $wrong |
  ($p.form_lookup) as $l |
  ($p.steps[:$j]|symbols) as $seq |
  must($p.retry_policy=="selective" and $p.reply==[$p.steps[].emitted] and ($p.reply|length)<=48;"invalid pass") |
  must($p.reply[:$j]==$g.job and $g.job[-1]==16 and $p.home_gate.job_period_index==$j-1 and
       $p.steps[$j-1].source!=null and $context[$p.steps[$j-1].source]==16 and
       $l.index==$j and $g.gold[$j]==617;"job boundary or opener mismatch") |
  must(($seq|address)==$l.history and all($l.rows[];.history==$l.history);"key disagrees with source provenance") |
  must(all($p.steps[:$j+1][]; . as $s | $s.source==null or $context[$s.source]==$s.emitted);"invalid source") |
  must(($l.outcome=="form" and $l.winner.token==$p.reply[$j]) or
       ($l.outcome=="ladder" and $l.winner==null and $p.steps[$j].kind==2);"winner disagrees with emission") |
  {empty:$p.empty_read,discarded:$p.discarded,terminal:$p.terminal,reply:$p.reply,exact:($p.reply==$g.gold and $p.terminal=="eos"),
   wrong:(if $wrong!=null then {offset:$wrong,expected:$g.gold[$wrong],actual:$p.reply[$wrong]} else null end),
   first_unresolved:([$p.miss_events[]|select(.resolution=="unresolved")|{index,form,entry,reason:.dependency.failure}][0]),
   job_open:[$p.steps[:3][]|{index,emitted,source,entry,form}],
   boundary:{index:$j,job_period_source:$p.steps[$j-1].source,forms:$l.forms,history:$l.history,symbols:$seq,
     tail:$l.ahead,rows:($l.rows|length),occupied:([$l.rows[]|select(.present)]|length),
     qualified_you:([$l.rows[].entries[]|select(.status=="qualified" and .token==617)]|length),
     actions:([$l.rows[]|{tier,empty,stage}]|group_by(.)|map(.[0]+{count:length})),
     occupied_forms:([$l.rows[]|select(.present)|.form]|unique),
     outcome:$l.outcome,winner:$l.winner,actual:$p.reply[$j],source:$p.steps[$j].source,
     winning_row:([$l.rows[]|select(.form==$l.winner.form and .tier==$l.winner.tier and .empty==$l.winner.empty and .stage=="answer")|.entries][0])}};
def packet($g;$a;$b):
  (if $g.intent=="continue" then $b else $a end) as $r |
  $r.baseline as $v |
  must($r.id==$g.id and $a.prompt==$b.prompt and $g.gold[-1]==1 and $v.reply==$v.passes[-1].reply and
      ($v.passes[-1].discarded|not) and $v.empty_read_retry==(($v.passes|length)==2);"row identity or disposition") |
  # Both constant third states must agree for every pass they share through the first job boundary.
  must(all(range(0;([($a.baseline.passes|length),($b.baseline.passes|length)]|min)); . as $i |
    ($a.baseline.passes[$i]) as $p | ($b.baseline.passes[$i]) as $q |
    $p.form_lookup==$q.form_lookup and $p.steps[:$p.form_lookup.index+1]==$q.steps[:$q.form_lookup.index+1]);"third state changed upstream lookup") |
  {id:$g.id,pair:$g.pair,wording:$g.wording,intent:$g.intent,expected:$g.gold,retry:$v.empty_read_retry,
   passes:[$v.passes[]|pass_grade($g;$r.prompt)]};
($nothing[0]|INDEX(.id)) as $a | ($home[0]|INDEX(.id)) as $b |
must(($a|length)==128 and ($b|length)==128 and length==128 and (map(.id)|unique|length)==128;"incomplete packet") |
map(. as $g | packet($g;$a[$g.id];$b[$g.id])) | sort_by(.pair,.intent)
