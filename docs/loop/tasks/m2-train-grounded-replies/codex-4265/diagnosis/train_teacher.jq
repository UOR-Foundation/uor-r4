def absent: 4294967295;

def action:
  . as $turn |
  (range(0; ($turn.units | length)) as $unit_index |
     $turn.units[$unit_index] as $unit |
     ($unit.opener[] | [1, ., 0, ., absent, absent]),
     [2] + $turn.prompt_ids[($unit.source - 2):$unit.source] +
              [$unit.body[0], $unit.source, $unit.period]),
  [3, 0, 0, 1, absent, absent];

def teacher_decisions:
  . as $turn | [action] | to_entries[] |
  .key as $i | .value as $action |
  {teacher: $turn, action: $action, offset: $i,
   phase: (if $i < $turn.horizon * 4 then ($i / 4 | floor) else $turn.horizon end),
   opening: ($i == 0), third: ($i == 12), source: ($i % 4 == 3 and $action[0] == 2)};

if $mode == "tape" then
  teacher_decisions | .teacher as $t |
  ([$t.frame.user_start, $t.frame.user_end, $t.frame.period] +
   $t.frame.other_sentence_ends + [1] + .action + $t.prompt_ids) | @tsv
else
  [inputs] as $turns |
  ([$turns[] | teacher_decisions] | to_entries) as $metadata |
  ([$cases[] | select(.kind == "case")] | to_entries) as $observations |
  if ($metadata | length) != ($observations | length) then error("unmatched TRAIN observations")
  else
    [$metadata[] | .key as $i | .value as $m | $observations[$i].value as $obs |
      if $obs.action != $m.action[:3] or $obs.completed != $m.phase then error("TRAIN case order/phase mismatch")
      else {instruction: $obs.instruction, phase: $obs.completed, recent: $obs.recent,
            action: $obs.action, opening: $m.opening, third: $m.third, source: $m.source} +
           ($m.teacher | {id, wording, requested_order, horizon, directions, instruction_text: .instruction, pair, role_pair})
      end]
  end
end
