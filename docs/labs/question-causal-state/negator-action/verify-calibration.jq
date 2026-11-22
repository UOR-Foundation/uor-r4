def prefix($pivot): {
    reply: .reply[:$pivot],
    steps: .steps[:$pivot],
    direct_release,
    direct_retry,
    post_job
};

def span_on_tape($tape; $clause):
    $clause.byte_start <= .byte_start and .byte_start < .byte_end and
    .byte_end <= $clause.byte_end and .token_start < .token_end and
    .token_ids == $tape[.token_start:.token_end] and
    (.token_start as $start | $clause.token_offsets | index($start) != null) and
    (.token_end - 1 as $end | $clause.token_offsets | index($end) != null);

def expected($mode):
    if .action == null then .baseline_state
    else
        ($mode == "global-negator" and .negator != null or
         $mode == "bound-negator" and .binding == "directed") as $flip |
        if (.action.kind == "stop") != $flip then "stop" else "home" end
    end;

. as $rows |
[range(0;length) as $i |
    $rows[$i] as $row |
    $frozen[0][$i] as $reference |
    select($row.id == $reference.id and $row.prompt == $reference.prompt) |
    $row.baseline.passes[0] as $c |
    $reference.baseline.passes[0] as $f |
    $c.third_period.state_lookup.index as $pivot |
    $c.instruction_carry.feature as $feature |
    $feature.action_interpretation as $action |
    $c.third_period.instruction_read as $read |
    $c.third_period.placements as $placements |
    (if $action.proposed_state == "home" then $placements[1] else $placements[0] end) as $winner |
    select(
        $pivot != null and $pivot == $f.third_period.state_lookup.index and
        ($c | prefix($pivot)) == ($f | prefix($pivot)) and
        $placements == $f.third_period.placements and
        ($feature | del(.action_interpretation)) == $f.instruction_carry.feature and
        $action.baseline_state == $f.instruction_carry.written_state and
        $action.proposed_state == ($action | expected($mode)) and
        $action.mode == $mode and
        all(
            ($action.action_matches[] | .span,.anchor,(.object | select(. != null))),
            $action.negator_matches[];
            span_on_tape($row.prompt; $feature.clause)
        ) and
        $c.instruction_carry.written_state == $action.proposed_state and
        $c.instruction_carry.consume.state == $action.proposed_state and
        $c.instruction_carry.consume.index == $pivot and
        $read.state == $action.proposed_state and
        $read.scan_across and
        $read.winner.installed_row and
        $read.winner.form == $winner.form and $read.winner.entry == $winner.entry and
        $read.winner.history == $winner.history and $read.winner.tail == $winner.tail and
        $read.winner.token == $c.reply[$pivot] and
        ($c.third_period.state_lookup.rows | length == 2) and
        all($c.third_period.state_lookup.rows[]; .present and .tier == "own" and
            (.entries | length == 1 and .[0].status == "qualified" and .[0].right == 2 and .[0].wrong == 0))
    ) | {
        binding:$action.binding,
        state:$action.proposed_state,
        changed:($action.proposed_state != $action.baseline_state)
    }
] | select(length == ($rows | length)) |
{rows:length, changed:([.[] | select(.changed)] | length),
 bindings:(group_by(.binding) | map({binding:.[0].binding,count:length})),
 states:(group_by(.state) | map({state:.[0].state,count:length}))}
