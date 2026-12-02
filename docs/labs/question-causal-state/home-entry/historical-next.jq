($old_cases[0] | map(select(.first_home_value_step.from_first_assistant == true)
  | {key:.id, value:.first_home_value_step}) | from_entries) as $expected
| [
    .[] | $expected[.id] as $case | select($case != null)
    | .baseline.passes[-1] as $pass
    | $pass.home_entry as $event
    | $pass.steps[$event.index] as $step
    | if $event.index == $case.index
         and $event.inherited_source == $case.source
         and $event.inherited_token == $case.emitted
         and $step.form == $case.form
         and $step.entry == $case.entry
         and $event.eligible == true
      then {id, event:$event, native:[ $step.proposal_raw ], emitted:[ $step.raw ]}
      else error("prior assistant-origin Next path changed on \(.id)") end
  ]
| if length == 32 then . else error("assistant-origin cohort changed") end
