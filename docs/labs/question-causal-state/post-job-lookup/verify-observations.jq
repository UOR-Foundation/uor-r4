def record_ok($pass):
  . as $r
  | $r.emitted_token == ($pass.reply[$r.index] // null)
    and $r.emitted_step == ($pass.steps[$r.index] // null)
    and $r.selector.index == $r.index
    and (if $r.selector.outcome == "form" then
           $r.ladder == null and $r.selector.winner.token == $r.proposal_token
         else
           $r.ladder.token == $r.proposal_token
           and ($r.ladder.winner == "exhausted") == ($r.proposal_token == null)
         end)
    and (if $r.proposal_source_witness != null then
           $r.proposal_source_witness.source == $r.proposal_source
           and $r.proposal_source_witness.token == $r.proposal_token
         else true end);
all(.[]; all(.baseline.passes[];
  . as $pass
  | all(.opening_reads[]; (.index == 1 or .index == 2) and record_ok($pass))
    and (.post_job == null or (
      .post_job | record_ok($pass)
      and .period_index == (.index - 1)
      and .period_step == $pass.steps[.period_index]
      and $pass.reply[.period_index] == 16
    ))
))
