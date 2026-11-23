def check($ok; $why): if $ok then . else error($why) end;
def pending: .role_handoff.pending_action | {mode,bit,inference};
def opening: .first_role.lookup;
def opener($role): if $role == "job" then 2997 else 617 end;
def form($role): if $role == "job" then 1223 else 1553 end;
def sourced($prompt; $first):
    . as $span
    | $span.token_start >= $first.scan_start
      and $span.token_end <= $first.scan_end
      and $span.token_start < $span.token_end
      and $span.token_ids == $prompt[$span.token_start:$span.token_end]
      and $span.byte_first_in_token >= 0
      and $span.byte_end_in_last_token > 0;
def assignments($first; $second): [{role:$first,ordinal:1},{role:$second,ordinal:2}];
def other($role): if $role == "job" then "home" else "job" end;

. as $observed
| ($baseline[0] | INDEX(.id)) as $older
| ($notes[0] | INDEX(.id)) as $labels
| check(length == 512 and length == ($labels|length)
        and map(.id) == ($baseline[0] | map(.id)); "historical #4182 census")
| [
    $observed[] as $row
    | $row.baseline as $probe
    | $older[$row.id] as $old
    | $labels[$row.id] as $label
    | check($old.prompt == $row.prompt
            and $old.baseline.form_route == $probe.form_route
            and $label != null; "frozen input and row route " + $row.id)
    | $probe.passes[] as $pass
    | $pass.first_role as $first
    | $first.slot_binding as $slot
    | ([$old.baseline.passes[] | select(.empty_read == $pass.empty_read)][0]) as $same_lane
    | ($same_lane // $old.baseline.passes[0]) as $prior
    | check(($pass | pending) == ($prior | pending)
            and $pass.instruction_carry.feature == $prior.instruction_carry.feature
            and $pass.instruction_carry.written_state == $prior.instruction_carry.written_state
            and $pass.role_handoff.mode == "pending-inferred";
            "pending and terminal input identity " + $row.id)
    | check(($first | {mode,recognition,inferred,signals,scan_start,scan_end})
            == ($prior.first_role | {mode,recognition,inferred,signals,scan_start,scan_end});
            "legacy evidence identity " + $row.id)
    | check($first.lookup.state_lookup.index == 0
            and $first.lookup.emitted_token == $pass.reply[0]
            and $first.lookup.emitted_source == $pass.steps[0].source;
            "actual native opener receipt " + $row.id)
    | if $mode == "pending-inferred" then
        check($slot == null; "frozen baseline schema")
        | $first.consumed as $effective
        | {status:"legacy",effective:$effective,mode:$mode,requested:$label.requested_first_role,
           mention:$label.first_mention_role,wording:$label.opening_wording,
           correct:($pass.reply[0] == opener($label.requested_first_role)),
           first:$pass.reply[0],native_form:$first.lookup.state_lookup.winner.form,
           pending:($pass | pending | .bit),empty:$pass.empty_read,ended:$pass.terminal}
      else
        check($slot.mode == $mode and $slot.legacy_first == $first.inferred
            and $slot.legacy_form == (if $first.inferred == null then null else form($first.inferred) end)
            and $slot.effective_first == $first.consumed
            and ($slot.evidence | length) >= 2
            and ($slot.evidence | all(
                (.role_span | sourced($row.prompt; $first))
                and (.cue_span | sourced($row.prompt; $first))
                and (.clause_span | sourced($row.prompt; $first))
                and .role_span.token_start >= .clause_span.token_start
                and .role_span.token_end <= .clause_span.token_end
            )); "addressed binding evidence " + $row.id)
        | (if $mode == "slot-job" then "job"
           elif $mode == "slot-home" then "home"
           else $label.requested_first_role end) as $expected
        | check($slot.status == (if $mode == "slot-bind" then "bound" else "constant" end)
            and $slot.fallback == false
            and $slot.bindings == assignments($expected; other($expected))
            and (if $mode == "slot-bind" then
                all($slot.bindings[]; . as $binding | any($slot.evidence[]; .assignment == $binding))
            else true end); "both ordinal assignments " + $row.id)
        | check($first.lookup.state_lookup.forms == [form($expected)]
            and $first.lookup.state_lookup.winner.form == form($expected)
            and $first.lookup.state_lookup.winner.token == opener($expected)
            and $first.lookup.state_lookup.winner.source == null
            and $pass.reply[0] == opener($expected);
            "unmodified stored row selection " + $row.id)
        | if $same_lane != null and $same_lane.first_role.consumed == $first.consumed then
            check(($pass | del(.first_role.slot_binding)) == $same_lane;
                  "same opening means identical full pass " + $row.id)
          else . end
        | {status:$slot.status,effective:$slot.effective_first,mode:$mode,
           requested:$label.requested_first_role,mention:$label.first_mention_role,
           wording:$label.opening_wording,correct:($pass.reply[0] == opener($label.requested_first_role)),
           first:$pass.reply[0],native_form:$first.lookup.state_lookup.winner.form,
           pending:($pass | pending | .bit),empty:$pass.empty_read,ended:$pass.terminal}
      end
  ] as $passes
| {mode:$mode,rows:length,attempts:($passes|length),
   correct_initial:([$passes[] | select(.empty == false and .correct)]|length),
   pending_true:([$passes[] | select(.empty == false and .pending == true)]|length),
   pending_false:([$passes[] | select(.empty == false and .pending == false)]|length),
   strata:($passes | group_by([.wording,.requested,.mention,.empty])
           | map({wording:.[0].wording,requested:.[0].requested,mention:.[0].mention,
                  retry:.[0].empty,cases:length,correct:(map(select(.correct))|length)})),
   outcomes:($passes | group_by(.) | map({pass:.[0],count:length}))}
