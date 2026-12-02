def need($ok; $message): if $ok then . else error($message) end;
def without_accounting:
    del(.is_witness, .discarded, .unresolved_missed)
    | .miss_events |= map(if .resolution == "is_alternative"
                         then .resolution = "unresolved" else . end);
def retry_ok:
    . as $p
    | ([.miss_events | to_entries[] | select(.value.resolution == "unresolved") | .key]) as $ordinals
    | .is_witness.retry_event_ordinals == $ordinals
      and .unresolved_missed == ($ordinals | length > 0)
      and .discarded == ((.empty_read | not) and ($ordinals | length > 0));
def candidate_ok($prompt; $entry):
    . as $p | .is_witness as $w
    | .miss_events[$w.candidate_event] as $m
    | .job_is.event.index as $is
    | ($prompt | length) as $start
    | (.steps[$is - 1]) as $job
    | (.steps[$is]) as $emit
    | $m.index == $is and $m.form == 1223 and $m.form_index == 0
      and $m.tier == "own" and $m.rank == 0 and $m.slot == 0
      and $m.entry == [2,0,2,0,1085]
      and $m.dependency.kind == "pointer_stand"
      and $m.dependency.failure == "no_bound_stand"
      and $job.emitted == 1541 and $job.source == ($start + 1)
      and $w.expected_source == ($job.source + 1)
      and $emit.source == $w.expected_source and $emit.action == "job_is_successor"
      and $emit.incoming_cursor == $job.source and $emit.lookup_cursor == $job.source
      and $emit.kind == 5 and $emit.entry == [3,0,0,0,0]
      and $emit.emitted == 435 and $p.reply[2] == 435
      and if $w.policy == "authenticated" then
          $w.outcome == "accepted" and $m.resolution == "is_alternative"
          and $w.presented_source == $emit.source and $w.presented_token == 435
      elif $w.policy == "wrong" then
          $w.outcome == "wrong_source_address" and $m.resolution == "unresolved"
          and $w.presented_source == ($entry - 1) and $w.presented_source < $start
          and $prompt[$w.presented_source] == 435 and $w.presented_token == 435
      else
          $w.outcome == "baseline" and $m.resolution == "unresolved"
          and $w.presented_source == null
      end;
($packet[0].rows | map({key:.id,value:.job_entry_start}) | from_entries) as $entries
| [$baseline[0], $authenticated[0], $wrong[0]] as $panel
| [range($panel[0]|length) as $i
  | $panel[0][$i] as $b | $panel[1][$i] as $a | $panel[2][$i] as $w
  | need($b.id == $a.id and $b.id == $w.id; "row order")
  | need(($b.baseline | del(.passes[].is_witness)) ==
         ($w.baseline | del(.passes[].is_witness)); "wrong address changed runtime output")
  | [$b.baseline.passes, $a.baseline.passes, $w.baseline.passes] as $passes
  | need(all($passes[][]; retry_ok); "retry accounting")
  | need(all([$b,$a,$w][]; .baseline.steps == .baseline.passes[-1].steps
          and .baseline.reply == .baseline.passes[-1].reply); "retained pass")
  | need($passes[1][0].is_witness.outcome == "accepted" and
         $passes[2][0].is_witness.outcome == "wrong_source_address"; "historical first pass missed intervention")
  | need(($passes[1][0] | without_accounting) == ($passes[0][0] | without_accounting);
         "first-pass physical, period or miss parity")
  | need(if ($passes[1]|length) == 2 then
             ($passes[1][1] | without_accounting) == ($passes[0][1] | without_accounting)
         else ($passes[1][0].discarded | not) end; "later-pass parity")
  | need(all($passes[][] | select(.is_witness.candidate_event != null);
          candidate_ok($b.prompt; $entries[$b.id])); "candidate/authentication mismatch")
  | need(all($passes[][] | select(.is_witness.candidate_event == null);
          .is_witness.outcome == "out_of_scope"); "non-target mismatch")
  | {accepted: ([$passes[1][] | select(.is_witness.outcome == "accepted")] | length),
     wrong_address: ([$passes[2][] | select(.is_witness.outcome == "wrong_source_address")] | length),
     other_misses_retain_retry: $passes[1][0].discarded,
     retained_reply_parity: ($b.baseline.reply == $a.baseline.reply),
     copied_period: ($passes[0][0].job_copy.release != null)}]
| {rows:length,
   accepted:(map(.accepted)|add), wrong_address:(map(.wrong_address)|add),
   other_misses_retain_retry:(map(select(.other_misses_retain_retry))|length),
   retained_reply_parity:(map(select(.retained_reply_parity))|length),
   copied_period:(map(select(.copied_period))|length)}
