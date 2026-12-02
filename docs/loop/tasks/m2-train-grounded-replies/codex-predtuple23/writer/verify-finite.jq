def pending: .role_handoff.pending_action;
def inference: pending | .reader_inference;
def pass: .baseline.passes[0];
def selected:
    .locator as $locator |
    first($locator.candidates[] | select(.span == $locator.selected_span));
def applies($relation; $target; $completed):
    if $relation == "exactly" then $completed == $target
    else $completed >= $target end;
def span_text($span; $qualifier; $prompt; $text):
    ($span.token_ids | map($pieces[0][.])) as $parts |
    $span.byte_start >= $qualifier.byte_start and $span.byte_end <= $qualifier.byte_end and
    $span.token_ids == $prompt[$span.token_start:$span.token_end] and
    (if ($parts | length) == 1 then
        $parts[0][$span.byte_first_in_token:$span.byte_end_in_last_token]
     else
        $parts[0][$span.byte_first_in_token:] + ($parts[1:-1] | add // []) +
        $parts[-1][:$span.byte_end_in_last_token]
     end | implode) == $text;
def branch($bit; $order):
    if $bit == null then "native_fallback"
    elif $bit == false then "terminal"
    elif $order == "job_first" then "native_job"
    else "saved_job" end;
def check($raw; $mode; $reference; $case):
    ($raw | pass) as $pass |
    ($pass | pending | .opportunity) as $gate |
    ($pass | inference | selected | .scope_gate) as $scope |
    $scope.opening_tuple as $tuple |
    ($pass | inference | .consumption) as $read |
    $read.scope_gate.verified_completed as $count |
    applies($case.relation; $case.target; $count) as $native |
    (if $mode.relation then applies($mode.relation; $mode.target; $count) else $native end) as $result |
    (if $result then $case.signed else null end) as $consumed |
    if $raw.prompt == $reference.prompt and
        ($raw.baseline.passes | length) == 1 and
        $pass.steps[:$gate.index] == ($reference | pass | .steps[:$gate.index]) and
        ($gate | del(.branch)) == ($reference | pass | pending | .opportunity | del(.branch)) and
        $gate.second_period.index + 1 == $gate.index and $count == 2 and
        all(($gate.first_period, $gate.second_period);
            . as $period | $pass.steps[$period.index].emitted == 16 and
            $pass.steps[$period.index].source == $period.source and $raw.prompt[$period.source] == 16) and
        ($pass | inference | .bit) == $case.signed and
        $tuple.status == "bound" and
        $tuple.referent == $case.referent and $tuple.relation == $case.relation and $tuple.target == $case.target and
        span_text($tuple.referent_span; $scope.scope; $raw.prompt; "opening") and
        span_text($tuple.relation_span; $scope.scope; $raw.prompt; ($case.relation | sub("_";" "))) and
        span_text($tuple.target_span; $scope.scope; $raw.prompt; ["one","two","three"][$case.target-1]) and
        $tuple.native_result == $native and
        $tuple.applied_result == $result and
        $scope.application == (if $result then "permit" else "withhold" end) and
        $read.scope_gate.mode == $mode.mode and
        $read.index == $gate.index and $read.consumed_bit == $consumed and
        $read.scope_gate.eligible_bit == $consumed and
        $gate.branch == branch($consumed; $gate.order) and
        $tuple.supplied == (if $mode.relation then {referent:"opening",relation:$mode.relation,target:$mode.target} else null end)
    then {id:$raw.id, native:$native, applied:$result, consumed:$consumed}
    else error("failed finite witness " + $mode.mode + " " + $raw.id) end;

($cases[0] | INDEX(.id)) as $fixtures |
(.[0] | INDEX(.id)) as $baseline |
length as $arms |
[
    {mode:"opening_tuple"},
    {mode:"opening_eq_1", relation:"exactly", target:1},
    {mode:"opening_eq_2", relation:"exactly", target:2},
    {mode:"opening_eq_3", relation:"exactly", target:3},
    {mode:"opening_ge_1", relation:"at_least", target:1},
    {mode:"opening_ge_2", relation:"at_least", target:2},
    {mode:"opening_ge_3", relation:"at_least", target:3}
] as $modes |
if $arms != 8 or ($baseline | length) != 12 then error("finite arms or case count") else
    . as $outputs |
    [range(0; $modes | length) as $i |
        $outputs[$i+1] as $raw |
        $modes[$i] as $mode |
        if ($raw | map(.id) | sort) != ($fixtures | keys) then error("finite identities") else
        {mode:$mode.mode, witnesses:[$raw[] | . as $row | check($row;$mode;$baseline[$row.id];$fixtures[$row.id])]}
        end]
end
