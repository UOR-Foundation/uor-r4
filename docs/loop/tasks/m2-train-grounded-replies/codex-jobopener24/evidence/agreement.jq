def observe($p): [$p.offset,$p.id,$p.address];
def registered($p): [$p.offset,$p.actual.id,$p.actual_source];
def agree($stage;$b;$t;$g;$action):
  $b[$stage] as $s | $t[$stage] as $path | $g[$stage] as $score |
  if $score==null then ($s.exact==false and $path.literal_exact==false) else
    $s.exact==$score.original_address_exact and $path.literal_exact==$score.literal_exact and
    $s.two_copies==$score.home_through_period and $s.third_copy==$score.third_through_period and
    [$s.wrong.offset,$s.wrong.expected,$s.wrong.got]==
      [$score.first_wrong_token.offset,$score.first_wrong_token.expected.id,$score.first_wrong_token.actual.id] and
    [$s.first_physical_miss.offset,$s.first_physical_miss.needed,$s.first_physical_miss.read]==
      [$score.first_wrong_copy_source.offset,$score.first_wrong_copy_source.expected_source,$score.first_wrong_copy_source.actual_source] and
    (if $action=="job" and $s.two_copies then
      observe($path.your)==registered($score.third.opener) and observe($path.job)==registered($score.third.successor) and
      observe($path.is)==registered($score.third.connector) and
      observe($path.value)==registered($score.third.first_original_value) and
      $path.authentic_open==$score.third.opener.authentic_address and
      $path.wrong_open==$score.third.opener.decoy_address and
      ($s.exact and $path.authentic_open and $path.assistant_job_successor)==$score.authenticated_full_exact
     else true end)
  end;
($scores[0]|map(select(.reached))|INDEX(.id)) as $g | ($trace[0].rows|INDEX(.id)) as $t |
if ([.rows[].id]|sort)!=($g|keys) or ($g|keys)!=($t|keys) then error("different row sets") else . end |
reduce .rows[] as $row ({arm:$arm,reached:0,planned:($scores[0]|length)};
  $g[$row.id].arms[$arm] as $a |
  if $row.retries==$a.retries and $row.steps==$a.steps and
     all(["first","returned"][]; agree(.;$row;$t[$row.id];$a;$row.action))
  then .reached+=1 else error("independent row/step discrepancy on "+$row.id) end)
