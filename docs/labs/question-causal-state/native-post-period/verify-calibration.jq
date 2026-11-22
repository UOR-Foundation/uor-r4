def check_pass($pass; $arm):
  $pass.third_period as $event
  | if $event == null then true
    else
      $event.original_lookup as $lookup
      | $event.native_read as $read
      | $pass.steps[$lookup.index] as $step
      | $pass.job_carry.end.index as $period
      | $event.policy == $arm
        and $event.placements == []
        and $event.state_lookup == null
        and $lookup.state == "neutral"
        and $lookup == $pass.job_carry.restore_lookup
        and $lookup.forms == $read.effective_forms
        and $lookup.index == ($period + 1)
        and $lookup.incoming_cursor == $pass.steps[$period].source
        and $read.effective_forms == (if $arm == "ordinary" then $read.ordinary_forms else $read.promoted_forms end)
        and $read.lexical_input.reply_start > 0
        and ($read.lexical_input.turn_tokens | length) > 0
        and $event.original_token == $read.proposal_token
        and $event.original_source == $read.proposal_source
        and (if $step == null then
               $pass.exhaustion.index == $lookup.index and $event.actual_token == null
             else
               $step.emitted == $event.actual_token
               and $step.source == $event.actual_source
               and $step.stock_token == $read.proposal_token
               and $step.stock_source == $read.proposal_source
               and $step.lookup_cursor == $lookup.lookup_cursor
             end)
    end;

. as $candidate
| ($control[0] | length) == length
  and all(range(0; length); . as $i
    | $candidate[$i] as $row
    | $control[0][$i] as $old
    | $row.baseline.passes[0] as $first
    | $old.baseline.passes[0] as $old_first
    | $first.third_period.original_lookup.index as $pivot
    | $row.id == $old.id
      and $row.prompt == $old.prompt
      and (if $pivot == null then
             $old_first.third_period == null and $first.steps == $old_first.steps
           else
             $first.steps[:$pivot] == $old_first.steps[:$pivot]
             and ($arm != "native" or $first.third_period.original_lookup == $old_first.third_period.original_lookup)
           end)
      and all($row.baseline.passes[]; check_pass(.; $arm)))
