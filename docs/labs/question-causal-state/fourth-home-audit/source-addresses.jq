include "common";

only_document("sealed capture";$dispatch) as $d |
only_document("source spans";$spans) as $h |
only_document("independent reference";$gold) as $g |
INDEX($d.rows[];.id) as $rows | INDEX($h[];.id) as $spans |
require(($g|length)==128 and ($rows|length)==128 and ($spans|length)==128;
  "missing source rows") |
[$g[] as $ref | $rows[$ref.id] as $row | $spans[$ref.id] as $span |
  $row.job_entry_start as $j | $row.home_entry_start as $h |
  ($row.prompt[$h:$span.home_value_end+1]) as $home |
  require($row!=null and $span!=null and
    $row.prompt[$j:$j+($ref.job|length)-3]==$ref.job[3:] and $j<$span.history_tokens and
    $span.home_entry_start==$h and $span.history_tokens<$h and
    ($home==$ref.home[3:] or ($home[0]==201 and $home[1:]==$ref.home[3:])) and
    $home[-1]==16 and ($home[:-1]|index(16))==null;
    "job or current-user home address differs from frozen tokenizer reference \($ref.id)") |
  {id:$ref.id, job:$j,home:$h,home_period:$span.home_value_end,
   home_matches_reference:($home==$ref.home[3:])}] |
{rows:length, addressed_home_directly_matches_reference:([.[]|select(.home_matches_reference)]|length)}
