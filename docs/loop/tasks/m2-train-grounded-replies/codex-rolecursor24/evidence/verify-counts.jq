def error_ids:
  if . == null then null else {offset,expected,actual} end;

def same_attempt($grade; $audit):
  ($grade.exact == $audit.exact and $grade.steps == $audit.steps
   and ($grade.first_wrong|error_ids) == $audit.first
   and (if ($grade.units|length) == 0 then $audit.source == null else
     $grade.units[0] as $unit | $audit.source as $src |
     $unit.expected_addresses == [$src.original,$src.period]
     and $unit.opener_correct == $src.opener
     and ($unit.entry == "exact") == $src.correct_entry
     and $unit.through_period == $src.physical
     and [$unit.reads[].address] == $src.addresses end));

# One audit input per arm. The separate reader derives the first source address
# by locating the value on the actual user tape, without the reference offset.
($audit[0]|INDEX(.id)) as $by_id |
if (map(.id)|sort) != ($by_id|keys|sort) then error("audit IDs differ") else . end |
map(. as $case | .[$arm] as $grade | $by_id[.id] as $a |
    if $a.reached == $grade.reached and $a.retry == $grade.retry
       and $a.exact == $grade.returned.exact and $a.stop == $grade.returned.stop
       and same_attempt($grade.first;$a.initial) and same_attempt($grade.returned;$a.returned)
       and $grade.earlier_reply == $a.first_history and $case.expected == $a.expected
    then .id else error("independent count mismatch for " + $case.id + " in " + $arm) end) |
{arm:$arm,matching:length}
