def check($ok; $label): if $ok then . else error($label) end;
def before($pivot): .steps[:$pivot] | map({raw, proposal_raw, incoming_cursor, lookup_cursor, action, attempt_source});
def expected_state($before):
    if $arm == "disabled" then "abstain"
    elif $arm == "carry-stop" then "stop"
    elif $arm == "carry-home" then "home"
    elif $arm == "inverted" and $before == "stop" then "home"
    elif $arm == "inverted" and $before == "home" then "stop"
    else $before end;
def pass($control; $placed):
    . as $pass
    | .instruction_carry as $carry
    | .third_period as $third
    | check($carry != null and $carry.live == null; "missing carry or reset")
    | if $third == null then
        check($carry.reset_unconsumed and $carry.consume == null; "unreached state was consumed")
        | {reached:false, written:$carry.written_state}
      else
        $third.instruction_read as $read
        | $read.winner as $winner
        | $third.state_lookup.index as $pivot
        | ($third.placements | map(.form)) as [$stop,$home]
        | expected_state($carry.written_state) as $expected
        | (if $expected == "home" then [$home,$stop] else [$stop,$home] end) as $order
        | check(($pass | before($pivot)) == ($control | before($pivot)) and
            $pass.steps[$pivot-1].emitted == 16; "prefix or release mismatch")
        | check($carry.consume.index == $pivot and $carry.consume.before == $carry.written_state and
            $carry.consume.state == $expected and ($carry.reset_unconsumed | not); "consume mismatch")
        | check($third.placements == $placed.third_period.placements and
            ($third.placements | length) == 2 and all($third.placements[]; .status == "installed");
            "invalid or changed physical rows")
        | check($read.state == $expected and $read.carrier_order == $order and $read.scan_across and
            ([ $third.state_lookup.rows[] | select(.tier == "own" and .stage == "answer" and .entries[0].status == "qualified") | .form] | index($stop) != null and index($home) != null);
            "both rows were not qualified and visited")
        | check($winner.installed_row and $winner.form == $order[0] and $winner.rank == 0 and
            $winner.token == $third.actual_token and $winner.token == $pass.steps[$pivot].emitted and
            $read.fourth_restore_winner == ($expected == "home"); "unexpected physical winner")
        | {reached:true, written:$carry.written_state, used:$expected}
      end;
. as $candidate
| check(map(.id) == ($control[0] | map(.id)) and map(.id) == ($placed[0] | map(.id)); "controls have different order")
| [range(0;length) as $index
   | $candidate[$index] as $row
   | $control[0][$index].baseline.passes as $c
   | $placed[0][$index].baseline.passes as $p
   | $row.baseline.passes as $passes
   | $passes[0] | pass($c[0]; $p[0])]
| {first_passes:length, reached:map(select(.reached))|length,
   written:(map(.written) | group_by(.) | map({state:.[0],count:length})),
   used:(map(select(.reached) | .used) | group_by(.) | map({state:.[0],count:length}))}
