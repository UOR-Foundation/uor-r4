($manifest[0]|INDEX(.id)) as $intent |
map(select($intent[.id].intent==$which) | . as $r | .baseline.passes[-1] as $p |
 $p.job_carry.decisions[0] as $decision | $decision.lookup as $q |
 {id,wording:$intent[.id].wording,intent:$which,empty_read:$q.empty_read,
   form:$q.winner.form,history:$q.history,release_index:$p.home_span.release_index,
   after_your_index:$q.index,opener:$p.reply[$p.home_span.release_index],emitted:$p.reply[$q.index],
   expected:1541,source:$q.winner.source,prompt_token:$r.prompt[$q.winner.source],
   entries:[$q.rows[0].entries[:2][]|{slot,entry,right,wrong,status,token}], winner:$q.winner.entry} |
 if .after_your_index!=.release_index+1 or .opener!=2997 or .prompt_token!=.emitted or
    .entries[0].token!=.emitted or .entries[1].token!=.expected then error("after Your trace invalid") else . end)
