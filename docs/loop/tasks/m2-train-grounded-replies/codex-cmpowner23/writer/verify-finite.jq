def require($test; $id; $what):
  if $test then . else error($id + ": " + $what) end;

def inference:
  .baseline.passes[-1].role_handoff.pending_action.reader_inference;

def span_text($row; $span; $pieces):
  [
    range($span.token_start; $span.token_end) as $i |
    $pieces[$row.prompt[$i]] as $piece |
    $piece[
       (if $i == $span.token_start then $span.byte_first_in_token else 0 end):
       (if $i == $span.token_end - 1 then $span.byte_end_in_last_token else ($piece|length) end)
    ][]
  ] | implode;

def checked($baseline; $case; $address; $arm; $pieces):
  . as $row |
  ($case.id + "/" + $arm) as $id |
  ($arm == "owner" or $arm == "both" or $arm == "owner_wrong") as $owner |
  ($arm == "supply" or $arm == "both" or $arm == "wrong" or $arm == "owner_wrong") as $addressed |
  ($arm == "supply" or $arm == "both") as $correct |
  ((($case.internal_no | not) or $owner) and ($case.genuine_negation | not)) as $accepted |
  (if $case.comparison == "exactly" then 2 == $case.target else 2 >= $case.target end) as $truth |
  (if $accepted and $case.wording == "familiar" then $truth else null end) as $native |
  (if $accepted and ($correct or $case.wording == "familiar") then $truth else null end) as $applied |
  ($row | inference) as $inference |
  ($inference.consumption) as $gate |
  ($inference.locator.candidates | [
     .[] | select(.span[0] <= $address.referent.start and .span[1] >= $address.referent.end)
   ] | if length == 1 then .[0].scope_gate else error($id + ": missing containing candidate") end) as $scope |
  $scope.opening_tuple as $tuple |
  require($row.prompt == $baseline.prompt and $gate.index == ($baseline | inference).consumption.index
      and $gate.scope_gate.verified_completed == 2;
      $id; "prompt or physical gate differs") |
  require([$row.baseline.steps[:$gate.index][] | .raw] == [$baseline.baseline.steps[:$gate.index][] | .raw];
      $id; "raw trajectory differs before the gate") |
  require([$row.baseline.steps[:$gate.index][] |
        select(.source == 18 or .source == 89) | .source] == [18,89];
      $id; "the two original period sources were not copied") |
  require($scope.structure == (if $accepted then $case.shape else "ambiguous" end);
      $id; "unexpected scope acceptance") |
  require($inference.bit == (if $accepted then $case.signed else null end);
      $id; "wrong signed action") |
  require($tuple.native_result == $native and $tuple.applied_result == $applied
       and $tuple.target == (if $accepted then $case.target else null end);
      $id; "wrong count, native result, or applied result") |
  require($gate.consumed_bit == (if $applied == true then $case.signed else null end);
      $id; "wrong bit consumed") |
  require(if $accepted and $case.internal_no then
    span_text($row; $scope.comparison_negator_owner; $pieces) == $case.relation and
    $scope.comparison_negator_owner.token_start == $address.relation.start and
    $scope.comparison_negator_owner.token_end == $address.relation.end
    else $scope.comparison_negator_owner == null end;
    $id; "wrong lexical ownership span") |
  require(if $accepted and $addressed then
       if $correct then
         $tuple.addressed.status == "bound" and
         span_text($row; $tuple.addressed.referent_span; $pieces) == $case.referent and
         span_text($row; $tuple.addressed.relation_span; $pieces) == $case.relation and
         $tuple.addressed.relation == $case.comparison
       else $tuple.addressed.status == "invalid_span"
       end
    else $tuple.addressed == null end;
    $id; "wrong addressed receipt") |
  {id:$case.id, arm:$arm, structure:$scope.structure, signed:$inference.bit,
     native:$tuple.native_result, applied:$tuple.applied_result, consumed:$gate.consumed_bit};

. as $streams |
["baseline", "owner", "supply", "both", "wrong", "owner_wrong"] as $arms |
[
  range(0; $streams[0] | length) as $i |
  $streams[0][$i] as $baseline |
  ($cases[0][] | select(.id == $baseline.id)) as $case |
  ($correct[] | select(.id == $baseline.id)) as $address |
  range(0; $arms | length) as $arm |
  $streams[$arm][$i] |
  require(.id == $baseline.id; $case.id; "row order differs") |
  checked($baseline; $case; $address; $arms[$arm]; $pieces[0])
]
