def word($value): if $value==null then "—" else ($value|tostring) end;
def token($id; $piece):
  if $id==null then "—"
  else "\($id) \(($piece // "?") | gsub("Ġ"; " ") | @json)" end;
def error_cell($error):
  if $error==null then "—"
  else "#\($error.index) \(token($error.expected_id;$error.expected_piece)) → \(token($error.actual_id;$error.actual_piece))"
  end;
def source_cell($origin):
  if $origin==null then "—"
  else "#\($origin.index) tape \(word($origin.expected_source)) → \(word($origin.actual_source))"
  end;
def lane($case):
  ($case.returned // {}) as $lane |
  {exact_through_eos:$lane.exact_through_eos,
   first_wrong:error_cell($lane.first_wrong),
   first_wrong_origin:source_cell($lane.first_wrong_origin),
   expected_opening_source:$lane.expected_opening_source,
   actual_opening_source:$lane.actual_opening_source,
   expected_third_period:$lane.expected_third_period, actual_third_period:$lane.actual_third_period,
   third_period_authenticated:$lane.third_period_authenticated,
   earlier_stop:$case.earlier.stop, earlier_first_wrong:error_cell($case.earlier_first_wrong),
   chose_take:$case.chose_take, explicit_stock_defer:$case.explicit_stock_defer,
   opening:$case.routing.opening.target, release:$case.routing.released.target,
   admitted:$case.admission.admitted, reached:$case.reached,
   original_source_exact_through_eos:$lane.original_source_exact_through_eos,
   retry:$case.retry};
def shift($a; $b):
  if $a==null or $b==null then null
  elif $a.exact_through_eos and $b.exact_through_eos then "both exact"
  elif $a.exact_through_eos and ($b.exact_through_eos|not) then "lost EOS-exact reply"
  elif ($a.exact_through_eos|not) and $b.exact_through_eos then "gained EOS-exact reply"
  elif $b.first_wrong.index>$a.first_wrong.index then "later first wrong token"
  elif $b.first_wrong.index<$a.first_wrong.index then "earlier first wrong token"
  elif $b.first_wrong==$a.first_wrong then "same first wrong token"
  else "changed first wrong token at same index" end;
def compact_case:
  {id,results:(.results|map_values(lane(.))),
   joint_vs_signed:shift(.results.signed.returned;.results.joint.returned),
   joint_vs_independent:shift(.results.independent.returned;.results.joint.returned)};
def priority($pair):
  if $pair.results.joint.strict_flip and ($pair.results.independent.strict_flip|not) then 0
  elif ($pair.results.joint.strict_flip|not) and $pair.results.independent.strict_flip then 1
  elif $pair.results.joint.both_exact_through_eos and ($pair.results.independent.both_exact_through_eos|not) then 2
  elif ($pair.results.joint.both_exact_through_eos|not) and $pair.results.independent.both_exact_through_eos then 3
  elif $pair.results.joint.both_first_original_releases then 4
  else 5 end;

INDEX(.rows[];.id) as $rows |
if (.pairs|length)==0 then
  [.rows[] | compact_case] | sort_by(.id)
else
  [.pairs[] | . + {priority:priority(.)}] |
   group_by([.axis,.subtype]) |
   map(sort_by([.priority,.placement,.family,.id])[0]) |
   map({id,axis,subtype,priority,family,placement,pair_results:.results,
     members:[.members[] | $rows[.] |
       compact_case+{expected_admission,expected_first_role,completion}]})
end
