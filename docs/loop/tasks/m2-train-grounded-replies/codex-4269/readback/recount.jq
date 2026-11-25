def require($ok; $why): if $ok then . else error($why) end;
def count($rows; test): [$rows[] | select(test)] | length;
def piece($pieces;$id): if $id==null then null else $pieces[$id|tostring] end;
def mismatch($pieces;$target;$ids):
  first(range(0;([$target,$ids]|map(length)|max)) as $i |
    select($target[$i]!=$ids[$i]) |
    {offset:$i,expected:$target[$i],expected_piece:piece($pieces;$target[$i]),
     actual:$ids[$i],actual_piece:piece($pieces;$ids[$i])}) // null;
def same_id_origin($pieces;$attempt):
  first($attempt.units[]? | .role as $role | .source_entries[] |
    select(.read.token==.expected_token and .read.source!=null and .read.source!=.expected_source) |
    {role:$role,offset,id: .expected_token,piece:piece($pieces;.expected_token),expected_source,actual_source:.read.source}) // null;
def payload($row):
  [$row.earlier.prompt,$row.earlier.ids,$row.earlier.stop,$row.earlier.text,
   $row.reached,$row.prompt,$row.returned.ids,$row.returned.stop,$row.visible_text];
def compact($pieces;$row;$stock;$ref):
  ($row.routing.release_reached==true and $row.first.decision.verified_period==true and
    $row.routing.verified_first_copy.source==$row.first.units[0].source) as $release |
  (if $row.expected_first_role=="home" then 0 elif $row.expected_first_role=="job" then 2 else null end) as $role |
  ($row.first.decision.at) as $at |
  {id:$row.id,kind:$row.kind,admission_pair:$row.admission_pair,role_pair:$row.role_pair,
   horizon_pair:$row.pair,expected_admission:$row.expected_admission,
   expected_role:$row.expected_first_role,expected_ending:$row.completion,
   has_target:($row.target|length>0),reached:$row.reached,action:$row.admission.event,
   take:$row.admission.took_over,explicit:$row.admission.explicit_zero_token_defer,
   abstained:($row.admission.pre_output_deferral and $row.admission.event=="policy_no_match"),
   signed_payload:(payload($row)==payload($stock)),
   signed_fallback:($row.reached and ($row.admission.took_over|not) and payload($row)==payload($stock)),
   text:$row.visible_text,expected_text:$ref.expected_text,prompt:$ref.turns[1],
   first_wrong:(if $row.target!=[] then mismatch($pieces;$row.target;($row.returned.ids//[])) else null end),
   wrong_origin:same_id_origin($pieces;$row.returned),
   exact:($row.target!=[] and $row.returned.stop=="eos" and $row.returned.ids==$row.target),
   exact_original_copy:($row.returned.exact_authenticated==true),
   role:$row.returned.actual_first_role,
   original_first_role:($row.returned.units[0].opening_exact and $row.returned.units[0].cursor_through_period),
   ending:$row.returned.decision.chose,
   returned_release:($row.returned.decision.verified_period==true),
   role_failure:($row.expected_first_role!=null and $row.routing.release_reached!=true and $row.returned.units[0].opening_exact!=true),
   dispatch:($row.routing.release_reached==true), release:$release,
   reader_match:($release and $row.routing.released!=null),
   strict:($release and $role!=null and $at!=null and
     $row.routing.released.target==($role+(if $row.completion=="stop" then 0 else 1 end)) and
     $row.first.ids[$at]==$row.target[$at] and $row.first.decision.chose==$row.completion and
     (if $row.completion=="stop" then $row.first.stop=="eos" and ($row.first.ids|length)==($at+1)
      else $row.first.units[3].source_entries[0].physical==true and
           $row.first.units[3].source_entries[0].cursor==true end))};
def tally($rows):
  {issued:($rows|length),targeted:count($rows;.has_target),reached:count($rows;.reached),
   takes:count($rows;.take),explicit_defers:count($rows;.explicit),
   abstained_defers:count($rows;.abstained),same_signed_payload:count($rows;.signed_payload),
   reached_signed_fallback:count($rows;.signed_fallback),
   exact_through_eos:count($rows;.exact),exact_original_copy:count($rows;.exact_original_copy),
   same_id_wrong_origin:count($rows;.wrong_origin!=null),
   no_dispatch_and_wrong_role:count($rows;.has_target and .role_failure),
   dispatch:count($rows;.dispatch),returned_release:count($rows;.returned_release),original_release:count($rows;.release),
   reader_matches:count($rows;.reader_match),strict_endings:count($rows;.strict)};
def paired($rows;$key):
  [$rows[] | select(.[$key]!=null)] | group_by(.[$key]) |
  map(require(length==2;"nonbinary pair: "+.[0][$key]) | sort_by(.id) |
    {id:.[0][$key],ids:map(.id),kind:(if $key=="admission_pair" then first(.[]|select(.expected_admission=="defer")|.kind) else null end),
     reached:all(.[];.reached),exact:all(.[];.exact),original:all(.[];.exact_original_copy),
     coverage:all(.[];.dispatch),release:all(.[];.release),matched:all(.[];.reader_match),
     direction:(if $key=="admission_pair" then
       all(.[];if .expected_admission=="take" then .take else .explicit end)
       elif $key=="role_pair" then all(.[];.role==.expected_role and .original_first_role)
       else all(.[];.strict) end),
     practical:(if $key=="admission_pair" then
       all(.[];if .expected_admission=="take" then .take else .signed_fallback end)
       elif $key=="role_pair" then all(.[];.role==.expected_role and .reached)
       else all(.[];.returned_release and .ending==.expected_ending) end)});
def groups($rows):
  [ $rows[] | select(.kind!=null) ] | group_by(.kind) | map({
    kind:.[0].kind,issued:length,reached:count(.;.reached),coverage:count(.;.coverage),
    release:count(.;.release),matched:count(.;.matched),direction:count(.;.direction),
    practical:count(.;.practical),both_exact:count(.;.exact),both_original:count(.;.original)});
def keys_by_id: map(.id) | sort;
def pair_tally($pairs):
  {issued:($pairs|length),reached:count($pairs;.reached),coverage:count($pairs;.coverage),
   release:count($pairs;.release),matched:count($pairs;.matched),
   direction:count($pairs;.direction),practical:count($pairs;.practical),
   both_exact:count($pairs;.exact),both_original:count($pairs;.original)};

($refs[0]|keys_by_id) as $ids |
require(($ids|unique)==$ids and ($grades[0]|keys_by_id)==$ids and ($stock[0]|keys_by_id)==$ids;
  "different or duplicate enrolled rows") |
INDEX($refs[0][];.id) as $ref |
INDEX($stock[0][];.id) as $stock_index |
[$tokenizer[0].model.vocab|to_entries[]|{id:(.value|tostring),piece:.key}] +
  [$tokenizer[0].added_tokens[]|{id:(.id|tostring),piece:.content}] |
INDEX(.[];.id) | map_values(.piece) as $pieces |
[$grades[0][] | . as $row |
  require($row.target==$ref[.id].expected and $row.target==$stock_index[.id].target; "changed target") |
  compact($pieces;.;$stock_index[.id];$ref[.id])] as $rows |
{rows:$rows,admission:paired($rows;"admission_pair"),role:paired($rows;"role_pair"),
 horizon:(if $cohort=="held" then paired($rows;"horizon_pair") else [] end)} |
.summary=({arm:$arm,cohort:$cohort,all:tally($rows),
  positives:tally([$rows[]|select(.expected_admission=="take")]),negative_targeted:tally([$rows[]|select(.expected_admission=="defer" and .has_target)]),
  negatives:tally([$rows[]|select(.expected_admission=="defer")]),
  kinds:($rows|group_by([.kind,.expected_admission])|map({kind:.[0].kind,label:.[0].expected_admission,counts:tally(.)})),
  admission:(.admission|groups(.)),role:(.role|pair_tally(.)),horizon:(.horizon|pair_tally(.))})
