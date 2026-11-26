def trace($row): $row.record.turns[1].role_action_trace;
def split_at_third($trace):
  first(range(0;($trace.steps|length)) as $i |
    select($trace.steps[$i].before.completed==2 and $trace.steps[$i].state.completed==3) |
    $i+1) // null;
(INDEX($correct[];.id)) as $by_id |
[$pending[] | . as $row | $by_id[$row.id] as $same |
  trace($same) as $expected | trace($row) as $swapped |
  select($expected.bound_instruction.status=="take") |
  split_at_third($expected) as $split |
  {id:$row.id, pre_release_steps:$split,
   matches:($split!=null and $split==split_at_third($swapped) and
      $expected.bound_instruction.release_reached and $swapped.bound_instruction.release_reached and
      $expected.bound_instruction.initial_route==$swapped.bound_instruction.initial_route and
      $expected.bound_instruction.original_first_copy==$swapped.bound_instruction.original_first_copy and
      $expected.steps[:$split]==$swapped.steps[:$split] and
      $expected.bound_instruction.released_route!=$swapped.bound_instruction.released_route and
      $expected.steps[$split].key.instruction!=$swapped.steps[$split].key.instruction)}] as $pairs |
{compared:($pairs|length), equal_before_third_and_distinct_after:
  ([$pairs[]|select(.matches)]|length), failed:[$pairs[]|select(.matches|not)]}
