include "lexical";
def sorted:sort_by([.span.byte_start,.span.byte_end,.value]);
def pair_address:
 if .==null then null else {start:.span.token_start,end:.span.token_end} end;
($primary|INDEX(.id)) as $pri|($conditions[0]|INDEX(.id)) as $cases|
($correct|INDEX(.id)) as $right | ($wrong|INDEX(.id)) as $foils|
[.[]|. as $row|$cases[.id] as $c|$pri[.id] as $p|.baseline.passes[-1].role_handoff.pending_action.reader_inference as $rd|
 (first($rd.locator.candidates[]|select(.span==[$p.start,$p.end])) // null) as $cand|
 $cand.scope_gate as $gate|$gate.opening_tuple.unique as $u|$gate.scope as $scope|
 (if $scope==null then null else enumerate($row.prompt;$scope;$pieces[0]) end) as $observed|
 ($c.clauses|map(select(.activity=="primary"))|first) as $want|
 (($u.referent_candidates//[])+($u.relation_candidates//[])|sorted) as $raw|
 {id,cohort:$c.condition,carrier:$c.carrier,clause:$want.spans.clause.text,scope:$observed.text,
  status:$u.status,counts:[(($u.referent_candidates//[])|length),(($u.relation_candidates//[])|length)],
  expected:($observed.candidates//[]|sorted),raw:$raw,source_set_match:(($observed.candidates//[]|sorted)==$raw),
  selected:{referent:($u.selected_referent|pair_address),relation:($u.selected_relation|pair_address)},
  right:($right[.id]|del(.id)),wrong:($foils[.id]|del(.id)),
  truth:$gate.opening_tuple.applied_result,read:$rd.consumption.consumed_bit}]
