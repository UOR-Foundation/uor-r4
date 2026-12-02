def require($condition; $id; $check):
  if $condition then . else error($id + ": " + $check) end;

def inference:
  .baseline.passes[-1].role_handoff.pending_action.reader_inference;

def scope_at($qualifier):
  [.locator.candidates[] |
    select(.span[0] <= $qualifier.token_start and .span[1] >= $qualifier.token_end)] |
  if length == 1 then .[0] else error("qualifier has no unique containing command candidate") end;

def verify($base_row; $case; $coordinates):
  . as $row |
  $row.id as $id |
  ($base_row | inference) as $base_pending |
  ($row | inference) as $pending |
  ($base_pending | scope_at($coordinates.qualifier)) as $base |
  ($pending | scope_at($coordinates.qualifier)) as $candidate |
  $candidate.scope_gate.opening_tuple as $tuple |
  $tuple.unique as $unique |
  $pending.consumption as $gate |
  require($row.prompt == $base_row.prompt and $gate.index == $base_pending.consumption.index and
          $gate.scope_gate.verified_completed == 2;
          $id; "original prompt or physical gate changed") |
  require($row.baseline.steps[:$gate.index] == $base_row.baseline.steps[:$gate.index];
          $id; "raw steps differ before release") |
  require([$row.baseline.steps[:$gate.index][] | select(.source == 18 or .source == 89) | .source]
          == [18,89]; $id; "the two original source periods were not copied") |
  require($pending.bit == $case.signed and $pending.bit == $base_pending.bit and
          $pending.locator.selected_span == $base_pending.locator.selected_span and
          $candidate.scope_gate.structure == $case.shape and
          ($candidate.scope_gate | del(.opening_tuple,.application)) ==
          ($base.scope_gate | del(.opening_tuple,.application));
          $id; "scope admission, ownership or signed action changed") |
  require($tuple.target == $case.target and $tuple.native_result == $case.native and
          $tuple.native_result == $base.scope_gate.opening_tuple.native_result and
          $tuple.target_span == $base.scope_gate.opening_tuple.target_span;
          $id; "native numeral source or baseline comparator changed") |
  require($unique.status == $case.status and
          ($unique.referent_candidates | sort_by(.span.byte_start,.span.byte_end)) == $coordinates.referents and
          ($unique.relation_candidates | sort_by(.span.byte_start,.span.byte_end)) == $coordinates.relations;
          $id; "candidate cardinality, value or exact interval differs") |
  (if $case.status == "bound" or $case.status == "missing_native_target"
   then [$coordinates.referents[0],$coordinates.relations[0]] else [null,null] end) as $selected |
  require([$unique.selected_referent,$unique.selected_relation] == $selected;
          $id; "selected exact pair differs") |
  require($tuple.applied_result == $case.applied and
          $gate.consumed_bit == (if $case.applied == true then $case.signed else null end);
          $id; "applied condition or consumed signed bit differs") |
  {id:$id, structure:$case.shape, signed:$pending.bit, consumed:$gate.consumed_bit,
   native:$tuple.native_result, applied:$tuple.applied_result, unique:$unique};

. as [$baseline,$unique] |
[
  range(0; $baseline | length) as $i |
  $baseline[$i] as $baseline_row |
  ($cases[0][] | select(.id == $baseline_row.id)) as $case |
  ($coordinates[] | select(.id == $baseline_row.id)) as $coordinate |
  $unique[$i] | require(.id == $baseline_row.id; $case.id; "fixture order changed") |
  verify($baseline_row; $case; $coordinate)
] |
if length == ($cases[0] | length) then . else error("missing finite fixture verification") end
