def from_raw($t): [$t.offset,$t.id,$t.source];
def from_grade($t): [$t.offset,$t.actual.id,$t.actual_source];
def same_stage($plain;$graded;$action):
  if $graded==null then ($plain.exact==false and $plain.literal_exact==false)
  else $plain.exact==$graded.original_address_exact and $plain.literal_exact==$graded.literal_exact and
    $plain.two_copies==$graded.home_through_period and $plain.full_third_copy==$graded.third_through_period and
    [$plain.wrong.offset,$plain.wrong.expected,$plain.wrong.got]==
      [$graded.first_wrong_token.offset,$graded.first_wrong_token.expected.id,$graded.first_wrong_token.actual.id] and
    [$plain.wrong_copy.offset,$plain.wrong_copy.needed,$plain.wrong_copy.read]==
      [$graded.first_wrong_copy_source.offset,$graded.first_wrong_copy_source.expected_source,$graded.first_wrong_copy_source.actual_source] and
    (if $action=="job" and $plain.two_copies then $graded.third as $g |
      from_raw($plain.your)==from_grade($g.opener) and from_raw($plain.job)==from_grade($g.successor) and
      from_raw($plain.is)==from_grade($g.connector) and from_raw($plain.value)==from_grade($g.first_original_value) and
      $plain.fixed_opener==$g.opener.authentic_address and
      $plain.job_from_assistant==($plain.fixed_opener and $g.successor.authentic_address) and
      $plain.job_from_rival==($plain.fixed_opener and $g.successor.rival_address) and
      $plain.is_token==($plain.job_token and $g.connector.native_is) and
      ($plain.exact and $plain.fixed_opener and $plain.job_from_assistant)==$graded.authenticated_full_exact
     else true end)
  end;
($score[0]|map(select(.reached))|INDEX(.id)) as $r |
if (map(.id)|sort)!=($r|keys) then error("mismatched row IDs in independent grades") else . end |
reduce .[] as $p ({arm:$arm,planned:($score[0]|length),agreement:0};
  $r[$p.id].arms[$arm] as $g |
  if $p.steps==$g.steps and $p.retries==$g.retries and
     all(["first","returned"][]; . as $stage|same_stage($p[$stage];$g[$stage];$p.action)) then .agreement+=1
  else error("independent address, stage, or reply discrepancy "+$arm+" "+$p.id) end)
