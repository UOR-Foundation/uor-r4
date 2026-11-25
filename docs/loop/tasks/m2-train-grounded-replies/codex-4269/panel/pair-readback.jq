def require($ok; $why): if $ok then . else error($why) end;
def count_where($rows; test): [$rows[] | select(test)] | length;
def first_wrong_origin($attempt):
  first($attempt.units[]? | .role as $role |
    .source_entries[] | select(.physical!=true) |
    {role:$role,offset,expected_token,actual_token:.read.token,
     expected_source,actual_source:.read.source,
     same_token_wrong_source:(.read.token==.expected_token and .read.source!=null)}) // null;
def attempt($row; $name):
  $row[$name] as $attempt |
  {exact:($attempt.exact==true),exact_authenticated:($attempt.exact_authenticated==true),
   first_wrong_token:($attempt.first_error // $row.unreached_error),
   first_wrong_origin:first_wrong_origin($attempt),
   reply_ids:$attempt.ids,stop:$attempt.stop,
   first_role:$attempt.actual_first_role,
   first_role_authenticated:($attempt.units[0].opening_exact==true and
                              $attempt.units[0].cursor_through_period==true),
   third_period_authenticated:($attempt.decision.verified_period==true),
   ending:$attempt.decision.chose,
   ending_reader_reached:($name=="first" and $row.routing.release_reached==true),
   ending_reader_matched:($name=="first" and $row.routing.released!=null)};
def expected_ending_target($row):
  if $row.expected_first_role=="home" or $row.expected_first_role=="job" then
    (if $row.expected_first_role=="home" then 0 else 2 end) +
    (if $row.completion=="stop" then 0 else 1 end)
  else null end;
def first_original_release($row):
  $row.routing.release_reached==true and
  $row.first.decision.verified_period==true and
  $row.routing.verified_first_copy.source==$row.first.units[0].source;
def strict_ending($row):
  expected_ending_target($row) as $target |
  $target!=null and first_original_release($row) and
  $row.routing.released.target==$target and
  $row.first.ids[$row.first.decision.at]==$row.target[$row.first.decision.at] and
  $row.first.decision.chose==$row.completion and
  (if $row.completion=="stop" then
     $row.first.stop=="eos" and ($row.first.ids|length)==($row.first.decision.at+1)
   else $row.first.units[3].cursor_through_period==true or
        ($row.first.units[3].source_entries[0].physical==true and
         $row.first.units[3].source_entries[0].cursor==true)
   end);
def returned_payload($row):
  if $row==null then null else
    {earlier:($row.earlier|{prompt,ids,stop,text}),reached:$row.reached,
     prompt:$row.prompt,ids:$row.returned.ids,stop:$row.returned.stop,text:$row.visible_text}
  end;
def stock_payload_equal($row; $stock):
  if $stock==null then null else returned_payload($row)==returned_payload($stock) end;
def case_evidence($row; $stock):

  {id:$row.id,kind:$row.kind,reached:$row.reached,admission:$row.admission,
   opening_match:$row.routing.opening,ending_match:$row.routing.released,
   expected_ending_target:expected_ending_target($row),
   first_original_release:first_original_release($row),strict_first_ending:strict_ending($row),
   returned_payload_matches_stock:stock_payload_equal($row;$stock),
   stock_identical_defer:($row.reached and $row.expected_admission=="defer" and
      $row.admission.took_over==false and stock_payload_equal($row;$stock)==true),
   explicit_zero_token_defer:($row.admission.explicit_zero_token_defer==true),
   tied_zero_token_deferral:($row.admission.event=="policy_no_match" and
      $row.admission.pre_output_deferral==true),
   window_entry:$row.routing.window_entry,ending_locator:$row.routing.ending_locator,
   admission_slot:$row.routing.admission_slot,opening_slot:$row.routing.opening_slot,
   first:attempt($row;"first"),returned:attempt($row;"returned")};
def expected($row; $axis):
  if $axis=="admission" then $row.expected_admission
  elif $axis=="role" then $row.expected_first_role
  else $row.completion end;
def observed($row; $axis):
  if $axis=="admission" then
    if $row.admission.explicit_zero_token_defer then "defer"
    elif $row.admission.took_over then "take"
    else null end
  elif $axis=="role" then $row.returned.actual_first_role
  elif $row.returned.decision.verified_period==true then $row.returned.decision.chose
  else null end;
def direction($rows; $axis):
  [$rows[] | expected(.;$axis)] as $want |
  [$rows[] | observed(.;$axis)] as $got |
  if any($rows[]; .reached!=true) then "unreached"
  elif $axis=="ending" and any($rows[]; .returned.decision.verified_period!=true)
    then "no_common_authenticated_release"
  elif $want==$got then "correct_flip"
  elif $want==($got|reverse) then "reversed_flip"
  elif $got[0]==$got[1] and $got[0]!=null then "same_choice"
  elif ([$got[] | select(.!=null and .!="other" and .!="no_read")]|length)<2 then "missing_choice"
  else "other_flip" end;
def pair_result($rows; $axis):
  {direction:direction($rows;$axis),
   expected:[$rows[]|expected(.;$axis)],observed:[$rows[]|observed(.;$axis)],
   both_reached:all($rows[];.reached),
   both_exact_through_eos:all($rows[];.returned.exact==true),
   both_exact_authenticated:all($rows[];.returned.exact_authenticated==true),
   both_original_first_cursors:all($rows[];.returned.units[0].cursor_through_period==true),
   both_authenticated_release:all($rows[];.returned.decision.verified_period==true),
   both_actual_ending_dispatch:all($rows[];.routing.release_reached==true),
   both_first_original_release:all($rows[];first_original_release(.)),
   both_ending_matches:all($rows[];.routing.released!=null and first_original_release(.)),
   both_first_strict_ending:all($rows[];strict_ending(.))};
def pairs($rows; $arm_b; $key; $axis):
  [$rows[] | select(.[$key]!=null)] | group_by(.[$key]) |
  map(. as $pair |
    require(length==2; "expected two rows for "+.[0][$key]) |
    [$pair[] | $arm_b[.id]] as $other |
    {id:$pair[0][$key],axis:$axis,rows:[$pair[].id],
     subtype:(if $axis=="admission" then first($pair[] | select(.expected_admission=="defer") | .kind) else null end),
     a:pair_result($pair;$axis),b:pair_result($other;$axis)});
def tally($rows; $arm):
  {directions:($rows|group_by(.[$arm].direction)|
                map({direction:.[0][$arm].direction,pairs:length})),
   both_reached:count_where($rows;.[$arm].both_reached),
   strict_role_flips:count_where($rows;.axis=="role" and .[$arm].direction=="correct_flip" and
                                      .[$arm].both_original_first_cursors),
   both_authenticated_release:count_where($rows;.[$arm].both_authenticated_release),
   both_actual_ending_dispatch:count_where($rows;.[$arm].both_actual_ending_dispatch),
   both_first_original_release:count_where($rows;.[$arm].both_first_original_release),
   both_ending_matches:count_where($rows;.[$arm].both_ending_matches),
   strict_ending_flips:count_where($rows;.axis=="ending" and .[$arm].both_first_strict_ending),
   returned_authenticated_ending_flips:count_where($rows;.axis=="ending" and
       .[$arm].direction=="correct_flip"),
   both_exact_through_eos:count_where($rows;.[$arm].both_exact_through_eos),
   both_exact_authenticated:count_where($rows;.[$arm].both_exact_authenticated)};
def expected_case($row):
  [$row.id,$row.kind,$row.target,$row.admission_pair,$row.role_pair,$row.pair,
   $row.expected_admission,$row.expected_first_role,$row.completion];

$a[0] as $a_rows |
INDEX($b[0][];.id) as $b_index |
INDEX($stock[0][]?;.id) as $stock_index |
require(($a_rows|length)==($b[0]|length) and ($a_rows|length)==($b_index|length) and
        ($a_rows|unique_by(.id)|length)==($a_rows|length) and
        all($a_rows[]; expected_case(.)==expected_case($b_index[.id]));
        "arms have different or missing enrolled comparisons") |
require(($stock_index|length)==0 or (($stock_index|length)==($a_rows|length) and
        all($a_rows[]; expected_case(.)==expected_case($stock_index[.id])));
        "stock baseline has different or missing enrolled comparisons") |
(pairs($a_rows;$b_index;"admission_pair";"admission")+
 pairs($a_rows;$b_index;"role_pair";"role")+
 pairs($a_rows;$b_index;"pair";"ending")) as $pairs |
[$a_rows[] | . as $row | $stock_index[$row.id] as $baseline |
 {id,cohort,expected_admission,expected_first_role,completion,
  a:case_evidence($row;$baseline),b:case_evidence($b_index[$row.id];$baseline)}] as $cases |
{enrolled:($a_rows|length),arm_a:$arm_a,arm_b:$arm_b,stock_matched:(($stock_index|length)>0),
 all_members: (["a","b"] | map(. as $arm |
  {arm:$arm,issued:($cases|length),reached:count_where($cases;.[$arm].reached),
   dispatched:count_where($cases;.[$arm].first.ending_reader_reached),
   original_releases:count_where($cases;.[$arm].first_original_release),
   strict_first_endings:count_where($cases;.[$arm].strict_first_ending),
   returned_exact:count_where($cases;.[$arm].returned.exact),
   stock_identical_defers:count_where($cases;.[$arm].stock_identical_defer),
   explicit_zero_token_defers:count_where($cases;.expected_admission=="defer" and .[$arm].explicit_zero_token_defer),
   nonmatched_zero_token_defers:count_where($cases;.expected_admission=="defer" and .[$arm].tied_zero_token_deferral)})),

 paired_summary:($pairs|group_by([.axis,.subtype])|map(. as $rows |
  {axis:.[0].axis,subtype:.[0].subtype,issued:length,a:tally($rows;"a"),b:tally($rows;"b"),
   correct_flip_gains:count_where($rows;.a.direction!="correct_flip" and .b.direction=="correct_flip"),
   correct_flip_losses:count_where($rows;.a.direction=="correct_flip" and .b.direction!="correct_flip"),
   common_authenticated_release:count_where($rows;.a.both_authenticated_release and .b.both_authenticated_release)})),
 pairs:$pairs,rows:$cases}
