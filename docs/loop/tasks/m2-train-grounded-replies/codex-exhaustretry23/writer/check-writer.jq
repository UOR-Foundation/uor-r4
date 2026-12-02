def ensure($x;$why): if $x then . else error($why) end;
def firstpass: .baseline.passes[0];
def without_audit: del(.baseline.passes[0].exhaustion_retry);
def same_first($base;$extra):
  ($base|firstpass|del(.discarded))==($extra|firstpass|del(.discarded,.exhaustion_retry));
def reason($unresolved;$exhaust):
  if $unresolved and $exhaust then "both" elif $unresolved then "unresolved"
  elif $exhaust then "exhaustion" else "none" end;
def audit($row;$limit):
  ($row|firstpass) as $p | $p.exhaustion_retry as $e | ($p.direct_retry_evidence.retry_event_ordinals|length>0) as $miss |
  ($p.exhaustion!=null) as $end | $e.limit==$limit and $e.decode_end==$p.terminal and
  $e.unresolved_miss==$miss and $e.exhausted_before_eos==$end and $e.exhaustion_index==$p.exhaustion.index and
  $e.reason==reason($miss;$end) and $e.retry==($miss or $end) and $e.retry==$p.discarded and
  $p.discarded==$row.baseline.empty_read_retry and
  (if $end then $p.terminal=="exhausted" and $p.exhaustion.index==($p.steps|length) and ($p.reply|last)!=1
   elif $p.terminal=="eos" then ($p.reply|last)==1
   else $p.terminal=="cap" and ($p.steps|length)==$limit and ($p.reply|last)!=1 end) and
  ($row.baseline.passes|length)<=2 and all($row.baseline.passes[1:][];.discarded==false and (has("exhaustion_retry")|not));
def summary($gold): {terminal:firstpass.terminal,first_steps:(firstpass.steps|length),first:(firstpass.reply==$gold),
   returned:(.baseline.reply==$gold),retry:.baseline.empty_read_retry,reason:firstpass.exhaustion_retry.reason};
($gold[0]|INDEX(.id)) as $gs | . as $all |
ensure(all(.[];length==10);"size") |
[range(0;10) as $k | [$all[]|.[$k]] as [$clean,$ce,$wrong,$we,$cap,$pe,$oracle] |
 $clean.id as $id | $gs[$id].gold as $gold |
 ensure(all([$ce,$wrong,$we,$cap,$pe,$oracle][];.id==$id);"ids") |
 ensure(audit($ce;48) and audit($we;48) and audit($pe;21);"typed stop cause") |
 ensure(($ce|without_audit)==$clean and ($pe|without_audit)==$cap and same_first($wrong;$we);"generation unchanged") |
 ensure(($cap|firstpass.steps)==($clean|firstpass.steps[:21]) and
    ($cap|firstpass.reply)==($clean|firstpass.reply[:21]) and all($cap.baseline.passes[];(.steps|length)<=21);"cap prefix") |
 if ($wrong|firstpass.suffix_read.status)=="applied" then
   ensure(($we|firstpass.exhaustion_retry.reason)=="exhaustion" and ($wrong|firstpass.discarded|not) and
       $we.baseline.passes[1:]==$oracle.baseline.passes[1:] and $we.baseline.passes[1].empty_read and
       $we.baseline.reply==$oracle.baseline.reply and ($we|summary($gold).returned) and
       ($we|summary($gold).first|not);"preceding rescue oracle")
 else ensure(($we|without_audit)==$wrong;"untouched row") end |
 {id:$id,reached:(($wrong|firstpass.suffix_read)!=null),clean:($ce|summary($gold)),wrong:($we|summary($gold)),cap:($pe|summary($gold))}
] | ensure(([.[]|select(.reached)]|length)==6 and any(.[];.cap.terminal=="cap") and any(.[];.cap.terminal=="eos");"finite coverage")
