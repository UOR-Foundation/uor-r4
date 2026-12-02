def check($ok; $message): if $ok then . else error($message) end;
def pending: .role_handoff.pending_action;
def unmark: del(.role_handoff.pending_action) | .role_handoff.mode = "relation-veto";
def verify_period($period; $prompt):
    .steps[$period.index] as $step
    | $step.index == $period.index and $step.source == $period.source
      and $step.emitted == 16 and $prompt[$period.source] == 16;

. as $candidate
| ($frozen[0] | INDEX(.id)) as $old
| ($input[0].rows | INDEX(.id)) as $sources
| ($mode != "pending-none") as $owed
| check(length == 320 and map(.id) == ($frozen[0] | map(.id)); "historical case census")
| [
    $candidate[] as $row
    | $sources[$row.id] as $source
    | check($row.prompt == $source.prompt; "prompt binding " + $row.id)
    | $row.baseline.passes[]
    | pending as $pending
    | $pending.opportunity as $opportunity
    | $pending.terminal as $terminal
    | $old[$row.id].baseline.passes[if .empty_read then 1 else 0 end] as $before
    | check($pending.bit == $owed and $opportunity != null; "opportunity " + $row.id)
    | check($mode != "pending-inferred" or (
        $pending.inference.status == "job_action_bound"
        and $pending.inference.verb.token_ids == $row.prompt[$pending.inference.verb.token_start:$pending.inference.verb.token_end]
        and $pending.inference.object.token_ids == $row.prompt[$pending.inference.object.token_start:$pending.inference.object.token_end]
      ); "inferred source span " + $row.id)
    | check(verify_period($opportunity.first_period; $row.prompt)
        and verify_period($opportunity.second_period; $row.prompt)
        and $opportunity.second_period.index + 1 == $opportunity.index
        and .steps[:$opportunity.index] == $before.steps[:$opportunity.index];
        "physical pair and equal pre-release tape " + $row.id)
    | if $owed then
        check($pending.repeated_period != null and verify_period($pending.repeated_period; $row.prompt)
              and $pending.repeated_period.index + 1 == $terminal.index
              and .reply[$opportunity.index:($opportunity.index+3)] == [2997,1541,435];
              "repeated physical job " + $row.id)
        | if $opportunity.order == "home_first" then
            check($opportunity.branch == "saved_job"
                and $pending.opening.index == $opportunity.index
                and $pending.opening.reread and $pending.opening.consumed
                and $pending.opening.emitted_token == 2997
                and .steps[$opportunity.index].source == null
                and .steps[$opportunity.index].form == 1223
                and .steps[$opportunity.index].kind == 0;
                "exact saved opening " + $row.id)
            | check(
                [$pending.reads[] | . as $read | (
                    $read.index == $opportunity.index + 1 + ($read.source - ($source.job_entry_start - 2))
                    and $read.cursor + 1 == $read.source
                    and $read.token == $row.prompt[$read.source]
                  )] | all;
                "physical relation reads " + $row.id)
            | check(
                ($pending.reads | length) == $pending.repeated_period.source - ($source.job_entry_start - 2) + 1
                and $pending.reads[0].source == $source.job_entry_start - 2
                and $pending.reads[-1].index == $pending.repeated_period.index;
                "full addressed span " + $row.id)
          else
            check($opportunity.branch == "native_job" and unmark == $before;
                "job-first frozen parity " + $row.id)
          end
      else
        check($opportunity.branch == "terminal" and $terminal.index == $opportunity.index
              and $pending.repeated_period == null and $pending.opening == null;
              "omitted append control " + $row.id)
      end
    | check(.instruction_carry.consume.index == $terminal.index
        and .steps[$terminal.index].emitted == $terminal.token
        and (if $terminal.state == "stop" then $terminal.token == 1 and .terminal == "eos"
             else $terminal.state == "home" and $terminal.token == 617 end);
        "terminal readback " + $row.id)
    | {order:$opportunity.order, bit:$pending.bit, state:$terminal.state, ended:.terminal}
  ]
| check(length == 320; "initial and actual retry census")
| group_by(.) | map({result:.[0], count:length})
