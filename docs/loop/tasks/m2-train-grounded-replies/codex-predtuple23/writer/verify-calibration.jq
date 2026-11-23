def pending: .role_handoff.pending_action;
def reader: pending | .reader_inference;
def selected:
    .locator as $locator |
    first($locator.candidates[] | select(.span == $locator.selected_span)) // null;
def branch($bit; $order):
    if $bit == null then "native_fallback"
    elif $bit == false then "terminal"
    elif $order == "job_first" then "native_job"
    else "saved_job" end;
def binding:
    reader | del(.consumption) |
    .locator.candidates |= map(.scope_gate |= del(.opening_tuple, .native_applicability, .application));
def span($s; $scope; $prompt):
    $s != null and $scope.byte_start <= $s.byte_start and $s.byte_end <= $scope.byte_end and
    $s.token_ids == $prompt[$s.token_start:$s.token_end] and
    $s.token_start < $s.token_end and $s.byte_start < $s.byte_end;
def comparison($target; $relation; $count):
    if $relation == "exactly" then $count == $target else $count >= $target end;
def gate_ok($pass; $prompt; $count):
    ($pass | pending | .opportunity) as $gate |
    [$gate.first_period, $gate.second_period] as $periods |
    $count == ($periods | length) and $gate.second_period.index + 1 == $gate.index and
    $gate.first_period.index < $gate.second_period.index and
    all($periods[];
        . as $period | $pass.steps[$period.index].emitted == 16 and
        $pass.steps[$period.index].source == $period.source and $prompt[$period.source] == 16);

($cases[0] | map({key:.id,value:.}) | from_entries) as $fixture |
.[0] as $installed |
[
    {mode:"opening_tuple"},
    {mode:"opening_eq_1", relation:"exactly", target:1},
    {mode:"opening_eq_2", relation:"exactly", target:2},
    {mode:"opening_eq_3", relation:"exactly", target:3},
    {mode:"opening_ge_1", relation:"at_least", target:1},
    {mode:"opening_ge_2", relation:"at_least", target:2},
    {mode:"opening_ge_3", relation:"at_least", target:3}
] as $modes |
.[1:] as $streams |
if all(range(0; $modes | length); . as $i | ($streams[$i] | map(.id)) == ($installed | map(.id)))
then [
    range(0; $modes | length) as $i |
    $modes[$i] as $mode |
    [
        range(0; $installed | length) as $r |
        $installed[$r] as $stock |
        $streams[$i][$r] as $arm |
        $fixture[$arm.id] as $meta |
        $arm.baseline.passes[0] as $pass |
        $stock.baseline.passes[0] as $old |
        ($pass | reader) as $reader |
        ($reader | selected) as $selected |
        ($pass | pending | .opportunity) as $gate |
        $reader.consumption.scope_gate.verified_completed as $completed |
        ($meta.qualifier_text | startswith("Provided")) as $explicit |
        (if $explicit then comparison($meta.predicate_sentences; "exactly"; $completed) else null end) as $native_result |
        (if $mode.target then comparison($mode.target; $mode.relation; $completed) else $native_result end) as $decision |
        (if $selected != null and $decision == true then $selected.bit else null end) as $consumed |
        if $arm.prompt == $stock.prompt and ($arm.baseline.passes | length) == 1 then
            if ($pass | binding) == ($old | binding) and
                ($gate | del(.branch)) == ($old | pending | .opportunity | del(.branch)) and
                $pass.steps[:$gate.index] == $old.steps[:$gate.index] and
                gate_ok($pass; $arm.prompt; $completed) and
                $reader.consumption.index == $gate.index and
                $reader.consumption.scope_gate.mode == $mode.mode and
                $reader.consumption.scope_gate.eligible_bit == $consumed and
                $reader.consumption.consumed_bit == $consumed and
                $gate.branch == branch($consumed; $gate.order) and
                any($reader.locator.candidates[];
                    .scope_gate as $scope | $scope.opening_tuple as $tuple |
                    $tuple.referent == "opening" and
                    $tuple.target == $meta.predicate_sentences and
                    span($tuple.referent_span; $scope.scope; $arm.prompt) and
                    span($tuple.target_span; $scope.scope; $arm.prompt) and
                    (if $explicit then
                        $tuple.relation == "exactly" and $tuple.status == "bound" and
                        span($tuple.relation_span; $scope.scope; $arm.prompt)
                    else
                        $tuple.relation == null and $tuple.relation_span == null and $tuple.status == "unknown"
                    end) and
                    $tuple.native_result == $native_result and
                    $tuple.applied_result == (if $selected.span == .span then $decision else null end) and
                    (if $mode.target then
                        $tuple.supplied == {referent:"opening", relation:$mode.relation, target:$mode.target}
                    else
                        $tuple.supplied == null
                    end))
            then {id: $arm.id, completed:$completed, selected:($selected != null), consumed:$consumed}
            else error("failed calibration " + $mode.mode + " " + $arm.id) end
        else error("calibration prompt or pass mismatch " + $mode.mode + " " + $arm.id) end
    ] as $rows |
    {
        mode:$mode.mode,
        checked:($rows | length),
        verified_counts:([$rows[].completed] | unique),
        unique_bound:([$rows[] | select(.selected)] | length),
        consumed_repeat:([$rows[] | select(.consumed == true)] | length),
        consumed_omit:([$rows[] | select(.consumed == false)] | length),
        consumed_null:([$rows[] | select(.consumed == null)] | length)
    }
]
else error("calibration identities differ") end
