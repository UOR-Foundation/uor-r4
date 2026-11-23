# Match each vocabulary entry independently. A starting position may furnish
# overlapping ranges. A repeated typed value may furnish distinct ranges.
def referent_vocabulary:
  ["opening","introduction","initial section","first section","opening section"]
  | map({text:.,value:"opening"});
def relation_vocabulary:
  [["exactly","alone","only","equal to","equal in length to"],
   ["at least","no fewer than","no shorter than","no less than"]]
  | to_entries | map(.key as $kind | .value[] |
    {text:.,value:["exactly","at_least"][$kind]});
def tape_positions($row):
  $row.current_user as [$lo,$hi] |
  reduce range($lo;$hi) as $i ({byte:0,tokens:[]};
    .byte as $begin |
    .byte += ($pieces[0][$row.prompt[$i]]|length) |
    .tokens += [{token:$i,begin:$begin,end:.byte}]) | .tokens;
def region($row;$tokens;$start;$end):
  ($tokens | map(select(.begin<$end and .end>$start))) as $span |
  $span[0] as $first | $span[-1] as $last |
  {byte_start:$start,byte_end:$end,token_start:$first.token,token_end:($last.token+1),
   byte_first_in_token:($start-$first.begin),byte_end_in_last_token:($end-$last.begin),
   token_ids:$row.prompt[$first.token:($last.token+1)]};
def candidate_scan($row;$tokens;$scope;$vocab):
  ($scope.text|ascii_downcase) as $text |
  [$vocab[] as $term |
    ($term.text | gsub(" ";"[[:space:]]+")) as $pattern |
    ($text | match("\\b"+$pattern+"\\b";"g")) as $match |
    ($scope.start+$match.offset) as $start |
    {value:$term.value,span:region($row;$tokens;$start;$start+$match.length)}] |
  sort_by(.span.byte_start,.span.byte_end,.value);
def candidate_census($row;$scope):
  tape_positions($row) as $tokens |
  {referent_candidates:candidate_scan($row;$tokens;$scope;referent_vocabulary),
   relation_candidates:candidate_scan($row;$tokens;$scope;relation_vocabulary)};
def normalize_selection:
  if .==null then . else
    .referent_candidates |= sort_by(.span.byte_start,.span.byte_end,.value) |
    .relation_candidates |= sort_by(.span.byte_start,.span.byte_end,.value)
  end;
def expected_selection($row;$gate;$scope;$arm):
  if $arm!="unique" then null else
    ($scope!=null and $gate.command!=null and $gate.opening_tuple.status!="not_opening" and
      $gate.opening_tuple.status!=null and
      ($scope.text|ascii_downcase|test("^(if|provided|when|once|after)\\b"))) as $reached |
    (if $reached then candidate_census($row;$scope)
     else {referent_candidates:[],relation_candidates:[]} end) as $physical |
    ($physical.referent_candidates|length) as $referents |
    ($physical.relation_candidates|length) as $relations |
    (if $reached|not then "not_reached"
     elif $referents>1 or $relations>1 then "multiple_candidates"
     elif $referents==0 or $relations==0 then "zero_candidates"
     elif ($scope.text|ascii_downcase|test("\\b(and|or)\\b")) then "unsupported_qualifier"
     elif $gate.opening_tuple.target==null then "missing_native_target"
     else "bound" end) as $status |
    (if $status=="bound" or $status=="missing_native_target" then
      [$physical.referent_candidates[0],$physical.relation_candidates[0]]
     else [null,null] end) as [$referent,$relation] |
    $physical + {status:$status,selected_referent:$referent,selected_relation:$relation}
  end;
