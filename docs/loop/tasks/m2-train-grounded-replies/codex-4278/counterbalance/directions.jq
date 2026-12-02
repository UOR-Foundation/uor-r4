include "factors";

def count($rows; indicator): [$rows[] | select(indicator)] | length;
def attach($refs; $kind):
  INDEX($refs[]; .id) as $references |
  require(length==128 and (map(.id)|unique|length)==128; "expected all 128 unique graded IDs") |
  map(. as $row | $references[$row.id] as $ref |
    require($ref!=null and $row.expected_scope==$ref.admission and $row.role==$ref.requested_role and
      $row.horizon==$ref.requested_horizon; "graded endpoint is outside frozen enrollment") |
    . + factors($ref) + {generation:$kind});

def first_exact:
  .genuine_history and .strict_take and .returned.first_role==.role and
  (.returned.units[0] | .opening_exact and .body_exact and .authenticated);
def boundary_exact:
  .genuine_history and .strict_take and .returned.boundary.verified_third and
  (.returned.boundary.next_read.token==.expected_boundary_token) and
  (if .horizon==3 then
     .returned.boundary.chosen=="stop" and .returned.boundary.next_read.kind==3
   else
     .returned.boundary.chosen=="continue" and .returned.boundary.next_read.kind==1 and
     .returned.boundary.observed_fourth_role==(if .role=="home" then "job" else "home" end)
   end);
def stock_exact: .genuine_history and .zero_output_defer and .stock_returned.payload_equal;
def stock_eos: stock_exact and .stock_returned.exact_through_eos;
def exact_eos: if .expected_scope=="take" then .original_grounded_eos_exact else .original_defer_eos_exact end;
def reversed($axis):
  .genuine_history and .strict_take and
  (if $axis=="role" then .returned.first_role!=null and .returned.first_role!=.role
   else .returned.boundary.verified_third and
      .returned.boundary.chosen==(if .horizon==3 then "continue" else "stop" end) end);
def outcomes($rows):
  {rows:($rows|length),first_source_through_period:count($rows;first_exact),
   correct_verified_boundary:count($rows;boundary_exact),
   explicit_defer:count($rows;.genuine_history and .zero_output_defer),
   stock_eos:count($rows;stock_eos),
   stock_capped_match:count($rows;stock_exact and .stock_returned.stop=="max_tokens"),
   false_take:count($rows;.expected_scope=="defer" and .observed_scope=="take"),
   exact_eos:count($rows;exact_eos),
   skipped:count($rows;.reached|not),
   unresolved:count($rows;.observed_scope as $observed |
     (["tie","no_binding","no_match","unresolved_fields","invalid_binding","ambiguous_binding",
       "source_unavailable","incompatible_writer"]|index($observed))!=null or
     .bound.release_status=="unresolved_action"),
   wrong_source_or_period:count($rows;.strict_take and .returned.first_source_wrong!=null),
   capped:count($rows;.second_turn.stop=="max_tokens"),
   exhausted:count($rows;.second_turn.stop=="reader_exhausted")};
def paired_axes($rows; $axis):
  $rows | directional_pairs($axis) |
  group_by(.[0].expected_scope) |
  map(.[0][0].expected_scope as $scope | . as $pairs |
    require(length==64; "directional polarity denominator changed") |
    {key:$scope,value:{pairs:length,
      strict_direction:count($pairs;all(.[]; if $scope=="defer" then stock_exact
        elif $axis=="role" then first_exact else boundary_exact end)),
      exact_eos_pairs:count($pairs;all(.[];exact_eos)),
      reversed_pairs:count($pairs;$scope=="take" and all(.[];reversed($axis))),
      both_explicit_defer:count($pairs;$scope=="defer" and all(.[];.genuine_history and .zero_output_defer)),
      both_stock_eos:count($pairs;$scope=="defer" and all(.[];stock_eos)),
      stock_matched_with_cap:count($pairs;$scope=="defer" and all(.[];stock_exact) and
        any(.[];.stock_returned.stop=="max_tokens")),
      endpoints:outcomes([$pairs[][]])}}) | from_entries;
def paired_scope($rows; $dimension):
  $rows | scope_pairs($dimension) |
  {pairs:length,strict_direction:count(.;all(.[];if .expected_scope=="take" then first_exact else stock_exact end)),
   exact_eos_pairs:count(.;all(.[];exact_eos))};

($original[0]|attach($original_refs[0];"original")) as $old |
($complement[0]|attach($complement_refs[0];"complement")) as $new |
($old+$new) as $both |
require(($both|map(.id)|unique|length)==256; "duplicate combined ID") |
{arm:$arm,original:{all:outcomes($old),affirmed:outcomes($old|map(select(.expected_scope=="take"))),
  excluded:outcomes($old|map(select(.expected_scope=="defer")))},
 complement:{all:outcomes($new),affirmed:outcomes($new|map(select(.expected_scope=="take"))),
  excluded:outcomes($new|map(select(.expected_scope=="defer")))},
 paired_wording_transfer:{role:paired_axes($both;"role"),pending:paired_axes($both;"pending"),
   scope_with_first_referent_fixed:paired_scope($both;"referent"),
   scope_with_first_speech_act_fixed:paired_scope($both;"speech_act")}}
