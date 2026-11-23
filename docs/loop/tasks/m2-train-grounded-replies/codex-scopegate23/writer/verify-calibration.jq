
def no_gate_fields:
    walk(if type == "object" then del(.scope_gate) else . end);
def passes:
    .[] | (.baseline, .control) | .passes[]?;
def pending:
    .role_handoff.pending_action;
def inference:
    pending | .reader_inference;
def selected:
    .locator as $loc | $loc.candidates[] | select(.span == $loc.selected_span);
def prescope:
    walk(if type == "object" then del(.application) else . end);
def prefix:
    if . == null then null else
        [.passes[] | (pending | .opportunity.index) as $index | .steps[:$index]]
    end;
def opening:
    map({id, prompt, baseline:(.baseline | prefix), control:(.control | prefix)});
def binding:
    [passes | pending | .reader_inference | del(.consumption) | prescope];

.[0] as $legacy | .[1] as $native | .[2] as $permit | .[3] as $withhold |
($legacy | length) == 4 and
($native | no_gate_fields) == $legacy and
($permit | no_gate_fields) == $legacy and
($native | opening) == ($withhold | opening) and
($native | binding) == ($permit | binding) and
($native | binding) == ($withhold | binding) and
([$native | passes | inference | selected | .scope_gate.structure] | unique) == ["absent","prefix","suffix"] and
(all($native | passes;
    (pending | .opportunity.index) == (inference | .consumption.index) and
    (inference | .consumption.scope_gate.mode == "native") and
    (inference | .consumption.scope_gate.verified_completed == 2) and
    (inference | .consumption.scope_gate.eligible_bit == .consumption.consumed_bit) and
    (inference | selected | .scope_gate |
        if .structure == "absent" then
            .application == "inherit" and .native_applicability == "not_scoped"
        else
            .application == "permit" and .native_applicability == "applicable" and .required_completed == 2
        end))) and
(all($permit | passes; inference | .consumption.scope_gate.mode == "permit")) and
(all($withhold | passes;
    (pending | .opportunity.index) == (inference | .consumption.index) and
    (inference | .consumption.scope_gate.mode == "withhold") and
    (inference | .consumption.scope_gate.eligible_bit == .consumption.consumed_bit) and
    ((inference | selected) as $candidate |
        if $candidate.scope_gate.structure == "absent" then
            $candidate.scope_gate.application == "inherit" and
            (inference | .consumption.consumed_bit == $candidate.bit)
        else
            $candidate.scope_gate.application == "withhold" and
            (inference | .consumption.consumed_bit == null) and
            (pending | .opportunity.branch == "native_fallback")
        end)))
