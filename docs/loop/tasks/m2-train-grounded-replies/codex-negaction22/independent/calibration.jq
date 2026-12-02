include "locator";
include "bank";
include "action-oracle";
def assert($ok;$why): if $ok then . else error($why) end;
assert(length>0 and (map(.id)|unique|length)==length;"historical row census") |
map(. as $row|
  [$row.baseline.passes[]|
    .instruction_carry.feature as $feature |
    $feature.clause.current_user_start as $start |
    $feature.clause.current_user_end as $end |
    [$row.prompt[$start:$end][]|$pieces[0][.]] as $chunks |
    locate($chunks;$start;$end) as $location |
    votes($row.prompt;$location.token_offsets;$keys[0]) as $votes |
    expected_interpretation($arm;$votes.state;$location;$row.prompt;$chunks;$start) as $expected |
    assert($feature.clause==$location and $feature.action_interpretation==$expected;
      "historical treatment/address replay "+$arm+" "+$row.id) |
    {binding:$expected.binding,disposition:$expected.disposition}]) |
{rows:length, passes:(flatten|group_by([.binding,.disposition])|
  map({binding:.[0].binding,disposition:.[0].disposition,rows:length}))}
