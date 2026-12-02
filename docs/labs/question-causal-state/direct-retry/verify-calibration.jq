def require($ok; $label): if $ok then . else error($label) end;

def unresolved($pass):
  [$pass.miss_events | to_entries[] | select(.value.resolution == "unresolved") | .key];

def traces_without_retry_accounting:
  del(.discarded, .unresolved_missed, .direct_retry_evidence, .miss_events[].resolution);

def compare_pass($before; $arm; $input):
  . as $actual
  | .direct_retry_evidence as $evidence
  | unresolved(.) as $remaining
  | ([$evidence.form | select(.outcome == "accepted") | .candidate_event]) as $form
  | ([$evidence.advance[] | select(.outcome == "accepted") | .candidate_event]) as $advance
  | ($form + $advance) as $accounted
  | require(($before | traces_without_retry_accounting) == (. | traces_without_retry_accounting);
      "physical pass or inherited evidence drift on " + $input.id)
  | require($evidence.policy == $arm
      and $remaining == $evidence.retry_event_ordinals
      and .unresolved_missed == ($remaining | length > 0)
      and .discarded == (.empty_read == false and .unresolved_missed)
      and ($accounted | unique | length) == ($accounted | length)
      and ($accounted - unresolved($before)) == []
      and $remaining == (unresolved($before) - $accounted)
      and (if $arm == "form" then $evidence.advance == []
           elif $arm == "advance" then $evidence.form == null
           else true end);
      "incorrect selective retry accounting on " + $input.id)
  | require(all(.miss_events | to_entries[];
        . as $event
        | if any($form[]; . == $event.key) then $event.value.resolution == "form_alternative"
          elif any($advance[]; . == $event.key) then $event.value.resolution == "direct_advance_alternative"
          else $event.value.resolution == $before.miss_events[$event.key].resolution end);
      "changed event outside accepted receipts on " + $input.id)
  | require(all($form[];
        . as $ordinal
        | $actual.miss_events[$ordinal] as $miss
        | $evidence.form as $read
        | $actual.steps[$read.index] as $writer
        | $miss.index == 1 and $miss.form == 123 and $miss.tier == "own"
          and $miss.entry == [2,0,2,0,1085] and $miss.dependency.failure == "no_bound_stand"
          and $read.index == $miss.index and $read.declaration_value_source == $input.job_entry_start
          and $read.source == $read.declaration_value_source - 2
          and $read.read_entry == [3,0,0,0,0] and $read.token == $input.prompt[$read.source]
          and $read.winner_source == null and $writer.source == null and $writer.form == 9
          and $writer.entry == [1,0,0,0,$read.token]
          and $read.token == $read.winner_token and $read.token == $writer.emitted);
      "unbound form-123 receipt on " + $input.id)
  | require(all($evidence.advance[] | select(.outcome == "accepted");
        . as $read
        | $actual.miss_events[$read.candidate_event] as $miss
        | $actual.steps[$read.index] as $writer
        | $actual.job_copy as $copy
        | $miss.index == $read.index and $miss.form == 1223 and $miss.tier == "shared"
          and $miss.empty == $actual.empty_read and $miss.dependency.failure == "no_bound_stand"
          and $miss.entry == (if $miss.empty then [2,7,2,0,435] else [2,7,4,0,268] end)
          and $copy.mode == "direct" and $copy.first_source == $input.job_entry_start
          and $copy.release.source == $copy.period_source and $copy.release.token == 16
          and $read.index > $copy.arm_index and $read.index <= $copy.release.index
          and $read.source == $copy.first_source + ($read.index - $copy.arm_index)
          and $read.source == $writer.source and $read.token == $writer.emitted
          and $read.token == $input.prompt[$read.source]
          and $writer.action == "job_value_copy" and $writer.kind == 8
          and $writer.entry == [3,0,0,0,0]
          and $read.incoming_cursor == $writer.incoming_cursor
          and $writer.incoming_cursor == $writer.lookup_cursor
          and $writer.incoming_cursor == $read.source - 1);
      "unbound direct advance receipt on " + $input.id)
  | {accepted_form: ($form | length), accepted_advance: ($advance | length), remaining: ($remaining | length)};

def exact($candidate; $ref):
  $ref != null and $candidate.terminal == "eos" and $candidate.reply == $ref.gold;

($before[0] | INDEX(.id)) as $prior
| ($input[0].rows | INDEX(.id)) as $dispatch
| ($reference[0] | INDEX(.id)) as $references
| require(length == ($prior | length) and length == ($dispatch | length); "wrong calibration population")
| map(. as $row
    | $prior[.id] as $previous
    | $dispatch[.id] as $row_input
    | $references[.id] as $ref
    | .baseline.passes as $passes
    | $previous.baseline.passes as $old
    | require($previous != null and $row_input != null and .prompt == $previous.prompt
        and .prompt == $row_input.prompt and .baseline.form_route == $previous.baseline.form_route
        and ($passes | length) <= ($old | length)
        and (($passes | length) == (if $passes[0].discarded then 2 else 1 end))
        and .baseline.reply == $passes[-1].reply and .baseline.steps == $passes[-1].steps
        and .baseline.empty_read_retry == $passes[-1].empty_read;
        "row, route or retained reply drift on " + .id)
    | [$passes | to_entries[] | .key as $i | .value | compare_pass($old[$i]; $arm; $row_input)] as $checks
    | {ending: ($ref.ending // "off_role"),
       baseline_retried: $old[0].discarded,
       candidate_retried: $passes[0].discarded,
       baseline_first: exact($old[0]; $ref),
       candidate_first: exact($passes[0]; $ref),
       baseline_retained: exact($old[-1]; $ref),
       candidate_retained: exact($passes[-1]; $ref),
       retained_changed: ($old[-1].reply != $passes[-1].reply),
       accepted_form: ([$checks[].accepted_form] | add),
       accepted_advance: ([$checks[].accepted_advance] | add),
       first_remaining: $checks[0].remaining,
       retained_remaining: $checks[-1].remaining})
| group_by(.ending)
| map({
    ending: .[0].ending, rows: length,
    baseline_retries: (map(select(.baseline_retried)) | length),
    candidate_retries: (map(select(.candidate_retried)) | length),
    baseline_first_exact: (map(select(.baseline_first)) | length),
    candidate_first_exact: (map(select(.candidate_first)) | length),
    baseline_retained_exact: (map(select(.baseline_retained)) | length),
    candidate_retained_exact: (map(select(.candidate_retained)) | length),
    retained_changed: (map(select(.retained_changed)) | length),
    accept_form: (map(.accepted_form) | add), accept_advance: (map(.accepted_advance) | add),
    first_remaining: (map(.first_remaining) | add), retained_remaining: (map(.retained_remaining) | add)
  })
