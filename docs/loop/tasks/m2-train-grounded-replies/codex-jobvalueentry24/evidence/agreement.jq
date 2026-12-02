def same_span($v;$g):
  $v.all_words==$g.literal and $v.all_reads==$g.physical and
  [$v.start,$v.end]==$g.span and $v.period.offset==$g.period_offset and
  $v.first_bad_word==$g.first_wrong_token and $v.first_bad_source==$g.first_wrong_source and
  ($v.cleared_at_period and $v.armed_at_period)==$g.released;
def same_site($s;$g): [$s.offset,$s.id,$s.source]==[$g.offset,$g.actual.id,$g.source];
def same($s;$g;$action):
  if $g==null then $s.physical_exact==false and $s.literal_exact==false
  else
    $s.physical_exact==$g.original_address_exact and $s.literal_exact==$g.literal_exact and
    $s.two_copies==$g.home_through_period and
    [$s.wrong.offset,$s.wrong.expected,$s.wrong.got]==
      [$g.first_wrong_token.offset,$g.first_wrong_token.expected.id,$g.first_wrong_token.actual.id] and
    [$s.wrong_copy.offset,$s.wrong_copy.needed,$s.wrong_copy.read]==
      [$g.first_wrong_copy_source.offset,$g.first_wrong_copy_source.expected_source,$g.first_wrong_copy_source.actual_source] and
    (if $action=="stop" then $g.value==null
     else
       ($s.eligible==$g.value.eligible) and same_site($s.entry;$g.value.entry) and same_site($s.second;$g.value.second) and
       (if $s.eligible then same_span($s.spans.job;$g.value.job) and same_span($s.spans.home;$g.value.home)
        else true end) and
       (if $g.value.period!=null then
          (if $g.value.entry.receipt.arm=="job" then $s.spans.job else $s.spans.home end) as $selected |
          same_site($selected.period;$g.value.period) and
          (($g.value.post_period==null) or same_site($selected.after_period;$g.value.post_period))
        else true end)
     end)
  end;
($score[0]|map(select(.reached))|INDEX(.id)) as $grades |
if (map(.id)|sort)!=($grades|keys) then error("row IDs disagree") else . end |
reduce .[] as $x ({arm:$arm,planned:($score[0]|length),agreed:0};
  $grades[$x.id].arms[$arm] as $g |
  if $x.retries==$g.retries and $x.steps==$g.steps and
     all(["first","returned"][]; . as $at|same($x[$at];$g[$at];$x.action))
    then .agreed+=1 else error("physical or token disagreement on "+$arm+" "+$x.id) end)
