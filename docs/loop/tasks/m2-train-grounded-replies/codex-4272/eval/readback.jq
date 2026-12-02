def require($ok; $why): if $ok then . else error($why) end;
def count($items; test): [$items[] | select(test)] | length;

def token_piece($vocab; $id):
  if $id==null then null
  else $vocab[$id|tostring] end;
def token_error($target; $lane; $reached; $vocab):
  ($lane.ids // []) as $actual |
  if $target==null then null
  else first(
    range(0; ([$target,$actual] | map(length) | max)) as $index |
    select($target[$index]!=$actual[$index]) |
    {index:($index+1), expected_id:$target[$index], actual_id:$actual[$index],
     expected_piece:token_piece($vocab;$target[$index]),
     actual_piece:token_piece($vocab;$actual[$index]),
     reason:(if $reached|not then "turn_unissued"
       elif $actual[$index]==null then "missing"
       elif $target[$index]==null then "extra"
       elif $actual[$index]==1 then "early_eos"
       elif $target[$index]==1 then "continued_at_eos"
       else "token" end)}
  ) // null end;

def first_wrong_origin($lane):
  first($lane.units[]? | .role as $role |
    .source_entries[] | select(.physical!=true) |
    {index:(.offset+1), role:$role, expected_id:.expected_token, actual_id:.read.token,
     expected_source, actual_source:.read.source,
     same_id_wrong_source:(.read.token==.expected_token and .read.source!=null and
                           .read.source!=.expected_source)}) // null;
def physical_opening($lane; $role):
  $role!=null and $lane.actual_first_role==$role and
  $lane.units[0].opening_exact==true and $lane.units[0].cursor_through_period==true;
def role_code($role):
  if $role=="home" then 0 elif $role=="job" then 2 else null end;
def inherited_release($row; $lane):
  $lane.decision.verified_period==true and
  ($lane.decision.chose=="stop" or physical_opening($lane;$row.expected_first_role));
def selected_release($row):
  role_code($row.expected_first_role) as $opening |
  ($opening + (if $row.completion=="stop" then 0 else 1 end)) as $expected |
  $opening!=null and $row.routing.release_reached==true and
  $row.routing.released.target==$expected and
  $row.routing.verified_first_copy.source==$row.first.units[0].source and
  inherited_release($row;$row.first) and
  ($row.first.ids[$row.first.decision.at]==$row.target[$row.first.decision.at]) and
  (if $row.completion=="stop" then
     $row.first.decision.chose=="stop" and $row.first.stop=="eos" and
     ($row.first.ids|length)==($row.first.decision.at+1)
   else
     $row.first.decision.chose==$row.first.units[3].role and
     $row.first.units[3].opening_exact==true and
     $row.first.units[3].source_entries[0].physical==true and
     $row.first.units[3].source_entries[0].cursor==true
   end);

def literal_payload($row):
  {earlier:($row.earlier|{prompt,ids,stop,text}), reached:$row.reached,
   prompt:$row.prompt, ids:$row.returned.ids, stop:$row.returned.stop, text:$row.visible_text};
def lane($row; $trace; $target; $vocab):
  {ids:$trace.ids, stop:$trace.stop,
   first_wrong:token_error($target;$trace;$row.reached;$vocab),
   first_wrong_origin:first_wrong_origin($trace),
   exact_through_eos:($row.reached and $trace.stop=="eos" and $target!=null and
                      $trace.ids==$target and $target[-1]==1),
   original_source_exact_through_eos:($trace.exact_authenticated==true),
   original_first_role:(if physical_opening($trace;$row.expected_first_role)
                        then $trace.actual_first_role else null end),
   first_role:$trace.actual_first_role, copy_reads:$trace.actual_copy_reads,
   cursor_releases:$trace.actual_cursor_releases,
   expected_opening_source:$trace.units[0].source,
   actual_opening_source:$trace.units[0].source_entries[0].read.source,
   expected_third_period:$trace.units[2].period,
   actual_third_period:$trace.units[2].source_entries[-1].read.source,
   third_period_authenticated:($trace.decision.verified_period==true),
   release_observed:$trace.decision.chose};
def case_result($row; $stock; $vocab):
  (if $row.expected_admission=="defer" then $stock.returned.ids
    else $row.target end) as $target |
  ($row.reached and $stock.reached and literal_payload($row)==literal_payload($stock)) as $same |
  {reached:$row.reached, earlier:$row.earlier, expected_ids:$target, retry:$row.retry,
   expected_reference_available:($target!=null),
   earlier_first_wrong:(if $row.earlier.ids==$stock.earlier.ids then null
      else token_error($stock.earlier.ids;$row.earlier;true;$vocab) end),
   first:lane($row;$row.first;$target;$vocab),
   returned:lane($row;$row.returned;$target;$vocab),
   admission:$row.admission, routing:$row.routing,
   expected_opening_target:role_code($row.expected_first_role),
   signed_stock_payload_equal:$same,
   explicit_stock_defer:($same and $row.admission.explicit_zero_token_defer==true),
   chose_take:($row.admission.matched_target==1 and $row.admission.took_over==true),
   release_selected_and_executed:selected_release($row)};

def same_enrollment($row):
  [$row.id,$row.target,$row.admission_pair,$row.role_pair,$row.pair,$row.expected_admission,
   $row.expected_first_role,$row.completion,$row.family];
def enrolled($rows; $ref):
  ($rows|length)==($ref|length) and ($rows|unique_by(.id)|length)==($ref|length) and
    all($rows[]; .id as $id | any($ref[]; .id==$id));
def arm_pair($members; $arm; $axis):
  ($members | map(.results[$arm])) as $scores |
  {both_reached:all($scores[];.reached),
   both_exact_through_eos:all($scores[];.returned.exact_through_eos),
   both_expected_grounded_replies_authenticated:all($members[];
      .expected_admission!="take" or .results[$arm].returned.original_source_exact_through_eos),
   both_original_first_roles:all($scores[];.returned.original_first_role!=null),
   both_first_original_releases:all($scores[];.first.third_period_authenticated),
   both_returned_original_releases:all($scores[];.returned.third_period_authenticated),
   observed:(if $axis=="admission" then
     [$scores[] | if .chose_take then "take" elif .admission.explicit_zero_token_defer then "defer"
                 elif .admission.event=="policy_no_match" then "tie_or_no_match" else .admission.event end]
     elif $axis=="role" then [$scores[].returned.first_role]
     else [$scores[].returned.release_observed] end),
   strict_flip:(if $axis=="admission" then
     any($members[]; .expected_admission=="take" and .results[$arm].chose_take) and
     any($members[]; .expected_admission=="defer" and .results[$arm].explicit_stock_defer)
     elif $axis=="role" then all($scores[]; .first.original_first_role!=null and
      .returned.original_first_role!=null and .routing.opening.target==.expected_opening_target)
     else all($scores[];.release_selected_and_executed) end),
   served_authentic_role_flip:($axis=="role" and all($scores[];.returned.original_first_role!=null)),
   served_authentic_release_flip:($axis=="release" and all($members[];
     .results[$arm].returned.third_period_authenticated and
     (.results[$arm].returned.release_observed==.completion)))};

def pair_results($rows; $key; $axis; $arms):
  [$rows[] | select(.cohort!="regress" and .[$key]!=null)] | group_by([.family,.placement,.[$key]]) |
  map(. as $pair |
    require(length==2; "incomplete \($axis) pair \($pair[0][$key])") |
    require(([.[] | if $axis=="admission" then .expected_admission
               elif $axis=="role" then .expected_first_role else .completion end] | unique | length)==2;
       "pair has identical targets") |
    {id:$pair[0][$key],axis:$axis,family:$pair[0].family,placement:$pair[0].placement,
     subtype:(if $axis=="admission" then
       $pair[0].wrapper // first($pair[]|select(.expected_admission=="defer")|.kind)
       else null end),
     members:[$pair[].id],
     results:($arms|map(. as $arm|{key:$arm,value:arm_pair($pair;$arm;$axis)})|from_entries)});
def tally_pairs($members; $arms):
  $arms | map(. as $arm | {key:$arm,
    value:{issued:($members|length),
      both_reached:count($members;.results[$arm].both_reached),
      strict_flips:count($members;.results[$arm].strict_flip),
      both_exact_through_eos:count($members;.results[$arm].both_exact_through_eos),
      both_exact_and_grounded_members_authenticated:count($members;
           .results[$arm].both_exact_through_eos and
           .results[$arm].both_expected_grounded_replies_authenticated),
      both_first_original_releases:count($members;.results[$arm].both_first_original_releases),
      both_returned_original_releases:count($members;.results[$arm].both_returned_original_releases),
      served_authentic_role_flips:count($members;.results[$arm].served_authentic_role_flip),
      served_authentic_release_flips:count($members;.results[$arm].served_authentic_release_flip)}}) |
  from_entries;

def tally_rows($members; $arms):
  $arms | map(. as $arm | {key:$arm,
    value:{issued:($members|length), reached:count($members;.results[$arm].reached),
      exact_through_eos:count($members;.results[$arm].returned.exact_through_eos),
      source_exact_through_eos:count($members;.results[$arm].returned.original_source_exact_through_eos),
      first_exact_through_eos:count($members;.results[$arm].first.exact_through_eos),
      retry:count($members;.results[$arm].retry),
      stock_identical:count($members;.results[$arm].signed_stock_payload_equal),
      explicit_stock_defers:count($members;.results[$arm].explicit_stock_defer),
      no_match:count($members;.results[$arm].admission.event=="policy_no_match"),
      unissued:count($members;(.results[$arm].reached|not)),
      error_reasons:($members|map(.results[$arm].returned.first_wrong.reason)|group_by(.)|
        map({reason:.[0], rows:length}))}}) | from_entries;

def objective_effects($members; $baseline):
  {strict_flips_gained:count($members; .results.joint.strict_flip and
     (.results[$baseline].strict_flip|not)),
   strict_flips_lost:count($members; (.results.joint.strict_flip|not) and
      .results[$baseline].strict_flip),
   pair_exact_gained:count($members; .results.joint.both_exact_through_eos and
      (.results[$baseline].both_exact_through_eos|not)),
   pair_exact_lost:count($members; (.results.joint.both_exact_through_eos|not) and
      .results[$baseline].both_exact_through_eos),
   common_original_release:count($members;
      .results.joint.both_first_original_releases and .results[$baseline].both_first_original_releases)};

$reference[0] as $refs |
($arms[0]|keys) as $names |
require(enrolled($stock[0];$refs) and all($names[]; enrolled($arms[0][.];$refs));
  "ordinary arms are missing or duplicate enrolled IDs") |
(INDEX($stock[0][];.id)) as $stock_index |
($arms[0] | map_values(INDEX(.[];.id))) as $index |
($codec[0].model.vocab | to_entries | map({key:(.value|tostring),value:.key}) | from_entries) as $vocab |
[$refs[] | . as $ref | .id as $id | $stock_index[$id] as $base |
 require(all($names[]; same_enrollment($base)==same_enrollment($index[.][$id]));
   "ordinary arms disagree on registered targets") |
 {id,cohort:$base.cohort,family,placement:(.placement_name // .placement),wrapper,kind,admission_pair,role_pair,pair,
  expected_admission:.admission,expected_first_role:.first, completion:(.completion//"stop"),
  remaining, stock:literal_payload($base),
  results:($names|map(. as $arm | {key:$arm,value:case_result($index[$arm][$id];$base;$vocab)})|from_entries)}] as $rows |
(pair_results($rows;"admission_pair";"admission";$names)+
 pair_results($rows;"role_pair";"role";$names)+
 pair_results($rows;"pair";"release";$names)) as $pairs |
{rows:$rows,pairs:$pairs,
 pooled_rows:($rows|group_by(.expected_admission)|map(. as $members |
    {expected_admission:.[0].expected_admission,results:tally_rows($members;$names)})),
 grouped_rows:($rows|group_by([.family,.placement,.expected_admission])|map(. as $members |
    {family:.[0].family,placement:.[0].placement,expected_admission:.[0].expected_admission,
     results:tally_rows($members;$names)})),
 grouped_pairs:($pairs|group_by([.family,.placement,.axis,.subtype])|map(. as $members |
   {family:.[0].family,placement:.[0].placement,axis:.[0].axis,subtype:.[0].subtype,
    results:tally_pairs($members;$names)})),
 pooled_pairs:($pairs|group_by([.axis,.subtype])|map(. as $members |
   {axis:.[0].axis,subtype:.[0].subtype,results:tally_pairs($members;$names),
    joint_vs_independent:(if ($names|index("joint")) and ($names|index("independent"))
      then objective_effects($members;"independent") else null end),
    joint_vs_signed:(if ($names|index("joint")) and ($names|index("signed"))
      then objective_effects($members;"signed") else null end)}))}
