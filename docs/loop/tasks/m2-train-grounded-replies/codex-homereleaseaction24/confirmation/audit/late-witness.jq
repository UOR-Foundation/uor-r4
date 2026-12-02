# Inputs in order: native, original wording, revised wording, correct, swapped.
def ids($steps): $steps | map(.words[22]);
map(.turns[-1].question_reader_trace) as $traces
| $traces[0] as $native
| ($traces[3].first | map(.home_release_action != null) | index(true)) as $at
| if $at == null then error("expected a supplied action on this case") else . end
| ($traces[3].first[$at].home_release_action.release) as $sources
| {
    id: $id, offset: $at,
    first_three_native_ids: ids($native.first[:3]),
    job_source: $sources.job.origin, home_source: $sources.home.origin,
    arms: [
      range(0; 5) as $i
      | $traces[$i] as $t
      | $t.first[$at] as $s
      | {
          arm: ["native", "original_wording", "revised_wording", "correct", "swapped"][$i],
          decision: $s.home_release_action.decision, action: $s.home_release_action.action,
          emitted: $s.words[22], selected_source: $s.home_release_action.selected.source,
          previous_cursor: $t.first[$at-1].ordinary_cursor,
          first_prefix_matches_native: (ids($t.first[:$at]) == ids($native.first[:$at])),
          complete_first_ids_match_native: (ids($t.first) == ids($native.first)),
          retry_steps: ($t.retry | length),
          retry_action_events: ([$t.retry[] | select(.home_release_action != null)] | length),
          complete_retry_ids_match_native: (ids($t.retry) == ids($native.retry))
        }
    ]
  }
