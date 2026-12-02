def check($ok; $label): if $ok then . else error($label) end;

def retry:
  .baseline.passes as $p
  | ($p | length) as $n
  | ($n == 1 or $n == 2)
    and $p[0].discarded == ($n == 2)
    and $p[0].unresolved_missed == ($n == 2)
    and $p[-1].discarded == false
    and .baseline.reply == $p[-1].reply
    and all($p[];
      . as $pass
      | [.miss_events | to_entries[] | select(.value.resolution == "unresolved") | .key] as $unresolved
      | .copy_evidence.retry_event_ordinals == $unresolved
        and $pass.unresolved_missed == ($unresolved | length > 0));

def handoff($row; $before; $source):
  . as $pass
  | .job_copy as $copy
  | $copy.arm_index as $entry
  | $copy.period_source as $period
  | $copy.release.index as $end
  | $pass.steps[$entry] as $first
  | ($copy.next_lookup // $copy.next_exhaustion) as $after
  | check(.steps[:$entry + 1] == $before.steps[:$entry + 1];
      "pre-handoff trace drift on " + $row.id)
  | check($first.action == "job_value_user" and $first.kind == 6
      and $copy.first_source == $source and $first.source == $source
      and .copy_evidence.entry == $before.copy_evidence.entry
      and .copy_evidence.advance == []
      and $period > $source and $row.prompt[$period] == 16
      and ($row.prompt[$source:$period] | all(. != 0 and . != 1 and . != 16 and . != 201))
      and ($copy.reads | map(.source)) == [range($source; $period + 1)]
      and ($copy.reads | map(.index)) == [range($entry; $end + 1)]
      and ($copy.reads | map(.token)) == $row.prompt[$source:$period + 1]
      and all($copy.reads[];
        . as $read | $pass.steps[.index] as $step
        | $read.source == $step.source and $read.source == $step.attempt_source
          and $read.token == $step.emitted and $step.raw[21:23] == [$read.source, $read.token]
          and $read.entry == [3, 0, 0, 0, 0] and $read.entry == $step.entry
          and (if .index == $entry then true
               else $step.action == "job_value_copy" and $step.kind == 8
                 and $step.incoming_cursor == $read.source - 1
                 and $step.lookup_cursor == $read.source - 1 end))
      and $copy.release == {index: $end, token: 16, source: $period}
      and $after.index == $end + 1 and $after.incoming_cursor == $period
      and $after.lookup_cursor == $period and $after.action != "job_value_copy";
      "invalid direct address or release on " + $row.id);

($input[0].rows | INDEX(.id)) as $dispatch
| ($reference[0] | INDEX(.id)) as $metadata
| ($direct[0] | INDEX(.id)) as $other
| check(length == 384 and ($direct[0] | length) == 384; "wrong historical population")
| map(. as $baseline
  | $other[.id] as $candidate
  | $metadata[.id].ending as $ending
  | check($candidate != null and $candidate.prompt == .prompt and $ending != null
      and ($candidate | retry) and (. | retry); "historical row or retry mismatch")
  | if $ending == "job" then
      check(. == $candidate; "historical job byte parity on " + .id)
    else
      .baseline.passes as $before
      | check(all($candidate.baseline.passes | to_entries[];
          . as $entry
          | if .value.job_copy.mode == "direct" then
              .value
              | handoff($candidate; $before[$entry.key]; $dispatch[$candidate.id].job_entry_start)
              | true
            else .value == $before[.key] end);
          "unarmed historical pass drift on " + .id)
    end
  | {ending: $ending, counts: {
      direct_passes: ([$candidate.baseline.passes[] | select(.job_copy.mode == "direct")] | length),
      first_changed: ($baseline.baseline.passes[0].reply != $candidate.baseline.passes[0].reply),
      retained_changed: ($baseline.baseline.reply != $candidate.baseline.reply),
      baseline_retry: ($baseline.baseline.passes | length == 2),
      direct_retry: ($candidate.baseline.passes | length == 2)
    }})
| check(any(.[]; .counts.direct_passes > 0); "direct handoff was never exercised")
| group_by(.ending) | map({
    ending: .[0].ending, rows: length,
    direct_passes: (map(.counts.direct_passes) | add),
    first_changed: (map(select(.counts.first_changed)) | length),
    retained_changed: (map(select(.counts.retained_changed)) | length),
    baseline_retry: (map(select(.counts.baseline_retry)) | length),
    direct_retry: (map(select(.counts.direct_retry)) | length)
  })
