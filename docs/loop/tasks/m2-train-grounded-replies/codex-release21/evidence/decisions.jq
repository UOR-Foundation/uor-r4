# Retained decision immediately after the copied period, including native exhaustion.
def released($arm):
  $arm.passes[-1] as $pass | ([$pass.steps[]|select(.release_pending)]|first) as $s |
  if $s!=null then {i:$s.index,lookup:$s.lookup_cursor,incoming:$s.incoming_cursor,
    proposal:$s.stock_token,output:$s.emitted,source:$s.source,consumed:$s.release_consumed,
    form:$s.form,kind:$s.kind,entry:$s.entry}
  elif $pass.exhaustion.release_pending==true then {i:$pass.exhaustion.index,
    lookup:$pass.exhaustion.lookup_cursor,incoming:$pass.exhaustion.incoming_cursor,
    proposal:null,output:null,source:null,consumed:$pass.exhaustion.release_consumed,exhausted:true}
  else null end;
($grades[0].rows|INDEX(.id)) as $g | [
.[] | . as $p | $g[$p.id] as $r |
{id:$p.id,pair:$r.pair_id,intent:$r.intent,wording:$r.wording,boundary:$r.boundary,
 expected:$r.boundary_expected,baseline:released($p.baseline),signal:released($p.signal),forced:released($p.forced),
 full_reply_changed:($p.baseline.reply!=$p.signal.reply),
 same_retry:($p.baseline.empty_read_retry==$p.signal.empty_read_retry)}]
