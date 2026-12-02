# Compare the same native form-9 slot across all four wording families.
($manifest[0]|INDEX(.id)) as $m |
map(. as $r | $m[.id] as $g | select($g.intent==$intent) |
  $r.baseline.passes[0].opening_reads[0] as $open |
  [$open.selector.rows[]|select(.stage=="answer" and .tier=="own" and .form==9)
    |.entries[]|select(.slot==3 and .entry==[2,7,0,0,0])] as $slots |
  if (($slots|length)!=1 or $open.index!=1 or $open.selector.winner.form!=9 or
      $open.emitted_token!=1541 or $r.prompt[$slots[0].source]!=$slots[0].token)
  then error("invalid form-9 read") else . end |
  {id,pair:$g.pair_id,wording:$g.wording,intent:$g.intent,job:$g.job_value,home:$g.home_value,
   literal:$open.selector.winner.entry,slot:$slots[0],realized_source:$open.emitted_step.source,
   is:$r.baseline.passes[0].opening_reads[1].proposal_source_witness,
   period_source:$r.baseline.passes[0].post_job.period_step.source,
   opener:$r.baseline.passes[0].post_job.proposal_source_witness})
