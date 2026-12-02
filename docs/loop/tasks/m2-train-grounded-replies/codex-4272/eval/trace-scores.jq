def require($ok; $why): if $ok then . else error($why) end;

def ordinal($id; $reference; $mapping):
  $mapping[$id] as $ord |
  require($ord!=null and $ord.fold==$reference.family_id and
    $ord.placement==$reference.placement; "ordinary ID missing from fit row ledger: "+$id) |
  $ord;

def score($scores; $ord; $head):
  $scores["\($ord.row)/\($head)"] as $item |
  require($item!=null and $item.fold==$ord.fold; "missing or cross-fold native score") |
  $item;

def match_score($observed; $slot; $device; $head):
  (if $device.d0==$device.d1 then null
   elif $device.d0<$device.d1 then {target:$device.target,distance:$device.d0,slot:$device.s0}
   else {target:$device.target,distance:$device.d1,slot:$device.s1}
   end) as $expected |
  (if $observed==null then null else ($observed|{target,distance}) end) as $seen |
  {head:$head,expected:$expected, observed:$seen, observed_slot:$slot,
   matched:($seen==($expected|if .==null then null else del(.slot) end) and
      (if $head<2 then $slot==$expected.slot else true end))};

def physical_role($row; $ref):
  $row.routing.verified_first_copy as $source |
  (($row.earlier.prompt|length)+($row.earlier.ids|length)) as $history_size |
  (first($ref.fact_spans[] |
   select($source.source==$history_size+.source_start and $source.period==$history_size+.source_period)) // null) |
  .role;

INDEX($reference[0][];.id) as $refs |
(INDEX($ledger[];.id)) as $mapping |
(INDEX($device[];"\(.row)/\(.head)")) as $scores |
require(($refs|length)==($grade[0]|length) and ($mapping|length)==($ledger|length) and
  ($scores|length)==($device|length); "missing or duplicate mapped IDs or scores") |
[$grade[0][] | . as $row | $refs[$row.id] as $ref |
  ordinal($row.id;$ref;$mapping) as $ord |
  [range(0;4) | score($scores;$ord;.)] as $all |
  {id:$row.id, fold:$ord.fold, row:$ord.row, placement:$ord.placement, reached:$row.reached,
   no_eligible_declarations:$row.admission.no_eligible_declarations,
   actual_release_reached:$row.routing.release_reached,
   checks:(
     if $row.reached|not then []
     else
       [$row.routing | match_score(.admission;.admission_slot;$all[0];0)] +
       (if $row.routing.admitted and ($row.admission.no_eligible_declarations|not) then
         [$row.routing | match_score(.opening;.opening_slot;$all[1];1)] else [] end) +
       (if $row.routing.release_reached then
         (physical_role($row;$ref) |
          if .=="home" then 2 elif .=="job" then 3
          else error("release without a verified original declaration: "+$row.id) end) as $head |
          [match_score($row.routing.released;null;$all[$head];$head)] else [] end)
     end)}
] as $rows |
{enrolled:($rows|length), unreached:([$rows[]|select(.reached|not)]|length),
 checked:([$rows[].checks[]]|length),
 matched:([$rows[].checks[]|select(.matched)]|length),
 by_head:([$rows[].checks[]]|group_by(.head)|map(
    {head:.[0].head, checked:length, matched:([.[]|select(.matched)]|length)})),
 mismatches:[$rows[] | . as $row | .checks[] | select(.matched|not) |
    {id:$row.id,fold:$row.fold,row:$row.row,placement:$row.placement,check:.}],
 rows:$rows}
