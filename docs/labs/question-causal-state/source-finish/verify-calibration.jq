def require($ok; $why):
    if $ok then . else error($why) end;

def source_ok($prompt; $steps; $sentence):
    $sentence.physical as $physical
    | $sentence.emitted_start + 3 as $start
    | $steps[$start:$sentence.emitted_end] as $body
    | ($physical.role == $sentence.role)
      and ($physical.period_source == $physical.first_source + ($body | length) - 1)
      and ($body[-1].emitted == 16)
      and all(range(0; $body | length);
          . as $offset
          | ($body[$offset].source == $physical.first_source + $offset)
            and ($body[$offset].emitted == $prompt[$physical.first_source + $offset]));

. as $actual
| $frozen[0] as $prior
| require(($actual | length) == 256 and ($actual | length) == ($prior | length); "row count")
| [range(0; $actual | length) as $row
   | $actual[$row] as $current
   | $prior[$row] as $before
   | require($current.id == $before.id
       and $current.prompt == $before.prompt
       and $current.baseline.form_route == $before.baseline.form_route;
       "input identity or form route changed")
   | $current.baseline.passes[0] as $pass
   | $before.baseline.passes[0] as $baseline
   | $pass.source_finish as $trace
   | $trace.restore_index as $boundary
   | require($trace.policy == $mode
       and $pass.instruction_carry == $baseline.instruction_carry
       and $pass.third_period.placements == $baseline.third_period.placements
       and $pass.steps[:$boundary] == $baseline.steps[:$boundary];
       "frozen prefix, carry or two physical rows changed on \($current.id)")
   | require(all($trace.inventory[] | select(.physical != null);
       source_ok($current.prompt; $pass.steps; .)); "invalid source receipt on \($current.id)")
   | require(if $trace.operator_only == null then true else
       $trace.operator_only.reversed_slots == ($trace.operator_only.native_slots | reverse)
       end; "operator-only slot permutation changed physical addresses")
   | {status: $trace.status, plan: $trace.plan.order, release: ($trace.release != null),
      deferred: ($trace.finish_consumed_at != null)}]
| {mode: $mode, rows: length,
   statuses: (group_by(.status) | map({key: .[0].status, value: length}) | from_entries),
   plans: (group_by(.plan) | map({key: (.[0].plan // "unrecognized"), value: length}) | from_entries),
   physical_copy_releases: (map(select(.release)) | length),
   explicit_finish_consumed: (map(select(.deferred)) | length)}
