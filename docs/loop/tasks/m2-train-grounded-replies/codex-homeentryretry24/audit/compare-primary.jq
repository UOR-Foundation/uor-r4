def error_key: if . == null then null else {offset,expected,actual,reason} end;
def same_attempt($raw; $graded):
  $raw.ids == $graded.ids and $raw.steps == $graded.steps
  and $raw.exact == $graded.exact and $raw.stop == $graded.stop
  and ($raw.first_wrong|error_key) == ($graded.first_wrong|error_key)
  and (if $raw.stop == "unreached" then true else
    ($raw.units|length) == ($graded.units|length) and all(range(0; $raw.units|length); . as $i |
     $raw.units[$i] as $u | $graded.units[$i] as $v |
     $u.role == $v.role and [$u.expected_source,$u.expected_period] == $v.expected_addresses
     and $u.prefix == $v.prefix_exact_through_opener and $u.entry_from_source == $v.physical_exact_entry
     and $u.through_period == $v.physical_through_period and $u.named_through_period == $v.through_period
     and $u.equal_id_wrong_address == $v.physical_equal_id_wrong_source
     and $u.used_rival == $v.physical_equal_id_rival
     and [$u.reads[] | select(.id != null) | .source] == [$v.reads[].physical_address]
     and [$u.reads[] | select(.id != null) | .named_source] == [$v.reads[].address]) end);

($primary[0]|INDEX(.id)) as $rows |
if (.cases|map(.id)|sort) != ($rows|keys|sort) then error("different graded case sets") else . end |
[.cases[] | . as $a | $rows[.id].grade as $p |
  if .exit == $p.exit and .reached == $p.reached and .retry == $p.retry and .history == $p.earlier_reply
    and same_attempt(.first;$p.first) and same_attempt(.retained;$p.returned)
  then .id else error("raw versus primary grade mismatch for " + .id) end] |
{matching_cases:length}
