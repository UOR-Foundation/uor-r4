def assert_that($condition;$description):
  if $condition then . else error($description + " " + .id) end;
($rivals[0]|INDEX(.id)) as $sources |
($baseline[0]|INDEX(.id)) as $base | ($wrong[0]|INDEX(.id)) as $w |
map(. as $r | $base[$r.id] as $b | $w[$r.id] as $bad | $sources[$r.id] as $ind |
 assert_that($r.prompt==$b.prompt and $r.prompt==$bad.prompt;"prompt differs") |
 assert_that(($bad.baseline.passes|map(.empty_read))==($b.baseline.passes|map(.empty_read));"pass dispositions differ") |
 {id,baseline_retry:$b.baseline.empty_read_retry,handoff_retry:$r.baseline.empty_read_retry, passes:[range(0;$r.baseline.passes|length) as $k |
 $r.baseline.passes[$k] as $good |
 ([$b.baseline.passes[]|select(.empty_read==$good.empty_read)][0]) as $orig |
 ([$bad.baseline.passes[]|select(.empty_read==$good.empty_read)][0]) as $wr |
 $good.home_handoff.event as $e | $wr.home_handoff.event as $f |
 assert_that(($wr|del(.home_handoff))==($orig|del(.home_handoff));"wrong-address changed native behavior") |
 (if $e.status=="latched" then
    assert_that($e.index==$f.index and $good.steps[:$e.index]==$orig.steps[:$e.index] and
      $e.expected_source==$e.winning_copy_source and $e.comparison_source==$e.expected_source and
      $e.realized_source==$e.expected_source and $good.steps[$e.index].source==$e.expected_source and
      $e.token==$r.prompt[$e.expected_source] and $f.token==$e.token and
      $f.winning_copy_source==$e.winning_copy_source and $f.realized_source==null and
      $f.status=="wrong_address" and $f.comparison_source==$f.rival_source and
      $f.rival_source!=null and $f.rival_source!=$f.expected_source and
      $r.prompt[$f.rival_source]==$e.token and $ind.home_source_start==$e.expected_source and
      $ind.selected_control.address==$f.rival_source and ($ind.selected_control.inside_home_span|not) and
      $ind.selected_control.first_disagreement>0;"true/false address controls mismatched")
  else assert_that(($good|del(.home_handoff))==($orig|del(.home_handoff));"non-latched changed native behavior") end) |
  {index:$e.index,latched:($e.status=="latched"),status:$e.status,wrong_status:$f.status,
   source:$e.winning_copy_source,rival:$f.rival_source,token:$e.token,baseline_equal_wrong:true} ]})
